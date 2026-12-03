// Site text in English (served under /en/). Same structure as pt.mjs.
// Rule: only what was measured; no video/robotics numbers; LeanOS ships no NAM/IR models.
const GH = 'https://github.com/sergioleal/leanos';
const doc = (f) => `${GH}/blob/main/docs/${f}`;
const SCOPE = 'PreSonus Quantum ES 2 (USB), on a Pi 500, in loopback (Main 1 out → input 1)';
const PTDOC = ' (docs are in Portuguese)';

export default {
  lang: 'en', code: 'en', other: 'PT',
  tags: { m: 'measured', e: 'estimated', g: 'target' },
  ui: {
    devbar: 'Draft · not published',
    langhint: 'Este site também está em português.', langhintGo: 'Ler em português',
    nav: { rig: 'Build your rig', plugin: 'Write a plugin', measure: 'Measurements', docs: 'Docs' },
    also: 'See also', docsNote: PTDOC, footer: '© 2026 Sergio Leal · LeanOS ·', license: 'Apache License 2.0',
    titleHome: 'LeanOS: built from scratch, for low latency',
    descHome: 'LeanOS: an operating system in Rust that runs directly on the Raspberry Pi 500, with no Linux underneath. The whole of LeanOS fits on a micro SD card.',
    scope: SCOPE,
  },
  hero: {
    l1: 'Built from scratch. For low latency.', l2: 'On a microSD.', sub: 'The whole of LeanOS fits on a micro SD and the Pi 500 boots straight into it, no Linux underneath.',
  },
  panels: [
    { slug: 'musico', ic: '🎸', kind: 'main', hook: 'Your guitar rig on a micro SD', sub: '1.5 to 2 ms round trip, pure audio (Quantum ES 2, USB, loopback) {m}', cta: 'Build your rig' },
    { slug: 'plugins', ic: '🧩', kind: 'second', hook: 'Write a plugin that runs in microseconds', sub: 'NAM Full: ~68 µs per 64-sample block {m}', cta: 'Write a plugin' },
    { slug: 'maker', ic: '🔌', kind: 'sm', hook: 'Your Pi 500 boots straight into your program', sub: 'No Linux in between', cta: 'Build a device' },
    { slug: 'integrador', ic: '⚙️', kind: 'sm', hook: 'A core of its own for your real-time loop', sub: '3 to 6 µs of jitter within a run, in audio (Quantum ES 2) {m}', cta: 'See what was measured' },
    { slug: 'estudante', ic: '📖', kind: 'sm', hook: 'A kernel you can read from boot to shell', sub: '8 of 8 phases on a real Pi 500 {m}', cta: 'Read the kernel' },
    { slug: 'privacidade', ic: '🔒', kind: 'half', hook: 'Your data stays on your card', sub: 'No network, no telemetry', cta: 'See what lives where' },
    { slug: 'rust', ic: '🦀', kind: 'half', hook: 'Pi 500 drivers in no_std Rust', sub: 'Open source, Apache-2.0', cta: 'Read the drivers' },
  ],
  trails: {
    musico: {
      title: 'Your guitar rig on a micro SD',
      promise: 'The whole of LeanOS fits on a micro SD card and the Pi 500 boots straight into it. You bring your own NAM models and IRs.',
      proof: [
        { n: '1.5 to 2 ms', t: `round trip, pure audio, ${SCOPE} {m}` },
        { n: '2 × 30 min', t: 'without a single drop, error or underrun {m}' },
        { n: '~68 µs', t: 'cost of NAM Full per 64-sample block; cabinet IR ~10 µs {m}' },
      ],
      sections: [
        { h: 'See the measurement', html: `<table><thead><tr><th>Milestone</th><th>Round trip</th></tr></thead><tbody>
<tr><td>Original (2.5 ms lead)</td><td><b>3.98 ms</b> {m}</td></tr>
<tr><td>Late mode</td><td><b>2.08 ms</b> {m}</td></tr>
<tr><td>No load, scheduler fixed</td><td><b>1.71 ms</b> {m}</td></tr>
<tr><td>Under load, measured inside the audio thread</td><td><b>1.56 ms</b> {m}</td></tr></tbody></table>
<p class="note">Measured only with the ${SCOPE}. This is not external analog latency and does not apply to other interfaces. Latency with NAM and IR in the chain has not been measured yet.</p>` },
        { h: 'Understand the signal path', html: `<p>The program writes samples to a queue and the kernel's USB driver sends them to the interface <b>every 125 µs</b>. The audio thread runs alone on one core (core 3) and never sleeps; the rest of the system uses the other three.</p>
<p>On your computer, PluginBoard (Windows) only edits the rig and builds the package. What runs lives on the card.</p>` },
        { h: 'Build your rig', id: 'monte', html: `<ol class="steps-n">
<li><b>Bring your NAM model (<code>.nam</code>) and your IR (<code>.wav</code>).</b> LeanOS ships none; each one's license belongs to whoever made it.</li>
<li><b>Convert</b> with the repository scripts: <code>scripts/nam2nbn.py</code> makes the <code>.nbn</code> and <code>scripts/ir2nbi.py</code> makes the <code>.nbi</code>.</li>
<li><b>Assemble the package:</b> a folder with <code>rig.txt</code>, <code>models/</code> and <code>ir/</code> (format in <a href="${doc('RIG.md')}">RIG.md</a>${PTDOC}).</li>
<li><b>Copy it to the card</b> at <code>/dados/&lt;package&gt;</code>.</li>
<li><b>Boot straight into the rig:</b> an <code>/autostart</code> file at the card root makes the Pi open <code>rig</code> instead of the menu.</li></ol>
<p class="note">Today the card is assembled by the repository scripts; there is no installer yet.</p>` },
        { h: 'Your data stays with you', html: `<p>Models, IRs and recordings live on the card, in <code>/dados</code>. Nothing leaves over the network: the Pi 500 has no network driver in LeanOS yet. <a href="@/privacidade/">See what lives where</a>.</p>` },
        { h: 'Go deeper', html: `<ul class="list"><li><a href="${doc('AUDIO.md')}">AUDIO.md</a>: USB, measured latency, test rounds</li><li><a href="${doc('RIG.md')}">RIG.md</a>: the board player and the package</li><li><a href="${doc('LOPS.md')}">LOPS.md</a>: the plugin format</li></ul>` },
      ],
      falta: ['Latency with NAM and IR in the chain (today the measurement is pure audio).', 'An audio demo.', 'Interfaces other than the Quantum ES 2.', 'An installer (today the card comes from scripts).'],
      final: { h: 'Build your rig', p: 'Bring your model and your IR and follow the step by step.', label: 'Open the rig guide', href: doc('RIG.md') },
    },
    plugins: {
      title: 'Write a plugin that runs in microseconds',
      promise: 'LOPS is the LeanOS plugin format: an audio block goes in, a block comes out, and you measure the cost on the Pi.',
      proof: [
        { n: '~68 µs', t: 'NAM Full per 64-sample block, on the Pi 500 {m}' },
        { n: '600 blocks', t: 'with output bit-identical to the native code {m}' },
        { n: '+0.9%', t: 'overhead of running NAM as a plugin (1 chain) {m}' },
      ],
      sections: [
        { h: 'See a whole plugin', html: `<p>The gain plugin is the smallest complete example: <a href="${GH}/tree/main/plugins/gain">plugins/gain</a>. The IR and NAM plugins sit next to it.</p>` },
        { h: 'Understand the format', html: `<p>The module is an ELF loaded by the host. ABI version 1 is in <a href="${doc('LOPS.md')}">LOPS.md</a>${PTDOC} and <code>lops/include/lops.h</code>. NEON and floating point are fine in user space. NAM and IR accept blocks of 16, 32, 64 and 128 samples.</p>` },
        { h: 'Write your first plugin', id: 'primeiro', html: `<ol class="steps-n">
<li><b>Clone</b> the repository and open <code>plugins/gain</code> as a template.</li>
<li><b>Build</b> with <code>.\\scripts\\build-plugins.ps1</code>: it makes the <code>.plg</code> files in <code>out\\plugins</code>.</li>
<li><b>Test on the PC</b> with the tests in the plugin folder.</li>
<li><b>Take it to the card:</b> <code>sd-stage.ps1</code> copies the <code>.plg</code> files to <code>/plugins</code>; play it with <code>nambench</code> or <code>rig</code>.</li></ol>` },
        { h: 'Go deeper', html: `<ul class="list"><li><a href="${doc('LOPS.md')}">LOPS.md</a>: the specification</li><li><a href="${doc('PLUGINS.md')}">PLUGINS.md</a>: plan and architecture</li><li><a href="${doc('RIG.md')}">RIG.md</a>: how the rig plays plugins</li></ul>` },
      ],
      falta: ['A complete step-by-step tutorial.', 'Measurement of the gain plugin in the full cycle (in progress).', 'The <code>lops.h</code> header as a package.'],
      final: { h: 'Write your first plugin', p: 'Start from the gain plugin and measure yours on the Pi.', label: 'Open the gain plugin', href: `${GH}/tree/main/plugins/gain` },
    },
    maker: {
      title: 'Your Pi 500 boots straight into your program',
      promise: 'No Linux in between: a file on the card makes the Pi open the program you choose.',
      proof: [
        { n: '8 of 8', t: 'kernel phases running on a real Pi 500 {m}' },
        { n: 'FAT32 + exFAT', t: 'a boot card plus a <code>/dados</code> partition for your files' },
      ],
      sections: [
        { h: 'Understand how it boots', html: `<p>If a file <code>/autostart</code> exists at the card root, LeanOS opens the program it names. Without it, the menu opens. Your files live in <code>/dados</code>, and a system update does not touch them.</p>` },
        { h: 'Build your card', id: 'cartao', html: `<ol class="steps-n"><li><b>Build:</b> <code>.\\scripts\\build.ps1</code>.</li><li><b>Stage the image:</b> <code>.\\scripts\\sd-stage.ps1 -Build</code>.</li><li><b>See what changes on the card:</b> <code>.\\scripts\\sd-install.ps1 -Drive D: -DryRun</code>, and only then write.</li><li><b>Pick the program</b> with an <code>/autostart</code>.</li></ol>` },
        { h: 'Go deeper', html: `<ul class="list"><li><a href="${doc('STORE.md')}">STORE.md</a>: storage in <code>/dados</code></li><li><a href="${GH}/blob/main/PLAN.md">PLAN.md</a>: the kernel roadmap</li></ul>` },
      ],
      falta: ['Boot time has not been measured yet.', 'Today the only target is the Pi 500.', 'Photos and an assembly guide are missing.'],
      final: { h: 'Build your card', p: 'Build, stage the image and write it with the repository step by step.', label: 'Open the README', href: `${GH}/blob/main/README.md` },
    },
    integrador: {
      title: 'A reserved core for your real-time loop',
      promise: 'Today the reserved core runs audio, and only audio has been measured. Robotics is the next step, with no number yet.',
      proof: [
        { n: '3 to 6 µs', t: 'of jitter per minute within a run, with the click aligned to the microframe; the plateau changes in 125 µs steps between runs (Quantum ES 2, USB) {m}' },
        { n: '0 drops', t: 'with processes keeping the other cores busy (<code>rig spin</code>), in audio {m}' },
      ],
      sections: [
        { h: 'Understand the reserved core', html: `<p>The audio thread runs alone on core 3 and spins without sleeping. The <code>rig jitter</code> command measures the system's jitter floor with and without the reservation. Details in <a href="${doc('RIG_KERNEL.md')}">RIG_KERNEL.md</a>${PTDOC}.</p>` },
        { h: 'Go deeper', html: `<ul class="list"><li><a href="${doc('AUDIO.md')}">AUDIO.md</a>: the measurement rounds</li><li><a href="${doc('RIG_KERNEL.md')}">RIG_KERNEL.md</a>: the lean rig kernel</li></ul>` },
      ],
      falta: ['All robotics measurement: GPIO, I2C, SPI and PWM have no driver or test yet.', 'A real use case.'],
      final: { h: 'Tell us what you need', p: 'Describe your case: it decides what LeanOS measures and implements first.', label: 'Open an issue', href: `${GH}/issues/new` },
    },
    estudante: {
      title: 'A kernel you can read from boot to shell',
      promise: 'Eight phases, each tested on a real Pi 500, with documentation in Portuguese.',
      proof: [
        { n: '8 of 8', t: 'phases running on a real Pi 500 {m}' },
        { n: '~420×', t: 'the same read loop: 183,834 µs without cache, 438 µs with cache {m}' },
      ],
      sections: [
        { h: 'Understand the eight phases', html: `<ol class="phases"><li><b>Boot and HDMI.</b> The framebuffer comes from the firmware via the mailbox.</li><li><b>Exceptions, GIC and timer.</b></li><li><b>Memory:</b> DTB, frames, MMU and heap.</li><li><b>Processes:</b> threads, EL0, syscalls and ELF.</li><li><b>Multicore:</b> all 4 cores via PSCI.</li><li><b>SD card and FAT32.</b></li><li><b>USB keyboard:</b> PCIe, RP1 and xHCI.</li><li><b>Shell and programs.</b></li></ol>
<table><thead><tr><th>Board</th><th>Used for</th></tr></thead><tbody><tr><td>Raspberry Pi 500</td><td>The real target</td></tr><tr><td>QEMU <code>raspi4b</code></td><td>Mailbox, SDHCI, spin table</td></tr><tr><td>QEMU <code>virt</code></td><td>PCIe, xHCI, USB keyboard</td></tr></tbody></table>` },
        { h: 'Run it on QEMU', id: 'qemu', html: `<ol class="steps-n"><li><b>Build:</b> <code>.\\scripts\\build.ps1</code>.</li><li><b>Install QEMU:</b> <code>winget install SoftwareFreedomConservancy.QEMU</code>.</li><li><b>Follow the README</b> to pick the board (<code>raspi4b</code> or <code>virt</code>).</li></ol>` },
        { h: 'Go deeper', html: `<ul class="list"><li><a href="${GH}/blob/main/PLAN.md">PLAN.md</a></li><li><a href="${doc('MEMORIA.md')}">MEMORIA.md</a></li><li><a href="${doc('SHELL.md')}">SHELL.md</a></li></ul>` },
      ],
      falta: ['A study path and exercises.', 'Screenshots of the Pi at each phase.'],
      final: { h: 'Read the kernel', p: 'Start with the roadmap and run phase 1 on QEMU.', label: 'Open PLAN.md', href: `${GH}/blob/main/PLAN.md` },
    },
    privacidade: {
      title: 'Your data stays on your card',
      promise: 'Models, IRs and recordings live on the card. What runs on the Pi does not talk to the internet.',
      proof: [
        { n: 'No network', t: 'the Pi 500 has no network driver in LeanOS yet: nothing leaves through it' },
        { n: 'No telemetry', t: 'no background services and no usage collection' },
      ],
      sections: [
        { h: 'Understand what lives where', html: `<ul class="list">
<li><b>On the card (<code>/dados</code>):</b> your models, IRs and recordings. The system update, which is not ready on the Pi yet, is designed not to touch that partition.</li>
<li><b>On your computer:</b> PluginBoard, on Windows, keeps the editing projects. What runs lives on the card.</li>
<li><b>Project rule:</b> LeanOS sends nothing to the cloud unless you turn it on. The update status report is off by default.</li>
<li><b>Reporting a problem:</b> planned as an action of yours: you see the exact text and decide whether to send it or save it to a file. Not ready yet; today the way is to open a <a href="${GH}/issues/new">GitHub issue</a>.</li></ul>` },
        { h: 'Check it yourself', html: `<p>LeanOS code is open (Apache-2.0): you can read and build it. The Raspberry Pi firmware (Broadcom and VideoCore) is closed and the project does not distribute it, so we do not promise a 100% auditable system.</p>` },
      ],
      falta: ['Network updates are not ready on the Pi yet, and neither is the network driver.', 'Sending problem reports (opt-in) is only a plan.'],
      final: { h: 'Read the code', p: 'Everything that runs on the Pi is in the repository.', label: 'Open the repository', href: GH },
    },
    rust: {
      title: 'Pi 500 drivers in no_std Rust, inheriting nothing',
      promise: 'BCM2712 PCIe, RP1, xHCI, SDHCI and GIC, written for this hardware.',
      proof: [
        { n: 'Apache-2.0', t: 'public code: you can read, build and reuse it' },
        { n: 'PCIe + RP1', t: 'the kernel sets them up by itself and speaks xHCI to the keyboard and the audio interface {m}' },
      ],
      sections: [
        { h: 'Read the drivers', html: `<ul class="list"><li><a href="${GH}/blob/main/src/drivers/pcie_brcm.rs"><code>pcie_brcm.rs</code></a>: BCM2712 PCIe and RP1</li><li><a href="${GH}/blob/main/src/drivers/xhci.rs"><code>xhci.rs</code></a>: USB xHCI</li><li><a href="${GH}/blob/main/src/drivers/usb_audio.rs"><code>usb_audio.rs</code></a>: USB audio</li><li><a href="${GH}/blob/main/src/drivers/sdhci.rs"><code>sdhci.rs</code></a>: SD card</li><li><a href="${GH}/blob/main/src/drivers/gic.rs"><code>gic.rs</code></a>: interrupts</li></ul>` },
        { h: 'Build', id: 'compile', html: `<p>With <code>rustup</code>, <code>rust-toolchain.toml</code> fetches Rust and the AArch64 target. Run <code>.\\scripts\\build.ps1</code>. The Pi firmware is closed and not part of the project.</p>` },
      ],
      falta: ['An index of the drivers with an explanation of each.', 'A formal contributing guide.'],
      final: { h: 'Read the drivers', p: 'Start with PCIe: it is where the Pi 500 differs most from the rest.', label: 'Open src/drivers', href: `${GH}/tree/main/src/drivers` },
    },
  },
  pages: {
    latencia: { title: 'Latency measured, not promised', desc: 'LeanOS audio latency measurements on the Pi 500: what was measured, what is an estimate and what is a target.', html: `
<p class="lead">Every number says whether it was measured, estimated or just a target. The values below apply to the ${SCOPE}: not external analog latency, and not valid for other interfaces.</p>
<div class="stats"><div><b>1.5 to 2 ms</b><span>pure-audio round trip; plateaus between starts from 1.51 to 1.76 ms {m}</span></div><div><b>2 × 30 min</b><span>no drops, errors or underruns {m}</span></div><div><b>~68 µs</b><span>NAM Full per 64-sample block {m}</span></div></div>
<h2 class="verb">From the first measurement to today</h2>
<table><thead><tr><th>Milestone</th><th>Round trip</th><th>How</th></tr></thead><tbody>
<tr><td>Original (2.5 ms lead)</td><td><b>3.98 ms</b> {m}</td><td>user program</td></tr>
<tr><td>Late mode</td><td><b>2.08 ms</b> {m}</td><td>user program</td></tr>
<tr><td>No load, scheduler fixed</td><td><b>1.71 ms</b> {m}</td><td>user program</td></tr>
<tr><td>Under load</td><td><b>1.56 ms</b> {m}</td><td>inside the audio thread</td></tr></tbody></table>
<p class="note">The last two rows use different measurement points and loads; the 0.15 ms difference (about one packet) cannot be attributed to the instrument alone. Details in <a href="${doc('AUDIO.md')}">AUDIO.md</a>${PTDOC}.</p>
<h2 class="verb">30-minute test</h2>
<table><thead><tr><th>Criterion</th><th>Result</th></tr></thead><tbody>
<tr><td>Lead</td><td>125 µs (1 packet) {m}</td></tr><tr><td>Median round trip</td><td>1.69 to 1.81 ms {m}</td></tr><tr><td>Jitter per minute within a run (aligned click)</td><td>3 to 6 µs; unaligned, 116 µs {m}</td></tr><tr><td>Plateau between runs</td><td>1510 to 1763 µs, in 125 µs steps {m}</td></tr>
<tr><td>Drops, errors and underruns</td><td>0, in two runs {m}</td></tr><tr><td>P99.9</td><td>2000 µs: at the 2.0 ms limit, not below {m}</td></tr></tbody></table>
<h2 class="verb">What is not measured yet</h2>
<table><thead><tr><th>Item</th><th>Value</th><th></th></tr></thead><tbody>
<tr><td>Interface hardware (converters and buffers)</td><td>~1.5 ms by extrapolation</td><td>{e}</td></tr>
<tr><td>Full loopback</td><td>≤ 2.5 ms</td><td>{g}</td></tr>
<tr><td>Guitar → headphones, 16 to 32 block</td><td>≤ 3 ms</td><td>{g}</td></tr>
<tr><td>Latency with NAM and IR in the chain</td><td>not measured</td><td></td></tr>
<tr><td>Video and robotics</td><td>not measured</td><td></td></tr></tbody></table>
<p class="note">Bring your own NAM model and IR: LeanOS ships none, and each one's license belongs to whoever made it.</p>
<p class="next"><a class="btn" href="@/musico/">Build your rig</a></p>` },
    zero: { title: 'From scratch, straight on the hardware', desc: 'A Rust kernel written from scratch for the Raspberry Pi 500, with no Linux, no U-Boot and no UEFI.', html: `
<p class="lead">The Pi firmware loads the kernel and it talks straight to the hardware: HDMI, memory, four cores, SD card, USB and keyboard. No Linux, no U-Boot, no UEFI.</p>
<div class="stats"><div><b>8 of 8</b><span>Release 1 phases running on a real Pi 500 {m}</span></div><div><b>~420×</b><span>faster for the same loop with cache on: 183,834 µs vs 438 µs {m}</span></div></div>
<h2 class="verb">From boot to shell</h2>
<ol class="phases"><li><b>Boot and HDMI.</b> The firmware hands over 16 bpp by default; the kernel now asks for the real depth.</li><li><b>Exceptions, GIC and timer.</b></li><li><b>Memory:</b> DTB, frames, MMU and heap. The Pi's 8 GB are read from the device tree.</li><li><b>Processes:</b> threads, EL0, syscalls and ELF.</li><li><b>Multicore:</b> all 4 cores via PSCI.</li><li><b>SD card and FAT32</b> with long names and lowercase paths.</li><li><b>USB keyboard:</b> the kernel sets up PCIe and RP1 by itself and speaks xHCI.</li><li><b>Shell and programs</b> in Rust.</li></ol>
<h2 class="verb">Three boards, one codebase</h2>
<table><thead><tr><th>Board</th><th>Used for</th></tr></thead><tbody><tr><td>Raspberry Pi 500</td><td>The real target</td></tr><tr><td>QEMU <code>raspi4b</code></td><td>Mailbox, SDHCI, spin table</td></tr><tr><td>QEMU <code>virt</code></td><td>PCIe, xHCI, USB keyboard</td></tr></tbody></table>
<p class="next"><a class="btn" href="@/estudante/">Read the kernel</a></p>` },
    aberto: { title: 'Open and free', desc: 'LeanOS code is public under the Apache License 2.0.', html: `
<p class="lead">LeanOS code is public under the <b>Apache License 2.0</b>: you may use, study, modify and redistribute it, including in commercial projects, keeping the notices.</p>
<div class="grid"><article class="card"><h3>License</h3><p><a href="${GH}/blob/main/LICENSE">Apache License 2.0</a>, for LeanOS code only. Third-party components are listed in <a href="${GH}/blob/main/NOTICE">NOTICE</a>.</p></article>
<article class="card"><h3>Code</h3><p>Kernel, programs, plugins and scripts at <a href="${GH}">github.com/sergioleal/leanos</a>.</p></article></div>
<h2 class="verb">NAM models and IRs</h2>
<p><b>Bring your own NAM model and IR: LeanOS ships none.</b> The license of each belongs to whoever made it. Third-party models and IRs are not part of the project and are not covered by the Apache License 2.0.</p>
<h2 class="verb">Build and contribute</h2>
<ol class="steps-n"><li><code>git clone ${GH}.git</code></li><li><code>.\\scripts\\build.ps1</code> produces <code>out\\leanos.img</code>.</li><li>Run it on QEMU (see the <a href="${GH}/blob/main/README.md">README</a>).</li></ol>
<ul class="list"><li>File names and system paths are lowercase.</li><li>Every app in <code>user/src/bin</code> needs a line in <code>user/app_icons.txt</code>.</li><li>Comments and documentation are in Portuguese.</li></ul>
<h2 class="verb">Report a problem</h2>
<p>Today the way is to open a <a href="${GH}/issues/new">GitHub issue</a>. A report from inside LeanOS is planned as an action of yours, with the exact text in view and sent only if you confirm; it is not ready yet.</p>
<p class="next"><a class="btn" href="${GH}">Open the repository</a></p>` },
    docs: { title: 'Technical documentation', desc: 'The LeanOS technical documents in the repository (in Portuguese).', html: `
<p class="lead">The technical documents live in the repository on GitHub, in Portuguese.</p>
<h2 class="verb">Rig, latency and plugins</h2>
<ul class="list"><li><a href="${doc('AUDIO.md')}"><code>AUDIO.md</code></a>: USB audio, measured latency, test rounds</li><li><a href="${doc('RIG.md')}"><code>RIG.md</code></a>: the board player and the package</li><li><a href="${doc('RIG_KERNEL.md')}"><code>RIG_KERNEL.md</code></a>: the lean rig kernel</li><li><a href="${doc('LOPS.md')}"><code>LOPS.md</code></a>: the plugin specification</li><li><a href="${doc('PLUGINS.md')}"><code>PLUGINS.md</code></a>: plugin plan and architecture</li><li><a href="${doc('UAC.md')}"><code>UAC.md</code></a>: USB Audio Class</li></ul>
<h2 class="verb">Kernel</h2>
<ul class="list"><li><a href="${GH}/blob/main/PLAN.md"><code>PLAN.md</code></a>: roadmap and phase status</li><li><a href="${doc('SHELL.md')}"><code>SHELL.md</code></a>: the shell</li><li><a href="${doc('STORE.md')}"><code>STORE.md</code></a>: storage in /dados</li><li><a href="${doc('MEMORIA.md')}"><code>MEMORIA.md</code></a>: memory</li><li><a href="${doc('TESTES.md')}"><code>TESTES.md</code></a>: tests</li></ul>` },
  },
};
