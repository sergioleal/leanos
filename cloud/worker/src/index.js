// Worker de upload do report do Pi (docs/UPDATE.md). O kernel nao tem TLS, entao a autenticacao e um HMAC-SHA256
// do pedido, nao um token em claro:
//   PUT /report/<pacote>/<nome>
//   X-Ts:  segundos Unix (janela de 300 s contra repeticao)
//   X-Sig: hexa de HMAC-SHA256(REPORT_SECRET, "PUT\n<caminho>\n<X-Ts>\n<sha256 hexa do corpo>")
// O corpo vai para o R2 (binding REPORTS) em reports/<pacote>/<nome>. So aceita nomes simples e ate 256 KiB.
const MAX = 256 * 1024;
const hex = (b) => [...new Uint8Array(b)].map((x) => x.toString(16).padStart(2, "0")).join("");

export default {
  async fetch(req, env) {
    const url = new URL(req.url);
    const m = /^\/report\/(\d{1,6})\/([A-Za-z0-9._-]{1,64})$/.exec(url.pathname);
    if (req.method !== "PUT" || !m) return new Response("nao", { status: 404 });
    const ts = parseInt(req.headers.get("X-Ts") || "", 10);
    if (!ts || Math.abs(Date.now() / 1000 - ts) > 300) return new Response("hora", { status: 403 });
    const corpo = await req.arrayBuffer();
    if (corpo.byteLength > MAX) return new Response("grande", { status: 413 });
    const h = hex(await crypto.subtle.digest("SHA-256", corpo));
    const chave = await crypto.subtle.importKey("raw", new TextEncoder().encode(env.REPORT_SECRET),
      { name: "HMAC", hash: "SHA-256" }, false, ["sign"]);
    const esperado = hex(await crypto.subtle.sign("HMAC", chave,
      new TextEncoder().encode(`PUT\n${url.pathname}\n${ts}\n${h}`)));
    const dado = req.headers.get("X-Sig") || "";
    // comparacao em tempo constante
    let dif = dado.length ^ esperado.length;
    for (let i = 0; i < esperado.length; i++) dif |= (dado.charCodeAt(i) || 0) ^ esperado.charCodeAt(i);
    if (dif !== 0) return new Response("assinatura", { status: 403 });
    await env.REPORTS.put(`reports/${m[1]}/${m[2]}`, corpo);
    return new Response("ok");
  },
};
