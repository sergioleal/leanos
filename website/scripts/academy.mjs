// Inscenity Academy no site: converte o article.md (fonte editorial, intocada) em HTML da identidade do site.
// Subconjunto de Markdown usado pelos artigos; diagramas Mermaid viram SVG estatico (mermaid-lite.mjs); equacoes sao
// codigo em linha (`Av = Vsaida / Ventrada`), preservadas como estao. Bloco desconhecido = erro (nada some em silencio).
import { readFileSync } from 'node:fs';
import { render } from './mermaid-lite.mjs';

const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

// slug de ancora no estilo do Markdown de origem (minusculas, espacos viram hifen, pontuacao some, acentos ficam)
export const slug = (t) => t.toLowerCase().replace(/[^\p{L}\p{N}\s-]/gu, '').trim().replace(/\s/g, '-');

// resolve(url) -> href do site, ou null (destino ainda nao publicado: fica so o texto).
function inline(s, resolve) {
  const cod = [];
  let t = esc(s).replace(/`([^`]+)`/g, (_, c) => { cod.push(c); return `\u0000${cod.length - 1}\u0000`; });
  t = t.replace(/\[([^\]]+)\]\(([^)]+)\)/g, (_, txt, url) => {
    const u = url.replace(/&amp;/g, '&');
    if (/^https?:/.test(u)) return `<a href="${esc(u)}" rel="noopener">${txt}</a>`;
    if (u.startsWith('#')) return `<a href="${u}">${txt}</a>`;
    const h = resolve(u);
    return h ? `<a href="${h}">${txt}</a>` : txt;
  });
  t = t.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>').replace(/(^|[^*])\*([^*\n]+)\*/g, '$1<em>$2</em>');
  return t.replace(/\u0000(\d+)\u0000/g, (_, i) => `<code>${cod[i]}</code>`);
}

export function articleToHtml(file, resolve) {
  const md = readFileSync(file, 'utf8').replace(/^﻿/, '').replace(/\r\n/g, '\n').replace(/<!--[\s\S]*?-->\n?/g, '');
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
      if (/^R\d+$/.test(tx)) html += `<h3 id="${tx.toLowerCase()}" class="ref">${tx}</h3>\n`;
      else {
        if (/^Figura \d/.test(tx)) figTitles.push(tx);
        const id = ` id="${slug(tx)}"`;
        html += lv === 2 ? `<h2 class="verb"${id}>${inline(tx, resolve)}</h2>\n` : `<h3${id}>${inline(tx, resolve)}</h3>\n`;
      }
    } else if (/^- /.test(b)) html += `<ul class="list">${b.split('\n').map((l) => `<li>${inline(l.replace(/^- /, ''), resolve)}</li>`).join('')}</ul>\n`;
    else if (/^\|/.test(b)) {
      const rows = b.split('\n').map((l) => l.replace(/^\||\|$/g, '').split('|').map((c) => c.trim()));
      const head = rows[0], body = rows.slice(2);
      html += `<div class="tbl"><table><thead><tr>${head.map((c) => `<th>${inline(c, resolve)}</th>`).join('')}</tr></thead><tbody>${body.map((r) => `<tr>${r.map((c) => `<td>${inline(c, resolve)}</td>`).join('')}</tr>`).join('')}</tbody></table></div>\n`;
    } else if (/^\*\*(Legenda|Esquema conceitual):\*\*/.test(b)) html += `<p class="legenda">${inline(b, resolve)}</p>\n`;
    else if (/^[^#>|-]/.test(b)) html += `<p>${inline(b.replace(/\n/g, ' '), resolve)}</p>\n`;
    else throw new Error(`academy: bloco nao suportado: ${b.slice(0, 60)}`);
  }
  if (!title || !lead || !fig) throw new Error(`academy: artigo incompleto (titulo=${!!title}, pergunta=${!!lead}, figuras=${fig})`);
  return { title, lead, html, nfig: fig };
}
