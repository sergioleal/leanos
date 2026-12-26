# Atualização do Pi pela nuvem (Worker estático `leanos-pkg`; o bucket R2 é o plano B)

Alternativa ao `sd-install` para levar o LeanOS ao cartão: o PC **publica** um pacote assinado num bucket R2; o Pi
(app `update`, fases 2–4) baixa, confere, aplica, reinicia, roda `/testes.sh` e sobe o report.
O `sd-install.ps1` continua sendo a primeira gravação do cartão. Decisões: HTTP (o kernel não tem TLS) com **manifesto
assinado Ed25519** + SHA-256 por arquivo; update é um app comum; A/B com tryboot; publicação por script no PC.

## Estado
- Fase 1 (feita): `scripts\pkg-publish.ps1` / `pkg_publish.py` (empacota, assina, verifica, envia) e o Worker de report (`cloud\worker`).
- Fase 2 (feita): app `update` (`check` e `apply`, esta só em **staging**, não toca o cartão) + núcleo `updcore` (SHA-256, Ed25519, manifesto, HTTP).
- Fase 3 (código pronto, falta validar no Pi): A/B com tryboot e troca no cartão. Fase 4 (código pronto, Worker não publicado): `update report` opcional e desligado por padrão.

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
- O app `update` vai ao cartão pelo `apps.txt` das sessões `update*` (`sdcardiles	estespps.txt`, ver `docs/TESTES.md` regra 6), sem tecla no estúdio D6.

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
### Etapa 2b da fase 3: A/B do kernel com `tryboot` e volta automática (código pronto; falta validar no Pi)
Estado (2026-12-04): a 2a passou no Pi (#0177: `Tryboot: sim`, FAT intocada). Implementado e testado no PC; **nada disso rodou no Pi ainda**.

**Regra de ouro:** nenhum arquivo que o firmware lê é sobrescrito no lugar. Dois slots de kernel na FAT: **A** = `/leanos.img`
(o de sempre) e **B** = `/leanos-b.img`. O `config.txt` é fixo e termina com `include slot.txt` (o `kernel=leanos.img` fica antes,
é o padrão = A). O slot ativo é decidido por **um arquivo pequeno**: `/slot.txt` ausente = A; com `kernel=leanos-b.img` (e
`cmdline=slot-b.txt`) = B. Trocar de slot é criar ou apagar esse arquivo (uma operação de diretório). Só o slot **inativo** é regravado.
O kernel sabe qual slot subiu pela linha de comando que o firmware passa (`cmdline=slot-b.txt` → `leanos_slot=b`; linha `Bootargs` do `sysinfo`).

Fluxo (`updcore::ab`, testado com FAT simulada): 1) `update install` (apelido `instalar`) confere o staging (assinatura Ed25519 do manifesto **e**
SHA-256 de cada arquivo), grava o kernel novo no slot inativo **relendo e conferindo o hash**, cria `/pendente.txt` (`pacote`, `alvo`,
`fase tentando`) e `/tryboot.txt` (cópia do `config.txt` + `kernel=<slot novo>` + `cmdline=`), e reinicia com o flag tryboot
(vale **um boot**). 2) O kernel, ao subir com `/pendente.txt`, roda `update ab-boot` em segundo plano (`src/main.rs`): se subiu em
tryboot **no slot novo**, confirma (cria/apaga `slot.txt`, `fase instalando`, apaga `tryboot.txt`) e instala `bin/`, `lib/`, plugins e
testes do staging por arquivo temporário (`<arq>.novo` conferido por SHA-256 + apagar + renomear), `bin/update` por último,
remove só de `bin/` e `lib/` o que um manifesto **anterior assinado** instalou e o novo não tem, guarda `/instalado.txt`+`.sig` e
por fim `/pacote.txt`. 3) **Volta automática:** se o kernel novo não confirma (trava, reinicia, o firmware ignora o flag, queda de
energia), o próximo boot é normal, usa o slot antigo (intocado), e `ab-boot` apaga `pendente.txt`/`tryboot.txt`/slot novo e registra
`VOLTOU` em `ultimo.txt`. Se o kernel do pacote é igual ao que roda, os arquivos são instalados direto, sem reiniciar.
`config.txt` e `leanos-rig.img` **nunca** são trocados pelo `update` (só o PC grava o `config.txt`: não há troca atômica dele).

Provas no PC (`cargo test --manifest-path updcore/Cargo.toml --target x86_64-pc-windows-msvc ab::`, também dentro de
`scripts/qemu-update-test.ps1`, porque o QEMU virt não tem disco): caminho de sucesso A→B→A, **kernel ruim volta ao antigo**, tryboot que
subiu no slot errado, config sem `include`, cópia corrompida, e **queda de energia cortada em cada operação de escrita** (0..39) com
kernel bom e com kernel ruim: em todos os cortes o cartão continua com kernel completo para o firmware subir e o estado final é
"tudo antigo" ou "kernel novo + apps novos". Premissa a confirmar no Pi: criar/apagar arquivo pequeno na FAT é tudo-ou-nada.

Riscos que sobram (nenhum deixa o cartão sem boot): (a) entre apagar e renomear um app em `bin/` ele some por instantes (retoma do
`.novo` no boot seguinte; se for o próprio `bin/update` cortado nessa janela, regrave pelo PC); (b) o firmware pode não honrar
`include` — por isso o **pré-teste inofensivo** abaixo, antes de qualquer `config.txt` com `include` ir ao cartão.
**Pendente com o PC:** `sd-install.ps1` precisa apagar do cartão `slot.txt`, `slot-*.txt`, `pendente.txt`, `tryboot.txt` e
`leanos-b.img` ao gravar um pacote (senão um slot B ativo esconderia o kernel gravado pelo PC no A); ainda não alterei o script.

Pacotes de teste para o Pi (nenhum monta sozinho; o usuário grava):
1. `-Plano update_ab1` (sessão `update_ab_include`, 4 rodadas, inofensivo, config.txt intacto; 3 variantes de `/tryboot.txt`: `cmdline=` direto, `include` existente, `include` ausente).
   **Medido no Pi real:** #0183 (buffer de bootargs 96 B) FALHA 1/3; #0185 (buffer 512 B, 57166a4) OK 3/3: nas variantes 1 e 2 `leanos_slot=t` chegou ao kernel em tryboot, na 3 o boot veio em tryboot.
   Hipótese sustentada pela inversão: o #0183 falhou por truncamento (o firmware põe ~90 B de padrões antes do `cmdline=`). Ainda não testado: slot B real, troca de kernel.
2. `-Plano update_ab2` (sessão `update_ab_ciclo`, 5 rodadas): usa `sdcard/planos/update_ab2.config.txt` (config.txt + `include slot.txt`) e faz o ciclo
   A→B→A com o **mesmo kernel** nos dois slots, confirmando por `Bootargs` e `Tryboot` a cada boot. Só depois do 1 passar.
3. Troca real: `update apply` (baixa) + `update install`, com um pacote publicado de teste cujo kernel difere.

### Fase 4: status anônimo opcional (`update report`), DESLIGADO por padrão (código pronto; Worker não publicado)
O que sai, e só se o usuário ligar (linha `report=on` em `/update.cfg`, com `report_url=host` do Worker de status): **um GET
`s/<protocolo>/<pacote>/<resultado>`**, por exemplo `s/1/0177/OK`: versão do protocolo (`1`), número do pacote e resultado (`OK`,
`FALHA`, `VOLTOU`, `PARCIAL`). **Nada mais**: sem IP/MAC/serial, hardware, log, caminhos, nota nem dados do usuário (o caminho é
montado só de número e resultado: `updcore::status`, com teste). Desligado, o app **não abre rede nem conecta**: só imprime
`[report] desligado`. É chamado sozinho no fim de uma atualização (`ab-boot`/`instalar`) e à mão com `update report` (usa a última
linha de `<stage>/ultimo.txt`, ou `pacote=N resultado=X`). O relatório de problema (`report-problema`) continua separado e **nunca** é enviado sozinho.
Worker `cloud/status` (Cloudflare Workers + KV, HTTP puro porque o kernel não tem TLS): só aceita `GET /s/1/NNNN/<resultado>`; grava
dois contadores (por pacote+resultado e do dia), **não guarda IP, cabeçalhos nem corpo**; cota `CAP_DIA` (400 por dia no total, 429
depois: o KV grátis aceita 1000 gravações por dia). Testado: no PC com `node` (cota, rotas inválidas, método) e no QEMU
(`qemu-update-test.ps1`: com o report desligado **nenhum** GET `/s/` chega ao servidor; ligado chega exatamente `GET /s/1/0900/OK`).
Para publicar (decisão do usuário, cria recurso na Cloudflare): `cd cloud\status; npx wrangler kv namespace create STATUS`, colar o id
no `wrangler.toml`, `npx wrangler deploy`. Limite conhecido: sem TLS o status viaja em claro (é só um contador público de pacote e resultado).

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

## Teste da atualização real: numeração #0251 e canal de retorno (2026-12-05)
- Os pacotes de teste da atualização real saem do worktree `os-upd` (branch `semente2`) com numeração ALTA: `real1` = **#0251** e `ruim` = #0252
  (o cartão estava em #0199; um placeholder em `historico\pacotes\p0249.txt` reserva a faixa). Depois do teste o cartão fica com
  `/pacote.txt` = #0251: **a main precisa passar de #0251 antes de depender do update por versão** (o app só instala pacote mais novo que o do cartão).
- Procedimento no Pi (cartão-semente, sem o comando `real`): rodada de sucesso (#0251, marca=real1) = `update apply`, `update instalar` (o app semente do cartão só conhece este nome; de pacotes novos em diante vale `update install`), e depois do boot
  `update real /dados/testes/update_real marca=real1 conferir`; rodada de falha (#0252, marca=ruim; com o app novo) = `update real /dados/testes/update_real marca=ruim`,
  desligar e ligar o Pi, mesmo comando de novo. Todo resultado e decisão vão para `/dados/update/progresso-acum.txt` e `<pasta>/progresso.txt`.
- Canal de retorno de logs (`cloud/retorno`, `scripts\cf-log.ps1`): `retorno=on` + `retorno_url=` no `/update.cfg` e a chave de escrita em
  `/retorno.key` (só no cartão dos pacotes de teste, fora do git e fora do pacote publicado). Envia só `.txt`/`.log` filtrados, por HTTP com HMAC.

## Atualizar e coletar sem cartão (2026-12-15)
Objetivo: parar de levar o cartão SD entre o Pi e o PC. Nada de serviço novo: só o app `update` (dois comandos) e os scripts do PC.
O escopo do SO não muda (IO → cadeia LOPS → IO); isto é só o caminho de entrega do pacote de teste e do retorno dos resultados.

| Passo | Onde | Comando | O que faz |
|---|---|---|---|
| 1. Atualizar | PC | `.\scripts\pkg-atualizar.ps1 -Build [-Plano x]` | `sd-stage -Build` (monta `out\sdroot`) → recusa número ≤ ao já publicado → assina e confere (`-DryRun`, `-Verify`, sem modelo/IR/chave/state) → `pkg-publish -Site` (wrangler) → confere no site o manifesto e o kernel publicados. `-DryRun` para antes de publicar |
| 2. Aplicar | Pi | `update auto` | `apply` + `install`: baixa só o que mudou, confere assinatura Ed25519 e SHA-256, grava o kernel no slot B e reinicia em tryboot; o boot novo confirma (ou volta sozinho). Sem pacote mais novo: "em dia", sem reiniciar |
| 3. Testar | Pi | (automático) | o `/init.sh` roda o plano uma vez por pacote; ao fim o `/testes.sh` chama `update coletar` (só com `/retorno.key`) |
| 4. Coletar | PC | `.\scripts\coletar-remoto.ps1 -Esperar 3600` | espera o Pi mandar, baixa e desfaz em `out\testes\AAAAMMDD-HHMMSS\<sessão>\resultado.txt…` (mesmo layout do `testes-colher.ps1`, mais `update_dados\`), com `coleta-remota.txt` (pacotes, arquivos, o que faltou) |

### `update coletar [dir=/dados/testes] [retorno_url=host[/prefixo]]`
- Varre `dir` (até 4 níveis; pastas `.ant` ficam fora) e `/dados/update` (vai como `update_dados/`). Só `.txt`/`.log` em minúsculas (`retorno_nome_ok`), pelo mesmo filtro do retorno de logs
  (sem SSID/senha/modelo/IR; IP e MAC trocados; byte de controle vira `?`, senão o Worker recusa o pacote inteiro). Nenhum `.nbn`, `.wav`, chave ou `/state`.
- Empacota em `colheita-NN.txt` de até 60 KiB (linha `@@@ <caminho> <bytes>` + exatamente esses bytes). **Os vereditos vão primeiro** (`resultado.txt`, `quando.txt`, `parcial.txt`, `resumo.txt`, `colheita.txt`): se o Worker cortar por limite, o que falta é só detalhe.
  Arquivo maior que 48 KiB manda o FINAL (é onde está o veredito). Até 40 pacotes e 10 min por coleta.
- Comando explícito: não exige `retorno=on`, exige `/retorno.key` (só no cartão de testes). URL: `retorno_url=` no comando ou no `/update.cfg`; padrão `leanos-retorno.sergio-leal.workers.dev`.
- Chave só em `/retorno.key`. O modo `demo chave=<teste>` existe só para o QEMU (sem disco) e usa arquivos sintéticos.
- Worker de retorno: o limite por pacote subiu de 256 KiB para 3 MiB (`cloud/retorno/src/index.js`) — **precisa de `cd cloud\retorno; npx wrangler deploy`** (com o limite antigo a coleta chega até 256 KiB, vereditos primeiro).

### O "nao enviado (15 s)" do retorno de logs
Hipóteses (dado medido é dado; o resto é hipótese):

| | Sustenta | Refutaria | Teste |
|---|---|---|---|
| **H1** o laço de resposta do `http_req` só saía quando o servidor fechava a conexão; um `200` já recebido, com a conexão aberta, virava erro e o arquivo já estava no Worker | no QEMU, contra um Worker falso que responde `200 Content-Length` e mantém a conexão: código antigo `FALHOU apos 15030 ms: o servidor nao respondeu (15 s)` com o arquivo gravado; código novo `HTTP 200 em 9–43 ms` | o Worker real fechar sempre a conexão (então H1 não explica o Pi) | `scripts\qemu-coleta-test.ps1`; no Pi: `[retorno] ... HTTP 200 em N ms` no `progresso-acum.txt` |
| **H2** depois de uma conexão fechada pelo servidor, o PRÓXIMO pedido pode não receber resposta | no QEMU, um `GET /tam` logo após o servidor fechar sem responder ficou 15 s sem resposta (o servidor registrou o `200`) | o mesmo pedido responder em < 1 s | por isso o envio **reenvia o mesmo PUT** (idempotente, até 3 vezes, 1,5 s entre elas) em vez de consultar `/tam` |

Correção no app: a resposta é aceita assim que cabeçalho + `Content-Length` completam; sem `Content-Length` e sem fechamento, vale o cabeçalho válido já recebido; falha de rede reenvia. A causa exata no Pi real fica em aberto até uma coleta de verdade (o `progresso-acum.txt` agora diz cada PUT, o status e o tempo).

### Prova (2026-12-15)
- QEMU: `scripts\qemu-coleta-test.ps1` (chamado por `qemu-update-test.ps1`): 5/5 arquivos em 2 pacotes, `200` com conexão aberta aceito em ms, resposta perdida (Worker grava e fecha sem responder) → reenvio e `OK`, byte de controle e IP/MAC tratados, arquivo de 120 000 B limitado a 48 KiB, volta ao PC pelo `coletar-remoto.ps1` no layout do `testes-colher.ps1`, segunda chamada = "nada novo".
- `pkg-atualizar.ps1 -SemStage -DryRun` com um `out\sdroot` sintético: monta/assina/confere e para antes de publicar (a publicação e a conferência no site não foram executadas).
- **Não provado no Pi real**: `update auto` (compõe `apply` + `install`, ambos já provados no Pi em 2026-12-11), o `update coletar` com disco exFAT e a rede real, e a chamada no fim do `/testes.sh`.

## Autoboot, canal de teste e rede graciosa (2026-12-16)

- **`update autoboot`** (primeira linha de rede do `/testes.sh`): só age com `auto=on` no `/update.cfg`; baixa e instala o pacote mais novo do canal (privado de teste, URL no `/update.cfg` que o `sd-stage` copia de `~\.leanos\update.cfg.cartao`, fora do git). "Em dia" termina com código 0 sem olhar o staging. Pacote já tentado e não confirmado não se repete (`/dados/update/auto-tentado.txt`). Instalação do kernel continua A/B (`tryboot`) e só de staging verificado (Ed25519 + SHA-256).
- **Rede graciosa (decisão do usuário, 2026-12-16):** com `auto=on` e `retorno=on`, nenhuma falha de rede/update pode impedir o `/testes.sh` nem derrubar o kernel.
  - `autoboot` tem orçamento TOTAL de rede de **60 s** (`prazo=N` muda): Ethernet/DHCP/DNS, conexão, manifesto e download. Estourou ou falhou: linha `update: <passo> FALHOU (<causa>), seguindo sem rede` e **código 0**. O que já foi baixado fica no staging (retomada no próximo boot). A instalação local (hash, cópia, A/B) não conta no prazo.
  - `update coletar prazo=60` (fim do `/testes.sh`): mesmo orçamento e mesma linha; código 0.
  - Rede de segurança no shell: `timeout 150 update autoboot` e `timeout 90 update coletar prazo=60` cortam um app preso numa chamada do kernel.
  - Cada passo imprime `[hh:mm:ss] ...` na tela; os tempos de rede vão para `/dados/update/progresso-acum.txt`.
- **Falta de memória virou erro (#0306):** `read_chain` (FAT) e `le_cadeia` (exFAT) reservam o tamanho exato com `try_reserve_exact`. Antes a capacidade do `Vec` dobrava e um kernel de 9,1 MB pedia 16 MiB contíguos no heap de 32 MiB (pânico `memory allocation of 16777216 bytes failed`). Hipótese da causa; o Pi decide.
- **Prova no QEMU** (`scripts\qemu-rede-graciosa-test.ps1`): servidor que aceita e não responde, servidor ausente e sem placa de rede, com `prazo=10`; os três terminam na linha `FALHOU ... seguindo sem rede` sem `codigo 1` nem pânico.
- **Retorno em blocos** (ramo do rig): `scripts\coletar-blocos.ps1 -Pacote N -Rodada R` remonta `b0001..` como pasta datada com conferência de sha16.

### Vazao do download e retomada (2026-12-17, dado do #0316)
- Medido no Pi: 78 a 457 KB/s por arquivo (1 conexao TCP por arquivo, HTTP/1.0), com link de 1 Gb/s e DHCP em ~1 s. Hipoteses: H1 janela TCP de recepcao de 8 KiB (agora 60 KiB; refutaria: mesma vazao); H2 tempo fixo por arquivo (conexao + 1o byte do Worker); H3 custo da gravacao no /dados. O diario de cada arquivo grande traz `conexao / 1o byte / corpo / KB/s` e o `perfil` por segundo (KB recebidos / ms gravando).
- Download com orcamento proprio (`prazo_dl=N`, padrao 480 s, renovado a cada arquivo ou segmento); o prazo de 60 s vale para rede/DHCP/DNS/manifesto.
- Arquivo maior que 1 MiB baixa em SEGMENTOS por HTTP Range (`<blob>.sNNN`, `seg=N` muda); a proxima tentativa continua do primeiro segmento que falta; no fim monta, confere o SHA-256 e apaga os segmentos. Servidor sem Range (responde 200): cai no download inteiro. QEMU (`scripts\qemu-range-test.ps1`) prova o protocolo e o hash; a gravacao/montagem so o Pi prova. Hipotese a verificar no Pi: o Worker de assets atende Range (206).
- O plano usa o `/instalado.txt` assinado para nao copiar nem fazer hash de cada arquivo local; so o que mudou entre pacotes e baixado.

### `update_falha.log`: por que o update falhou (2026-12-19)
- Quando o update falha (`auto`, `autoboot`, `apply`, `install`), grava em `/dados/testes/update_falha.log` (a pasta que a colheita do cartao e o retorno remoto ja levam) um bloco que termina em `fim`, com as ultimas ~12 KiB de eventos: hora (uptime e relogio), etapa (DHCP, DNS, GET do manifesto, verificar assinatura, `blob n/N`, verificar SHA, gravar em staging, instalar), cada GET com tentativa, fase (conectar / enviar pedido / aguardar cabecalho / corpo), HTTP, bytes recebidos/esperados e ms, e o IP/gateway/DNS locais. O servidor aparece como `<oculto>`: nunca vai URL, prefixo/token nem chave. O arquivo guarda os blocos das ultimas falhas (~16 KiB). Na tela fica so a linha de etapa/resultado.
- Hipotese H-mani para o "download falhou" dos #0333/#0338: o buffer do manifesto era de 64 KiB e o GET era recusado ("gravacao/conferencia recusou o corpo") se o manifesto passasse disso (552 arquivos ja eram ~55 KB). Agora 256 KiB, e o log diz `MANIFESTO MAIOR QUE O BUFFER`. Sustenta: o log do proximo pacote mostra esse erro ou o manifesto ok; refutaria: manifesto ok e a falha em outra etapa (o log diz qual).

### Manifesto maior que 60 KiB (2026-12-26)
- `ulib::fs::write` aceita no maximo 60 KiB (61.440 B) por chamada (`src/syscall.rs`, `len <= 60 * 1024`); o manifesto do #0369 tinha 62.647 B e o `update` falhava com "nao consegui gravar o manifesto no staging" depois de baixar tudo. Leitura nao tem esse limite.
- `grava_grande`: no /dados grava com o Writer em pedacos de 32 KiB; fora dele (`/instalado.txt` na FAT de boot) grava num temporario do /dados e o kernel copia o arquivo inteiro. Usada para `<stage>/manifest.txt` e `/instalado.txt`. Protocolo e assinatura nao mudaram.
- QEMU: `scripts\qemu-manifesto-grande-test.ps1` (800 arquivos, manifesto de 81 KB) prova o download e a conferencia; a gravacao em pedacos so o Pi prova (o QEMU nao tem /dados).
