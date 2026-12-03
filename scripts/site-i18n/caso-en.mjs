// PreSonus Quantum ES 2 case study (EN). Numbers come from docs/AUDIO.md (§12, §15, §22, §25, §26) and out/testes.
const GH = 'https://github.com/sergioleal/leanos';
const doc = (f) => `${GH}/blob/main/docs/${f}`;
export default {
  ey: 'Case study',
  title: 'PreSonus Quantum ES 2: from 3.98 ms to 1.56 ms',
  desc: 'USB audio round trip with the PreSonus Quantum ES 2 on a Raspberry Pi 500: trajectory, what made the difference, how it was measured and what is still not.',
  lead: 'USB audio round trip on a Pi 500, with a single interface: what changed, how it was measured and what is still unexplained.',
  chart: {
    h: 'Lowest round trip at 48 kHz, same interface, on each system',
    unit: 'ms',
    bars: [
      { label: 'LeanOS', v: 1.514, mark: 1.639, markText: 'plateau after restarts: 1.639 ms', hl: true },
      { label: 'Windows, ASIO', v: 4.00 },
      { label: 'Raspberry Pi 5, ALSA', v: 5.60 },
    ],
    alt: 'Horizontal bar chart: LeanOS 1.514 ms (1.639 ms plateau after restarts), Windows with ASIO 4.00 ms, Raspberry Pi 5 with ALSA 5.60 ms.',
    caption: 'Same interface (PreSonus Quantum ES 2), 48 kHz, round trip; different computers, settings and methodologies; sources below.',
  },
  traj: {
    h: 'The trajectory',
    unit: 'ms',
    bars: [
      { label: 'Original, 2.5 ms lead', v: 3.98 },
      { label: 'Late mode', v: 2.08 },
      { label: 'No load, scheduler fixed', v: 1.71 },
      { label: 'Under load, in the audio thread', v: 1.56, hl: true },
    ],
    alt: 'Bars: 3.98 ms at the start, 2.08 ms with late mode, 1.71 ms with no load, 1.56 ms under load.',
    note: 'The last two rows use different measurement points and loads; the 0.15 ms difference (about one packet) cannot be attributed to the instrument alone.',
  },
  steps: {
    unit: 'ms',
    bars: [
      { label: 'Plateau 1', v: 1.513 },
      { label: 'Plateau 2', v: 1.639, hl: true },
      { label: 'Plateau 3', v: 1.763 },
      { label: 'Plateau 4 (rare)', v: 1.888 },
    ],
    alt: 'Bars of the round-trip plateaus between starts: 1.513, 1.639, 1.763 and 1.888 ms, in 125 microsecond steps.',
  },
  sections: [
    { h: 'The problem', html: `<p>Write samples on a Raspberry Pi 500, send them through a USB Audio Class 2 interface and read them back: main output 1 wired to input 1, in loopback. The time between writing and reading is the round trip. The project's acceptance target is a median below 2 ms, low jitter and no drops.</p>` },
    { h: 'What made the difference', html: `<ul class="list">
<li><b>Core 3 reserved.</b> Only the audio thread runs there; the rest of the system uses the other three.</li>
<li><b>Tick off on that core</b> while the low-latency mode is on.</li>
<li><b>Polling.</b> The thread spins on the xHCI event ring, without sleeping and without going through the scheduler.</li>
<li><b>125 µs packets.</b> The lead is one packet, one USB microframe.</li>
<li><b>Write aligned to the microframe.</b> The output is written right after the input packet arrives; this removed about 116 µs of phase jitter.</li></ul>` },
    { h: 'How we measure', html: `<p>Two instruments, on the same stream start. The <b>aligned click</b>: the kernel writes a short click on the microframe and measures when it comes back, on core 3. The <b>continuous signal</b>: 600 windows per minute, to compare repeatability. The offset between the two (153 to 237 µs) changes from start to start and is only reported.</p>
<p>Result: jitter of <b>3 to 6 µs per minute</b> within a run (1 to 3 µs in 10 s windows in the start rounds). Between runs the plateau moves in <b>125 µs steps</b>: 1513 to 1763 µs, and 1888 µs once; after restarts, 1638 and 1639 µs.</p>`, steps: true },
    { h: 'Stability', html: `<p>Two <b>30-minute</b> runs with no drops, errors or underruns; P99.9 at 2000 µs, at the 2.0 ms limit and not below.</p>
<p>Restarting the stream under load used to take <b>217 s</b>: the audio thread and the restart contended for the same lock, which has no queue. With the lock released during the restart, it dropped to <b>125 ms</b> (1 ms in the kernel).</p>` },
    { h: 'What did not work and what is not measured', html: `<p>Two experiments to reproduce the first start's 1514 µs plateau had no effect: restarting the endpoints (B) and clearing the event ring (C). The cause of the plateaus is still unexplained.</p>
<p>Not measured: latency with NAM and IR in the chain (DSP arrives in stages), other interfaces and external analog latency. This is the case of <b>one</b> interface.</p>` },
    { h: 'Context: published values for the same interface', ctx: true },
    { h: 'How to reproduce', html: `<p>Hardware: Raspberry Pi 500, PreSonus Quantum ES 2 over USB, cable from main output 1 to input 1. Test plans and results are in <a href="${doc('AUDIO.md')}">AUDIO.md</a> (documentation in Portuguese), with the code in the <a href="${GH}">repository</a>. The results apply to that setup.</p>` },
  ],
  ctx: {
    intro: 'Third-party numbers for the same interface at 48 kHz, as context only. Each source uses its own tool, computer and setup, and a DAW driver has a configurable buffer; LeanOS does not.',
    t1: 'Table by buffer size',
    colHead: ['Buffer (samples)', 'Windows, ASIO', 'Windows, Universal Control 4.3.2.1', 'Raspberry Pi 5, ALSA', 'macOS, generic driver'],
    colSrc: ['RMmedia, Dec 2024', 'DAWbench, Jan 2025', 'PiPedal, Nov 2025', 'Gearspace'],
    leanosRow: 'LeanOS (no configurable buffer): 1.514 ms best case; 1.639 ms plateau after restarts.',
    caption: 'Same interface; different computers, settings and methodologies; not a controlled comparison. LeanOS has no configurable buffer the way a DAW driver does. Round trip at 48 kHz in ms; "xrun" where the source records a failure. The RMmedia post does not name the tool; the PiPedal one uses <code>pipedal_latency_test</code>. The Gearspace values (macOS, page 224) and the DAWbench ones (Jan 2025 PDF, page 15) were brought by the project from its research; when this page was checked, Gearspace answered 403 and the DAWbench PDF could not be located.',
    t2: 'Latency by buffer size',
    chartAlt: 'Line chart: round-trip latency in ms by buffer size from 16 to 512 samples for Windows (RMmedia and DAWbench), Raspberry Pi 5 and macOS, with LeanOS as a horizontal line at 1.5 ms.',
    chartCap: 'Horizontal axis: buffer size in samples, evenly spaced between the published points. LeanOS has no configurable buffer and appears as a horizontal line. Each curve has its own methodology.',
    leg: { win: 'Windows, ASIO (RMmedia)', daw: 'Windows, Universal Control (DAWbench)', pi: 'Raspberry Pi 5, ALSA (PiPedal)', mac: 'macOS, generic driver (Gearspace)', leanos: 'LeanOS' },
    t3: 'Where the difference comes from',
    explain: 'In a DAW driver, the round trip adds the input buffer, the output buffer, USB transport, the AD/DA converters and the driver safety margin. The buffer part can be computed: N samples at 48 kHz is N/48 ms per side, 2N/48 ms for both.',
    th3: ['System', 'Buffer', 'Buffer, both sides', 'Published', 'Remainder'],
    hyp: 'The remainder gathers transport, converters and driver margin; the split between them was not measured. Hypothesis: the interface converter floor is common to every system. In the macOS values the remainder is the same, 5.25 ms, at the four published sizes.',
    leanosExp: 'In LeanOS the USB packets are 125 µs and the lead is one packet. The 1.6 ms plateau is, for the most part, the remainder: the interface hardware accounts for about 1.5 ms by extrapolation (an estimate in AUDIO.md, not measured directly).',
    order: 'In order of magnitude, the lowest LeanOS value sits a little over a third to a little over a quarter of the lowest Windows and Raspberry Pi 5 values published above, in different setups. The result comes from an architecture specialized for one task (reserved core, no tick, polling), not from general superiority.',
    t4: 'What would change the result',
    changes: [
      'Larger buffer sizes in DAW drivers: the curves rise with the buffer.',
      'The manufacturer driver on macOS instead of the generic one.',
      'Other interfaces: every value on this page applies only to the Quantum ES 2.',
      'External analog measurement, which includes the converters end to end.',
      'An equivalent measurement on the author\'s Windows machine with RTL Utility (the tool DAWbench uses; main output 1 to input 1, direct monitoring off, buffers of 16, 32, 64 and 128 at 48 kHz): a future item, no date.' ],
    t5: 'When the smaller buffer still gives xruns',
    stab: 'On the Raspberry Pi 5 with ALSA, the 16-sample buffer gave xruns in every configuration the source reports; the lowest stable value per buffer is what goes in the table. Stability is part of the number. In LeanOS the lead is fixed, one 125 µs packet, and holding it was tested: two 30-minute runs with no drops, errors or underruns. What sustains it is the reserved core, polling without the scheduler, the tick off on that core and the restart lock released (AUDIO.md).',
  },
};
