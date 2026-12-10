# Site inscenity.dev (antes leanos.dev): fontes, ambientes e publicação

## Onde fica tudo (pasta `website/`, desde 2026-12-08)
```
website/
  src/        CSS, favicon, fontes, imagens (fonte do v2)
  i18n/       pt.mjs, en.mjs, caso-pt.mjs, caso-en.mjs (todos os textos)
  scripts/    site-build.mjs (gerador), site-quantum.mjs (le docs/resultados_quantum.json)
  docs/       SITE.md (este), PERSONAS.md
  legado/     producao antiga congelada (era site/)
```
Build: `SITE_ENV=prod node website/scripts/site-build.mjs` (saida em `out/site-prod/`, fora do git). Deploy:
`npx --yes wrangler@4 pages deploy out/site-prod --project-name inscenity --branch main --commit-dirty=true` (aponta para `out/`, nao mudou).
Ficam fora, por serem de outros donos: `docs/resultados_quantum.json` e `docs/TAXAS_CONSOLIDADO.md` (Lab/Player; o site so le),
`lab/docs/QUANTUM_NUMEROS_SITE.md` (Lab), `cloud/` (Cloudflare: Workers, pkgsite, irsite) e o redirecionamento do projeto `leanos`.
Os caminhos antigos citados nas linhas do historico abaixo (sitesrc/, scripts/site-i18n/) hoje sao website/src/ e website/i18n/.

## Rebrand para "inscenity" (pedido do usuário, 2026-12-05)
Marca/site/dominio = **inscenity** (minusculas); **LeanOS continua o nome do kernel/SO** nos textos tecnicos. Mudou: wordmark do topo,
sufixo do `<title>` (`— inscenity`), `og:site_name`, rodape, `ORIGIN` (sitemap, hreflang, robots) = `https://inscenity.dev`, chave do
localStorage do idioma (`inscenity-lang`, com leitura da antiga), item "Este site" de /privacidade/. Nao mudou (de proposito): o nome do
repositorio/URL do GitHub (`sergioleal/leanos`), `out/leanos.img` e demais nomes de arquivo do SO, o selo da marca no CSS e o favicon
(quadrado verde, sem letra), textos que descrevem o SO ("O LeanOS inteiro cabe num micro SD"). Nao existem OG image, JSON-LD nem feed.
**Decisao do usuario (2026-12-05 10:40): no SITE o nome do SO passa de "LeanOS" para "InscenityOS"** (I e OS maiusculos); a marca/projeto
segue "inscenity". Home: "inscenity e o projeto; o InscenityOS e o sistema dentro dele". Ficam como estao os identificadores literais
(`leanos.img`, caminhos, URL `sergioleal/leanos`, nomes de comandos/arquivos) e os docs/*.md citados como fonte (a pagina /docs/ avisa que os
documentos ainda usam o nome anterior, LeanOS). Nome do repositorio e 301 de leanos.dev: ainda nao decididos.
**Decisao do usuario (2026-12-05 10:43): "morre o nome leanos".** Nenhum "LeanOS" em texto visivel (a nota de /docs/ agora diz so "os documentos foram
escritos com o nome anterior do sistema"). Sobra `leanos` so como identificador tecnico em fonte de codigo/URL: `github.com/sergioleal/leanos`
(rodape, /aberto/, links), `out\leanos.img`, links para docs/*.md no repositorio, e a leitura da chave antiga `leanos-lang` do localStorage
(invisivel). O 301 de leanos.dev e www -> https://inscenity.dev/$1 esta AUTORIZADO, mas so depois de 200 no apex e no www do inscenity.dev.
**Estado do dominio (2026-12-05 10:3x):** `inscenity.dev` nao resolve no DNS publico (sem NS nem A): o dominio nao esta registrado/delegado.
Producao em inscenity.dev depende do usuario (registrar, colocar a zona na conta Cloudflare, anexar ao projeto Pages `leanos`).
`leanos.dev` continua no ar com a marca antiga ate o inscenity.dev responder 200; o 301 so com ok do usuario.

## Regra: sempre em dev
Todo trabalho do site acontece no **ambiente dev**. A produção (`leanos.dev`) só muda com **ok explícito do usuário**,
num comando separado. Nada de publicar em produção por conta própria.

## Onde está cada coisa
- `website/src/`: CSS e favicon (fonte do v2).
- `website/i18n/pt.mjs` e `en.mjs`: todos os textos (PT na raiz, EN em `/en/`), mesma estrutura.
- `website/scripts/site-build.mjs`: gerador. `SITE_ENV=dev|prod`; saída em `out/site-dev/` ou `out/site-prod/`.
- `website/legado/`: **produção antiga congelada** (visual A, herói "Feito do zero"). Só é substituída quando o usuário aprovar o v2.

## Ambientes
| | dev | prod |
|---|---|---|
| URL | https://dev.inscenity.pages.dev (preview de branch `dev` do projeto Pages `inscenity`; o host exato aparece no fim do deploy) | https://inscenity.dev e www (o leanos.dev so faz 301 para ca) |
| indexação | `noindex` (meta + `X-Robots-Tag` + `robots.txt` Disallow) | sitemap PT+EN, hreflang |
| faixa | "ESBOÇO · NÃO PUBLICADO" / "DRAFT · NOT PUBLISHED" | nenhuma |

## Comandos (o `wrangler` só funciona numa aba do Terminal do app, já logada)
```powershell
# gerar e prévia local (porta 8782)
$env:SITE_ENV='dev'; node website/scripts/site-build.mjs; cd out/site-dev; python -m http.server 8782

# publicar no DEV (seguro)
# (sem projeto novo: e o preview de branch do proprio projeto inscenity; nao toca a producao)
npx --yes wrangler@4 pages deploy out/site-dev --project-name inscenity --branch dev --commit-dirty=true

# publicar em PRODUCAO (só com ok explícito do usuário)
$env:SITE_ENV='prod'; node website/scripts/site-build.mjs
npx --yes wrangler@4 pages deploy out/site-prod --project-name inscenity --branch main --commit-dirty=true

# 301 do dominio antigo (projeto leanos; so o _redirects, nada de regras da conta): out/site-leanos-redirect
# npx --yes wrangler@4 pages deploy out/site-leanos-redirect --project-name leanos --branch main --commit-dirty=true
# reverter o 301: redeploy do deploy 3b8b55b4 no projeto leanos
```

## Idiomas
PT na raiz, EN em `/en/`, mesmo gerador. Seletor PT|EN na mesma página, com a escolha em `localStorage` (try/catch).
O site só **sugere** o idioma (faixa), nunca redireciona. `<html lang>`, hreflang pt-BR/en/x-default. As páginas EN que
apontam para `docs/` avisam que a documentação está em português.

## Regras de conteúdo
Só o medido, com o escopo ao lado de cada número (PreSonus Quantum ES 2, USB, loopback) e selos medido/estimado/meta.
Nada de texto que fale do próprio site. Sem a palavra "pequeno". O LeanOS não distribui modelos NAM/IR.

## Tom sobre outros sistemas
Nunca soar como crítica ou desprezo a Linux ou BSD. Diga o fato, não o contraste: "kernel próprio, escrito do zero, não derivado de
Linux nem de BSD" (EN: "own kernel, written from scratch, not derived from Linux or BSD"); quando faltar espaço, "kernel próprio em
Rust". Onde a ideia é "nada entre você e o hardware", "direto no hardware", sem comparar. Evitar "sem Linux", "sem Linux no meio".

## Minitítulos (eyebrows)
Cada porta, cada herói de trilha e cada cartão da seção "O que há dentro" leva um minitítulo curto com o nome do **assunto** (Guitarra,
Plugins, Aparelhos, Tempo real, Kernel, Privacidade, Rust; EN: Guitar, Plugins, Devices, Real time, Kernel, Privacy, Rust). Nunca
rótulos de público ("para músicos", "grupo", "perfil").

## Selo "medido" e número só se medido
Não há selo verde "medido" em nenhuma página: todo número exibido é, por padrão, medição de verdade, com o escopo em texto curto onde
muda o significado (ex.: "1,5 a 2 ms, ida e volta, Quantum ES 2, USB, loopback"). **Nunca** mostrar como número algo não medido; metas e
estimativas ficam fora da home e das portas e, em `/latencia/`, levam o rótulo em texto ("meta", "estimado"), nunca um selo verde.
A fonte dos números fica nos docs (`docs/AUDIO.md`).

## Sem "fases" de construção
As páginas de apresentação falam de **capacidades** (o que roda hoje: boot, 4 núcleos, cartão SD, USB, áudio e shell), não de fases,
etapas de construção nem "Release 1". As fases ficam só nos docs técnicos (`PLAN.md`).

## Estudo de caso
`/estudo-de-caso/quantum/` (EN `/en/case-study/quantum/`): narrativa de engenharia com a PreSonus Quantum ES 2, gráficos de barras e
contexto de terceiros. Textos em `website/i18n/caso-pt.mjs` e `caso-en.mjs`. Só números verificados na fonte: RMmedia
(rmmedia.ru/threads/72423, página 22) e PiPedal (github.com/rerdavies/pipedal/discussions/329) foram conferidos; o macOS (Gearspace) não foi confirmado na fonte (403); DAWbench **conferido** (PDF https://dawbench.com/images/DAWbench%20LLP%20Database-January-2025.pdf, p. 15: 32=4,444; 64=5,147; 128=7,574; 256=12,494; 512=22,313, RTL calculado pelo utilitário; o PDF não informa taxa nem tem 16/48). macOS/Gearspace: só 32=6,583 e 64=7,917 (demais omitidos até haver fonte acessível). Sem medição própria no Windows. O comparativo tem 5 camadas (tabela por buffer, gráfico de linhas, conta 2N/48, o que mudaria, xrun).
Fica sem ranking de sistemas nem manchete percentual.
O caso é texto corrido em seções expansíveis (`<details>`, sem JS): só "Visão geral" e "Resultado por taxa" abrem por padrão; o resto (problema, setup, método, caminho, significado, limites/próximos passos, contexto de terceiros, como reproduzir) começa recolhido. Hipótese só rotulada e documentada; nada de "parte fixa" (o build falha). Os números da decomposição (guarda 0) vêm do bloco `decomposicao` do JSON (tokens `@DEC_*@`).

## Numeros da Quantum: vem do JSON, nunca escritos a mao
O numero de destaque da Quantum (home, portas, trilhas, /latencia/, titulo e descricao do caso, graficos) e o **menor `direto.p50` valido**
de `docs/resultados_quantum.json` (gerado pelo Player a cada analise de pacote; schema 1: `medidas[]` com taxa_hz, n, guarda_us, cliques,
direto/cadeia/acrescimo {p50,p99}, erros/underruns/perdas, estavel, status confirmado|indicio|invalido, pacote, commit, xhci, porta).
`website/scripts/site-quantum.mjs` le o JSON, valida o schema e calcula o melhor valor, o melhor a 48 kHz e a tabela por taxa (guarda 125 e 0);
os textos usam tokens `@BEST_MS@`, `@BEST_RATE@`, `@BEST_GUARD@`, `@BEST_IND@`, `@BEST_NOTE@`, `@RATES125@`, `@G0_LIST@`... (nunca o numero).
**Regra do usuario (2026-12-04, "traga sempre como hipoteses"): dado medido e dado; toda leitura vira hipotese.** O site nao usa mais
"indicio"/"confirmado" para o publico: mostra o campo `rotulo` de cada medida do JSON (f9f5167), com acentos e em EN pelo `rot()` de
`site-quantum.mjs` (`@BEST_NOTE@` = rotulo completo; `@BEST_IND@` = ", hipotese de patamar reprodutivel"; tabela por taxa: selo "hipotese"
em toda linha, rotulo completo no `title`). O `status` do JSON segue so como filtro interno. Texto do /latencia/: dado primeiro, leitura
depois marcada "Hipotese:" (ex.: S2 economiza 1 microquadro no host = hipotese; dado = traco 252 -> 127 us, 23/36 pares).
`site-build.mjs` **falha o build** se: o JSON nao bate com o schema; algum numero de destaque do HTML diverge do JSON; sobra um numero antigo de
destaque (1,5 a 2 ms, 1,514...); sobra token sem resolver; ou o destaque nao e o menor valido.
Gatilho: quando `docs/resultados_quantum.json` mudar num commit, rebuilda e publica em prod (`SITE_ENV=prod node website/scripts/site-build.mjs` + deploy `--branch main`) e avisa a gestora.

## Afirmacao -> evidencia (revisao de 2026-12-04)

Regra do usuario: o site so mantem o que tem EVIDENCIA CONCRETA (medida nossa registrada em doc/teste com pacote/commit/data, ou fonte
publicada de terceiros citada). Ao mudar o texto, atualize esta tabela; sem evidencia, remover ou rotular "planejado/nao medido".

| Afirmacao no site | Evidencia |
|---|---|
| Ida e volta por taxa (melhor 1,241 ms a 192 kHz, 1,564 ms a 48 kHz, guardas 125 e 0, indicio/confirmado) | `docs/resultados_quantum.json` (eae12a5, #0175, 2026-12-04); `docs/TAXAS_CONSOLIDADO.md` (9e2a683) |
| Decomposicao na guarda 0 (espera do bloco, software ~0, escrita -> 2o retorno, total) | bloco `decomposicao` do mesmo JSON (#0175) |
| 3,98 / 2,08 / 1,71 / 1,56 ms (original, tardio, sem carga, sob carga) | `docs/AUDIO.md` (tabela do §), rodadas #0057, #0066, #0074 |
| Jitter 3 a 6 us por minuto; patamares 1513 a 1888 us em passos de 125 us | `docs/AUDIO.md` §25 (l.908, 1007, 1016) |
| 2 x 30 min sem perda/erro/underrun; P99,9 2000 us; mediana 1,69 a 1,81 ms; jitter sem alinhar 116 us | `docs/AUDIO.md` (l.805 e §22/§26) |
| Reinicio com carga 217 s -> 125 ms | `docs/AUDIO.md` §26.1 (#0134) |
| Tela do rig ~1,67 ms por desenho, degrau 1,1-1,2 ms; varredura acumulando ate 384 quadros (8 ms); 9,6-10,4 ms invalidos (#0166/#0167) | `docs/RIG.md` §13.10 (#0169), `docs/TAXAS_CONSOLIDADO.md` |
| 96 kHz no kernel-rig 2,8-3,1 ms com picos e erros; 192 kHz em user space | `docs/TAXAS_CONSOLIDADO.md` (#0167), `docs/RIG.md` §13.11 (#0172/#0175) |
| NAM Full ~68 us por bloco de 64, NAM Lite ~24, IR 4 mil taps ~10 | `docs/RIG.md` l.115 (conferido com `rig sim` no Pi) |
| +0,9% de sobrecusto, 600 blocos bit a bit; NAM/IR aceitam blocos 16/32/64/128 | `docs/PLUGINS.md` P3, `website/docs/PERSONAS.md` l.30; `docs/RIG.md` l.173 |
| Laco de leitura 438 us com cache, 183.834 us sem | `PLAN.md` l.61 (commit 667e511, 2026-11-28, Pi real) |
| 8 GB lidos do DTB; firmware entrega 16 bpp por padrao | `PLAN.md` l.21 e l.34 ("Licao do Pi real"; commit cd5ddd4, 2026-11-28) |
| Driver de rede validado no Pi 500 | `docs/UPDATE.md` ("Teste na rede real"): pacote #0042, plano `rede` 14/14 |
| Update: check e apply em staging ok no Pi; troca A/B/tryboot pendente | `docs/UPDATE.md` (Estado; #0165, apply real em `/dados/update`) |
| Valores de Windows, Linux (Pi 5) e macOS | RMmedia (dez/2024), DAWbench (PDF jan/2025, p.15), PiPedal (nov/2025), Gearspace; links no case |
| Sem U-Boot/UEFI, nao derivado de Linux/BSD | `PLAN.md` l.4 |
| `/autostart`, FAT32 + exFAT `/dados` | `docs/RIG.md` §8, `docs/STORE.md` |
| Tempo de boot | **nao medido** (o site diz isso) |
| Sem telemetria; o app `update` so baixa (GET do manifesto e dos arquivos assinados, `update selftest` no #0165) | `docs/UPDATE.md` ("Teste na rede real", #0165); `website/docs/PERSONAS.md` l.37 |
| Nada seu e enviado sem voce ligar: o report de status do update e opt-in, **desligado por padrao** (so com `report=on`) | `docs/UPDATE.md` l.106, l.124 (o app ainda nao envia nada) e l.181; **regra de projeto + estado do codigo documentado, sem teste de envio** |
| A nuvem atualiza so o sistema, nunca dados | `docs/UPDATE.md` "Regra: a nuvem atualiza SO o sistema" (lista de permissao em `pkg_publish.py` e `updcore::sistema`); o apply real em `/dados/update` e so staging |

### Pagina /latencia/: "Em investigacao" e config do teste de 30 min (2026-12-04)
| Afirmacao | Evidencia |
|---|---|
| S2 economiza 125 us no host (traco 252 -> 127 us, 32/32 passos, confirmado); cadeia baixa 125 us em 23/36 pares, 250 em 2, igual em 11, nenhum pior (indicio forte, #0181) | TAXAS_CONSOLIDADO.md "P2b consolidado"; JSON ab_bloco_p2b (884ef47). Substitui o 13/18 do #0178 |
| Pacotes IN so N e N+1, nunca N-1 | TAXAS_CONSOLIDADO.md, rodadas longas do #0176 |
| Patamar muda 125 us por abertura; causa sem explicacao | AUDIO.md secao 22; caso Quantum (#0175 x #0176) |
| 90 reaberturas + 10 boots: 4-5 patamares de 125 us; boot = reabertura; fase nao separa (indicio, #0179) | TAXAS_CONSOLIDADO.md "P4 e P3 consolidados"; JSON aberturas (3a3dbe7) |
| 6 rodadas de 60 s, 297 cliques, 0 erros/underruns/perdas (#0179) | TAXAS_CONSOLIDADO.md "P4"; JSON medidas |
| S1 sem perda a 120 us de atraso/bloco e com perda a 125 us (3 taxas); S2 sem perda ate 250 us; hipotese: orcamento ~120 us no S1; janela 10/1,8/21 us do S2 NAO publicada (criterio do rig, H2) (#0182) | TAXAS_CONSOLIDADO.md "P2c"; JSON atraso_sintetico_p2c (ade6633) |
| LCPC fase 1 completa (#0189, correcoes de 2026-12-05, c08117b): espera inicial S1 125 us x S2 0; 108 pares em DOIS criterios: cadeia (S2 menor 57/igual 38/maior 13; mediana -125, media -69 us) e host/traco (S1 maior 48/igual 59/S2 maior 1); teto 123 us/mf nos dois modos, 124 ambos perdem; 216/216 passos validos; hipotese: S2 reduz ou iguala a latencia < ~120 us/mf, sem perda de quadros observada, sem subir o teto; p99 da cadeia EXPLORATORIO (37 cliques: p99 = maximo; vale com N>=100, p99,9 com N>=1000); integridade por pacote nao instrumentada; validacao longa nao feita | TAXAS_CONSOLIDADO.md "LCPC fase 1 completa (#0189)" e "Correcoes de 2026-12-05"; ORCAMENTO_TEMPORAL_DSP.md; JSON lcpc1b (3984cf8, c08117b) |
| LCPC fase 2 etapa 1 (#0192, 99a072f, 823de60): estabilidade por passo de 30 s (NAO 60 s continuos); 24/24 variantes integras de 0 a 123 us/mf; 124 invalido 6/6; recuperacao 5/6 (a1 S2 +125 us); 27 pares: cadeia S2 menor 13/igual 12/maior 2, host S2 maior 0; comparar com #0189 so com a ressalva matrizes diferentes; p99 exploratorio (~147 cliques/passo, ~882 em 3 aberturas); hipotese: vantagem do S2 e teto 123 se mantem em 30 s | TAXAS_CONSOLIDADO.md "LCPC Fase 2, P4 etapa 1 (#0192)"; JSON lcpc2 |
| #0201 (Lab, f119e27): AutoConfig 48 kHz cadeia vazia N=6, 101 passos de 30 s: p50 S2 1749-1875 us, S1 1750-2000 us; 98/101 integros; agregacao 123,00-123,70 us/mf; 125 us/mf perda real (S2 3006, S1 9417) e volta em 1,0 s; camada 3 OK, camadas 2 e 5 nao medidas; custo dos plugins no Pi (6000 blocos, 1333 us): octave pior bloco 648 us = 48,6% (criterio passa por 1,4 pp), demais < 3 us (delay 6,5); hipoteses nas duas linhas; "sugerido"/"confianca" do JSON NAO publicados | TAXAS_CONSOLIDADO.md "#0201: AutoConfig a 48 kHz e custo dos plugins no Pi"; JSON autoconf48_0201 e plugins_pi_0201 |
| #0202 (Lab, 08473f6, pacote ab6c14b): AutoConfig 96 kHz N=12, 111 passos de 30 s: p50 S2 1500-1750 us, S1 1375-1750 us; 109/111 integros (2 = sobrecarga 125 us/mf com perda real, S2 11872, S1 27092; recuperam em 1,0 s); agregacao 122,40-123,00 us/mf; piso 48->96 kHz = hipotese (1 boot por taxa); camadas 2 e 5 nao medidas; 192 kHz sem autoconf; plugins_custo a 48 kHz (NAO 96): octave 48,6%, tuner 55,6 us media/64,2 pior | TAXAS_CONSOLIDADO.md "#0202"; JSON autoconf96_0202 e plugins_pi_0202 |
| #0203 (Lab, 6a7d046): octavesp pior bloco 111,7 us (8,4%) vs octave 648 us (48,6%); tunerlite 1,2 us media/22,4 pior vs tuner 55,6/63,9; carga real 45 passos 0 perdas/erros/underruns, jitter 0,11-0,12 ms, cadeia 76 us media (pior ate 151,9), margem 8,0 vs 22,4 dB = nivel do sinal; reamostrador 2,9-3,0 (q0) e 7,7-8,0 us (q1), q1 acima do limite ~6 us; atraso do reamostrador NAO medido no Pi; hipoteses H1-H4 so como hipotese, 1 pacote 1 boot | TAXAS_CONSOLIDADO.md "#0203"; JSON plugins_pi_0203 e custo_pi_0203 |
| #0206 (Lab, e627dd5, pacote 7148859): degraus NAM+IR 96/104 FALHA, sem latencia por degrau; custo liquido D2a 13,3 / D2b 28,9 / D2c 28,3 / D3 NAO publicado (varia 29-47, passos nao integros); H3 = falhas nao vem do NAM (D0/D1 tambem falham); direto_p50 dos 8 integros D2a 1520-1634, D2b 1744-1848 us; custo por bloco 6-64 (NAM Full b6 8,3 us media, 30,1 pior; octave 645-648 us em todo bloco; tuner pico 1082 us em b24); carga real b6 630 cliques 0 perdas, jitter max 0,12 ms, gap max 57 us; autoconf/real herdados, nao entram | JSON nam_0206 (TAXAS_CONSOLIDADO ainda sem secao #0206) |
| #0208 (Lab, 28a446c, pacote df8f54e): reamostrador q2 192k media 3,9 us, pior 5,1 (q1 7,8), 96k q2 3,9; latencia do reamostrador NAO medida no Pi (referencia do PC nao publicada); reverb 2 s b6 1/2/8 salas media 3,4/10,0/58,0 us, pior 42,5/99,7/308; D3 b6 media 9,6 p50 7,4 pior 30,4; oito b6 media 114,3 p50 82,4 pior 594, 13% blocos >125 us; NAO publicado: round trip dos degraus do oito (58/60 FALHA), custo no laco do D8 (512 us = teto do estimador); H3/H4 so hipotese | TAXAS_CONSOLIDADO.md "#0208"; JSON oito_0208 |
| #0210 (Lab, f6ee59b): so 48/96 kHz (F07-F11, F15, F16, F17; 44,1 e 88,2 fora do escopo, nao publicados); custo por IR rig sim b6 media 1,3-1,6 us, p50 0,2, p99,9 18,4-19,4, pior ate 21,9 (F17 1000 ms, 18%); round trip no laco 55/56 integros, D0 p50 1750/1749 us, delta S1 0 a +125, S2 -62 a +1; antes 8/104 e 2/60; H-out e troca de cadeia = hipoteses que nao se separam; F02 (44,1 kHz) fora | TAXAS_CONSOLIDADO.md "#0210"; JSON irf_0210 |
| #0212 (Lab, 68d1c8a): so 48/96/192 kHz; F18 (192 kHz, 7067 ms) so rig sim b6 media 18,6 us, p50 0,2, p99,9 68,3, pior 93,3 (75%), 217 blocos >50%, 0 >100%, 11-14x as IRs curtas, ajuste linear previa 4,2; sem round trip; repeticao IRs 48/96 kHz: custo igual (ate 0,1 us), 55/56 nos dois, D0 p50 1750, 1 passo integro isolado com p50 6000 us (F09 S1 c0); NAO publicado: relogio do Pi (nota interna), H-balao (nao decidido), vigia, excursoes de aquecimento | TAXAS_CONSOLIDADO.md "#0212"; JSON irf_0212 |
| #0213 (Lab, 764cb74): so 48 kHz; F18 cortada 1000/2000/4000/7067 ms media 2,5/3,4/8,7/18,0 us (H-len e H-cache nao decididas; F17 vs F18-1000 mesmos taps diferem 0,8 us); D3/D8 por bloco 6/12/24/48 (D8 p99,9 553/847/905/1026 us; outlier 46134 us em D8b24 como medido); round trip S1 D0 1750/1812/2125/2562, D3 2062/2250/2312/2938, D8 2565/2621/2749/3190 us, D0b48-D0b6 750 us, D8 com carga integro so em b24/b48; NAO publicado: H6/aquecimento, H7 (teto 512 us), H9 (grep do Pi), relogio do Pi, 44,1/88,2 kHz | TAXAS_CONSOLIDADO.md "#0213"; JSON blocos_0213 |
| Secao "Caminhos fisicos do audio" (pedido do usuario via gestora, texto dele sem reescrever; EN = traducao fiel): em /latencia/#caminhos e /en/latencia/#paths, antes de "Do inicio ao estado atual"; introducao, figura (arte do usuario), 4 subtitulos e "A abordagem do Inscenity OS"; imagens em website/src/img/ (webp, ~270 KB cada), copiadas para /img/; so valores nominais (480 Mb/s, 125 us, 6/12/24 amostras), nenhuma medida | website/src/img/*.webp; fx() troca src="@@/..." por caminho relativo |
| Pagina "Inscenity OS - Beyond Audio" (pedido do usuario via gestora, texto dele sem reescrever; EN = traducao fiel; "Latency First" e "Beyond Audio" em ingles nos dois): /beyond-audio/ e /en/beyond-audio/; link no rodape de todas as paginas e chamada na home antes de "Aberto e gratuito"; texto de visao/aplicacoes, nenhuma medida, sem afirmar desempenho | pages["beyond-audio"] em pt.mjs/en.mjs; home.beyond; ui.beyond |
| Beyond Audio expandida (pedido do usuario via gestora, 09:27): texto dele mantido como nucleo; tabela de visao geral das 13 areas (estado "visao / a validar"); por area bloco (a) exigencia de tempo real, (b) por que o Inscenity OS e relevante (hipotese de aplicacao), (c) o que validar (certificacao em medicina, automotivo, energia); secao com so os numeros ja publicados em /latencia/ (destaque do JSON, 3 a 6 us, ~68 us, 2x30 min) com hipotese de leitura; "O que o Inscenity OS nao promete"; "Como colaborar" (repositorio GitHub). Sem medida nova, sem desempenho/seguranca para areas nao medidas | pages["beyond-audio"] em pt.mjs/en.mjs |
| #0216 (Lab, f46e0ce): so 48 kHz; F18 cortada 1000/1500/2000/3000/4000/7067 ms media 2,4/3,0/3,7/5,0/8,5/17,4 us, duas faixas 6,4-7,5 e 15,5-18,7 ns/particao (H-len nao decidida, H-cache em parte, localizacao nao sustentada); D8 decomposto (NAM 8x/1x 10,89; IR 7,92; NAM+IR 118,3 vs 101,8 us; IR defasada p99,9 149,2->32,6 us); fronteira 1-8 cadeias no b6 (sim e laco real, carga 0 e 62,5 us/mf); blocos de ~45 ms so no b24 como medidos com hipotese; NAO publicado: aquecimento, histograma do laco, relogio do Pi, 44,1/88,2 kHz, octave | TAXAS_CONSOLIDADO.md "#0216"; JSON fronteira_0216 |
| #0217 (Lab, 17ddc4f): so 48 kHz, rig sim; reproducao do #0216 (4 de 4 em +-10%); defasagem das IRs (p99,9 149->33 us no b6; reduz violacoes em b6/b12/b24, nao no b48, +3,1 a +5,4% de media); NAM por bloco (custo/amostra b48/b6 0,63-0,77; ajuste e so calculado); blocos >= 40 ms em 26 de 80 celulas, todos os blocos, 0 gravacoes; H-b24 do #0216 refutada (atualizacao na linha do #0216); H-tempo como hipotese; NAO publicado: relogio do Pi, 44,1/88,2 kHz, multitaxa (sem dado) | TAXAS_CONSOLIDADO.md "#0217"; JSON escala_0217 |
| #0218 (Lab, 53a291e): multitaxa A/B/C/D, so custo no rig sim, 48/96/192 kHz, 1 execucao por celula; reamostrador sozinho 1,5 us (b24) e 2,9 us (b48); D-A no p50 +1,4 a +7,6 us; B/C 2,08x e 4,42x o A; violacoes em 8 cadeias A 2978 e D 3568 (inconclusivo); latencia de 17 amostras = declarada; NAO medido: round trip e latencia do reamostrador; desacoplar transporte e DSP so como hipotese | TAXAS_CONSOLIDADO.md "#0218"; JSON multitaxa_0218 |
| #0219 (Lab, 9496c6a): 48/96/192 kHz; blocos >= 40 ms em 60 s (ir8def 4 = 0,67/10 s, instantes 9,6/25,6/40,7/55,8 s; namir8 6 = 1,00/10 s), H-tempo por criterio mas 1 execucao = sinal, periodicidade nao decidida; decomp_rt: round trip p50 1625/1500/1624 us, dentro do Pi 252 us, fora (calculado) 1373/1248/1372 us = 65,9/119,8/263,4 amostras; H-conv refutada, H-pacote nao sustentada, H-mista (a ~1,0-1,2 ms + ~24 amostras) so observacao; NAO publicado: contador de ticks do kernel, direto p50, relogio do Pi; o texto do Lab diz "indicio": aqui "sinal" | TAXAS_CONSOLIDADO.md "#0219"; JSON longos_decomp_rt_0219 |
| #0219 2o boot (Lab, c5aea16): 48/96/192 kHz, 1 boot por lado; blocos >= 40 ms: boot 1 = 4 e 6, boot 2 = 0 e 0 (nucleo 2 no boot 1, 3 no boot 2; cartoes DIFERENTES: boot 1 = 122070 MiB (~128 GB), boot 2 = 30250 MiB (~32 GB, zerado e regravado), conferido no dmesg das colheitas 20261207-112313 e -115201; CORRECAO 2026-12-07 (2x): o texto passou de 'cartao difere' a 'mesmo cartao' e voltou a 'cartoes diferentes'; proximo teste no cartao de 128 GB); H-tempo como proposicao geral refutada (atualizacao na linha dos 60 s do #0219); H-nucleo e H-boot nao separaveis (1 boot por nucleo); round trip entre boots: dif -250 a +249 us, mediana +1, 10 de 24 celulas >= 125 us; T10-T1 igual (252 us); nada decidido; "indicio" do Lab nao usado | TAXAS_CONSOLIDADO.md "#0219 - 2o boot"; JSON boot2_0219 |
| REPOSICIONAMENTO 2026-12-08 (escopo exclusivo do CLAUDE.md: SO de streaming IO -> cadeia LOPS -> IO; o site nao esta congelado, mas nao pode acrescentar nada ao SO): hero "Streams de dados. Minima latencia, deterministico."; home com 4 portas (Cadeia LOPS, Tempo real, Exemplo: rig de guitarra, Beyond Audio); maker/estudante/privacidade/rust marcados frozen (paginas no ar, fora da home/menu/"veja tambem", acessiveis por /trilhas/ e pelo rodape "Outras trilhas"); menu: Estudo de caso, Cadeia LOPS, Medicoes, Beyond Audio, Docs; saem da home os cards Kernel e PluginBoard e "Atualizacao pela rede"; so numeros ja publicados | panels[].frozen em pt.mjs/en.mjs; site-build.mjs filtra frozen na home, strip e also |
| Numeros por interface, Quantum (pedido da gestora 2026-12-08, lab/docs/QUANTUM_NUMEROS_SITE.md secao A, commit 56c2132): tabela unica em /latencia/#numeros (EN #numbers) antes de "Caminhos fisicos", 15 linhas (round trip por taxa/guarda, faixa entre pacotes, dentro/fora do Pi, bloco, S1xS2, perdas, jitter do lead, custo ganho/NAM/IR/NAM+IR, 1-8 cadeias, reamostrador) com N, config e pacote; coluna Scarlett "ainda nao medida"; 125 us declarada; NAO publicado: secao B (round trip D4/D6/D8, prazo real, blocos >= 40 ms como pior caso, nucleos), pior 45997/45206 us; IR "17 formatos" reduzida a 48/96 kHz (#0210) por escopo | TAXAS_CONSOLIDADO.md; QUANTUM_NUMEROS_SITE.md |
| ERRATA 2026-12-06 (Lab, 182b674): o autoconf rodou a 192 kHz no #0200 (d0df947), site dizia que nao: 94 passos, 92/94 integros (calculado do cenarios.csv, sem patamares.txt), p50 S2 1125-1625 e S1 1499-1624 us sem carga, carga de operacao S2 114,95 / S1 71,85 us/mf, recuperacao S2 NAO medida, camada 3 FALHA (p50 das 6 aberturas fora de 1375-1500 +-67), camadas 2 e 5 nao medidas; FALHA = S1 123,7 us/mf (27446) e S2 124 (4567) | TAXAS_CONSOLIDADO.md "#0200: AutoConfig a 192 kHz"; JSON autoconf192_0200 |
| Piso por taxa (Lab, fce5f68): aberturas do rig #0179 (mediana p50 48/96/192 kHz = 1750/1500/1375 us, N=30) e autoconf #0201/#0202 como metodos separados, nao comparaveis; 192 kHz sem S1xS2; taxa x boot = hipotese | TAXAS_CONSOLIDADO.md "Comparativo por taxa: 48 / 96 / 192 kHz" |
| #0184 na tabela "Historico experimental" da /latencia/, rotulado dado parcial (83/251 passos, sh cortou a lista); nao decide S1xS2; referencia atual = #0189 (pedido da gestora 2026-12-05) | LCPC_ANALISE_EXISTENTES.md; TAXAS_CONSOLIDADO.md "LCPC fase 1" (#0184) |
| Teste de 30 min: Quantum, 48 kHz, usb0, 9002 cliques, #0082/#0085 | AUDIO.md secao 22.1 |
| Quantum em usb0 porta 2, teclado em usb1 porta 2; so essa topologia | AUDIO.md l.583 e 798; JSON (xhci/porta) |

## Fontes do site (self-host, 2026-12-04)
Sem Google Fonts nem outra requisicao a terceiros para fontes. Arquivos em `website/src/fonts/` (copiados para `/fonts/`, cache imutavel),
subset `latin`, woff2, `font-display: swap`, obtidos do pacote npm `@fontsource/*` (fonte: Google Fonts, mesmos arquivos de antes).

| Familia | Pesos | Licenca | Autores / origem |
|---|---|---|---|
| Barlow | 500, 700 | SIL Open Font License 1.1 (`LICENSE-Barlow-OFL.txt`) | The Barlow Project Authors, github.com/jpt/barlow |
| Barlow Condensed | 800, 900 | SIL OFL 1.1 (`LICENSE-BarlowCondensed-OFL.txt`) | The Barlow Project Authors |
| JetBrains Mono | 500, 700, 800 | SIL OFL 1.1 (`LICENSE-JetBrainsMono-OFL.txt`) | The JetBrains Mono Project Authors, github.com/JetBrains/JetBrainsMono |

A OFL permite redistribuir e embutir. Conferido no deploy cd9ef842: nenhum recurso de fonte vem de fora do dominio.
**Achado:** o Cloudflare injeta `static.cloudflareinsights.com/beacon.min.js` (Web Analytics) nas paginas, fora do nosso HTML; a sessao do site nao mexe nessa
configuracao (regra), mas ela destoa de "sem telemetria" e precisa de decisao do usuario no painel da Cloudflare.

### Hospedagem e privacidade (2026-12-04)
Web Analytics da Cloudflare desligado pelo usuario (beacon sumiu do HTML, conferido em leanos.dev e www). O cabecalho NEL/Report-To da Cloudflare
(`success_fraction` 0.0: o navegador so reporta falha de conexao, nunca acesso bem-sucedido) segue ativo; /privacidade/ diz, em "Este site", que o
provedor ve os acessos e pode receber relatorios de erro de conexao. Alternativa: desligar o NEL no painel (decisao do usuario, nao da sessao do site).

## Inscenity Academy no site (2026-12-08)
| Data | Alteração |
| --- | --- |
| 2026-12-08 | Publicado **BTS-A01 v0.2** ("O caminho do som: do instrumento ao alto-falante", Behind the Sound, Temporada 0) em `/academy/behind-the-sound/temporada-0/bts-a01/` (so PT, sem hreflang EN) e indice `/academy/behind-the-sound/temporada-0/`. Autorizacao do usuario via gestora (substitui as pendencias de aprovacao do handoff). Texto lido direto de `academy/behind-the-sound/season-00/BTS-A01/article.md` (palavras 100% presentes; comentario de metadados, ficha e instrucoes ficam de fora). Diagramas Mermaid renderizados no build como SVG estatico por `website/scripts/mermaid-lite.mjs` (renderizador proprio do subconjunto usado; o Mermaid da CDN foi bloqueado no navegador, nao usado). Sem numero do LeanOS no artigo (nenhuma medicao). Build falha se faltar diagrama, ref r1..r8 ou citacao sem destino. Conversao: `website/scripts/academy.mjs`. Versao anterior do deploy: ver relatorio. | academy.mjs, mermaid-lite.mjs, site-build.mjs, style.css |
| 2026-12-08 | **Temporada 0 integrada (12 artigos)**: o gerador le `academy/.../BTS-A01..A12/article.md` (equacoes = codigo em linha, preservadas; 14 diagramas = SVG estatico; ancoras `rN` e `figura-...` preservadas; links `.md` convertidos para rotas). Lista `RELEASED` em `site-build.mjs`: **em prod so saem os artigos com liberacao registrada** (hoje so BTS-A01, v0.3 atualizando a pagina da v0.2, sem duplicar); links para artigo nao liberado ficam so texto; no dev saem todos (previa noindex). BTS-A02..A12 v0.1 prontos, aguardando liberacao registrada. Para liberar: acrescentar o ID em RELEASED e registrar nas fichas. | site-build.mjs, academy.mjs, mermaid-lite.mjs |
| 2026-12-08 | **Destaque da Inscenity Academy** (pedido do usuario): item "Academy" no menu (PT e EN; no EN leva ao indice em PT, os artigos so existem em PT), bloco na home (PT e EN) logo apos o destaque medido, com chamada para Behind the Sound / Temporada 0 e links para o indice e para o primeiro artigo, e link "Inscenity Academy" no rodape. Sem numeros do LeanOS, mensagem central do SO inalterada. Deploy anterior: a61ac4d1. | site-build.mjs, i18n/pt.mjs, en.mjs |
| 2026-12-08 | **BTS-A02..A12 v0.1 publicados** (liberacao do usuario, via gestora: "tudo que for produzido deve ser publicado"). **Regra permanente**: todo `BTS-Axx` commitado em `academy/behind-the-sound/season-00/` e publicado sem pedir OK; o gerador descobre as pastas sozinho (`RELEASED` em `site-build.mjs`, data de 1a publicacao no registro; para novos artigos ajustar a data ali). Build falha (e o item nao sai) se faltar diagrama/referencia, houver citacao ou link sem destino ou metadado interno vazar; numero do LeanOS sem fonte = avisar a gestora com a linha exata. Indice sem "Em breve"; sitemap com os 12 artigos. Fontes externas dos artigos que o curl nao abre (analog.com, celestion.com, sound-au.com, truetone.com, device.report): sao bloqueios a robo/timeout, nao conferidos por pessoa. Deploy anterior: 3911950a. | site-build.mjs |
| 2026-12-08 | **Revisao didatica da Academy publicada**: BTS-A01 v0.4 e BTS-A02..A12 v0.2 (mesmas URLs, sem duplicar), a partir da branch `codex/academy-revisao-didatica` (6656265, que ja continha toda a main/website). Publicacao direta, regra permanente do usuario (conteudo novo ou revisado da Academy sai apos as verificacoes tecnicas, sem previa nem nova confirmacao). Datas reais por versao em `website/academy-publicacoes.json` (o build de prod registra a data de hoje para versao nova; commitar o arquivo). Verificacoes: texto 100% presente nos 12, 14 SVG = 14 Mermaid, ancoras/links entre artigos validos (build falha se nao), sem metadado interno, sem LeanOS/numero medido nos artigos. Deploy anterior: 1852a1e3. | site-build.mjs, academy-publicacoes.json |
| 2026-12-08 | **Tema calmo** (pedido do usuario: "muito pesado, muito contraste, fontes muito grandes"): fundo #0a0a0b -> #16171a, texto #f4f4f1 -> #d9d9d3, suave #b4b4ae -> #a4a49e (contrastes: texto 12,6:1, suave 7,2:1, link laranja 5,7:1, botao 6,0:1; todos >= AA 4,5:1; antes 18,0:1); corpo 20px -> 17px (16px no celular), entrelinha 1,65, coluna de texto 68ch (artigo da Academy 720px); h1 104/88px -> max 50px, h2 58px -> max 30px, h3 34px -> max 21px; titulos 900 -> 800; nav 17 -> 14px; sem gradiente no destaque; bordas finas; links no texto sublinhados; rotulos de grafico e tabelas em fonte do corpo. Fontes: removidos Barlow Condensed 900 e JetBrains Mono 800 (154 KB -> 111 KB, 7 -> 5 arquivos). Verificado em desktop e 375 px (sem rolagem horizontal em 10 paginas). Conteudo e numeros inalterados. Deploy anterior: db070508. | style.css |
| 2026-12-08 | **Revisao de escrita da Academy publicada**: BTS-A01 v0.5 e BTS-A02..A12 v0.3 (branch codex/academy-revisao-didatica, e122c54; mesmas URLs; tema calmo preservado). Verificado: texto 100% presente nos 12, 14 SVG = 14 Mermaid (A03 sem o desenho hidraulico, so o equivalente eletrico), refs rN e as 3 ancoras de figura do A01 preservadas, sem metadado interno, sem LeanOS/numero medido nos artigos. Deploy anterior: fe8be046. | academy-publicacoes.json |
| 2026-12-08 | **Indice da Academy simplificado** (pedido do usuario: "ID e publicado so poluem"): sem tabela; lista ordenada de artigos, cada um com titulo (link) e a pergunta central em uma linha, numeracao discreta; saem ID, "Publicado", versao, data e "Em breve". No topo dos artigos sai ID/versao/data/idioma: fica so o caminho "Inscenity Academy · Behind the Sound · Temporada 0". ID, versao, data e estado seguem nas fichas, PUBLICATION.md e academy-publicacoes.json. Referencias a "BTS-Axx" dentro do texto dos artigos sao do autor e ficam. Deploy anterior: a3ddceca. | site-build.mjs, style.css |
| 2026-12-08 | **Revisao de compreensao da Academy publicada**: BTS-A01 v0.6 e BTS-A02..A12 v0.4 (branch codex/academy-revisao-didatica, 9f54b12; mesmas URLs; tema calmo e indice limpo preservados). Verificado: HTML ao vivo identico ao build nos 12 artigos, 14 SVG, A02 com a nova explicacao de timbre e harmonicos. Deploy 549296f1; anterior (revert) aafabffc. Registro: website/academy-publicacoes.json (0.6 / 0.4). |
| 2026-12-08 | **Temporada 1 da Academy publicada** (BTS-001..BTS-010 v0.1; branch codex/academy-revisao-didatica, base 7030e84): gerador passa a descobrir season-00 e season-01 (rotas /academy/behind-the-sound/temporada-1/ e .../bts-001/ a bts-010/), links entre temporadas resolvidos, indice proprio e seletor Temporada 0 / Temporada 1 nos indices; home mostra as duas; A12 (v0.4) agora liga a BTS-001. Verificado: HTML ao vivo identico ao build nas 13 paginas, 11 SVG, texto 100% presente, sitemap com 11 URLs novas. Deploy cf0c6eb8; anterior (revert) 549296f1. Registro: website/academy-publicacoes.json. |
| 2026-12-08 | **Temporada 2 da Academy publicada** (BTS-011..BTS-019 v0.1; commit-base 8090bbd): gerador com 3 temporadas (season-02 -> /academy/behind-the-sound/temporada-2/ e bts-011 a bts-019), seletor Temporada 0 · 1 · 2 nos indices, home com as tres, BTS-010 e indice da T1 apontam para a T2; sem pagina da T3. Verificado: HTML ao vivo identico ao build nas 12 paginas, 9 SVG, texto 100% presente, sitemap +10 URLs. Deploy 36f13bbb; anterior (revert) cf0c6eb8. Registro: website/academy-publicacoes.json. |
| 2026-12-08 | **Tabela "Numeros por interface" (/latencia/, PT+EN): linhas novas A13 e A14 da Quantum (#0226, 48 kHz)** vindas de lab/docs/QUANTUM_NUMEROS_SITE.md (commit Lab ed44b4b/5d4b0c3): A13 round trip com cadeia real na thread de audio (1 IR 1750-1999 us ... 8 NAM+IR alinhadas 2497-3617 us), com a ressalva "latencia medida, nao prova que cabe" (120 s por celula/boot); A14 custo por bloco de 8 cadeias NAM+IR (3120-3243 de 20000 blocos > 125 us). Valor anterior: nenhum (linhas novas; as demais linhas nao mudaram). Nao publicados, por pedido do Lab: D0, celulas com perda de retorno, 8 cadeias com LOPS. Deploy 9f3072e3; anterior (revert) 36f13bbb. |
| 2026-12-08 | **Revisao autoral da Academy publicada** (commit-base 2cfadee, junto do deploy 9f3072e3): A01 v0.7, A02..A12 v0.5, BTS-001..010 v0.2, BTS-011..019 v0.2 (mesmas URLs). HTML ao vivo identico ao build nas 34 paginas da Academy. Versoes anteriores (revert: deploy 9f3072e3 contem as novas; anterior com as antigas = 36f13bbb). Temporada 3 NAO integrada ainda. Registro: website/academy-publicacoes.json. |
| 2026-12-08 | **Correcao de rotulo nas linhas A13/A14 da tabela de /latencia/ (PT+EN)**, pedido do Lab (lab/docs/QUANTUM_NUMEROS_SITE.md, commit 026fe33; valores inalterados). Antes: "cadeia real na thread de audio" (A13) e "simulador do rig (1 thread, nao a thread de audio)" (A14). Agora: "cadeia real no processo rig de usuario (nucleos 0-2, sem afinidade), IO USB no nucleo 3 do kernel"; "N cadeias" = N em serie num unico board (saida de uma alimenta a seguinte), referencia de capacidade, nao requisito; A14 = rig sim no mesmo processo, sinal sintetico. Nao se afirma teste de cadeias independentes nem em varios nucleos. Deploy 9166ef05; anterior (revert) 9f3072e3. |
| 2026-12-08 | **Metodo do round trip da A13 explicado em /latencia/ (PT+EN)**, pedido do Lab (QUANTUM_NUMEROS_SITE.md, commit 11fe4a7; valores inalterados): "medido por limiar" = instante em que a leitura ve o 1o quadro com |v| > 60.000 (-43 dBFS) no clique de saida da cadeia, apos 0,5 ms de silencio, datado em multiplos de ~125 us; diferencas de 1 a 3 microquadros entre celulas podem ser forma/ganho do clique, nao latencia de processamento (exemplo no site: 2 IR abaixo de 1 IR); nao se escreve que um componente "soma" tempo. Linhas de cadeia vazia (A1-A12) inalteradas. Deploy 9dce8a67; anterior (revert) 9166ef05. |
| 2026-12-09 | **Temporada 3 da Academy publicada** (BTS-020..BTS-031 v0.1): gerador com 4 temporadas (season-03 -> /academy/behind-the-sound/temporada-3/ e bts-020 a bts-031), seletor Temporada 0 a 3 nos indices, home com as quatro, BTS-019 e indice da T2 apontam para a T3; sem pagina da T4. Verificado no ar: 200 em cada URL, HTML ao vivo identico ao build nas 47 paginas da Academy, 12 SVG, texto 100% presente, sitemap +13 URLs. Deploy 83d30ca7; anterior (revert) 9dce8a67. Registro: website/academy-publicacoes.json. academy.inscenity.com (Worker) nao alterado. |
| 2026-12-09 | **Temporada 4 da Academy publicada** (BTS-032..BTS-040 v0.1; commit-base d40d59d): gerador com 5 temporadas (season-04 -> /academy/behind-the-sound/temporada-4/ e bts-032 a bts-040), seletor Temporada 0 a 4 nos indices, home com as cinco, BTS-031 e indice da T3 apontam para a T4; sem pagina da T5. Verificado no ar: 200 em cada URL, HTML ao vivo identico ao build nas 57 paginas da Academy, 9 SVG, texto 100% presente, sitemap +10 URLs. Deploy 5621743a; anterior (revert) 83d30ca7. Registro: website/academy-publicacoes.json. |
| 2026-12-09 | **Temporada 5 da Academy publicada** (BTS-041..BTS-054 v0.1; commit-base cd73e0f): gerador com 6 temporadas (season-05 -> /academy/behind-the-sound/temporada-5/ e bts-041 a bts-054), seletor Temporada 0 a 5 nos indices, home com as seis, BTS-040 e indice da T4 apontam para a T5; sem pagina da T6. Verificado no ar: 200 em cada URL, HTML ao vivo identico ao build nas 72 paginas da Academy, 14 SVG, texto 100% presente, sitemap +15 URLs. Deploy 3ee2d688; anterior (revert) 5621743a. Registro: website/academy-publicacoes.json. |
| 2026-12-09 | **Academy: sem codigos soltos no corpo** (pedido do usuario via gestora: "nomes compreensiveis"): links para outro artigo agora mostram o TITULO entre aspas (nunca BTS-Axx/BTS-0xx); citacoes [R1] viram o nome curto da fonte ("Autor, Titulo") em parenteses, com consecutivas unidas; o titulo de cada item da lista de referencias tambem e o nome da fonte (ancoras #rN e rotas inalteradas). Fontes em academy/: A12 (BTS-001 e BTS-048 como links por titulo) e BTS-054 (frase com codigo removida). Vale para as 66 paginas T0-T5; HTML ao vivo identico ao build, sem R1/BTS- visivel no corpo. Deploy 66f5b4b6; anterior (revert) 3ee2d688. |
| 2026-12-09 | **Temporada 6 da Academy publicada** (BTS-055..BTS-064 v0.1; commit-base 338626f): gerador com 7 temporadas (season-06 -> /academy/behind-the-sound/temporada-6/ e bts-055 a bts-064), seletor Temporada 0 a 6, home com as sete, BTS-054 e indice da T5 apontam para a T6; sem pagina da T7; ja com links por titulo e citacoes pelo nome da fonte. Verificado no ar: 200 em cada URL, HTML ao vivo identico ao build nas 76 paginas da Academy, 10 SVG, sitemap +11 URLs. Deploy f88463de; anterior (revert) 66f5b4b6. Registro: website/academy-publicacoes.json. |
| 2026-12-09 | **Tabela "Números por interface" (/latencia/, PT e EN): linhas A15 e A16 novas, provisórias** (Lab #0228, commit 580bc50 do lab): A15 round trip por limiar com NAM/IR a 96/192 kHz (com NAM a cadeia roda a 48 kHz + reamostrador q2; 1 boot, 2 passadas; não é "cabe"); A16 custo p99,9 por bloco no áudio real. A1–A14 inalteradas; Scarlett "ainda não medida". Verificado no ar: 200 em apex/www PT/EN, 1,241 ms intacto, sem noindex, leanos.dev 301. Deploy 53c9275a; anterior (revert) f88463de. |
| 2026-12-09 | **A16 (/latencia/, PT e EN): ressalva de blocos acima de 125 µs** (Lab, commit e0a6bb1): 1 bloco de 126,8 µs (5.6, 48 kHz), 1 de 134,6 µs (5.6, 192 kHz), 3 (pior 157,6 µs) em 3.5 a 192 kHz; A15 sem "perdas". Verificado no ar (200 apex/www PT/EN, 1,241 ms ok, sem noindex). Deploy e87c2569; anterior (revert) 53c9275a. |
| 2026-12-09 | **A15 e A16 (/latencia/, PT e EN) marcadas "Método anterior (saída processada). Será substituído quando a nova rodada terminar."** (pedido da gestora: nova rodada com saida=original). Números mantidos. Deploy 5f5c3724; anterior (revert) e87c2569. |
| 2026-12-09 | **Correcao de registro (sem deploy):** as fichas publication.md de BTS-A01..A12, BTS-001..019 e os PUBLICATION.md das temporadas 0, 1 e 2 traziam a URL errada ".../temporada-N/behind-the-sound/" (rota inexistente; o Pages devolve 200 para qualquer rota). Corrigido para a rota real ".../temporada-N/bts-xxx/", conferida contra o build e o sitemap; academy-publicacoes.json nao guarda URLs. |
| 2026-12-09 | **Marca aplicada (simbolo B Seis amostras + laranja Brasa #f0682a, docs/marca v1.0 aprovada pelo usuario, repassada pela gestora):** acento #ff5a00 -> #f0682a no style.css; logo horizontal do kit (fundo escuro; o site so tem tema escuro) no cabecalho; favicon.svg/.ico, apple-touch 180, icones 512 e maskable, site.webmanifest, theme-color, og:image 1200x630 PT/EN (img/og-brasa-*.png) e twitter:card. Diagramas e artigos da Academy NAO alterados (decisao 3 das diretrizes em aberto). Deploy 0b96a388; anterior (revert) 6d98b971 (que e este mesmo trabalho com og-en em cache de borda; reverter de verdade = 5f5c3724). Licao: nao sondar URL nova antes de propagar, o edge guarda o fallback HTML por 24 h (og-en.png); resolvido trocando o nome. |
| 2026-12-09 | **Tabela /latencia/ (PT e EN): linhas A17 e A18 novas, provisórias** (Lab #0231, commit f1826fb do lab, método saída = original): A17 round trip por limiar (mede IO e temporização, não o som; sem "cabe"; sem p99); A18 custo p99,9 por bloco, com tardios (>125 µs) listados e 3.6 a 192 kHz como limite medido. A15/A16 mantidas como "método anterior". Deploy ac73cadc; anterior (revert) 0b96a388. |
| 2026-12-09 | **/latencia/ (PT e EN): linha "Round trip com cadeia real no processo rig de usuario" rotulada "Medicao anterior (3 boots, 48 kHz, saida processada), outra configuracao; nao comparavel com A17 e A18"** (pedido da gestora); numeros intactos. Deploy 3ba6bffa; anterior (revert) ac73cadc. |
| 2026-12-09 | **/latencia/ (PT e EN): "saida processada" removida do rotulo da linha antiga (#0226)**, pois o metodo do #0226 nao foi verificado (pedido da gestora; o Lab confirma na fonte). Rotulo agora: "Medicao anterior (#0226, 3 boots, 48 kHz), outra configuracao; nao comparavel com A17 e A18". Deploy d25d590f; anterior (revert) 3ba6bffa. |
| 2026-12-09 | **/latencia/ (PT e EN): rotulo final da linha antiga (#0226):** "Medicao anterior (#0226, 3 boots, 48 kHz, saida processada: padrao do codigo na epoca, nao registrado no pacote), outra configuracao; nao comparavel com A17 e A18" (fonte do Lab: rig.rs SAIDA_ORIG=false; inferencia do codigo, nao registro do pacote). Numeros intactos. Deploy 0d4fe477; anterior (revert) d25d590f. |
| 2026-12-09 | **Tabela /latencia/ (PT e EN): linhas A19 e A20 novas, provisorias** (Lab #0239, commit bdecd79 do lab, saida=original): A19 round trip por limiar com 2 e 4 cadeias (8 = regime de perdas, sem numero; paralelo = 1 thread; sem 'cabe'; sem p99); A20 custo p99,9 por bloco com varias cadeias (4 cadeias com tardios 5 a 17640 de 240000; 8 cadeias em perdas = limite medido). Deploy cadf3d6e; anterior (revert) 0d4fe477. |
| 2026-12-10 | **Tabela /latencia/ (PT e EN): linha nova 'Round trip, cadeia vazia, soak de 10 min a 192 kHz (provisoria)'** (pedido do usuario via gestora; fonte #0242 transport_i, soak_global): p50 1036 us, p99 1037, p99,9 1038, max 1041, n=3001, 0 perdidos/underruns/erros; so 1 soak, nao repetido (menor p50 dos 20 inicios = 1161 us, degraus de 125 us; causa em investigacao, #0243); cadeia vazia; sem afirmar mesmo microquadro nem garantia. Destaque da home (1,241 ms) inalterado. Deploy 975c0bfe; anterior (revert) cadf3d6e. |
| 2026-12-10 | **Home e estudo de caso: 1,036 ms (provisorio) no bloco do Quantum + tabela detalhada de /latencia/ em painel recolhido** (pedido do usuario via gestora). Barra 'InscenityOS, transporte direto, sem cadeia DSP (192 kHz), provisorio, 1 rodada' = 1,036 ms (soak 10 min #0242, n=3001, 1 rodada nao repetida; menor dos 20 inicios 1,161 ms; cadeia vazia; sem afirmar microquadro nem garantia), primeira; 1,241 ms segue como valor reproduzido logo abaixo. Destaque grande, titulo/subtitulo do bloco e 3 cartoes da home citam os dois. 1,036 ms e constante PROV em site-quantum.mjs (nao esta em docs/resultados_quantum.json; BEST segue vindo do JSON = 1,241; titulo do estudo de caso e /latencia/ continuam 1,241). Deploys: db58657b (final), 73d7622f (so barra + painel); anterior ao conjunto (revert) 975c0bfe. |
| 2026-12-10 | **Novo estudo de caso: multitaxa (PT /estudo-de-caso/multitaxa/, EN /en/case-study/multirate/)**, provisorio (pacote #0245, 1 boot, 2 passadas; Lab colheita #0245): 3 graficos (round trip por cadeia 48 x 96 kHz, custo por bloco, blocos tardios com 4 cadeias), tabelas, ressalvas (cadeia vazia varia, H3 sem prova, 2 falhas de integridade, sem comparacao externa). Botao na home e link no estudo da Quantum; sitemap +2. Deploy 66b29173; anterior (revert) 20770ad-era db58657b. |
