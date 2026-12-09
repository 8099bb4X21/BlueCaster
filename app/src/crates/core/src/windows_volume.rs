//! Windows' volume of the output source, the two-stage volume's first stage
//! (`Settings::windows_volume`): the endpoint's master volume and mute are
//! read while streaming and applied to the audio before encoding, through a
//! [`GainHandle`]. The headphones' own volume (AVRCP) is the second stage,
//! independent of it: the Windows slider does not move theirs, and theirs
//! does not move the Windows slider.
//!
//! The endpoint is the one the stream captures: the selected output device
//! (or virtual cable) in those modes, the default output otherwise. Muting
//! it, or its volume 0, silences the headphones too.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use pipeline::gain::GainHandle;

use crate::volume_sync::{Endpoint, EndpointChoice, EndpointProvider, WindowsEndpoints};

/// How often the endpoint's volume is read: a slider drag sounds smooth
const POLL: Duration = Duration::from_millis(20);
/// How often the default device is looked up again (it can change)
const LOOKUP: Duration = Duration::from_secs(2);

/// Reads the Windows volume of the source endpoint into `gain` while it
/// lives; dropped, its thread stops
pub struct WindowsVolumeWatch {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl WindowsVolumeWatch {
    /// None for a source without a Windows volume (the test tone, a
    /// recording device)
    pub fn start(gain: GainHandle, choice: Option<EndpointChoice>, mutes_output: bool) -> Option<WindowsVolumeWatch> {
        let choice = choice?;
        // The first value now, so the stream does not start at full volume.
        // With the session's own output mute on, a mute there is its doing,
        // not the user's: the headphones keep playing (the mute key silences
        // them, mute_output.rs)
        if let Some(id) = endpoint_id(&choice)
            && let Ok(endpoint) = WindowsEndpoints.open(&id)
        {
            gain.set(gain_value(endpoint.muted().unwrap_or(false), mutes_output, endpoint.volume()));
        }
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = std::thread::Builder::new()
            .name("windows-volume".into())
            .spawn(move || watch(&gain, &choice, mutes_output, &flag))
            .map_err(|e| tracing::warn!("windows volume: no watcher: {e}"))
            .ok()?;
        Some(WindowsVolumeWatch { stop, thread: Some(thread) })
    }
}

impl Drop for WindowsVolumeWatch {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// The endpoint the stream's Windows volume belongs to
fn endpoint_id(choice: &EndpointChoice) -> Option<String> {
    match choice {
        EndpointChoice::Device(id) => Some(id.clone()),
        EndpointChoice::Default => WindowsEndpoints.default_device(),
    }
}

/// The gain from the endpoint's mute and master volume; with the session's
/// own output mute on, a mute there is its doing, not the user's (the mute
/// key silences the headphones, mute_output.rs)
fn gain_value(muted: bool, mutes_output: bool, volume: Option<f32>) -> f32 {
    if !mutes_output && muted { 0.0 } else { volume.unwrap_or(1.0) }
}

fn watch(gain: &GainHandle, choice: &EndpointChoice, mutes_output: bool, stop: &AtomicBool) {
    type EndpointOf = <WindowsEndpoints as EndpointProvider>::Endpoint;
    let mut open: Option<(String, EndpointOf)> = None;
    let mut failed: Option<String> = None;
    let mut last_lookup: Option<Instant> = None;
    let mut last_muted = false;
    while !stop.load(Ordering::Acquire) {
        let id = match choice {
            EndpointChoice::Device(id) => Some(id.clone()),
            EndpointChoice::Default => {
                // The default output can change; the sliders follow it
                let due = last_lookup.is_none_or(|t| t.elapsed() >= LOOKUP);
                if due {
                    last_lookup = Some(Instant::now());
                    WindowsEndpoints.default_device()
                } else {
                    open.as_ref().map(|(id, _)| id.clone())
                }
            }
        };
        let Some(id) = id else {
            std::thread::sleep(POLL);
            continue;
        };
        if open.as_ref().map(|(i, _)| i.as_str()) != Some(id.as_str()) {
            match WindowsEndpoints.open(&id) {
                Ok(endpoint) => {
                    tracing::debug!("windows volume: {id}");
                    open = Some((id, endpoint));
                    failed = None;
                }
                Err(e) => {
                    if failed.as_deref() != Some(id.as_str()) {
                        tracing::warn!("windows volume: cannot open {id}: {e}");
                        failed = Some(id);
                    }
                    open = None;
                    std::thread::sleep(POLL);
                    continue;
                }
            }
        }
        if let Some((_, endpoint)) = &open {
            // The session's own output mute keeps the headphones playing
            let muted = endpoint.muted().unwrap_or(false);
            let silenced = !mutes_output && muted;
            if silenced != last_muted {
                last_muted = silenced;
                tracing::info!(
                    "windows volume: {}",
                    if silenced { "muted, the headphones go silent" } else { "unmuted, the headphones play" }
                );
            }
            gain.set(gain_value(muted, mutes_output, endpoint.volume()));
        }
        std::thread::sleep(POLL);
    }
}

#[cfg(test)]
mod tests {
    use super::gain_value;

    #[test]
    fn a_user_mute_silences_the_stream() {
        assert_eq!(gain_value(true, false, Some(0.5)), 0.0);
    }

    #[test]
    fn the_sessions_own_output_mute_keeps_the_headphones_playing() {
        assert_eq!(gain_value(true, true, Some(0.5)), 0.5);
    }

    #[test]
    fn the_windows_volume_is_the_gain_when_not_muted() {
        assert_eq!(gain_value(false, false, Some(0.25)), 0.25);
        assert_eq!(gain_value(false, false, None), 1.0);
    }
}
