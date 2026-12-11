// Gera o site inscenity.dev (v2; marca inscenity, o SO continua InscenityOS): PT na raiz, EN em /en/. Fonte: website/src/ + website/i18n/{pt,en}.mjs.
// Uso:  SITE_ENV=dev node website/scripts/site-build.mjs   (padrao: dev; saida em out/site-dev/)
//       SITE_ENV=prod node website/scripts/site-build.mjs  (saida em out/site-prod/; publicar so com ok explicito)
// A pasta website/legado/ e a producao antiga (congelada); este gerador nao a toca. Veja website/docs/SITE.md.
import { mkdirSync, writeFileSync, readFileSync, copyFileSync, rmSync, readdirSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { articleToHtml } from './academy.mjs';
import pt from '../i18n/pt.mjs';
import en from '../i18n/en.mjs';
import casoPt from '../i18n/caso-pt.mjs';
import casoEn from '../i18n/caso-en.mjs';
import casoMtPt from '../i18n/caso-mt-pt.mjs';
import casoMtEn from '../i18n/caso-mt-en.mjs';
import { CH as MCH, COSTM, LATEM } from '../i18n/caso-mt-data.mjs';
import { histHtml, HIST } from '../i18n/historico.mjs';
import casosIdx from '../i18n/casos-index.mjs';
import casoTxPt from '../i18n/caso-taxa-pt.mjs';
import casoTxEn from '../i18n/caso-taxa-en.mjs';
import { D0 } from '../i18n/caso-taxa-data.mjs';
import casoSerPt from '../i18n/caso-serie-pt.mjs';
import casoSerEn from '../i18n/caso-serie-en.mjs';
import { SER, SCM } from '../i18n/caso-serie-data.mjs';
import { BEST, best48, RATES, VALIDOS, ALL_P50, inject, tokens, rot as rotuloOf, ms as qms } from './site-quantum.mjs';

// Tokens @X@ dos textos viram os numeros de docs/resultados_quantum.json (veja site-quantum.mjs).
for (const [o, c] of [[pt, 'pt'], [casoPt, 'pt'], [en, 'en'], [casoEn, 'en'], [casosIdx.pt, 'pt'], [casosIdx.en, 'en']]) inject(o, c);

const ENV = process.env.SITE_ENV === 'prod' ? 'prod' : 'dev';
const ROOT = fileURLToPath(new URL('../../', import.meta.url));
const OUT = join(ROOT, 'out', `site-${ENV}`);
const SRC = join(ROOT, 'website', 'src');
const GH = 'https://github.com/sergioleal/leanos';
const ORIGIN = 'https://inscenity.dev';
const V = createHash('md5').update(readFileSync(join(SRC, 'style.css'))).digest('hex').slice(0, 8);
const LANGS = { pt, en };
const ACADEMY = 'academy/behind-the-sound/temporada-0/';
const ORDER = ['musico', 'plugins', 'maker', 'integrador', 'estudante', 'privacidade', 'rust'];

// Textos fixos do gerador, por idioma.
const T = {
  pt: { falta: 'O que ainda falta', all: 'Todas as trilhas', allLead: 'Escolha o que você quer fazer.', measure: 'Medições', trailsTitle: 'Todas as trilhas' },
  en: { falta: 'Not done yet', all: 'All tracks', allLead: 'Pick what you want to do.', measure: 'Measurements', trailsTitle: 'All tracks' },
};

const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const prefix = (L) => (L.code === 'pt' ? '' : 'en/');
// Caminho da pagina no site, ex.: 'musico/' ou 'en/musico/'. '' = home PT.
const ALIAS = { pt: { 'caso-quantum/': 'estudo-de-caso/quantum/', 'caso-multitaxa/': 'estudo-de-caso/multitaxa/', 'caso-serie/': 'estudo-de-caso/quatro-cadeias/', 'casos/': 'estudos-de-caso/', 'caso-taxa/': 'estudo-de-caso/taxa-de-transporte/' }, en: { 'caso-quantum/': 'case-study/quantum/', 'caso-multitaxa/': 'case-study/multirate/', 'caso-serie/': 'case-study/four-chains/', 'casos/': 'case-studies/', 'caso-taxa/': 'case-study/transport-rate/' } };
const CASO = { pt: casoPt, en: casoEn };
const CASOMT = { pt: casoMtPt, en: casoMtEn };
const CASOSER = { pt: casoSerPt, en: casoSerEn };
const CASOTX = { pt: casoTxPt, en: casoTxEn };
const full = (L, p) => prefix(L) + (ALIAS[L.code][p] ?? p);
// Link relativo de uma pagina em `from` (caminho sem barra inicial) para `to` (caminho do site).
const rel = (from, to) => {
  if (/^https?:/.test(to)) return to;
  const depth = from.split('/').filter(Boolean).length;
  return (depth ? '../'.repeat(depth) : './') + to.replace(/^\//, '');
};
// Marcadores de texto: {m}{e}{g} = selos; href="@/x/" = link interno no idioma da pagina.
const fx = (s, L, from) => s
  .replace(/\s*\{m\}/g, '')
  .replace(/\{([eg])\}/g, (_, k) => `<span class="lbl">${L.tags[k]}</span>`)
  .replace(/href="@\/([^"]*)"/g, (_, p) => `href="${rel(from, full(L, p))}"`)
  .replace(/(href|src)="@@\/([^"]*)"/g, (_, a, p) => `${a}="${rel(from, p)}"`);

function head(L, from, { title, desc, path, ptOnly }) {
  const r = (u) => rel(from, u);
  const alt = (l) => `${ORIGIN}/${full(LANGS[l], path)}`;
  return `<!doctype html>
<html lang="${L.lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(title)} — inscenity</title>
<meta property="og:site_name" content="Inscenity">
<meta property="og:type" content="website">
<meta property="og:title" content="${esc(title)}">
<meta property="og:description" content="${esc(desc)}">
<meta property="og:url" content="${ORIGIN}/${full(L, path)}">
<meta property="og:image" content="${ORIGIN}/img/og-brasa-${L.code}.png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:image" content="${ORIGIN}/img/og-brasa-${L.code}.png">
<meta name="theme-color" content="#16171a">
<meta name="description" content="${esc(desc)}">
${ENV === 'dev' ? '<meta name="robots" content="noindex, nofollow">\n' : ''}${ptOnly ? `<link rel="canonical" href="${alt('pt')}">` : `<link rel="canonical" href="${alt(L.code)}">
<link rel="alternate" hreflang="pt-BR" href="${alt('pt')}">
<link rel="alternate" hreflang="en" href="${alt('en')}">
<link rel="alternate" hreflang="x-default" href="${alt('pt')}">`}
${path === '' && L.code === 'pt' ? `<script>/* so na raiz, idioma do navegador que nao comeca por pt vai para /en/; a escolha manual (PT ou EN) tem prioridade (guardada so neste navegador); robos ficam no PT */try{var s=null;try{s=localStorage.getItem('inscenity-lang')||localStorage.getItem('leanos-lang')}catch(e){}var l=(navigator.language||'').toLowerCase();var w=s||(l&&l.indexOf('pt')!==0?'en':'pt');if(w==='en'&&!/bot|crawl|spider|slurp|facebookexternalhit|whatsapp|telegram|preview|embed|lighthouse/i.test(navigator.userAgent||'')){location.replace('en/')}}catch(e){}</script>
` : ''}<link rel="icon" href="${r('/favicon.svg')}" type="image/svg+xml">
<link rel="icon" href="${r('/favicon.ico')}" sizes="48x48">
<link rel="apple-touch-icon" href="${r('/img/apple-touch-icon.png')}">
<link rel="manifest" href="${r('/site.webmanifest')}">
<link rel="preload" href="${r('/fonts/barlow-latin-500-normal.woff2')}" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="${r('/style.css')}?v=${V}">
</head>`;
}

function shell(L, path, { title, desc, body, bar = true, ptOnly = false }) {
  const from = full(L, path);
  const O = L.code === 'pt' ? en : pt;
  const r = (p) => rel(from, full(L, p));
  const otherHref = rel(from, full(O, ptOnly ? '' : path));
  const nav = `<a class="navcase" href="${rel(from, full(L, 'casos/'))}">${L.ui.nav.caso}</a><a href="${r('plugins/#primeiro')}">${L.ui.nav.plugin}</a><a href="${r('latencia/')}">${L.ui.nav.measure}</a><a href="${rel(from, full(pt, ACADEMY))}">${L.ui.nav.academy}</a><a href="${r('beyond-audio/')}">${L.ui.nav.beyond}</a><a href="${r('docs/')}">${L.ui.nav.docs}</a><a class="btn small" href="${GH}">GitHub</a>
  <span class="lang"><span>${L.other === 'EN' ? 'PT' : 'EN'}</span><a href="${otherHref}" hreflang="${O.code}" data-lang="${O.code}">${L.other}</a></span>`;
  const hint = `<div class="langhint" id="langhint"><span>${L.ui.langhint}</span><a href="${otherHref}" data-lang="${O.code}">${L.ui.langhintGo}</a></div>`;
  const script = `<script>try{var o='${O.code}',c='${L.code}',h=document.getElementById('langhint');
document.querySelectorAll('[data-lang]').forEach(function(a){a.addEventListener('click',function(){try{localStorage.setItem('inscenity-lang',a.getAttribute('data-lang'))}catch(e){}})});
var p=null;try{p=localStorage.getItem('inscenity-lang')||localStorage.getItem('leanos-lang')}catch(e){}
if(!p&&((navigator.language||'').toLowerCase().indexOf(o)===0)){h.style.display='block'}}catch(e){}</script>`;
  return `${head(L, from, { title, desc, path, ptOnly })}
<body>
${ENV === 'dev' ? `<div class="devbar">${L.ui.devbar}</div>` : ''}${hint}
<a class="skip" href="#conteudo">${L.ui.skip}</a><header class="nav"><div class="wrap nav-in">
  <a class="logo" href="${r('')}"><img src="${rel(from, '/img/inscenity-horizontal.svg')}" alt="Inscenity" width="136" height="21"></a>
  <nav>${nav}</nav>
</div></header>
<main id="conteudo" class="wrap page" tabindex="-1">
${body}
</main>
<footer><div class="wrap foot">
  <span>${L.ui.footer} <a href="${r('aberto/')}">${L.ui.license}</a> · <a href="${rel(from, full(pt, ACADEMY))}">${L.ui.academy}</a> · <a href="${r('beyond-audio/')}">${L.ui.beyond}</a> · <a href="${r('trilhas/')}">${L.ui.trails}</a> · <a href="${r('privacidade/')}">${L.ui.privacy}</a></span>
  <span><a href="${GH}"><code>github.com/sergioleal/leanos</code></a></span>
</div></footer>
${script}
</body>
</html>
`;
}

// Painel de uma trilha (usado na home, no indice e em "outras trilhas").
function port(L, from, p) {
  const href = rel(from, full(L, p.slug + '/'));
  return `<a class="port${p.kind === 'main' ? ' main' : ''}" href="${href}"><span class="ey">${esc(p.ey)}</span><h3>${esc(p.hook)}</h3><p>${fx(esc(p.sub), L, from)}</p><span class="go">${esc(p.cta)} →</span></a>`;
}


const lk = (L, from, h) => h.startsWith('DOC:') ? `${GH}/blob/main/docs/${h.slice(4)}` : /^https?:/.test(h) ? h : fx(`href="${h}"`, L, from).slice(6, -1);
function homeSections(L, from) {
  const H = L.home; const f = (x) => fx(x, L, from);
  const SP = H.spot; const CS = CASO[L.code];
  const spot = `<section class="hs spot"><span class="ey">${CS.ey}</span><h2>${SP.h}</h2><p class="lead">${SP.lead}</p>
<div class="spotgrid"><div class="big"><b>${SP.big}</b><span>${f(SP.bigT)}</span><span>${SP.rates}</span></div><div>${barsHtml(L, chartSpec(L, CS), 2, 7)}</div></div>
<p class="note">${CS.chart.caption.replace(/; (fontes abaixo|sources below)\./, '.')} ${SP.src} ${histHtml('quantum', L.code).upd}.</p><p class="cta"><a class="btn" href="${rel(from, full(L, 'casos/'))}">${casosIdx[L.code].title}</a> <a class="btn" href="${rel(from, full(L, 'caso-quantum/'))}">${SP.cta}</a> </p>
<div class="cases">${[['caso-taxa/', CASOTX], ['caso-serie/', CASOSER], ['caso-multitaxa/', CASOMT]].map(([k, M]) => `<a class="case" href="${rel(from, full(L, k))}"><span class="ey">${CS.ey}</span><h3>${M[L.code].card.h}</h3><b>${M[L.code].card.n}</b><p>${M[L.code].card.t}</p><span class="go">${M[L.code].card.go} →</span></a>`).join('')}</div></section>
`;
  const AC = H.academy, acHub = rel(from, full(pt, ACADEMY)), acArt = rel(from, full(pt, 'academy/behind-the-sound/temporada-1/')), acT2 = rel(from, full(pt, 'academy/behind-the-sound/temporada-2/')), acT3 = rel(from, full(pt, 'academy/behind-the-sound/temporada-3/')), acT4 = rel(from, full(pt, 'academy/behind-the-sound/temporada-4/')), acT5 = rel(from, full(pt, 'academy/behind-the-sound/temporada-5/')), acT6 = rel(from, full(pt, 'academy/behind-the-sound/temporada-6/'));
  return spot + `<section class="hs"><h2 class="verb">${AC.h}</h2><p class="ey">${AC.ey}</p><p>${AC.p}</p><p class="cta"><a class="btn" href="${acHub}">${AC.cta}</a> <a class="btn" href="${acArt}">${AC.cta2}</a> <a class="btn" href="${acT2}">${AC.cta3}</a> <a class="btn" href="${acT3}">${AC.cta4}</a> <a class="btn" href="${acT4}">${AC.cta5}</a> <a class="btn" href="${acT5}">${AC.cta6}</a> <a class="btn" href="${acT6}">${AC.cta7}</a></p></section>
<section class="hs"><h2 class="verb">${H.numbers.h}</h2>
<div class="stats big">${H.numbers.items.map((x) => `<div><b>${esc(x.n)}</b><span>${f(x.t)}</span></div>`).join('')}</div>
<p class="note">${H.numbers.not}</p><p class="cta"><a class="btn" href="${rel(from, full(L, 'caso-quantum/'))}">${CASO[L.code].ey}: PreSonus Quantum ES 2</a></p></section>
<section class="hs"><h2 class="verb">${H.steps.h}</h2>
<ol class="steps-n">${H.steps.items.map((x) => `<li>${x}</li>`).join('')}</ol>
<p class="note">${H.steps.note}</p><p class="cta"><a class="btn" href="${lk(L, from, H.steps.href)}">${H.steps.cta}</a></p></section>
<section class="hs"><h2 class="verb">${H.inside.h}</h2>
<div class="grid">${H.inside.cards.map((c) => `<a class="card" href="${lk(L, from, c.href)}"><span class="ey">${c.ey}</span><h3>${c.h}</h3><p>${f(c.p)}</p></a>`).join('')}</div></section>
<section class="hs"><h2 class="verb">${H.beyond.h}</h2><p>${H.beyond.p}</p><p class="cta"><a class="btn" href="${rel(from, full(L, 'beyond-audio/'))}">${H.beyond.cta}</a></p></section>
<section class="hs final"><h2>${H.open.h}</h2><p>${H.open.p}</p><a class="btn" href="${GH}">${H.open.cta}</a></section>
<section class="hs"><h2 class="verb">${H.next.h}</h2><ul class="list">${H.next.items.map((x) => `<li>${x}</li>`).join('')}</ul></section>`;
}


function barsHtml(L, spec, dec, max) {
  const fmt = (v, d) => v.toFixed(d ?? dec).replace('.', L.code === 'pt' ? ',' : '.') + ' ' + spec.unit;
  return `<div class="bars" role="img" aria-label="${esc(spec.alt)}">${spec.bars.map((b) => `<div class="bar${b.hl ? ' hl' : ''}"><span class="bl">${esc(b.label)}</span><span class="bt"><i style="width:${(b.v / max * 100).toFixed(1)}%"></i>${b.mark ? `<em style="left:${(b.mark / max * 100).toFixed(1)}%"></em>` : ''}</span><b>${fmt(b.v, b.d)}</b>${b.markText ? `<small>${esc(b.markText)}</small>` : ''}</div>`).join('')}</div>`;
}

const SRCURL = { win: 'https://rmmedia.ru/threads/72423/page-22', daw: 'https://dawbench.com/images/DAWbench%20LLP%20Database-January-2025.pdf', pi: 'https://github.com/rerdavies/pipedal/discussions/329', mac: 'https://gearspace.com/threads/audio-interface-low-latency-performance-data-base.618474/' };
const DATA = {
  win: { 16: 4.00, 32: 4.20, 64: 4.87, 128: 7.20, 256: 11.87 },
  daw: { 32: 4.444, 64: 5.147, 128: 7.574, 256: 12.494, 512: 22.313 },
  pi: { 16: 'xrun', 32: 6.00, 48: 5.60, 64: 5.80, 128: 7.10 },
  mac: { 32: 6.583, 64: 7.917 },
};
const BUF = [16, 32, 48, 64, 128, 256, 512];
const KEYS = ['win', 'daw', 'pi', 'mac'];
function compareHtml(L, X) {
  const nf = (v, d = 2) => v.toFixed(d).replace('.', L.code === 'pt' ? ',' : '.');
  const DEC = { win: 2, daw: 3, pi: 2, mac: 3 };
  const cell = (v, k) => (v === undefined ? '' : v === 'xrun' ? 'xrun' : nf(v, DEC[k]));
  const head = `<tr>${X.colHead.map((h, i) => `<th>${h}${i ? `<br><a href="${SRCURL[KEYS[i - 1]]}">${X.colSrc[i - 1]}</a>` : ''}</th>`).join('')}</tr>`;
  const rows = BUF.map((b) => `<tr><td><b>${b}</b></td>${KEYS.map((k) => `<td>${cell(DATA[k][b], k)}</td>`).join('')}</tr>`).join('');
  const table1 = `<div class="tbl"><table><thead>${head}</thead><tbody>${rows}<tr class="lean"><td colspan="5">${X.leanosRow}</td></tr></tbody></table></div>`;
  // grafico de linhas
  const W = 480, H = 320, ml = 44, mr = 14, mt = 14, mb = 40, ymax = 24;
  const px = (i) => ml + (W - ml - mr) * i / (BUF.length - 1);
  const py = (v) => mt + (H - mt - mb) * (1 - v / ymax);
  const sty = { win: ['var(--text)', ''], daw: ['#bdbdbd', '9 5'], pi: ['#8a8a8a', '2 5'], mac: ['#d9d9d9', '14 4 3 4'] };
  let svg = `<svg class="lines" viewBox="0 0 ${W} ${H}" role="img" aria-label="${esc(X.chartAlt)}" xmlns="http://www.w3.org/2000/svg">`;
  for (const t of [0, 4, 8, 12, 16, 20, 24]) svg += `<line x1="${ml}" x2="${W - mr}" y1="${py(t)}" y2="${py(t)}" stroke="var(--line)" stroke-width="1"/><text x="${ml - 6}" y="${py(t) + 5}" text-anchor="end" font-size="14" fill="var(--mute)">${t}</text>`;
  BUF.forEach((b, i) => { svg += `<text x="${px(i)}" y="${H - 14}" text-anchor="middle" font-size="14" fill="var(--mute)">${b}</text>`; });
  svg += `<text x="${ml}" y="${H - 1}" font-size="12" fill="var(--mute)">buffer →</text><text x="${W - mr}" y="${H - 1}" text-anchor="end" font-size="12" fill="var(--mute)">ms ↑</text>`;
  for (const k of KEYS) {
    const pts = BUF.map((b, i) => [i, DATA[k][b]]).filter(([, v]) => typeof v === 'number');
    svg += `<polyline fill="none" stroke="${sty[k][0]}" stroke-width="3" ${sty[k][1] ? `stroke-dasharray="${sty[k][1]}"` : ''} points="${pts.map(([i, v]) => `${px(i).toFixed(1)},${py(v).toFixed(1)}`).join(' ')}"/>`;
    for (const [i, v] of pts) svg += `<circle cx="${px(i).toFixed(1)}" cy="${py(v).toFixed(1)}" r="4" fill="${sty[k][0]}"/>`;
  }
  svg += `<text x="${px(0) + 8}" y="${py(3.1)}" font-size="12" fill="var(--mute)">xrun: Pi 5, 16</text>`;
  svg += `<line x1="${ml}" x2="${W - mr}" y1="${py(best48.direto.p50 / 1000)}" y2="${py(best48.direto.p50 / 1000)}" stroke="var(--accent)" stroke-width="5"/><text x="${W - mr}" y="${py(best48.direto.p50 / 1000) - 8}" text-anchor="end" font-size="15" font-weight="700" fill="var(--accent)">InscenityOS ${nf(best48.direto.p50 / 1000, 1)} ms</text></svg>`;
  const swatch = (k) => `<svg width="40" height="8" aria-hidden="true"><line x1="0" x2="40" y1="4" y2="4" stroke="${sty[k][0]}" stroke-width="3" ${sty[k][1] ? `stroke-dasharray="${sty[k][1]}"` : ''}/></svg>`;
  const leg = `<ul class="legend">${KEYS.map((k) => `<li>${swatch(k)}${X.leg[k]}</li>`).join('')}<li><svg width="40" height="8" aria-hidden="true"><line x1="0" x2="40" y1="4" y2="4" stroke="var(--accent)" stroke-width="5"/></svg>${X.leg.leanos}</li></ul>`;
  return `<p>${X.intro}</p>
<h3>${X.t1}</h3>${table1}<p class="note">${X.caption}</p>
<h3>${X.t2}</h3>${svg}${leg}<p class="note">${X.chartCap}</p>
<h3>${X.t5}</h3><p>${X.stab}</p>`;
}


// Por taxa de amostragem (rig de usuario, cadeia vazia): fonte docs/TAXAS_CONSOLIDADO.md (#0175).
function ratesHtml(L, X) {
  const cell = (r) => ['direto', 'cadeia', 'acrescimo'].map((k) => `<td>${r[k] && r[k].p50 != null ? r[k].p50 : 'N/A'} / ${r[k] && r[k].p99 != null ? r[k].p99 : 'N/A'}</td>`).join('');
  const lbl = (r) => ` <span class="lbl" title="${rotuloOf(r, L.code)}">${X.hint}</span>`;
  const rows = RATES.map((R) => [R.g125, R.g0].filter(Boolean).map((r, i) => `<tr><td>${i === 0 ? `<b>${R.r} kHz</b> / N=${r.n}` : ''}</td><td>${r.guarda_us === 0 ? '0' : r.guarda_us + ' µs'}${lbl(r)}</td>${cell(r)}<td>${r.erros} / ${r.underruns} / ${r.perdas}</td></tr>`).join('')).join('');
  const table = `<div class="tbl"><table><thead><tr>${X.th.map((h) => `<th>${h}</th>`).join('')}</tr></thead><tbody>${rows}</tbody></table></div>`;
  const spec = (key) => ({ unit: 'ms', alt: `${X.alt[key]} ${RATES.filter((x) => x[key]).map((x) => `${x.r} kHz ${qms(x[key].direto.p50, L.code)} ms`).join(', ')}.`, bars: RATES.filter((x) => x[key]).map((x) => ({ label: `${x.r} kHz`, v: x[key].direto.p50 / 1000, hl: x[key] === BEST })) });
  const any0 = RATES.some((x) => x.g0);
  return `<p class="lead2">${X.intro}</p>
<h3>${X.h125}</h3>${barsHtml(L, spec('g125'), 3, 2.0)}
<h3>${X.h0}</h3>${barsHtml(L, spec('g0'), 3, 2.0)}${any0 ? `<p class="note">${X.note0}</p>` : ''}
<h3>${X.t}</h3>${table}<p class="note">${X.cond}</p>
<h3>${X.teachH}</h3><ul class="list">${X.teach.map((t) => `<li>${t}</li>`).join('')}</ul>
<p class="note">${X.caveat}</p>`;
}

// Barras do topo: InscenityOS (melhor valor e melhor a 48 kHz, do JSON) + valores publicados por terceiros.
function chartSpec(L, C) {
  const lab = (r) => `${C.chart.lean} (${r.taxa_hz / 1000} kHz)`;
  const lean = [{ label: lab(BEST), v: BEST.direto.p50 / 1000, d: 3, hl: true }];
  if (best48 !== BEST) lean.push({ label: lab(best48), v: best48.direto.p50 / 1000, d: 3, hl: true });
  const prov = C.chart.prov ? [{ label: C.chart.prov.label, v: C.chart.prov.v, d: 3, hl: true }] : []; // provisório: uma rodada de soak, sem destaque
  return { ...C.chart, bars: [...prov, ...lean, ...C.chart.bars] };
}
function trajSpec(C) {
  return { ...C.traj, bars: C.traj.bars.map((b) => (b.best ? { label: b.label, v: BEST.direto.p50 / 1000, hl: true } : b)) };
}

// Secao expansivel (details/summary: funciona sem JS e em tela estreita).
const exp = (h, inner, open = false) => `<details class="exp"${open ? ' open' : ''}><summary><span>${h}</span></summary><div class="exp-b">${inner}</div></details>`;
function casoPage(L) {
  const C = CASO[L.code]; const from = full(L, 'caso-quantum/');
  const ctxT = C.ctx;
  const secs = C.sections.map((x) => {
    let inner = x.html || '';
    if (x.traj) inner = `${barsHtml(L, trajSpec(C), 2, 4.2)}<p class="note">${C.traj.note}</p>${inner}`;
    if (x.steps) inner += barsHtml(L, C.steps, 3, 2.0);
    if (x.ctx) inner = compareHtml(L, ctxT);
    return exp(x.h, inner);
  }).join('\n');
  const overview = exp(C.overview.h, `${C.overview.html}<h3>${C.chart.h}</h3>${barsHtml(L, chartSpec(L, C), 2, 7)}<p class="note">${C.chart.caption}</p>`, true);
  const result = exp(C.rates.h, ratesHtml(L, C.rates), true);
  const HQ = histHtml('quantum', L.code);
  const body = `<section class="trailtop"><p class="ey">${C.ey}</p><h1>${C.title}</h1><p class="lead">${C.lead}</p><p class="note">${HQ.upd}</p></section>
<section class="expl" id="agora">
${overview}
${result}
${secs}
${exp(HQ.h, HQ.html)}
<p class="note"><a href="${rel(from, full(L, 'casos/'))}">${casosIdx[L.code].title}</a> · <a href="${rel(from, full(L, 'caso-taxa/'))}">${CASOTX[L.code].cta}</a> · <a href="${rel(from, full(L, 'caso-serie/'))}">${CASOSER[L.code].cta}</a> · <a href="${rel(from, full(L, 'caso-multitaxa/'))}">${CASOMT[L.code].cta}</a></p>
</section>`;
  emit(L, 'caso-quantum/', { title: C.title, desc: C.desc, body });
}
// Graficos agrupados do estudo da multitaxa: HTML/CSS (barras desde zero), valores de ../i18n/caso-mt-data.mjs; as tabelas abaixo sao a alternativa em texto.
const mean = (xs) => { const v = xs.filter((x) => x != null); return v.reduce((a, b) => a + b, 0) / v.length; };
// Construtores comuns dos graficos agrupados (duas barras por grupo: a = cinza-azulado, b = ciano).
function gc(L, C) {
  const dc = L.code === 'pt' ? ',' : '.';
  const f = (v, d = 0) => v.toFixed(d).replace('.', dc);
  const sg = (v, d = 1) => (v > 0 ? '+' : v < 0 ? '−' : '') + f(Math.abs(v), d) + '%';
  const leg = `<div class="mtc-leg"><span><i class="a"></i>${C.a}</span><span><i class="b"></i>${C.b}</span></div>`;
  const wh = (w, max) => (w ? `<s class="wh" style="left:${(w[0] / max * 100).toFixed(2)}%;width:${Math.max((w[1] - w[0]) / max * 100, 0.4).toFixed(2)}%"></s>` : '');
  const row = (label, a, b, d, max, av, bv, o = {}) => `<div class="mtc-g${o.hl ? ' hl' : ''}"><div class="mtc-l">${label}</div><div class="mtc-bars"><div class="mtc-r"><span class="bt"><i class="a" style="width:${Math.max(a / max * 100, 0.6).toFixed(2)}%"></i>${wh(o.wa, max)}</span><b>${av}</b></div><div class="mtc-r"><span class="bt"><i class="b" style="width:${Math.max(b / max * 100, 0.6).toFixed(2)}%"></i>${wh(o.wb, max)}</span><b>${bv}</b></div></div><div class="mtc-d">${d}</div></div>`;
  const fig = (h, alt, inner, foot) => `<figure class="mtc" role="img" aria-label="${esc(alt)}"><h3>${h}</h3>${leg}${inner}<figcaption>${foot}</figcaption></figure>`;
  return { dc, f, sg, row, fig };
}
function mtCharts(L) {
  const C = CASOMT[L.code].charts; const { dc, f, row, fig } = gc(L, C);
  const dd = (x) => `${f(x.D)} ${C.unit}<small>${C.boots}: ${x.Db.map((v) => (v == null ? "–" : f(v))).join("/")}</small>`;
  const alt1 = `${C.h1}. ` + MCH.map((x) => `${C.chains[x.k]}: ${f(x.A)} ${C.unit} / ${f(x.B)} ${C.unit}, ${C.diff} ${f(x.D)} ${C.unit} (${C.boots}: ${x.Db.map((v) => (v == null ? '–' : f(v))).join(', ')})`).join('; ') + '.';
  const ch1 = fig(C.h1, alt1, MCH.map((x) => row(C.chains[x.k], x.A, x.B, dd(x), 2200, `${f(x.A)} ${C.unit}`, `${f(x.B)} ${C.unit}`, { hl: x.k === 'd0', wa: [x.Amin, x.Amax], wb: [x.Bmin, x.Bmax] })).join(''), C.f1);
  const cs = COSTM.filter((x) => x.k !== 'd0');
  const alt2 = `${C.h2}. ` + cs.map((x) => `${C.chains[x.k]}: ${f(x.a, 2)} / ${f(x.b, 2)} ${C.unit} (+${f(x.d, 2)} ${C.unit})`).join('; ') + '.';
  const ch2 = fig(C.h2, alt2, cs.map((x) => row(C.chains[x.k], x.a, x.b, `+${f(x.d, 2)} ${C.unit}`, 50, `${f(x.a, 2)} ${C.unit}`, `${f(x.b, 2)} ${C.unit}`)).join(''), C.f2);
  const lb = (s) => `${C.boot} ${s[0]} · ${C.p} ${s[1]}`;
  const alt3 = `${C.h3}. ` + LATEM.map((x) => `${lb(x[0])}: 48 kHz ${f(x[1])}, 96 kHz ${f(x[2])} ${C.late}`).join('; ') + '.';
  const ch3 = fig(C.h3, alt3, LATEM.map((x) => row(lb(x[0]), x[1], x[2], `${f(x[2] / 2400, 2)}%`, 4400, `${f(x[1])} ${C.late}`, `${f(x[2])} ${C.late}`)).join(''), C.f3);
  return { CH1: ch1, CH2: ch2, CH3: ch3 };
}
function serCharts(L) {
  const C = CASOSER[L.code].charts; const { dc, f, row, fig } = gc(L, C);
  const lb = (r) => (r.src[0] === 'E' ? `${C.pkg45} · ${C.p} ${r.src[1]}` : `${C.boot} ${r.src[0]} · ${C.p} ${r.src[1]}`);
  const alt1 = `${C.h1}. ` + SER.map((r) => `${lb(r)}: 48 kHz ${f(r.p50_48)}, 96 kHz ${f(r.p50_96)} ${C.unit}`).join('; ') + '.';
  const ch1 = fig(C.h1, alt1, SER.map((r) => row(lb(r), r.p50_48, r.p50_96, '', 2200, `${f(r.p50_48)} ${C.unit}`, `${f(r.p50_96)} ${C.unit}`)).join(''), C.f1);
  const m = (k) => SER.reduce((s, r) => s + r[k], 0) / SER.length;
  const cm = [...SCM.map((x) => [C.chains[x.k], x.a, x.b]), [C.p999, m('c999_48'), m('c999_96')]];
  const alt2 = `${C.h2}. ` + cm.map((x) => `${x[0]}: 48 kHz ${f(x[1], 2)}, 96 kHz ${f(x[2], 2)} ${C.unit} (${f(x[2] / 125 * 100, 0)}% ${C.budget})`).join('; ') + '.';
  const ch2 = fig(C.h2, alt2, cm.map((x) => row(x[0], x[1], x[2], `${f(x[2] / 125 * 100, 0)}%`, 130, `${f(x[1], 2)} ${C.unit}`, `${f(x[2], 2)} ${C.unit}`)).join(''), C.f2);
  const alt3 = `${C.h3}. ` + SER.map((r) => `${lb(r)}: 48 kHz ${f(r.t48)}, 96 kHz ${f(r.t96)} ${C.late}`).join('; ') + '.';
  const ch3 = fig(C.h3, alt3, SER.map((r) => row(lb(r), r.t48, r.t96, `${f(r.t96 / 2400, 2)}%`, 4400, `${f(r.t48)} ${C.late}`, `${f(r.t96)} ${C.late}`)).join(''), C.f3);
  return { CH1: ch1, CH2: ch2, CH3: ch3 };
}
function taxaCharts(L) {
  const C = CASOTX[L.code].charts; const { f, row, fig } = gc(L, C); const { CH2, CH3 } = mtCharts(L);
  const lbl = (s) => `${C.boot} ${s[0]} · ${C.p} ${s[1]}`;
  const alt2 = `${C.h2}. ` + D0.map((x) => `${lbl(x[0])}: 48 kHz ${f(x[1])}, 96 kHz ${f(x[2])} ${C.unit} (${f(x[1] - x[2])} ${C.unit})`).join('; ') + '.';
  const ch2 = fig(C.h2, alt2, D0.map((x) => row(lbl(x[0]), x[1], x[2], `${f(x[1] - x[2])} ${C.unit}`, 2200, `${f(x[1])} ${C.unit}`, `${f(x[2])} ${C.unit}`)).join(''), C.f2);
  const cols = ['#3ec7d9', '#8b97ab', '#f0b429'];
  const leg3 = `<div class="mtc-leg">${['A', 'B', 'C'].map((b, i) => `<span><i style="background:${cols[i]}"></i>${C.boot} ${b}</span>`).join('')}</div>`;
  const mw = L.code === 'pt' ? 'média' : 'mean';
  const row3 = (x) => `<div class="mtc-g${x.k === 'd0' ? ' hl' : ''}"><div class="mtc-l">${C.chains[x.k]}</div><div class="mtc-bars">${x.Db.map((v, i) => `<div class="mtc-r"><span class="bt"><i style="width:${Math.max((v == null ? 0 : Math.max(v, 0)) / 360 * 100, 0.6).toFixed(2)}%;background:${cols[i]}"></i></span><b>${v == null ? '–' : f(v).replace('-', '−')} ${C.unit}</b></div>`).join('')}</div><div class="mtc-d">${f(x.D)} ${C.unit}<small>${mw}</small></div></div>`;
  const alt1 = `${C.h1}. ` + MCH.map((x) => `${C.chains[x.k]}: ${x.Db.map((v) => (v == null ? '–' : f(v))).join(' / ')} ${C.unit}, ${mw} ${f(x.D)}`).join('; ') + '.';
  const ch1 = `<figure class="mtc" role="img" aria-label="${esc(alt1)}"><h3>${C.h1}</h3>${leg3}${MCH.map(row3).join('')}<figcaption>${C.f1}</figcaption></figure>`;
  return { CH1: ch1, CH2: ch2, CH3 };
}
function casoTaxaPage(L) {
  const C = CASOTX[L.code]; const from = full(L, 'caso-taxa/');
  const CH = taxaCharts(L);
  const fix = (h) => h.replace('@/caso-multitaxa/', rel(from, full(L, 'caso-multitaxa/'))).replace('@/caso-serie/', rel(from, full(L, 'caso-serie/')));
  const secs = C.sections.map((x) => exp(x.h, fix(x.html.replace(/\{\{(CH[123])\}\}/g, (_, k) => CH[k])), !!x.open)).join('\n');
  const HT = histHtml('taxa', L.code);
  const body = `<section class="trailtop"><p class="ey">${C.ey}</p><h1>${C.title}</h1><p class="lead">${C.lead}</p><p class="note">${HT.upd}</p></section>
<section class="expl" id="agora">
${secs}
${exp(HT.h, HT.html)}
<p class="note"><a href="${rel(from, full(L, 'casos/'))}">${casosIdx[L.code].title}</a> · <a href="${rel(from, full(L, 'caso-multitaxa/'))}">${CASOMT[L.code].cta}</a> · <a href="${rel(from, full(L, 'caso-serie/'))}">${CASOSER[L.code].cta}</a> · <a href="${rel(from, full(L, 'caso-quantum/'))}">${CASO[L.code].ey}: PreSonus Quantum ES 2</a></p>
</section>`;
  emit(L, 'caso-taxa/', { title: C.title, desc: C.desc, body });
}
function casoSerPage(L) {
  const C = CASOSER[L.code]; const from = full(L, 'caso-serie/');
  const CH = serCharts(L);
  const secs = C.sections.map((x) => exp(x.h, x.html.replace(/\{\{(CH[123])\}\}/g, (_, k) => CH[k]).replace('@/caso-multitaxa/', rel(from, full(L, 'caso-multitaxa/'))), !!x.open)).join('\n');
  const HS = histHtml('serie', L.code);
  const body = `<section class="trailtop"><p class="ey">${C.ey}</p><h1>${C.title}</h1><p class="lead">${C.lead}</p><p class="note">${HS.upd}</p></section>
<section class="expl" id="agora">
${secs}
${exp(HS.h, HS.html)}
<p class="note"><a href="${rel(from, full(L, 'casos/'))}">${casosIdx[L.code].title}</a> · <a href="${rel(from, full(L, 'caso-taxa/'))}">${CASOTX[L.code].cta}</a> · <a href="${rel(from, full(L, 'caso-multitaxa/'))}">${CASOMT[L.code].cta}</a> · <a href="${rel(from, full(L, 'caso-quantum/'))}">${CASO[L.code].ey}: PreSonus Quantum ES 2</a></p>
</section>`;
  emit(L, 'caso-serie/', { title: C.title, desc: C.desc, body });
}
function casosIndexPage(L) {
  const C = casosIdx[L.code]; const from = full(L, 'casos/');
  const link = { quantum: 'caso-quantum/', taxa: 'caso-taxa/', serie: 'caso-serie/', multitaxa: 'caso-multitaxa/' };
  const title = { quantum: CASO[L.code].title, taxa: CASOTX[L.code].title, serie: CASOSER[L.code].title, multitaxa: CASOMT[L.code].title };
  const cards = C.items.map((x) => `<a class="case" href="${rel(from, full(L, link[x.k]))}"><span class="ey">${C.upd} ${HIST[x.k][L.code][0][0]}</span><h3>${title[x.k]}</h3><b>${x.n}</b><p>${x.t}</p><span class="go">${C.go} →</span></a>`).join('');
  const body = `<section class="trailtop"><h1>${C.title}</h1><p class="lead">${C.lead}</p></section>
<section class="hs"><div class="cases one">${cards}</div></section>`;
  emit(L, 'casos/', { title: C.title, desc: C.desc, body });
}
function casoMtPage(L) {
  const C = CASOMT[L.code]; const from = full(L, 'caso-multitaxa/');
  const CH = mtCharts(L);
  const secs = C.sections.map((x) => exp(x.h, x.html.replace(/\{\{(CH[123])\}\}/g, (_, k) => CH[k]).replace('@/caso-taxa/', rel(from, full(L, 'caso-taxa/'))), !!x.open)).join('\n');
  const HM = histHtml('multitaxa', L.code);
  const body = `<section class="trailtop"><p class="ey">${C.ey}</p><h1>${C.title}</h1><p class="lead">${C.lead}</p><p class="note">${HM.upd}</p></section>
<section class="expl" id="agora">
${secs}
${exp(HM.h, HM.html)}
<p class="note"><a href="${rel(from, full(L, 'casos/'))}">${casosIdx[L.code].title}</a> · <a href="${rel(from, full(L, 'caso-taxa/'))}">${CASOTX[L.code].cta}</a> · <a href="${rel(from, full(L, 'caso-serie/'))}">${CASOSER[L.code].cta}</a> · <a href="${rel(from, full(L, 'caso-quantum/'))}">${CASO[L.code].ey}: PreSonus Quantum ES 2</a></p>
</section>`;
  emit(L, 'caso-multitaxa/', { title: C.title, desc: C.desc, body });
}

const pages = []; // [idioma, caminho, html]
const PT_ONLY = new Set(); // paginas so em portugues (Academy): sem hreflang/EN no sitemap
const emit = (L, path, o) => { if (o.ptOnly) PT_ONLY.add(path); pages.push([L, path, shell(L, path, o)]); };

for (const L of [pt, en]) {
  const t = T[L.code];
  // Home: o heroi ja e a grade de portas.
  {
    const from = full(L, '');
    const body = `<section class="top">
  <h1>${L.hero.l1} <em>${L.hero.l2}</em></h1>
  <p class="lead">${L.hero.sub}</p>
</section>
<section class="ports">${L.panels.filter((p) => !p.frozen).map((p) => port(L, from, p)).join('')}</section>
${homeSections(L, from)}`;
    emit(L, '', { title: L.ui.titleHome, desc: L.ui.descHome, body });
  }
  // Indice das trilhas
  {
    const from = full(L, 'trilhas/');
    const body = `<section class="trailtop"><h1>${t.all}</h1><p class="lead">${t.allLead}</p></section>
<section class="ports">${L.panels.map((p) => port(L, from, p)).join('')}</section>`;
    emit(L, 'trilhas/', { title: t.trailsTitle, desc: L.ui.descHome, body });
  }
  // Trilhas
  for (const slug of ORDER) {
    const tr = L.trails[slug];
    const from = full(L, slug + '/');
    const fxx = (s) => fx(s, L, from);
    const proof = `<div class="stats">${tr.proof.map((x) => `<div><b>${esc(x.n)}</b><span>${fxx(x.t)}</span></div>`).join('')}</div>`;
    const secs = tr.sections.map((s, i) => `<section${s.id ? ` id="${s.id}"` : i === 0 ? ' id="inicio"' : ''}><h2 class="verb">${s.h}</h2>${fxx(s.html)}</section>`).join('\n');
    const cs = CASO[L.code];
    const caseSec = ['musico', 'integrador', 'plugins'].includes(slug) ? `<section><h2 class="verb">${cs.ey}</h2><p><a href="${rel(from, full(L, 'caso-quantum/'))}">${cs.title}</a></p></section>` : '';
    const falta = `<section><h2 class="verb">${t.falta}</h2><ul class="list">${tr.falta.map((f) => `<li>${fxx(f)}</li>`).join('')}</ul></section>`;
    const fin = `<section class="final"><h2>${tr.final.h}</h2><p>${tr.final.p}</p><a class="btn" href="${tr.final.href}">${tr.final.label}</a></section>`;
    const others = L.panels.filter((p) => p.slug !== slug && !p.frozen).map((p) => port(L, from, p)).join('');
    const me = L.panels.find((p) => p.slug === slug);
    const first = tr.sections.find((x) => x.id) || { id: 'inicio' };
    const main = `<p class="cta"><a class="btn" href="${first ? '#' + first.id : tr.final.href}">${me.cta}</a></p>`;
    const strip = `<nav class="strip">${L.panels.filter((p) => p.slug !== slug && !p.frozen).map((p) => `<a href="${rel(from, full(L, p.slug + '/'))}">${p.cta}</a>`).join('')}</nav>`;
    const body = `${strip}
<section class="trailtop"><p class="ey">${me.ey}</p><h1>${tr.title}</h1><p class="lead">${tr.promise}</p>${main}${proof}</section>
${secs}
${caseSec}
${falta}
${fin}
<section class="also"><h2 class="verb">${L.ui.also}</h2><div class="ports">${others}</div></section>`;
    emit(L, slug + '/', { title: tr.title, desc: tr.promise, body });
  }
  casoPage(L);
  casoMtPage(L);
  casoSerPage(L);
  casoTaxaPage(L);
  casosIndexPage(L);
  // Paginas de apoio
  for (const k of ['latencia', 'zero', 'aberto', 'docs', 'beyond-audio']) {
    const pg = L.pages[k];
    const from = full(L, k + '/');
    const body = `<section class="trailtop"><h1>${pg.title}</h1></section>\n${fx(pg.html, L, from)}`;
    emit(L, k + '/', { title: pg.title, desc: pg.desc, body });
  }
}


// ---- Inscenity Academy (so PT): artigos vem de academy/.../BTS-Axx/article.md; diagramas = SVG estatico ----------------------
// RELEASED = todo BTS-Axx commitado em academy/ (regra do usuario 2026-12-08: tudo que for produzido deve ser publicado).
// A data e a de 1a publicacao no site; novos artigos entram sozinhos, com a data de hoje no registro (ajuste aqui ao publicar).
// Links para artigo nao liberado ficam so como texto. Para liberar um artigo: acrescente o ID aqui e registre nas fichas.
{
  // Registro real de publicacao (website/academy-publicacoes.json): primeira data e data de cada versao. No build de PROD, uma versao
  // ainda nao registrada recebe a data de hoje e o arquivo e atualizado (commitar junto). Nada de data fixa no codigo.
  const REG_FILE = join(ROOT, 'website', 'academy-publicacoes.json');
  const REG = JSON.parse(readFileSync(REG_FILE, 'utf8'));
  const hoje = new Date().toISOString().slice(0, 10);
  // Temporadas: cada uma vem de academy/behind-the-sound/<dir>/<ID>/article.md e vira /academy/behind-the-sound/temporada-N/.
  const ACADBASE = 'academy/behind-the-sound/';
  const SEASONS = [
    { n: 0, dir: 'season-00', idRe: /^BTS-A\d\d$/, title: 'Temporada 0: antes do digital, o mundo do músico analógico', desc: 'Behind the Sound, Temporada 0: artigos da Inscenity Academy sobre o caminho do sinal no rig analógico, do instrumento ao alto-falante.', h1: 'Temporada 0: antes do digital', lead: 'O mundo do músico analógico: do instrumento ao alto-falante, sem pressupor conhecimentos digitais. Doze artigos, em ordem de leitura.' },
    { n: 1, dir: 'season-01', idRe: /^BTS-(00[1-9]|010)$/, title: 'Temporada 1: do analógico ao digital', desc: 'Behind the Sound, Temporada 1: artigos da Inscenity Academy sobre o caminho do sinal numa gravação digital, da interface ao computador e de volta aos fones.', h1: 'Temporada 1: do analógico ao digital', lead: 'O sinal entra numa gravação: vira amostras, atravessa o computador e volta aos fones. Dez artigos, em ordem de leitura.' },
    { n: 2, dir: 'season-02', idRe: /^BTS-01[1-9]$/, title: 'Temporada 2: como o áudio viaja', desc: 'Behind the Sound, Temporada 2: artigos da Inscenity Academy sobre como as amostras de áudio atravessam cabos e redes até o computador e o palco.', h1: 'Temporada 2: como o áudio viaja', lead: 'As amostras precisam atravessar uma ligação e estar disponíveis quando serão usadas: USB, redes e outros transportes. Nove artigos, em ordem de leitura.' },
    { n: 3, dir: 'season-03', idRe: /^BTS-0(2\d|3[01])$/, title: 'Temporada 3: a ciência da latência', desc: 'Behind the Sound, Temporada 3: artigos da Inscenity Academy sobre de onde vem a espera no áudio digital, como ela é medida e por que varia.', h1: 'Temporada 3: a ciência da latência', lead: 'De onde vem a espera, como ela é medida, por que varia e o que muda para quem está tocando. Doze artigos, em ordem de leitura.' },
    { n: 4, dir: 'season-04', idRe: /^BTS-0(3[2-9]|40)$/, title: 'Temporada 4: o computador como processador de áudio', desc: 'Behind the Sound, Temporada 4: artigos da Inscenity Academy sobre como o computador processa o áudio, onde surgem esperas e o que muda ao dividir tarefas.', h1: 'Temporada 4: o computador como processador de áudio', lead: 'Aplicar efeitos, guardar o que será usado depois e devolver o próximo trecho antes que a saída fique sem som. Nove artigos, em ordem de leitura.' },
    { n: 5, dir: 'season-05', idRe: /^BTS-0(4[1-9]|5[0-4])$/, title: 'Temporada 5: o mundo dos plugins', desc: 'Behind the Sound, Temporada 5: artigos da Inscenity Academy sobre como funcionam os plugins de áudio e o processamento de sinais por trás de cada efeito.', h1: 'Temporada 5: o mundo dos plugins', lead: 'Cada efeito organiza o áudio de uma maneira: delay, compressor, IR e o que há por trás de gestos conhecidos. Catorze artigos, em ordem de leitura.' },
    { n: 6, dir: 'season-06', idRe: /^BTS-0(5[5-9]|6[0-4])$/, title: 'Temporada 6: laboratório de áudio', desc: 'Behind the Sound, Temporada 6: artigos da Inscenity Academy sobre como testar, medir e interpretar o que acontece num sistema de áudio.', h1: 'Temporada 6: laboratório de áudio', lead: 'Qual caminho foi observado, o que mudou e o que o número realmente mede. Dez artigos, em ordem de leitura.' },
  ];
  const L = pt;
  const OWNER = {}; // id -> temporada
  for (const S of SEASONS) {
    S.base = join(ROOT, 'academy', 'behind-the-sound', S.dir);
    S.ACAD = `${ACADBASE}temporada-${S.n}/`;
    S.ids = readdirSync(S.base).filter((n) => S.idRe.test(n)).sort();
    for (const id of S.ids) OWNER[id] = S;
  }
  const route = (id) => OWNER[id].ACAD + id.toLowerCase() + '/';
  const live = (id) => id in OWNER;
  let REG_DIRTY = false;
  const arts = SEASONS.flatMap((S) => S.ids.map((id) => {
    const ficha = readFileSync(join(S.base, id, 'publication.md'), 'utf8');
    const versao = (ficha.match(/\| Versão entregue \| ([\d.]+) \|/) || [])[1];
    if (!versao) throw new Error(`academy: ${id} sem versao na ficha`);
    const r = (REG[id] ??= { primeira: hoje, versoes: {} });
    if (!r.versoes[versao]) { if (ENV === 'prod') { r.versoes[versao] = hoje; REG_DIRTY = true; } }
    const dataV = r.versoes[versao] || hoje;
    return { id, S, versao, dataV, primeira: r.primeira, dir: join(S.base, id) };
  }));
  if (REG_DIRTY) writeFileSync(REG_FILE, JSON.stringify(REG, null, 2) + '\n');
  // titulo de cada artigo (1a linha "# ..."): links entre artigos mostram o titulo, nunca o codigo interno
  const TITLE = {};
  for (const A of arts) TITLE[A.id] = readFileSync(join(A.dir, 'article.md'), 'utf8').match(/^# (.+)$/m)[1].trim();
  const titleOf = (u) => TITLE[(u.match(/(BTS-[A\d]+\d)\/article\.md/) || [])[1]] || null;
  const seasonNav =(from) => `<p class="meta">${SEASONS.map((S) => `<a href="${rel(from, full(L, S.ACAD))}">Temporada ${S.n}</a>`).join(' · ')}</p>`;
  for (const A of arts) {
    const from = full(L, route(A.id));
    const resolve = (u) => {
      let m;
      if (u === '../README.md' || /CATALOG\.md$/.test(u)) return rel(from, full(L, A.S.ACAD));
      if ((m = u.match(/^\.\.\/\.\.\/season-0(\d)\/README\.md$/))) return rel(from, full(L, `${ACADBASE}temporada-${m[1]}/`));
      if ((m = u.match(/^\.\.\/(?:\.\.\/season-0\d\/)?(BTS-(?:A\d\d|\d{3}))\/article\.md(?:#(.+))?$/))) return live(m[1]) ? rel(from, full(L, route(m[1]))) + (m[2] ? '#' + m[2] : '') : null;
      throw new Error(`academy: ${A.id}: link relativo sem destino no site: ${u}`);
    };
    const a = articleToHtml(join(A.dir, 'article.md'), resolve, titleOf);
    Object.assign(A, a);
    const meta = `<p class="meta"><a href="${rel(from, full(L, A.S.ACAD))}">Inscenity Academy · Behind the Sound · Temporada ${A.S.n}</a></p>`;
    emit(L, route(A.id), { title: a.title, desc: a.lead, ptOnly: true, body: `<section class="trailtop"><h1>${esc(a.title)}</h1>${meta}<p class="lead">${esc(a.lead)}</p></section>\n<article class="acad">\n${a.html}</article>` });
    // checagem: diagramas, referencias e citacoes
    const html = pages.find(([, p]) => p === route(A.id))[2];
    if ((html.match(/<svg class="diagram"/g) || []).length !== a.nfig) throw new Error(`academy: ${A.id} faltam diagramas`);
    const refs = (a.html.match(/id="r\d+"/g) || []).length;
    if (!refs) throw new Error(`academy: ${A.id} sem referencias`);
    for (const [, r] of html.matchAll(/href="#(r\d+)"/g)) if (!html.includes(`id="${r}"`)) throw new Error(`academy: ${A.id} citacao #${r} sem destino`);
    if (/<!--|mermaid|publication\.md|Metadados|href="[^"]*\.md/.test(html)) throw new Error(`academy: ${A.id} metadado interno ou link .md vazou`);
  }
  // ancoras entre artigos: o destino precisa existir no artigo de destino
  for (const [, p, html] of pages.map((x) => [x[0], x[1], x[2]])) {
    if (!p.startsWith(ACADBASE)) continue;
    for (const [, alvo, anc] of html.matchAll(/href="(?:\.\.\/)+academy\/behind-the-sound\/(temporada-\d\/bts-[a\d]+)\/#([^"]+)"/g)) {
      const dest = pages.find(([, q]) => q === ACADBASE + alvo + '/');
      if (!dest || !dest[2].includes(`id="${anc}"`)) throw new Error(`academy: ${p} aponta para ${alvo}#${anc}, que nao existe`);
    }
  }
  // indices das temporadas
  for (const S of SEASONS) {
    const linhas = arts.filter((A) => A.S === S).map((A) => `<li><a href="${rel(full(L, S.ACAD), full(L, route(A.id)))}">${esc(A.title)}</a><span>${esc(A.lead)}</span></li>`).join('\n');
    emit(L, S.ACAD, { title: S.title, desc: S.desc, ptOnly: true, body: `<section class="trailtop"><p class="ey">Inscenity Academy · Behind the Sound</p><h1>${S.h1}</h1><p class="lead">${S.lead}</p>${seasonNav(full(L, S.ACAD))}</section>
<section><ol class="acad-list">
${linhas}
</ol></section>` });
  }
}

// ---- checagem: os numeros de destaque do HTML tem de bater com docs/resultados_quantum.json (falha o build) -----------
{
  const bad = (m) => { throw new Error(`site-check: ${m}`); };
  const page = (c, p) => (pages.find(([L, q]) => L.code === c && q === p) || bad(`pagina ${c}:${p} ausente`))[2];
  for (const c of ['pt', 'en']) {
    const bm = `${qms(BEST.direto.p50, c)} ms`;
    if (!page(c, '').includes(`<b>${bm}</b>`)) bad(`${c} home sem o numero de destaque ${bm}`);
    if (!page(c, 'caso-quantum/').includes(`<h1>`) || !/<h1>[^<]*/.test(page(c, 'caso-quantum/')) || !page(c, 'caso-quantum/').match(/<h1>[^<]*/)[0].includes(bm)) bad(`${c} titulo do caso sem ${bm}`);
    for (const k of ['latencia/', 'musico/']) if (!page(c, k).includes(`<b>${bm}</b>`)) bad(`${c} ${k} sem o numero de destaque ${bm}`);
    // cada valor valido de guarda 125 e 0 aparece na pagina do caso
    for (const R of RATES) for (const r of [R.g125, R.g0].filter(Boolean)) if (!page(c, 'caso-quantum/').includes(`>${r.direto.p50} / `)) bad(`${c} caso sem o direto p50 ${r.direto.p50} (${R.r} kHz, guarda ${r.guarda_us})`);
  }
  // texto corrido do caso: decomposicao vinda do JSON, secoes expansiveis (so visao geral e resultado abertas), sem hipotese de "parte fixa"
  for (const c of ['pt', 'en']) {
    const h = page(c, 'caso-quantum/'); const T = tokens(c);
    for (const k of ['@DEC_ESCRITA@', '@DEC_TOTAL@']) if (!h.includes(T[k])) bad(`${c} caso sem a decomposicao ${T[k]}`);
    const det = h.match(/<details/g) || []; const sum = h.match(/<summary>/g) || []; const op = h.match(/<details class="exp" open>/g) || [];
    if (det.length < 8 || det.length !== sum.length) bad(`${c} caso: secoes expansiveis incompletas (${det.length} details, ${sum.length} summary)`);
    if (op.length !== 2) bad(`${c} caso: devem abrir por padrao so 2 secoes, ha ${op.length}`);
    if (/parte fixa|fixed part|sample part|parte em amostras/i.test(h)) bad(`${c} caso traz a divisao parte fixa/amostras (estimativa)`);
  }
  // nenhum numero antigo de destaque pode sobrar
  const velho = /1[,.]5 a 2 ms|1[.]5 to 2 ms|1[,.]514/;
  for (const [L, p, html] of pages) {
    const txt = html.replace(/<[^>]+>/g, ' ');
    const m = txt.match(velho); if (m) bad(`${L.code}:${p} ainda traz o numero antigo "${m[0]}"`);
    const t = txt.match(/@[A-Z0-9_]+@/); if (t) bad(`${L.code}:${p} token sem resolver ${t[0]}`);
  }
  // o destaque e o menor entre os validos
  if (BEST.direto.p50 !== Math.min(...ALL_P50)) bad('o destaque nao e o menor direto p50 valido');
  console.log(`site-check: destaque ${BEST.direto.p50} us (${BEST.taxa_hz / 1000} kHz, guarda ${BEST.guarda_us}, ${BEST.status}, pacote ${BEST.pacote}); ${VALIDOS.length} registros validos`);
}

// ---- grava ------------------------------------------------------------------------------------
mkdirSync(OUT, { recursive: true });
// Limpa o conteudo sem apagar a pasta (um servidor de previa pode estar com ela aberta).
for (const n of readdirSync(OUT)) rmSync(join(OUT, n), { recursive: true, force: true });
for (const [L, path, html] of pages) {
  const f = join(OUT, full(L, path), 'index.html');
  mkdirSync(dirname(f), { recursive: true });
  // Acessibilidade: sem saltos de nivel de titulo (h1 -> h3): o nivel semantico vai em aria-level, o visual nao muda.
  let ult = 0, off = 0, from = 0;
  const html2 = html.replace(/<h([1-6])(\s[^>]*)?>/g, (m, n, at = '') => {
    const lv = Number(n);
    if (off && lv < from) off = 0;
    if (!off && ult && lv > ult + 1) { off = lv - (ult + 1); from = lv; }
    const eff = off ? lv - off : lv;
    ult = eff;
    return off && !/aria-level/.test(at) ? `<h${n}${at} aria-level="${eff}">` : m;
  });
  writeFileSync(f, html2);
}
copyFileSync(join(SRC, 'style.css'), join(OUT, 'style.css'));
copyFileSync(join(SRC, 'favicon.svg'), join(OUT, 'favicon.svg'));
copyFileSync(join(SRC, 'favicon.ico'), join(OUT, 'favicon.ico'));
copyFileSync(join(SRC, 'site.webmanifest'), join(OUT, 'site.webmanifest'));
mkdirSync(join(OUT, 'img'), { recursive: true });
for (const n of readdirSync(join(SRC, 'img'))) copyFileSync(join(SRC, 'img', n), join(OUT, 'img', n));
mkdirSync(join(OUT, 'fonts'), { recursive: true });
for (const n of readdirSync(join(SRC, 'fonts'))) copyFileSync(join(SRC, 'fonts', n), join(OUT, 'fonts', n));
const cache = '/*.css\n  Cache-Control: public, max-age=0, must-revalidate\n/*.html\n  Cache-Control: public, max-age=0, must-revalidate\n/fonts/*\n  Cache-Control: public, max-age=31536000, immutable\n/img/*\n  Cache-Control: public, max-age=86400\n';
if (ENV === 'dev') {
  writeFileSync(join(OUT, '_headers'), `/*\n  X-Robots-Tag: noindex, nofollow\n${cache}`);
  writeFileSync(join(OUT, 'robots.txt'), 'User-agent: *\nDisallow: /\n');
} else {
  writeFileSync(join(OUT, '_headers'), cache);
  const urls = pages.map(([L, p]) => `${ORIGIN}/${full(L, p)}`);
  const alt = (p) => ['pt', 'en'].map((c) => `<xhtml:link rel="alternate" hreflang="${c === 'pt' ? 'pt-BR' : 'en'}" href="${ORIGIN}/${full(LANGS[c], p)}"/>`).join('');
  writeFileSync(join(OUT, 'sitemap.xml'), `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n${pages.map(([L, p]) => `<url><loc>${ORIGIN}/${full(L, p)}</loc>${PT_ONLY.has(p) ? '' : alt(p)}</url>`).join('\n')}\n</urlset>\n`);
  writeFileSync(join(OUT, 'robots.txt'), `User-agent: *\nAllow: /\nSitemap: ${ORIGIN}/sitemap.xml\n`);
  void urls;
}
console.log(`site-${ENV}: ${pages.length} paginas em ${OUT}`);
