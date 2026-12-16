/* Agrupamento de IRs por campo (1 ou 2 níveis). Módulo puro: sem DOM, sem áudio, sem rede.
 * Reutilizável pela versão hospedada (só metadados). Uso:
 *   IRGroup.group(rows, ['pkg','fmt'], {order:'name'|'count'|'dur', dir:1|-1}) -> [nó]
 *   nó = {path, key, field, label, count, min, max, children:[nó] | rows:[linha]}
 *   IRGroup.render(nodes, {collapsed:Set, rowHtml:fn(row), colspan:N, esc:fn, maxRows}) -> html de <tr>
 *   IRGroup.paths(nodes) -> todas as chaves de seção (para expandir/recolher tudo)
 * Linhas esperadas: {pkg, sr, bits, fmt:'int'|'float', ch, ms}. A ordem das linhas dentro do grupo é a de entrada.
 */
(function (root) {
  var DUR = [[50, '< 50 ms'], [100, '50–100 ms'], [200, '100–200 ms'], [500, '200–500 ms'], [1000, '500–1000 ms'], [Infinity, '> 1000 ms']];
  var FIELDS = {
    pkg: { label: 'Pacote', key: function (r) { return r.pkg; }, ord: null },
    fmt: { label: 'Formato', key: function (r) { return (r.fmt === 'float' ? 'float' : 'int') + r.bits; }, ord: null },
    sr: { label: 'Taxa', key: function (r) { return r.sr; }, ord: function (k) { return +k; }, text: function (k) { return (k / 1000).toString().replace('.', ',') + ' kHz'; } },
    ch: { label: 'Canais', key: function (r) { return r.ch; }, ord: function (k) { return +k; }, text: function (k) { return k == 1 ? 'mono' : k == 2 ? 'estéreo' : k + ' canais'; } },
    dur: { label: 'Faixa de duração', key: function (r) { for (var i = 0; i < DUR.length; i++) if (r.ms < DUR[i][0]) return i; return DUR.length - 1; },
      ord: function (k) { return +k; }, text: function (k) { return DUR[k][1]; } }
  };
  function fmtMs(x) { return (x < 10 ? x.toFixed(1) : Math.round(x)).toString().replace('.', ',') + ' ms'; }
  function build(rows, fields, depth, path, opt) {
    var f = FIELDS[fields[depth]], map = new Map(), order = [];
    rows.forEach(function (r) {
      var k = f.key(r);
      if (!map.has(k)) { map.set(k, []); order.push(k); }
      map.get(k).push(r);
    });
    var nodes = order.map(function (k) {
      var rs = map.get(k), mn = Infinity, mx = 0;
      rs.forEach(function (r) { if (r.ms < mn) mn = r.ms; if (r.ms > mx) mx = r.ms; });
      var n = { path: path + '/' + fields[depth] + '=' + k, key: k, field: fields[depth], label: f.text ? f.text(k) : String(k), count: rs.length, min: mn, max: mx };
      if (depth + 1 < fields.length) n.children = build(rs, fields, depth + 1, n.path, opt); else n.rows = rs;
      return n;
    });
    var dir = opt.dir || 1, cmp;
    if (opt.order === 'count') cmp = function (a, b) { return (a.count - b.count) * dir || a.label.localeCompare(b.label); };
    else if (opt.order === 'dur') cmp = function (a, b) { return (a.min - b.min) * dir; };
    else cmp = function (a, b) { return (f.ord ? f.ord(a.key) - f.ord(b.key) : a.label.localeCompare(b.label, 'pt', { numeric: true, sensitivity: 'base' })) * dir; };
    nodes.sort(cmp);
    return nodes;
  }
  function group(rows, fields, opt) {
    fields = (fields || []).filter(Boolean);
    return fields.length ? build(rows, fields, 0, '', opt || {}) : null;
  }
  function paths(nodes, out) {
    out = out || [];
    (nodes || []).forEach(function (n) { out.push(n.path); if (n.children) paths(n.children, out); });
    return out;
  }
  function render(nodes, o) {
    var html = [], budget = o.maxRows || 3000, left = { n: budget };
    (function walk(list, level) {
      list.forEach(function (n) {
        var open = !o.collapsed.has(n.path);
        html.push('<tr class="gh" data-gp="' + o.esc(n.path) + '" style="cursor:pointer;background:' + (level ? '#232a33' : '#2b3340') + ';font-weight:600"><td colspan="' + o.colspan + '" style="padding-left:' + (8 + level * 20) + 'px">' +
          (open ? '▾ ' : '▸ ') + o.esc(FIELDS[n.field].label) + ': ' + o.esc(n.label) + ' <span style="opacity:.75;font-weight:400">— ' + n.count + ' IRs · ' + fmtMs(n.min) + ' a ' + fmtMs(n.max) + '</span></td></tr>');
        if (!open) return;
        if (n.children) walk(n.children, level + 1);
        else n.rows.forEach(function (r) { if (left.n-- > 0) html.push(o.rowHtml(r)); });
      });
    })(nodes, 0);
    if (left.n < 0) html.push('<tr><td colspan="' + o.colspan + '">… mostrando as primeiras ' + budget + ' linhas abertas; recolha seções ou refine o filtro</td></tr>');
    return html.join('');
  }
  root.IRGroup = { FIELDS: FIELDS, group: group, render: render, paths: paths };
})(typeof window !== 'undefined' ? window : this);
