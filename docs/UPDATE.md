# Atualização do Pi pela nuvem (Worker estático `leanos-pkg`; o bucket R2 é o plano B)

Alternativa ao `sd-install` para levar o LeanOS ao cartão: o PC **publica** um pacote assinado num bucket R2; o Pi
(app `update`, fases 2–4) baixa, confere, aplica, reinicia, roda `/testes.sh` e sobe o report.
O `sd-install.ps1` continua sendo a primeira gravação do cartão. Decisões: HTTP (o kernel não tem TLS) com **manifesto
assinado Ed25519** + SHA-256 por arquivo; update é um app comum; A/B com tryboot; publicação por script no PC.

## Estado
- Fase 1 (feita): `scripts\pkg-publish.ps1` / `pkg_publish.py` (empacota, assina, verifica, envia) e o Worker de report (`cloud\worker`).
- Fase 2 (feita): app `update` (`check` e `apply`, esta só em **staging**, não toca o cartão) + núcleo `updcore` (SHA-256, Ed25519, manifesto, HTTP).
- Fases 3–4 (pendentes): A/B com tryboot e troca no cartão; `update report` e o encadeamento reboot → testes → report.

## App `update` (fase 2)
```
update check [url=host[:porta]/prefixo]                  confere a assinatura e mostra o que mudaria (novos/alterados/iguais, bytes)
update apply [url=...] [stage=/dados/update]             baixa só o que mudou para o staging, conferindo SHA-256 enquanto grava
update apply stage=-                                     dry-run: baixa e confere sem gravar nada
```
- Servidor: `url=` ou a linha `url=host[:porta]/prefixo` em `/update.cfg`. Chave pública embutida (`cloud\pkg-sign.pub`); `pub=HEX` só para testes.
- Só aceita pacote **mais novo** que `/pacote.txt`. Manifesto com assinatura inválida, arquivo com tamanho/hash diferente, caminho
  com `..` ou contagem errada são recusados; o arquivo ruim é descartado (nunca fica no staging).
- Staging: `<stage>/blobs/<sha256>` (retoma o que já baixou), `manifest.txt`, `manifest.sig` e, por último, `pronto.txt`.
- Saída em linhas `OK`/`INFO`/`FALHA`/`RESULTADO update: ...`; sai com código 1 em falha.
- Núcleo testável no PC: `cargo test --manifest-path updcore/Cargo.toml --target x86_64-pc-windows-msvc`.
- Teste de ponta a ponta no QEMU: `.\scripts\qemu-update-test.ps1` (pacote de mentira assinado com a chave real, servido em
  127.0.0.1:8090; confere o pacote bom, o manifesto adulterado e o arquivo corrompido). O QEMU virt não tem disco, por isso usa `stage=-`.
- Para o app ir ao cartão precisa estar numa tecla do estúdio D6 (`d6-leanos-app.ps1 -App update` já pôs na página Testes 3) e o
  layout ser exportado por "Montar imagem" no painel.

## Teste na rede real do Pi: plano `update` (pacote próprio)
O Pi 500 tem **driver de rede validado** (`src/net/rp1_gem.rs`, pacote #0042, plano `rede` 14/14: link 1000 Mb/s, DHCP, ping,
TCP, DNS, GET HTTP; `docs/TESTES.md`) e a pilha `/lib/net` (smoltcp) que o `update` usa. Topologia de teste: Pi → switch
gigabit → roteador 10/100 → internet.
```
update selftest <pasta> [url=host[:porta]/prefixo]      autoteste do /testes: grava <pasta>/resultado.txt e info.txt
```
Contra o servidor real, **sem gravar nada no cartão** (`stage=-`; `forcar` trata o instalado como #0000 para sempre baixar):
placa/link/DHCP (tempo) → IP, gateway e servidor DNS → DNS + conexão (tempo) → `check` (manifesto assinado) → `apply` em
dry-run (todos os arquivos com SHA-256 conferido, bytes, tempo e KiB/s). **Sem cabo/DHCP/internet vira `MANUAL`, nunca `FALHA`.**
- Roteiro: `sdcard\files\testes\update\teste.sh`. Plano da rodada: `sdcard\planos\update.txt` (uma linha: `update url=... limite=90`).
- Pacote próprio, separado da campanha de áudio: `.\scripts\sd-stage.ps1 -Build -Plano update` troca só o `/testes/lista.txt`
  da imagem pelo `sdcard\planos\update.txt` (a lista do áudio, `sdcard\files\testes\lista.txt`, não é tocada). No Pi: `source /testes.sh`.
- Alvo: `http://leanos-pkg.sergio-leal.workers.dev` (pacote de teste #0001, sem modelos). No QEMU: `qemu-update-test.ps1` (caso "selftest").
- **C-01 (`docs/CONFORMIDADE.md`) corrigido:** o resultado gravado em `<stage>/ultimo.txt` citava `/dados/update` e o filtro de
  privacidade (`updcore::linha_proibida`) descartava a linha, deixando `ultimo_update:` vazio no relatório. Agora o texto diz "no
  staging" (teste `ultimo_update_sobrevive_ao_filtro`). Com `stage=-` o `ultimo.txt` não é gravado; esse caminho
  (`stage=/dados/update`, lido pelo `report-problema`) só se valida no Pi num `update apply` de verdade, fora deste plano.

## Regra de licenças: nenhum modelo NAM nem IR na nuvem
Decisão do usuário: o LeanOS **não disponibiliza** modelos NAM (`.nbn`/`.nam`/`.zip` de origem) nem respostas ao impulso
(`.nbi`/`.wav`) para download; cada pessoa traz os seus. Por isso:
- `pkg_publish.py` **exclui** do pacote: as extensões `.nbn .nbi .nam .wav .zip`; qualquer pasta `models/` ou `ir/` (em qualquer
  nível, sem distinguir maiúsculas); e a pasta `pb/` da raiz (pacote de demonstração com modelos, `sdcard\files\pb`).
  Lista explícita em `EXCLUIR_EXT`, `EXCLUIR_DIRS` e `EXCLUIR_RAIZ`.
- Rede de segurança: depois de montar o manifesto, `checar_sem_modelos` **falha a publicação** (e o `-Verify`) se algum
  arquivo proibido aparecer nele. Teste: `python -I scripts/test_pkg_publish.py`.
- O app `update` repete a regra (`updcore::proibido`): recusa um manifesto que liste modelo/IR, mesmo assinado, e nunca baixa um.
- O cartão **local** do usuário continua levando os modelos dele pelo `sd-stage`/`sd-install` (cópia própria, não distribuição);
  só o pacote da nuvem os exclui. Quem atualiza pelo `update` mantém os modelos que já tem no cartão (o app não os apaga: a
  fase 3 só troca o que está no manifesto).

## Regra: a nuvem atualiza SÓ o sistema, nunca dados
Decisão do usuário. Nunca criar, alterar, apagar nem sobrescrever: a partição exFAT `/dados` (testes, gravações), `/state` (estado
dos apps), modelos/IR/presets/pacotes do usuário, arquivos que ele criou em qualquer pasta, nem o Linux preservado no cartão.
**Lista de permissão** (não de exclusão), a mesma em `pkg_publish.py` (`sistema`) e no app (`updcore::sistema`):

| Caminho (relativo à raiz da FAT, minúsculo e exato) | O que é |
|---|---|
| `leanos.img`, `leanos-rig.img`, `config.txt`, `pacote.txt`, `leiame.txt`, `testes.sh` | kernel, boot e documentação do sistema |
| `bin/<nome>`, `lib/<nome>` (um nível) | apps e bibliotecas compartilhadas |
| `plugins/<nome>.plg` (um nível) | código dos plugins LOPS |
| `testes/**` | roteiros de teste do sistema (os resultados vão para `/dados`, que a nuvem não toca) |

- Qualquer entrada fora dela é **recusada**, mesmo com manifesto assinado: o `pkg_publish.py` não a põe no pacote (e a publicação
  falha se ela aparecer no manifesto) e o `update` recusa o manifesto inteiro (`Manifest::parse`). Ficam fora, só no cartão local:
  `rig/rig.txt`, `rig.cfg.exemplo` e os `*.sh` soltos da raiz (`carga.sh`, `lat.sh`, `lead*.sh`).
- `/dados/**`, `/state/**`, `autostart`, `update.cfg`, `init.sh`, o firmware/Linux (`start4.elf`, `*.dtb`, `config-linux.txt`, `cmdline.txt`,
  `overlays/`) e modelos/IR nunca casam. Para ampliar a lista é preciso editar os DOIS lados e os testes.
- **Remoção (fase 3):** só de arquivo de `bin/` ou `lib/` que um manifesto assinado anterior instalou e o novo não lista (o `update`
  guardará o manifesto instalado); nunca de arquivo que ninguém da nuvem instalou (um app que o usuário pôs em `bin/` fica).
- Testes: `python -I scripts/test_pkg_publish.py` e `cargo test --manifest-path updcore/Cargo.toml --target x86_64-pc-windows-msvc`
  (`so_o_sistema_lista_de_permissao`: manifesto com `dados/…`, `state/…`, Linux, caminho fora da lista etc. é recusado).

## Relatório de problema (`update report-problema`)
Ação **manual e explícita**; nada é automático e **nenhum dado sai do aparelho** (o envio pela rede ainda não existe).
```
update report-problema [salvar] [nota=texto livre até o fim da linha]
```
Sem `salvar` só **mostra** o texto exato na tela (e diz que nada foi gravado). Com `salvar` grava em
`/dados/relatorios/AAAAMMDD-HHMMSS.txt` (partição DADOS), para a pessoa anexar onde quiser (por exemplo uma issue no GitHub).
Campos, exatamente estes:
```
leanos-relatorio 1
gerado: AAAA-MM-DD HH:MM:SS           hora do relógio do sistema
pacote: #0141 (commit f7ef02f)        de /pacote.txt ("desconhecido" se não houver)
hardware:                             o `info` do sistema: placa (Pi 500), CPU, RAM, tela, firmware
usb:                                  dispositivos USB detectados (nome e IDs), um por linha
ultimo_update: RESULTADO update: ...  a última execução do `update` (guardada em <stage>/ultimo.txt)
nota: <texto digitado pela pessoa, até 200 caracteres>
log (ultimas linhas do kernel, filtradas):   até 40 linhas do dmesg
```
Privacidade (`updcore::redigir`, com teste): **nunca** entram modelos, IR, gravações nem nada de `/dados` e `/state` (linhas que os
citam são descartadas), número de série (linhas com "serial", "serie" ou "s/n" são descartadas), nem endereços MAC e IPv4 (viram
`<mac>`/`<ip>`, também na nota). Teste: `cargo test` do updcore (`relatorio_nao_vaza_identificadores`) e a seção "relatorio de
problema" do `qemu-update-test.ps1` (confere o formato e que `salvar` sem disco falha com mensagem clara e não envia nada).
O envio ao bucket (Worker com HMAC) e o report de status da atualização (**desligado por padrão**, só com `report=on` no
`/update.cfg`, enviando apenas número do pacote, resultado e versão do protocolo) ficam para a fase 4.

## Infraestrutura criada na Cloudflare (conta do leanos.dev)
Estado em 2026-12-03. **Custo: US$ 0** (plano gratuito; nada pediu cartão).
| Item | Tipo | Para que serve | Como desfazer |
|---|---|---|---|
| `leanos-pkg` | Worker só de arquivos estáticos (`cloud\pkgsite`) | serve os pacotes por **HTTP puro**: `http://leanos-pkg.sergio-leal.workers.dev/latest/manifest.txt` e `/blobs/<sha256>` | `npx wrangler@4 delete --name leanos-pkg` |
| `sergio-leal.workers.dev` | subdomínio workers.dev da conta (criado no primeiro deploy) | host dos Workers acima | painel: Workers & Pages > Settings > Subdomain (renomear/remover) |
- **Por que não R2 nem `pkg.leanos.dev`:** o R2 não está ativo na conta (`code 10042`: ativar exige o painel e, em geral, forma de pagamento) e a zona
  `leanos.dev` redireciona HTTP→HTTPS (verificado: `301` no apex e no www); desligar isso só para o host de download exige uma
  Configuration Rule, que o login do `wrangler` (zona só leitura) não cria. O `workers.dev` responde por HTTP puro (verificado:
  `200` em `http://`), então serve ao kernel sem TLS e **sem tocar no site**. Plano B quando a pessoa quiser: ativar o R2 + Configuration Rule em
  `pkg.leanos.dev` (o `pkg_publish.py publish` já envia ao R2 por SigV4).
- Publicar: `.\scripts\pkg-publish.ps1 -Site` (exporta para `cloud\pkgsite\public`, guarda os 2 pacotes mais novos e faz `wrangler deploy`).
  O `public\` é gerado (fora do git). **Agora o site tem só um pacote de TESTE (#0001, 4 arquivos de 73 KB, sem modelos)**, assinado com a chave real.
- Teste contra o domínio real: `qemu-test.ps1 -Board virt -Features demo_update_nuvem -Net` (`update apply stage=-`): assinatura OK, 4 arquivos baixados e
  conferidos por HTTP (73 KB em ~0,9 s no QEMU).
- O Worker de report (envio de relatórios) **não foi criado**: o app ainda não envia nada (fase 4, desligado por padrão). Quando for, usará KV (grátis) no
  lugar do R2.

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
> Caminho atual: `.\scripts\pkg-publish.ps1 -Site` (exporta com poda e faz `wrangler deploy` do Worker estático `leanos-pkg`, HTTP puro em workers.dev). O envio ao bucket R2 abaixo é o plano B (o R2 não está ativo na conta).

> **Estado de validação:** o `update` foi validado **no Pi 500 em dry-run** (pacote #0165, plano `update`, `out	estes61203-202700`): `update selftest` OK 4/4 contra o Worker real (gem-rp1 link 1000 Mb/s; DHCP 10,5 s; DNS+conexão 24 ms; manifesto Ed25519 do #0001 em 1,3 s; 4 arquivos/73.027 B com SHA-256 conferido em 3,8 s; total 18,3 s; nada gravado). Ainda **não** exercitado no Pi: `apply` com `stage=/dados/update` (grava no DADOS; relatório `ultimo_update`, C-01) e a troca no cartão (fase 3).

### Medidas do Pi e leitura (#0165)
- **18 KiB/s não é vazão de link:** o roteador 10/100 já daria ~1 MB/s e o tempo por arquivo (~0,95 s) é quase igual ao do manifesto (~1,3 s para ~1 KB). Domina o custo **fixo por requisição** (cada GET abre uma conexão HTTP/1.0: TCP + latência do Worker + `yield_now`/poll), não os bytes. No QEMU o mesmo download leva ~0,9 s. Causa **não separada**: falta medir por GET o tempo até a conexão, até o primeiro byte e do corpo (e, no manifesto, o custo da verificação Ed25519 no A76). Não há indício de defeito no `/lib/net`; para 73 KB é aceitável, mas para pacotes reais (dezenas de MB) precisa ser medido antes da fase 3 (conexão reaproveitada/`Connection: keep-alive`, leitura em blocos maiores, janela TCP).
- **DHCP 10,5 s:** medido desde `Net::open`, inclui a autonegociação do link (gigabit) e o DHCP; aceitável para um teste que roda uma vez, sem efeito no `update`. Comparar com o `dhcp` do plano `rede` para ver se o link ou o DHCP domina.

### Etapa 1 da fase 3: `apply` real no staging (`selftest ... grava`)
`update selftest <pasta> url=... grava` faz, depois do dry-run, um `apply` **real** em `stage=/dados/update` (partição DADOS; a FAT
do cartão **não** é tocada) e confere: arquivos gravados com SHA-256, `pronto.txt`, `ultimo.txt` passando pelo filtro de privacidade
(`ultimo_update_c01`, o C-01) e a **retomada** (um segundo `apply` não baixa nada). O selftest também registra o tempo por GET
(`latencia_por_get`: conexão / 1º byte / corpo) e da verificação Ed25519 (`manifesto_gets`). Plano: `sdcard\planos\update.txt`
(`update url=... grava limite=120`). O QEMU virt não tem disco, então esse caminho só se valida no Pi.

### Etapa 2a da fase 3: prova inofensiva do `tryboot` (`update tryboot-teste`)
Aprovação do usuário (2026-12-04) para a fase 3 inteira, com a regra nova no `CLAUDE.md`. Mecanismo (fontes: documentação do
`config.txt` do Raspberry Pi e o tag de mailbox `0x00038064` SET_REBOOT_FLAGS): com o flag `tryboot` ligado o firmware do Pi 5/500
lê **`tryboot.txt` em vez de `config.txt`** (e o filtro `[tryboot]` fica ativo); o flag vale **um boot só** e some num corte de
energia. O kernel agora liga o flag (`drivers::mailbox::set_reboot_flags`, `SYS_REBOOT` modo 2, `ulib::reboot_tryboot()`) e sabe se o
boot atual veio em tryboot (`/chosen/bootloader/tryboot` do device tree; linha `Tryboot   :` do `sysinfo`).
Prova **sem risco** (mesmo kernel): rodada 1 grava `/tryboot.txt` = cópia do `config.txt` + comentário e reinicia com o flag; rodada
2 (`source /testes.sh` de novo) confere `Tryboot: sim`, apaga o `/tryboot.txt`. Se o flag não pegar, a rodada 2 diz `FALHA`.
Sessão `update_tryboot` (último item do plano `update`). **Ainda não** troca kernel nem mexe no `config.txt`.
Desenho da etapa 2b (só depois da 2a passar no Pi): `leanos-novo.img` + `tryboot.txt` apontando para ele; o kernel novo, ao subir
com tryboot e achar `pendente.txt`, confirma e só então instala `bin/`/`lib/` (por manifesto assinado, escrita em arquivo temporário +
rename) e promove `leanos-novo.img`→`leanos.img` (guardando `leanos-ant.img`); sem confirmar (travou/cortou a energia) o boot normal
usa o `config.txt` antigo, intacto. Risco residual documentado: queda de energia exatamente durante a promoção.

### O que falta para a fase 3
1. `update apply` real com `stage=/dados/update` no Pi (valida gravação no exFAT, retomada, `pronto.txt`, `ultimo.txt` e o `ultimo_update` do relatório, C-01), com pacote de teste sem modelos.
2. Medir a vazão por fase (acima) e, se preciso, keep-alive/blocos maiores.
3. Instalador no cartão: gravar a partição FAT só a partir de staging **completo e já verificado**, com A/B (`tryboot` do firmware do Pi) e volta automática se o boot novo não confirmar; remoção só de `bin/`/`lib/` instalados por manifesto assinado anterior; guardar o manifesto instalado.
4. Isso muda a regra "só `sd-install.ps1` grava no cartão": **exige aprovação explícita do usuário** e atualização do `CLAUDE.md`. Nada da fase 3 começa sem esse ok.
5. Fase 4 (report) segue desligada por padrão.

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
