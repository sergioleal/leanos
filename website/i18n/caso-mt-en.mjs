// Case study: multirate (native 48 kHz vs 96 kHz with the chain at 48 kHz through the host resampler). EN.
// Source: package #0245 (out/testes/20261210-191858/mt48x96_hist/boot_A) and the Lab analysis (harvest #0245, report.md). Measured data; readings are hypotheses.
const tb = (head, rows) => `<div class="tbl"><table><thead><tr>${head.map((h) => `<th>${h}</th>`).join('')}</tr></thead><tbody>${rows.map((r) => `<tr>${r.map((c, i) => (i ? `<td>${c}</td>` : `<td><b>${c}</b></td>`)).join('')}</tr>`).join('')}</tbody></table></div>`;
const T1 = tb(['Chain', 'Native 48 kHz (pass 1 / 2)', '96 kHz, chain at 48 kHz (pass 1 / 2)', '48 kHz minus 96 kHz (mean of the passes)'], [
  ['Empty (no processing)', '1718 / 1787 µs', '1803 / 1776 µs', '−37 µs'],
  ['1 NAM', '1879 / 1966 µs', '1732 / 1746 µs', '183 µs'],
  ['NAM + IR (1115-frame IR)', '1871 / 1870 µs', '<b>integrity failure</b> (113 of 147 clicks; 24318 errors) / 1684 µs', '187 µs (pass 2 only)'],
  ['NAM + IR (20474-frame IR)', '1972 / 1951 µs', '1777 / 1837 µs', '154 µs'],
  ['NAM + IR + 4 LOPS', '2075 / 1910 µs', '1873 / 1770 µs', '171 µs'],
  ['2 chains in series', '1792 / 1718 µs', '1431 / 1467 µs', '306 µs'],
  ['4 chains in series', '1822 / 1795 µs', '1581 / 1467 µs', '284 µs'],
]);
const T2 = tb(['Chain', '48 kHz: mean cost / p99.9 / late blocks (passes 1; 2)', '96 kHz: mean cost / p99.9 / late blocks (passes 1; 2)', 'Difference in the mean'], [
  ['1 NAM', '8.52 µs / 29.2 µs / 0; 0', '9.31 to 9.32 µs / 30.0 µs / 0; 0', '+0.8 µs'],
  ['NAM + IR (1115 frames)', '9.68 µs / 29.2 µs / 0; 0', '10.47 to 10.63 µs / 30.0 to 30.2 µs / 0; 0', '+0.8 to +0.95 µs'],
  ['NAM + IR (20474 frames)', '10.31 to 10.39 µs / 29.5 to 29.8 µs / 0; 0', '11.16 µs / 30.2 µs / 0; 0', '+0.8 µs'],
  ['NAM + IR + 4 LOPS', '10.27 to 10.35 µs / 29.8 to 30.0 µs / 0; 0', '11.07 to 11.24 µs / 30.8 to 31.0 µs / 0; 0', '+0.7 to +1.0 µs'],
  ['2 chains in series', '21.24 to 21.25 µs / 61.0 µs / 0; 0', '21.79 µs / 61.5 µs / 0; 0', '+0.55 µs'],
  ['4 chains in series', '45.6 to 45.7 µs / 124.8 µs / 16; 12', '46.2 µs / 125.5 µs / 1671; 1580', '+0.5 µs'],
]);
export default {
  charts: {"chains": {"d0": "Empty chain", "fn": "1 NAM", "fni1": "NAM + IR (1115 frames)", "fni4": "NAM + IR (20474 frames)", "fl1": "NAM + IR + 4 LOPS", "fs2": "2 chains in series", "fs4": "4 chains in series"}, "a": "Native 48 kHz", "b": "96 kHz, chain at 48 kHz", "unit": "µs", "h1": "Round trip per chain: native 48 kHz versus 96 kHz with the chain at 48 kHz", "f1": "Preliminary results, subject to variation of the USB plateaus between boots. Metric: the Lab's <b>mean per click</b> (processed output), mean of the 2 passes; not the p50, which is quantized at 125 µs. On the right, the change of 96 kHz relative to 48 kHz (negative = 96 kHz faster). NAM + IR (1115 frames): pass 2 only (pass 1 at 96 kHz failed integrity). 1 boot, 147 clicks per pass; bars start at zero.", "h2": "Mean cost per 125 µs block", "f2": "Pass 1 of 2, in µs per block; the difference on the right is the report's (mean of the 2 passes). No losses or underruns. 1 boot; bars start at zero.", "h3": "Late blocks (over 125 µs) with 4 chains in series", "f3": "Out of 240000 blocks per pass; 1 boot. At 48 kHz, about 0.006% of blocks; at 96 kHz, about 0.7%. No losses. The cause was not investigated.", "p": "pass", "late": "blocks"},
  card: { h: 'Multirate: 96 kHz transport, chain at 48 kHz', n: '154 to 306 µs lower', t: 'round trip, in 6 of 6 chains, against everything at 48 kHz; cost per block +0.5 to +0.9 µs. Provisional: 1 boot, 2 passes; with the empty chain no gain appeared.', go: 'Read the case study' },
  cta: 'Case study: multirate (provisional)',
  ey: 'Case study',
  title: 'Multirate: native 48 kHz versus 96 kHz with the chain at 48 kHz',
  desc: 'Round trip and cost per block with the processing chain at native 48 kHz and at 96 kHz with the chain at 48 kHz through the host resampler: a provisional measurement, 1 boot, with the caveats.',
  lead: 'When USB transport runs at 96 kHz and the chain stays at 48 kHz, does the round trip change? Here are the numbers from one boot, what they do not say and what is left to measure.',
  sections: [
    { h: 'Summary: what was measured and what it supports', open: true, html: `<p class="note"><b>Provisional:</b> 1 boot, 2 passes per cell, 147 clicks and 240000 blocks per cell and pass. The numbers are measured data; the readings below are hypotheses, with what supports them, what would refute them and the test that decides.</p>
<p>In <b>6 of 6 chains</b>, the round trip (processed output, mean per click) was lower with transport at 96 kHz and the chain at 48 kHz than with everything at native 48 kHz: <b>154 to 306 µs</b> lower, on the mean of the two passes. Per pass, 11 of 12 pairs were 125 µs or more in favor of 96 kHz (the pair that fell short had 114 µs). The cost per block rose by <b>+0.5 to +0.9 µs</b> on the mean going from 48 to 96 kHz, and there were no losses or underruns in the cells with data.</p>
<p><b>Hypothesis H1 (survives with a caveat):</b> the round trip is lower at 96 kHz with the chain at 48 kHz. The caveat is strong: with the <b>empty chain</b> no gain appeared (−37 µs on processed output), and the same path varies by 100 to 360 µs between runs, the same order of magnitude as the effect measured on the chains. That is why 3 boots were requested. This page will be updated when they arrive.</p>
{{CH1}}
${T1}
<p class="note">Round trip in µs, mean per click, processed output, late mode; 147 clicks per pass (except where noted). The right-hand column is the 48 kHz value minus the 96 kHz one: positive means 96 kHz was faster. The click clock resolution is 125 µs; the per-click deviation was between 36 and 95 µs.</p>` },
    { h: 'What was compared and how', html: `<ul class="list">
<li><b>A, native 48 kHz:</b> USB transport and chain at 48 kHz.</li>
<li><b>B, 96 kHz with the chain at 48 kHz:</b> USB transport runs at 96 kHz and the host resampler (quality 2) makes the chain run at 48 kHz.</li>
<li><b>Equipment:</b> Raspberry Pi 500 running InscenityOS, PreSonus Quantum ES 2 (enumerated as high-speed, USB 2.0, by the Pi 500 xHCI), loopback from main output 1 to input 1, late mode.</li>
<li><b>Chains:</b> empty; 1 NAM; NAM + IR (two IRs, 1115 and 20474 frames); NAM + IR + 4 LOPS; 2 and 4 chains in series.</li>
<li><b>Measurement:</b> threshold round trip, at the chain's output click, <b>processed</b> output (the chain processes the signal and the output carries the result); mean per click; 1 boot, 2 passes, 147 clicks and 240000 blocks per cell and pass. Clicks about every 200 ms sweep the phase of the 125 µs clock.</li>
<li><b>Cost per block:</b> mean cost and p99.9, in µs per 125 µs block, and late blocks (over 125 µs) out of 240000.</li>
</ul>` },
    { h: 'Cost per block and deadline', html: `{{CH2}}{{CH3}}
${T2}
<p class="note">Cost in µs per 125 µs block. Late blocks = over 125 µs, out of 240000 per pass. Errors, underruns and losses: 0 in every cell with data, except the integrity failure marked in the round-trip table.</p>
<p>The mean cost rises by less than 1 µs going from 48 to 96 kHz. The marginal exception is p99.9: it was up to 1.2 µs higher (the pre-set rule was 1 µs) in one pass. <b>Four chains in series have late blocks on both sides:</b> 12 to 16 at 48 kHz and 1580 to 1671 at 96 kHz (about 0.7% of 240000, against about 0.006%), with a p99.9 of 125.5 µs at 96 kHz, above the 125 µs block, and no losses. The cause of the increase was not investigated.</p>` },
    { h: 'Caveats: why this is not a conclusion yet', html: `<ul class="list">
<li><b>The empty chain did not show the gain.</b> On processed output, 48 kHz minus 96 kHz was −37 µs; in the original-output arm it was about +230 µs. The same path varies by 100 to 360 µs between runs.</li>
<li><b>Hypothesis for that variation:</b> the start of each stream shifts the round-trip plateau in 125 µs USB steps (a draw at each start). Supports: the run-to-run variation of the empty chain is of the same order as the effect. Would refute: the empty chain repeating the same value across several boots. Test: the 3 boots requested.</li>
<li><b>The resampler delay is not proven.</b> The original-output arm, which would isolate that delay, is incomplete (3 of 7 cells, and one of them failed). There is no delay figure on this page.</li>
<li><b>Two cells with integrity failures,</b> recorded and unexplained: NAM + IR (1115-frame IR) at 96 kHz in pass 1 (113 of 147 clicks, 24318 errors, 0 losses) and the empty chain at 48 kHz in pass 2 of the original-output arm (27 clicks).</li>
<li><b>Processed versus original output, and microframe.</b> Processed output carries the chain's result; original output carries the original signal and measures only IO and timing. These numbers do not state that input and output happen in the same microframe.</li>
<li><b>It does not measure sound quality.</b> The resampler's quality was not evaluated.</li>
<li><b>Only values measured on InscenityOS.</b> This page does not compare with other systems.</li>
</ul>` },
    { h: 'Hypotheses, with what supports them and what would refute them', html: `<ul class="list">
<li><b>H1, the round trip is lower at 96 kHz with the chain at 48 kHz (survives in the 1st boot, with a caveat).</b> Supports: 6 of 6 chains with 154 to 306 µs, and 11 of 12 pairs per pass. Would refute: less than 125 µs of difference in 2 or more chains, or the sign changing between boots. Test: 3 boots.</li>
<li><b>H1b, the gain is larger with 2 and 4 chains in series (284 to 306 µs) than with 1 chain (154 to 193 µs).</b> Observed, no cause. Test: 3 boots, and the chains in series also in the original-output arm.</li>
<li><b>H2, cost and deadline barely change (supports, with a small margin).</b> Supports: +0.5 to +0.9 µs on the mean, no losses or underruns. Would refute: losses in 1 or 2 chains or more than 5% late blocks. With 4 chains in series there are about 0.7% at 96 kHz.</li>
<li><b>H3, the resampler adds a measurable delay on the Pi (no proof).</b> The estimate from 2 points has more noise than effect. Test: the complete original-output arm, in 3 boots.</li>
</ul>` },
    { h: 'What is left to measure', html: `<ul class="list">
<li>Repeat in 3 boots (requested), to separate the effect from the step draw between runs.</li>
<li>Complete the original-output arm, with the chains in series too.</li>
<li>Investigate the late blocks of the 4 chains in series and the two integrity failures.</li>
</ul>
<p class="note">Source: package #0245 (1 boot, 2 passes) and the Lab analysis of that harvest. The per-cell numbers are in the Lab report; the measurements are from InscenityOS on a Raspberry Pi 500 with the PreSonus Quantum ES 2.</p>` },
  ],
};
