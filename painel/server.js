// Painel de gestao do LeanOS: servidor local SOMENTE LEITURA (sem dependencias; Node >= 16).
// Le o git, historico/ (pacotes do cartao) e historico/sessoes.json (mantido pela sessao gestora).
// Nao grava nada no cartao e nao chama scripts. Uso: node painel/server.js [porta]   (padrao 8770)
const { Worker, isMainThread, parentPort } = require('worker_threads');
const http = require('http'), fs = require('fs'), path = require('path'), cp = require('child_process');
const ROOT = path.resolve(__dirname, '..');
const PORT = +process.argv[2] || 8770;

const git = (args) => { try { return cp.execFileSync('git', ['-C', ROOT, ...args], { encoding: 'utf8', maxBuffer: 32e6, windowsHide: true }); } catch { return ''; } };
const readText = (f) => { try { return fs.readFileSync(f, 'utf8').replace(/\r/g, ''); } catch { return ''; } };
const readJson = (f, d) => { try { return JSON.parse(readText(f)); } catch { return d; } };

function manifest(file) {           // caminho -> {tam, hash}
  const m = {}, lines = readText(file).split('\n');
  for (const l of lines) { const r = /^\s*(\d+)\s+([0-9a-f]{16})\s+(.+)$/.exec(l); if (r) m[r[3]] = { tam: +r[1], hash: r[2] }; }
  return { cabecalho: lines[0] || '', arquivos: m };
}

function pacotes() {
  const hist = readText(path.join(ROOT, 'historico', 'HISTORICO.md'));
  const dir = path.join(ROOT, 'historico', 'pacotes');
  const out = [], grav = [];
  let cur = null;
  for (const l of hist.split('\n')) {
    let r;
    if ((r = /^## #(\d+) - montado (.+)$/.exec(l))) { cur = { id: r[1], montado: r[2], linhas: [], gravacoes: [] }; out.push(cur); }
    else if ((r = /^### gravado #?(\d+|\?) em (.+?) - (\d{4}-\d\d-\d\d \d\d:\d\d) - (.+)$/.exec(l))) grav.push({ id: r[1], destino: r[2], quando: r[3], resumo: r[4] });
    else if (cur && l.startsWith('- ') || (cur && l.startsWith('  - '))) cur.linhas.push(l);
  }
  let prev = null;
  for (const p of out) {
    const mf = manifest(path.join(dir, 'p' + p.id + '.txt'));
    p.arquivos = mf.arquivos;
    p.total = Object.values(mf.arquivos).reduce((s, x) => s + x.tam, 0);
    const get = (re) => { for (const l of p.linhas) { const r = re.exec(l); if (r) return r; } return null; };
    p.commit = (get(/^- commit: (\S+) \((.+)\)/) || [])[1] || '?';
    p.sujo = ((get(/^- commit: (\S+) \((.+)\)/) || [])[2] || '').startsWith('com');
    p.apps = ((get(/^- apps \(\d+\): (.+)/) || [])[1] || '').split(', ').filter(Boolean);
    p.commits = p.linhas.filter(l => /^  - [0-9a-f]{7,} /.test(l)).map(l => l.slice(4));
    const sc = get(/^- alteracoes ainda sem commit incluidas no build: (.+)/);
    p.semCommit = sc ? sc[1].split(', ') : [];
    p.layoutD6 = /layout do estudio D6: sim/.test(p.linhas.join('\n'));
    const ant = prev ? prev.arquivos : {};
    p.novos = [], p.alterados = [], p.removidos = [];
    if (prev) {
      for (const k of Object.keys(p.arquivos)) { if (k === 'pacote.txt' || k === 'MANIFEST.txt') continue;
        if (!ant[k]) p.novos.push(k); else if (ant[k].hash !== p.arquivos[k].hash) p.alterados.push(k); }
      for (const k of Object.keys(ant)) if (!p.arquivos[k] && k !== 'pacote.txt') p.removidos.push(k);
    }
    p.anterior = prev ? prev.id : null;
    p.gravacoes = grav.filter(g => g.id === p.id);
    delete p.linhas;
    prev = p;
  }
  return out;
}

function commits(n = 60) {
  const sep = '\x1e', raw = git(['log', '-' + n, '--date=format:%Y-%m-%d %H:%M', `--format=${sep}%h|%ad|%s`, '--name-only']);
  return raw.split(sep).filter(Boolean).map(b => {
    const [head, ...files] = b.split('\n'); const [h, d, ...s] = head.split('|');
    return { hash: h, data: d, msg: s.join('|'), arquivos: files.filter(Boolean) };
  });
}

function alteracoes() {
  return git(['status', '--porcelain']).split('\n').filter(Boolean).map(l => ({ st: l.slice(0, 2).trim() || '?', arquivo: l.slice(3).replace(/"/g, '') }));
}

// Situacao de cada proposta disparada, calculada a partir do git (recalculada a cada 3 minutos):
//  enviada -> "em andamento" se a sessao tem arquivos dela modificados; "concluida" se apareceu commit (depois do envio) que casa com todos os padroes.
let _pc = null, _pt = 0;
function propostasComStatus(sess, alt) {
  if (_pc && Date.now() - _pt < 180000) return _pc;
  const lista = readJson(path.join(ROOT, "historico", "propostas.json"), []);
  const logs = {};
  const commitsDe = (repo) => logs[repo] || (logs[repo] = (() => { try { return cp.execFileSync("git", ["-C", repo, "log", "-80", "--format=%h|%ct|%s"], { encoding: "utf8", windowsHide: true }).split(String.fromCharCode(10)).filter(Boolean).map(l => { const [h, t, ...s] = l.split("|"); return { h, t: +t * 1000, s: s.join("|") }; }); } catch { return []; } })());
  _pc = lista.map(({ mensagem, ...p }) => {
    if (p.status === "enviada") {
      const desde = Date.parse(p.enviada || p.pedido || 0);
      const cs = commitsDe(p.repo || ROOT).filter(c => c.t >= desde - 60000);
      const achados = (p.concluido_se || []).map(re => cs.find(c => new RegExp(re, "i").test(c.s)));
      if (achados.length && achados.every(Boolean)) { p.situacao = "concluída"; p.commits = [...new Set(achados.map(c => c.h))]; }
      else {
        const s = sess.sessoes.find(x => x.nome === p.sessao), arq = (s && s.arquivos) || [];
        const mexendo = !p.repo && alt.some(a => arq.some(g => a.arquivo === g || (g.endsWith("/") && a.arquivo.startsWith(g))));
        const parciais = achados.filter(Boolean);
        p.situacao = mexendo || parciais.length ? "em andamento" : "enviada, aguardando início";
        if (parciais.length) p.parcial = [...new Set(parciais.map(c => c.h + " " + c.s))];
      }
    } else p.situacao = p.status;
    return p;
  });
  _pt = Date.now();
  return _pc;
}

// Resultados dos testes automaticos do cartao (docs/TESTES.md): out/testes/ultimo/<sessao>/resultado.txt
function testes() {
  const base = path.join(ROOT, "out", "testes"), ultimo = path.join(base, "ultimo");
  if (!fs.existsSync(ultimo)) return { existe: false, sessoes: [], execucoes: [] };
  const NL = String.fromCharCode(10);
  const sessoes = [];
  for (const d of fs.readdirSync(ultimo, { withFileTypes: true })) {
    if (!d.isDirectory()) continue;
    const arq = path.join(ultimo, d.name, "resultado.txt");
    const linhas = fs.existsSync(arq) ? readText(arq).split(NL).filter(l => l.trim()).slice(0, 400) : [];
    const cab = /^RESULTADO\s+(\S+)\s+(OK|FALHA|PARCIAL)\s+(\d+)\/(\d+)/.exec(linhas[0] || "");
    sessoes.push({ nome: d.name, situacao: cab ? cab[2] : "sem resultado", passou: cab ? +cab[3] : 0, total: cab ? +cab[4] : 0,
      quando: fs.existsSync(arq) ? fs.statSync(arq).mtime.toISOString() : null, linhas: linhas.slice(cab ? 1 : 0) });
  }
  const resumo = readText(path.join(ultimo, "resumo.txt")).split(NL).filter(l => l.trim()).slice(0, 40);
  const execucoes = fs.readdirSync(base, { withFileTypes: true }).filter(d => d.isDirectory() && d.name !== "ultimo").map(d => d.name).sort().reverse().slice(0, 12);
  return { existe: true, sessoes, resumo, execucoes };
}
let _cache = null;   // thread principal: ultimo estado calculado pelo worker (null = precisa recalcular)
function calcula() {
  const sess = readJson(path.join(ROOT, 'historico', 'sessoes.json'), { atualizado: null, sessoes: [], eventos: [], pendencias: [] });
  const alt = alteracoes();
  const dono = (f) => { for (const s of sess.sessoes) for (const g of (s.arquivos || [])) if (f === g || (g.endsWith('/') && f.startsWith(g))) return s.nome; return null; };
  for (const a of alt) a.dono = dono(a.arquivo);
  // O estado "esperando voce" nasce das pendencias abertas ligadas a cada sessao (campo sessao): nao ha duas fontes.
  const voce = readJson(path.join(ROOT, "historico", "pendencias.json"), sess.voce || []);
  const abertas = voce.flatMap(g => g.itens);
  for (const x of sess.sessoes) {
    // "esperando voce" so quando a sessao esta PARADA por depender do usuario: item aberto com bloqueia:true.
    // Tarefas do usuario que nao seguram a sessao (testes, gravar pacote para validar depois) nao mudam o estado.
    x.pendentes = abertas.filter(i => i.sessao === x.nome && i.bloqueia === true).map(i => ({ id: i.id, titulo: i.titulo }));
    if (x.pendentes.length) x.estado = "esperando você";
    else if (x.estado === "esperando você") x.estado = "parada";
  }
  const pk = pacotes();
  const stagePk = (/#(\d+)/.exec(readText(path.join(ROOT, 'out', 'sdroot', 'pacote.txt')).split('\n')[0]) || [])[1] || null;
  let noCartao = null;
  for (const p of pk) if (p.gravacoes.length) noCartao = p.id;
  // Pacote que o usuario precisa gravar: o da imagem local (out/sdroot). Defasagem = commits do main que ele ainda nao tem.
  const ult = pk.find(p => p.id === stagePk);
  let defasagem = null;
  if (ult && /^[0-9a-f]+$/.test(ult.commit)) { const n = parseInt(git(['rev-list', '--count', ult.commit + '..HEAD', '--', '.', ':(exclude)painel', ':(exclude)docs']).trim(), 10); defasagem = Number.isNaN(n) ? null : n; }
  const pacoteInfo = { imagemLocal: stagePk, commit: ult ? ult.commit : null, montado: ult ? ult.montado : null, defasagem, noCartao, gravado: !!stagePk && !!noCartao && +noCartao >= +stagePk };
  return { testes: testes(), pacoteInfo, gerado: new Date().toISOString(), ramo: git(['rev-parse', '--abbrev-ref', 'HEAD']).trim(), head: git(['rev-parse', '--short', 'HEAD']).trim(),
    sessoes: sess, voce, propostas: propostasComStatus(sess, alt), propostasEm: new Date(_pt).toISOString(), alteracoes: alt, notas: lerNotas(), encerradas: readJson(path.join(ROOT, 'historico', 'encerradas.json'), []), pacotes: pk, imagemLocal: stagePk, noCartao, commits: commits() };
}

const tipos = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css' };
// Notas do usuario (resposta/problema por pendencia): unico arquivo que o painel grava, em historico/notas.json.
const NOTAS = path.join(ROOT, 'historico', 'notas.json');
const lerNotas = () => readJson(NOTAS, []);
function gravaNota(corpo) {
  const d = JSON.parse(corpo);
  const texto = String(d.texto || '').trim().slice(0, 4000);
  if (!texto) throw new Error('texto vazio');
  const n = lerNotas();
  const nota = { id: Date.now().toString(36), item: String(d.item || 'geral').slice(0, 20), tipo: d.tipo === 'ok' ? 'ok' : 'problema', texto,
    quando: new Date().toISOString(), situacao: 'nova' };
  n.push(nota); _cache = null;
  fs.mkdirSync(path.dirname(NOTAS), { recursive: true });
  fs.writeFileSync(NOTAS, JSON.stringify(n, null, 2));
  return nota;
}

function servidor() {
let ultimo = null, esperando = [];
const w = new Worker(__filename);
w.on('message', m => { _cache = ultimo = m; const e = esperando; esperando = []; e.forEach(f => f(m)); });
w.on('error', e => console.error('worker:', e.message));
function obtem(cb) {
  if (_cache) return cb(_cache);
  esperando.push(cb); if (ultimo) w.postMessage('r');
  setTimeout(() => { const i = esperando.indexOf(cb); if (i >= 0) { esperando.splice(i, 1); cb(ultimo); } }, 40000);
}
http.createServer((req, res) => {
  const u = new URL(req.url, 'http://x');
  if (u.pathname === '/api/disparar' && req.method === 'POST') {   // enfileira uma tarefa proposta; a sessao gestora a envia
    const host = (req.headers.host || '').split(':')[0];
    if ((host !== 'localhost' && host !== '127.0.0.1') || !/application\/json/.test(req.headers['content-type'] || '')) { res.writeHead(403); return res.end('negado'); }
    let corpo = '';
    req.on('data', c => { corpo += c; if (corpo.length > 20000) req.destroy(); });
    req.on('end', () => {
      try {
        const id = String(JSON.parse(corpo).id), pf = path.join(ROOT, 'historico', 'propostas.json');
        const lista = readJson(pf, []), p = lista.find(x => x.id === id);
        if (!p) throw new Error('proposta nao encontrada');
        if (p.status === 'na fila' || p.status === 'enviada') throw new Error('ja ' + p.status);
        p.status = 'na fila'; p.pedido = new Date().toISOString();
        fs.writeFileSync(pf, JSON.stringify(lista, null, 2)); _cache = null;
        res.writeHead(200, { 'Content-Type': 'application/json' }); res.end(JSON.stringify(p));
      } catch (e) { res.writeHead(400); res.end(String(e.message)); }
    });
    return;
  }
  if (u.pathname === '/api/reabrir' && req.method === 'POST') {   // devolve uma tarefa encerrada para as pendencias
    const host = (req.headers.host || '').split(':')[0];
    if ((host !== 'localhost' && host !== '127.0.0.1') || !/application\/json/.test(req.headers['content-type'] || '')) { res.writeHead(403); return res.end('negado'); }
    let corpo = '';
    req.on('data', c => { corpo += c; if (corpo.length > 20000) req.destroy(); });
    req.on('end', () => {
      try {
        const id = String(JSON.parse(corpo).id);
        const pf = path.join(ROOT, 'historico', 'pendencias.json'), ef = path.join(ROOT, 'historico', 'encerradas.json');
        const grupos = readJson(pf, []), enc = readJson(ef, []);
        const k = enc.findIndex(i => i.id === id);
        if (k < 0) throw new Error('nao encontrada');
        const { grupo, encerrada, ...item } = enc.splice(k, 1)[0];
        let g = grupos.find(x => x.grupo === grupo);
        if (!g) { g = { grupo, itens: [] }; grupos.push(g); }
        g.itens.push(item);
        g.itens.sort((a, b) => a.id.localeCompare(b.id, undefined, { numeric: true }));
        grupos.sort((a, b) => a.grupo.localeCompare(b.grupo));
        fs.writeFileSync(pf, JSON.stringify(grupos, null, 2)); fs.writeFileSync(ef, JSON.stringify(enc, null, 2));
        _cache = null;
        res.writeHead(200, { 'Content-Type': 'application/json' }); res.end('{}');
      } catch (e) { res.writeHead(400); res.end(String(e.message)); }
    });
    return;
  }
  if (u.pathname === '/api/limpar' && req.method === 'POST') {
    const host = (req.headers.host || '').split(':')[0];
    if ((host !== 'localhost' && host !== '127.0.0.1') || !/application\/json/.test(req.headers['content-type'] || '')) { res.writeHead(403); return res.end('negado'); }
    let corpo = '';
    req.on('data', c => { corpo += c; if (corpo.length > 20000) req.destroy(); });
    req.on('end', () => {
      try {
        const ids = new Set((JSON.parse(corpo).ids || []).map(String));
        const pf = path.join(ROOT, 'historico', 'pendencias.json'), ef = path.join(ROOT, 'historico', 'encerradas.json');
        _cache = null;
        const grupos = readJson(pf, []), enc = readJson(ef, []), quando = new Date().toISOString();
        for (const g of grupos) { const fica = [];
          for (const i of g.itens) { if (ids.has(i.id)) enc.push({ ...i, grupo: g.grupo, encerrada: quando }); else fica.push(i); }
          g.itens = fica; }
        fs.writeFileSync(pf, JSON.stringify(grupos.filter(g => g.itens.length), null, 2));
        fs.writeFileSync(ef, JSON.stringify(enc, null, 2));
        const notas = lerNotas().map(n => ids.has(n.item) ? { ...n, situacao: 'encerrada' } : n);
        fs.writeFileSync(NOTAS, JSON.stringify(notas, null, 2));
        res.writeHead(200, { 'Content-Type': 'application/json' }); res.end(JSON.stringify({ movidas: ids.size }));
      } catch (e) { res.writeHead(400); res.end(String(e.message)); }
    });
    return;
  }
  if (u.pathname === '/api/nota' && req.method === 'POST') {
    const host = (req.headers.host || '').split(':')[0];
    if ((host !== 'localhost' && host !== '127.0.0.1') || !/application\/json/.test(req.headers['content-type'] || '')) { res.writeHead(403); return res.end('negado'); }
    let corpo = '';
    req.on('data', c => { corpo += c; if (corpo.length > 20000) req.destroy(); });
    req.on('end', () => {
      try { const n = gravaNota(corpo); res.writeHead(200, { 'Content-Type': 'application/json' }); res.end(JSON.stringify(n)); }
      catch (e) { res.writeHead(400); res.end(String(e.message)); }
    });
    return;
  }
  if (u.pathname === '/api/estado') { return obtem(e => { res.writeHead(200, { 'Content-Type': 'application/json; charset=utf-8', 'Cache-Control': 'no-store' }); res.end(JSON.stringify(e || { erro: 'calculando' })); }); }
  const f = u.pathname === '/' ? 'index.html' : path.basename(u.pathname);
  const full = path.join(__dirname, f);
  if (!fs.existsSync(full) || !tipos[path.extname(f)]) { res.writeHead(404); return res.end('nao encontrado'); }
  res.writeHead(200, { 'Content-Type': tipos[path.extname(f)], 'Cache-Control': 'no-store' }); res.end(fs.readFileSync(full));
}).listen(PORT, '127.0.0.1', () => console.log('Painel LeanOS em http://localhost:' + PORT));
}

if (isMainThread) servidor();
else {   // worker: recalcula o estado fora da thread do servidor (o git pode demorar com o repositorio ocupado)
  const ciclo = () => { try { parentPort.postMessage(calcula()); } catch (e) { console.error(e.message); } };
  parentPort.on('message', () => { _pc = null; ciclo(); });
  ciclo(); setInterval(ciclo, 10000);
}
