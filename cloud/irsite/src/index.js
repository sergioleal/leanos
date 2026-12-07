// Worker do navegador de IRs hospedado: SO METADADOS (nenhum audio, nenhuma rota que leia WAV).
// Sem token valido toda resposta (menos a pagina do campo de token e o robots.txt) e 401 vazio e identico.
// Os dados ficam no KV (chave "data"), nunca em asset publico nem no HTML/JS; a interface so e entregue com o token.
import { UI } from './ui.js';

const SHELL = `<!doctype html><html lang="pt-BR"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="robots" content="noindex,nofollow,noarchive"><title>Acesso</title>
<style>body{margin:0;min-height:100vh;display:flex;align-items:center;justify-content:center;background:#15171a;color:#dde;font:14px system-ui,sans-serif}
form{display:flex;gap:8px}input,button{background:#2a2f36;color:#dde;border:1px solid #444;border-radius:4px;padding:8px 10px;font:inherit}button{cursor:pointer}</style></head>
<body><form id="f"><input id="t" type="password" autocomplete="off" autofocus><button>entrar</button></form>
<script>
(function(){
 var f=document.getElementById('f'),t=document.getElementById('t');
 async function go(tok){
  try{
   var r=await fetch('/a',{headers:{Authorization:'Bearer '+tok},cache:'no-store'});
   if(r.status!==200){localStorage.removeItem('irtk');return false}
   var a=await r.json(),d=await fetch('/d',{headers:{Authorization:'Bearer '+tok},cache:'no-store'});
   if(d.status!==200){localStorage.removeItem('irtk');return false}
   window.__D=await d.json();localStorage.setItem('irtk',tok);
   document.head.insertAdjacentHTML('beforeend','<style>'+a.style+'</style>');
   document.title='IRs';document.body.removeAttribute('style');document.body.style.display='block';document.body.innerHTML=a.body;
   var s=document.createElement('script');s.text=a.js;document.body.appendChild(s);return true
  }catch(e){return false}
 }
 f.onsubmit=async function(e){e.preventDefault();var v=t.value.trim();if(!v)return;t.value='';if(!(await go(v))){t.focus()}};
 var k=localStorage.getItem('irtk');if(k)go(k);
})();
</script></body></html>`;

const enc = new TextEncoder();
const VAZIO = () => new Response(null, { status: 401, headers: { 'Cache-Control': 'no-store', 'X-Robots-Tag': 'noindex' } });
const sleep = ms => new Promise(r => setTimeout(r, ms));

async function digest(s) { return new Uint8Array(await crypto.subtle.digest('SHA-256', enc.encode(s))); }

// comparacao em tempo constante: compara os SHA-256 (tamanho fixo) com timingSafeEqual
async function tokenOk(dado, esperado) {
  if (!esperado || esperado.length < 32) return false;
  const a = await digest(dado), b = await digest(esperado);
  return crypto.subtle.timingSafeEqual(a, b);
}

export default {
  async fetch(req, env) {
    const url = new URL(req.url);
    const m = req.method;
    if (m === 'GET' && url.pathname === '/robots.txt')
      return new Response('User-agent: *\nDisallow: /\n', { headers: { 'Content-Type': 'text/plain', 'Cache-Control': 'no-store', 'X-Robots-Tag': 'noindex' } });
    if ((m === 'GET' || m === 'HEAD') && url.pathname === '/')
      return new Response(m === 'HEAD' ? null : SHELL, { headers: { 'Content-Type': 'text/html; charset=utf-8', 'Cache-Control': 'no-store', 'X-Robots-Tag': 'noindex, nofollow, noarchive' } });
    if (m !== 'GET' || (url.pathname !== '/a' && url.pathname !== '/d')) return VAZIO();

    // limite de tentativas por IP: 8 falhas em 15 min bloqueiam (mesmo 401 vazio); cada falha espera 1 s
    const ip = req.headers.get('CF-Connecting-IP') || 'x';
    const rk = 'rl:' + btoa(String.fromCharCode(...(await digest(ip)).slice(0, 9)));
    const falhas = parseInt((await env.DADOS.get(rk)) || '0', 10);
    const auth = req.headers.get('Authorization') || '';
    const tok = auth.startsWith('Bearer ') ? auth.slice(7) : '';
    const ok = falhas < 8 && tok.length > 0 && tok.length <= 256 && (await tokenOk(tok, env.TOKEN));
    if (!ok) {
      if (falhas < 8) await env.DADOS.put(rk, String(falhas + 1), { expirationTtl: 900 });
      await sleep(1000);
      return VAZIO();
    }
    const h = { 'Cache-Control': 'no-store', 'X-Robots-Tag': 'noindex', 'Content-Type': 'application/json; charset=utf-8' };
    if (url.pathname === '/a') return new Response(JSON.stringify(UI), { headers: h });
    const dados = await env.DADOS.get('data', 'stream');
    if (!dados) return VAZIO();
    return new Response(dados, { headers: h });
  },
};
