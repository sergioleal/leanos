// Gera as paginas estaticas de site/ (leanos.dev). Uso: node scripts/site-build.mjs
// O CSS (site/style.css), o favicon e o CNAME ficam em site/; as paginas HTML sao geradas aqui.
// Regra de conteudo: so numeros que existem em docs/AUDIO.md e docs/RIG.md; "medido" x "meta" sempre separados.
import { mkdirSync, writeFileSync, readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const OUT = fileURLToPath(new URL('../site/', import.meta.url));
const GH = 'https://github.com/sergioleal/leanos';
// Visual unico: tema A (aco e laranja). SITE_PREVIEW=1 volta a mostrar o botao A/B (exige theme-b.css).
const PREVIEW = process.env.SITE_PREVIEW === '1';
// Versao do CSS na URL (?v=hash): quem tem um CSS velho no cache do navegador baixa o novo sozinho.
const ver = (f) => createHash('md5').update(readFileSync(new URL(`../site/${f}`, import.meta.url))).digest('hex').slice(0, 8);
const V_STYLE = ver('style.css'), V_THEME = ver('theme-a.css');
const doc = (f) => `${GH}/blob/main/docs/${f}`;

// ---- as 3 portas e suas 4 camadas ------------------------------------------------------------
const DOORS = {
  zero: { n: 1, nome: 'Do zero, para hardware pequeno', url: '/zero/',
    camadas: [['Visão geral', '/zero/'], ['Como funciona', '/zero/como-funciona/'], ['Medições e dados', '/zero/medidas/'], ['Docs e código', '/docs/#zero']] },
  latencia: { n: 2, nome: 'Baixa latência', url: '/latencia/',
    camadas: [['Visão geral', '/latencia/'], ['Como funciona', '/latencia/como-funciona/'], ['Medições e dados', '/latencia/medidas/'], ['Docs e código', '/docs/#latencia']] },
  aberto: { n: 3, nome: 'Aberto e gratuito', url: '/aberto/',
    camadas: [['Visão geral', '/aberto/'], ['Como contribuir', '/aberto/contribuir/'], ['Status das fases', '/zero/medidas/'], ['Código', GH]] },
};

const rel = (path, to) => {
  if (/^https?:/.test(to)) return to;
  const depth = path.split('/').filter(Boolean).length; // path = 'zero/como-funciona'
  return (depth ? '../'.repeat(depth) : './') + to.replace(/^\//, '');
};

function shell({ path, title, door, layer, esboco, body, desc }) {
  const r = (u) => rel(path, u);
  const nav = [['zero', 'Do zero'], ['latencia', 'Baixa latência'], ['aberto', 'Aberto']]
    .map(([k, t]) => `<a href="${r(DOORS[k].url)}"${door === k ? ' class="on"' : ''}>${t}</a>`).join('');
  let stepper = '';
  if (DOORS[door]) {
    const d = DOORS[door];
    stepper = `<div class="wrap crumbs"><a href="${r('/')}">Início</a><span>/</span><a href="${r(d.url)}">${d.nome}</a>
      <ol class="steps4">${d.camadas.map(([t, u], i) =>
        `<li${i + 1 === layer ? ' class="cur"' : ''}><a href="${r(u)}"><b>${i + 1}</b> ${t}</a></li>`).join('')}</ol></div>`;
  }
  return `<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${title} — LeanOS</title>
<meta name="description" content="${desc || 'LeanOS: sistema operacional do zero em Rust para o Raspberry Pi 500, com foco em baixa latência.'}">
<link rel="icon" href="${r('/favicon.svg')}" type="image/svg+xml">
<link rel="preconnect" href="https://fonts.googleapis.com"><link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Barlow:wght@500;700&family=Barlow+Condensed:wght@800;900&family=JetBrains+Mono:wght@500;700;800&family=Space+Grotesk:wght@700&display=swap">
<link rel="stylesheet" href="${r('/style.css')}?v=${V_STYLE}">
<link id="theme" rel="stylesheet" href="${r('/theme-a.css')}?v=${V_THEME}">
${PREVIEW ? `<script>try{var v=new URLSearchParams(location.search).get('v')||localStorage.getItem('leanos-visual')||'a';v=v==='b'?'b':'a';localStorage.setItem('leanos-visual',v);document.getElementById('theme').href=document.getElementById('theme').href.replace(/theme-[ab]\\.css/,'theme-'+v+'.css')}catch(e){}</script>` : ''}
</head>
<body>
<header class="nav"><div class="wrap nav-in">
  <a class="logo" href="${r('/')}"><span class="dot"></span>LeanOS</a>
  <nav>${nav}<a href="${r('/trilhas/')}"${door === 'trilhas' ? ' class="on"' : ''}>Trilhas</a><a href="${r('/docs/')}"${door === 'docs' ? ' class="on"' : ''}>Docs</a>
  <a class="btn small" href="${GH}">GitHub</a>${PREVIEW ? '<button class="vswitch" type="button" onclick="var v=localStorage.getItem(\'leanos-visual\')===\'b\'?\'a\':\'b\';localStorage.setItem(\'leanos-visual\',v);location.reload()">visual A/B</button>' : ''}</nav>
</div></header>
${stepper}
<main class="wrap page">
${esboco ? '<p class="draft">Esboço: esta camada ainda será aprofundada. O que está escrito já é verificável.</p>' : ''}
${body}
</main>
<footer><div class="wrap foot">
  <span>© 2026 Sergio Leal · LeanOS · <a href="${r('/aberto/')}">Apache License 2.0</a></span>
  <span><a href="${GH}">github.com/sergioleal/leanos</a></span>
</div></footer>
</body>
</html>
`;
}

const pages = [];
const add = (path, o) => pages.push([path, o]);
const next = (path, label, to) => `<p class="next"><a class="btn" href="${rel(path, to)}">${label} →</a></p>`;
const tag = (t, c) => `<span class="tag ${c}">${t}</span>`;
const M = tag('medido', 'm'), E = tag('estimado', 'e'), G = tag('meta', 'g');

// ---- HOME ------------------------------------------------------------------------------------
add('', { title: 'Um sistema operacional do zero', desc: 'Kernel em Rust para o Raspberry Pi 500: feito do zero, focado em baixa latência, aberto e gratuito.', body: (() => {
  const p = '';
  const door = (k, hook, txt) => `<a class="door" href="${rel(p, DOORS[k].url)}"><span class="n">${DOORS[k].n}</span><h3>${hook}</h3><p>${txt}</p><span class="go">Começar por aqui →</span></a>`;
  return `
<section class="hero">
  <p class="kicker">kernel em Rust · sem Linux · Raspberry Pi 500</p>
  <h1>Feito do zero.<br><em>Para hardware pequeno.</em></h1>
  <p class="lead">Um sistema operacional em Rust, sem Linux por baixo. Baixa latência para áudio, vídeo e robótica. Aberto e gratuito.</p>
  <div class="cta"><a class="btn" href="${rel(p, '/zero/')}">Como nasceu</a><a class="btn alt" href="${rel(p, '/latencia/medidas/')}">Ver as medições</a></div>
</section>
<section class="doors">
  ${door('zero', 'Do zero, para hardware pequeno', 'Kernel próprio em Rust, sem herdar Linux. Roda hoje no Pi 500 de verdade: vídeo, memória, 4 núcleos, cartão SD, USB e teclado.')}
  ${door('latencia', 'Baixa latência', 'Pensado para áudio, e depois vídeo, robótica e afins. Medido até agora só no áudio, com uma interface USB; o DSP vem em etapas.')}
  ${door('aberto', 'Aberto e gratuito', 'Código público no GitHub sob a Apache License 2.0. Dá para compilar, rodar no QEMU e contribuir.')}
</section>
<section class="layers">
  <h2>Como o site está organizado</h2>
  <ol class="legend">
    <li><b>1</b> Visão geral<br><span>em linguagem simples</span></li>
    <li><b>2</b> Como funciona<br><span>a ideia por dentro</span></li>
    <li><b>3</b> Medições e dados<br><span>o que foi medido e o que é meta</span></li>
    <li><b>4</b> Docs e código<br><span>os documentos técnicos reais</span></li>
  </ol>
</section>
<section>
  <h2>Ou comece pelo seu perfil</h2>
  <div class="chips">
    <a href="${rel(p, '/trilhas/#audio')}">🎸 Áudio e música</a>
    <a href="${rel(p, '/trilhas/#video')}">🎬 Vídeo</a>
    <a href="${rel(p, '/trilhas/#robotica')}">🤖 Robótica</a>
    <a href="${rel(p, '/trilhas/#kernel')}">🧠 Entender o kernel</a>
    <a href="${rel(p, '/trilhas/#contribuir')}">🤝 Contribuir</a>
  </div>
</section>
<section>
  <h2>Medições</h2>
  <p class="sub">Cada número diz se foi medido ou se é só uma meta. A medida de latência abaixo vale só para a PreSonus Quantum ES 2 (USB), num Pi 500, em loopback (cabo Main 1 → entrada 1): não é latência analógica externa e não vale para outras interfaces. O quadro completo está na <a href="${rel(p, '/latencia/medidas/')}">camada 3 da baixa latência</a>.</p>
  <div class="stats">
    <div><b>1,5 a 2 ms</b><span>ida e volta em loopback, medida com a PreSonus Quantum ES 2, USB; patamares entre partidas de 1,51 a 1,76 ms ${M}</span></div>
    <div><b>8 de 8</b><span>fases do Release 1 rodando no Pi 500 real ${M}</span></div>
    <div><b>≤ 2,5 ms</b><span>meta do loopback completo ${G}</span></div>
  </div>
</section>`;
})() });

// ---- PORTA 1: DO ZERO ------------------------------------------------------------------------
add('zero', { title: 'Do zero, para hardware pequeno', door: 'zero', layer: 1, body: `
<h1>Feito do zero, para hardware pequeno</h1>
<p class="lead">Quase todo sistema moderno herda décadas de código. O LeanOS faz o contrário: um kernel escrito em Rust, só com o que o Raspberry Pi 500 precisa, sem Linux, sem U-Boot e sem UEFI.</p>
<div class="grid">
  <article class="card"><h3>Sem herança</h3><p>O firmware do Pi carrega o kernel e ele fala direto com o hardware: HDMI, memória, interrupções, quatro núcleos, cartão SD, USB e teclado.</p></article>
  <article class="card"><h3>Pequeno de propósito</h3><p>Kernel monolítico simples, em modo texto, com shell e programas em Rust. Cabe na cabeça de uma pessoa.</p></article>
  <article class="card"><h3>Roda no hardware real</h3><p>As 8 fases do Release 1 foram testadas no Pi 500, não só no emulador. ${M}</p></article>
</div>
${next('zero', 'Como funciona', '/zero/como-funciona/')}` });

add('zero/como-funciona', { title: 'Do zero: como funciona', door: 'zero', layer: 2, body: `
<h1>Como funciona</h1>
<p class="lead">O caminho do boot ao shell, em oito fases. Cada uma só foi dada como pronta depois de rodar no Pi 500.</p>
<ol class="phases">
  <li><b>Boot + HDMI.</b> Framebuffer pedido ao firmware pelo mailbox. O firmware entrega 16 bpp por padrão; o kernel passou a perguntar a profundidade real.</li>
  <li><b>Exceções, GIC, timer.</b> Vetores de exceção e interrupções pelo GIC do BCM2712.</li>
  <li><b>Memória.</b> Lê o DTB, aloca quadros, liga MMU e caches, tem heap. Os 8 GB do Pi são lidos do device tree.</li>
  <li><b>Processos.</b> Threads, programas em EL0 (modo usuário), syscalls e carregador ELF.</li>
  <li><b>Multicore.</b> Os 4 núcleos ligados por PSCI.</li>
  <li><b>Cartão SD e FAT32.</b> Driver SDHCI próprio e FAT32 com nomes longos (VFAT). Caminhos do sistema em minúsculas, como no Unix.</li>
  <li><b>Teclado USB.</b> O kernel configura sozinho o PCIe do BCM2712 e o chip RP1, e fala xHCI com o teclado interno.</li>
  <li><b>Shell e userland.</b> Shell, utilitários e apps, com bibliotecas compartilhadas carregadas do cartão.</li>
</ol>
<h2>Três placas, um código</h2>
<table><thead><tr><th>Placa</th><th>Para quê</th></tr></thead><tbody>
<tr><td>Raspberry Pi 500</td><td>O alvo real</td></tr>
<tr><td>QEMU <code>raspi4b</code></td><td>Mailbox, SDHCI, spin table</td></tr>
<tr><td>QEMU <code>virt</code></td><td>PCIe, xHCI, teclado USB</td></tr></tbody></table>
${next('zero/como-funciona', 'Medições e dados', '/zero/medidas/')}` });

add('zero/medidas', { title: 'Do zero: medições e status', door: 'zero', layer: 3, esboco: true, body: `
<h1>Medições e status</h1>
<p class="lead">O que foi confirmado no Pi 500 real, fase por fase, e uma medição curiosa.</p>
<table><thead><tr><th>Fase</th><th>Situação</th><th>Testado em</th></tr></thead><tbody>
<tr><td>1. Boot + HDMI</td><td>pronta</td><td>QEMU raspi4b e Pi 500</td></tr>
<tr><td>2. Exceções, GIC, timer</td><td>pronta</td><td>QEMU raspi4b e Pi 500</td></tr>
<tr><td>3. Memória</td><td>pronta (sem <i>higher half</i>)</td><td>QEMU raspi4b e Pi 500</td></tr>
<tr><td>4. Processos</td><td>pronta</td><td>QEMU raspi4b e Pi 500</td></tr>
<tr><td>5. Multicore</td><td>pronta</td><td>QEMU e Pi 500 (PSCI)</td></tr>
<tr><td>6. Cartão SD e FAT32</td><td>pronta; escrita foi sendo adicionada depois</td><td>QEMU raspi4b e Pi 500</td></tr>
<tr><td>7. Teclado USB</td><td>pronta</td><td>QEMU virt e Pi 500</td></tr>
<tr><td>8. Shell e userland</td><td>pronta</td><td>QEMU virt e Pi 500</td></tr></tbody></table>
<p class="note">Fonte: <a href="${GH}/blob/main/PLAN.md">PLAN.md</a>, status de 2026-11-28 (Release 1 completo).</p>
<h2>Cache faz diferença</h2>
<p>No Pi real, o mesmo laço de leitura levou 183.834 µs sem cache e 438 µs com MMU e cache ligados, cerca de 420 vezes mais rápido. ${M}</p>
${next('zero/medidas', 'Docs e código', '/docs/#zero')}` });

// ---- PORTA 2: BAIXA LATENCIA -----------------------------------------------------------------
add('latencia', { title: 'Baixa latência', door: 'latencia', layer: 1, body: `
<h1>Foco em baixa latência</h1>
<p class="lead">Áudio ao vivo não perdoa atraso. O LeanOS põe a thread de áudio sozinha em um núcleo e fala USB direto com a interface, sem pilha de sistema no meio.</p>
<div class="stats">
  <div><b>1,5 a 2 ms</b><span>ida e volta em loopback, com a PreSonus Quantum ES 2, USB, num Pi 500 ${M}</span></div>
  <div><b>0 perdas</b><span>em dois testes de 30 min, 9002 cliques cada ${M}</span></div>
</div>
<p class="note">Medido com a PreSonus Quantum ES 2 (USB), num Pi 500, em loopback (cabo Main 1 → entrada 1). Não é latência analógica externa e não vale para outras interfaces. Não inclui o DSP (plugins), que entra por etapas e ainda não tem medida de ponta a ponta.</p>
<h2>Seus modelos, sua licença</h2>
<p><b>Traga o seu modelo NAM e a sua IR: o LeanOS não distribui nenhum.</b> A licença de cada modelo ou IR é de quem o criou.</p>
<h2>E além do áudio?</h2>
<p>As mesmas ideias (um núcleo reservado, nada entre o programa e o dispositivo) servem para vídeo, robótica e outras tarefas de tempo real. <b>Isso é direção, não resultado:</b> por enquanto só o áudio tem medição.</p>
${next('latencia', 'Como funciona', '/latencia/como-funciona/')}` });

add('latencia/como-funciona', { title: 'Baixa latência: como funciona', door: 'latencia', layer: 2, esboco: true, body: `
<h1>Como funciona</h1>
<h2>O caminho do som</h2>
<p>O programa escreve amostras numa fila de PCM. O driver xHCI do kernel as envia à interface USB em <b>um pacote a cada 125 µs</b> (um microquadro). A captura volta pelo mesmo caminho.</p>
<h2>Um núcleo só para o áudio</h2>
<p>O core 3 roda a thread de áudio, que gira sem dormir e atende o xHCI. Os outros núcleos ficam para o resto do sistema. Nos testes de carga, três núcleos ocupados com <code>rig spin</code> não afetaram o áudio. ${M}</p>
<h2>O que é "lead"</h2>
<p>É a fila de pacotes que o áudio espera antes de sair. Era de 2,5 ms; o modo tardio chegou a 125 µs, um pacote.</p>
<h2>Plugins LOPS</h2>
<p><b>LOPS</b> (Low-latency Optimized Plugin Standard) é o formato de plugin do LeanOS. Existem plugins de ganho, de resposta de impulso (IR) e de modelos NAM (Neural Amp Modeler). O <code>rig</code> toca pacotes de boards gerados no PluginBoard.</p>
<p><b>Traga o seu modelo NAM e a sua IR: o LeanOS não distribui nenhum.</b> A licença de cada modelo ou IR é de quem o criou.</p>
${next('latencia/como-funciona', 'Medições e dados', '/latencia/medidas/')}` });

add('latencia/medidas', { title: 'Baixa latência: medições', door: 'latencia', layer: 3, body: `
<h1>Medições e metas</h1>
<p class="lead">Cada linha diz se o número foi medido, estimado ou é só uma meta. Medido com a PreSonus Quantum ES 2 (USB), num Pi 500, em loopback (cabo Main 1 → entrada 1). Não é latência analógica externa e não vale para outras interfaces.</p>
<h2>Evolução da ida e volta (mediana)</h2>
<table><thead><tr><th>Marco</th><th>Ida e volta</th><th>Como</th></tr></thead><tbody>
<tr><td>Original (lead 2,5 ms)</td><td><b>3,98 ms</b> ${M}</td><td>programa de usuário (<code>audio lat</code>)</td></tr>
<tr><td>Modo tardio</td><td><b>2,08 ms</b> ${M}</td><td>programa de usuário (<code>rig lead</code>)</td></tr>
<tr><td>Sem carga, escalonador corrigido</td><td><b>1,71 ms</b> ${M}</td><td>programa de usuário</td></tr>
<tr><td>Sob carga</td><td><b>1,56 ms</b> ${M}</td><td>dentro da thread de áudio</td></tr></tbody></table>
<p class="note">As duas últimas linhas usam pontos de medição diferentes e cargas diferentes; a diferença de 0,15 ms (cerca de um pacote) não dá para atribuir só ao instrumento. Detalhes em <a href="${doc('AUDIO.md')}">AUDIO.md</a> §19 e §22.</p>
<h2>Teste de resistência (<code>rig soak</code>, 30 minutos)</h2>
<table><thead><tr><th>Critério</th><th>Resultado</th></tr></thead><tbody>
<tr><td>Lead</td><td>125 µs (1 pacote) ${M}</td></tr>
<tr><td>Ida e volta mediana</td><td>1,69 a 1,81 ms ${M}</td></tr>
<tr><td>Patamar entre partidas do fluxo</td><td>cerca de 1,51, 1,64 e 1,76 ms; muda em passos de 125 µs conforme o instante em que o fluxo começa ${M}</td></tr>
<tr><td>Jitter dentro de um minuto</td><td>116 µs ${M}</td></tr>
<tr><td>Perdas, erros e underruns</td><td>0 em duas execuções de 30 min ${M}</td></tr>
<tr><td>P99,9</td><td>2000 µs: no limite de 2,0 ms, não abaixo ${M}</td></tr></tbody></table>
<h2>O que ainda é estimativa ou meta</h2>
<table><thead><tr><th>Item</th><th>Valor</th><th></th></tr></thead><tbody>
<tr><td>Parte do hardware da interface (conversores e buffers)</td><td>~1,5 ms por extrapolação (faixa 1,4 a 1,65)</td><td>${E}</td></tr>
<tr><td>Custo do NAM por bloco de 64 amostras (modelo "mesa")</td><td>~91 µs, para um orçamento de 125 µs por pacote</td><td>${M}</td></tr>
<tr><td>Loopback completo</td><td>≤ 2,5 ms</td><td>${G}</td></tr>
<tr><td>Guitarra → fone, bloco de 16 a 32</td><td>≤ 3 ms</td><td>${G}</td></tr></tbody></table>
<p class="note">Vídeo e robótica: nenhuma medição ainda. O custo do NAM foi medido com um modelo de teste; traga o seu modelo NAM e a sua IR, pois o LeanOS não distribui nenhum.</p>
${next('latencia/medidas', 'Docs e código', '/docs/#latencia')}` });

// ---- PORTA 3: ABERTO -------------------------------------------------------------------------
add('aberto', { title: 'Aberto e gratuito', door: 'aberto', layer: 1, body: `
<h1>Aberto e gratuito</h1>
<p class="lead">O código do LeanOS é público e está sob a <b>Apache License 2.0</b>: você pode usar, estudar, modificar e redistribuir, inclusive em projetos comerciais, mantendo os avisos.</p>
<div class="grid">
  <article class="card"><h3>Licença</h3><p><a href="${GH}/blob/main/LICENSE">Apache License 2.0</a>, só para o código do LeanOS. Os componentes de terceiros e suas licenças estão no <a href="${GH}/blob/main/NOTICE">NOTICE</a>.</p></article>
  <article class="card"><h3>Código</h3><p>Tudo em <a href="${GH}">github.com/sergioleal/leanos</a>: kernel, programas de usuário, plugins e scripts.</p></article>
  <article class="card"><h3>Documentação</h3><p>Os documentos técnicos ficam junto do código, na pasta <code>docs/</code>.</p></article>
</div>
<h2>Modelos NAM e IRs</h2>
<p><b>Traga o seu modelo NAM e a sua IR: o LeanOS não distribui nenhum.</b> A licença de cada modelo ou IR é de quem o criou. Modelos e IRs de terceiros não fazem parte do projeto e não são cobertos pela Apache License 2.0.</p>
${next('aberto', 'Como contribuir', '/aberto/contribuir/')}` });

add('aberto/contribuir', { title: 'Como contribuir', door: 'aberto', layer: 2, body: `
<h1>Como contribuir</h1>
<p class="lead">Windows + PowerShell, com <code>rustup</code> instalado. O <code>rust-toolchain.toml</code> baixa o Rust e o alvo AArch64 sozinho.</p>
<div class="steps">
  <div><h3>1 · Compilar</h3><pre>git clone ${GH}.git
cd leanos
.\\scripts\\build.ps1</pre><p class="note">Gera <code>out\\leanos.img</code> para o Pi 500.</p></div>
<div><h3>2 · Rodar no QEMU</h3><pre>winget install SoftwareFreedomConservancy.QEMU</pre><p class="note">As instruções de execução (placas <code>raspi4b</code> e <code>virt</code>) estão no <a href="${GH}/blob/main/README.md">README</a>.</p></div>
<div><h3>3 · Montar o cartão</h3><pre>.\\scripts\\sd-stage.ps1 -Build</pre><p class="note">Monta a imagem em <code>out\\sdroot</code>. Gravar no cartão é outro script e sempre pede confirmação.</p></div>
</div>
<h2>Regras da casa</h2>
<ul class="list">
<li>Nomes de arquivo e caminhos do sistema em minúsculas (o FAT32 do kernel diferencia a caixa).</li>
<li>Todo app em <code>user/src/bin</code> precisa de uma linha em <code>user/app_icons.txt</code>.</li>
<li>Comentários e documentação em português.</li>
</ul>
${next('aberto/contribuir', 'Status das fases', '/zero/medidas/')}` });

// ---- TRILHAS ---------------------------------------------------------------------------------
const trail = (id, emoji, nome, intro, links) => `
<section class="trail" id="${id}"><h2>${emoji} ${nome}</h2><p>${intro}</p>
<ul class="list">${links.map(([t, u]) => `<li><a href="${rel('trilhas', u)}">${t}</a></li>`).join('')}</ul></section>`;
add('trilhas', { title: 'Trilhas por perfil', door: 'trilhas', body: `
<h1>Trilhas por perfil</h1>
<p class="lead">Cada trilha é uma ordem sugerida de leitura, da visão geral aos documentos técnicos.</p>
${trail('audio', '🎸', 'Áudio e música', 'Interessa a ida e volta, os plugins e o que já foi medido.', [
  ['Baixa latência: visão geral', '/latencia/'], ['Como funciona', '/latencia/como-funciona/'], ['Medições e metas', '/latencia/medidas/'],
  ['AUDIO.md (USB, latência, rodadas de teste)', doc('AUDIO.md')], ['RIG.md (o player de boards)', doc('RIG.md')], ['LOPS.md (formato dos plugins)', doc('LOPS.md')]])}
${trail('video', '🎬', 'Vídeo', 'Ainda sem medição. A base (HDMI direto, núcleo reservado) existe; o que falta é testar.', [
  ['Do zero: como funciona', '/zero/como-funciona/'], ['Baixa latência: visão geral', '/latencia/']])}
${trail('robotica', '🤖', 'Robótica', 'Ainda sem medição. O interesse é a previsibilidade de tempo, que hoje só foi medida no áudio.', [
  ['Baixa latência: como funciona', '/latencia/como-funciona/'], ['Medições e metas', '/latencia/medidas/'], ['MEMORIA.md', doc('MEMORIA.md')]])}
${trail('kernel', '🧠', 'Entender o kernel', 'Do boot ao shell, fase por fase.', [
  ['Do zero: visão geral', '/zero/'], ['Como funciona', '/zero/como-funciona/'], ['Status e medidas', '/zero/medidas/'],
  ['PLAN.md', `${GH}/blob/main/PLAN.md`], ['SHELL.md', doc('SHELL.md')], ['STORE.md (armazenamento em /dados)', doc('STORE.md')]])}
${trail('contribuir', '🤝', 'Contribuir', 'Compile, rode e escolha uma fase ou um documento para melhorar.', [
  ['Aberto e gratuito', '/aberto/'], ['Como contribuir', '/aberto/contribuir/'], ['Repositório', GH]])}` });

// ---- DOCS ------------------------------------------------------------------------------------
const dl = (f, t) => `<li><a href="${doc(f)}"><code>${f}</code></a> — ${t}</li>`;
add('docs', { title: 'Documentação técnica', door: 'docs', body: `
<h1>Documentação técnica</h1>
<p class="lead">Camada 4: os documentos reais do repositório, no GitHub.</p>
<h2 id="zero">Do zero</h2>
<ul class="list"><li><a href="${GH}/blob/main/PLAN.md"><code>PLAN.md</code></a> — roteiro e status das fases</li>${dl('SHELL.md', 'o shell e os comandos')}${dl('STORE.md', 'armazenamento de dados em /dados (exFAT)')}${dl('MEMORIA.md', 'memória')}${dl('TESTES.md', 'como o sistema é testado')}</ul>
<h2 id="latencia">Baixa latência</h2>
<p class="note">Traga o seu modelo NAM e a sua IR: o LeanOS não distribui nenhum, e a licença de cada um é de quem o criou.</p>
<ul class="list">${dl('AUDIO.md', 'áudio USB, latência medida, rodadas de teste')}${dl('RIG.md', 'o player de boards e o formato do pacote')}${dl('RIG_KERNEL.md', 'kernel enxuto só para o rig')}${dl('LOPS.md', 'especificação do formato de plugin (ABI)')}${dl('PLUGINS.md', 'plano e arquitetura dos plugins')}${dl('UAC.md', 'USB Audio Class')}</ul>` });

// ---- escrita ---------------------------------------------------------------------------------
for (const [path, o] of pages) {
  const file = join(OUT, path, 'index.html');
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, shell({ path, ...o }));
}
console.log(`ok: ${pages.length} paginas em ${OUT}`);
