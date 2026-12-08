"""run_test.py --sink: the A2DP sink tool (developer mode) end to end.

A simulated phone (emu_phone.py) finds BlueCaster by an inquiry, pairs,
configures one of the tool's sink endpoints and sends a stream; BlueCaster
decodes it into a WAV file (bluecaster-core --cli --a2dp-sink --sink-output).
The phone sends what BlueCaster's own source sent to the virtual headset in
a codec case run first (its sink.pklg): the decoded audio must be the test
tone again (1 kHz left, 1.5 kHz right) for the whole stream.

Cases:
  <codec>        one per codec the tool decodes
  aptxhd-lead    aptX HD with a 0x00 byte before the frames of each packet,
                 as a USB dongle sends it
  volume         SBC, the phone sets an absolute volume over AVRCP midway:
                 the audio after it is quieter by the tool's volume curve
  concurrent     BlueCaster streams SBC to the virtual headset while the
                 phone sends AAC to the tool: both directions carry the tone
                 for the whole case
  b2b-<codec>    BlueCaster to BlueCaster: a second core on the same virtual
                 link with the tool on, the first streams to it
"""

import copy
import json
import os
import re
import shutil
import struct
import subprocess
import time

import emu_phone

# Sink case -> the codec case of run_test.py whose stream the phone replays,
# and the start of the codec description BlueCaster reports
CODEC_CASES = {
    'sbc': ('sbc', 'SBC, '),
    'sbcxq': ('sbcxq', 'SBC, '),
    'aac': ('aac', 'AAC, '),
    'aptx': ('aptx', 'aptX, '),
    'aptxhd': ('aptxhd', 'aptX HD, '),
    'aptxll': ('aptxll', 'aptX Low Latency, '),
    'faststream': ('faststream', 'FastStream, '),
    'opus': ('opus', 'Opus, '),
    'opus05': ('opus05', 'Opus 05, '),
    'ssc': ('ssc', 'SSC, 48 kHz, 24-bit'),
    'ssc-44k': ('ssc-44k', 'SSC, 44.1 kHz, 16-bit'),
    # A USB aptX HD dongle (found on real hardware): a 0x00 byte between the
    # RTP header and the frames of every packet
    'aptxhd-lead': ('aptxhd', 'aptX HD, '),
}
# Cases whose phone sends that byte (emu_sink.py --phone-lead-byte)
LEAD_BYTE_CASES = {'aptxhd-lead'}
# BlueCaster to BlueCaster: the codec the first one streams (-c), and the
# description the second one reports
B2B_CASES = {
    'b2b-sbc': ('sbc', 'SBC, '),
    'b2b-opus': ('opus', 'Opus, '),
    'b2b-aptxhd': ('aptxhd', 'aptX HD, '),
}
# The phone's clock off by this much (ppm): the playout corrects it without
# clicks (the WAV written as an output plays it, BLUECASTER_SINK_PACED_WAV)
CLOCK_CASES = {'clock-fast': 500.0, 'clock-slow': -500.0}
CASES = list(CODEC_CASES) + ['volume', 'concurrent'] + list(B2B_CASES) + list(CLOCK_CASES)
VOLUME = 64
# The tool's volume curve (crates/core/src/sink.rs): (v / 127)^2
VOLUME_GAIN = (VOLUME / 127) ** 2
TOTALS = re.compile(r'^sink: totals: codec (.*), (\d+) packets, (\d+) lost, (\d+) errors, (\d+) late$', re.M)
# The end of a stream may lack the tone: the replay's last packets, and
# the codec's tail
MAX_END_GAP_S = 0.6


def replay_for(rt, args, case, codec_case, port):
    """The replay of `codec_case`'s stream: that codec case runs first (into
    <out>/sink-src/<sink case>/<codec case>: each sink case its own folder,
    so cases of one codec running side by side do not share one) and its
    virtual headset's capture is read"""
    src_args = copy.copy(args)
    src_args.out = os.path.join(args.out, 'sink-src', case)
    failures, _ = rt.run_codec(src_args, codec_case, port)
    if failures:
        return None, [f'the codec case {codec_case} that makes the stream failed: {failures[0]}']
    capture = os.path.join(src_args.out, codec_case, 'sink.pklg')
    replay = emu_phone.extract_replay(capture)
    path = os.path.join(src_args.out, codec_case, 'replay.json')
    with open(path, 'w', encoding='utf-8') as f:
        json.dump(replay, f)
    return path, []


def replay_seconds(path):
    with open(path, encoding='utf-8') as f:
        packets = json.load(f)['packets']
    return packets[-1][0] if packets else 0.0, len(packets)


def check_sink(rt, out, log_text, sink_log, expected_codec, packets, wav, tones=None):
    """The checks of the tool's side: the phone finished, every packet
    arrived and decoded without loss or error, the tone over the whole WAV"""
    failures, detail = [], ''
    if 'phone: done' not in sink_log:
        last = [line for line in sink_log.splitlines() if line.startswith('phone:')][-1:] or ['no phone line']
        failures.append(f'the phone did not finish: {last[0]}')
    if 'phone: found BlueCaster, class of device 0x240414' not in sink_log:
        failures.append('the phone did not find BlueCaster by an inquiry with the rendering class of device')
    m = TOTALS.search(log_text)
    if not m:
        return failures + ['no "sink: totals" line in bluecaster.log'], detail
    codec, got, lost, errors, late = m.group(1), int(m.group(2)), int(m.group(3)), int(m.group(4)), int(m.group(5))
    if not codec.startswith(expected_codec):
        failures.append(f'codec "{codec}", expected "{expected_codec}..."')
    if packets is not None and got != packets:
        failures.append(f'{got} packets decoded, the phone sent {packets}')
    if lost or errors:
        failures.append(f'{lost} lost, {errors} decoder errors')
    detail = f'{codec}: {got} packets, {lost} lost, {errors} errors, {late} late'
    if not os.path.exists(wav):
        return failures + ['no WAV written'], detail
    ok, notes = rt.tone_check_stream(wav, tones or tuple((t,) for t in rt.TONES), max_end_gap=MAX_END_GAP_S)
    detail += f' | {notes}'
    if not ok:
        failures.append(f'tone: {notes}')
    return failures, detail


def start_core(rt, args, out, env, cmd, name='bluecaster'):
    log = open(os.path.join(out, f'{name}.log'), 'w', encoding='utf-8', errors='replace')
    return subprocess.Popen([args.bluecaster] + cmd, stdout=log, stderr=subprocess.STDOUT, env=env), log


def run_sink_case(rt, args, case, port):
    out = os.path.join(args.out, 'sink-' + case)
    shutil.rmtree(out, ignore_errors=True)
    os.makedirs(out)
    if case in B2B_CASES:
        return run_b2b(rt, args, case, out, port)
    if case == 'concurrent':
        return run_concurrent(rt, args, out, port)
    if case in CLOCK_CASES:
        return run_clock(rt, args, case, out, port)
    codec_case, expected = CODEC_CASES['sbc' if case == 'volume' else case]
    replay, failures = replay_for(rt, args, case, codec_case, port)
    if failures:
        return failures, ''
    seconds, packets = replay_seconds(replay)
    wav = os.path.join(out, 'sink-out.wav')
    port = rt.free_port(port)
    extra = ['--phone', replay, '--phone-delay', '0', '--phone-capture', os.path.join(out, 'phone.pklg')]
    if case == 'volume':
        extra += ['--phone-volume-at', str(seconds / 2)]
    if case in LEAD_BYTE_CASES:
        extra.append('--phone-lead-byte')
    sink = rt.start_sink(port, os.path.join(out, 'sink.pklg'), os.path.join(out, 'sink.log'), extra=extra)
    try:
        env = dict(os.environ, BLUECASTER_CONFIG_DIR=os.path.join(out, 'config'))
        cmd = ['--cli', '--hci-tcp', f'127.0.0.1:{port}', '--a2dp-sink', '--sink-output', wav,
               '--duration', str(int(seconds + 2)), '--hci-capture-keep', 'audio',
               '--hci-capture', os.path.join(out, 'bluecaster.pklg')]
        with open(os.path.join(out, 'bluecaster.log'), 'w', encoding='utf-8', errors='replace') as log:
            try:
                rc = subprocess.run([args.bluecaster] + cmd, stdout=log, stderr=subprocess.STDOUT, env=env,
                                    timeout=seconds + 90).returncode
            except subprocess.TimeoutExpired:
                rc = 'timeout'
    finally:
        time.sleep(0.5)
        sink.terminate()
        sink.wait(10)
    failures = [] if rc == 0 else [f'BlueCaster exited with {rc}']
    log_text = rt.read_text(os.path.join(out, 'bluecaster.log'))
    sink_log = rt.read_text(os.path.join(out, 'sink.log'))
    if case == 'volume':
        more, detail = check_volume(rt, log_text, sink_log, wav, packets)
        return failures + more, detail
    more, detail = check_sink(rt, out, log_text, sink_log, expected, packets, wav)
    return failures + more, detail


def check_volume(rt, log_text, sink_log, wav, packets):
    """The phone's absolute volume reached the tool and lowered the audio
    after it: the tone at full level in the first quarter, at the volume
    curve's level in the last quarter"""
    failures = []
    if f'phone: volume {VOLUME} set' not in sink_log:
        failures.append('the phone did not set the volume')
    if f'A2DP sink: the source set the volume to {VOLUME}' not in log_text:
        failures.append('BlueCaster did not take the volume')
    m = TOTALS.search(log_text)
    if not m or int(m.group(2)) != packets:
        failures.append(f'not every packet arrived ({m.group(2) if m else "no totals"} of {packets})')
    rate, channels = rt.read_wav(wav) if os.path.exists(wav) else (0, [[]])
    if len(channels) != 2 or len(channels[0]) < rate * 2:
        return failures + ['no stereo WAV of 2 s or more'], ''
    n, notes = len(channels[0]), []
    for name, start, gain in (('first quarter', n // 8, 1.0), ('last quarter', n * 6 // 8, VOLUME_GAIN)):
        expected = tuple(((f, a * gain),) for f, a in rt.TONES)
        for xs, exp in zip(channels, expected):
            ok, block = rt.tone_block(xs[start:start + rate // 2], rate, exp)
            notes.append(f'{name}: {block[0]}')
            if not ok:
                failures.append(f'{name}: {block[0]}, expected amp {exp[0][1]:.3f}')
    return failures, '; '.join(notes)


def run_concurrent(rt, args, out, port):
    """BlueCaster streams SBC to the virtual headset (run_test.py's own codec
    case, all of its checks) while the phone sends AAC to the tool on the
    same stack and adapter"""
    replay, failures = replay_for(rt, args, 'concurrent', 'aac', port)
    if failures:
        return failures, ''
    seconds, packets = replay_seconds(replay)
    wav = os.path.join(out, 'sink-out.wav')
    # The phone starts once the headset's stream runs (BlueCaster starts the
    # tool first, then connects the headset); the stream outlasts the
    # phone's by a few seconds
    delay = 4.0
    name = 'sink-concurrent'
    rt.NEGOTIATION[name] = ('sbc', ['--phone', replay, '--phone-delay', str(delay),
                                    '--phone-capture', os.path.join(out, 'phone.pklg')],
                            'sbc', ['--a2dp-sink', '--sink-output', wav])
    case_args = copy.copy(args)
    case_args.out = os.path.join(args.out, 'sink-concurrent-run')
    case_args.duration = int(delay + seconds + 4)
    try:
        failures, detail = rt.run_codec(case_args, name, port)
    finally:
        del rt.NEGOTIATION[name]
    run_out = os.path.join(case_args.out, name)
    # BlueCaster's own capture also holds the phone's configuration of the
    # tool's endpoint (a second accepted SET_CONFIGURATION, no media sent
    # with it): two streams on the sent side, the second one AAC
    if 'sent: 2 streams (expected 1)' in failures:
        failures.remove('sent: 2 streams (expected 1)')
        sent = rt.read_text(os.path.join(run_out, 'sent_report.txt'))
        if not re.search(r'=== Stream 2 .*\n  Configuration : AAC', sent):
            failures.append("sent: the second stream of the capture is not the phone's AAC configuration")
    failures = [f'headset: {f}' for f in failures]
    detail = f'headset: {detail}'
    # The headset's stream: the tone over all of it, not only its middle
    received = os.path.join(run_out, 'received.1.sbc.wav')
    if os.path.exists(received):
        ok, notes = rt.tone_check_stream(received, tuple((t,) for t in rt.TONES), max_end_gap=MAX_END_GAP_S)
        if not ok:
            failures.append(f'headset: tone over the whole stream: {notes}')
    else:
        failures.append('headset: no decoded WAV of the received side')
    log_text = rt.read_text(os.path.join(run_out, 'bluecaster.log'))
    sink_log = rt.read_text(os.path.join(run_out, 'sink.log'))
    more, sink_detail = check_sink(rt, run_out, log_text, sink_log, 'AAC, ', packets, wav)
    if 'A2DP sink: decoding' not in log_text:
        more.append('the tool decoded nothing')
    return failures + [f'phone: {f}' for f in more], f'{detail} || phone: {sink_detail}'


def run_b2b(rt, args, case, out, port):
    """Two BlueCaster cores on one virtual link: the second with the tool on,
    the first streaming the test tone to it"""
    codec, expected = B2B_CASES[case]
    port = rt.free_port(port)
    port2 = rt.free_port(port + 1)
    sink = rt.start_sink(port, os.path.join(out, 'sink.pklg'), os.path.join(out, 'sink.log'),
                         extra=['--second-port', str(port2)])
    receiver = None
    wav = os.path.join(out, 'sink-out.wav')
    try:
        env2 = dict(os.environ, BLUECASTER_CONFIG_DIR=os.path.join(out, 'config-receiver'),
                    BLUECASTER_INSTANCE=f'emu-b2b-{port2}')
        receiver, receiver_log = start_core(rt, args, out, env2, [
            '--cli', '--hci-tcp', f'127.0.0.1:{port2}', '--a2dp-sink', '--sink-output', wav,
            '--duration', str(args.duration + 1), '--hci-capture-keep', 'audio',
            '--hci-capture', os.path.join(out, 'receiver.pklg')], name='receiver')
        deadline = time.time() + 20
        while 'sink: on' not in rt.read_text(os.path.join(out, 'receiver.log')) and time.time() < deadline:
            time.sleep(0.2)
        env = dict(os.environ, BLUECASTER_CONFIG_DIR=os.path.join(out, 'config-sender'),
                   BLUECASTER_INSTANCE=f'emu-b2b-{port}')
        with open(os.path.join(out, 'sender.log'), 'w', encoding='utf-8', errors='replace') as log:
            try:
                rc = subprocess.run(
                    [args.bluecaster, '--cli', '--hci-tcp', f'127.0.0.1:{port}', '-d', '00:A2:D0:00:00:04',
                     '-c', codec, '--test-tone', '--duration', str(args.duration), '--hci-capture-keep', 'audio',
                     '--hci-capture', os.path.join(out, 'sender.pklg')],
                    stdout=log, stderr=subprocess.STDOUT, env=env, timeout=args.duration + 90).returncode
            except subprocess.TimeoutExpired:
                rc = 'timeout'
        try:
            receiver.wait(30)
        except subprocess.TimeoutExpired:
            receiver.kill()
        receiver_log.close()
    finally:
        if receiver and receiver.poll() is None:
            receiver.kill()
        sink.terminate()
        sink.wait(10)
    failures = [] if rc == 0 else [f'the sending BlueCaster exited with {rc}']
    sender = rt.read_text(os.path.join(out, 'sender.log'))
    if '[Streaming]' not in sender:
        failures.append('the sending BlueCaster never streamed')
    log_text = rt.read_text(os.path.join(out, 'receiver.log'))
    m = TOTALS.search(log_text)
    sent = re.search(r'Sent (\d+) media packets', sender)
    packets = None
    if m and sent and int(m.group(2)) + 5 < int(sent.group(1)):
        failures.append(f'{m.group(2)} packets decoded of {sent.group(1)} sent')
    # No phone here: its lines are not expected
    sink_log = 'phone: done\nphone: found BlueCaster, class of device 0x240414\n'
    more, detail = check_sink(rt, out, log_text, sink_log, expected, packets, wav)
    return failures + more, detail


def main(rt, args):
    wanted = args.sink or CASES
    unknown = [c for c in wanted if c not in CASES]
    if unknown:
        raise SystemExit(f'Unknown sink case(s) {unknown}; known: {CASES}')

    def one(index, case):
        print(f'--- sink {case} ...', flush=True)
        failures, detail = run_sink_case(rt, args, case, args.base_port + 600 + 3 * index)
        rt.print_result(failures, detail)
        return case, failures

    rt.finish(rt.run_cases(args, wanted, one, out_dir=lambda c: os.path.join(args.out, 'sink-' + c)),
              'A2DP sink cases', args)


# Seconds of the clock cases' stream: long enough for the correction to
# settle (it takes up an offset in about two minutes, on purpose slowly)
CLOCK_SECONDS = 150
STATS = re.compile(r'^sink: stats: .* drift ([+-]\d+) ppm', re.M)
# |x[n+1] - 2 x[n] + x[n-1]| (full scale 1) above which a sample is a click:
# the 1.5 kHz test tone's own is 0.019, a dropped or repeated sample's ~0.1
CLICK = 0.05


# A pause of the simulated phone itself longer than this (Python and Bumble
# on a busy PC) empties the playout's queue: what follows is an underrun, a
# discontinuity whatever the playout does, not a click of its correction
OUTAGE_S = 0.12
# Clicks within this of an underrun belong to it
OUTAGE_MARGIN_S = 0.5


def phone_outages(capture):
    """Seconds (from the first media packet) where the phone resumed after
    pausing longer than OUTAGE_S, from its capture"""
    with open(capture, 'rb') as f:
        d = f.read()
    pos, times = 0, []
    while pos + 13 <= len(d):
        length, sec, usec, kind = struct.unpack('>IIIB', d[pos:pos + 13])
        if kind == 0x02 and length - 9 > 200:   # media: the large packets it sends
            times.append(sec + usec / 1e6)
        pos += 4 + length
    return [b - times[0] for a, b in zip(times, times[1:]) if b - a > OUTAGE_S]


def clicks(rt, path):
    """(clicks, clicks at underruns, largest curvature away from them,
    seconds checked) over the part of the WAV that sounds, its first and last
    0.3 s left out. An underrun (a silence run in the output) is a
    discontinuity whatever the playout does: clicks within OUTAGE_MARGIN_S of
    one are counted apart."""
    rate, channels = rt.read_wav(path)
    x = channels[0]
    sounding = [i for i, v in enumerate(x) if abs(v) > 0.01]
    if not sounding:
        return 0, 0, 0.0, 0.0
    first, last = sounding[0] + int(0.3 * rate), sounding[-1] - int(0.3 * rate)
    silences, i = [], first
    while i < last:
        if x[i] == 0 and x[i + 1] == 0:
            j = i
            while j < last and x[j] == 0:
                j += 1
            if j - i > rate // 1000:
                silences.append((i, j))
            i = j
        else:
            i += 1
    margin = int(OUTAGE_MARGIN_S * rate)
    count, excused, worst = 0, 0, 0.0
    for xs in channels:
        for i in range(first + 1, last - 1):
            c = abs(xs[i + 1] - 2 * xs[i] + xs[i - 1])
            near = any(a - margin <= i <= b + margin for a, b in silences)
            if not near:
                worst = max(worst, c)
            if c > CLICK:
                if near:
                    excused += 1
                else:
                    count += 1
    return count, excused, worst, max(0, last - first) / rate


def run_clock(rt, args, case, out, port):
    """SBC from a phone whose clock is CLOCK_CASES[case] ppm off: every
    packet decoded, the correction settled near that offset, the tone there
    the whole time and no click in what the output played"""
    ppm = CLOCK_CASES[case]
    long_args = copy.copy(args)
    long_args.duration = CLOCK_SECONDS
    replay, failures = replay_for(rt, long_args, case, 'sbc', port)
    if failures:
        return failures, ''
    seconds, packets = replay_seconds(replay)
    wav = os.path.join(out, 'sink-out.wav')
    port = rt.free_port(port)
    extra = ['--phone', replay, '--phone-delay', '0', '--phone-clock-ppm', str(ppm),
             '--phone-capture', os.path.join(out, 'phone.pklg')]
    sink = rt.start_sink(port, os.path.join(out, 'sink.pklg'), os.path.join(out, 'sink.log'), extra=extra)
    try:
        env = dict(os.environ, BLUECASTER_CONFIG_DIR=os.path.join(out, 'config'), BLUECASTER_SINK_PACED_WAV='1')
        cmd = ['--cli', '--hci-tcp', f'127.0.0.1:{port}', '--a2dp-sink', '--sink-output', wav,
               '--duration', str(int(seconds + 2))]
        with open(os.path.join(out, 'bluecaster.log'), 'w', encoding='utf-8', errors='replace') as log:
            try:
                rc = subprocess.run([args.bluecaster] + cmd, stdout=log, stderr=subprocess.STDOUT, env=env,
                                    timeout=seconds + 90).returncode
            except subprocess.TimeoutExpired:
                rc = 'timeout'
    finally:
        time.sleep(0.5)
        sink.terminate()
        sink.wait(10)
    failures = [] if rc == 0 else [f'BlueCaster exited with {rc}']
    log_text = rt.read_text(os.path.join(out, 'bluecaster.log'))
    sink_log = rt.read_text(os.path.join(out, 'sink.log'))
    if 'phone: done' not in sink_log:
        failures.append('the phone did not finish')
    m = TOTALS.search(log_text)
    if not m or int(m.group(2)) != packets or int(m.group(3)) or int(m.group(4)):
        failures.append(f'totals: {m.group(0) if m else "none"} (the phone sent {packets})')
    drifts = [int(x) for x in STATS.findall(log_text)]
    # The last 30 s of readings while the stream ran (the last two lines
    # may come after the phone stopped sending)
    settled = drifts[-32:-2]
    mean = sum(settled) / len(settled) if settled else 0.0
    spread = (max(settled) - min(settled)) if settled else 0
    if not settled or not (0.5 * abs(ppm) <= mean * (1 if ppm > 0 else -1) <= 1.5 * abs(ppm)):
        failures.append(f'the correction did not settle near {ppm:+.0f} ppm: mean {mean:+.0f} over {settled}')
    if not os.path.exists(wav):
        return failures + ['no WAV written'], ''
    outages = phone_outages(os.path.join(out, 'phone.pklg'))
    count, excused, worst, checked = clicks(rt, wav)
    # Underruns only where the phone paused (and the one at its end)
    late = int(m.group(5)) if m else 0
    if late > len(outages) + 1:
        failures.append(f'{late} underruns, the phone paused {len(outages)} time(s)')
    if count:
        failures.append(f'{count} click(s) away from underruns, the largest curvature {worst:.3f} '
                        f'(above {CLICK})')
    # The tone itself: its pitch moves with the correction by design, so its
    # presence is checked in the middle only, with the frequency it has there
    rate, channels = rt.read_wav(wav)
    mid = len(channels[0]) // 2
    expected = tuple(((f * (1 + mean * 1e-6), a),) for f, a in rt.TONES)
    tone_notes = []
    for xs, exp in zip(channels, expected):
        ok, block = rt.tone_block(xs[mid:mid + rate // 10], rate, exp)
        tone_notes += block
        if not ok:
            failures.append(f'no tone in the middle: {block[0]}')
    detail = (f'{m.group(2) if m else "?"} packets, drift over the last 30 s: mean {mean:+.0f} ppm, '
              f'range {spread} ppm, {count} clicks over {checked:.1f} s, {late} underrun(s) after {len(outages)} '
              f'pause(s) of the phone ({excused} clicks at them), largest curvature elsewhere {worst:.3f} | '
              f'{", ".join(tone_notes)}')
    return failures, detail
