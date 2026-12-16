// Worker de RETORNO de logs do update do LeanOS (docs/UPDATE.md). O Pi envia por HTTP puro (o kernel nao tem TLS) os arquivos de
// resultado de um teste; o PC busca por HTTPS com `scripts\cf-log.ps1`. Nada de modelo, IR, /state ou chave passa por aqui
// (o app filtra no Pi e o Worker rejeita nomes fora da lista e conteudo grande demais).
//
// Gravar (Pi):  PUT /r/<pacote>/<rodada>/<nome>   corpo = arquivo (texto)
//   cabecalho  x-sig: HMAC-SHA256 hex, chave = segredo WRITE_KEY, mensagem = "<pacote>/<rodada>/<nome>\n<sha256 hex do corpo>"
//   (sem relogio no Pi: nao ha timestamp; reenviar o mesmo arquivo so regrava o mesmo conteudo.)
//   pacote = 4 digitos; rodada = 1..2 digitos; nome = [a-z0-9_.-]{1,48} com extensao .txt/.log
//   Limites: 64 KiB por arquivo, 3 MiB por pacote (rodada de coleta: ate 40 arquivos colheita-NN.txt), CAP_DIA gravacoes por dia (o plano gratis do KV: 1000 gravacoes/dia).
//   Retomada: GET /r/<pacote>/<rodada>/<nome>/tam (sem autenticacao nao; usa o mesmo x-sig sobre "<caminho>\n") devolve o tamanho
//   ja guardado, para o Pi nao reenviar o que ja chegou.
// Ler (PC):     GET /r/<pacote>            lista "<rodada>/<nome> <bytes>" por linha
//               GET /r/<pacote>/<rodada>/<nome>   devolve o arquivo
//   cabecalho  authorization: Bearer <READ_KEY>  (segredo do Worker; fica fora do repo)
// Tudo expira em 30 dias (TTL do KV). Segredos: npx wrangler secret put WRITE_KEY / READ_KEY.
const RE = /^\/r\/(\d{4})(?:\/(\d{1,2})\/([a-z0-9_.-]{1,48}\.(?:txt|log))(\/tam)?)?$/;
const TTL = 30 * 86400;
const MAX_ARQ = 64 * 1024;
const MAX_PACOTE = 3 * 1024 * 1024;   // era 256 KiB; a coleta de `testes` (update coletar, ate 40 pacotes colheita-NN.txt de 60 KiB) passa disso

const hex = (buf) => [...new Uint8Array(buf)].map((b) => b.toString(16).padStart(2, '0')).join('');
async function hmac(chave, msg) {
  const k = await crypto.subtle.importKey('raw', new TextEncoder().encode(chave), { name: 'HMAC', hash: 'SHA-256' }, false, ['sign']);
  return hex(await crypto.subtle.sign('HMAC', k, new TextEncoder().encode(msg)));
}
function igual(a, b) {
  if (a.length !== b.length) return false;
  let d = 0;
  for (let i = 0; i < a.length; i++) d |= a.charCodeAt(i) ^ b.charCodeAt(i);
  return d === 0;
}
const resp = (txt, status = 200) => new Response(txt, { status, headers: { 'cache-control': 'no-store', 'content-type': 'text/plain; charset=utf-8' } });

export default {
  async fetch(req, env) {
    const m = new URL(req.url).pathname.match(RE);
    if (!m) return resp('nao existe\n', 404);
    const [, pacote, rodada, nome, tam] = m;

    // ---- leitura (PC, HTTPS, chave de leitura)
    if (req.method === 'GET' && !tam) {
      const auth = req.headers.get('authorization') || '';
      if (!env.READ_KEY || !igual(auth, 'Bearer ' + env.READ_KEY)) return resp('sem permissao\n', 401);
      if (!nome) {
        const lista = await env.RETORNO.list({ prefix: `a:${pacote}:` });
        const linhas = lista.keys.map((k) => `${k.name.split(':').slice(2).join('/')} ${k.metadata?.n ?? '?'}`);
        return resp(linhas.join('\n') + (linhas.length ? '\n' : ''));
      }
      const v = await env.RETORNO.get(`a:${pacote}:${rodada}:${nome}`);
      return v === null ? resp('nao existe\n', 404) : resp(v);
    }

    if (!env.WRITE_KEY || !nome) return resp('metodo nao permitido\n', 405);
    const caminho = `${pacote}/${rodada}/${nome}`;
    const chave = `a:${pacote}:${rodada}:${nome}`;

    // ---- tamanho ja guardado (retomada)
    if (req.method === 'GET' && tam) {
      const sig = req.headers.get('x-sig') || '';
      if (!igual(sig, await hmac(env.WRITE_KEY, caminho + '/tam\n'))) return resp('assinatura invalida\n', 401);
      const { metadata } = await env.RETORNO.getWithMetadata(chave);
      return resp(String(metadata?.n ?? 0) + '\n');
    }

    // ---- gravacao (Pi, HTTP puro, chave de escrita)
    if (req.method !== 'PUT') return resp('metodo nao permitido\n', 405);
    const corpo = new Uint8Array(await req.arrayBuffer());
    if (corpo.length > MAX_ARQ) return resp('arquivo grande demais\n', 413);
    const sha = hex(await crypto.subtle.digest('SHA-256', corpo));
    const sig = req.headers.get('x-sig') || '';
    if (!igual(sig, await hmac(env.WRITE_KEY, `${caminho}\n${sha}`))) return resp('assinatura invalida\n', 401);
    // texto apenas: rejeita bytes de controle (exceto \t \n \r) e UTF-8 invalido
    let texto;
    try { texto = new TextDecoder('utf-8', { fatal: true }).decode(corpo); } catch { return resp('nao e texto\n', 415); }
    if (/[\x00-\x08\x0b\x0c\x0e-\x1f]/.test(texto)) return resp('nao e texto\n', 415);

    const cap = parseInt(env.CAP_DIA || '300', 10);
    const dia = 'dia:' + new Date().toISOString().slice(0, 10);
    const n = parseInt((await env.RETORNO.get(dia)) || '0', 10);
    if (n >= cap) return resp('limite diario\n', 429);

    // total do pacote (soma dos tamanhos guardados, menos o do proprio arquivo se for regravado)
    const lista = await env.RETORNO.list({ prefix: `a:${pacote}:` });
    let total = 0;
    for (const k of lista.keys) if (k.name !== chave) total += k.metadata?.n ?? 0;
    if (total + corpo.length > MAX_PACOTE) return resp('limite do pacote\n', 413);

    await env.RETORNO.put(dia, String(n + 1), { expirationTtl: 3 * 86400 });
    await env.RETORNO.put(chave, texto, { expirationTtl: TTL, metadata: { n: corpo.length } });
    return resp('ok\n');
  },
};
