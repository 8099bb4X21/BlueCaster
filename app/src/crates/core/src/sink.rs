//! The A2DP sink tool (developer mode): the PC as a Bluetooth speaker for a
//! phone or another PC. The stack side is bt_host's sink module; here the
//! media packets it queues are decoded (crate a2dp-sink) and played on a
//! Windows output through a render channel (session-host: in the session
//! agent when the core runs as a service, with the renderer's prefill as
//! the playout buffer and its drift control against the output's clock).
//!
//! One thread, "sink-decode", per run: it takes the packets, opens a new
//! decoder and render channel whenever the source configures a codec,
//! applies the source's absolute volume and reports the state (about once a
//! second, and on every change the stack reports) as
//! [`ServiceEvent::Sink`].

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use a2dp_sink::{Decoder, StreamFormat};
use audio_capture::{Format, SampleFormat};
use bt_host::BtHost;
use bt_host::sink::{SinkPacket, SinkSetup, SinkShared};
use session_host::host::render::{RenderChannel, RenderTarget};

use crate::service::ServiceEvent;

/// How long other devices can find the PC after the tool is turned on
pub const VISIBLE: Duration = Duration::from_secs(180);
/// The playout buffer: audio queued before an output starts playing
pub const PREFILL_MS: u32 = 150;
/// Media packets waiting for the decoder (a few seconds of any codec)
const QUEUE_PACKETS: usize = 512;
const REPORT_EVERY: Duration = Duration::from_secs(1);
/// The render channel's counters: a request to the agent, not waited on long
const STATS_TIMEOUT: Duration = Duration::from_millis(200);
/// A render channel that did not open, or was lost: tried again after this
const REOPEN_EVERY: Duration = Duration::from_secs(1);

/// The tool's run while it is on
struct Run {
    host: Arc<BtHost>,
    stop: Arc<AtomicBool>,
    report: Arc<Mutex<ipc::SinkState>>,
    /// The output asked for (the decode thread reads it at each new channel)
    output: Arc<Mutex<String>>,
    /// Set when the output changed: the channel opens again
    reopen: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Run {
    fn ended(&self) -> bool {
        self.thread.as_ref().is_none_or(|t| t.is_finished())
    }
}

/// The tool's place in the service
#[derive(Default)]
pub struct SinkTool {
    run: Mutex<Option<Run>>,
}

/// Where the decoded audio goes
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SinkOutput {
    /// A Windows output ("" the default one)
    Device(String),
    /// A stereo WAV file (the developer CLI, the emulator tests)
    Wav(std::path::PathBuf),
}

impl SinkOutput {
    fn target(&self) -> RenderTarget {
        match self {
            SinkOutput::Device(id) => RenderTarget::Endpoint { device_id: id.clone(), prefill_ms: PREFILL_MS },
            // BLUECASTER_SINK_PACED_WAV (the emulator tests): the file is
            // written as an output would play it, through the playout
            SinkOutput::Wav(path) if std::env::var_os("BLUECASTER_SINK_PACED_WAV").is_some() => {
                RenderTarget::PacedWav { path: path.clone(), prefill_ms: PREFILL_MS }
            }
            SinkOutput::Wav(path) => RenderTarget::Wav { path: path.clone() },
        }
    }

    fn id(&self) -> String {
        match self {
            SinkOutput::Device(id) => id.clone(),
            SinkOutput::Wav(_) => String::new(),
        }
    }
}

impl SinkTool {
    /// Turns the tool on with `host` (its stack), or changes the output of
    /// the one that runs. Err: the stack did not answer.
    pub fn start(&self, host: Arc<BtHost>, output: SinkOutput, events: Sender<ServiceEvent>) -> Result<(), String> {
        let mut slot = self.run.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(run) = slot.as_ref()
            && !run.ended()
            && Arc::ptr_eq(&run.host, &host)
        {
            let mut current = run.output.lock().unwrap_or_else(|e| e.into_inner());
            if *current != output.id() {
                tracing::info!("A2DP sink: another output");
                *current = output.id();
                run.reopen.store(true, Ordering::Release);
            }
            return Ok(());
        }
        if let Some(old) = slot.take() {
            stop_run(old);
        }
        let (tx, rx) = mpsc::sync_channel(QUEUE_PACKETS);
        let shared = host.sink_enable(SinkSetup { media: tx, visible: VISIBLE }).ok_or("the stack did not answer")?;
        let stop = Arc::new(AtomicBool::new(false));
        let report = Arc::new(Mutex::new(ipc::SinkState { visible: true, output: output.id(), ..Default::default() }));
        let out = Arc::new(Mutex::new(output.id()));
        let reopen = Arc::new(AtomicBool::new(false));
        let mut decode = Decode {
            host: host.clone(),
            shared: shared.clone(),
            rx,
            stop: stop.clone(),
            report: report.clone(),
            events,
            wav: match &output {
                SinkOutput::Wav(path) => Some(path.clone()),
                SinkOutput::Device(_) => None,
            },
            output: out.clone(),
            reopen: reopen.clone(),
            stream: None,
            generation: None,
            next_open: Instant::now(),
            window: Window::default(),
            remote_named: None,
            pcm: Vec::new(),
            bytes: Vec::new(),
        };
        let thread = std::thread::Builder::new()
            .name("sink-decode".into())
            .spawn(move || decode.run())
            .map_err(|e| format!("cannot start the decode thread: {e}"))?;
        *slot = Some(Run { host, stop, report, output: out, reopen, thread: Some(thread) });
        Ok(())
    }

    /// Turns the tool off (nothing when it is off)
    pub fn stop(&self) {
        let run = self.run.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(run) = run {
            stop_run(run);
        }
    }

    /// The tool's state; None while it is off (also when its stack ended)
    pub fn status(&self) -> Option<ipc::SinkState> {
        let slot = self.run.lock().unwrap_or_else(|e| e.into_inner());
        let run = slot.as_ref().filter(|r| !r.ended())?;
        Some(run.report.lock().unwrap_or_else(|e| e.into_inner()).clone())
    }

    /// The tool runs on `host`
    pub fn runs_on(&self, host: &Arc<BtHost>) -> bool {
        let slot = self.run.lock().unwrap_or_else(|e| e.into_inner());
        slot.as_ref().is_some_and(|r| !r.ended() && Arc::ptr_eq(&r.host, host))
    }

    /// The tool is on
    pub fn on(&self) -> bool {
        let slot = self.run.lock().unwrap_or_else(|e| e.into_inner());
        slot.as_ref().is_some_and(|r| !r.ended())
    }
}

fn stop_run(mut run: Run) {
    run.host.sink_disable();
    run.stop.store(true, Ordering::Release);
    if let Some(t) = run.thread.take() {
        let _ = t.join();
    }
}

/// What a second of packets carried
#[derive(Default)]
struct Window {
    started: Option<Instant>,
    bytes: u64,
}

/// The decoder and output of the configured stream
struct Stream {
    decoder: Decoder,
    channel: Option<RenderChannel>,
    format: StreamFormat,
}

struct Decode {
    host: Arc<BtHost>,
    shared: Arc<SinkShared>,
    rx: Receiver<SinkPacket>,
    stop: Arc<AtomicBool>,
    report: Arc<Mutex<ipc::SinkState>>,
    events: Sender<ServiceEvent>,
    /// The CLI's WAV file instead of a Windows output
    wav: Option<std::path::PathBuf>,
    output: Arc<Mutex<String>>,
    reopen: Arc<AtomicBool>,
    stream: Option<Stream>,
    /// The configuration `stream` was made for
    generation: Option<u32>,
    next_open: Instant,
    window: Window,
    /// The device whose name was asked for
    remote_named: Option<[u8; 6]>,
    pcm: Vec<i16>,
    bytes: Vec<u8>,
}

impl Decode {
    fn run(&mut self) {
        let mut next_report = Instant::now();
        loop {
            if self.stop.load(Ordering::Acquire) {
                break;
            }
            match self.rx.recv_timeout(Duration::from_millis(50)) {
                Ok(packet) => self.on_packet(packet),
                Err(RecvTimeoutError::Timeout) => {}
                // The stack ended (the tool was turned off, or the stack
                // stopped)
                Err(RecvTimeoutError::Disconnected) => break,
            }
            if self.reopen.swap(false, Ordering::AcqRel)
                && let Some(s) = self.stream.as_mut()
            {
                s.channel = None;
                self.next_open = Instant::now();
            }
            if Instant::now() >= next_report {
                next_report = Instant::now() + REPORT_EVERY;
                self.report();
            }
        }
        if let Some(s) = self.stream.take()
            && let Some(ch) = s.channel
        {
            ch.close(Duration::from_secs(2));
        }
        tracing::info!("A2DP sink: decoding ended");
        let _ = self.events.send(ServiceEvent::Sink);
    }

    fn on_packet(&mut self, packet: SinkPacket) {
        if self.generation != Some(packet.generation) {
            self.configure(packet.generation);
        }
        let Some(stream) = self.stream.as_mut() else { return };
        self.window.bytes += packet.data.len() as u64;
        self.pcm.clear();
        stream.decoder.decode(&packet.data, &mut self.pcm);
        if self.pcm.is_empty() {
            return;
        }
        // The source's absolute volume: 0..127 as a power curve (half way
        // down is about -12 dB, as a phone's own steps)
        if let Some(v) = self.shared.state().volume.filter(|&v| v < 127) {
            let gain = (f32::from(v) / 127.0).powi(2);
            for s in &mut self.pcm {
                *s = (f32::from(*s) * gain) as i16;
            }
        }
        if stream.channel.as_ref().is_some_and(|c| c.lost() || c.ended()) {
            stream.channel = None;
            self.next_open = Instant::now() + REOPEN_EVERY;
        }
        if stream.channel.is_none() && Instant::now() >= self.next_open {
            stream.channel = open_channel(self.wav.as_deref(), &self.output, &stream.format);
            if stream.channel.is_none() {
                self.next_open = Instant::now() + REOPEN_EVERY;
            }
        }
        if let Some(ch) = stream.channel.as_mut() {
            self.bytes.clear();
            self.bytes.extend(self.pcm.iter().flat_map(|s| s.to_le_bytes()));
            ch.push(&self.bytes);
        }
    }

    /// The source configured a codec (or another one): a new decoder and
    /// output for it
    fn configure(&mut self, generation: u32) {
        self.generation = Some(generation);
        let state = self.shared.state();
        let Some(config) = state.config.filter(|_| state.generation == generation) else { return };
        if let Some(s) = self.stream.take()
            && let Some(ch) = s.channel
        {
            ch.close(Duration::from_millis(500));
        }
        let format = match a2dp_sink::stream_format(config.kind, config.rate, config.channels, &config.info) {
            Ok(f) => f,
            Err(e) => {
                tracing::warn!("A2DP sink: {e}");
                return;
            }
        };
        let decoder = match Decoder::new(&format) {
            Ok(d) => d,
            Err(e) => {
                tracing::warn!("A2DP sink: {e}");
                return;
            }
        };
        tracing::info!("A2DP sink: decoding {}", format.description);
        let channel = open_channel(self.wav.as_deref(), &self.output, &format);
        self.next_open = Instant::now() + REOPEN_EVERY;
        self.window = Window::default();
        self.stream = Some(Stream { decoder, channel, format });
        self.report();
    }

    /// The state for the UI
    fn report(&mut self) {
        let state = self.shared.state();
        // The device's name, once per device: a name request on a thread of
        // its own (it may take seconds), never logged
        if state.remote != self.remote_named {
            self.remote_named = state.remote;
            if let Some(addr) = state.remote {
                let (host, report, events) = (self.host.clone(), self.report.clone(), self.events.clone());
                let _ = std::thread::Builder::new().name("sink-name".into()).spawn(move || {
                    let name = host.remote_name(addr);
                    let mut r = report.lock().unwrap_or_else(|e| e.into_inner());
                    if r.connected {
                        r.remote_name = name;
                        drop(r);
                        let _ = events.send(ServiceEvent::Sink);
                    }
                });
            }
        }
        let now = Instant::now();
        let kbps = match self.window.started {
            Some(t) if now > t => {
                let secs = now.duration_since(t).as_secs_f64();
                Some((self.window.bytes as f64 * 8.0 / secs / 1000.0).round() as u32)
            }
            _ => None,
        };
        self.window = Window { started: Some(now), bytes: 0 };
        // The last stream's figures stay until the next configuration (the
        // CLI's totals come after the source closed it)
        let stream = self.stream.as_ref();
        let render = stream.and_then(|s| s.channel.as_ref()).and_then(|ch| ch.stats_within(STATS_TIMEOUT).ok());
        let output_error = render.as_ref().and_then(|r| r.end_error.clone());
        let output = render.and_then(|r| r.output);
        let decoded = stream.map(|s| s.decoder.stats()).unwrap_or_default();
        let rate = stream.map_or(0, |s| s.format.rate).max(1);
        {
            let mut r = self.report.lock().unwrap_or_else(|e| e.into_inner());
            r.visible = state.visible;
            r.connected = state.remote.is_some();
            r.codec = stream.map(|s| s.format.description.clone());
            r.streaming = state.streaming;
            r.volume = state.volume.map(|v| (u32::from(v) * 100 / 127) as u8);
            r.kbps = kbps.filter(|_| state.streaming && stream.is_some());
            r.packets = decoded.packets;
            r.lost = decoded.lost;
            r.errors = decoded.errors;
            r.late = output.map_or(0, |o| o.underruns);
            r.buffer_ms = output.map(|o| (o.queued * 1000 / u64::from(rate)) as u32);
            r.output = self.output.lock().unwrap_or_else(|e| e.into_inner()).clone();
            r.output_error = output_error;
            r.drift_ppm = output.map(|o| o.ratio_ppm);
            r.dropped_frames = output.map_or(0, |o| o.dropped);
            if !r.connected {
                r.remote_name = None;
            }
        }
        let _ = self.events.send(ServiceEvent::Sink);
    }
}

/// A render channel for `format`: the CLI's WAV file, else the output asked for
fn open_channel(wav: Option<&std::path::Path>, output: &Mutex<String>, format: &StreamFormat) -> Option<RenderChannel> {
    let target = match wav {
        Some(path) => SinkOutput::Wav(path.to_owned()).target(),
        None => SinkOutput::Device(output.lock().unwrap_or_else(|e| e.into_inner()).clone()).target(),
    };
    let f = Format { sample_rate: format.rate, channels: 2, sample_format: SampleFormat::I16 };
    match session_host::host::render::open_render(f, target) {
        Ok(ch) => Some(ch),
        Err(e) => {
            tracing::warn!("A2DP sink: the output did not open ({e})");
            None
        }
    }
}
