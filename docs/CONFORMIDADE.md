# Plano de conformidade: código x documentação

Data: 2026-12-03. Base: commit `64b9d50` (HEAD). Método: quatro auditorias somente leitura, uma por grupo de
documentos, comparando cada afirmação com o código e os scripts (grep e leitura; `cargo test` de `updcore` e
`store`, 9 e 22 testes, e `test_pkg_publish.py`, 6 testes, passaram). Memória do assistente não vale como fonte.

Classes: **CONFORME**, **DOC DESATUALIZADA**, **DIVERGENTE** (doc e código dizem coisas diferentes), **CÓDIGO SEM DOC**,
**DOC SEM CÓDIGO**, **NÃO VERIFICÁVEL** (só no Pi). Severidade: A (engana quem segue o doc ou é bug), M, B.
Ação: `doc` corrige o texto, `cód` corrige o código/comentário (só por item deste plano), `hw` exige o Pi.

## 1. Resumo

| Área | Docs | Conforme | Não conforme | Itens A |
|---|---|---|---|---|
| Núcleo, shell, apps, CLAUDE.md | README, PLAN, RELATORIO, MEMORIA, SHELL, APPS | ~28 | 21 | 3 |
| Áudio, xHCI/USB, UAC, Scarlett | AUDIO, SCARLETT, UAC | ~68 | 20 | 0 |
| Rig, plugins, LOPS, NAM/IR | RIG, RIG_KERNEL, PLUGINS, LOPS, PERSONAS | ~45 | 28 | 0 |
| Store, update, site, testes | STORE, UPDATE, SITE, TESTES | ~42 | 12 | 1 (bug) |

Conformes sem ressalva: números de syscall (gfx 41, stats 42, plugin 45, rt 25, audio 26/27, lat 47 etc.), todos os
scripts `sd-*` (parâmetros, mutex `Global\LeanOSSdroot`, histórico, migração de caixa), ícones (27 linhas = 28 apps menos
`home`), lista de permissão do pacote idêntica em `pkg_publish.py` e `updcore`, formato do manifesto, assinatura do
pacote #0001 no site, ABI dos plugins (80/88/32/40), vigia `vivo_travou`, settle de uso (alvo 1700 µs, 4 reinícios),
anel de 1024 eventos do xHCI, regras de recusa do UAC.

**Regra dos modelos NAM/IR: conforme.** Nenhum `.nam/.nbn/.nbi/.wav/.zip` versionado; `models/` e `sdcard/files/pb/` no
`.gitignore`; `pkg_publish.py` exclui essas extensões e testa isso. Nenhum segredo versionado (varredura de
`git ls-files`); credenciais ficam em `~/.leanos`.

## 2. Achados

Dono sugerido: **N** núcleo/docs gerais, **A** sessão de áudio/rig, **U** sessão de update/cloud, **S** sessão do site.

### 2.1 Gravidade A

| Id | Área | Doc x código | Ação | Dono | Como verificar |
|---|---|---|---|---|---|
| C-01 | update | `UPDATE.md:79` promete `ultimo_update: RESULTADO update: ...`. `update.rs:521` grava texto com "/dados/update"; `update.rs:368` passa por `limpar_nota`→`redigir` e `updcore/src/lib.rs:312-313` (`linha_proibida`) descarta toda linha com "/dados". Com o `stage` padrão o campo sai vazio. O QEMU usa `stage=-` e não vê. | cód: tirar o caminho do texto ("no staging") ou não filtrar a linha; teste em `updcore` | U | `cargo test` em `updcore`; `qemu-update-test.ps1` com `stage` padrão; no Pi, `update apply` e conferir `resumo.txt` |
| C-02 | núcleo | `PLAN.md:17,74-75,231` ("FAT32 só leitura, só 8.3, escrita pendente") contradiz `PLAN.md:431-437` e `src/fs/fat32.rs` (VFAT, escrita, `create_begin`). `PLAN.md:452` ("data/hora fixas") contradiz o relógio por software do SHELL.md | doc | N | grep "pendente"/"8.3" em PLAN.md deve sumir ou ficar marcado como histórico |
| C-03 | núcleo | `PLAN.md:10,14` status de 2026-11-28, "Próximo: Release 2"; o Release 2 (rig, plugins, NAM, update, site) está avançado | doc: novo cabeçalho de status | N | revisão |
| C-04 | higiene | `.gitignore:24` `/.wrangler/` só na raiz; `cloud/pkgsite/.wrangler/` e `cloud/worker/.wrangler/` aparecem como `??` e contêm `cache/wrangler-account.json` (id da conta Cloudflare e e-mail). Um `git add .` publicaria | cód: `.wrangler/` sem a barra inicial | N | `git status` não lista mais as pastas |

### 2.2 Gravidade M

| Id | Área | Doc x código | Ação | Dono | Verificar |
|---|---|---|---|---|---|
| C-10 | regra CLAUDE.md | `user/src/bin/home.rs:127` `a.path.eq_ignore_ascii_case(path)` compara caminho do SO sem caixa. Outros usos (`deck.rs:120-132`, `home.rs:60-67`, `util.rs:7`) são nomes de página/comando, aceitáveis. `build.rs` casa `APPS.TXT` com `to_uppercase` | cód: trocar por `==` (e checar o build.rs) | N | `grep -rn eq_ignore_ascii_case user src`; build + `qemu-apps-test.ps1` |
| C-11 | rede | `UPDATE.md` não cita o driver gem-rp1 nem `/lib/net` como base do `update`; `TESTES.md` (§rede) registra o driver VALIDADO no Pi (#0042, `rede OK 14/14`); `src/net/rp1_gem.rs:3` ainda diz "nunca rodou no aparelho" | doc + comentário | U | releitura; grep "nunca rodou" vazio |
| C-12 | update | `update` só foi testado em QEMU contra o Worker real (HTTP). Nunca no Pi. Não há doc dizendo isso com clareza | doc: marcar NÃO VERIFICÁVEL; hw: sessão `rede`+`update` no Pi (`update check`, `update apply`) | U / usuário | `source /testes.sh` com plano `rede` e `update` |
| C-13 | update | `pkg_publish.py` não valida o que o `updcore::safe_path` exige (ASCII 0x21..0x7e, ≤200 bytes, sem `//`) nem o limite de 64 KiB do manifesto no app (`update.rs:29,209`, ~650 arquivos). Pacote ruim seria assinado e o Pi recusaria o manifesto inteiro. Hoje 104 arquivos | cód: replicar a validação no publicador + doc | U | `test_pkg_publish.py` com caso de caminho longo/não ASCII |
| C-14 | update | `UPDATE.md:1,3,133,141-150` descreve o bucket R2 como caminho principal; o real é o Worker estático `leanos-pkg` (`pkg-publish.ps1 -Site`); "Uso no PC" (127-134) não lista `-Site` | doc | U | releitura |
| C-15 | áudio | `AUDIO.md` §5–§9 (metas "lead ≤ 1,0 ms; total ≤ 2,5 ms", "hoje 2,5/3,9 ms", "nenhuma medida ainda", "falta construir") superadas: lead de 125 µs (§16) e round trip 1,64 ms (§26.6) | doc: marcar como histórico com link ao §16/§26.6 | A | releitura |
| C-16 | áudio | `AUDIO.md:20,33` "48 kHz fixo; não lê GET_RANGE" contradiz o §10 e `xhci.rs:1520-1551` (GET_RANGE sempre; `audio.cfg` só com `rig_kernel`) | doc | A | releitura |
| C-17 | áudio | `AUDIO.md:614-615,880` threads rt só no núcleo 2, `spin` nos 0 e 1, "2 e 3 só rt"; o código (`task/mod.rs:276-285`) roda tudo não fixado nos 0..=2 e reserva só o 3. §16.1 está certo | doc | A | releitura |
| C-18 | áudio | `AUDIO.md:641,691,737` histograma "320 baldes de 25 µs"; código tem `BUCKET_US=1`, `BUCKETS=8192` (`audio_soak.rs:25-26`); o §23 já registra a troca | doc: anotar "substituído pelo §23" | A | releitura |
| C-19 | áudio | `SCARLETT.md:72-79` coluna da Quantum no modo antigo (2,3/3,9 ms); `SCARLETT.md:65-66` manda `audio lat 2.5/3/4`, que hoje liga o modo tardio (modo antigo = sufixo `a`). Comparação entre modos diferentes | doc: refazer com números tardios e `audio lat X t|a` | A | releitura; hw se quiser números novos |
| C-20 | rig | `RIG.md:20,40` aceita `input` 1..6 (`rigpkg/src/lib.rs:623`); `rig.rs:836` só distingue 1 e 2, 3..6 tocam o canal 1 em silêncio | cód: `rigpkg::check` recusar 3..6 (ou doc "1 a 2") | A | teste em `rigpkg/tests` |
| C-21 | rig | `RIG.md:169` "lead_us padrão 3 ms"; código usa tardio 1,0 ms (`rig.rs:3335`). Mesmo erro no comentário `rig.rs:7` | doc + comentário | A | releitura |
| C-22 | rig | `RIG.md:97,153` "mapa MIDI/CC e presets ao vivo ficam para depois"; ambos existem (seção 2, 6.1, `rig.rs:431/493`) | doc | A | releitura |
| C-23 | plugins | `PLUGINS.md:54` `create(host_api, fs, max_block)` vs LOPS.md `create(host, sample_rate, max_block)`; `PLUGINS.md:58` diz que `in`/`out` podem ser o mesmo buffer, LOPS.md diz que nunca se sobrepõem (o host valida) | doc (perigoso para autor de plugin) | A | cotejar com `lops/src/host.rs` |
| C-24 | plugins | `PLUGINS.md:94` IR com `mix` e `normalize`; `plugins/ir/src/lib.rs:21-23` só tem `mode` e `level`. `PLUGINS.md:93-94` "bloco fixo de 64"; código aceita 16/32/64/128 (`block_from_create`) | doc | A | releitura |
| C-25 | plugins | `PLUGINS.md:3` "nenhum código de plugin no repositório"; existem `plugins/gain`, `ir`, `nam` (P1 a P3 prontas). P4 sem marca | doc | A | releitura |
| C-26 | testes | `TESTES.md:18-19` lista 5 sessões; `sdcard/files/testes/` tem dezenas (`cartao`, `mem`, `usb_portas`, ~45 `rig_*`). Plano real em `lista.txt` | doc: sessões = pastas de `testes/`, plano = `lista.txt` | U | releitura |
| C-27 | núcleo | `README.md:61,63,34-37` capturas `SCRnnnnn.BMP` na raiz e `/BIN`; código grava `scrNNNNN.bmp` em `/dados/capturas` (senão raiz da FAT) e `/bin` (`src/screenshot.rs:11,147-152`). README:6-8,55-59,77-83 também desatualizado (fases, menu de apps, estrutura sem `net/ gfx.rs state.rs shlib.rs storage.rs rigk.rs screenshot.rs store/ plugins/ nam/ updcore/ cloud/ site/`) | doc | N | releitura |
| C-28 | núcleo | `PLAN.md:257,253,395,443` caminhos `/BIN`, `/LIB`, `/STATE/<NOME>.BIN`; código minúsculo. `user/APPS.md` ("/LIB/NET", "LAYOUT.TXT") e strings em `user/src/gfx.rs:109`, `net.rs:180`, `gfxdemo.rs:107`, `netdemo.rs:233`, `user/gfx.ld:1`, `net.ld:1` | doc + strings (nomes do estúdio D6 em maiúsculas são aceitáveis) | N | `grep -rn "/LIB\|/BIN" docs user *.md` |
| C-29 | núcleo | `docs/SHELL.md:115,126` "script 4 KiB, 4 níveis" vs `SHELL.md:67` e `sh.rs:30-32` (12288, 8). `SHELL.md:29` "24 variáveis" vs `sh.rs:28` (28). Comando `tpass` (`sh.rs:1246`) sem doc | doc | N | releitura |
| C-30 | núcleo | `RELATORIO_ANALISE.md` (29/11, base `0ea806d`): A01, A02, A04, A05, A06, A10 já corrigidos; A03/A07/A08/A09 não verificados | doc: aviso "histórico" no topo + status por achado | N | releitura |
| C-31 | núcleo | `PLAN.md:127-155` árvore de código antiga (`src/boot.s`, `mailbox.rs`... fora de `arch/` e `drivers/`); `PLAN.md:82-83` "sem FP" (há feature `fp` e `fp.s`) | doc | N | comparar com `find src` |
| C-32 | CLAUDE.md | "o único código que grava no cartão é `sd-install.ps1`" vs `sd-wipe.ps1:121,164` (robocopy do backup, Copy-Item do firmware), que o próprio CLAUDE.md descreve | doc: "exceto o `sd-wipe`" (alteração em CLAUDE.md exige ok do usuário) | usuário | releitura |

### 2.3 Gravidade B (cosméticos, agrupar em um commit de docs por arquivo)

| Id | Item | Ação |
|---|---|---|
| C-40 | Caractere de controle form-feed no lugar de `\f` em `RIG.md:267` ("sdcard\files\pb") e `UPDATE.md:34`; TAB no lugar de `\t` em `UPDATE.md:37,62` ("scripts\test_pkg_publish.py") | doc |
| C-41 | `RIG.md` numeração fora de ordem (6.1 depois do 7.1; 10.1 depois do 11); `PERSONAS.md:28-29` cita `RIG.md §5` em vez de §4; contagens de testes: rigpkg 14 (doc 10), lops/abi 11 (doc 10), store/exfat 22 (doc 18, `STORE.md:209`), audiotest 24 (`SCARLETT.md:32` diz 6) | doc |
| C-42 | `PLUGINS.md`/`LOPS.md` "nome 8.3", `/LIB`, `/DADOS`; "modo LeanOS", `manifest.toml`, `boards/*`, `setlist` (contrato real: `rig.txt`, modo LOPS); `rigpkg/src/lib.rs:701` mensagem "modo LeanOS" | doc + string |
| C-43 | `RIG.md` §10.1: "fim 10 s" vs `secs+18` (`rig.rs:1606`); mensagem de falha sempre diz "secs+8" mesmo na fase 0-2; uso do script sem `-Seconds/-Dsp/-Rep` (também comentário `qemu-vivo-pb-test.ps1:4`) | doc + cód |
| C-44 | `AUDIO.md:391` passos do `rig lead modo=tardio` (2,5…0,5) vs `rig.rs:1374` (2500, 2000, 1500, 1000, 750, 500, 375, 250, 125 µs); `AUDIO.md:920` 12 inícios de 40 s e 6 ensaios vs `rig_soak_inicios/teste.sh` (`seg=10 settle=3`) e padrão `seg=20 settle=6`; `AUDIO.md:13` "xhci.rs 1582 linhas" (hoje 2023); §6.4/§16.3 "preencher"; §7.1 "gira sem dormir num core reservado" | doc |
| C-45 | Comentários: `usb.rs:199-201` ("cedendo a vez", "cores 2 e 3 só rt"; usa `spin_loop`, núcleo 3 exclusivo); `syscall.rs:112-114` lista ops 0-5 de `SYS_AUDIO_SOAK`, o dispatcher tem 0-11 | cód (comentários) |
| C-46 | `UAC.md:58` "super-speed não testado" (o código recusa, `xhci.rs:1517`); `UAC.md:131-132` "piso 2,3-2,5 ms sem causa" (resolvido em `AUDIO.md` §12.1); referências de linha de `UAC.md` velhas (`find_playback 501→525`, `queue_out 414→497`, `on_event 554→624`, `setup_audio 1297→1501`, `parse_range 422→446` etc.) | doc |
| C-47 | `STORE.md:22,25` "/DADOS"/pasta "DADOS"; kernel imprime `/dados` (`src/fs/mod.rs:109`); comentários do kernel ainda "/DADOS" (`mod.rs:54,77,83,123`). `STORE.md:26-27` diz que gravação em etapas/`usage_kib` não estão em `/dados` (estão: `mod.rs:419,901`). `STORE.md:8,17` "todo o resto" vs `sd-wipe.ps1:66-70` (plano deixa 1 GB livre; `:157` usa o máximo) | doc + cód (comentários/mensagem) |
| C-48 | `TESTES.md:59` "(1..7200)": `sh.rs:1258` faz `clamp`. `SITE.md:65-66` se contradiz sobre DAWbench/macOS | doc |
| C-49 | Sem doc: `pkg_publish.py export --keep/--sdroot`, `LEANOS_SDROOT`, `LEANOS_HOME`; `testes-colher.ps1 -Destino`; limites do Worker (nome `[A-Za-z0-9._-]{1,64}`, pacote 1-6 dígitos); subcomandos do rig `inicios soak portas lead taxas sdload spin`; `qemu-vivo-pb-test.ps1 -Dsp -Rep`; `rig_pb_rep`; `vivo ... passa|carga` e `secs` 5..45; modo `taxas` do `rigk.rs`; formato `.nbn/.nbi`; MIDI (`usb_midi.rs`, `midimon.rs`); apps `audiotest` (nome igual ao crate `audiotest/`), `cartao`, `dtest`, `rdbench`, `rig`, `update`, `deck` em `user/APPS.md`; features do `Cargo.toml` (`demo_*`, `rig_kernel`, `rigk_fake`, `fb16`); `known_device` genérico `(0x1235,_)` | doc |

### 2.4 Pendências de outras sessões (não tocar agora)

`user/src/bin/rig.rs`, `scripts/site-build.mjs`, `scripts/site-i18n/*`, `scripts/pkg*`: C-20, C-21 (parte do código), C-43, C-13 e C-49 (parte do publicador) ficam com quem edita esses arquivos. Nenhum arquivo de outra sessão foi alterado por esta auditoria.

### 2.5 Itens da gestora ainda sem confirmação direta

| Id | Item | Situação |
|---|---|---|
| C-50 | Pacote #0152: `rig_dsp_ganho` inválido (clique n=0) | `AUDIO.md:746` mostra o padrão "todos os cliques perdidos" do #0079 (outro caso). O commit `64b9d50` ("zero cliques = FALHA, N/A") parece ser a correção; falta registrar o #0152 e o resultado esperado em `RIG.md`/`AUDIO.md`. NÃO VERIFICÁVEL sem o resultado do Pi |
| C-51 | Núcleo configurado x efetivo | `64b9d50` acrescenta "núcleo efetivo" ao `rig dsp`; `AUDIO.md:193` já separa "efetivo" do pedido para o lead. Documentar o campo no `RIG.md`. `hw`: conferir no próximo `rig_dsp_ganho` |
| C-52 | Cabo "Main 1 → entrada 1, ganho 0 dB" | Os `teste.sh` (`rig`, `rig_assentar`, `rig_assentar2`) pedem o cabo e volume baixo; a frase "ganho 0 dB" não aparece nos roteiros nem em `TESTES.md`. Padronizar o texto da pré-condição nos roteiros e em `TESTES.md` |

## 3. Ordem de execução

1. **C-01** (bug de update) e **C-04** (`.gitignore`): pequenos, protegem dado e conta.
2. **C-10** (home.rs) e **C-20** (rigpkg recusa input 3..6): únicos desvios de código com efeito funcional.
3. Docs que enganam: **C-02, C-03, C-23, C-24, C-21, C-22, C-16, C-17, C-19, C-15** (PLAN, PLUGINS, RIG, AUDIO, SCARLETT).
4. Docs de entrada: **C-27, C-28, C-29, C-31, C-26, C-14, C-11** (README, SHELL, APPS, TESTES, UPDATE).
5. **C-13** (validação do publicador) depois que a sessão de pacotes liberar `pkg*`.
6. **C-30, C-32** com ok do usuário; depois os itens B (C-40 a C-49) em um commit de docs por arquivo.
7. Fechamento: `.\scripts\build.ps1`, `cargo test` (`updcore`, `rigpkg`, `lops`, `audiotest`, `store`), `python -I scripts/test_pkg_publish.py` e `qemu-apps-test.ps1`/`qemu-update-test.ps1` sem regressão; `grep` das regras (caixa, "nunca rodou", "8.3").

## 4. O que exige hardware (usuário roda `source /testes.sh` no Pi)

| Id | O que rodar | Prova |
|---|---|---|
| C-12 | planos `rede` e `update` (`update check`, `update apply` com `stage` padrão, pacote mais novo no Worker) | `RESULTADO` OK e `ultimo_update` preenchido (depende de C-01) |
| C-50/51 | `rig_dsp_ganho` e `rig_dsp_ganho_n1` com o cabo Main 1 → entrada 1 | cliques > 0, núcleo efetivo registrado |
| C-15/19 | `rig_lead` (modo tardio) e `rig_assentar` / `rig_assentar2` | tabela tardia da Quantum; ramo de reinício do settle (só em hardware) |
| C-20 | `rig` com `input 3` (depois da correção: erro; antes: canal 1) | mensagem de erro |
| — | medidas do Pi citadas no AUDIO.md (1,64 ms, patamares 1513/1638/1763/1888 µs, 30 min, mapa de portas): sem artefato no repo, NÃO VERIFICÁVEL | só nova rodada |

Lembrete de pré-condição: registrar o xHCI/porta de cada dispositivo nos resultados de áudio/USB; `p-lat-externa` segue adiada.

## 5. Estado da aplicação (2026-12-03)

**Aplicados** (um commit por arquivo, só documentação e `.gitignore`):

| Itens | Arquivos |
|---|---|
| C-04 | `.gitignore` (`.wrangler/` em qualquer pasta; `cloud/*/.wrangler` saiu das não rastreadas) |
| C-02, C-03, C-28 (parte PLAN), C-31 | `PLAN.md` |
| C-27 | `README.md` |
| C-29 | `docs/SHELL.md` (limites e `tpass`) |
| C-28 (parte APPS), C-49 (apps) | `user/APPS.md` |
| C-30 | `RELATORIO_ANALISE.md` (aviso de documento histórico) |
| C-23, C-24, C-25, C-42 (parte doc) | `docs/PLUGINS.md`, `docs/LOPS.md` |
| C-41 (PERSONAS e contagens de testes) | `docs/PERSONAS.md`, `docs/LOPS.md`, `docs/RIG.md`, `docs/STORE.md`, `docs/SCARLETT.md` |
| C-20 (só a nota na doc), C-21 (doc), C-22, C-40, C-41 (numeração), C-43 (doc) | `docs/RIG.md`, `docs/UPDATE.md` |
| C-15, C-16, C-17, C-18, C-44 (parte) | `docs/AUDIO.md` |
| C-19 | `docs/SCARLETT.md` |
| C-46 | `docs/UAC.md` |
| C-47 (parte doc), C-14, C-12 (nota "só QEMU"), C-11 (parte doc), C-26, C-48 | `docs/STORE.md`, `docs/UPDATE.md`, `docs/TESTES.md`, `docs/SITE.md` |

**Não aplicados, com dono:**

| Itens | Motivo |
|---|---|
| C-01 | código funcional; há alteração em andamento em `updcore/src/lib.rs` e `user/src/bin/update.rs` por outra sessão (U) |
| C-10, C-20 (código), C-13 | código funcional: ficam como itens do plano |
| C-32 | altera o `CLAUDE.md`: precisa do ok do usuário (redação proposta: "O único código que grava no cartão é `scripts\sd-install.ps1`, exceto `scripts\sd-wipe.ps1`, que ao zerar o cartão copia o firmware e restaura o backup da partição.") |
| C-11 (comentário de `src/net/rp1_gem.rs:3`), C-45 (`usb.rs`, `syscall.rs`), C-21 e C-43 (comentários de `rig.rs` e `qemu-vivo-pb-test.ps1`), C-28 (strings `/LIB` em `gfx.rs`, `net.rs`, `gfxdemo.rs`, `netdemo.rs`, `*.ld`), C-47 (comentários `/DADOS` em `src/fs/mod.rs`) | comentários/strings no código: ainda não alterados; `rig.rs` e `pkg*` são de outras sessões |
| C-44 (resto), C-49 (resto), C-50, C-51, C-52 | texto que depende de confirmar no Pi ou de decisão sobre o formato dos roteiros |
