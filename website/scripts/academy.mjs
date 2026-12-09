// Inscenity Academy no site: converte o article.md (fonte editorial, intocada) em HTML da identidade do site.
// Subconjunto de Markdown usado pelos artigos; diagramas Mermaid viram SVG estatico (mermaid-lite.mjs); equacoes sao
// codigo em linha (`Av = Vsaida / Ventrada`), preservadas como estao. Bloco desconhecido = erro (nada some em silencio).
import { readFileSync } from 'node:fs';
import { render } from './mermaid-lite.mjs';

const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

// slug de ancora no estilo do Markdown de origem (minusculas, espacos viram hifen, pontuacao some, acentos ficam)
export const slug = (t) => t.toLowerCase().replace(/[^\p{L}\p{N}\s-]/gu, '').trim().replace(/\s/g, '-');

// resolve(url) -> href do site, ou null (destino ainda nao publicado: fica so o texto).
function inline(s, resolve, ctx = {}) {
  const cod = [];
  let t = esc(s).replace(/`([^`]+)`/g, (_, c) => { cod.push(c); return `\u0000${cod.length - 1}\u0000`; });
  t = t.replace(/\[([^\]]+)\]\(([^)]+)\)/g, (_, txt, url) => {
    const u = url.replace(/&amp;/g, '&');
    if (/^https?:/.test(u)) return `<a href="${esc(u)}" rel="noopener">${txt}</a>`;
    if (u.startsWith('#')) {
      // citacao no corpo: nome curto e legivel da fonte em vez do marcador R1/R2 (a lista completa fica no fim)
      if (/^R\d+$/.test(txt) && ctx.refName?.[txt]) return `<a class="cite" href="${u}">${ctx.refName[txt]}</a>`;
      return `<a href="${u}">${txt}</a>`;
    }
    const h = resolve(u);
    // link para outro artigo: o TITULO do artigo, nunca o codigo interno (BTS-A12, BTS-012)
    const nome = /^BTS-[A\d]+\d?(\s+—\s+.*)?$/.test(txt) ? ctx.titleOf?.(u) : null;
    const ltxt = nome ? `“${esc(nome)}”` : txt;
    return h ? `<a href="${h}">${ltxt}</a>` : ltxt;
  });
  // citacoes vizinhas viram um unico parentese: (Fonte A; Fonte B)
  t = t.replace(/(?:<a class="cite" href="#r\d+">[^<]*<\/a>\s*){1,}/g, (run) => {
    const it = [...run.matchAll(/<a class="cite" href="(#r\d+)">([^<]*)<\/a>/g)].map((m) => `<a class="cite" href="${m[1]}">${m[2]}</a>`);
    return `(${it.join('; ')}) `;
  }).replace(/\) (?=[.,;:)]|$)/g, ')');
  t = t.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>').replace(/(^|[^*])\*([^*\n]+)\*/g, '$1<em>$2</em>');
  return t.replace(/\u0000(\d+)\u0000/g, (_, i) => `<code>${cod[i]}</code>`);
}

// nome curto de cada fonte (Rn): "Autor, Titulo", a partir da entrada da lista de referencias
function refNames(md) {
  const out = {};
  for (const m of md.matchAll(/^### (R\d+)\n\n([^\n]+)/gm)) {
    const s = m[2], autor = s.split('. ')[0].replace(/[*_]/g, '').trim();
    const generico = /^(documento|artigo|pdf|página|pagina|site|norma)$/i;
    const lk = (s.match(/\[([^\]]+)\]\(/) || [])[1];
    const it = (s.match(/\*([^*]+)\*/) || [])[1];
    let ti = lk && !generico.test(lk) ? lk : it || '';
    ti = ti.split(/:| — | – /)[0].trim();
    out[m[1]] = esc(ti ? `${autor}, ${ti}` : autor);
  }
  return out;
}

export function articleToHtml(file, resolve, titleOf) {
  const md = readFileSync(file, 'utf8').replace(/^﻿/, '').replace(/\r\n/g, '\n').replace(/<!--[\s\S]*?-->\n?/g, '');
  const ctx = { titleOf, refName: refNames(md) };
  const blocks = md.split(/\n{2,}/).map((b) => b.trim()).filter(Boolean);
  let title = '', lead = '', html = '', fig = 0;
  const figTitles = [];
  for (const b of blocks) {
    let m;
    if (b.startsWith('```mermaid')) {
      const src = b.replace(/^```mermaid\n/, '').replace(/\n```$/, '');
      fig++;
      const t = figTitles[figTitles.length - 1] || `Diagrama conceitual: ${title}`;
      html += `<figure class="fig dg">${render(src, { title: t, desc: `${t}. A legenda abaixo descreve o diagrama.` })}</figure>\n`;
    } else if ((m = b.match(/^# (.+)$/))) title = m[1];
    else if ((m = b.match(/^> (.+)$/))) lead = m[1];
    else if ((m = b.match(/^(#{2,3}) (.+)$/))) {
      const lv = m[1].length, tx = m[2];
      if (/^R\d+$/.test(tx)) html += `<h3 id="${tx.toLowerCase()}" class="ref">${ctx.refName[tx] || tx}</h3>\n`;
      else {
        if (/^Figura \d/.test(tx)) figTitles.push(tx);
        const id = ` id="${slug(tx)}"`;
        html += lv === 2 ? `<h2 class="verb"${id}>${inline(tx, resolve, ctx)}</h2>\n` : `<h3${id}>${inline(tx, resolve, ctx)}</h3>\n`;
      }
    } else if (/^- /.test(b)) html += `<ul class="list">${b.split('\n').map((l) => `<li>${inline(l.replace(/^- /, ''), resolve, ctx)}</li>`).join('')}</ul>\n`;
    else if (/^\|/.test(b)) {
      const rows = b.split('\n').map((l) => l.replace(/^\||\|$/g, '').split('|').map((c) => c.trim()));
      const head = rows[0], body = rows.slice(2);
      html += `<div class="tbl"><table><thead><tr>${head.map((c) => `<th>${inline(c, resolve, ctx)}</th>`).join('')}</tr></thead><tbody>${body.map((r) => `<tr>${r.map((c) => `<td>${inline(c, resolve, ctx)}</td>`).join('')}</tr>`).join('')}</tbody></table></div>\n`;
    } else if (/^\*\*(Legenda|Esquema conceitual):\*\*/.test(b)) html += `<p class="legenda">${inline(b, resolve, ctx)}</p>\n`;
    else if (/^[^#>|-]/.test(b)) html += `<p>${inline(b.replace(/\n/g, ' '), resolve, ctx)}</p>\n`;
    else throw new Error(`academy: bloco nao suportado: ${b.slice(0, 60)}`);
  }
  if (!title || !lead || !fig) throw new Error(`academy: artigo incompleto (titulo=${!!title}, pergunta=${!!lead}, figuras=${fig})`);
  return { title, lead, html, nfig: fig };
}
