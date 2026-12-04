// Worker de STATUS ANONIMO do update do LeanOS (docs/UPDATE.md, fase 4). So conta; nao guarda IP, cabecalho nem corpo.
// Rota unica: GET /s/<protocolo>/<pacote>/<resultado>   (ex.: /s/1/0177/OK). Resultado: OK | FALHA | VOLTOU | PARCIAL.
// Gravacao no KV: contador por pacote+resultado e contador do dia. Cota: CAP_DIA (padrao 400) requisicoes por dia no total
// (cada uma grava 2 chaves; o plano gratis do KV aceita 1000 gravacoes por dia). Passou da cota: 429 e nada e gravado.
// Ler os numeros: npx wrangler kv key list --binding STATUS  /  npx wrangler kv key get --binding STATUS p:0177:OK
const RE = /^\/s\/(\d+)\/(\d{4})\/(OK|FALHA|VOLTOU|PARCIAL)$/;

export default {
  async fetch(req, env) {
    if (req.method !== 'GET') return new Response('metodo nao permitido\n', { status: 405 });
    const m = new URL(req.url).pathname.match(RE);
    if (!m || m[1] !== '1') return new Response('nao existe\n', { status: 404 });
    const [, , pacote, res] = m;
    const cap = parseInt(env.CAP_DIA || '400', 10);
    const dia = 'dia:' + new Date().toISOString().slice(0, 10);
    const n = parseInt((await env.STATUS.get(dia)) || '0', 10);
    if (n >= cap) return new Response('limite diario\n', { status: 429 });
    await env.STATUS.put(dia, String(n + 1), { expirationTtl: 3 * 86400 });
    const k = `p:${pacote}:${res}`;
    const c = parseInt((await env.STATUS.get(k)) || '0', 10);
    await env.STATUS.put(k, String(c + 1));
    return new Response('ok\n', { status: 200, headers: { 'cache-control': 'no-store' } });
  },
};
