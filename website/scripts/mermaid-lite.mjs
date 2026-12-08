// Renderizador minimo de fluxogramas Mermaid (flowchart TD) para SVG estatico, sem JavaScript no navegador.
// Suporta so o que o artigo da Academy usa: nos "ID[\"texto\"]", setas --> e -. "rotulo" .->, classDef/class (fill, stroke,
// color, stroke-width) e linkStyle (indice ou default). Qualquer outra linha faz o build falhar (nao renderiza errado em silencio).
const CHAR_W = 9.4, FONT = 17, PAD_X = 22, NODE_H = 46, GAP_Y = 46, GAP_X = 34;

const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

export function parse(src) {
  const nodes = new Map(), edges = [], classes = {}, cls = new Map(), links = { default: {}, idx: {} };
  const lines = src.split('\n').map((l) => l.trim()).filter(Boolean);
  if (lines[0] !== 'flowchart TD') throw new Error('mermaid-lite: so "flowchart TD"');
  const node = (id, label) => { if (!nodes.has(id)) nodes.set(id, { id, label: label ?? id }); else if (label) nodes.get(id).label = label; return id; };
  const decl = (t) => { const m = t.match(/^([A-Za-z]\w*)(?:\["([^"]*)"\])?$/); if (!m) throw new Error(`mermaid-lite: no invalido "${t}"`); return node(m[1], m[2]); };
  const style = (s) => Object.fromEntries(s.split(',').map((kv) => kv.split(':').map((x) => x.trim())).filter((x) => x[0]));
  for (const l of lines.slice(1)) {
    let m;
    if ((m = l.match(/^classDef (\w+) (.+?);?$/))) classes[m[1]] = style(m[2]);
    else if ((m = l.match(/^class ([\w,]+) (\w+);?$/))) m[1].split(',').forEach((i) => cls.set(i, m[2]));
    else if ((m = l.match(/^linkStyle (default|[\d,]+) (.+?);?$/))) {
      const st = style(m[2]);
      if (m[1] === 'default') Object.assign(links.default, st);
      else for (const i of m[1].split(',')) Object.assign((links.idx[i] ??= {}), st);
    }
    else if ((m = l.match(/^(.+?)\s+(-->|-\.\s+"([^"]*)"\s+\.->)\s+(.+)$/))) {
      const a = decl(m[1].trim()), b = decl(m[4].trim());
      edges.push({ a, b, dotted: m[2] !== '-->', label: m[3] || '' });
    } else throw new Error(`mermaid-lite: linha nao suportada: ${l}`);
  }
  return { nodes, edges, classes, cls, links };
}

let N = 0;
export function render(src, { title, desc }) {
  const uid = `dg${++N}`;
  const { nodes, edges, classes, cls, links } = parse(src);
  // camadas = caminho mais longo desde as fontes (a figura e acíclica)
  const layer = new Map([...nodes.keys()].map((k) => [k, 0]));
  for (let i = 0; i < nodes.size; i++) for (const e of edges) layer.set(e.b, Math.max(layer.get(e.b), layer.get(e.a) + 1));
  const L = [...new Set(layer.values())].sort((x, y) => x - y).map((n) => [...nodes.keys()].filter((k) => layer.get(k) === n));
  const w = (id) => Math.ceil(nodes.get(id).label.length * CHAR_W + 2 * PAD_X);
  const rowW = L.map((r) => r.reduce((s, id) => s + w(id), 0) + GAP_X * (r.length - 1));
  const W = Math.max(...rowW) + 40, pos = new Map();
  L.forEach((r, i) => { let x = (W - rowW[i]) / 2; for (const id of r) { pos.set(id, { x, y: 24 + i * (NODE_H + GAP_Y), w: w(id) }); x += w(id) + GAP_X; } });
  const H = 24 + L.length * NODE_H + (L.length - 1) * GAP_Y + 24;
  const pa = (e) => { const p = pos.get(e.a); return [p.x + p.w / 2, p.y + NODE_H]; };
  const pb = (e) => { const p = pos.get(e.b); return [p.x + p.w / 2, p.y]; };
  const corDe = (i) => ({ ...links.default, ...(links.idx[i] || {}) }).stroke?.toUpperCase() || '#FF5A00';
  const cores = [...new Set(edges.map((_, i) => corDe(i)))];
  let svg = `<svg class="diagram" xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" role="img" aria-labelledby="${uid}t ${uid}d" font-family="Barlow, Arial, sans-serif" font-size="${FONT}">` +
    `<title id="${uid}t">${esc(title)}</title><desc id="${uid}d">${esc(desc)}</desc>` +
    `<defs>${cores.map((c, i) => `<marker id="${uid}a${i}" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto"><path d="M0,0 L10,5 L0,10 z" fill="${c}"/></marker>`).join('')}</defs>`;
  edges.forEach((e, i) => {
    const st = { ...links.default, ...(links.idx[i] || {}) };
    const col = corDe(i), mk = cores.indexOf(col);
    const [x1, y1] = pa(e), [x2, y2] = pb(e);
    svg += `<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2 - 2}" stroke="${col}" stroke-width="${(st['stroke-width'] || '2px').replace('px', '')}"${e.dotted ? ' stroke-dasharray="7 6"' : ''} marker-end="url(#${uid}a${mk})"/>`;
    if (e.label) { const mx = (x1 + x2) / 2, my = (y1 + y2) / 2; svg += `<text x="${mx + 12}" y="${my + 5}" text-anchor="start" fill="#B8B8B4" font-size="15">${esc(e.label)}</text>`; }
  });
  for (const [id, n] of nodes) {
    const p = pos.get(id), c = classes[cls.get(id) || 'default'] || {};
    svg += `<rect x="${p.x}" y="${p.y}" width="${p.w}" height="${NODE_H}" rx="6" fill="${c.fill || '#141416'}" stroke="${c.stroke || '#B8B8B4'}" stroke-width="${(c['stroke-width'] || '1px').replace('px', '')}"/>` +
      `<text x="${p.x + p.w / 2}" y="${p.y + NODE_H / 2 + 6}" text-anchor="middle" fill="${c.color || '#F6F6F2'}">${esc(n.label)}</text>`;
  }
  return svg + '</svg>';
}
