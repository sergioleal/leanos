// Case study: 4 neural nets + 4 IR convolutions in series, one thread. EN.
// Source: package #0245 (out/testes/20261210-191858/mt48x96_hist/boot_A, degraus.csv of r48p1proc, r48p2proc, r96p1proc, r96p2proc) and the Lab analysis of that harvest. Measured data; readings are hypotheses.
const tb = (head, rows) => `<div class="tbl"><table><thead><tr>${head.map((h) => `<th>${h}</th>`).join('')}</tr></thead><tbody>${rows.map((r) => `<tr>${r.map((c, i) => (i ? `<td>${c}</td>` : `<td><b>${c}</b></td>`)).join('')}</tr>`).join('')}</tbody></table></div>`;
const T1 = tb(['4 chains in series (4 NAM + 4 IR)', 'Pass 1', 'Pass 2'], [
  ['Round trip p50, 96 kHz transport with the chain at 48 kHz', '1624 µs', '1499 µs'],
  ['Round trip p99.9, 96 kHz transport with the chain at 48 kHz', '1750 µs', '1625 µs'],
  ['Round trip p50, everything at native 48 kHz', '1874 µs', '1750 µs'],
  ['Round trip p99.9, everything at native 48 kHz', '1876 µs', '1875 µs'],
  ['Mean cost per 125 µs block, 96 kHz / 48 kHz', '46.21 µs / 45.73 µs', '46.20 µs / 45.58 µs'],
  ['Blocks over 125 µs out of 240000, 96 kHz / 48 kHz', '1671 / 16', '1580 / 12'],
  ['Losses, underruns, errors, integrity', '0, 0, 0, OK', '0, 0, 0, OK'],
]);
export default {
  card: { h: '4 NAM + 4 IR in series, one thread', n: '1.5 to 1.6 ms', t: 'round trip with processed output on the Quantum (USB), about 46 µs per 125 µs block; about 0.7% of late blocks at 96 kHz. Provisional: 1 boot, 2 passes.', go: 'Read the case study' },
  cta: 'Case study: 4 NAM + 4 IR in series',
  charts: { chains: { n1: '1 NAM', n2: '2 chains in series', n4: '4 chains in series' }, a: 'Native 48 kHz', b: '96 kHz, chain at 48 kHz', unit: 'µs', p: 'pass', late: 'blocks', budget: 'of the 125 µs block',
    h1: 'Round trip p50 by number of chains in series',
    f1: 'Preliminary results: 1 boot, 2 passes, 147 clicks per pass; processed output, p50 in steps of 125 µs (the click clock resolution). Each pass is shown separately, with no averaging: the value depends on the 125 µs USB step drawn at each stream start. Bars start at zero.',
    h2: 'Mean cost per block against the 125 µs deadline', f2: 'Mean cost in µs per 125 µs block (48 kHz: 6-frame block; 96 kHz: 12-frame block). The full bar is the block deadline, 125 µs; on the right, the fraction of the deadline at 96 kHz. 1 boot; bars start at zero.',
    h3: 'Late blocks (over 125 µs) with 4 chains in series', f3: 'Out of 240000 blocks per pass; 1 boot. At 48 kHz, about 0.006% of blocks; at 96 kHz, about 0.7%. No losses. The cause was not investigated.' },
  ey: 'Case study',
  title: '4 neural nets and 4 convolutions in series, in one thread: round trip of 1.5 to 1.6 ms',
  desc: 'Four NAM and four IR in series, in one processing thread, with the PreSonus Quantum ES 2: round trip of 1.499 to 1.624 ms, a cost of about 46 µs per 125 µs block and about 0.7% of late blocks. Provisional measurement, 1 boot.',
  lead: 'How much chain runs within a 1.5 to 1.6 ms round trip? Here, four neural networks (NAM) and four impulse-response convolutions (IR) in series, in one thread, and what that costs per block.',
  sections: [
    { h: 'Summary: what was measured', open: true, html: `<p class="note"><b>Provisional:</b> 1 boot, 2 passes, 147 clicks per pass, processed output. The numbers are measured data; the readings are hypotheses.</p>
<p>Four neural networks (NAM) and four IR convolutions, in series, run in one processing thread, gave a <b>round trip of 1.499 to 1.624 ms (1.5 to 1.6 ms)</b> on the PreSonus Quantum ES 2, with USB transport at 96 kHz and the chain at 48 kHz (p50 of 1624 µs and 1499 µs in the two passes; p99.9 of 1750 µs and 1625 µs). With everything at native 48 kHz, the p50 was 1874 µs and 1750 µs.</p>
<p>The mean cost was about <b>46 µs per 125 µs block</b> (about 37% of the block deadline). <b>There were late blocks:</b> about 0.7% of blocks at 96 kHz (1671 and 1580 out of 240000) and about 0.006% at 48 kHz (16 and 12). Losses, underruns and errors: 0, with integrity OK in both passes.</p>
<p>The two passes gave different values (1.499 and 1.624 ms): the difference is one 125 µs USB step, drawn at each stream start. That is why the result is a range, and 3 boots were requested to see how it behaves.</p>
{{CH1}}
${T1}` },
    { h: 'The scenario measured', html: `<ul class="list">
<li><b>Processing:</b> 4 chains in series, each with 6 plugins (gate, gain, NAM, IR, equalizer and delay): <b>4 NAM, 4 IR, 24 plugins</b>, the output of one feeding the next.</li>
<li><b>One thread:</b> processing runs in a single thread, with no fixed affinity, on kernel cores 0 to 2; USB IO is on core 3. The Raspberry Pi 500 has 4 Cortex-A76 cores and this measurement uses one processing thread.</li>
<li><b>Interface:</b> a commercial USB interface, the PreSonus Quantum ES 2 (enumerated as high-speed, USB 2.0, by the Pi 500 xHCI), in loopback (main output 1 to input 1), late mode.</li>
<li><b>Rate:</b> USB transport at 96 kHz with the chain at 48 kHz is the configuration of this measurement; the comparison between rates is in the <a href="@/caso-multitaxa/">multirate case study</a>.</li>
</ul>` },
    { h: 'How it was measured', html: `<ul class="list">
<li><b>Threshold round trip</b> at the chain's output click, measured on the Quantum, with <b>processed</b> output (the chain processes the signal and the output carries the result). It is the round trip up to the USB, not the latency of an isolated chain.</li>
<li><b>p50 per pass,</b> in steps of 125 µs (the click clock resolution), 147 clicks per pass, 2 passes, 1 boot.</li>
<li><b>Cost per block:</b> mean cost in µs per 125 µs block (at 48 kHz, 6-frame block; at 96 kHz, 12-frame block) and late blocks (over 125 µs) out of 240000.</li>
</ul>` },
    { h: 'Cost per block and late blocks', html: `{{CH2}}{{CH3}}
<p>The mean cost grows with the number of chains: 8.52 µs (1 NAM), 21.24 µs (2 chains) and 45.73 µs (4 chains) at 48 kHz in pass 1, and 9.31, 21.79 and 46.21 µs at 96 kHz. With 4 chains the cost p99.9 was 124.8 µs at 48 kHz and 125.5 µs at 96 kHz, close to the 125 µs deadline, and that is where the late blocks appear. <b>It is not "no late blocks":</b> at 96 kHz they were about 0.7% of blocks. The cause of the increase from 16 and 12 to 1671 and 1580 was not investigated.</p>` },
    { h: 'Caveats', html: `<ul class="list">
<li><b>Provisional:</b> 1 boot and 2 passes. 3 boots were requested.</li>
<li><b>A range, not a single value:</b> 1.499 and 1.624 ms. The 125 µs USB step is drawn at each stream start, and the value depends on it. Hypothesis; test: the 3 boots.</li>
<li><b>Late blocks exist</b> with 4 chains: about 0.7% at 96 kHz.</li>
<li><b>"One thread" is not "one pinned core":</b> the process is not pinned to a core; the processing thread runs with no fixed affinity.</li>
<li><b>Round trip with processed output, measured per click on the Quantum (USB):</b> it is not the latency of an isolated chain, and it does not state that input and output happen in the same microframe.</li>
<li><b>Only values measured on InscenityOS;</b> this page does not compare with other systems.</li>
<li>It does not measure sound quality.</li>
</ul>` },
    { h: 'Next steps', html: `<p>What this measurement does not use yet, with no deadline or gain promised:</p>
<ul class="list">
<li>parallelism across cores (today, one processing thread);</li>
<li>DSP-specific optimizations;</li>
<li>GPIO and I2S with the Codec Zero;</li>
<li>our own Ethernet L2 transport.</li>
</ul>
<p class="note">Source: package #0245 (1 boot, 2 passes; degraus.csv of each pass) and the Lab analysis of that harvest. Measurements of InscenityOS on a Raspberry Pi 500 with the PreSonus Quantum ES 2.</p>` },
  ],
};
