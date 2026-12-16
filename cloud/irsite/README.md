# irsite: navegador de IRs hospedado (so metadados)

Publicado em ir.sergioleal.org (Worker `ir-site`). Sem token valido toda rota (menos a entrada e o robots.txt) responde 401 vazio; os
dados ficam no KV `DADOS`, nunca em asset publico. Deploy: `.\deploy.ps1` (o usuario, com o wrangler logado). Token em `out\ir_token.txt`
(fora do git).

## robots.txt (observado em 2026-12-06 16:04)
O `/robots.txt` servido na zona tem o bloco gerenciado da Cloudflare (`User-agent: *` com `Allow: /`, mais bloqueios de crawlers de IA)
e, depois, o `Disallow: /` do Worker. Para `*` os dois grupos se somam e `Allow: /` e `Disallow: /` empatam (crawlers como o Google
dao vitoria ao Allow). Hipotese: isso permite o rastreio da pagina de entrada, que nao tem nada alem do campo de token e envia
`X-Robots-Tag: noindex, nofollow, noarchive` e `<meta name="robots">`; a indexacao continua barrada pelo noindex e os dados pelo token.
Para o robots do Worker valer sozinho: no painel da Cloudflare, desligar "Managed robots.txt" da zona sergioleal.org (so o dono da conta).
