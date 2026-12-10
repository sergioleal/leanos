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
    lean: 'InscenityOS, direct transport, no DSP chain',
    prov: { label: 'InscenityOS, direct transport, no DSP chain (192 kHz), 10-minute soak, 1 run', v: 1.036 },
    bars: [
      { label: 'Windows, ASIO', v: 4.00 },
      { label: 'Windows, Universal Control', v: 4.444 },
      { label: 'Linux (Raspberry Pi 5, ALSA)', v: 5.60 },
      { label: 'macOS, generic driver', v: 6.583 },
    ],
    alt: 'Horizontal bar chart: InscenityOS @BEST_MS@ (@BEST_RATE@) and @BEST48_MS@ (48 kHz), the 1.036 ms (10-minute soak at 192 kHz, empty chain), Windows with ASIO 4.00 ms, Windows with Universal Control 4.444 ms, Linux (Raspberry Pi 5, ALSA) 5.60 ms and macOS with the generic driver 6.583 ms.',
    caption: 'Same interface (PreSonus Quantum ES 2), round trip; different computers, settings and methodologies; sources below. InscenityOS: direct transport, no DSP chain, user-space rig; best measured value @BEST_MS@ (@BEST_RATE@, guard @BEST_GUARD@@BEST_IND@) and, at 48 kHz, @BEST48_MS@. InscenityOS does not yet have a curve by buffer size with the chain on. Method of the 1.036 ms: 10-minute soak at 192 kHz, empty chain, loopback, n = 3001, 1 run, package #0242, 10 Dec 2026 (the lowest p50 of the 20 starts of the same package was 1.161 ms); it is not the latency of a processed chain and not a guaranteed value. The InscenityOS round trip is measured by us; the others are third-party values, with different methods.',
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
    note: 'The rows use different instruments, measurement points and loads: the first three are from the user-space loop on the regular kernel, the fourth is inside the audio thread and the last is from the user-space rig, direct p50, empty chain (AUDIO.md, TAXAS_CONSOLIDADO.md).',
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
    note0: 'The 0 guard was measured with @CLIQUES@ clicks per step and no failures: that is measured data; saying the plateau is reproducible is a hypothesis, supported by the packages and clicks in each table row.',
    t: 'The full numbers',
    th: ['Rate / block', 'Guard', 'Direct p50 / p99', 'Empty chain p50 / p99', 'Added p50 / p99', 'Errors / underruns / drops'],
    hint: 'hypothesis',
    cond: 'Values in µs. Direct: from the written click to the first return. Empty chain: to the second return, through capture, a chain with no DSP and the rig output. Added: chain minus direct. At each rate and guard, the row is from the most recent package (@PACOTE_TABELA@); the lowest measured value, from #0175, is in the highlight. Sweep of the guard from 1000 µs to 0, @NPASSOS@ valid steps, all stable, with 0 errors, 0 underruns and 0 drops. No NAM, IR or gain has been measured on this path yet.',
    teachH: 'What each rate shows',
    teach: [
      '<b>A higher rate lowers the floor.</b> At guard 0, direct goes from @G0_LIST@; at the 125 µs guard, from @G125_LIST@.',
      '<b>The rig software costs close to zero.</b> At guard 0: chain and write call up to @DEC_CADEIA_MAX@ µs; block wait @DEC_ESPERA@ µs; loop software @DEC_SW@ µs (p50, breakdown of package @DEC_PACOTE@).',
      '<b>Most of the time is in USB and the Quantum.</b> The part from the write to the second return (queue, USB, hardware and back) measures @DEC_ESCRITA@ µs at 48, 96 and 192 kHz, out of a total of @DEC_TOTAL@ µs (package @DEC_PACOTE@).',
      '<b>The block is one 125 µs microframe at all three rates</b>, with packets of 6–7, 12–13 and 24–25 frames. At all three, the chain p50 drops 125 µs at each guard step (#0175 sweep).',
      '<b>Rates.</b> The Quantum clock accepts 44.1, 48, 88.2, 96, 176.4 and 192 kHz; InscenityOS switches the rate at run time and runs up to 192 kHz.',
    ],
    caveat: 'Values depend on the setup (hardware, cable, port, screen off). Quantum ES 2 on @BEST_XHCI@, port @BEST_PORTA@. Package of the best value: @BEST_PACOTE@.',
    alt: { g125: 'Bars of direct p50 with 125 µs guard:', g0: 'Bars of direct p50 with zero guard:' },
  },
  overview: {
    h: 'Overview',
    html: `<p>The PreSonus Quantum ES 2 is a USB audio interface. Here it is connected to a Raspberry Pi 500 running InscenityOS: main output 1 is cabled to input 1, and what is measured is how long a sample takes to go out and come back. The best measured value is <b>@BEST_MS@</b> at @BEST_RATE@@BEST_IND@, and <b>@BEST48_MS@</b> at 48 kHz@BEST48_IND@.</p>
<p>For a player, this round trip is the delay between the gesture and the sound heard when monitoring through the computer: the lower it is, the closer the sound comes to the hand. For a system builder, it is the measurement that says how much of the delay comes from software and how much from USB and the interface hardware. Every number here has a package and date of origin, and values for other systems are only those published by third parties, with a source.</p>`,
  },
  sections: [
    { h: '1. The problem: round-trip latency', html: `<p>When you play an instrument and hear it through the computer, the sound goes through three stages: it enters the interface, is processed by the computer and returns to the interface output. The sum of those times is the round-trip latency. The larger it is, the harder it is to play in time.</p>
<p>With the same interface, values published by third parties on other systems range from 4.00 to 6.583 ms (the context section further down gives each source). The goal of InscenityOS on this path is to measure how far the system can lower that time and whether the audio stays free of failures while doing so: so, along with time, the measurement records errors, underruns (the output ran out of data in time) and drops (samples that did not arrive).</p>` },
    { h: '2. The equipment and the setup', html: `<ul class="list">
<li><b>Computer:</b> Raspberry Pi 500, with InscenityOS on the regular kernel, one boot per measurement.</li>
<li><b>Interface:</b> PreSonus Quantum ES 2, USB Audio Class 2, USB 2.0 high-speed, on controller @BEST_XHCI@, port @BEST_PORTA@. The keyboard is on another controller (usb1, xhci1, port 2).</li>
<li><b>Wiring:</b> loopback, cable from main output 1 to input 1.</li>
<li><b>Rig screen off</b> during the measurement, and a warm-up lap before counting.</li></ul>
<p>How InscenityOS handles audio on this path:</p>
<ul class="list">
<li><b>Core 3 reserved.</b> Only the audio thread runs there; the rest of the system uses the other three.</li>
<li><b>Tick off on that core</b> while low-latency mode is on.</li>
<li><b>Polling.</b> The thread spins on the xHCI event ring, without sleeping and without going through the scheduler.</li>
<li><b>125 µs packets.</b> The lead is one packet, one USB microframe.</li>
<li><b>Write aligned to the microframe.</b> The output is written right after the input packet arrives; without that alignment, the measured phase jitter is 116 µs.</li></ul>` },
    { h: '3. The method: how we measure', html: `<p>The measurement uses a short <b>click</b> written to the output. The rig measures the time until the click comes back through the input. There are two reading points:</p>
<ul class="list">
<li><b>Direct:</b> from the written click to the first return.</li>
<li><b>Chain:</b> from the first to the second return, through capture, an <b>empty chain</b> (pass-through, no DSP) and the rig output.</li>
<li><b>Added:</b> chain minus direct, click by click.</li></ul>
<p><b>p50 and p99.</b> p50 is the middle value: half the clicks were below it. p99 is the value below which 99% of the clicks fell; with few clicks per step, p99 is practically the maximum.</p>
<p><b>Block.</b> Audio moves in blocks of one USB microframe, 125 µs, at all three rates: 6, 12 and 24 frames at 48, 96 and 192 kHz.</p>
<p><b>Guard.</b> It is the slack time the audio waits before entering the output queue. The <b>sweep</b> starts at 1000 µs and goes down in 125 µs steps to 0, with 4 s and 17 clicks per step, at each rate: @NPASSOS@ valid steps in total, counting the fixed 60 s runs of #0176 (@CLIQUES_MAX@ clicks per point, guards 0 and 125 µs).</p>
<p><b>Valid, data and hypothesis.</b> A step only counts if it was stable and had 0 errors, 0 underruns and 0 drops; a missing measurement shows as N/A, never as 0. The measured number is <b>data</b>. Reading it as a reproducible plateau is always a <b>hypothesis</b>; each measurement carries what supports it, such as the packages where it was stable and the clicks in the run.</p>` },
    { h: '4. The path so far', traj: true, html: `<p>In order, only with what was measured and documented:</p>
<ul class="list">
<li><b>Start.</b> With a 2.5 ms lead, the round trip was 3.98 ms, measured by the <code>audio lat</code> command.</li>
<li><b>Late mode.</b> The output queue started to hold 32 silence packets at all times, and only the guard is delay. The median went to 2.08 ms.</li>
<li><b>Scheduler fixed.</b> Without load, 1.71 ms, with late mode stable down to the 125 µs guard and 0 drops.</li>
<li><b>Inside the audio thread.</b> Under load, 1.56 ms. That measurement leaves out the syscall entry and exit cost and the delay of the user-space loop scheduler; the difference from 1.71 ms is 0.15 ms, about one packet.</li>
<li><b>Stability.</b> Two 30-minute tests with no drop, error or underrun. Restarting the stream under load took 217 s, because the audio thread and the restart competed for the same lock; with the lock released during the restart, it dropped to 125 ms.</li>
<li><b>The screen inside the audio loop.</b> In the user-space rig, the screen was redrawn inside the loop: each draw costs about 1.67 ms on the Pi and leaves a step of 1.1 to 1.2 ms every 500 ms. Without the screen, direct was 1.73 to 1.83 ms (package #0169).</li>
<li><b>The sweep accumulated input.</b> Between steps the rig sat idle, and the next adjustment read the accumulated capture all at once, up to the 384-frame ceiling (8 ms with blocks of 6). Hence the 9.6 to 10.4 ms of packages #0166 and #0167, which are not valid. Fixed in #0169: the capture is discarded at the start of each step, outside the measurement.</li>
<li><b>Higher rates.</b> At 96 kHz in the rig kernel, direct transport gave 2.8 to 3.1 ms, with spikes of 200 to 300 ms and errors. By the user's decision, the 192 kHz test moved to user space, on the regular kernel: the rate switches at run time, the interface clock confirms the requested rate and all three rate steps closed with 0 errors and 0 underruns (#0175).</li>
<li><b>The floor drops with the rate.</b> At guard 0, direct goes from @G0_LIST@.</li></ul>
<p>Between one start and another, the plateau shifts in <b>125 µs steps</b>: from 1513 to 1763 µs, 1888 µs in one case, and 1638 and 1639 µs on restarts; within a start, jitter is 3 to 6 µs per minute. The cause of those plateaus remains unexplained: two experiments to reproduce the 1514 µs plateau of the first start (restarting the endpoints and zeroing the event ring) had no effect.</p>`, steps: true },
    { h: '5. What the result means', html: `<p>At guard 0, the breakdown of package @DEC_PACOTE@ (p50) shows where the time goes:</p>
<ul class="list">
<li><b>The rig software costs close to zero:</b> the chain and the write call add up to @DEC_CADEIA_MAX@ µs and the loop software is @DEC_SW@ µs. The block wait is @DEC_ESPERA@ µs, at most one microframe.</li>
<li><b>The rest is USB and hardware:</b> the part from the write to the second return (queue, USB, interface hardware and back) measures @DEC_ESCRITA@ µs at 48, 96 and 192 kHz, out of a total of @DEC_TOTAL@ µs.</li>
<li><b>The guard is pure time in the output queue:</b> at all three rates, the chain p50 drops 125 µs at each guard step.</li></ul>
<p>For a player, what the result shows is that software is no longer the big part of the delay on this path. For a builder, the ways the documentation points to from here down are fewer microframes between the write and the output (the guard is already at 0), a higher rate and another device.</p>` },
    { h: '6. Limits and next steps', html: `<p>What this result does not cover:</p>
<ul class="list">
<li>It is the case of <b>one</b> interface, one port, one loopback cable and an empty chain.</li>
<li>The highlighted value (@BEST_MS@, guard @BEST_GUARD@) is the <b>lowest measured</b>, not a guaranteed value. Stability repeated: 17 clicks per step in the #0175 sweep and a fixed 60 s run with @CLIQUES_MAX@ clicks per point in #0176, with no error, underrun or drop. The plateau, however, shifts in 125 µs steps each time the stream is opened: at the same point, direct was @BEST_VAR@.</li>
<li>Latency with NAM, IR or gain on this path has not been measured yet (DSP comes in stages), nor external analog latency, nor other interfaces.</li></ul>
<p>Next steps, which are not results yet:</p>
<ul class="list">
<li>Long runs under CPU load at guard 0 (the 60 s runs without load were already done in #0176).</li>
<li>Variable block size (documented in <a href="${doc('DSP_BLOCO_VARIAVEL.md')}">DSP_BLOCO_VARIAVEL.md</a>).</li>
<li>Fractional rates: the interface clock accepts 44.1, 88.2 and 176.4 kHz, which are not in this package's table.</li>
<li>DSP on the path (gain, NAM, IR), measured at each stage.</li></ul>` },
    { h: 'Context: published values for the same interface', ctx: true },
    { h: '7. How to reproduce, and sources', html: `<p>Hardware: Raspberry Pi 500, PreSonus Quantum ES 2 over USB, cable from main output 1 to input 1. The results hold for that set. Sources, in Portuguese, in the <a href="${GH}">repository</a>:</p>
<ul class="list">
<li><a href="${doc('resultados_quantum.json')}">resultados_quantum.json</a>: one record per step, where the numbers of this page come from (package of the best value: @BEST_PACOTE@).</li>
<li><a href="${doc('TAXAS_CONSOLIDADO.md')}">TAXAS_CONSOLIDADO.md</a>: the method, the tables by rate and the breakdown.</li>
<li><a href="${doc('RIG.md')}">RIG.md</a>: the user-space rig, the screen and sweep fixes (§13.10) and the high rates (§13.11).</li>
<li><a href="${doc('AUDIO.md')}">AUDIO.md</a>: the kernel history, late mode and stability.</li></ul>` },
  ],
  ctx: {
    intro: 'Third-party numbers for the same interface at 48 kHz, as context only. Each source uses its own tool, computer and setup, and a DAW driver has a configurable buffer; InscenityOS does not.',
    t1: 'Table by buffer size',
    colHead: ['Buffer of the other systems (samples)', 'Windows, ASIO', 'Windows, Universal Control 4.3.2.1', 'Linux (Raspberry Pi 5, ALSA)', 'macOS, generic driver'],
    colSrc: ['RMmedia, Dec 2024', 'DAWbench, Jan 2025', 'PiPedal, Nov 2025', 'Gearspace'],
    leanosRow: 'InscenityOS (no configurable buffer): @BEST48_MS@ at 48 kHz, best measured case (guard @BEST48_GUARD@@BEST48_IND@); overall best @BEST_MS@ (@BEST_RATE@).',
    caption: 'Same interface; different computers, settings and methodologies; not a controlled comparison. InscenityOS has no configurable buffer the way a DAW driver does. Round trip at 48 kHz in ms; "xrun" where the source records a failure. The RMmedia post does not name the tool; the PiPedal one uses <code>pipedal_latency_test</code>. The DAWbench values (RTL calculated by the utility, Windows 10 x64) are on page 15 of the Jan 2025 PDF, which does not state the sample rate. For macOS (Gearspace) only the two sizes whose source was checked are shown.',
    t2: 'Latency by buffer size',
    chartAlt: 'Line chart: round-trip latency in ms by buffer size from 16 to 512 samples for Windows (RMmedia and DAWbench), Linux (Raspberry Pi 5, ALSA) and macOS, with InscenityOS as a horizontal line at the best measured value at 48 kHz.',
    chartCap: 'Horizontal axis: buffer size in samples, evenly spaced between the published points. InscenityOS has no configurable buffer and appears as a horizontal line, measured as direct transport with no DSP chain; it does not yet have a curve by buffer size with the chain on. Each curve has its own methodology.',
    leg: { win: 'Windows, ASIO (RMmedia)', daw: 'Windows, Universal Control (DAWbench)', pi: 'Linux (Raspberry Pi 5, ALSA; PiPedal)', mac: 'macOS, generic driver (Gearspace)', leanos: 'InscenityOS (direct transport, no DSP chain)' },
    t5: 'When the smaller buffer still gives xruns',
    stab: 'The 16 to 512 sample buffers are those of the other systems, configurable in the driver; they are not the InscenityOS configuration. On the Raspberry Pi 5 with ALSA (PiPedal, third-party data, not InscenityOS), the source records an xrun at the 16-sample buffer; the table shows the lowest stable value per buffer. In InscenityOS the block is one USB microframe, 125 µs (6, 12 and 24 samples at 48, 96 and 192 kHz), and there were two 30-minute runs with no drops, errors or underruns (AUDIO.md).',
  },
};
