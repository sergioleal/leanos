// PreSonus Quantum ES 2 case study (EN). Numbers come from docs/AUDIO.md (§12, §15, §22, §25, §26) and out/testes.
const GH = 'https://github.com/sergioleal/leanos';
const doc = (f) => `${GH}/blob/main/docs/${f}`;
export default {
  ey: 'Case study',
  title: 'PreSonus Quantum ES 2: @BEST_MS@ round trip (@BEST_RATE@)',
  desc: 'USB audio round trip with the PreSonus Quantum ES 2 on a Raspberry Pi 500: @BEST_MS@ at best (@BEST_RATE@@BEST_IND@), numbers by rate, trajectory, how it was measured and what is still not.',
  lead: 'USB audio round trip on a Pi 500, with a single interface: what changed, the numbers by sample rate, how it was measured and what is still unexplained.',
  chart: {
    h: 'Lowest round trip, same interface, on each system',
    unit: 'ms',
    lean: 'LeanOS, direct transport, no DSP chain',
    bars: [
      { label: 'Windows, ASIO', v: 4.00 },
      { label: 'Windows, Universal Control', v: 4.444 },
      { label: 'Linux (Raspberry Pi 5, ALSA)', v: 5.60 },
      { label: 'macOS, generic driver', v: 6.583 },
    ],
    alt: 'Horizontal bar chart: LeanOS @BEST_MS@ (@BEST_RATE@) and @BEST48_MS@ (48 kHz), Windows with ASIO 4.00 ms, Windows with Universal Control 4.444 ms, Linux (Raspberry Pi 5, ALSA) 5.60 ms and macOS with the generic driver 6.583 ms.',
    caption: 'Same interface (PreSonus Quantum ES 2), round trip; different computers, settings and methodologies; sources below. LeanOS: direct transport, no DSP chain, user-space rig; best measured value @BEST_MS@ (@BEST_RATE@, guard @BEST_GUARD@@BEST_IND@) and, at 48 kHz, @BEST48_MS@. LeanOS does not yet have a curve by buffer size with the chain on.',
  },
  traj: {
    h: 'The trajectory',
    unit: 'ms',
    bars: [
      { label: 'Original, 2.5 ms lead', v: 3.98 },
      { label: 'Late mode', v: 2.08 },
      { label: 'No load, scheduler fixed', v: 1.71 },
      { label: 'Under load, in the audio thread', v: 1.56 },
      { label: 'User-space rig, best current value (@BEST_RATE@, guard @BEST_GUARD@)', best: true, hl: true },
    ],
    alt: 'Bars: 3.98 ms at the start, 2.08 ms with late mode, 1.71 ms with no load, 1.56 ms under load and @BEST_MS@ as the current best of the user-space rig.',
    note: 'The rows use different instruments, measurement points and loads: the first four are from the kernel; the last is from the user-space rig, direct p50, empty chain.',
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
  rates: {
    h: 'Now: round trip by sample rate',
    intro: 'User-space rig on the regular kernel, empty chain (pass-through, no DSP), screen off. Pi 500 and PreSonus Quantum ES 2 over USB 2.0 high-speed, loopback from main output 1 to input 1, block of one USB microframe (125 µs) at all three rates, p50.',
    h125: '125 microsecond guard: direct, p50',
    h0: 'Zero guard: direct, p50',
    note0: 'The 0 guard was measured with @CLIQUES@ clicks per step and no failures: an indication, not proof; a long run is still to be done.',
    t: 'The full numbers',
    th: ['Rate / block', 'Guard', 'Direct p50 / p99', 'Empty chain p50 / p99', 'Added p50 / p99', 'Errors / underruns / drops'],
    hint: 'indication',
    cond: 'Values in µs. Direct: from the written click to the first return. Empty chain: to the second return, through capture, a chain with no DSP and the rig output. Added: chain minus direct. Sweep of the guard from 1000 µs to 0, @NPASSOS@ valid steps, all stable, with 0 errors, 0 underruns and 0 drops. No NAM, IR or gain has been measured on this path yet.',
    teachH: 'What each rate shows',
    teach: [
      '<b>A higher rate lowers the floor.</b> At guard 0, direct goes from @G0_LIST@; at the 125 µs guard, from @G125_LIST@.',
      '<b>The rig software costs close to zero.</b> At guard 0: chain and write call up to 1 µs; block wait 57 to 72 µs; loop software 0 to 7 µs (p50), in the #0175 breakdown.',
      '<b>Most of the time is in USB and the Quantum.</b> The part from the write to the second return (queue, USB, hardware and back) measures 1627, 1499 and 1253 µs at 48, 96 and 192 kHz, out of a total of 1749, 1500 and 1375 µs (#0175 breakdown).',
      '<b>The block is one 125 µs microframe at all three rates</b>, with packets of 6–7, 12–13 and 24–25 frames. At all three, the chain p50 drops 125 µs at each guard step (#0175 sweep).',
      '<b>Rates.</b> The Quantum clock accepts 44.1, 48, 88.2, 96, 176.4 and 192 kHz; LeanOS switches the rate at run time and runs up to 192 kHz.',
    ],
    caveat: 'Values depend on the setup (hardware, cable, port, screen off). Quantum ES 2 on @BEST_XHCI@, port @BEST_PORTA@. Package of the best value: @BEST_PACOTE@.',
    alt: { g125: 'Bars of direct p50 with 125 µs guard:', g0: 'Bars of direct p50 with zero guard:' },
  },
  sections: [
    { h: 'The problem', html: `<p>Write samples on a Raspberry Pi 500, send them through a USB Audio Class 2 interface and read them back: main output 1 wired to input 1, in loopback. The time between writing and reading is the round trip.</p>` },
    { h: 'What LeanOS does on this path', html: `<ul class="list">
<li><b>Core 3 reserved.</b> Only the audio thread runs there; the rest of the system uses the other three.</li>
<li><b>Tick off on that core</b> while the low-latency mode is on.</li>
<li><b>Polling.</b> The thread spins on the xHCI event ring, without sleeping and without going through the scheduler.</li>
<li><b>125 µs packets.</b> The lead is one packet, one USB microframe.</li>
<li><b>Write aligned to the microframe.</b> The output is written right after the input packet arrives; without this alignment, the measured phase jitter is 116 µs.</li></ul>` },
    { h: 'How we measure', html: `<p>Two instruments, on the same stream start. The <b>aligned click</b>: the kernel writes a short click on the microframe and measures when it comes back, on core 3. The <b>continuous signal</b>: 600 windows per minute, to compare repeatability. The offset between the two (153 to 237 µs) changes from start to start and is only reported.</p>
<p>Result: jitter of <b>3 to 6 µs per minute</b> within a run. Between runs the plateau moves in <b>125 µs steps</b>: 1513 to 1763 µs, and 1888 µs once; after restarts, 1638 and 1639 µs.</p>`, steps: true },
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
    colHead: ['Buffer (samples)', 'Windows, ASIO', 'Windows, Universal Control 4.3.2.1', 'Linux (Raspberry Pi 5, ALSA)', 'macOS, generic driver'],
    colSrc: ['RMmedia, Dec 2024', 'DAWbench, Jan 2025', 'PiPedal, Nov 2025', 'Gearspace'],
    leanosRow: 'LeanOS (no configurable buffer): @BEST48_MS@ at 48 kHz, best measured case (guard @BEST48_GUARD@@BEST48_IND@); overall best @BEST_MS@ (@BEST_RATE@).',
    caption: 'Same interface; different computers, settings and methodologies; not a controlled comparison. LeanOS has no configurable buffer the way a DAW driver does. Round trip at 48 kHz in ms; "xrun" where the source records a failure. The RMmedia post does not name the tool; the PiPedal one uses <code>pipedal_latency_test</code>. The DAWbench values (RTL calculated by the utility, Windows 10 x64) are on page 15 of the Jan 2025 PDF, which does not state the sample rate. For macOS (Gearspace) only the two sizes whose source was checked are shown.',
    t2: 'Latency by buffer size',
    chartAlt: 'Line chart: round-trip latency in ms by buffer size from 16 to 512 samples for Windows (RMmedia and DAWbench), Linux (Raspberry Pi 5, ALSA) and macOS, with LeanOS as a horizontal line at the best measured value at 48 kHz.',
    chartCap: 'Horizontal axis: buffer size in samples, evenly spaced between the published points. LeanOS has no configurable buffer and appears as a horizontal line, measured as direct transport with no DSP chain; it does not yet have a curve by buffer size with the chain on. Each curve has its own methodology.',
    leg: { win: 'Windows, ASIO (RMmedia)', daw: 'Windows, Universal Control (DAWbench)', pi: 'Linux (Raspberry Pi 5, ALSA; PiPedal)', mac: 'macOS, generic driver (Gearspace)', leanos: 'LeanOS (direct transport, no DSP chain)' },
    t5: 'When the smaller buffer still gives xruns',
    stab: 'On the Raspberry Pi 5 with ALSA, the source records an xrun at the 16-sample buffer; the table shows the lowest stable value per buffer. In LeanOS the lead is fixed, one 125 µs packet, and there were two 30-minute runs with no drops, errors or underruns (AUDIO.md).',
  },
};
