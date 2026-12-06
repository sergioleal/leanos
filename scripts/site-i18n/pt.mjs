// Textos do site em português (idioma da raiz). Marcadores: {m} {e} {g} = selos medido/estimado/meta;
// href="@/caminho/" = link interno (o gerador resolve idioma e profundidade).
// Regra de conteúdo: só o medido; vídeo e robótica sem medição; o InscenityOS não distribui modelos NAM/IR.
const GH = 'https://github.com/sergioleal/leanos';
const doc = (f) => `${GH}/blob/main/docs/${f}`;
const SCOPE = 'PreSonus Quantum ES 2 (USB), num Pi 500, em loopback (cabo Main 1 → entrada 1)';

export default {
  lang: 'pt-BR', code: 'pt', other: 'EN',
  tags: { m: 'medido', e: 'estimado', g: 'meta' },
  ui: {
    devbar: 'Esboço · não publicado',
    skip: 'Pular para o conteúdo',
    langhint: 'This site is also in English.', langhintGo: 'Read in English',
    nav: { caso: 'Estudo de caso', rig: 'Monte seu rig', plugin: 'Escreva um plugin', measure: 'Medições', docs: 'Docs' },
    also: 'Veja também', docsNote: '', footer: '© 2026 Sergio Leal · inscenity ·', license: 'Apache License 2.0',
    titleHome: 'InscenityOS: feito do zero, para baixa latência',
    descHome: 'inscenity é o projeto; o InscenityOS é o sistema dentro dele: kernel próprio em Rust, escrito do zero, que roda direto no Raspberry Pi 500. O InscenityOS inteiro cabe num cartão micro SD.',
    scope: SCOPE,
  },
  hero: {
    l1: 'Feito do zero. Para baixa latência.', l2: 'Num microSD.', sub: 'Kernel próprio, não derivado de Linux nem de BSD: o InscenityOS inteiro cabe num micro SD e o Pi 500 liga direto nele.',
  },
  home: {
    spot: { h: 'PreSonus Quantum ES 2: @BEST_MS@', lead: 'Ida e volta de áudio USB no Pi 500, medida pelo InscenityOS, ao lado dos valores publicados por terceiros para a mesma interface.', big: '@BEST_MS@', bigT: 'ida e volta direta (p50), @BEST_RATE@, guarda @BEST_GUARD@, rig de usuário, cadeia vazia sem DSP; Quantum ES 2, USB, loopback@BEST_NOTE@ {m}', rates: 'Por taxa, no rig de usuário (guarda de 125 µs, cadeia vazia): @RATES125@.', src: 'Fontes e metodologia no estudo de caso.', cta: 'Leia o estudo de caso' },
    numbers: { h: 'Números', items: [
      { n: '@BEST_MS@', t: 'ida e volta direta (p50), @BEST_RATE@, guarda @BEST_GUARD@, rig de usuário, cadeia vazia sem DSP, Quantum ES 2, USB, loopback@BEST_NOTE@ {m}' },
      { n: '3 a 6 µs', t: 'jitter por minuto dentro de uma partida, Quantum ES 2 {m}' },
      { n: '~68 µs', t: 'NAM Full por bloco de 64 amostras no Pi 500 (NAM A2); NAM Lite ~24 µs; IR de caixa de 4 mil taps ~10 µs {m}' },
      { n: '2 × 30 min', t: 'sem perda, erro nem underrun {m}' } ],
      not: 'Ainda sem medida: latência com NAM e IR na cadeia, outras interfaces, latência analógica externa, vídeo e robótica.' },
    steps: { h: 'Em três passos', items: [
      '<b>Cartão.</b> Monte a imagem com os scripts do repositório e grave no micro SD.',
      '<b>Modelos.</b> Traga seu <code>.nam</code> e sua IR, converta e copie para <code>/dados</code>.',
      '<b>Tocar.</b> O arquivo <code>/autostart</code> abre o <code>rig</code> direto.' ],
      note: 'Hoje o cartão sai dos scripts; não há instalador.', cta: 'Ver o passo a passo', href: '@/musico/#monte' },
    inside: { h: 'O que há dentro', cards: [
      { ey: 'Kernel', h: 'Kernel em Rust', p: 'Do boot ao shell, direto no hardware.', href: '@/estudante/' },
      { ey: 'Áudio', h: 'USB e áudio de baixa latência', p: 'xHCI e USB Audio Class: @BEST_MS@ de ida e volta@BEST_IND@ {m}', href: '@/latencia/' },
      { ey: 'Plugins', h: 'LOPS', p: 'Plugins por bloco de áudio; NAM Full ~68 µs {m}', href: '@/plugins/' },
      { ey: 'Rig', h: 'Rig', p: 'Toca pacotes de NAM e IR e liga direto no boot.', href: '@/musico/' },
      { ey: 'Editor', h: 'PluginBoard', p: 'Edita o rig no Windows; o cartão executa.', href: 'DOC:RIG.md' } ] },
    open: { h: 'Aberto e gratuito', p: 'Código sob Apache License 2.0, no GitHub. Traga seus modelos NAM e IRs: o projeto não distribui nenhum.', cta: 'Abrir o repositório' },
    next: { h: 'O que vem a seguir', items: [
      'DSP em etapas: ganho, NAM e IR, com medida a cada etapa.',
      'Atualização pela rede: ainda não está pronta no Pi.',
      'Vídeo e robótica: sem medição ainda.' ] },
  },
  panels: [
    { slug: 'musico', ey: 'Guitarra', ic: '🎸', kind: 'main', hook: 'Rig de guitarra num micro SD', sub: '@BEST_MS@ de ida e volta@BEST_IND@, sem cadeia DSP (Quantum ES 2, USB, loopback) {m}', cta: 'Monte seu rig' },
    { slug: 'plugins', ey: 'Plugins', ic: '🧩', kind: 'second', hook: 'Plugins em microssegundos', sub: 'NAM Full: ~68 µs por bloco de 64 amostras {m}', cta: 'Escreva um plugin' },
    { slug: 'maker', ey: 'Aparelhos', ic: '🔌', kind: 'sm', hook: 'Aparelho dedicado, direto no hardware', sub: 'O arquivo /autostart abre o programa', cta: 'Monte um aparelho' },
    { slug: 'integrador', ey: 'Tempo real', ic: '⚙️', kind: 'sm', hook: 'Laço de tempo real num núcleo reservado', sub: 'Jitter de 3 a 6 µs dentro de uma partida, no áudio (Quantum ES 2) {m}', cta: 'Veja as medições' },
    { slug: 'estudante', ey: 'Kernel', ic: '📖', kind: 'sm', hook: 'Kernel legível do boot ao shell', sub: 'Boot, 4 núcleos, SD, USB, áudio e shell no Pi 500', cta: 'Leia o kernel' },
    { slug: 'privacidade', ey: 'Privacidade', ic: '🔒', kind: 'half', hook: 'Dados só no cartão', sub: 'Sem telemetria; relatório só se você enviar', cta: 'Veja o que fica onde' },
    { slug: 'rust', ey: 'Rust', ic: '🦀', kind: 'half', hook: 'Drivers do Pi 500 em Rust', sub: 'Código aberto, Apache-2.0', cta: 'Leia os drivers' },
  ],
  trails: {
    musico: {
      title: 'Rig de guitarra num micro SD',
      promise: 'O InscenityOS inteiro cabe num micro SD e o Pi 500 liga direto nele. Traga seus modelos NAM e IRs.',
      proof: [
        { n: '@BEST_MS@', t: `ida e volta direta (p50), @BEST_RATE@, guarda @BEST_GUARD@, cadeia vazia sem DSP, ${SCOPE}@BEST_NOTE@ {m}` },
        { n: '2 × 30 min', t: 'sem uma perda, um erro ou um underrun {m}' },
        { n: '~68 µs', t: 'custo do NAM A2 Full por bloco de 64 amostras no Pi 500; IR de caixa de 4 mil taps ~10 µs {m}' },
      ],
      sections: [
        { h: 'Veja a medição', html: `<table><thead><tr><th>Marco</th><th>Ida e volta</th></tr></thead><tbody>
<tr><td>Original (lead de 2,5 ms)</td><td><b>3,98 ms</b> {m}</td></tr>
<tr><td>Modo tardio</td><td><b>2,08 ms</b> {m}</td></tr>
<tr><td>Sem carga, escalonador corrigido</td><td><b>1,71 ms</b> {m}</td></tr>
<tr><td>Sob carga, dentro da thread de áudio</td><td><b>1,56 ms</b> {m}</td></tr>
<tr><td>Rig de usuário, melhor valor atual (@BEST_RATE@, guarda @BEST_GUARD@)</td><td><b>@BEST_MS@</b> {m}</td></tr></tbody></table>
<p class="note">Valores só com a ${SCOPE}. Não é latência analógica externa e não vale para outras interfaces. A latência com NAM e IR na cadeia ainda não foi medida.</p>` },
        { h: 'Entenda o caminho do som', html: `<p>O programa escreve amostras numa fila e o driver USB do kernel as envia à interface <b>a cada 125 µs</b>. A thread de áudio roda sozinha em um núcleo (o 3), sem dormir; o resto do sistema usa os outros três.</p>
<p>No computador, o PluginBoard (Windows) só edita o rig e gera o pacote. O que executa fica no cartão.</p>` },
        { h: 'Monte seu rig', id: 'monte', html: `<ol class="steps-n">
<li><b>Traga o seu modelo NAM (<code>.nam</code>) e a sua IR (<code>.wav</code>).</b> O InscenityOS não distribui nenhum; a licença de cada um é de quem o criou.</li>
<li><b>Converta</b> com os scripts do repositório: <code>scripts/nam2nbn.py</code> gera o <code>.nbn</code> e <code>scripts/ir2nbi.py</code> gera o <code>.nbi</code>.</li>
<li><b>Monte o pacote:</b> uma pasta com <code>rig.txt</code>, <code>models/</code> e <code>ir/</code> (formato em <a href="${doc('RIG.md')}">RIG.md</a>).</li>
<li><b>Copie para o cartão</b> em <code>/dados/&lt;pacote&gt;</code>.</li>
<li><b>Ligue direto no rig:</b> um arquivo <code>/autostart</code> na raiz do cartão faz o Pi abrir o <code>rig</code> em vez do menu.</li></ol>
<p class="note">Hoje o cartão é montado pelos scripts do repositório; ainda não há instalador pronto.</p>` },
        { h: 'Seus dados ficam com você', html: `<p>Modelos, IRs e gravações vivem no cartão, em <code>/dados</code>. O Pi 500 tem driver de rede validado (pacote #0042), usado pelo app <code>update</code> para baixar atualizações assinadas; por regra do projeto, nada seu é enviado sem você ligar. <a href="@/privacidade/">Veja o que fica onde</a>.</p>` },
        { h: 'Vá fundo', html: `<ul class="list"><li><a href="${doc('AUDIO.md')}">AUDIO.md</a>: USB, latência medida, rodadas de teste</li><li><a href="${doc('RIG.md')}">RIG.md</a>: o player de boards e o pacote</li><li><a href="${doc('LOPS.md')}">LOPS.md</a>: o formato dos plugins</li></ul>` },
      ],
      falta: ['Latência com NAM e IR na cadeia (hoje a medida é de áudio puro).', 'Demonstração em áudio.', 'Outras interfaces além da Quantum ES 2.', 'Um instalador (hoje o cartão sai dos scripts).'],
      final: { h: 'Monte seu rig', p: 'Traga o seu modelo e a sua IR e siga o passo a passo.', label: 'Abrir o guia do rig', href: doc('RIG.md') },
    },
    plugins: {
      title: 'Plugins em microssegundos',
      promise: 'LOPS: um bloco de áudio entra, um bloco sai, e o custo se mede no Pi.',
      proof: [
        { n: '~68 µs', t: 'NAM Full por bloco de 64 amostras; NAM Lite ~24 µs; IR de caixa de 4 mil taps ~10 µs; no Pi 500, NAM A2 {m}' },
        { n: '600 blocos', t: 'com a saída idêntica, bit a bit, ao código nativo {m}' },
        { n: '+0,9%', t: 'sobrecusto de rodar o NAM como plugin, 1 cadeia, no Pi 500 {m}' },
      ],
      sections: [
        { h: 'Veja um plugin inteiro', html: `<p>O plugin de ganho é o menor exemplo completo: <a href="${GH}/tree/main/plugins/gain">plugins/gain</a>. Os plugins de IR e NAM estão ao lado.</p>` },
        { h: 'Entenda o formato', html: `<p>O módulo é um ELF carregado pelo host. A ABI versão 1 está em <a href="${doc('LOPS.md')}">LOPS.md</a> e em <code>lops/include/lops.h</code>. NEON e ponto flutuante valem no espaço de usuário. O NAM e a IR (v2) aceitam blocos de 16, 32, 64 e 128 amostras como capacidade do plugin; o caminho de áudio medido do InscenityOS usa blocos de um microquadro USB (125 µs).</p>` },
        { h: 'Escreva o seu primeiro plugin', id: 'primeiro', html: `<ol class="steps-n">
<li><b>Clone</b> o repositório e abra <code>plugins/gain</code> como modelo.</li>
<li><b>Compile</b> com <code>.\\scripts\\build-plugins.ps1</code>: gera os <code>.plg</code> em <code>out\\plugins</code>.</li>
<li><b>Teste no PC</b> com os testes da pasta do plugin.</li>
<li><b>Leve ao cartão:</b> o <code>sd-stage.ps1</code> copia os <code>.plg</code> para <code>/plugins</code>; toque com o <code>nambench</code> ou o <code>rig</code>.</li></ol>` },
        { h: 'Vá fundo', html: `<ul class="list"><li><a href="${doc('LOPS.md')}">LOPS.md</a>: a especificação</li><li><a href="${doc('PLUGINS.md')}">PLUGINS.md</a>: plano e arquitetura</li><li><a href="${doc('RIG.md')}">RIG.md</a>: como o rig toca os plugins</li></ul>` },
      ],
      falta: ['Um tutorial completo, passo a passo.', 'A medida do plugin de ganho no ciclo completo (em andamento).', 'O cabeçalho <code>lops.h</code> como pacote.'],
      final: { h: 'Escreva seu primeiro plugin', p: 'Comece pelo plugin de ganho e meça o seu no Pi.', label: 'Abrir o plugin de ganho', href: `${GH}/tree/main/plugins/gain` },
    },
    maker: {
      title: 'Aparelho dedicado, direto no hardware',
      promise: 'Um arquivo no cartão faz o Pi abrir direto o programa escolhido.',
      proof: [
        { n: 'Pi 500', t: 'boot, 4 núcleos, cartão SD, USB, áudio e shell rodando no hardware real' },
        { n: 'FAT32 + exFAT', t: 'um cartão de boot e uma partição <code>/dados</code> para os seus arquivos' },
      ],
      sections: [
        { h: 'Entenda como liga', html: `<p>Se existir o arquivo <code>/autostart</code> na raiz do cartão, o InscenityOS abre direto no programa indicado nele. Sem o arquivo, abre o menu. Seus arquivos ficam em <code>/dados</code>, e a atualização do sistema (ainda não pronta no Pi) foi desenhada para não os tocar.</p>` },
        { h: 'Monte o seu cartão', id: 'cartao', html: `<ol class="steps-n"><li><b>Compile:</b> <code>.\\scripts\\build.ps1</code>.</li><li><b>Monte a imagem:</b> <code>.\\scripts\\sd-stage.ps1 -Build</code>.</li><li><b>Veja o que muda no cartão:</b> <code>.\\scripts\\sd-install.ps1 -Drive D: -DryRun</code>, e só então grave.</li><li><b>Escolha o programa</b> com um <code>/autostart</code>.</li></ol>` },
        { h: 'Vá fundo', html: `<ul class="list"><li><a href="${doc('STORE.md')}">STORE.md</a>: o armazenamento em <code>/dados</code></li><li><a href="${GH}/blob/main/PLAN.md">PLAN.md</a>: o roteiro do kernel</li></ul>` },
      ],
      falta: ['O tempo de boot ainda não foi medido.', 'Hoje o alvo é só o Pi 500.', 'Faltam fotos e um guia de montagem.'],
      final: { h: 'Monte o seu cartão', p: 'Compile, monte a imagem e grave com o passo a passo do repositório.', label: 'Abrir o README', href: `${GH}/blob/main/README.md` },
    },
    integrador: {
      title: 'Laço de tempo real num núcleo reservado',
      promise: 'Núcleo reservado para o áudio; só o áudio tem número. Robótica é o próximo passo, sem número ainda.',
      proof: [
        { n: '3 a 6 µs', t: 'de jitter por minuto dentro de uma partida, com o clique alinhado ao microquadro; o patamar muda em passos de 125 µs entre partidas (Quantum ES 2, USB) {m}' },
        { n: '2 × 30 min', t: 'sem perda, erro nem underrun, no áudio (Quantum ES 2, USB)' },
      ],
      sections: [
        { h: 'Entenda o núcleo reservado', html: `<p>A thread de áudio roda sozinha no núcleo 3 e gira sem dormir. O comando <code>rig jitter</code> mede o piso de jitter do sistema com e sem a reserva. Detalhes em <a href="${doc('RIG_KERNEL.md')}">RIG_KERNEL.md</a>.</p>` },
        { h: 'Vá fundo', html: `<ul class="list"><li><a href="${doc('AUDIO.md')}">AUDIO.md</a>: as rodadas de medida</li><li><a href="${doc('RIG_KERNEL.md')}">RIG_KERNEL.md</a>: o kernel enxuto do rig</li></ul>` },
      ],
      falta: ['Toda a medição de robótica: GPIO, I2C, SPI e PWM ainda não têm driver nem teste.', 'Um caso real de uso.'],
      final: { h: 'Diga o que você precisa', p: 'Conte o seu caso: ele decide o que o InscenityOS mede e implementa primeiro.', label: 'Abrir uma issue', href: `${GH}/issues/new` },
    },
    estudante: {
      title: 'Kernel legível do boot ao shell',
      promise: 'Do boot ao shell, legível e comentado, com documentação em português.',
      proof: [
        { n: 'Pi 500', t: 'boot, 4 núcleos, cartão SD, USB, áudio e shell rodando no hardware real' },
        { n: '438 µs', t: 'o mesmo laço de leitura com cache ligado; sem cache, 183.834 µs {m}' },
      ],
      sections: [
        { h: 'Entenda o caminho do boot ao shell', html: `<ol class="phases"><li><b>Boot e HDMI.</b> O framebuffer vem do firmware pelo mailbox.</li><li><b>Exceções, GIC e timer.</b></li><li><b>Memória:</b> DTB, quadros, MMU e heap.</li><li><b>Processos:</b> threads, EL0, syscalls e ELF.</li><li><b>Multicore:</b> os 4 núcleos por PSCI.</li><li><b>Cartão SD e FAT32.</b></li><li><b>Teclado USB:</b> PCIe, RP1 e xHCI.</li><li><b>Shell e programas.</b></li></ol>
<table><thead><tr><th>Placa</th><th>Para quê</th></tr></thead><tbody><tr><td>Raspberry Pi 500</td><td>O alvo real</td></tr><tr><td>QEMU <code>raspi4b</code></td><td>Mailbox, SDHCI, spin table</td></tr><tr><td>QEMU <code>virt</code></td><td>PCIe, xHCI, teclado USB</td></tr></tbody></table>` },
        { h: 'Rode no QEMU', id: 'qemu', html: `<ol class="steps-n"><li><b>Compile:</b> <code>.\\scripts\\build.ps1</code>.</li><li><b>Instale o QEMU:</b> <code>winget install SoftwareFreedomConservancy.QEMU</code>.</li><li><b>Siga o README</b> para escolher a placa (<code>raspi4b</code> ou <code>virt</code>).</li></ol>` },
        { h: 'Vá fundo', html: `<ul class="list"><li><a href="${GH}/blob/main/PLAN.md">PLAN.md</a></li><li><a href="${doc('MEMORIA.md')}">MEMORIA.md</a></li><li><a href="${doc('SHELL.md')}">SHELL.md</a></li></ul>` },
      ],
      falta: ['Um roteiro de estudo e exercícios.', 'Imagens da tela do Pi em cada etapa.'],
      final: { h: 'Leia o kernel', p: 'Comece pelo roteiro e rode o boot no QEMU.', label: 'Abrir o PLAN.md', href: `${GH}/blob/main/PLAN.md` },
    },
    privacidade: {
      title: 'Dados só no cartão',
      promise: 'Modelos, IRs e gravações ficam no cartão. Por regra do projeto, nada seu é enviado sem você ligar.',
      proof: [
        { n: 'Rede só para o sistema', t: 'o Pi 500 tem driver de rede validado (pacote #0042); o app update o usa para baixar atualizações assinadas do sistema, nunca dados' },
        { n: 'Sem telemetria', t: 'nenhum serviço em segundo plano e nenhuma coleta de uso' },
      ],
      sections: [
        { h: 'Entenda o que fica onde', html: `<ul class="list">
<li><b>No cartão (<code>/dados</code>):</b> os seus modelos, IRs e gravações. A atualização do sistema, que ainda não está pronta no Pi, foi desenhada para não tocar nessa partição.</li>
<li><b>No computador:</b> o PluginBoard, no Windows, guarda os projetos de edição. O que executa fica no cartão.</li>
<li><b>Regra do projeto:</b> o InscenityOS não envia nada para a nuvem sem você ligar. O relatório de status da atualização fica desligado por padrão.</li>
<li><b>Este site:</b> o inscenity não coleta dados de uso do site. Ele fica na Cloudflare, que, como qualquer provedor de hospedagem, vê os acessos e pode receber do navegador relatórios de erro de conexão (quando o site não consegue abrir).</li>
<li><b>Reportar um problema:</b> está planejado como uma ação sua: você vê o texto exato e decide se envia ou salva em arquivo. Ainda não está pronto; hoje o caminho é abrir uma <a href="${GH}/issues/new">issue no GitHub</a>.</li></ul>` },
        { h: 'Confira você mesmo', html: `<p>O código do InscenityOS é aberto (Apache-2.0): dá para ler e compilar. O firmware do Raspberry Pi (Broadcom e VideoCore) é fechado e o projeto não o distribui, então não prometemos um sistema 100% auditável.</p>` },
      ],
      falta: ['A atualização pela rede ainda não está pronta no Pi: o download e a gravação em staging funcionam, falta a troca do kernel no cartão (A/B com tryboot).', 'O envio de relatório de problemas (opt-in) é só um plano.'],
      final: { h: 'Leia o código', p: 'Tudo o que roda no Pi está no repositório.', label: 'Abrir o repositório', href: GH },
    },
    rust: {
      title: 'Drivers do Pi 500 em Rust',
      promise: 'PCIe do BCM2712, RP1, xHCI, SDHCI e GIC, escritos para este hardware.',
      proof: [
        { n: 'Apache-2.0', t: 'código público: dá para ler, compilar e reaproveitar' },
        { n: 'PCIe + RP1', t: 'o kernel configura sozinho e fala xHCI com o teclado e a interface de áudio {m}' },
      ],
      sections: [
        { h: 'Leia os drivers', html: `<ul class="list"><li><a href="${GH}/blob/main/src/drivers/pcie_brcm.rs"><code>pcie_brcm.rs</code></a>: PCIe do BCM2712 e RP1</li><li><a href="${GH}/blob/main/src/drivers/xhci.rs"><code>xhci.rs</code></a>: USB xHCI</li><li><a href="${GH}/blob/main/src/drivers/usb_audio.rs"><code>usb_audio.rs</code></a>: áudio USB</li><li><a href="${GH}/blob/main/src/drivers/sdhci.rs"><code>sdhci.rs</code></a>: cartão SD</li><li><a href="${GH}/blob/main/src/drivers/gic.rs"><code>gic.rs</code></a>: interrupções</li></ul>` },
        { h: 'Compile', id: 'compile', html: `<p>Com <code>rustup</code>, o <code>rust-toolchain.toml</code> baixa o Rust e o alvo AArch64. Rode <code>.\\scripts\\build.ps1</code>. O firmware do Pi é fechado e não faz parte do projeto.</p>` },
      ],
      falta: ['Um índice dos drivers com a explicação de cada um.', 'Um guia de contribuição formal.'],
      final: { h: 'Leia os drivers', p: 'Comece pelo PCIe: é onde o Pi 500 mais difere do resto.', label: 'Abrir src/drivers', href: `${GH}/tree/main/src/drivers` },
    },
  },
  pages: {
    latencia: { title: 'Latência de áudio', desc: 'Medições de latência de áudio do InscenityOS no Pi 500: o que foi medido e o que ainda não foi.', html: `
<p class="lead">Os valores abaixo valem para a ${SCOPE}: não é latência analógica externa e não vale para outras interfaces.</p>
<div class="stats"><div><b>@BEST_MS@</b><span>ida e volta direta (p50), @BEST_RATE@, guarda @BEST_GUARD@, rig de usuário, cadeia vazia sem DSP@BEST_NOTE@ {m}</span></div><div><b>2 × 30 min</b><span>sem perdas, erros nem underruns {m}</span></div><div><b>~68 µs</b><span>NAM A2 Full por bloco de 64 amostras, no Pi 500 {m}</span></div></div>
<h2 class="verb">Do início ao estado atual</h2>
<table><thead><tr><th>Marco</th><th>Ida e volta (mediana)</th><th>Como</th></tr></thead><tbody>
<tr><td>Original (lead de 2,5 ms)</td><td><b>3,98 ms</b> {m}</td><td>programa de usuário, 48 kHz</td></tr>
<tr><td>Modo tardio</td><td><b>2,08 ms</b> {m}</td><td>programa de usuário, 48 kHz</td></tr>
<tr><td>Sem carga, escalonador corrigido</td><td><b>1,71 ms</b> {m}</td><td>programa de usuário, 48 kHz</td></tr>
<tr><td>Sob carga</td><td><b>1,56 ms</b> {m}</td><td>dentro da thread de áudio, 48 kHz</td></tr>
<tr><td>Rig de usuário, melhor valor atual</td><td><b>@BEST_MS@</b> {m}</td><td>@BEST_RATE@, guarda @BEST_GUARD@, cadeia vazia@BEST_NOTE@</td></tr></tbody></table>
<p class="note">As linhas usam pontos de medida e cargas diferentes: "Sem carga" é do programa de usuário e "Sob carga" é dentro da thread de áudio (a diferença de 0,15 ms entre elas não dá para atribuir só ao instrumento) e a última é do rig de usuário, direto p50, cadeia vazia. Detalhes em <a href="${doc('AUDIO.md')}">AUDIO.md</a>.</p>
<h2 class="verb">Teste de 30 minutos</h2>
<table><thead><tr><th>Critério</th><th>Resultado</th></tr></thead><tbody>
<tr><td>Lead</td><td>125 µs (1 pacote) {m}</td></tr><tr><td>Ida e volta mediana</td><td>1,69 a 1,81 ms {m}</td></tr><tr><td>Jitter por minuto dentro de uma partida (clique alinhado)</td><td>3 a 6 µs; sem alinhar, 116 µs {m}</td></tr><tr><td>Patamar entre partidas</td><td>1510 a 1763 µs, em passos de 125 µs {m}</td></tr>
<tr><td>Perdas, erros e underruns</td><td>0, em duas execuções {m}</td></tr><tr><td>P99,9</td><td>2000 µs: no limite de 2,0 ms, não abaixo {m}</td></tr></tbody></table>
<p class="note">Configuração do teste: Quantum ES 2, 48 kHz, bloco de 1 microquadro (125 µs), loopback, controlador usb0, 9002 cliques por execução (pacotes #0082 e #0085).</p>
<h2 class="verb">O que ainda não está medido</h2>
<table><thead><tr><th>Item</th><th>Situação</th></tr></thead><tbody>
<tr><td>Latência com NAM e IR na cadeia</td><td>sem medida</td></tr>
<tr><td>Latência analógica externa</td><td>sem medida</td></tr>
<tr><td>Vídeo e robótica</td><td>sem medida</td></tr></tbody></table>
<p class="note">Traga o seu modelo NAM e a sua IR: o InscenityOS não distribui nenhum, e a licença de cada um é de quem o criou.</p>
<h2 class="verb">Siglas e termos</h2>
<table><thead><tr><th>Termo</th><th>O que é</th></tr></thead><tbody>
<tr><td>Ida e volta</td><td>tempo (em ms ou µs) entre a amostra escrita na saída da interface e o seu retorno pela entrada, com a saída ligada à entrada por um cabo (loopback)</td></tr>
<tr><td>p50, p99, p99,9</td><td>o p50 é a mediana (metade das medidas ficou abaixo); p99 e p99,9 são os valores abaixo dos quais ficaram 99% e 99,9% das medidas</td></tr>
<tr><td>µs, ms</td><td>microssegundo (1 milionésimo de segundo) e milissegundo (1 milésimo); 1 ms = 1000 µs</td></tr>
<tr><td>Microquadro</td><td>fatia de 125 µs do USB 2.0 de alta velocidade; o áudio anda de um em um</td></tr>
<tr><td>Lead, guarda</td><td>folga de tempo que o áudio espera antes de entrar na fila de saída; na campanha atual a guarda vai de 1000 µs a 0</td></tr>
<tr><td>Underrun, perda</td><td>underrun: a saída ficou sem dados a tempo; perda: amostra que não chegou</td></tr>
<tr><td>Cadeia vazia, DSP</td><td>DSP é o processamento do sinal; cadeia vazia é a passagem direta, sem plugin nenhum</td></tr>
<tr><td>xHCI</td><td>o controlador USB do Pi 500; usb0 e usb1 são os dois controladores usados nos testes</td></tr>
<tr><td>NAM, IR</td><td>NAM é um modelo neural de amplificador; IR é a resposta ao impulso de uma caixa</td></tr>
</tbody></table>
<h2 class="verb">Em investigação</h2>
<p>Frentes abertas da campanha de medição. <b>Nenhum número abaixo é resultado fechado:</b> cada linha diz só o que já é fato, e os números que aparecem são dados medidos, registrados no repositório; toda leitura deles é uma hipótese.</p>
<table><thead><tr><th>Frente</th><th>O que é</th><th>O que já é fato</th><th>Situação</th></tr></thead><tbody>
<tr><td>Bloco variável (S0, S1, S2)</td><td>S0 é o transporte direto; S1 processa em blocos fixos de um microquadro; S2 processa o que chegou em cada pacote USB, sem esperar formar bloco. Só com a cadeia vazia</td><td>na rodada longa do #0176, os pacotes de entrada trouxeram só N e N+1 quadros, nunca N−1. No #0181 (Pi, cadeia vazia, guarda 0, 1 boot, 47 cliques por passo, passos de 10 s com a sequência e a saída conferidas bit a bit), o traço interno do rig registrou, da chegada da captura à conclusão do pacote de saída, p50 de 252 µs no S1 e 127 µs no S2 (32 de 32 passos, 96 e 48 kHz). No round trip pelo loopback, o p50 da cadeia com S2 ficou 125 µs abaixo em 23 de 36 pares, 250 µs abaixo em 2 e igual em 11; nenhum par piorou. Hipótese: o S2 economiza 1 microquadro (125 µs) no host</td><td>hipótese (só guarda 0, cadeia vazia, 1 boot); não é o valor de destaque</td></tr>
<tr><td>Orçamento de tempo do DSP por microquadro</td><td>quanto tempo a cadeia pode gastar em cada chamada antes de o áudio perder quadros; medido com um atraso sintético (espera ocupada) fixo por chamada</td><td>no #0182 (Pi, cadeia vazia, guarda 0, 1 abertura do fluxo por taxa, 1 passo de 6,4 s por atraso, atrasos de 0 a 250 µs), o S1 não perdeu quadros na entrada com 120 µs de atraso por bloco e perdeu com 125 µs, nas 3 taxas (4706, 15557 e 1634 quadros a 96, 192 e 48 kHz). O S2 não perdeu nenhum quadro até 250 µs, nas 3 taxas, e o p50 da cadeia subiu em degraus de 125 µs. Hipótese: o orçamento de DSP por microquadro fica perto de 120 µs no S1</td><td>hipótese (1 boot); o S2 com custo real da cadeia, proporcional aos quadros, não foi medido</td></tr>
<tr><td>S1 × S2 sob o mesmo limite de latência (LCPC, fase 1)</td><td>comparar o S1 (bloco fixo) e o S2 (bloco variável) enquanto cada microquadro de 125 µs recebe uma carga sintética de processamento de 0 a 126 µs; só a 192 kHz, cadeia vazia</td><td>no #0189 (Pi, guarda 0, 3 aberturas do fluxo × 3 repetições por carga, 8,4 s e 37 cliques por passo, 282 passos), a espera inicial do bloco foi de 125 µs no S1 e de 0 µs no S2 em todos os passos válidos. Em 108 pares S1 × S2 (mesma abertura, carga e repetição) há dois critérios, que não se substituem. Na cadeia (clique medido), a latência ficou menor no S2 em 57, igual em 38 e maior em 13; mediana −125 µs, média −69 µs. No host (traço inferido), o S1 ficou maior em 48, igual em 59 e o S2 maior em 1. O teto de carga foi de 123 µs de processamento por microquadro nos dois modos; a 124 µs os dois perdem quadros. Passos válidos (0 quadros perdidos, 0 erros, 0 underruns, sequência e saída conferidas bit a bit): 216 de 216, de 0 a 123 µs. Hipótese: o bloco variável reduz ou iguala a latência abaixo de cerca de 120 µs por microquadro, sem perda de quadros observada, e não aumenta o teto de processamento</td><td>hipótese (282 passos em 3 aberturas, 1 boot); a validação longa não foi feita; o p99 da cadeia é exploratório (com 37 cliques por passo o p99 é o próprio máximo; ele só vale com 100 cliques ou mais, e o p99,9 com 1000 ou mais); a integridade por pacote ainda não é instrumentada, então “sem cliques perdidos” não prova integridade integral</td></tr>
<tr><td>Estabilidade por passo de 30 s (LCPC, fase 2, etapa 1)</td><td>repetir a comparação S1 × S2 com passos de 30 s em vez de 8,4 s, nas cargas de 0, 100, 120 e 123 µs por microquadro, com a de 124 µs como controle negativo; só a 192 kHz, cadeia vazia</td><td>no #0192 (Pi, guarda 0, 3 aberturas do fluxo, 147 cliques por passo, 60 passos de dados), os 2 passos de 30 s de cada variante (com pausa e descarte da captura entre eles; não equivalem a 60 s contínuos) ficaram válidos nas 24 variantes de 0 a 123 µs (3 aberturas × 2 modos × 4 cargas): 0 quadros perdidos, 0 erros, 0 underruns, sequência e saída conferidas bit a bit. O teto observado continua em 123 µs; a 124 µs os 6 passos do controle ficaram inválidos (3 aberturas × 2 modos). Depois do 124, o passo de carga 0 voltou ao patamar inicial (±5 µs) em 5 de 6 casos; falhou a abertura a1 no S2, 125 µs acima. Em 27 pares S1 × S2 válidos, na cadeia o S2 ficou menor em 13, igual em 12 e maior em 2; no host (traço inferido), o S2 ficou maior em 0. A comparação com o #0189 (52,8%, 35,2% e 12,0% de 108 pares) vale só com a ressalva de que as matrizes são diferentes (passos de 8,4 s e 37 cliques contra 30 s e 147). Hipótese: a vantagem do S2 e o teto de 123 µs se mantêm em passos de 30 s</td><td>hipótese (1 boot, 3 aberturas); o p99 da cadeia é exploratório (cerca de 147 cliques por passo e cerca de 882 nas 3 aberturas, abaixo de 1000); a integridade por pacote não é instrumentada; 5 minutos por variante ainda não foram medidos</td></tr>
<tr><td>AutoConfig a 48 kHz (cadeia vazia)</td><td>escolher sozinho o modo de bloco (S2 ou S1 com bloco de 1 microquadro), a guarda e a carga de operação, com a integridade eliminatória e depois a menor latência; 48 kHz, N = 6 amostras por microquadro</td><td>no #0201 (Pi, 1 rodada de 101 passos de 30 s, 147 cliques por passo, guarda 0): o p50 da cadeia foi de 1749 a 1750 µs no S2 e de 1750 a 1875 µs no S1 sem carga; com carga de 116,7 µs por microquadro, de 1750 a 1875 µs no S2 e de 1874 a 2000 µs no S1. Passos íntegros: 98 de 101 (3 falharam; 1 deles no S1, carga 0). A agregação de chamadas começa entre 123,00 e 123,70 µs por microquadro nos dois modos. Com 125 µs por microquadro houve perda real (3006 quadros no S2, 9417 no S1) e, nas 3 repetições de cada, a cadeia voltou ao p50 inicial em 1,0 s. Hipótese: com a cadeia vazia, a 48 kHz, S2 e S1 de 1 microquadro ficam a cerca de 1 microquadro um do outro (125 µs) e a carga de operação de 116,75 µs por microquadro mantém os dois íntegros</td><td>hipótese (1 rodada, 1 boot); o p99 por passo é exploratório (147 cliques, abaixo de 1000); a camada 3 (aberturas reservadas) foi medida (6 de 6 íntegros), as camadas 2 (outro boot) e 5 (soak) não, e as camadas 1 e 4 são parciais; só cadeia vazia (sem NAM, IR nem efeitos)</td></tr>
<tr><td>Custo dos plugins no Pi</td><td>quanto tempo cada plugin de áudio gasta por bloco, comparado ao orçamento do bloco</td><td>no #0201 (Pi, simulador do rig, 6000 blocos de 64 amostras a 48 kHz, orçamento de 1333 µs por bloco): gate, 1 equalizador e gate com 3 equalizadores gastaram em média de 0,6 a 1,4 µs (pior bloco até 2,8 µs); o delay, 5,1 a 5,3 µs (pior bloco 6,5 µs); o octave, de 11,2 a 21,3 µs em média, com o p50 de cerca de 1 µs, o p99 de cerca de 647 µs e o pior bloco de 648 µs, 48,6% do bloco, nos 3 intervalos testados (−12, +12 e +7 semitons). Nenhum bloco passou de 50% nem de 100% do orçamento. O critério pré-registrado do octave (pior bloco acima de 50% ou algum acima de 100% = falha) passou por 1,4 ponto percentual. Hipótese: o custo do octave se concentra em poucos blocos (p50 de 1 µs contra p99 de 647 µs) e deixa pouca margem para somar outros plugins no mesmo bloco</td><td>hipótese (simulador no Pi, sem o áudio real da Quantum e sem encadear os plugins com NAM e IR); medido só em 48 kHz</td></tr>
<tr><td>AutoConfig a 96 kHz (cadeia vazia)</td><td>repetir o AutoConfig a 96 kHz, com N = 12 amostras por microquadro, e comparar com o de 48 kHz</td><td>no #0202 (Pi, 1 rodada de 111 passos de 30 s, 147 cliques por passo, guarda 0): o p50 da cadeia sem carga foi de 1500 a 1624 µs no S2 e de 1375 a 1625 µs no S1 de 1 microquadro; com carga de 116,15 µs por microquadro, de 1500 a 1750 µs nos dois (a 48 kHz, no #0201: 1749 a 1875 µs sem carga). Passos íntegros: 109 de 111; os 2 que falharam são as sobrecargas de 125 µs por microquadro, com perda real (11872 quadros no S2 e 27092 no S1), e nas 3 repetições de cada a cadeia voltou ao p50 inicial em 1,0 s. A agregação de chamadas começa entre 122,40 e 123,00 µs por microquadro nos dois modos. Hipótese: a taxa mais alta desloca para baixo o piso de latência da cadeia vazia (no S2, de 1749–1750 µs a 48 kHz para 1500–1624 µs a 96 kHz, sem carga). O que refutaria: o p50 de 96 kHz cair dentro da faixa de 48 kHz entre aberturas do fluxo</td><td>hipótese (1 rodada e 1 boot por taxa; não separa o efeito da taxa do efeito da abertura, que já varia de 2 a 4 patamares de 125 µs); o p99 por passo é exploratório (147 cliques, abaixo de 1000); a camada 3 (aberturas reservadas) foi medida (6 de 6 íntegros), as camadas 2 (outro boot) e 5 (soak) não, a 1 e a 4 são parciais; o AutoConfig a 192 kHz está na linha seguinte (#0200)</td></tr>
<tr><td>Custo dos plugins no Pi (segunda colheita)</td><td>repetir o custo por bloco e incluir mudo, medidor, metrônomo e afinador</td><td>no #0202 (Pi, simulador do rig, 6000 blocos de 64 amostras, orçamento de 1333 µs por bloco; <b>a 48 kHz</b>, não a 96 kHz, apesar de o pacote ser de 96 kHz), 12 casos: o octave ficou com o pior bloco em 647,1 a 647,5 µs (48,5% a 48,6% do bloco), como no #0201; mudo, medidor e metrônomo gastaram em média de 0,3 a 1 µs; o afinador ligado, 55,6 µs em média e 64,2 µs no pior bloco (4,8% do bloco). Nenhum bloco passou de 50% nem de 100% do orçamento</td><td>dado repetido; só em 48 kHz, no simulador, sem encadear plugins</td></tr>
<tr><td>Piso de latência por taxa de amostragem</td><td>ver como o p50 da cadeia vazia muda entre 48, 96 e 192 kHz, com a guarda 0</td><td>dois métodos, que não se comparam entre si. Aberturas do rig (#0179, 30 aberturas por taxa, sem S1/S2): mediana dos p50 de 1750 µs a 48 kHz (faixa 1624 a 2000), 1500 µs a 96 kHz (faixa 1375 a 1750) e 1375 µs a 192 kHz (faixa 1125 a 1625). AutoConfig (#0201 a 48 kHz e #0202 a 96 kHz, sem carga): S2 de 1749 a 1750 µs e de 1500 a 1624 µs; S1 de 1 microquadro de 1750 a 1875 µs e de 1375 a 1625 µs. O AutoConfig a 192 kHz (#0200, sem carga): S2 de 1125 a 1625 µs; S1 de 1 microquadro de 1499 a 1624 µs. Hipótese: a taxa mais alta desloca o piso de latência da cadeia vazia para baixo</td><td>hipótese (aberturas de boots e pacotes diferentes no rig; 1 rodada e 1 boot por taxa no AutoConfig; não separa o efeito da taxa do da abertura, que já varia de 2 a 4 patamares de 125 µs); teste que decide: varredura de aberturas com 3 boots ou mais por taxa, S1 e S2 na mesma abertura</td></tr>
<tr><td>AutoConfig a 192 kHz (cadeia vazia)</td><td>rodar o AutoConfig a 192 kHz, com N = 24 amostras por microquadro, e comparar com o de 48 e 96 kHz</td><td><b>Correção:</b> uma versão anterior desta página dizia que o AutoConfig não tinha rodado a 192 kHz; ele rodou, no #0200. Dados (Pi, 1 rodada de 94 passos de 30 s, 147 cliques por passo, guarda 0): o p50 da cadeia sem carga foi de 1125 a 1625 µs no S2 e de 1499 a 1624 µs no S1 de 1 microquadro; com carga, de 1250 a 1500 µs no S2 (114,95 µs por microquadro) e de 1250 a 1624 µs no S1 (71,85 µs por microquadro). Passos íntegros pelo critério calculado a partir do arquivo de cenários (perdas 0, underruns 0, sequência e saída conferidas bit a bit; sem os contadores de erro de entrada e saída do kernel): 92 de 94 (S2 46, S1 de 1 microquadro 41, S1 de 4 microquadros 5). Os 2 que falharam têm perda real: S1 a 123,7 µs por microquadro (27446 quadros) e S2 a 124 µs (4567 quadros). A recuperação depois da sobrecarga foi medida no S1 (recupera) e não foi medida no S2. A camada 3 (6 aberturas reservadas) <b>falhou</b>: os p50 foram 1375, 1500, 1500, 1250, 1500 e 1500 µs, fora da faixa pré-registrada de 1375 a 1500 µs ± 67 µs. Hipótese: a 192 kHz o p50 varia entre aberturas mais do que a faixa pré-registrada previa (4 valores distintos em 250 µs nas 6 aberturas)</td><td>hipótese (1 rodada, 1 boot); sem os contadores de erro do kernel; o p99 por passo é exploratório (147 cliques, abaixo de 1000); as camadas 2 (outro boot) e 5 (soak) não foram medidas e a 4 é parcial; recuperação do S2 não medida; o que refutaria: aberturas repetidas com faixa estreita; teste: varredura de aberturas com 3 boots ou mais</td></tr>
<tr><td>Variantes leves de plugin (octave e afinador)</td><td>reduzir o pior bloco do octave e o custo do afinador sem mudar a média</td><td>no #0203 (Pi, simulador do rig, 6000 blocos de 64 amostras a 48 kHz, orçamento de 1333 µs por bloco): a variante octavesp do octave teve o pior bloco em 111,7 a 111,8 µs (8,4% do bloco) contra 647,9 a 648,2 µs (48,6%) do original, com média parecida (12,1 a 22,1 µs contra 11,3 a 21,4 µs), nos 3 intervalos testados (−12, +12 e +7 semitons). A variante tunerlite do afinador teve média de 1,2 µs e pior bloco de 22,4 µs (1,7% do bloco) contra 55,6 µs e 63,9 µs do original. O custo dos 12 plugins repetiu o #0202 com o pior bloco a até 1,1 µs de diferença. Hipótese: o pior bloco do octave é uma rajada do algoritmo de sobreposição e a variante a espalha; outra hipótese: o pior bloco no Pi se repete entre pacotes</td><td>hipótese (1 pacote, 1 boot; 48 kHz; plugins isolados, a variante ainda não foi medida dentro da cadeia sob carga real nem com 1 milhão de blocos)</td></tr>
<tr><td>Carga real de processamento na Quantum</td><td>medir a Quantum enquanto cadeias NAM e IR rodam em 3 núcleos do Pi</td><td>no #0203 (Pi, 5 cargas: 0, 1, 2 e 3 cadeias e 2 cadeias com octave; 9 passos de 2500 a 125 µs de lead por carga, 15 cliques por passo, 45 passos): 0 perdas, 0 erros, 0 underruns e nenhuma pausa acima de 5 ms; jitter de 0,11 a 0,12 ms em todas as cargas. O custo de cada cadeia, a 100% de ocupação, foi em média de 76 µs por bloco de 64 amostras (pior bloco de 87,7 a 151,9 µs, 6,6% a 11,4% do bloco); o octave nessa carga, 11,6 µs em média e pior bloco de 652,1 µs (48,9%). Hipótese: a carga de 3 núcleos não degrada o áudio da Quantum</td><td>hipótese (1 pacote, 1 boot, 48 kHz); o nível do sinal de entrada mudou entre cargas (de −34,9 a −20,5 dBFS), então a margem sobre o ruído (8,0 contra 22,4 dB) acompanha o nível do sinal, não a carga; falta repetir com 4 ou mais processos, 3 boots ou mais, e a 96 e 192 kHz</td></tr>
<tr><td>Custo do reamostrador no Pi</td><td>o custo de converter a taxa de uma cadeia de processamento (multitaxa), por bloco de 64 amostras da taxa alta</td><td>no #0203 (Pi, simulador do rig, 20000 blocos): média de 2,9 a 3,0 µs na qualidade 0 e de 7,7 a 8,0 µs na qualidade 1 (pior bloco de 4,1 a 10,1 µs, até 0,8% do bloco), a 96 e a 192 kHz; o QEMU projetava médias de 23 a 63 µs. A média da qualidade 1 fica acima do limite pré-registrado de cerca de 6 µs por reamostrador (para 8 cadeias a 192 kHz); a da qualidade 0, abaixo. Hipótese: o custo do reamostrador é pequeno frente ao da cadeia (cerca de 76 µs) e o preço da multitaxa está no atraso</td><td>hipótese; o atraso do reamostrador não foi medido no Pi (só o custo); 8 cadeias a 192 kHz com reamostrador não foram medidas</td></tr>
<tr><td>Degraus NAM + IR no AutoConfig (sem round trip)</td><td>medir o custo no laço e a latência a cada degrau da cadeia (D0 vazia, D1 ganho, D2a/D2b NAM, D2c IR, D3 NAM + IR) em S1 e S2</td><td>no #0206 (Pi, 104 passos de dados): <b>96 de 104 passos falharam</b> (causas por sessão: piso não achado na varredura em 24, fluxo vivo travou em 22) e os 8 íntegros não têm p50 de round trip. Por isso <b>não há latência por degrau</b>. Custo no laço, já descontada a carga sintética de 62,5 µs por microquadro (custo líquido menos o D0): D2a 13,3 a 13,4 µs, D2b 28,85 a 28,9 µs, D2c 28,2 a 28,3 µs; o do D3 não é publicado, porque varia de 29 a 47 µs entre modo e carga em passos não íntegros. Esses custos vêm de passos quase todos não íntegros: valem como medida do laço quando ele rodou, não como custo em operação validada. O p50 direto dos 8 passos íntegros (1 por célula): D2a de 1520 a 1634 µs e D2b de 1744 a 1848 µs. Hipótese: as falhas não vêm do custo do NAM, porque o D0 (cadeia vazia) e o D1 (ganho) falharam como os demais, com as mesmas causas; outra hipótese: vêm do mecanismo de teste (varredura do piso e fluxo que travou). O que refutaria: falha só nos degraus com NAM; teste que decide: o D0 isolado</td><td>hipótese (1 pacote, 1 boot); os 8 passos íntegros são 1 por célula, então o p50 direto não tem faixa; o que refutaria: os mesmos degraus íntegros em repetições; teste que decide para o p50: repetir com passos íntegros</td></tr>
<tr><td>Custo por bloco, de 6 a 64 amostras (48 kHz)</td><td>ver como o custo de NAM, octave e afinador muda com o tamanho do bloco</td><td>no #0206 (Pi, simulador do rig, 20000 blocos por tamanho, 48 kHz): no bloco de 6 amostras (orçamento de 125 µs), NAM Full sozinho teve média de 8,3 µs, p50 de 7,2 µs e pior bloco de 30,1 µs (24% do bloco); NAM Lite, média de 2,9 µs e pior bloco de 13,5 µs (10,8%). No bloco de 64 (orçamento de 1333 µs): NAM Full média de 63,7 µs e pior bloco de 75,0 µs (5,6%); NAM Lite 22,9 e 28,8 µs (2,2%). O octave original teve pior bloco de 645 a 648 µs em todos os tamanhos, ou seja, 516% do bloco de 6 amostras; a variante alternativa, de 11,0 a 12,0 µs (8,8% a 9,6%) no bloco de 6. O afinador original teve um pior bloco de 1082 µs (216%) no bloco de 24, e a variante leve, 8,8 µs (7,1%) no de 6. Hipótese: o pior bloco do octave é uma rajada fixa de cerca de 645 µs, independente do tamanho do bloco, e só cabe no orçamento a partir de blocos de 64</td><td>hipótese (1 pacote, 1 boot; simulador, plugins isolados); o pico do afinador no bloco de 24 aparece em 1 tamanho só e não foi repetido</td></tr>
<tr><td>Carga real a bloco de 6 amostras (0 a 4 cadeias)</td><td>medir a Quantum com 0 a 4 cadeias (gate, NAM, EQ, delay) rodando e, na última, um octave</td><td>no #0206 (Pi, 5 cargas, 9 passos de lead por carga, 14 cliques por passo, 630 cliques): 0 perdas, 0 erros, 0 underruns e nenhuma pausa acima de 5 ms; jitter de no máximo 0,12 ms; pausa de áudio (gap) de no máximo 57 µs. Cada cadeia teve média de 9,0 a 9,1 µs por bloco e pior bloco de 30,0 a 55,3 µs (24% a 44% do bloco de 125 µs). O octave nessa carga teve pior bloco de 1228 µs (982% do bloco). Hipótese: no bloco de 6 amostras, 4 cadeias NAM em 3 núcleos não degradam a Quantum; outra hipótese: o pior bloco do octave, bem acima do orçamento, não aparece no áudio porque roda em outro núcleo, fora do caminho da Quantum</td><td>hipótese (1 pacote, 1 boot, 48 kHz); o lead medido por carga (mediana de 1,58 a 4,2 ms) é o do degrau de teste, não um piso novo; falta repetir com 3 boots ou mais e a 96 e 192 kHz</td></tr>
<tr><td>Reamostrador de qualidade 2 no Pi</td><td>medir o custo da qualidade 2 do reamostrador, por bloco de 64 amostras da taxa alta, contra o limite de cerca de 6 µs</td><td>no #0208 (Pi, simulador do rig, 20000 blocos de 64 amostras): a 192 kHz, qualidade 2 com média de 3,9 µs, p50 de 3,9 µs e pior bloco de 5,1 µs (0,4% do bloco de 1333 µs), contra 7,8 µs de média na qualidade 1; a 96 kHz, qualidade 2 com média de 3,9 µs e pior bloco de 5,2 µs. O limite pré-registrado de cerca de 6 µs de média por reamostrador é atendido pela qualidade 2. Hipótese: a qualidade 2 cabe no orçamento de 8 cadeias a 192 kHz</td><td>hipótese (1 pacote, 1 boot; 48 kHz de cadeia); <b>a latência do reamostrador não foi medida no Pi</b> (o simulador não devolve o áudio); o valor do protótipo no PC não é do Pi; o que refutaria: média acima de cerca de 6 µs em outra rodada; 8 cadeias com reamostrador não foram medidas</td></tr>
<tr><td>Custo da reverb de 2 s por bloco</td><td>medir o custo de 1, 2 e 8 reverbs (resposta ao impulso de 2 s, modo sala) a bloco de 6 amostras</td><td>no #0208 (Pi, simulador do rig, 48 kHz, 20000 blocos de 6 amostras, orçamento de 125 µs): 1 sala com média de 3,4 µs e pior bloco de 42,5 µs (34%); 2 salas em barramento com média de 10,0 µs e pior bloco de 99,7 µs (80%); 8 salas (uma por cadeia) com média de 58,0 µs e pior bloco de 308 µs (246%). Hipótese: a reverb cabe no bloco de 6 amostras até 2 salas e 8 salas passam do orçamento no pior bloco</td><td>hipótese (1 pacote, 1 boot; plugin isolado, sem as cadeias rodando junto); o que refutaria: 8 salas com pior bloco abaixo de 125 µs em outra rodada</td></tr>
<tr><td>Custo de 1 e de 8 cadeias NAM + IR a bloco de 6 amostras</td><td>ver se 8 cadeias (NAM Full + IR) cabem no bloco de 6 amostras (125 µs)</td><td>no #0208 (Pi, simulador do rig, 48 kHz, 20000 blocos de 6 amostras): 1 cadeia (NAM Full + IR) com média de 9,6 µs, p50 de 7,4 µs e pior bloco de 30,4 µs (24%); 8 cadeias com média de 114,3 µs, p50 de 82,4 µs, p99,9 de 566 µs e pior bloco de 594 µs; 2603 dos 20000 blocos (13%) ficaram acima de 125 µs. A razão de 8 cadeias para 1 foi 11,9 vezes na média e 11,1 vezes no p50 (linear seria 8). Hipótese: 8 cadeias não cabem no bloco de 6 amostras pelo pior bloco, embora o p50 caiba; outra hipótese: o custo cresce mais que linear com o número de cadeias</td><td>hipótese (1 pacote, 1 boot); simulador, não o laço real: os degraus do AutoConfig com 8 cadeias falharam em 58 de 60 passos e não dão round trip nem custo no laço; o que refutaria: pior bloco abaixo de 125 µs em 8 cadeias com o laço real íntegro</td></tr>
<tr><td>Custo de IR em 8 arquivos de 48 e 96 kHz</td><td>medir o custo por bloco de uma IR em formatos e comprimentos diferentes (48 kHz: 16 e 24 bits, mono e estéreo, 32 bits float; 96 kHz: 24 bits mono e estéreo, 32 bits float de 1000 ms)</td><td>no #0210 (Pi, simulador do rig, 48 kHz, 20000 blocos de 6 amostras, orçamento de 125 µs; 8 IRs de 48 e 96 kHz, 1 execução por IR): média de 1,3 a 1,6 µs, p50 de 0,2 µs em todas, p99,9 de 18,4 a 19,4 µs e pior bloco de 18,7 a 21,9 µs; o maior é a IR de 96 kHz, 32 bits float e 1000 ms, com média de 1,6 µs e pior bloco de 21,9 µs (18% do bloco). Nenhum bloco passou de 100% do orçamento; latência declarada de 0 amostras em todas. Hipótese: o custo segue o comprimento da IR, não o formato (a média fica em 1,3 µs de 53 a 105 ms e sobe a 1,5 µs em 249 ms e a 1,6 µs em 1000 ms)</td><td>hipótese (1 pacote, 1 boot, 1 execução por IR, sem estimativa de ruído); o formato muda junto com o comprimento nas pontas (as duas IRs acima de 105 ms diferem de formato e de taxa); o comprimento de 4 das 8 IRs não consta do mapa; o que refutaria: variação entre formatos de mesmo comprimento maior que a por comprimento; teste: o mesmo IR em vários formatos e o mesmo formato em vários comprimentos</td></tr>
<tr><td>Round trip no laço real com IR (48 e 96 kHz)</td><td>medir a latência de ida e volta da cadeia com uma IR, em S1 (bloco fixo) e S2 (bloco variável), contra a cadeia vazia (D0)</td><td>no #0210 (Pi, cadeia a 48 kHz, 8 passos de 15 s por IR: 2 rodadas, 2 configs, 2 cargas; 72 cliques por passo; IRs de 48 e 96 kHz): 55 de 56 passos íntegros (8 de 8 em cada uma de 6 IRs e 7 de 8 em 1). O D0 teve p50 de 1750 µs (S1) e 1749 µs (S2). Diferença do p50 contra o D0 (mediana dos pares, sem carga e com carga de 62,5 µs): em S1 de 0 a +125 µs (a IR de 96 kHz, 24 bits mono, +62 µs); em S2 de −62 a +1 µs. Latência declarada de 0 amostras em todas. Antes, nos pacotes #0206 e #0208, os passos íntegros com round trip eram 8 de 104 e 2 de 60. Hipótese: as falhas daqueles pacotes vinham da saída recusada com o assentamento desligado; outra hipótese: vinham da troca de cadeia (aqui só IR, lá NAM + IR). Hipótese: o S2 fica cerca de 1 patamar de 125 µs abaixo do S1 com IR</td><td>hipótese (1 pacote, 1 boot; 2 rodadas por célula, sem intervalo de confiança; a diferença de 125 µs é o patamar de quantização do round trip); o pacote mudou a cadeia e o assentamento ao mesmo tempo, então as duas explicações não se separam; o que refutaria a primeira: falhas gerais de novo com o assentamento ligado; teste: NAM + IR com o assentamento ligado; a IR de 44,1 e 88,2 kHz não entra aqui (rodada antes da decisão de escopo)</td></tr>
<tr><td>Custo de uma IR longa (192 kHz, 7067 ms)</td><td>medir o custo por bloco de uma IR de 192 kHz, 16 bits estéreo, com 7067 ms, contra as IRs de até 1000 ms</td><td>no #0212 (Pi, simulador do rig, 48 kHz, 20000 blocos de 6 amostras, orçamento de 125 µs; só o simulador, a IR não roda nos degraus, então não há round trip): média de 18,6 µs, p50 de 0,2 µs, p99,9 de 68,3 µs e pior bloco de 93,3 µs (75% do bloco); 217 blocos acima de 50% e nenhum acima de 100%. As IRs de até 1000 ms tiveram média de 1,3 a 1,7 µs, ou seja, a IR longa custa de 11 a 14 vezes mais na média. O ajuste linear da média contra o comprimento nas IRs curtas (4 pontos) previa 4,2 µs; o medido foi 18,6 µs. Hipótese: o custo cresce com o comprimento, mas não linearmente; outra hipótese: a taxa do arquivo (192 kHz) pesa além do comprimento</td><td>hipótese (1 pacote, 1 boot, 1 execução; o simulador mede custo e não lê o conteúdo do arquivo); comprimento, taxa e formato mudam juntos; o que refutaria: a média da IR longa dentro da faixa das curtas; teste que decide: a mesma IR truncada a 1000 ms e uma IR de 3 a 4 s a 48 kHz</td></tr>
<tr><td>Repetição das IRs de 48 e 96 kHz (#0210 e #0212)</td><td>repetir o custo e o round trip das 8 IRs de 48 e 96 kHz em outro pacote</td><td>no #0212, repetição do #0210 (Pi, mesma placa e mesmo cartão; 20000 blocos por IR no simulador; 7 IRs nos degraus, 8 passos cada): o custo por IR no simulador diferiu em até 0,1 µs na média e 0,2 µs no p99,9 entre os dois pacotes; passos íntegros 55 de 56 nos dois; D0 com p50 de 1750 µs (S1) nos dois. A diferença do p50 por célula, config e carga entre os pacotes (32 pares): mediana de 0 µs; 2 de 32 com diferença de pelo menos 125 µs (1 patamar), uma delas de 2062 µs, em um passo íntegro isolado com p50 de 6000 µs (IR de 48 kHz, 24 bits mono, S1, sem carga), enquanto as outras chamadas da célula ficaram entre 1750 e 1876 µs. Hipótese: o resultado do #0210 se reproduz nas IRs de 48 e 96 kHz; outra hipótese: o round trip tem excursões isoladas de milissegundos, de causa não identificada</td><td>hipótese (2 execuções, mesma placa e mesmo cartão, sem independência de hardware); o que refutaria a primeira: diferença de 125 µs ou mais em várias células ou queda da integridade; teste: uma terceira execução e repetir essa célula com mais rodadas</td></tr>
<tr><td>Determinismo da abertura do fluxo</td><td>por que o patamar de latência muda em passos de 125 µs de uma abertura do fluxo para outra</td><td>a mudança acontece (ver o estudo de caso). Dado do #0179 (cadeia vazia, guarda 0, 22 cliques por abertura): em 90 reaberturas (30 por taxa, mesmo boot) e 10 boots, o p50 da cadeia caiu em 4 ou 5 patamares de 125 µs; um boot novo não difere de uma reabertura; a fase gravada do microquadro não separa os patamares. A causa continua sem explicação, e dois experimentos para reproduzir um patamar não tiveram efeito</td><td>hipótese; causa em investigação</td></tr>
<tr><td>Estabilidade longa</td><td>repetir as rodadas longas com a guarda 0, inclusive sob carga de CPU</td><td>duas execuções de 30 min (48 kHz, kernel do rig) e rodadas de 60 s por taxa (6 no #0179, 297 cliques cada), sem carga, fecharam com 0 erros, 0 underruns e 0 perdas</td><td>sem carga: feita; com carga: por medir</td></tr>
<tr><td>Topologia USB e envelope do xHCI</td><td>o efeito da porta e do controlador, e até onde o controlador aguenta, sobre a latência e a estabilidade</td><td>todas as medidas citadas aqui usam a Quantum no controlador usb0, porta 2, e o teclado no usb1, porta 2; nenhuma outra topologia foi comparada</td><td>sem medida</td></tr>
</tbody></table>
<h3>Histórico experimental</h3>
<table><thead><tr><th>Pacote</th><th>O que foi</th><th>Situação</th><th>Fonte</th></tr></thead><tbody>
<tr><td>#0184 (LCPC, fase 1)</td><td>primeira execução da comparação S1 × S2 sob o mesmo limite de latência, a 192 kHz</td><td><b>dado parcial</b>: rodaram 83 de 251 passos planejados, porque o shell cortou a lista de cargas. Não serve para decidir S1 × S2 e não é resultado vigente; a referência mais recente da comparação é o #0189 (linha acima)</td><td><a href="${doc('LCPC_ANALISE_EXISTENTES.md')}"><code>LCPC_ANALISE_EXISTENTES.md</code></a>, <a href="${doc('TAXAS_CONSOLIDADO.md')}"><code>TAXAS_CONSOLIDADO.md</code></a></td></tr>
</tbody></table>
<p class="next"><a class="btn" href="@/musico/">Monte seu rig</a></p>` },
    zero: { title: 'Do zero, direto no hardware', desc: 'Kernel em Rust escrito do zero para o Raspberry Pi 500, não derivado de Linux nem de BSD.', html: `
<p class="lead">O firmware do Pi carrega o kernel e ele fala direto com o hardware: HDMI, memória, quatro núcleos, cartão SD, USB e teclado. Kernel próprio, não derivado de Linux nem de BSD, sem U-Boot e sem UEFI.</p>
<div class="stats"><div><b>438 µs</b><span>o mesmo laço de leitura com cache ligado; sem cache, 183.834 µs {m}</span></div></div>
<h2 class="verb">Do boot ao shell</h2>
<ol class="phases"><li><b>Boot e HDMI.</b> O firmware entrega 16 bpp por padrão; o kernel passou a perguntar a profundidade real.</li><li><b>Exceções, GIC e timer.</b></li><li><b>Memória:</b> DTB, quadros, MMU e heap. Os 8 GB do Pi são lidos do device tree.</li><li><b>Processos:</b> threads, EL0, syscalls e ELF.</li><li><b>Multicore:</b> os 4 núcleos por PSCI.</li><li><b>Cartão SD e FAT32</b> com nomes longos e caminhos em minúsculas.</li><li><b>Teclado USB:</b> o kernel configura sozinho o PCIe e o RP1 e fala xHCI.</li><li><b>Shell e programas</b> em Rust.</li></ol>
<h2 class="verb">Três placas, um código</h2>
<table><thead><tr><th>Placa</th><th>Para quê</th></tr></thead><tbody><tr><td>Raspberry Pi 500</td><td>O alvo real</td></tr><tr><td>QEMU <code>raspi4b</code></td><td>Mailbox, SDHCI, spin table</td></tr><tr><td>QEMU <code>virt</code></td><td>PCIe, xHCI, teclado USB</td></tr></tbody></table>
<p class="next"><a class="btn" href="@/estudante/">Leia o kernel</a></p>` },
    aberto: { title: 'Aberto e gratuito', desc: 'O código do InscenityOS é público sob a Apache License 2.0.', html: `
<p class="lead">O código do InscenityOS é público e está sob a <b>Apache License 2.0</b>: você pode usar, estudar, modificar e redistribuir, inclusive em projetos comerciais, mantendo os avisos.</p>
<div class="grid"><article class="card"><h3>Licença</h3><p><a href="${GH}/blob/main/LICENSE">Apache License 2.0</a>, só para o código do InscenityOS. Os componentes de terceiros estão no <a href="${GH}/blob/main/NOTICE">NOTICE</a>.</p></article>
<article class="card"><h3>Código</h3><p>Kernel, programas, plugins e scripts em <a href="${GH}"><code>github.com/sergioleal/leanos</code></a>.</p></article></div>
<h2 class="verb">Modelos NAM e IRs</h2>
<p><b>Traga o seu modelo NAM e a sua IR: o InscenityOS não distribui nenhum.</b> A licença de cada um é de quem o criou. Modelos e IRs de terceiros não fazem parte do projeto e não são cobertos pela Apache License 2.0.</p>
<h2 class="verb">Compile e contribua</h2>
<ol class="steps-n"><li><code>git clone ${GH}.git</code></li><li><code>.\\scripts\\build.ps1</code> gera <code>out\\leanos.img</code>.</li><li>Rode no QEMU (veja o <a href="${GH}/blob/main/README.md">README</a>).</li></ol>
<ul class="list"><li>Nomes de arquivo e caminhos do sistema em minúsculas.</li><li>Todo app em <code>user/src/bin</code> precisa de uma linha em <code>user/app_icons.txt</code>.</li><li>Comentários e documentação em português.</li></ul>
<h2 class="verb">Reportar um problema</h2>
<p>Hoje o caminho é abrir uma <a href="${GH}/issues/new">issue no GitHub</a>. Um relatório dentro do próprio InscenityOS está planejado como uma ação sua, com o texto exato à vista e envio só se você confirmar; ainda não está pronto.</p>
<p class="next"><a class="btn" href="${GH}">Abrir o repositório</a></p>` },
    docs: { title: 'Documentação técnica', desc: 'Os documentos técnicos do InscenityOS no repositório.', html: `
<p class="lead">Os documentos técnicos ficam no repositório, no GitHub. Os documentos foram escritos com o nome anterior do sistema.</p>
<h2 class="verb">Rig, latência e plugins</h2>
<ul class="list"><li><a href="${doc('AUDIO.md')}"><code>AUDIO.md</code></a>: áudio USB, latência medida, rodadas de teste</li><li><a href="${doc('RIG.md')}"><code>RIG.md</code></a>: o player de boards e o pacote</li><li><a href="${doc('RIG_KERNEL.md')}"><code>RIG_KERNEL.md</code></a>: o kernel enxuto do rig</li><li><a href="${doc('LOPS.md')}"><code>LOPS.md</code></a>: a especificação dos plugins</li><li><a href="${doc('PLUGINS.md')}"><code>PLUGINS.md</code></a>: plano e arquitetura dos plugins</li><li><a href="${doc('UAC.md')}"><code>UAC.md</code></a>: USB Audio Class</li></ul>
<h2 class="verb">Kernel</h2>
<ul class="list"><li><a href="${GH}/blob/main/PLAN.md"><code>PLAN.md</code></a>: roteiro e status</li><li><a href="${doc('SHELL.md')}"><code>SHELL.md</code></a>: o shell</li><li><a href="${doc('STORE.md')}"><code>STORE.md</code></a>: armazenamento em /dados</li><li><a href="${doc('MEMORIA.md')}"><code>MEMORIA.md</code></a>: memória</li><li><a href="${doc('TESTES.md')}"><code>TESTES.md</code></a>: testes</li></ul>` },
  },
};
