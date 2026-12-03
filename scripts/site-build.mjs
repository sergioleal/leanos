// Gera o site leanos.dev (v2): PT na raiz, EN em /en/. Fonte: sitesrc/ + scripts/site-i18n/{pt,en}.mjs.
// Uso:  SITE_ENV=dev node scripts/site-build.mjs   (padrao: dev; saida em out/site-dev/)
//       SITE_ENV=prod node scripts/site-build.mjs  (saida em out/site-prod/; publicar so com ok explicito)
// A pasta site/ e a producao antiga (congelada); este gerador nao a toca. Veja docs/SITE.md.
import { mkdirSync, writeFileSync, readFileSync, copyFileSync, rmSync, readdirSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import pt from './site-i18n/pt.mjs';
import en from './site-i18n/en.mjs';
import casoPt from './site-i18n/caso-pt.mjs';
import casoEn from './site-i18n/caso-en.mjs';

const ENV = process.env.SITE_ENV === 'prod' ? 'prod' : 'dev';
const ROOT = fileURLToPath(new URL('../', import.meta.url));
const OUT = join(ROOT, 'out', `site-${ENV}`);
const SRC = join(ROOT, 'sitesrc');
const GH = 'https://github.com/sergioleal/leanos';
const ORIGIN = 'https://leanos.dev';
const V = createHash('md5').update(readFileSync(join(SRC, 'style.css'))).digest('hex').slice(0, 8);
const LANGS = { pt, en };
const ORDER = ['musico', 'plugins', 'maker', 'integrador', 'estudante', 'privacidade', 'rust'];

// Textos fixos do gerador, por idioma.
const T = {
  pt: { falta: 'O que ainda falta', all: 'Todas as trilhas', allLead: 'Escolha o que você quer fazer.', measure: 'Medições', trailsTitle: 'Todas as trilhas' },
  en: { falta: 'Not done yet', all: 'All tracks', allLead: 'Pick what you want to do.', measure: 'Measurements', trailsTitle: 'All tracks' },
};

const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const prefix = (L) => (L.code === 'pt' ? '' : 'en/');
// Caminho da pagina no site, ex.: 'musico/' ou 'en/musico/'. '' = home PT.
const ALIAS = { pt: { 'caso-quantum/': 'estudo-de-caso/quantum/' }, en: { 'caso-quantum/': 'case-study/quantum/' } };
const CASO = { pt: casoPt, en: casoEn };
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
  .replace(/href="@\/([^"]*)"/g, (_, p) => `href="${rel(from, full(L, p))}"`);

function head(L, from, { title, desc, path }) {
  const r = (u) => rel(from, u);
  const alt = (l) => `${ORIGIN}/${full(LANGS[l], path)}`;
  return `<!doctype html>
<html lang="${L.lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(title)} — LeanOS</title>
<meta name="description" content="${esc(desc)}">
${ENV === 'dev' ? '<meta name="robots" content="noindex, nofollow">\n' : ''}<link rel="alternate" hreflang="pt-BR" href="${alt('pt')}">
<link rel="alternate" hreflang="en" href="${alt('en')}">
<link rel="alternate" hreflang="x-default" href="${alt('pt')}">
<link rel="icon" href="${r('/favicon.svg')}" type="image/svg+xml">
<link rel="preconnect" href="https://fonts.googleapis.com"><link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Barlow:wght@500;700&family=Barlow+Condensed:wght@800;900&family=JetBrains+Mono:wght@500;700;800&display=swap">
<link rel="stylesheet" href="${r('/style.css')}?v=${V}">
</head>`;
}

function shell(L, path, { title, desc, body, bar = true }) {
  const from = full(L, path);
  const O = L.code === 'pt' ? en : pt;
  const r = (p) => rel(from, full(L, p));
  const otherHref = rel(from, full(O, path));
  const nav = `<a href="${r('musico/#monte')}">${L.ui.nav.rig}</a><a href="${r('plugins/#primeiro')}">${L.ui.nav.plugin}</a><a href="${r('latencia/')}">${L.ui.nav.measure}</a><a href="${r('docs/')}">${L.ui.nav.docs}</a><a class="btn small" href="${GH}">GitHub</a>
  <span class="lang"><span>${L.other === 'EN' ? 'PT' : 'EN'}</span><a href="${otherHref}" hreflang="${O.code}" data-lang="${O.code}">${L.other}</a></span>`;
  const hint = `<div class="langhint" id="langhint"><span>${L.ui.langhint}</span><a href="${otherHref}" data-lang="${O.code}">${L.ui.langhintGo}</a></div>`;
  const script = `<script>try{var o='${O.code}',c='${L.code}',h=document.getElementById('langhint');
document.querySelectorAll('[data-lang]').forEach(function(a){a.addEventListener('click',function(){try{localStorage.setItem('leanos-lang',a.getAttribute('data-lang'))}catch(e){}})});
var p=null;try{p=localStorage.getItem('leanos-lang')}catch(e){}
if(!p&&((navigator.language||'').toLowerCase().indexOf(o)===0)){h.style.display='block'}}catch(e){}</script>`;
  return `${head(L, from, { title, desc, path })}
<body>
${ENV === 'dev' ? `<div class="devbar">${L.ui.devbar}</div>` : ''}${hint}
<header class="nav"><div class="wrap nav-in">
  <a class="logo" href="${r('')}"><span class="dot"></span>LeanOS</a>
  <nav>${nav}</nav>
</div></header>
<main class="wrap page">
${body}
</main>
<footer><div class="wrap foot">
  <span>${L.ui.footer} <a href="${r('aberto/')}">${L.ui.license}</a></span>
  <span><a href="${GH}">github.com/sergioleal/leanos</a></span>
</div></footer>
${script}
</body>
</html>
`;
}

// Painel de uma trilha (usado na home, no indice e em "outras trilhas").
function port(L, from, p) {
  const href = rel(from, full(L, p.slug + '/'));
  return `<a class="port${p.kind === 'main' ? ' main' : ''}" href="${href}"><span class="ic">${p.ic}</span><span class="ey">${esc(p.ey)}</span><h3>${esc(p.hook)}</h3><p>${fx(esc(p.sub), L, from)}</p><span class="go">${esc(p.cta)} →</span></a>`;
}


const lk = (L, from, h) => h.startsWith('DOC:') ? `${GH}/blob/main/docs/${h.slice(4)}` : /^https?:/.test(h) ? h : fx(`href="${h}"`, L, from).slice(6, -1);
function homeSections(L, from) {
  const H = L.home; const f = (x) => fx(x, L, from);
  return `<section class="hs"><h2 class="verb">${H.numbers.h}</h2>
<div class="stats big">${H.numbers.items.map((x) => `<div><b>${esc(x.n)}</b><span>${f(x.t)}</span></div>`).join('')}</div>
<p class="note">${H.numbers.not}</p><p class="cta"><a class="btn" href="${rel(from, full(L, 'caso-quantum/'))}">${CASO[L.code].ey}: PreSonus Quantum ES 2</a></p></section>
<section class="hs"><h2 class="verb">${H.steps.h}</h2>
<ol class="steps-n">${H.steps.items.map((x) => `<li>${x}</li>`).join('')}</ol>
<p class="note">${H.steps.note}</p><p class="cta"><a class="btn" href="${lk(L, from, H.steps.href)}">${H.steps.cta}</a></p></section>
<section class="hs"><h2 class="verb">${H.inside.h}</h2>
<div class="grid">${H.inside.cards.map((c) => `<a class="card" href="${lk(L, from, c.href)}"><span class="ey">${c.ey}</span><h3>${c.h}</h3><p>${f(c.p)}</p></a>`).join('')}</div></section>
<section class="hs final"><h2>${H.open.h}</h2><p>${H.open.p}</p><a class="btn" href="${GH}">${H.open.cta}</a></section>
<section class="hs"><h2 class="verb">${H.next.h}</h2><ul class="list">${H.next.items.map((x) => `<li>${x}</li>`).join('')}</ul></section>`;
}


function barsHtml(L, spec, dec, max) {
  const fmt = (v) => v.toFixed(dec).replace('.', L.code === 'pt' ? ',' : '.') + ' ' + spec.unit;
  return `<div class="bars" role="img" aria-label="${esc(spec.alt)}">${spec.bars.map((b) => `<div class="bar${b.hl ? ' hl' : ''}"><span class="bl">${esc(b.label)}</span><span class="bt"><i style="width:${(b.v / max * 100).toFixed(1)}%"></i>${b.mark ? `<em style="left:${(b.mark / max * 100).toFixed(1)}%"></em>` : ''}</span><b>${fmt(b.v)}</b>${b.markText ? `<small>${esc(b.markText)}</small>` : ''}</div>`).join('')}</div>`;
}
function casoPage(L) {
  const C = CASO[L.code]; const from = full(L, 'caso-quantum/');
  const ctxT = C.ctx;
  const table = `<table><thead><tr>${ctxT.cols.map((c) => `<th>${c}</th>`).join('')}</tr></thead><tbody>${ctxT.rows.map((r) => (r.slice(2).every((c) => c === '') ? `<tr><td>${r[0]}</td><td colspan="6">${r[1]}</td></tr>` : `<tr>${r.map((c) => `<td>${c}</td>`).join('')}</tr>`)).join('')}</tbody></table>`;
  const secs = C.sections.map((x, i) => {
    let inner = x.html || '';
    if (x.steps) inner += barsHtml(L, C.steps, 3, 2.0);
    if (x.ctx) inner = `<p>${ctxT.intro}</p>${table}<p class="note">${ctxT.caption}</p><p>${ctxT.order}</p><h3>${ctxT.missing.h}</h3><ul class="list">${ctxT.missing.items.map((t) => `<li>${t}</li>`).join('')}</ul>`;
    const out = `<section class="hs"><h2 class="verb">${x.h}</h2>${inner}</section>`;
    // a trajetoria entra logo depois do problema
    return i === 0 ? out + `<section class="hs"><h2 class="verb">${C.traj.h}</h2>${barsHtml(L, C.traj, 2, 4.2)}<p class="note">${C.traj.note}</p></section>` : out;
  }).join('\n');
  const body = `<section class="trailtop"><p class="ey">${C.ey}</p><h1>${C.title}</h1><p class="lead">${C.lead}</p></section>
<section class="hs0"><h2 class="verb">${C.chart.h}</h2>${barsHtml(L, C.chart, 1, 6.5)}<p class="note">${C.chart.caption}</p></section>
${secs}`;
  emit(L, 'caso-quantum/', { title: C.title, desc: C.desc, body });
}

const pages = []; // [idioma, caminho, html]
const emit = (L, path, o) => pages.push([L, path, shell(L, path, o)]);

for (const L of [pt, en]) {
  const t = T[L.code];
  // Home: o heroi ja e a grade de portas.
  {
    const from = full(L, '');
    const body = `<section class="top">
  <h1>${L.hero.l1} <em>${L.hero.l2}</em></h1>
  <p class="lead">${L.hero.sub}</p>
</section>
<section class="ports">${L.panels.map((p) => port(L, from, p)).join('')}</section>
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
    const others = L.panels.filter((p) => p.slug !== slug).map((p) => port(L, from, p)).join('');
    const me = L.panels.find((p) => p.slug === slug);
    const first = tr.sections.find((x) => x.id) || { id: 'inicio' };
    const main = `<p class="cta"><a class="btn" href="${first ? '#' + first.id : tr.final.href}">${me.cta}</a></p>`;
    const strip = `<nav class="strip">${L.panels.filter((p) => p.slug !== slug).map((p) => `<a href="${rel(from, full(L, p.slug + '/'))}"><span>${p.ic}</span>${p.cta}</a>`).join('')}</nav>`;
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
  // Paginas de apoio
  for (const k of ['latencia', 'zero', 'aberto', 'docs']) {
    const pg = L.pages[k];
    const from = full(L, k + '/');
    const body = `<section class="trailtop"><h1>${pg.title}</h1></section>\n${fx(pg.html, L, from)}`;
    emit(L, k + '/', { title: pg.title, desc: pg.desc, body });
  }
}

// ---- grava ------------------------------------------------------------------------------------
mkdirSync(OUT, { recursive: true });
// Limpa o conteudo sem apagar a pasta (um servidor de previa pode estar com ela aberta).
for (const n of readdirSync(OUT)) rmSync(join(OUT, n), { recursive: true, force: true });
for (const [L, path, html] of pages) {
  const f = join(OUT, full(L, path), 'index.html');
  mkdirSync(dirname(f), { recursive: true });
  writeFileSync(f, html);
}
copyFileSync(join(SRC, 'style.css'), join(OUT, 'style.css'));
copyFileSync(join(SRC, 'favicon.svg'), join(OUT, 'favicon.svg'));
const cache = '/*.css\n  Cache-Control: public, max-age=0, must-revalidate\n/*.html\n  Cache-Control: public, max-age=0, must-revalidate\n';
if (ENV === 'dev') {
  writeFileSync(join(OUT, '_headers'), `/*\n  X-Robots-Tag: noindex, nofollow\n${cache}`);
  writeFileSync(join(OUT, 'robots.txt'), 'User-agent: *\nDisallow: /\n');
} else {
  writeFileSync(join(OUT, '_headers'), cache);
  const urls = pages.map(([L, p]) => `${ORIGIN}/${full(L, p)}`);
  const alt = (p) => ['pt', 'en'].map((c) => `<xhtml:link rel="alternate" hreflang="${c === 'pt' ? 'pt-BR' : 'en'}" href="${ORIGIN}/${full(LANGS[c], p)}"/>`).join('');
  writeFileSync(join(OUT, 'sitemap.xml'), `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n${pages.map(([L, p]) => `<url><loc>${ORIGIN}/${full(L, p)}</loc>${alt(p)}</url>`).join('\n')}\n</urlset>\n`);
  writeFileSync(join(OUT, 'robots.txt'), `User-agent: *\nAllow: /\nSitemap: ${ORIGIN}/sitemap.xml\n`);
  void urls;
}
console.log(`site-${ENV}: ${pages.length} paginas em ${OUT}`);
