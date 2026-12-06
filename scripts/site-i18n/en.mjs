// Site text in English (served under /en/). Same structure as pt.mjs.
// Rule: only what was measured; no video/robotics numbers; InscenityOS ships no NAM/IR models.
const GH = 'https://github.com/sergioleal/leanos';
const doc = (f) => `${GH}/blob/main/docs/${f}`;
const SCOPE = 'PreSonus Quantum ES 2 (USB), on a Pi 500, in loopback (Main 1 out → input 1)';
const PTDOC = ' (docs are in Portuguese)';

export default {
  lang: 'en', code: 'en', other: 'PT',
  tags: { m: 'measured', e: 'estimated', g: 'target' },
  ui: {
    devbar: 'Draft · not published',
    skip: 'Skip to content',
    langhint: 'Este site também está em português.', langhintGo: 'Ler em português',
    nav: { caso: 'Case study', rig: 'Build your rig', plugin: 'Write a plugin', measure: 'Measurements', docs: 'Docs' },
    also: 'See also', docsNote: PTDOC, footer: '© 2026 Sergio Leal · inscenity ·', license: 'Apache License 2.0',
    titleHome: 'InscenityOS: built from scratch, for low latency',
    descHome: 'inscenity is the project; InscenityOS is the system inside it: an own kernel in Rust, written from scratch, that runs directly on the Raspberry Pi 500. The whole of InscenityOS fits on a micro SD card.',
    scope: SCOPE,
  },
  hero: {
    l1: 'Built from scratch. For low latency.', l2: 'On a microSD.', sub: 'Own kernel, not derived from Linux or BSD: the whole of InscenityOS fits on a micro SD and the Pi 500 boots straight into it.',
  },
  home: {
    spot: { h: 'PreSonus Quantum ES 2: @BEST_MS@', lead: 'USB audio round trip on the Pi 500, measured by InscenityOS, next to the values published by third parties for the same interface.', big: '@BEST_MS@', bigT: 'direct round trip (p50), @BEST_RATE@, guard @BEST_GUARD@, user-space rig, empty chain with no DSP; Quantum ES 2, USB, loopback@BEST_NOTE@ {m}', rates: 'By rate, in the user-space rig (125 µs guard, empty chain): @RATES125@.', src: 'Sources and methodology in the case study.', cta: 'Read the case study' },
    numbers: { h: 'Numbers', items: [
      { n: '@BEST_MS@', t: 'direct round trip (p50), @BEST_RATE@, guard @BEST_GUARD@, user-space rig, empty chain with no DSP, Quantum ES 2, USB, loopback@BEST_NOTE@ {m}' },
      { n: '3 to 6 µs', t: 'jitter per minute within a run, Quantum ES 2 {m}' },
      { n: '~68 µs', t: 'NAM Full per 64-sample block on the Pi 500 (NAM A2); NAM Lite ~24 µs; 4,000-tap cabinet IR ~10 µs {m}' },
      { n: '2 × 30 min', t: 'with no drops, errors or underruns {m}' } ],
      not: 'Not measured yet: latency with NAM and IR in the chain, other interfaces, external analog latency, video and robotics.' },
    steps: { h: 'In three steps', items: [
      '<b>Card.</b> Build the image with the repository scripts and write it to the micro SD.',
      '<b>Models.</b> Bring your <code>.nam</code> and your IR, convert and copy to <code>/dados</code>.',
      '<b>Play.</b> The <code>/autostart</code> file opens <code>rig</code> directly.' ],
      note: 'Today the card comes from scripts; there is no installer.', cta: 'See the step by step', href: '@/musico/#monte' },
    inside: { h: 'What is inside', cards: [
      { ey: 'Kernel', h: 'Rust kernel', p: 'From boot to shell, straight on the hardware.', href: '@/estudante/' },
      { ey: 'Audio', h: 'Low-latency USB and audio', p: 'xHCI and USB Audio Class: @BEST_MS@ round trip@BEST_IND@ {m}', href: '@/latencia/' },
      { ey: 'Plugins', h: 'LOPS', p: 'Plugins per audio block; NAM Full ~68 µs {m}', href: '@/plugins/' },
      { ey: 'Rig', h: 'Rig', p: 'Plays NAM and IR packages and boots straight into them.', href: '@/musico/' },
      { ey: 'Editor', h: 'PluginBoard', p: 'Edits the rig on Windows; the card runs it.', href: 'DOC:RIG.md' } ] },
    open: { h: 'Open and free', p: 'Code under the Apache License 2.0, on GitHub. Bring your own NAM models and IRs: the project ships none.', cta: 'Open the repository' },
    next: { h: 'What comes next', items: [
      'DSP in stages: gain, NAM and IR, measured at each stage.',
      'Network update: not ready on the Pi yet.',
      'Video and robotics: not measured yet.' ] },
  },
  panels: [
    { slug: 'musico', ey: 'Guitar', ic: '🎸', kind: 'main', hook: 'Guitar rig on a micro SD', sub: '@BEST_MS@ round trip@BEST_IND@, no DSP chain (Quantum ES 2, USB, loopback) {m}', cta: 'Build your rig' },
    { slug: 'plugins', ey: 'Plugins', ic: '🧩', kind: 'second', hook: 'Plugins in microseconds', sub: 'NAM Full: ~68 µs per 64-sample block {m}', cta: 'Write a plugin' },
    { slug: 'maker', ey: 'Devices', ic: '🔌', kind: 'sm', hook: 'Dedicated device, straight on the hardware', sub: 'The /autostart file opens the program', cta: 'Build a device' },
    { slug: 'integrador', ey: 'Real time', ic: '⚙️', kind: 'sm', hook: 'Real-time loop on a reserved core', sub: '3 to 6 µs of jitter within a run, in audio (Quantum ES 2) {m}', cta: 'See the measurements' },
    { slug: 'estudante', ey: 'Kernel', ic: '📖', kind: 'sm', hook: 'Readable kernel, boot to shell', sub: 'Boot, 4 cores, SD, USB, audio and shell on the Pi 500', cta: 'Read the kernel' },
    { slug: 'privacidade', ey: 'Privacy', ic: '🔒', kind: 'half', hook: 'Data only on the card', sub: 'No telemetry; reports only if you send them', cta: 'See what lives where' },
    { slug: 'rust', ey: 'Rust', ic: '🦀', kind: 'half', hook: 'Pi 500 drivers in Rust', sub: 'Open source, Apache-2.0', cta: 'Read the drivers' },
  ],
  trails: {
    musico: {
      title: 'Guitar rig on a micro SD',
      promise: 'The whole of InscenityOS fits on a micro SD and the Pi 500 boots straight into it. Bring your own NAM models and IRs.',
      proof: [
        { n: '@BEST_MS@', t: `direct round trip (p50), @BEST_RATE@, guard @BEST_GUARD@, empty chain with no DSP, ${SCOPE}@BEST_NOTE@ {m}` },
        { n: '2 × 30 min', t: 'without a single drop, error or underrun {m}' },
        { n: '~68 µs', t: 'cost of NAM A2 Full per 64-sample block on the Pi 500; 4,000-tap cabinet IR ~10 µs {m}' },
      ],
      sections: [
        { h: 'See the measurement', html: `<table><thead><tr><th>Milestone</th><th>Round trip</th></tr></thead><tbody>
<tr><td>Original (2.5 ms lead)</td><td><b>3.98 ms</b> {m}</td></tr>
<tr><td>Late mode</td><td><b>2.08 ms</b> {m}</td></tr>
<tr><td>No load, scheduler fixed</td><td><b>1.71 ms</b> {m}</td></tr>
<tr><td>Under load, inside the audio thread</td><td><b>1.56 ms</b> {m}</td></tr>
<tr><td>User-space rig, best current value (@BEST_RATE@, guard @BEST_GUARD@)</td><td><b>@BEST_MS@</b> {m}</td></tr></tbody></table>
<p class="note">Values only with the ${SCOPE}. This is not external analog latency and does not apply to other interfaces. Latency with NAM and IR in the chain has not been measured yet.</p>` },
        { h: 'Understand the signal path', html: `<p>The program writes samples to a queue and the kernel's USB driver sends them to the interface <b>every 125 µs</b>. The audio thread runs alone on one core (core 3) and never sleeps; the rest of the system uses the other three.</p>
<p>On your computer, PluginBoard (Windows) only edits the rig and builds the package. What runs lives on the card.</p>` },
        { h: 'Build your rig', id: 'monte', html: `<ol class="steps-n">
<li><b>Bring your NAM model (<code>.nam</code>) and your IR (<code>.wav</code>).</b> InscenityOS ships none; each one's license belongs to whoever made it.</li>
<li><b>Convert</b> with the repository scripts: <code>scripts/nam2nbn.py</code> makes the <code>.nbn</code> and <code>scripts/ir2nbi.py</code> makes the <code>.nbi</code>.</li>
<li><b>Assemble the package:</b> a folder with <code>rig.txt</code>, <code>models/</code> and <code>ir/</code> (format in <a href="${doc('RIG.md')}">RIG.md</a>${PTDOC}).</li>
<li><b>Copy it to the card</b> at <code>/dados/&lt;package&gt;</code>.</li>
<li><b>Boot straight into the rig:</b> an <code>/autostart</code> file at the card root makes the Pi open <code>rig</code> instead of the menu.</li></ol>
<p class="note">Today the card is assembled by the repository scripts; there is no installer yet.</p>` },
        { h: 'Your data stays with you', html: `<p>Models, IRs and recordings live on the card, in <code>/dados</code>. The Pi 500 has a validated network driver (package #0042), used by the <code>update</code> app to download signed updates; by project rule, nothing of yours is sent unless you turn it on. <a href="@/privacidade/">See what lives where</a>.</p>` },
        { h: 'Go deeper', html: `<ul class="list"><li><a href="${doc('AUDIO.md')}">AUDIO.md</a>: USB, measured latency, test rounds</li><li><a href="${doc('RIG.md')}">RIG.md</a>: the board player and the package</li><li><a href="${doc('LOPS.md')}">LOPS.md</a>: the plugin format</li></ul>` },
      ],
      falta: ['Latency with NAM and IR in the chain (today the measurement is pure audio).', 'An audio demo.', 'Interfaces other than the Quantum ES 2.', 'An installer (today the card comes from scripts).'],
      final: { h: 'Build your rig', p: 'Bring your model and your IR and follow the step by step.', label: 'Open the rig guide', href: doc('RIG.md') },
    },
    plugins: {
      title: 'Plugins in microseconds',
      promise: 'LOPS: an audio block goes in, a block comes out, and the cost is measured on the Pi.',
      proof: [
        { n: '~68 µs', t: 'NAM Full per 64-sample block; NAM Lite ~24 µs; 4,000-tap cabinet IR ~10 µs; on the Pi 500, NAM A2 {m}' },
        { n: '600 blocks', t: 'with output bit-identical to the native code {m}' },
        { n: '+0.9%', t: 'overhead of running NAM as a plugin, 1 chain, on the Pi 500 {m}' },
      ],
      sections: [
        { h: 'See a whole plugin', html: `<p>The gain plugin is the smallest complete example: <a href="${GH}/tree/main/plugins/gain">plugins/gain</a>. The IR and NAM plugins sit next to it.</p>` },
        { h: 'Understand the format', html: `<p>The module is an ELF loaded by the host. ABI version 1 is in <a href="${doc('LOPS.md')}">LOPS.md</a>${PTDOC} and <code>lops/include/lops.h</code>. NEON and floating point are fine in user space. NAM and IR (v2) accept blocks of 16, 32, 64 and 128 samples as a plugin capability; the measured InscenityOS audio path uses blocks of one USB microframe (125 µs).</p>` },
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
      title: 'Dedicated device, straight on the hardware',
      promise: 'A file on the card makes the Pi open the chosen program directly.',
      proof: [
        { n: 'Pi 500', t: 'boot, 4 cores, SD card, USB, audio and shell running on the real hardware' },
        { n: 'FAT32 + exFAT', t: 'a boot card plus a <code>/dados</code> partition for your files' },
      ],
      sections: [
        { h: 'Understand how it boots', html: `<p>If a file <code>/autostart</code> exists at the card root, InscenityOS opens the program it names. Without it, the menu opens. Your files live in <code>/dados</code>, and the system update (not ready on the Pi yet) was designed not to touch them.</p>` },
        { h: 'Build your card', id: 'cartao', html: `<ol class="steps-n"><li><b>Build:</b> <code>.\\scripts\\build.ps1</code>.</li><li><b>Stage the image:</b> <code>.\\scripts\\sd-stage.ps1 -Build</code>.</li><li><b>See what changes on the card:</b> <code>.\\scripts\\sd-install.ps1 -Drive D: -DryRun</code>, and only then write.</li><li><b>Pick the program</b> with an <code>/autostart</code>.</li></ol>` },
        { h: 'Go deeper', html: `<ul class="list"><li><a href="${doc('STORE.md')}">STORE.md</a>: storage in <code>/dados</code></li><li><a href="${GH}/blob/main/PLAN.md">PLAN.md</a>: the kernel roadmap</li></ul>` },
      ],
      falta: ['Boot time has not been measured yet.', 'Today the only target is the Pi 500.', 'Photos and an assembly guide are missing.'],
      final: { h: 'Build your card', p: 'Build, stage the image and write it with the repository step by step.', label: 'Open the README', href: `${GH}/blob/main/README.md` },
    },
    integrador: {
      title: 'Real-time loop on a reserved core',
      promise: 'A core reserved for audio; only audio has numbers. Robotics is the next step, with no number yet.',
      proof: [
        { n: '3 to 6 µs', t: 'of jitter per minute within a run, with the click aligned to the microframe; the plateau changes in 125 µs steps between runs (Quantum ES 2, USB) {m}' },
        { n: '2 × 30 min', t: 'with no drops, errors or underruns, in audio (Quantum ES 2, USB)' },
      ],
      sections: [
        { h: 'Understand the reserved core', html: `<p>The audio thread runs alone on core 3 and spins without sleeping. The <code>rig jitter</code> command measures the system's jitter floor with and without the reservation. Details in <a href="${doc('RIG_KERNEL.md')}">RIG_KERNEL.md</a>${PTDOC}.</p>` },
        { h: 'Go deeper', html: `<ul class="list"><li><a href="${doc('AUDIO.md')}">AUDIO.md</a>: the measurement rounds</li><li><a href="${doc('RIG_KERNEL.md')}">RIG_KERNEL.md</a>: the lean rig kernel</li></ul>` },
      ],
      falta: ['All robotics measurement: GPIO, I2C, SPI and PWM have no driver or test yet.', 'A real use case.'],
      final: { h: 'Tell us what you need', p: 'Describe your case: it decides what InscenityOS measures and implements first.', label: 'Open an issue', href: `${GH}/issues/new` },
    },
    estudante: {
      title: 'Readable kernel, boot to shell',
      promise: 'From boot to shell, readable and commented, with documentation in Portuguese.',
      proof: [
        { n: 'Pi 500', t: 'boot, 4 cores, SD card, USB, audio and shell running on the real hardware' },
        { n: '438 µs', t: 'the same read loop with cache on; without cache, 183,834 µs {m}' },
      ],
      sections: [
        { h: 'Understand the path from boot to shell', html: `<ol class="phases"><li><b>Boot and HDMI.</b> The framebuffer comes from the firmware via the mailbox.</li><li><b>Exceptions, GIC and timer.</b></li><li><b>Memory:</b> DTB, frames, MMU and heap.</li><li><b>Processes:</b> threads, EL0, syscalls and ELF.</li><li><b>Multicore:</b> all 4 cores via PSCI.</li><li><b>SD card and FAT32.</b></li><li><b>USB keyboard:</b> PCIe, RP1 and xHCI.</li><li><b>Shell and programs.</b></li></ol>
<table><thead><tr><th>Board</th><th>Used for</th></tr></thead><tbody><tr><td>Raspberry Pi 500</td><td>The real target</td></tr><tr><td>QEMU <code>raspi4b</code></td><td>Mailbox, SDHCI, spin table</td></tr><tr><td>QEMU <code>virt</code></td><td>PCIe, xHCI, USB keyboard</td></tr></tbody></table>` },
        { h: 'Run it on QEMU', id: 'qemu', html: `<ol class="steps-n"><li><b>Build:</b> <code>.\\scripts\\build.ps1</code>.</li><li><b>Install QEMU:</b> <code>winget install SoftwareFreedomConservancy.QEMU</code>.</li><li><b>Follow the README</b> to pick the board (<code>raspi4b</code> or <code>virt</code>).</li></ol>` },
        { h: 'Go deeper', html: `<ul class="list"><li><a href="${GH}/blob/main/PLAN.md">PLAN.md</a></li><li><a href="${doc('MEMORIA.md')}">MEMORIA.md</a></li><li><a href="${doc('SHELL.md')}">SHELL.md</a></li></ul>` },
      ],
      falta: ['A study path and exercises.', 'Screenshots of the Pi at each step.'],
      final: { h: 'Read the kernel', p: 'Start with the roadmap and run the boot on QEMU.', label: 'Open PLAN.md', href: `${GH}/blob/main/PLAN.md` },
    },
    privacidade: {
      title: 'Data only on the card',
      promise: 'Models, IRs and recordings stay on the card. By project rule, nothing of yours is sent unless you turn it on.',
      proof: [
        { n: 'Network only for the system', t: 'the Pi 500 has a validated network driver (package #0042); the update app uses it to download signed system updates, never data' },
        { n: 'No telemetry', t: 'no background services and no usage collection' },
      ],
      sections: [
        { h: 'Understand what lives where', html: `<ul class="list">
<li><b>On the card (<code>/dados</code>):</b> your models, IRs and recordings. The system update, which is not ready on the Pi yet, is designed not to touch that partition.</li>
<li><b>On your computer:</b> PluginBoard, on Windows, keeps the editing projects. What runs lives on the card.</li>
<li><b>Project rule:</b> InscenityOS sends nothing to the cloud unless you turn it on. The update status report is off by default.</li>
<li><b>This site:</b> inscenity collects no usage data from the site. It is hosted on Cloudflare, which, like any hosting provider, sees the visits and may receive connection-error reports from the browser (when the site cannot be opened).</li>
<li><b>Reporting a problem:</b> planned as an action of yours: you see the exact text and decide whether to send it or save it to a file. Not ready yet; today the way is to open a <a href="${GH}/issues/new">GitHub issue</a>.</li></ul>` },
        { h: 'Check it yourself', html: `<p>InscenityOS code is open (Apache-2.0): you can read and build it. The Raspberry Pi firmware (Broadcom and VideoCore) is closed and the project does not distribute it, so we do not promise a 100% auditable system.</p>` },
      ],
      falta: ['Network updates are not ready on the Pi yet: download and writing to staging work, the kernel swap on the card (A/B with tryboot) is missing.', 'Sending problem reports (opt-in) is only a plan.'],
      final: { h: 'Read the code', p: 'Everything that runs on the Pi is in the repository.', label: 'Open the repository', href: GH },
    },
    rust: {
      title: 'Pi 500 drivers in Rust',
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
    latencia: { title: 'Audio latency', desc: 'InscenityOS audio latency measurements on the Pi 500: what was measured and what has not been yet.', html: `
<p class="lead">The values below apply to the ${SCOPE}: not external analog latency, and not valid for other interfaces.</p>
<div class="stats"><div><b>@BEST_MS@</b><span>direct round trip (p50), @BEST_RATE@, guard @BEST_GUARD@, user-space rig, empty chain with no DSP@BEST_NOTE@ {m}</span></div><div><b>2 × 30 min</b><span>no drops, errors or underruns {m}</span></div><div><b>~68 µs</b><span>NAM A2 Full per 64-sample block, on the Pi 500 {m}</span></div></div>
<h2 class="verb">From the start to today</h2>
<table><thead><tr><th>Milestone</th><th>Round trip (median)</th><th>How</th></tr></thead><tbody>
<tr><td>Original (2.5 ms lead)</td><td><b>3.98 ms</b> {m}</td><td>user program, 48 kHz</td></tr>
<tr><td>Late mode</td><td><b>2.08 ms</b> {m}</td><td>user program, 48 kHz</td></tr>
<tr><td>No load, scheduler fixed</td><td><b>1.71 ms</b> {m}</td><td>user program, 48 kHz</td></tr>
<tr><td>Under load</td><td><b>1.56 ms</b> {m}</td><td>inside the audio thread, 48 kHz</td></tr>
<tr><td>User-space rig, best current value</td><td><b>@BEST_MS@</b> {m}</td><td>@BEST_RATE@, guard @BEST_GUARD@, empty chain@BEST_NOTE@</td></tr></tbody></table>
<p class="note">The rows use different measurement points and loads: "No load" is from the user program and "Under load" is inside the audio thread (the 0.15 ms difference between them cannot be attributed to the instrument alone) and the last is from the user-space rig, direct p50, empty chain. Details in <a href="${doc('AUDIO.md')}">AUDIO.md</a>${PTDOC}.</p>
<h2 class="verb">30-minute test</h2>
<table><thead><tr><th>Criterion</th><th>Result</th></tr></thead><tbody>
<tr><td>Lead</td><td>125 µs (1 packet) {m}</td></tr><tr><td>Median round trip</td><td>1.69 to 1.81 ms {m}</td></tr><tr><td>Jitter per minute within a run (aligned click)</td><td>3 to 6 µs; unaligned, 116 µs {m}</td></tr><tr><td>Plateau between runs</td><td>1510 to 1763 µs, in 125 µs steps {m}</td></tr>
<tr><td>Drops, errors and underruns</td><td>0, in two runs {m}</td></tr><tr><td>P99.9</td><td>2000 µs: at the 2.0 ms limit, not below {m}</td></tr></tbody></table>
<p class="note">Test configuration: Quantum ES 2, 48 kHz, 1-microframe block (125 µs), loopback, controller usb0, 9002 clicks per run (packages #0082 and #0085).</p>
<h2 class="verb">What is not measured yet</h2>
<table><thead><tr><th>Item</th><th>Status</th></tr></thead><tbody>
<tr><td>Latency with NAM and IR in the chain</td><td>not measured</td></tr>
<tr><td>External analog latency</td><td>not measured</td></tr>
<tr><td>Video and robotics</td><td>not measured</td></tr></tbody></table>
<p class="note">Bring your own NAM model and IR: InscenityOS ships none, and each one's license belongs to whoever made it.</p>
<h2 class="verb">Terms and acronyms</h2>
<table><thead><tr><th>Term</th><th>What it is</th></tr></thead><tbody>
<tr><td>Round trip</td><td>time (in ms or µs) between the sample written to the interface output and its return through the input, with the output cabled to the input (loopback)</td></tr>
<tr><td>p50, p99, p99.9</td><td>p50 is the median (half of the measurements fell below it); p99 and p99.9 are the values below which 99% and 99.9% of the measurements fell</td></tr>
<tr><td>µs, ms</td><td>microsecond (one millionth of a second) and millisecond (one thousandth); 1 ms = 1000 µs</td></tr>
<tr><td>Microframe</td><td>a 125 µs slice of high-speed USB 2.0; audio moves one at a time</td></tr>
<tr><td>Lead, guard</td><td>slack time the audio waits before entering the output queue; in the current campaign the guard goes from 1000 µs to 0</td></tr>
<tr><td>Underrun, drop</td><td>underrun: the output ran out of data in time; drop: a sample that did not arrive</td></tr>
<tr><td>Empty chain, DSP</td><td>DSP is signal processing; empty chain is pass-through, with no plugin at all</td></tr>
<tr><td>xHCI</td><td>the Pi 500 USB controller; usb0 and usb1 are the two controllers used in the tests</td></tr>
<tr><td>NAM, IR</td><td>NAM is a neural amplifier model; IR is the impulse response of a cabinet</td></tr>
</tbody></table>
<h2 class="verb">Under investigation</h2>
<p>Open fronts of the measurement campaign. <b>No number below is a final result:</b> each row says only what is already fact, and the numbers that appear are measured data, recorded in the repository; any reading of them is a hypothesis.</p>
<table><thead><tr><th>Front</th><th>What it is</th><th>What is already fact</th><th>Status</th></tr></thead><tbody>
<tr><td>Variable block (S0, S1, S2)</td><td>S0 is direct transport; S1 processes in fixed blocks of one microframe; S2 processes what arrived in each USB packet, without waiting to fill a block. Empty chain only</td><td>in the long run of #0176, the input packets carried only N and N+1 frames, never N−1. In #0181 (Pi, empty chain, guard 0, 1 boot, 47 clicks per step, 10 s steps with the sequence and output checked bit by bit), the rig internal trace recorded, from the capture arriving to the output packet completing, a p50 of 252 µs in S1 and 127 µs in S2 (32 of 32 steps, 96 and 48 kHz). In the loopback round trip, the chain p50 with S2 was 125 µs lower in 23 of 36 pairs, 250 µs lower in 2 and equal in 11; no pair got worse. Hypothesis: S2 saves 1 microframe (125 µs) on the host</td><td>hypothesis (guard 0 only, empty chain, 1 boot); not the highlighted value</td></tr>
<tr><td>DSP time budget per microframe</td><td>how long the chain can spend in each call before the audio drops frames; measured with a synthetic delay (busy wait) fixed per call</td><td>in #0182 (Pi, empty chain, guard 0, 1 stream opening per rate, one 6.4 s step per delay, delays from 0 to 250 µs), S1 dropped no input frames with a 120 µs delay per block and dropped them at 125 µs, at all 3 rates (4706, 15557 and 1634 frames at 96, 192 and 48 kHz). S2 dropped no frames up to 250 µs, at all 3 rates, and the chain p50 rose in steps of 125 µs. Hypothesis: the DSP budget per microframe is close to 120 µs in S1</td><td>hypothesis (1 boot); S2 with the real chain cost, proportional to the frames, was not measured</td></tr>
<tr><td>S1 × S2 under the same latency limit (LCPC, phase 1)</td><td>compare S1 (fixed block) and S2 (variable block) while each 125 µs microframe receives a synthetic processing load from 0 to 126 µs; 192 kHz only, empty chain</td><td>in #0189 (Pi, guard 0, 3 stream openings × 3 repetitions per load, 8.4 s and 37 clicks per step, 282 steps), the block start wait was 125 µs in S1 and 0 µs in S2 in every valid step. In 108 S1 × S2 pairs (same opening, load and repetition) there are two criteria, which do not replace each other. In the chain (measured click), latency was lower in S2 in 57, equal in 38 and higher in 13; median −125 µs, mean −69 µs. On the host (inferred trace), S1 was higher in 48, equal in 59 and S2 higher in 1. The load ceiling was 123 µs of processing per microframe in both modes; at 124 µs both drop frames. Valid steps (0 lost frames, 0 errors, 0 underruns, sequence and output checked bit by bit): 216 of 216, from 0 to 123 µs. Hypothesis: the variable block reduces or matches the latency below about 120 µs per microframe, with no frame loss observed, and does not raise the processing ceiling</td><td>hypothesis (282 steps in 3 openings, 1 boot); the long validation was not done; the chain p99 is exploratory (with 37 clicks per step the p99 is the maximum itself; it is only valid with 100 clicks or more, and p99.9 with 1000 or more); per-packet integrity is not instrumented yet, so “no lost clicks” does not prove full integrity</td></tr>
<tr><td>Stability per 30 s step (LCPC, phase 2, stage 1)</td><td>repeat the S1 × S2 comparison with 30 s steps instead of 8.4 s, at loads of 0, 100, 120 and 123 µs per microframe, with 124 µs as the negative control; 192 kHz only, empty chain</td><td>in #0192 (Pi, guard 0, 3 stream openings, 147 clicks per step, 60 data steps), the 2 steps of 30 s of each variant (with a pause and the capture discarded between them; they are not equal to a continuous 60 s) were valid in all 24 variants from 0 to 123 µs (3 openings × 2 modes × 4 loads): 0 lost frames, 0 errors, 0 underruns, sequence and output checked bit by bit. The observed ceiling is still 123 µs; at 124 µs the 6 control steps were invalid (3 openings × 2 modes). After 124, the load-0 step returned to the initial plateau (±5 µs) in 5 of 6 cases; opening a1 failed in S2, 125 µs higher. In 27 valid S1 × S2 pairs, in the chain S2 was lower in 13, equal in 12 and higher in 2; on the host (inferred trace), S2 was higher in 0. Comparing with #0189 (52.8%, 35.2% and 12.0% of 108 pairs) holds only with the caveat that the matrices differ (8.4 s steps and 37 clicks versus 30 s and 147). Hypothesis: the S2 advantage and the 123 µs ceiling hold in 30 s steps</td><td>hypothesis (1 boot, 3 openings); the chain p99 is exploratory (about 147 clicks per step and about 882 across the 3 openings, below 1000); per-packet integrity is not instrumented; 5 minutes per variant has not been measured yet</td></tr>
<tr><td>AutoConfig at 48 kHz (empty chain)</td><td>choose on its own the block mode (S2 or S1 with a 1-microframe block), the guard and the operating load, with integrity as a hard filter and then the lowest latency; 48 kHz, N = 6 samples per microframe</td><td>in #0201 (Pi, 1 run of 101 steps of 30 s, 147 clicks per step, guard 0): the chain p50 was 1749 to 1750 µs in S2 and 1750 to 1875 µs in S1 with no load; with a load of 116.7 µs per microframe, 1750 to 1875 µs in S2 and 1874 to 2000 µs in S1. Steps with integrity: 98 of 101 (3 failed; 1 of them in S1, load 0). Call aggregation starts between 123.00 and 123.70 µs per microframe in both modes. At 125 µs per microframe there was real loss (3006 frames in S2, 9417 in S1) and, in the 3 repetitions of each, the chain returned to its initial p50 in 1.0 s. Hypothesis: with the empty chain at 48 kHz, S2 and S1 with a 1-microframe block are about 1 microframe (125 µs) apart, and the operating load of 116.75 µs per microframe keeps both intact</td><td>hypothesis (1 run, 1 boot); the per-step p99 is exploratory (147 clicks, below 1000); layer 3 (reserved openings) was measured (6 of 6 intact), layers 2 (another boot) and 5 (soak) were not, and layers 1 and 4 are partial; empty chain only (no NAM, IR or effects)</td></tr>
<tr><td>Plugin cost on the Pi</td><td>how much time each audio plugin spends per block, compared with the block budget</td><td>in #0201 (Pi, rig simulator, 6000 blocks of 64 samples at 48 kHz, budget of 1333 µs per block): gate, 1 equalizer and gate with 3 equalizers spent 0.6 to 1.4 µs on average (worst block up to 2.8 µs); the delay, 5.1 to 5.3 µs (worst block 6.5 µs); the octave, 11.2 to 21.3 µs on average, with a p50 of about 1 µs, a p99 of about 647 µs and a worst block of 648 µs, 48.6% of the block, at the 3 intervals tested (−12, +12 and +7 semitones). No block went over 50% or 100% of the budget. The pre-registered octave criterion (worst block above 50% or any above 100% = fail) passed by 1.4 percentage points. Hypothesis: the octave cost is concentrated in a few blocks (p50 of 1 µs against a p99 of 647 µs) and leaves little margin to add other plugins in the same block</td><td>hypothesis (simulator on the Pi, without the real Quantum audio and without chaining the plugins with NAM and IR); measured at 48 kHz only</td></tr>
<tr><td>AutoConfig at 96 kHz (empty chain)</td><td>repeat AutoConfig at 96 kHz, with N = 12 samples per microframe, and compare it with the 48 kHz one</td><td>in #0202 (Pi, 1 run of 111 steps of 30 s, 147 clicks per step, guard 0): the chain p50 with no load was 1500 to 1624 µs in S2 and 1375 to 1625 µs in S1 with a 1-microframe block; with a load of 116.15 µs per microframe, 1500 to 1750 µs in both (at 48 kHz, in #0201: 1749 to 1875 µs with no load). Steps with integrity: 109 of 111; the 2 that failed are the overloads of 125 µs per microframe, with real loss (11872 frames in S2 and 27092 in S1), and in the 3 repetitions of each the chain returned to its initial p50 in 1.0 s. Call aggregation starts between 122.40 and 123.00 µs per microframe in both modes. Hypothesis: the higher rate moves the empty-chain latency floor down (in S2, from 1749–1750 µs at 48 kHz to 1500–1624 µs at 96 kHz, no load). What would refute it: the 96 kHz p50 falling inside the 48 kHz range between stream openings</td><td>hypothesis (1 run and 1 boot per rate; it does not separate the rate effect from the opening effect, which already varies by 2 to 4 plateaus of 125 µs); the per-step p99 is exploratory (147 clicks, below 1000); layer 3 (reserved openings) was measured (6 of 6 intact), layers 2 (another boot) and 5 (soak) were not, 1 and 4 are partial; AutoConfig at 192 kHz is in the next row (#0200)</td></tr>
<tr><td>Plugin cost on the Pi (second run)</td><td>repeat the per-block cost and add mute, meter, metronome and tuner</td><td>in #0202 (Pi, rig simulator, 6000 blocks of 64 samples, budget of 1333 µs per block; <b>at 48 kHz</b>, not 96 kHz, although the package is a 96 kHz one), 12 cases: the octave worst block was 647.1 to 647.5 µs (48.5% to 48.6% of the block), as in #0201; mute, meter and metronome spent 0.3 to 1 µs on average; the tuner on, 55.6 µs on average and 64.2 µs in the worst block (4.8% of the block). No block went over 50% or 100% of the budget</td><td>repeated data; 48 kHz only, in the simulator, without chaining plugins</td></tr>
<tr><td>Latency floor by sample rate</td><td>see how the empty-chain p50 changes between 48, 96 and 192 kHz, with guard 0</td><td>two methods, which are not comparable with each other. Rig openings (#0179, 30 openings per rate, no S1/S2): median of the p50s of 1750 µs at 48 kHz (range 1624 to 2000), 1500 µs at 96 kHz (range 1375 to 1750) and 1375 µs at 192 kHz (range 1125 to 1625). AutoConfig (#0201 at 48 kHz and #0202 at 96 kHz, no load): S2 1749 to 1750 µs and 1500 to 1624 µs; S1 with a 1-microframe block 1750 to 1875 µs and 1375 to 1625 µs. AutoConfig at 192 kHz (#0200, no load): S2 1125 to 1625 µs; S1 with a 1-microframe block 1499 to 1624 µs. Hypothesis: the higher rate moves the empty-chain latency floor down</td><td>hypothesis (openings from different boots and packages in the rig; 1 run and 1 boot per rate in AutoConfig; it does not separate the rate effect from the opening effect, which already varies by 2 to 4 plateaus of 125 µs); deciding test: a sweep of openings with 3 boots or more per rate, S1 and S2 on the same opening</td></tr>
<tr><td>AutoConfig at 192 kHz (empty chain)</td><td>run AutoConfig at 192 kHz, with N = 24 samples per microframe, and compare it with 48 and 96 kHz</td><td><b>Correction:</b> an earlier version of this page said AutoConfig had not run at 192 kHz; it did, in #0200. Data (Pi, 1 run of 94 steps of 30 s, 147 clicks per step, guard 0): the chain p50 with no load was 1125 to 1625 µs in S2 and 1499 to 1624 µs in S1 with a 1-microframe block; with load, 1250 to 1500 µs in S2 (114.95 µs per microframe) and 1250 to 1624 µs in S1 (71.85 µs per microframe). Steps with integrity, by the criterion computed from the scenarios file (0 losses, 0 underruns, sequence and output checked bit by bit; without the kernel input and output error counters): 92 of 94 (S2 46, S1 with a 1-microframe block 41, S1 with a 4-microframe block 5). The 2 that failed have real loss: S1 at 123.7 µs per microframe (27446 frames) and S2 at 124 µs (4567 frames). Recovery after the overload was measured in S1 (recovers) and was not measured in S2. Layer 3 (6 reserved openings) <b>failed</b>: the p50s were 1375, 1500, 1500, 1250, 1500 and 1500 µs, outside the pre-registered range of 1375 to 1500 µs ± 67 µs. Hypothesis: at 192 kHz the p50 varies between openings more than the pre-registered range assumed (4 distinct values within 250 µs across the 6 openings)</td><td>hypothesis (1 run, 1 boot); without the kernel error counters; the per-step p99 is exploratory (147 clicks, below 1000); layers 2 (another boot) and 5 (soak) were not measured and 4 is partial; S2 recovery not measured; what would refute it: repeated openings with a narrow range; test: a sweep of openings with 3 boots or more</td></tr>
<tr><td>Light plugin variants (octave and tuner)</td><td>reduce the octave worst block and the tuner cost without changing the average</td><td>in #0203 (Pi, rig simulator, 6000 blocks of 64 samples at 48 kHz, budget of 1333 µs per block): the octavesp variant of the octave had its worst block at 111.7 to 111.8 µs (8.4% of the block) against 647.9 to 648.2 µs (48.6%) for the original, with a similar average (12.1 to 22.1 µs against 11.3 to 21.4 µs), at the 3 intervals tested (−12, +12 and +7 semitones). The tunerlite variant of the tuner had an average of 1.2 µs and a worst block of 22.4 µs (1.7% of the block) against 55.6 µs and 63.9 µs for the original. The cost of the 12 plugins repeated #0202 with the worst block within 1.1 µs. Hypothesis: the octave worst block is a burst of the overlap algorithm and the variant spreads it; another hypothesis: the worst block on the Pi repeats between packages</td><td>hypothesis (1 package, 1 boot; 48 kHz; isolated plugins, the variant has not been measured inside the chain under real load or with 1 million blocks)</td></tr>
<tr><td>Real processing load on the Quantum</td><td>measure the Quantum while NAM and IR chains run on 3 cores of the Pi</td><td>in #0203 (Pi, 5 loads: 0, 1, 2 and 3 chains and 2 chains with octave; 9 steps from 2500 to 125 µs of lead per load, 15 clicks per step, 45 steps): 0 losses, 0 errors, 0 underruns and no pause above 5 ms; jitter of 0.11 to 0.12 ms in every load. The cost of each chain, at 100% occupancy, was 76 µs on average per block of 64 samples (worst block 87.7 to 151.9 µs, 6.6% to 11.4% of the block); the octave in that load, 11.6 µs on average and a worst block of 652.1 µs (48.9%). Hypothesis: the 3-core load does not degrade the Quantum audio</td><td>hypothesis (1 package, 1 boot, 48 kHz); the input signal level changed between loads (−34.9 to −20.5 dBFS), so the margin over the noise (8.0 against 22.4 dB) follows the signal level, not the load; it still needs repeating with 4 or more processes, 3 boots or more, and at 96 and 192 kHz</td></tr>
<tr><td>Resampler cost on the Pi</td><td>the cost of converting the rate of a processing chain (multirate), per block of 64 samples at the high rate</td><td>in #0203 (Pi, rig simulator, 20000 blocks): an average of 2.9 to 3.0 µs at quality 0 and 7.7 to 8.0 µs at quality 1 (worst block 4.1 to 10.1 µs, up to 0.8% of the block), at 96 and 192 kHz; QEMU projected averages of 23 to 63 µs. The quality 1 average is above the pre-registered limit of about 6 µs per resampler (for 8 chains at 192 kHz); quality 0 is below it. Hypothesis: the resampler cost is small compared with the chain (about 76 µs) and the price of multirate is in the delay</td><td>hypothesis; the resampler delay was not measured on the Pi (cost only); 8 chains at 192 kHz with a resampler were not measured</td></tr>
<tr><td>NAM + IR steps in AutoConfig (no round trip)</td><td>measure the loop cost and the latency at each chain step (D0 empty, D1 gain, D2a/D2b NAM, D2c IR, D3 NAM + IR) in S1 and S2</td><td>in #0206 (Pi, 104 data steps): <b>96 of 104 steps failed</b> (causes per session: floor not found in the sweep in 24, live stream stalled in 22) and the 8 intact ones have no round-trip p50. So <b>there is no per-step latency</b>. Loop cost, with the synthetic load of 62.5 µs per microframe subtracted (net cost minus D0): D2a 13.3 to 13.4 µs, D2b 28.85 to 28.9 µs, D2c 28.2 to 28.3 µs; the D3 one is not published, because it varies from 29 to 47 µs between mode and load in non-intact steps. These costs come from steps almost all non-intact: they are a measure of the loop when it ran, not a cost in validated operation. The direct p50 of the 8 intact steps (1 per cell): D2a 1520 to 1634 µs and D2b 1744 to 1848 µs. Hypothesis: the failures do not come from the NAM cost, because D0 (empty chain) and D1 (gain) failed like the rest, with the same causes; another hypothesis: they come from the test mechanism (the floor sweep and the stream that stalled). What would refute it: failure only in the steps with NAM; deciding test: D0 alone</td><td>hypothesis (1 package, 1 boot); the 8 intact steps are 1 per cell, so the direct p50 has no range; what would refute it: the same steps intact on repetition; deciding test for the p50: repeat with intact steps</td></tr>
<tr><td>Cost per block, 6 to 64 samples (48 kHz)</td><td>see how the cost of NAM, octave and tuner changes with block size</td><td>in #0206 (Pi, rig simulator, 20000 blocks per size, 48 kHz): at the 6-sample block (budget of 125 µs), NAM Full alone had an average of 8.3 µs, p50 of 7.2 µs and worst block of 30.1 µs (24% of the block); NAM Lite, average 2.9 µs and worst block 13.5 µs (10.8%). At the 64 block (budget of 1333 µs): NAM Full average 63.7 µs and worst block 75.0 µs (5.6%); NAM Lite 22.9 and 28.8 µs (2.2%). The original octave had a worst block of 645 to 648 µs at every size, that is 516% of the 6-sample block; the alternative variant, 11.0 to 12.0 µs (8.8% to 9.6%) at the 6 block. The original tuner had a worst block of 1082 µs (216%) at the 24 block, and the light variant, 8.8 µs (7.1%) at the 6 one. Hypothesis: the octave worst block is a fixed burst of about 645 µs, independent of block size, and only fits the budget from the 64 block up</td><td>hypothesis (1 package, 1 boot; simulator, isolated plugins); the tuner spike at the 24 block appears at 1 size only and was not repeated</td></tr>
<tr><td>Real load at a 6-sample block (0 to 4 chains)</td><td>measure the Quantum with 0 to 4 chains (gate, NAM, EQ, delay) running and, in the last, an octave</td><td>in #0206 (Pi, 5 loads, 9 lead steps per load, 14 clicks per step, 630 clicks): 0 losses, 0 errors, 0 underruns and no pause above 5 ms; jitter of at most 0.12 ms; audio gap of at most 57 µs. Each chain had an average of 9.0 to 9.1 µs per block and a worst block of 30.0 to 55.3 µs (24% to 44% of the 125 µs block). The octave in that load had a worst block of 1228 µs (982% of the block). Hypothesis: at the 6-sample block, 4 NAM chains on 3 cores do not degrade the Quantum; another hypothesis: the octave worst block, far above the budget, does not show in the audio because it runs on another core, off the Quantum path</td><td>hypothesis (1 package, 1 boot, 48 kHz); the lead measured per load (median 1.58 to 4.2 ms) is that of the test step, not a new floor; it still needs repeating with 3 boots or more and at 96 and 192 kHz</td></tr>
<tr><td>Quality-2 resampler on the Pi</td><td>measure the cost of resampler quality 2, per block of 64 samples at the high rate, against the limit of about 6 µs</td><td>in #0208 (Pi, rig simulator, 20000 blocks of 64 samples): at 192 kHz, quality 2 with an average of 3.9 µs, p50 of 3.9 µs and worst block of 5.1 µs (0.4% of the 1333 µs block), against 7.8 µs average at quality 1; at 96 kHz, quality 2 with an average of 3.9 µs and worst block of 5.2 µs. The pre-registered limit of about 6 µs average per resampler is met by quality 2. Hypothesis: quality 2 fits the budget of 8 chains at 192 kHz</td><td>hypothesis (1 package, 1 boot; 48 kHz chain); <b>the resampler delay was not measured on the Pi</b> (the simulator does not return the audio); the PC prototype value is not a Pi one; what would refute it: an average above about 6 µs in another run; 8 chains with a resampler were not measured</td></tr>
<tr><td>Cost of a 2 s reverb per block</td><td>measure the cost of 1, 2 and 8 reverbs (2 s impulse response, room mode) at a 6-sample block</td><td>in #0208 (Pi, rig simulator, 48 kHz, 20000 blocks of 6 samples, budget of 125 µs): 1 room with an average of 3.4 µs and worst block of 42.5 µs (34%); 2 rooms on a bus with an average of 10.0 µs and worst block of 99.7 µs (80%); 8 rooms (one per chain) with an average of 58.0 µs and worst block of 308 µs (246%). Hypothesis: the reverb fits the 6-sample block up to 2 rooms and 8 rooms exceed the budget in the worst block</td><td>hypothesis (1 package, 1 boot; isolated plugin, without the chains running alongside); what would refute it: 8 rooms with a worst block below 125 µs in another run</td></tr>
<tr><td>Cost of 1 and 8 NAM + IR chains at a 6-sample block</td><td>see whether 8 chains (NAM Full + IR) fit in the 6-sample block (125 µs)</td><td>in #0208 (Pi, rig simulator, 48 kHz, 20000 blocks of 6 samples): 1 chain (NAM Full + IR) with an average of 9.6 µs, p50 of 7.4 µs and worst block of 30.4 µs (24%); 8 chains with an average of 114.3 µs, p50 of 82.4 µs, p99.9 of 566 µs and worst block of 594 µs; 2603 of the 20000 blocks (13%) were above 125 µs. The ratio of 8 chains to 1 was 11.9 times on average and 11.1 times on p50 (linear would be 8). Hypothesis: 8 chains do not fit the 6-sample block in the worst block, although the p50 does; another hypothesis: the cost grows more than linearly with the number of chains</td><td>hypothesis (1 package, 1 boot); simulator, not the real loop: the AutoConfig steps with 8 chains failed in 58 of 60 steps and give neither round trip nor loop cost; what would refute it: a worst block below 125 µs with 8 chains in the real loop, intact</td></tr>
<tr><td>IR cost across 8 files at 48 and 96 kHz</td><td>measure the per-block cost of an IR in different formats and lengths (48 kHz: 16 and 24 bits, mono and stereo, 32-bit float; 96 kHz: 24-bit mono and stereo, 32-bit float of 1000 ms)</td><td>in #0210 (Pi, rig simulator, 48 kHz, 20000 blocks of 6 samples, budget of 125 µs; 8 IRs at 48 and 96 kHz, 1 run per IR): average of 1.3 to 1.6 µs, p50 of 0.2 µs in all, p99.9 of 18.4 to 19.4 µs and worst block of 18.7 to 21.9 µs; the largest is the 96 kHz, 32-bit float, 1000 ms IR, with an average of 1.6 µs and a worst block of 21.9 µs (18% of the block). No block went over 100% of the budget; declared latency of 0 samples in all. Hypothesis: the cost follows the IR length, not the format (the average stays at 1.3 µs from 53 to 105 ms and rises to 1.5 µs at 249 ms and 1.6 µs at 1000 ms)</td><td>hypothesis (1 package, 1 boot, 1 run per IR, no noise estimate); the format changes together with the length at the ends (the two IRs above 105 ms differ in format and rate); the length of 4 of the 8 IRs is not in the map; what would refute it: variation between formats of the same length larger than the one by length; test: the same IR in several formats and the same format at several lengths</td></tr>
<tr><td>Round trip in the real loop with an IR (48 and 96 kHz)</td><td>measure the round-trip latency of the chain with an IR, in S1 (fixed block) and S2 (variable block), against the empty chain (D0)</td><td>in #0210 (Pi, 48 kHz chain, 8 steps of 15 s per IR: 2 runs, 2 configs, 2 loads; 72 clicks per step; 48 and 96 kHz IRs): 55 of 56 steps intact (8 of 8 in each of 6 IRs and 7 of 8 in 1). D0 had a p50 of 1750 µs (S1) and 1749 µs (S2). Difference of the p50 against D0 (median of the pairs, no load and with a 62.5 µs load): in S1 from 0 to +125 µs (the 96 kHz, 24-bit mono IR, +62 µs); in S2 from −62 to +1 µs. Declared latency of 0 samples in all. Before, in packages #0206 and #0208, the intact steps with a round trip were 8 of 104 and 2 of 60. Hypothesis: the failures of those packages came from the output refusing with settling turned off; another hypothesis: they came from the change of chain (here IR only, there NAM + IR). Hypothesis: S2 sits about 1 plateau of 125 µs below S1 with an IR</td><td>hypothesis (1 package, 1 boot; 2 runs per cell, no confidence interval; the 125 µs difference is the quantization plateau of the round trip); the package changed the chain and the settling at the same time, so the two explanations do not separate; what would refute the first: general failures again with settling on; test: NAM + IR with settling on; the 44.1 and 88.2 kHz IRs are not here (run before the scope decision)</td></tr>
<tr><td>Determinism of opening the stream</td><td>why the latency plateau shifts in 125 µs steps from one stream opening to another</td><td>the shift happens (see the case study). Data from #0179 (empty chain, guard 0, 22 clicks per opening): across 90 reopenings (30 per rate, same boot) and 10 boots, the chain p50 fell on 4 or 5 plateaus 125 µs apart; a fresh boot does not differ from a reopening; the recorded microframe phase does not separate the plateaus. The cause is still unexplained, and two experiments to reproduce a plateau had no effect</td><td>hypothesis; cause under investigation</td></tr>
<tr><td>Long-run stability</td><td>repeat the long runs at guard 0, including under CPU load</td><td>two 30 min runs (48 kHz, rig kernel) and 60 s runs per rate (6 in #0179, 297 clicks each), without load, closed with 0 errors, 0 underruns and 0 drops</td><td>without load: done; with load: to be measured</td></tr>
<tr><td>USB topology and xHCI envelope</td><td>the effect of the port and the controller, and how far the controller can go, on latency and stability</td><td>every measurement cited here uses the Quantum on controller usb0, port 2, and the keyboard on usb1, port 2; no other topology was compared</td><td>not measured</td></tr>
</tbody></table>
<h3>Experimental history</h3>
<table><thead><tr><th>Package</th><th>What it was</th><th>Status</th><th>Source</th></tr></thead><tbody>
<tr><td>#0184 (LCPC, phase 1)</td><td>first run of the S1 × S2 comparison under the same latency limit, at 192 kHz</td><td><b>partial data</b>: 83 of the 251 planned steps ran, because the shell truncated the list of loads. It is not used to decide S1 × S2 and is not the current result; the most recent reference for the comparison is #0189 (row above)</td><td><a href="${doc('LCPC_ANALISE_EXISTENTES.md')}"><code>LCPC_ANALISE_EXISTENTES.md</code></a>, <a href="${doc('TAXAS_CONSOLIDADO.md')}"><code>TAXAS_CONSOLIDADO.md</code></a></td></tr>
</tbody></table>
<p class="next"><a class="btn" href="@/musico/">Build your rig</a></p>` },
    zero: { title: 'From scratch, straight on the hardware', desc: 'A Rust kernel written from scratch for the Raspberry Pi 500, not derived from Linux or BSD.', html: `
<p class="lead">The Pi firmware loads the kernel and it talks straight to the hardware: HDMI, memory, four cores, SD card, USB and keyboard. Own kernel, not derived from Linux or BSD, with no U-Boot and no UEFI.</p>
<div class="stats"><div><b>438 µs</b><span>the same read loop with cache on; without cache, 183,834 µs {m}</span></div></div>
<h2 class="verb">From boot to shell</h2>
<ol class="phases"><li><b>Boot and HDMI.</b> The firmware hands over 16 bpp by default; the kernel now asks for the real depth.</li><li><b>Exceptions, GIC and timer.</b></li><li><b>Memory:</b> DTB, frames, MMU and heap. The Pi's 8 GB are read from the device tree.</li><li><b>Processes:</b> threads, EL0, syscalls and ELF.</li><li><b>Multicore:</b> all 4 cores via PSCI.</li><li><b>SD card and FAT32</b> with long names and lowercase paths.</li><li><b>USB keyboard:</b> the kernel sets up PCIe and RP1 by itself and speaks xHCI.</li><li><b>Shell and programs</b> in Rust.</li></ol>
<h2 class="verb">Three boards, one codebase</h2>
<table><thead><tr><th>Board</th><th>Used for</th></tr></thead><tbody><tr><td>Raspberry Pi 500</td><td>The real target</td></tr><tr><td>QEMU <code>raspi4b</code></td><td>Mailbox, SDHCI, spin table</td></tr><tr><td>QEMU <code>virt</code></td><td>PCIe, xHCI, USB keyboard</td></tr></tbody></table>
<p class="next"><a class="btn" href="@/estudante/">Read the kernel</a></p>` },
    aberto: { title: 'Open and free', desc: 'InscenityOS code is public under the Apache License 2.0.', html: `
<p class="lead">InscenityOS code is public under the <b>Apache License 2.0</b>: you may use, study, modify and redistribute it, including in commercial projects, keeping the notices.</p>
<div class="grid"><article class="card"><h3>License</h3><p><a href="${GH}/blob/main/LICENSE">Apache License 2.0</a>, for InscenityOS code only. Third-party components are listed in <a href="${GH}/blob/main/NOTICE">NOTICE</a>.</p></article>
<article class="card"><h3>Code</h3><p>Kernel, programs, plugins and scripts at <a href="${GH}"><code>github.com/sergioleal/leanos</code></a>.</p></article></div>
<h2 class="verb">NAM models and IRs</h2>
<p><b>Bring your own NAM model and IR: InscenityOS ships none.</b> The license of each belongs to whoever made it. Third-party models and IRs are not part of the project and are not covered by the Apache License 2.0.</p>
<h2 class="verb">Build and contribute</h2>
<ol class="steps-n"><li><code>git clone ${GH}.git</code></li><li><code>.\\scripts\\build.ps1</code> produces <code>out\\leanos.img</code>.</li><li>Run it on QEMU (see the <a href="${GH}/blob/main/README.md">README</a>).</li></ol>
<ul class="list"><li>File names and system paths are lowercase.</li><li>Every app in <code>user/src/bin</code> needs a line in <code>user/app_icons.txt</code>.</li><li>Comments and documentation are in Portuguese.</li></ul>
<h2 class="verb">Report a problem</h2>
<p>Today the way is to open a <a href="${GH}/issues/new">GitHub issue</a>. A report from inside InscenityOS is planned as an action of yours, with the exact text in view and sent only if you confirm; it is not ready yet.</p>
<p class="next"><a class="btn" href="${GH}">Open the repository</a></p>` },
    docs: { title: 'Technical documentation', desc: 'The InscenityOS technical documents in the repository (in Portuguese).', html: `
<p class="lead">The technical documents live in the repository on GitHub, in Portuguese. The documents were written with the system's previous name.</p>
<h2 class="verb">Rig, latency and plugins</h2>
<ul class="list"><li><a href="${doc('AUDIO.md')}"><code>AUDIO.md</code></a>: USB audio, measured latency, test rounds</li><li><a href="${doc('RIG.md')}"><code>RIG.md</code></a>: the board player and the package</li><li><a href="${doc('RIG_KERNEL.md')}"><code>RIG_KERNEL.md</code></a>: the lean rig kernel</li><li><a href="${doc('LOPS.md')}"><code>LOPS.md</code></a>: the plugin specification</li><li><a href="${doc('PLUGINS.md')}"><code>PLUGINS.md</code></a>: plugin plan and architecture</li><li><a href="${doc('UAC.md')}"><code>UAC.md</code></a>: USB Audio Class</li></ul>
<h2 class="verb">Kernel</h2>
<ul class="list"><li><a href="${GH}/blob/main/PLAN.md"><code>PLAN.md</code></a>: roadmap and phase status</li><li><a href="${doc('SHELL.md')}"><code>SHELL.md</code></a>: the shell</li><li><a href="${doc('STORE.md')}"><code>STORE.md</code></a>: storage in /dados</li><li><a href="${doc('MEMORIA.md')}"><code>MEMORIA.md</code></a>: memory</li><li><a href="${doc('TESTES.md')}"><code>TESTES.md</code></a>: tests</li></ul>` },
  },
};
