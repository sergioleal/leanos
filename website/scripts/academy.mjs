// Inscenity Academy no site: converte o article.md (fonte editorial, intocada) em HTML da identidade do site.
// Subconjunto de Markdown usado pelo artigo; diagramas Mermaid viram SVG estatico (mermaid-lite.mjs). Linha/bloco desconhecido = erro.
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { render } from './mermaid-lite.mjs';

const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

export const sha = (s) => createHash('sha256').update(s).digest('hex').slice(0, 12);

// links relativos do Markdown -> destinos reais do site (mapa passado pelo chamador)
function inline(s, linkMap) {
  let t = esc(s);
  t = t.replace(/\[([^\]]+)\]\(([^)]+)\)/g, (_, txt, url) => {
    const u = url.replace(/&amp;/g, '&');
    if (/^https?:/.test(u)) return `<a href="${esc(u)}" rel="noopener">${txt}</a>`;
    if (u.startsWith('#')) return `<a href="${u}">${txt}</a>`;
    if (linkMap[u]) return `<a href="${linkMap[u]}">${txt}</a>`;
    throw new Error(`academy: link relativo sem destino no site: ${u}`);
  });
  t = t.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>').replace(/(^|[^*])\*([^*\n]+)\*/g, '$1<em>$2</em>');
  return t;
}

export function articleToHtml(file, linkMap) {
  const md = readFileSync(file, 'utf8').replace(/^﻿/, '').replace(/\r\n/g, '\n').replace(/<!--[\s\S]*?-->\n?/g, '');
  const blocks = md.split(/\n{2,}/).map((b) => b.trim()).filter(Boolean);
  let title = '', lead = '', html = '', fig = 0, nota = '';
  const figs = [];
  const figTitles = [];
  for (const b of blocks) {
    let m;
    if (b.startsWith('```mermaid')) {
      const src = b.replace(/^```mermaid\n/, '').replace(/\n```$/, '');
      fig++;
      const t = figTitles[figTitles.length - 1] || `Figura ${fig}`;
      figs.push({ n: fig, hash: sha(src) });
      html += `<figure class="fig dg">${render(src, { title: t, desc: `${t}. A legenda abaixo descreve o diagrama.` })}</figure>\n`;
    } else if ((m = b.match(/^# (.+)$/))) title = m[1];
    else if ((m = b.match(/^> (.+)$/))) lead = m[1];
    else if ((m = b.match(/^(#{2,3}) (.+)$/))) {
      const lv = m[1].length, tx = m[2];
      if (/^R\d+$/.test(tx)) html += `<h3 id="${tx.toLowerCase()}" class="ref">${tx}</h3>\n`;
      else { if (/^Figura \d/.test(tx)) figTitles.push(tx); html += lv === 2 ? `<h2 class="verb">${inline(tx, linkMap)}</h2>\n` : `<h3>${inline(tx, linkMap)}</h3>\n`; }
    } else if (/^- /.test(b)) html += `<ul class="list">${b.split('\n').map((l) => `<li>${inline(l.replace(/^- /, ''), linkMap)}</li>`).join('')}</ul>\n`;
    else if (/^\|/.test(b)) {
      const rows = b.split('\n').map((l) => l.replace(/^\||\|$/g, '').split('|').map((c) => c.trim()));
      const head = rows[0], body = rows.slice(2);
      html += `<div class="tbl"><table><thead><tr>${head.map((c) => `<th>${inline(c, linkMap)}</th>`).join('')}</tr></thead><tbody>${body.map((r) => `<tr>${r.map((c) => `<td>${inline(c, linkMap)}</td>`).join('')}</tr>`).join('')}</tbody></table></div>\n`;
    } else if (/^\*\*Legenda:\*\*/.test(b)) html += `<p class="legenda">${inline(b, linkMap)}</p>\n`;
    else if (/^[^#>|`\-]/.test(b) || /^\*\*/.test(b)) html += `<p>${inline(b.replace(/\n/g, ' '), linkMap)}</p>\n`;
    else throw new Error(`academy: bloco nao suportado: ${b.slice(0, 60)}`);
  }
  if (!title || !lead || fig !== 3) throw new Error(`academy: artigo incompleto (titulo=${!!title}, pergunta=${!!lead}, figuras=${fig})`);
  return { title, lead, html, figs, nota };
}
