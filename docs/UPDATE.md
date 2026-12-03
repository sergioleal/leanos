# Atualização do Pi pela nuvem (bucket Cloudflare R2)

Alternativa ao `sd-install` para levar o LeanOS ao cartão: o PC **publica** um pacote assinado num bucket R2; o Pi
(app `update`, fases 2–4) baixa, confere, aplica, reinicia, roda `/testes.sh` e sobe o report.
O `sd-install.ps1` continua sendo a primeira gravação do cartão. Decisões: HTTP (o kernel não tem TLS) com **manifesto
assinado Ed25519** + SHA-256 por arquivo; update é um app comum; A/B com tryboot; publicação por script no PC.

## Estado
- Fase 1 (feita): `scripts\pkg-publish.ps1` / `pkg_publish.py` (empacota, assina, verifica, envia) e o Worker de report (`cloud\worker`).
- Fases 2–4 (pendentes): app `update` (check/apply/report), A/B com tryboot, encadeamento reboot → testes → report.

## Formato no bucket
```
blobs/<sha256>                     cada arquivo do pacote (por conteúdo: o que não mudou não é reenviado)
pkg/<NNNN>/manifest.txt  .sig      manifesto e assinatura (64 bytes em hexa)
latest/manifest.txt      .sig      cópia do pacote mais novo, enviada POR ÚLTIMO
```
`manifest.txt` (texto, fácil de ler no kernel):
```
leanos-pkg 1
pacote 136
commit a8191df
data 2026-12-03T12:37:13Z
arquivos 104
arquivo <sha256> <tamanho> <caminho/com/barras>
```
O Pi só aceita o manifesto se a assinatura bater com a chave pública (`cloud\pkg-sign.pub`, embutida no app) e só aplica
um pacote de número **maior** que o de `/pacote.txt` (evita downgrade por repetição de um manifesto antigo).
`MANIFEST.txt` (legível) fica fora do pacote.

## Uso no PC
```
.\scripts\sd-stage.ps1 -Build            # monta out\sdroot (como sempre)
.\scripts\pkg-publish.ps1 -Keygen        # uma vez: chave privada em %USERPROFILE%\.leanos\pkg-sign.key (fora do git)
.\scripts\pkg-publish.ps1 -DryRun        # gera/assina out\pkg sem enviar
.\scripts\pkg-publish.ps1 -Verify        # confere assinatura e hashes
.\scripts\pkg-publish.ps1                # envia ao bucket (só quando o usuário mandar: publica na internet)
```
Credenciais do R2 em `%USERPROFILE%\.leanos\cloud.json` (fora do git; token S3 do R2 com escrita no bucket):
```json
{ "account_id": "...", "bucket": "leanos", "access_key_id": "...", "secret_access_key": "..." }
```
**A chave privada decide o que o Pi instala: guarde fora do git e faça backup.** Trocar a chave exige regravar a pública em todo Pi.

## Download pelo Pi
O bucket é servido, somente leitura, por um domínio no Cloudflare **com HTTP liberado** (sem "Always Use HTTPS" nessa
zona/regra), por exemplo `http://pkg.SEUDOMINIO/latest/manifest.txt` e `/blobs/<sha256>`. A integridade vem da assinatura e
dos hashes, não do transporte.

## Upload do report (Worker `cloud\worker`)
`PUT /report/<pacote>/<nome>` com `X-Ts` (segundos Unix, janela de 300 s) e `X-Sig` = HMAC-SHA256 hexa do segredo sobre
`"PUT\n<caminho>\n<X-Ts>\n<sha256 do corpo>"`. Grava em `reports/<pacote>/<nome>` no R2; limite de 256 KiB por arquivo.
Publicar: `cd cloud\worker; npx wrangler secret put REPORT_SECRET; npx wrangler deploy`, e ligar a rota `/report/*` ao domínio.
Limite conhecido: sem TLS o report trafega em claro (o HMAC impede forjar/alterar, não esconde).
