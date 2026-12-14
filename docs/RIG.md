# `rig`: o player de boards do LeanOS e o pacote do PluginBoard (modo LOPS) (contrato v0)

> **Atualização 2026-12-14 (decisão do usuário):** o `rig` só abre o `rig.txt` UMA vez e roda IO → cadeia → IO. Foram **removidos**: leitura de MIDI e o mapa `midi` (as linhas `midi` do `rig.txt` continuam aceitas pelo `rigpkg` e são **ignoradas**, com um aviso no início), tela/`draw` dentro do laço (`tela=`), presets (`presets.txt`, `grava_s=`), troca de board ao vivo (teclas 1/2/3, `p/n/m`, fade) e os ganhos de entrada/volume por MIDI. As seções 7.1/7.2 e os trechos de MIDI/tela abaixo descrevem o comportamento ANTERIOR. Veja `docs/MEMORIA_RIG.md`, seção 10.

O `rig` é o player do PluginBoard (antigo VSTBoard, `C:\tmp\apps\vstboard`) no LeanOS. A edição é no PluginBoard
(Windows, **modo LOPS** (antigo "modo LeanOS"; a configuração do PluginBoard aceita `modo = "leanos"` como alias)); ele gera um **pacote**; o `rig` toca o pacote no Pi 500. Este documento é o contrato
entre os dois lados. Veja `docs/PLUGINS.md` §7 (plano) e `docs/LOPS.md` (formato dos plugins).

Escopo da v0: **só o que existe hoje**: plugins LOPS `com.leanos.nam` e `com.leanos.ir` e os estágios
internos (ganho de entrada, gate, EQ, volume). Nenhum plugin novo é parte desta fase.

## 1. O pacote

Uma pasta (nome livre, minúsculas, sem espaços) copiada para o cartão, em `/dados/<pacote>` (partição exFAT)
ou, enquanto não houver `/dados`, em `/rig/<pacote>` (FAT):

```
<pacote>/
  rig.txt            manifesto + boards (texto, seção 2)
  models/*.nbn       modelos NAM convertidos (scripts/nam2nbn.py ou o conversor do PluginBoard)
  ir/*.nbi           IRs convertidas (48 kHz)
  plugins/*.plg      (opcional) módulos LOPS nas versões usadas; sem isto vale /plugins do sistema
```

Todos os caminhos do `rig.txt` são **relativos à pasta do pacote**, com `/` e em minúsculas. Nada fora da pasta
(`..` é recusado).

## 2. `rig.txt` (v0)

Texto UTF-8, uma instrução por linha, `#` começa comentário, espaços separam campos, texto com espaços entre
aspas duplas. Linhas em branco são ignoradas. Primeira instrução útil: `lops-rig 1`.

```
lops-rig 1
name "Show de sexta"
sample_rate 48000            # so 48000 na v0
block 64                     # opcional: 16, 32, 64 (padrao) ou 128 amostras; blocos menores = menos latencia
input 1                      # canal de entrada da interface (1 a 6); padrao 1

module com.leanos.nam  plugins/nam.plg     # opcional: de onde vem cada modulo
module com.leanos.ir   plugins/ir.plg

midi cc 20 next              # controles MIDI (qualquer canal e aparelho): CC, nota ou Program Change
midi cc 21 prev
midi note 36 mute
midi note 37 board 2
midi pc board                # Program Change N escolhe o board N+1
midi cc 7 volume -60 6       # CC 0..127 vira dB no volume de saida do rig
midi cc 8 in_gain -12 12     # idem, no ganho de entrada
midi cc 9 param com.leanos.nam size 0 1        # CC 0..127 vira um PARAMETRO de plugin (1a instancia no board atual)
midi cc 10 param com.leanos.ir:2 level -30 0   # ":2" = a 2a instancia desse plugin no board

board "Limpo Marshall"
  in_gain  -3                # dB, antes de tudo (padrao 0)
  gate     -60 6 1 50 100 -80    # abre_dB histerese_dB ataque_ms hold_ms soltura_ms piso_dB (opcional)
  plugin com.leanos.nam  model=models/mesa.nbn  size=1.0
  eq     hp   80   0    0.707    # tipo freq_Hz ganho_dB Q (varias linhas; tipos: hp lp lowshelf highshelf peak)
  eq     peak 800  3    1.0
  plugin com.leanos.ir   ir=ir/cab.nbi   mode=0  level=0
  plugin com.leanos.ir   ir=ir/sala.nbi  mode=1  level=-12
  volume -3                  # dB, depois de tudo (padrao 0)
end

board "Distorcido"
  ...
end
```

Regras:

- **Ordem do sinal**: `in_gain` → `gate` → as linhas `plugin` e `eq` **na ordem em que aparecem** → `volume`.
  Mono do começo ao fim (a saída vai para os dois lados do par principal).
- `ramo` (sem argumentos, dentro do board; linha de base 2026-12-08): o que vem a seguir é um **novo ramo em paralelo**.
  Sem `ramo` o board é série (como sempre). Com K ramos, cada um recebe a **mesma** entrada (depois de `in_gain` e `gate`),
  roda os seus estágios em série, e as saídas são **somadas e divididas por K** antes do `volume`. Os ramos rodam um depois do
  outro na mesma thread e no mesmo bloco: não acrescentam latência, só custo. `ramo` antes do 1º estágio ou ramo vazio é erro.
- `threads 1|2` (cabeçalho, fora de board; fase 3 da linha de base, 2026-12-09; padrão 1): com `2`, num board com 2 ou mais
  `ramo`, a thread principal roda a 1ª metade dos ramos e uma thread auxiliar do rig roda o resto, no **mesmo bloco**
  (fork-join: a principal espera a auxiliar e soma; sem pipeline, nenhum bloco a mais). Board em série ignora (uma série não se
  divide sem pipeline). Escalonador e afinidade intocados: o núcleo de cada thread por bloco sai na linha `INFO threads`.
- Modo MALHA (`rig vivo ... malha varre`), lb1r 2026-12-09: `porta_ms=N` deixa a porta da saída aberta N ms (em tempo, igual nas 3
  taxas; sem a opção, 96 quadros = 2 ms a 48 kHz e 0,5 ms a 192 kHz). Com 96 quadros, IR com pré-atraso (3.3: 2,4 ms) ou subida lenta
  (3.5) saía toda depois de a porta fechar e o 2º retorno nunca vinha (round trip N/A na lb1 #0228). `saida_db=N` (dB inteiros) é um
  ganho de MEDIDA depois da cadeia (não é plugin; a integridade compara antes dele): a malha física perde ~23 dB e, com a cadeia vazia
  em 0 dB, o 2º retorno (~-49 dBFS) fica abaixo do limiar do kernel (-42,9 dBFS). Por abertura da porta o rig grava
  `picos_NNN.txt` (pico da saída da cadeia, instante do pico e da 1ª amostra acima de -42,9 dBFS) e a linha `INFO varre_pico`.
  No autoconf: `porta_ms=` vai a todas as células; o degrau `D0G` é a cadeia vazia com `saida_db=` (`d0_db=`, padrão 18).
- `saida=original` (decisão do usuário 2026-12-09 10:00; pacotes LB lb1/lb2/lb3): a cadeia roda inteira em cada bloco (custo, prazo e
  temporização iguais), mas sai a CÓPIA DA ENTRADA do bloco, escrita no mesmo instante em que o processado seria escrito; o processado
  passa por `black_box` e é descartado. Junto com `saida_db=18` (teto de -3,1 dBFS): a cópia em 0 dB voltaria a ~-49 dBFS, abaixo do
  limiar. Mede o atraso de BLOCO (espera, cálculo, escrita, filas e USB); NÃO mede o atraso algorítmico da cadeia (pré-atraso de IR,
  atraso de grupo do reamostrador) nem o som (nível, forma, qualidade). Coluna `saida` no degraus.csv. A lb1r ficou obsoleta.
- `plugin <id> [chave=valor ...]`: a chave é o nome de um **asset** do descritor (o valor é um caminho do pacote;
  o arquivo é lido e entregue a `load_asset`) ou o nome de um **parâmetro** (o valor é um número, limitado ao
  intervalo do descritor). Chave desconhecida é erro. Ex.: NAM: `model`, `size`; IR: `ir`, `mode`, `level`.
- `module <id> <caminho>`: se faltar, o `rig` procura `/plugins/<último trecho do id>.plg` (ex.: `nam.plg`).
- A **setlist** da v0 é a ordem dos `board` no arquivo; o `rig` mostra e troca de um em um.
- **Controle MIDI** (`midi ...`, só dados de controle; não toca notas): `cc <n> next|prev|mute|board <b>` age na subida
  (valor ≥ 64 depois de < 64), `note <n> next|prev|mute|board <b>` no note-on, `pc board` usa o Program Change como
  número do board, `cc <n> volume <min> <max>` e `cc <n> in_gain <min> <max>` movem o nível de 0 a 127 entre `min` e
  `max` dB. `cc <n> param <plugin>[:<k>] <nome> <min> <max>` move um **parâmetro de plugin** (`size` do NAM, `level` e
  `mode` da IR...) da `k`-ésima instância (padrão 1) desse plugin **no board atual**; no board que não a tem, a tela
  avisa e nada acontece. Até 64 mapeamentos, sem repetir o mesmo disparador; o `rigpkg` verifica faixas, nomes de
  parâmetro e boards inexistentes (aviso se nenhum board tem a instância).
- Limites: até 64 boards, 16 estágios por board, nomes até 31 caracteres. Excedeu: o pacote é recusado.

Erros (arquivo desconhecido, plugin ausente ou recusado, asset inválido ou de taxa diferente, board vazio...) vão
para a tela do `rig` com o número da linha; o board com erro fica **marcado e pulado**, os outros tocam.

## 3. Comportamento do `rig` (v0)

- Abre o pacote, carrega os módulos de que algum board precisa e **monta todas as cadeias antes de tocar**
  (os modelos e IRs ficam na RAM; trocar de board não lê o cartão).
- Entrada: um canal da interface USB (Quantum ES 2, 48 kHz, 24 bits); saída: par principal, mesmo sinal nos
  dois lados. Bloco de 64 amostras.
- Troca de board com **fade curto** (cerca de 20 ms) para não estalar; o board que sai continua rodando até o
  fade acabar.
- Controles: tecla seguinte/anterior (D6 e teclado: `n`/`p`, setas), **mudo** (tecla `m`), Menu volta ao menu.
  O mapa MIDI de gatilhos está na seção 2 (`rig.txt`); controle contínuo por CC ainda não existe.
- Tela: nome do pacote, board atual (n de N), **uso de CPU** (média e pior caso do bloco, em % do orçamento),
  nível de entrada e de saída, contagem de falhas do áudio (fila vazia).
- Modo `sim` (`rig sim [pacote]`): sem interface de áudio, processa um sinal sintético e mostra o custo de cada
  board (serve para conferir um pacote no QEMU ou sem a Quantum).

## 4. O que o PluginBoard (modo LOPS) precisa respeitar

Estas são as regras de **validação** do modo LOPS, também verificadas pelo `rig` ao abrir o pacote:

1. Só plugins LOPS com id conhecido (`com.leanos.nam`, `com.leanos.ir`); nada de VST3/VST2/CLAP.
2. Só os estágios internos da seção 2 (`in_gain`, `gate`, `eq`, `volume`); nós do PluginBoard sem equivalente
   (Delay, Octave, Gm/SoundFont, Mixer com várias portas...) são **recusados** por enquanto, com mensagem clara.
3. Cadeia **linear e mono** por board (nada de ramos paralelos na v0).
4. 48 kHz; modelos `.nbn` e IRs `.nbi` já convertidos e dentro do pacote; nomes de arquivo em minúsculas.
5. **Orçamento de CPU**: soma dos custos estimados da cadeia abaixo do limite (o `rig` toca até 4 cadeias de
   NAM Full + caixa + sala a 54,6% de pior caso em um core; para um board só, o alvo é ficar abaixo de 50% do
   orçamento de 1333 µs por bloco). Custos de partida (Pi 500, 2,4 GHz, bloco de 64, medidos no `nambench`):
   NAM Full ≈ 68 µs, NAM Lite ≈ 24 µs, IR de caixa de 4 mil taps ≈ 10 µs, IR de sala de 2 s ≈ 9 µs, estágios internos ≈ 1 µs cada (conferido com o `rig sim` no Pi: boards de 92, 80 e 36 µs).
   São estimativas: ajustar com medidas.
6. Limites da seção 2 (boards, estágios, nomes).

Ao **Gerar pacote (modo LOPS)**, o PluginBoard grava a pasta da seção 1: `rig.txt` conforme a seção 2, os arquivos
convertidos e (opcional) os `.plg`. Um **verificador** do lado do PC (o mesmo código do `rig`, compilado para o PC)
relê o pacote gerado e confere as regras acima; só então o PluginBoard avisa "pronto".

## 5. Versões e compatibilidade

`lops-rig 1` é a v0 deste documento. Instruções desconhecidas em `rig.txt` são **erro** (não ignoradas): é
melhor recusar do que tocar algo diferente do que se editou. Uma versão nova (`lops-rig 2`) pode acrescentar
instruções; o `rig` recusa versão que não conhece.

## 6. Estado da implementação (2026-11-30)

**Feito:** `rigpkg` (leitor, escritor, verificador; 14 testes) e o app `user/src/bin/rig.rs`:
- abre `/dados/rig` (se tiver `rig.txt`) ou `/rig`, ou a pasta dada: `rig [sim] [pasta] [n=<blocos>]`;
- valida com `rigpkg::check`, monta **todos** os boards antes de tocar (plugins pelo `lops::host`, EQ e gate
  de `nam::fx`); board com erro (arquivo ausente, plugin recusado, regra do modo LOPS) é **pulado** com a
  mensagem e o número da linha, os outros tocam;
- `rig sim`: mede o custo de cada board com um sinal sintético e mostra ao lado do custo estimado do `rigpkg`
  (confere a tabela de custos);
- ao vivo: entrada da Quantum (`ulib::capture`, canal 1 = L, 2 = R), cadeia do board atual, saída (`audio_write`,
  mesmo sinal nos dois lados); troca de board com fade de 20 ms; mudo; tela com CPU (média e pior caso por
  bloco), picos e perdas; usa `rt(true)` (cores 2 e 3 do áudio);
- kernel: a captura USB agora gera evento em **todo** pacote (antes, 1 em 8) e o anel de eventos do xHCI foi
  de 128 para 1024 entradas, para o `rig` receber as amostras sem buracos (o `espectro` ganha o mesmo).

**Pacote de demonstração:** `sdcard/files/rig/rig.txt` (3 boards: NAM + caixa + sala, "seco" e Lite). O
`sd-stage.ps1` copia para `rig/models` e `rig/ir` os arquivos de `models\` que ele cita.

**Para o app entrar no cartão:** o `rig` precisa estar numa tecla do estúdio D6 (painel "Apps do LeanOS"); só
os apps de teclas são compilados e gravados.

**Limites conhecidos da v0:**
- **Latência** (veja a seção 7): corrigida no kernel geral (thread de áudio própria e fila curta); medida no Pi com a Quantum: ~3,9 ms de escrita → leitura com `lat=2.5` (`docs/AUDIO.md` §5); falta medir com a guitarra.
- Entrada só dos canais 1 e 2 da interface (o kernel entrega L e R). O `rigpkg` aceita `input` de 1 a 6, mas `rig.rs` só distingue 1 e 2: 3 a 6 tocam o canal 1 em silêncio (item C-20 de `docs/CONFORMIDADE.md`).
- Setlist = ordem dos boards. O mapa MIDI de gatilhos e os presets de parâmetros (6.1/7.2) existem; o que falta é CC contínuo.
- Teclas do D6: 1 anterior, 2 seguinte, 3 mudo; ainda sem ícones próprios.

## 7. Latência: o que foi feito e como medir

Antes (v0 inicial), o caminho todo era de **~70 ms**: fila de saída adiantada em 58 ms (configuração de teste) e a
thread USB acordando a cada 10 ms (o tick do escalonador é de 100 Hz, então `ksleep(5)` dormia 10 ms). Mudanças no
kernel geral (sem criar um kernel separado; essa decisão fica para depois da medida):

- **Interrupter 1 do xHCI só para o áudio** (confirmado no Pi 500: cada um dos 2 controladores do RP1 tem **4 interrupters**, então o 1 existe e sobram o 2 e o 3 para separar captura e saída se um dia precisar): os TDs de áudio (saída, feedback e captura) apontam para um anel de
  eventos próprio. A **thread de áudio** lê só esse anel, sem a trava dos controladores e sem disputar eventos com
  teclado, D6 e MIDI (o `deck_flush` do D6 segurava a trava por ms).
- **Thread de áudio** (`audio_thread` em `src/drivers/usb.rs`): no modo normal acorda a cada ~10 ms (como antes);
  no **modo de baixa latência** (`ulib::audio_latency(us)`, syscall 47) roda **sem dormir** num core reservado
  (cores 2 e 3 só rodam threads "rt"), cedendo a vez a cada volta ociosa. Com 4 cores o resto do sistema fica nos
  cores 0 e 1.
- **Fila de saída curta:** `lead_us` (padrão do `rig`: modo tardio, 1,0 ms, `lat_us = 1000 | LATE_FLAG` em `rig.rs`; `lat=3` é opção) em vez de 58 ms; mais 1 bloco de silêncio de folga
  inicial (1,3 ms) para absorver o jitter entre o laço do `rig` e a thread de áudio.
- **Laço do `rig`** gira sem dormir por ~0,5 ms por volta (dormir custaria um tick de 10 ms).

**Blocos menores (feito, 2026-11-30):** o formato LOPS ganhou o bit `BLOCK_IS_ARG`; o **NAM e a IR (v2)** aceitam blocos de 16, 32, 64 e 128 (no NAM a saída é **idêntica** em qualquer bloco; na IR com bloco ≠ 64 caixa e sala usam a convolução não uniforme, erro de arredondamento ~1e-7 contra a convolução direta) e o pacote ganhou a instrução `block N` (`rigpkg` verifica; `rig sim block=16` testa sem editar o pacote). No Pi (`rig sim block=32`) os blocos menores saem **mais baratos** por amostra (boards de 92/80/36 µs por 64 amostras ficaram em ~80/59/23; pior caso por bloco de 32 ≈ 137 µs); o `block_overhead` do bloco 16 ainda não foi medido.

**Jitter do sistema:** `rig jitter [segundos]` roda um laço num core reservado, com 2 processos ocupando a CPU, e conta os intervalos acima de 5 µs a 2 ms, com e sem a reserva de core. É o piso de jitter do escalonador/tick/interrupções, sem precisar da Quantum. **Medido no Pi (10 s, 2 processos de carga): com a reserva de core, nenhum intervalo acima de 5 µs; sem a reserva, 500 intervalos de 10 ms.** O kernel geral basta para o jitter de escalonamento; o que falta é a disputa de USB/DMA, que só a Quantum mostra.

**Estimativa** do caminho todo (a confirmar no Pi): coleta de um bloco de 64 (1,3 ms) + DSP (0,1 ms) + folga (1,3 ms)
+ adiantamento (3 ms) + USB e conversores da Quantum (2 a 4 ms) = **cerca de 8 a 10 ms**.

**Como medir:** ligue a saída principal L na entrada 1 da Quantum (com volume baixo) e rode, no shell, `audio lat 3`
(adiantamento de 3 ms; `audio lat 0` mede o modo normal). Ele toca um clique, mede o tempo até voltar pela captura
(20 vezes) e mostra mínimo, mediana e máximo. A latência de um `rig` é essa medida + ~1,5 ms (bloco e DSP).
`audio info` mostra o modo, o maior intervalo da thread de áudio e as perdas.

**Quando cortar mais (kernel "appliance"):** se o mínimo medido ficar bom mas o **máximo** (jitter) estourar com o
sistema ocupado, ou se o piso for maior que o desejado, o próximo passo é um perfil do kernel só para o `rig`
(app ligado ao kernel, sem processos nem escalonador nos cores de áudio, mesmo código com feature do Cargo).

### 7.1 Meta de latência (referência de mercado)

Comparativo de 23 pedaleiras (Leo Gibson, 2022; entrada analógica até saída analógica): Boss GT-1000 e GX-100
**1,0 ms**, Strymon Iridium e NUX Amp Academy 1,1 ms, Mooer GE 300 1,8 ms, Line 6 HX Stomp e Helix 2,0 a 2,1 ms,
Quad Cortex 3,0 ms, Kemper Stage 3,1 ms, Fractal FM3 3,2 ms. Referência para o rig: **1 ms é excelência, 3 ms é
competitivo**, medido de ponta a ponta (com a Quantum: conversores e USB incluídos).

Orçamento do software hoje (bloco fixo de 64) e com blocos menores (estimativas, a confirmar com `audio lat`):

| Parte | Bloco 64 (hoje) | Bloco 32 | Bloco 16 |
|---|---|---|---|
| Coleta de um bloco da captura | 1,33 ms | 0,67 | 0,33 |
| Folga inicial (jitter) | 1,33 | 0,67 | 0,33 |
| Adiantamento da saída (**medido: o menor estável é 2,5**; a 2,2 a saída não volta) | 2,5 | 2,5 | 2,5 |
| DSP (NAM + IR) | 0,1 | 0,1 | 0,1 |
| **Software** | **5,3 ms** | **3,9 ms** | **3,3 ms** |

Somado ao que **não é o lead** na Quantum (**~1,5 ms medido por extrapolação**: conversores + USB + nossa coleta;
`docs/AUDIO.md` §5), o caminho fica em **~6,8 / 5,4 / 4,8 ms** (bloco 64 / 32 / 16): acima da meta de 3 ms. (A tabela
anterior supunha adiantamento de 1,0 e 0,5 ms; a medição no Pi mostrou que abaixo de ~2,3 ms a saída da Quantum não
volta.) Para chegar perto da meta é preciso blocos de 16 a 32 amostras (NAM e IR hoje exigem 64: o NAM aceita qualquer
tamanho, a IR precisa de partição inicial menor, convolução não uniforme com cabeça de 16 ou 32), baixar o adiantamento
mínimo (causa do corte em 2,2 ms ainda desconhecida) e jitter baixo. O passo seguinte de arquitetura (**liberado pelo usuário em 2026-12-01: ver `docs/RIG_KERNEL.md`**), se o piso medido da Quantum (~1,5 ms fora o lead) permitir, é rodar o DSP **dentro da
thread de áudio do kernel, por pacote USB** (sem a passagem pelo app), o que justifica o perfil "appliance".

### 7.2 Presets de parâmetros por board

Cada board lembra os parâmetros movidos por CC (`midi cc N param ...`): trocar de board e voltar mantém o valor. Os valores
também vão para **`<pacote>/presets.txt`** (no máximo 1 gravação por segundo, mesmo com o knob em movimento) e são
reaplicados ao ligar. Linhas `board plugin:k parametro valor` (board a partir de 1; `#` é comentário); dá para editar à
mão. Sem o arquivo valem os valores do `rig.txt`. Para voltar aos do pacote, apague o `presets.txt`. A gravação não é
segura contra queda de energia (um corte durante a escrita pode perder os presets; o `rig.txt` não é tocado). QEMU: o
valor lido do arquivo foi aplicado e o arquivo regravado durante a varredura de CC.

## 8. Boot direto no `rig` (`/autostart`)

Se existir o arquivo **`/autostart`** na raiz do cartão, o LeanOS liga **direto nesse programa** em vez do menu. A
primeira linha útil (sem `#`) é `programa [argumentos]`; sem `/` o programa é `/bin/<nome>`:

```
# /autostart: o rig de palco
rig /rig lat=3
```

Quando o programa termina (tecla Menu do D6 ou `q` no `rig`), o kernel abre o **menu** como sempre, e o shell vem
depois dele. Sem o arquivo nada muda. Se o programa não existir ou falhar ao iniciar, o menu abre normalmente
(`Sistema: autostart falhou ...` no boot). **Para voltar ao boot normal**, apague o `/autostart` no cartão (no Windows,
o arquivo fica na raiz da FAT). Para ligar: ponha um arquivo `autostart` em `sdcard\files\` e monte a imagem (ele é
copiado para a raiz; o `.gitignore` o deixa fora do git, é uma escolha de cada cartão).

## 9. Modelos NAM e IRs são de quem usa (licenças)

O LeanOS **não distribui nenhum modelo NAM nem IR**. Cada pessoa traz os seus (`.nam` e `.wav` convertidos para `.nbn` e
`.nbi`) e os põe no próprio pacote. Os pacotes de demonstração e os de teste locais usam os modelos do dono do cartão e ficam
só no cartão dele: `models\` e `sdcard\files\pb\` estão no `.gitignore` e **nunca** entram no git nem em distribuição.

## 10. Teste do pacote do PluginBoard (`/pb`)

- `rig selftest` já valida o `/pb` sem som (pacote, boards, custo por bloco; rodada do pacote #0057: 90,5 µs médio e 170 µs no pior caso).
- `rig vivo <pasta> pb [fonte=teste] [secs=20]` toca o `/pb` ao vivo e conta perdas, erros e underruns. `fonte=teste` injeta um sinal de teste (-20 dBFS) na cadeia e deixa a saída muda (no loopback ninguém injeta sinal; sem isso a cadeia roda sobre silêncio). Sem a fonte, com o
  cabo de loopback o `rig` escreve na saída; board com ganho acima de 0 dB realimenta. A linha de plano é `rig_pb`
  (`sdcard/files/testes/rig_pb/teste.sh`, que chama `rig vivo pb fonte=teste secs=20`).

## 11. Settle do fluxo (round trip de ~1,64 ms)

O round trip de um fluxo recem-iniciado cai num de varios patamares em passos de 125 us (docs/AUDIO.md §26.6). O `rig` assenta o fluxo antes de tocar:

- **Onde:** `rig vivo ...` e `rig dsp ...` fazem o settle por padrao (`assentar=off` pula); o `rig` interativo so com `rig assentar` (precisa do loopback Main 1 -> entrada 1, ~6 s a mais).
- **Regra:** mede 5 s de clique alinhado; se o p50 for <= 1700 us (patamar 1639 aceito + 60 us), segue. Senao reinicia o fluxo (reinicio leve, ~125 ms) e mede de novo, **no maximo 4 reinicios**. Se ainda estiver acima, PARA e mantem o fluxo, avisando "patamar +1 degrau". Sem retorno no loopback (nenhum clique volta) nao reinicia nada.
- **Linha de resultado:** `assentar: OK, round trip N us ... com K reinicio(s)` ou `assentar: patamar +1 degrau mantido ...`, no `resultado.txt` do vivo/dsp.

### 11.1 Vigia e teste do `vivo` com o `/pb`

- **Vigia:** o `vivo` arma uma thread vigia. Se o laço não terminar em `secs + 8` s (ele travou), o vigia grava `resultado.txt` com
  `FALHA vivo_travou` (fase em que parou: 0 início, 1 pacote carregado, 2 rig ligado, 3 no laço, 4 laço terminado; blocos feitos e perdas),
  devolve o modo de baixa latência e encerra o programa. Cada fase tem o seu prazo: fases 0-2 (carga, settle, ligar o rig) 120 s desde o início; laço `secs + 8` s desde a ENTRADA no laço; fim `secs + 18` s desde a entrada no laço (`rig.rs`). (Antes o prazo do laço contava desde o início do vivo: o settle de uso, que leva 8 s no QEMU e até ~30 s com reinícios do fluxo, gerou um falso `vivo_travou` no #0152, com o laço ainda rodando: 5860 blocos = 7,8 s de laço.) O resultado traz `vivo_tempos` (antes do laço x laço), `vivo_nucleos`, `vivo_clip` e, se o vigia disparar, `vigia_laco` (heartbeat) e `kernel_audio`. Assim o teste nunca fica preso nem depende do usuário apertar Menu.
  `trava=teste` prende o laço de propósito (só para testar o vigia).
- **Teste no QEMU (aparelho de áudio falso):** `.\scripts\qemu-vivo-pb-test.ps1 [-Secs 10] [-Seconds N] [-Trava] [-Dsp] [-Rep]` (`-Dsp` testa o `rig dsp`; `-Rep` o cenário B, `rig_pb_rep`) toca o `/pb` com os modelos locais de
  `sdcard\files\pb` e confere que o vivo termina sozinho e grava o resultado (`-Trava` confere o vigia). No QEMU o custo por bloco não vale
  (emulação lenta). Observado: em cerca de 1 de 10 execuções o laço do vivo travou no QEMU (fase 3), causa ainda desconhecida; o vigia pega.

## 12. Protecao contra clipping: no PluginBoard, nao no kernel (decisao de 2026-12-03)

Nao ha limitador obrigatorio no kernel nem no `rig`. O contrato que o PluginBoard usa para proteger a saida e o que ja existe no formato (nenhuma mudanca de `rig.txt`, continua `lops-rig 1`):

- `volume <dB>` por board (secao 2, depois de tudo, padrao 0) e `midi cc <n> volume <min> <max>` (volume de saida ao vivo). O export do pacote deve gravar um `volume` **seguro por padrao** (negativo) em todo board com ganho acima de 0 dB (NAM+IR sem `volume` satura: o /pb de teste com -20 dBFS deu pico 1,496 e 0,52% das amostras acima de 0 dBFS).
- A indicacao de clipping (medidor de pico/clip) e do PluginBoard (tela de edicao); o `rig` ja conta amostras saturadas nas linhas de pico do resultado do `rig vivo`.
- A cadeia do /pb nao muda durante os benchmarks de latencia da fase 1 do Player; `out_volume`/`out_mute` como campos novos so entram junto do `lops-rig 2` (combinado com a sessao do Player).

## 13. Latencia real pela cadeia: modo MALHA (`rig vivo <pasta> [passa|pb] malha block=N secs=S`)

Fase 1 da campanha do Player (decisao da gestora de 2026-12-03): medir a latencia de ponta a ponta COM a cadeia DSP na malha, em N = 16/32/64/128, passa-direto (`passa`) e `/pb` (cadeia atual, sem mudar nada).

**Como mede** (cabo Main 1 -> entrada 1, como o `audio lat`):
1. A cada 200 ms o `rig` escreve um clique (48 quadros de 6 000 000, ~-3 dBFS) na PROPRIA fila de saida (no inicio de um bloco) e avisa o kernel (`audio_soak_ctl(14)`): esse e o t0. O clique nao passa pela cadeia.
2. O motor do kernel (`src/drivers/audio_soak.rs`, modo MALHA, op 12) le a captura por um SEGUNDO cursor (`cap_read_s`, nao consome: o rig segue lendo pelo dele). O 1o retorno acima do limiar e `T1` = round trip DIRETO (inclui a fila de saida do rig).
3. O `rig` ve o clique na entrada, processa o bloco pela cadeia e abre uma porta de saida por ~2 ms (so ele passa; senao a malha fisica realimentaria a cadeia); depois fecha por 150 ms. O clique volta pela segunda vez: o primeiro quadro acima do limiar depois de >= 0,5 ms de silencio e `T2` = tempo do 1o ao 2o retorno = round trip PELA CADEIA (captura -> bloco -> cadeia -> saida -> malha -> captura).
4. Acrescimo da cadeia = `T2 - T1` por clique (mesma fila de saida nos dois, por isso a diferenca isola coleta do bloco + custo + escrita). O calculado (`N/48 ms` + custo medio) vem ao lado, separado do medido.

**Resultado** (`malha_direto`, `malha_cadeia`, `malha_acrescimo`, `malha_custo`, `malha_calculado`, `malha_tabela`): p50, p99, p99,9 (posto exato), maximo, custo medio/P99/P99,9/maximo por bloco, violacoes de deadline (bloco acima da janela N/48 ms), perdas, erros e underruns. Clique perdido (sem 1o ou 2o retorno) = FALHA (`malha_sem_perda_clique`); sem clique valido = FALHA (`malha_cliques`); ausencia = N/A, nunca 0.

**Jitter, duas metricas com nomes distintos** (nao misturar com os "3-6 us/min" do AUDIO.md, que e a dispersao dentro de um patamar):
- `jitter_dentro_patamar`: dispersao (max - min) DENTRO de um patamar de latencia (patamares separados por > 62 us entre valores ordenados; mostra o pior patamar e a mediana, so patamares com >= 3 cliques).
- `transicoes_entre_patamares`: quantas vezes cliques consecutivos mudaram de patamar (saltos de ~125 us, o microquadro USB) e a lista de patamares com contagem.

**Limites honestos**: a porta trunca a cauda de uma IR longa (so interessa a primeira passagem acima do limiar de -43 dBFS); a deteccao e por limiar, entao o "clique que voltou" pela NAM+IR e o primeiro quadro acima do limiar, nao o pico; a granularidade e a do microquadro (125 us). Taxas 44,1/88,2/96 kHz: N/A (dependem do transporte, sessao rig). Teste: `sdcard/files/testes/rig_malha` (8 rodadas de ~50 s, `limite=600`); QEMU: `scripts/qemu-vivo-pb-test.ps1 -Malha|-Camp -Modo passa`.

### 13.1 Correcoes depois do #0155 (primeira rodada no Pi, usb0/xhci0 porta 2)

- **Acrescimo esperado.** Um processador de blocos atrasa QUALQUER amostra em exatamente N/48 ms + custo (junta N amostras e devolve na mesma posicao do bloco seguinte), seja qual for a fase do clique no bloco. O `passa` do #0155 bateu (N/48 + 40 a 85 us). O `/pb` NAO bateu (273/163/71 us em N=16/32/64, abaixo de N/48; `cadeia_p50` = 4000 us igual nos tres): fisicamente impossivel para a cadeia sozinha, entao a diferenca T2 - T1 esta somando outra coisa (suspeita: fila de saida do rig diferente entre a escrita do clique e a escrita do bloco da cadeia, no modo tardio, sob a carga do NAM+IR). Ate a decomposicao abaixo explicar, os numeros do `/pb` NAO valem como latencia da cadeia.
- **Fase do clique.** O clique ia sempre no inicio de um bloco de saida: o acrescimo media uma fase so. Agora o clique comeca em quadro aleatorio 0..N-1 do bloco (`audio_soak_ctl(14, off)`: t0 = escrita + off/48 kHz), e `malha_limite` conta cliques acima de N/48 + custo maximo + 250 us.
- **Decomposicao** (`malha_decomposicao`): o kernel exporta o instante absoluto do 1o retorno de cada clique e o rig registra quando viu o bloco e quando terminou a escrita da saida; sai: 1o retorno -> rig ve o bloco; -> escrita concluida; escrita -> 2o retorno (fila de saida + malha, comparavel ao direto). Mostra onde esta cada parcela.
- **Jitter do direto no rig** (pior 455 us no `/pb`, 5 us no `passa`): o t0 do clique e o fim do `audio_write` do rig no laco do usuario (cores 0-2), com a fila "tardia" e a saida em pacotes de 125 us; a fase de escrita varia com o escalonamento e a carga do NAM+IR, ao contrario do transporte puro medido na thread do core 3 com a escrita alinhada ao microquadro. Quando os patamares se encostam, o agrupamento (> 62 us) os funde e o "dentro do patamar" passa a incluir varios degraus.
- **Pastas de resultado.** O teste usava `n$2_$3` e o shell leu `$2_` como variavel vazia: todas as rodadas gravaram em `npassa`/`npb` (so a ultima, N=128, sobreviveu). Agora `$3$2` (passa16, pb64...). As linhas do resumo (tabela por N) estavam corretas.
- **Lead**: `rig_malha_lead` mede N=32 com lat=1.0/0.5/0.25 ms (tardio), passa e `/pb`, para achar o menor adiantamento estavel com cadeia.

### 13.2 Fase 2: N = 48, 256 e 512 (so na campanha de latencia)

- `block=48|256|512` na linha de comando do `rig vivo` (nao no `rig.txt`: o contrato segue 16/32/64/128; o `rigpkg::check` continua recusando esses blocos no arquivo). O `rig` aceita esses blocos so com o override.
- **passa** (ganho + EQ do host, sem plugins): N = 16/32/48/64/128/256/512.
- **pb completo** (NAM + 2 IR): 16/32/64/128. Em 48/256/512 a linha sai `modo=pb N=.. N/A: a IR so aceita 16/32/64/128` (a convolucao particiona em potencia de 2 entre 16 e 128).
- **pb-nam** (`estagio=1`, so o NAM): 48/256/512. O plugin NAM passou a aceitar 48/256/512 (o `nam` ja processava qualquer bloco; `nambench` mede 6..256).
- Tabela unica: uma linha `malha_tabela` por N e modo, com N/A explicito onde nao existe. Rotulos: `passa` = "passa-direto, sem plugins"; `pb-nam` = "NAM sem IR".

### 13.3 Piso do lead com a cadeia (`rig vivo <pasta> [passa|pb] malha varre block=N [ini=us] [passo=125] [seg=6] [min=125]`)

Objetivo do usuario (2026-12-03): espremer o adiantamento/fila de saida do rig (~2,1 ms dos 4,12 ms do total em N=16 no #0155) e medir o piso de cada N e de cada cadeia. Roteiro em pacotes incrementais:
1. **Varredura** (este): para cada N e cadeia, baixa o lead em passos de 125 us (modo tardio) a partir de 2 ms + N/48, 6 s por passo com a malha fechada pela cadeia, ate o primeiro passo INSTAVEL (underrun, erro, perda de bloco, violacao de deadline, clique perdido ou menos de 5 cliques validos). Por passo: total pela cadeia (p50/p99/p99,9/max), direto, acrescimo, jitter nas duas metricas, custo P99,9/max, erros/underruns/perdas. Fim: `varre_piso` (menor lead estavel e a margem ate o primeiro passo instavel) e `varre_tabela`. Teste: `rig_malha_varre` (passa e /pb, N=16/32/64/128).
2. Tirar o que sobra alem do lead: PRIME (hoje 1 bloco de silencio), arredondamento de pacote de 125 us, escrita do rig alinhada ao microquadro (como a thread do core 3), prioridade/afinidade do laco do rig.
3. /pb: o piso e o pior caso do bloco (custo P99,9 + jitter); medir e descrever o que limita.
4. Re-medir a tabela N=16/32/48/64/128/256/512 (passa, /pb) no lead minimo.
Regras mantidas: sem limitador no kernel, sem mudar a cadeia, sem guitarra, so medido. O `rig_malha_lead` (N=32, 3 valores) fica substituido por esta varredura.

### 13.4 Minimo com a cadeia, todos os N (pacote #0163)

`rig_malha_varre` cobre passa N=16/32/48/64/128/256/512, pb N=16/32/64/128 e pb-nam N=48/256/512 (pb completo em 48/256/512 = N/A: a IR so aceita 16/32/64/128). Lead de 2500 us para baixo (passo 125 us; 250 us em N=256/512), 5 s por passo. Saidas por N: `varre_piso`/`varre_tabela` (minimo estavel e margem), `varre_decomp` (decomposicao medida por passo: espera do bloco, software do laco, cadeia, escrita, escrita->2o retorno, fila de saida), `varre_resposta` (a frase) e `varre_evitavel`. No QEMU uma execucao com ini=2500 passo=250 travou uma vez no passo 1250 (laco no ler-captura; o vigia registrou); nao reproduziu com ini=1500, tratada como artefato do aparelho falso ate aparecer no Pi.

### 13.5 Proximo item: N automatico (aprovado pelo usuario, depois dos resultados do #0163)

Ao carregar a cadeia, o rig mede alguns segundos o custo por bloco (media, P99,9, maximo) e escolhe o menor N cujo pior caso fique abaixo de uma margem do prazo N/48 (ex. 70%; a margem segura sai da varredura do #0163). Mostra "N=32 / 0,67 ms / margem 45%" e avisa se a margem cair em uso (sobe um degrau). Rig/kernel: sessao Player; UI e escolha no PluginBoard: sessao PluginBoard. So comeca depois dos resultados do pacote com todos os N.

### 13.6 Diagnostico de arquitetura: caminho do rig x transporte direto do kernel (campanha, Fase A)

Pergunta do usuario: por que a cadeia vazia aumenta tanto a latencia? Referencia: clique do kernel ~1,51 ms (melhor) / ~1,64 ms (patamar). Medido no Pi (#0155, passa): clique escrito pelo rig ~3,75 ms (direto) e ~4,1 ms pela cadeia em N=16; acrescimo da cadeia = N/48 + 40..85 us. Ou seja, dos ~2,2 ms acima da referencia, a CADEIA responde por N/48 + custo; o resto ja existe no caminho DIRETO do rig (sem DSP).

Passo a passo (onde cada microssegundo entra) e estado da medida:
1. Hardware+USB (entrada+saida, ~0,5 ms): piso, igual no kernel e no rig. Nao evitavel.
2. Guarda/adiantamento do modo tardio (lead, hoje 1,0 ms = 8 pacotes, `lead_packets_for` trunca em pacotes de 125 us): o kernel escreve em `done + lead`; o rig herda. Medido: varredura do lead (#0163) acha o menor lead estavel; tambem engloba o prefetch do xHCI (nao separavel).
3. Acordar: a thread de audio (core 3) NAO dorme (poll ocupado, sem interrupcao), o laco do rig gira em spin; custo de acordar ~ passo do laco. Medido: [1b] software do laco (varre_decomp).
4. Copia da captura: leitura por syscall dos pacotes ja concluidos. Dentro de [1b].
5. Coleta do bloco: N/48 (inerente ao processamento por bloco; 333 us em N=16, 125 us so em N=6). Medido: [1a] por posicao da amostra.
6. Custo da cadeia: medido [2] (10..80 us em cadeia vazia/ganho).
7. Chamada de escrita (syscall + copia para a fila PCM): medido [3].
8. PRIME (1 bloco de silencio escrito ao ligar, `prime=` na linha de comando, padrao 1): soma N/48 de espera na fila de saida PARA SEMPRE (a fila nao esvazia sozinha). Efeito medido indiretamente pela sonda da fila (q_*); NAO variado no #0163.
9. Fila PCM FIFO entre o rig e `fill_late`: o audio espera atras do que o rig ja escreveu; ocupacao em regime = PRIME x N/48 + jitter de escrita. Medido: [4] e q_probe (so no Pi).
10. Arredondamento de 125 us: o lead trunca para pacotes; a escrita nao e alinhada ao microquadro; ate 1 pacote de erro/jitter (patamares de 125 us). Medido: transicoes_entre_patamares / jitter_dentro_patamar.
11. Fila de 32 pacotes de silencio (LATE_DEPTH): em teoria nao soma (o audio sobrescreve a partir de `safe`); o risco e o cursor atrasado "pular". Medido: LATE_JUMPS (contador existente), nao isolado.
12. `done` so avanca no IOC dos eventos (1 a cada pacote no tardio): `safe` pode ficar ate 1 volta atras. Nao medido separadamente.

O que o #0163 ja prova: decomposicao 1a/1b/2/3/4 por clique, profundidade da fila de saida (q), piso do lead por N e cadeia, direto x cadeia no mesmo lead, jitter. O que NAO prova (precisa mudar o desenho/ligar chave): efeito de PRIME=0, escrita direta no slot sem fila PCM, DSP dentro da thread de audio, bloco = 1 pacote (N=6), prefetch do xHCI isolado.

Desenhos a avaliar (por pacote testavel, cada um medido contra o #0163):
A. `prime=0` (so CLI, ja existe): tira N/48 da fila. Barato, 1 rodada.
B. Escrita alinhada: escrever no proximo slot que o xHCI ainda nao buscou (`safe` exato), sem a fila PCM intermediaria.
C. DSP na thread de audio (core 3, poll ocupado): processa cada pacote assim que chega e escreve no slot `safe`: sem syscall, sem espera do laco do rig, sem PRIME. Com N=6 (um pacote) o acrescimo da cadeia tende a custo + coleta de 1 pacote (~125 us): a meta "<= 125 us acima do direto" so e atingivel com bloco de 1 pacote E processamento no proprio laco do USB. Com N=16 o limite inferior e 333 us + custo.
D. Sem fila de silencio de 32: preencher so ate `safe` (reduz risco de cursor pular; nao reduz latencia por si).
Provavel ganho: o maior item nao e a cadeia e sim o ~2,2 ms do caminho do rig (itens 2, 8, 9, 10); a cadeia vazia so soma N/48 + custo.

### 13.7 Fase A da campanha (pacote P2a): S0/S1/S2, blocos alinhados, laboratorio sem folgas

Chaves novas do `rig vivo` (opt-in, o padrao nao muda): `cadeia=vazia` (S1: so a copia do bloco, sem ganho nem EQ), `cadeia=ganho`
(S2: um unico ganho 1.0), `fila=N` (profundidade da fila do modo tardio em pacotes, padrao 32; o kernel impoe lead + 2; syscall
`audio_soak_ctl(16, n)`, restaurada a 32 na saida do rig), `prime=0` (ja existia). Blocos 6/12/18/24/36/96/192/384 liberados so por
`block=` (campanha). Metricas novas: `fase_bloco_pacote` (bloco em pacotes de 6 quadros, ALINHADO ou nao, e as leituras da captura
por quadros mod 6: mostra se o fluxo entrega pacotes na quantidade nominal), `acumulo_entrada`/`varre_acumulo` (maior acumulo na fila
de ENTRADA do rig: acima de 1 bloco o rig esta atrasado e o atraso vira latencia fixa, porque o laco nao tem recuperacao).

Teste `rig_faseA`: descoberta (lsusb/audio: alternates com bSubslotSize/bBitResolution e taxas do clock), S0 (`rig lead ... kernel`),
S1/S2 em N = 6 12 16 18 24 32 48 64 96 128 (20 s, lead 1,0 ms), laboratorio sem folgas em S1 N = 6 12 16 (prime=0; fila=1; guarda
0,5 ms; tudo junto) e a guarda reduzida ate falhar (varredura de 1500 us a 125 us, S1, N = 6 12 16 com prime=0 e N=16 padrao).

Correcoes vindas do #0163 (Pi): (1) o vigia da varredura era global e curto demais: matou todas as varreduras longas com a varredura
ainda andando (o "travou em ler captura" era o vigia, nao um laco preso); agora o vigia e por passo (seg + 30 s) e cada passo grava
`varre_parcial.txt` na hora. (2) /pb N=64/128 no lead 2,5 ms: direto 88 ms / 68 ms e nenhum clique pela cadeia: acumulo na entrada
do rig (4096 quadros = 64 blocos de 64 = 85 ms, o teto da fila de entrada) que nunca se recupera; agora medido por passo e, no
rearme entre passos, o excesso acima de 1 bloco e descartado (informado).

### 13.8 Bloco = 1 microframe, sem folgas (pacote rig_microframe)

Pedido do usuario: 6 execucoes, 48 kHz/N=6, 96 kHz/N=12, 192 kHz/N=24, cada uma com (a) round trip direto do kernel (S0, `rig lead ... modo=piso kernel`,
guarda 0,5 a 0,125 ms) e (b) pelo rig com a cadeia vazia sem folgas (S1: `cadeia=vazia prime=0 fila=1`, guarda de 1,0 ms a 125 us, `continua` =
nao para no primeiro passo instavel e registra `varre_quebra`). Linhas da varredura agora trazem min/p50/p95/p99/max do direto e da cadeia e a
duracao de cada passo. 96 e 192 kHz ficam N/A neste pacote: o kernel normal abre o fluxo so a 48 kHz (a taxa so e escolhida no kernel-rig, com
audio.cfg e reinicio) e o rig e a medida (soak/malha) assumem 48 kHz. A descoberta grava as taxas declaradas pelo clock (GET_RANGE).

### 13.9 Bloco = 1 microframe em 48/96/192 kHz: S0 e S1 (rig e INLINE) - pacote em 2 boots

Pedido do usuario (6 execucoes): 48 kHz/N=6, 96 kHz/N=12, 192 kHz/N=24, cada uma com S0 (round trip direto do kernel) e S1 (cadeia vazia sem folgas).
- **Passagem INLINE** (novo, `audio_soak` modo 2 da malha, syscall op 12 com 2): a propria thread de audio (core 3) copia a captura para a saida
  pacote a pacote (bloco = o que chegou = 1 microframe), sem app, sem PRIME, sem syscall por bloco. O clique de medida (0,25 ms, curto para o 2o
  retorno nao se sobrepor ao 1o) e escrito pela passagem NO LUGAR das amostras (a fila nao cresce) e a marca t0 e o instante em que entra na
  fila. Porta: so as amostras do 1o retorno (a partir da posicao exata da deteccao, cursor P <= cursor do detector) passam; o resto sai em
  silencio. `rig inline <pasta> [secs=5] [leads=1000,500,250,125]` mede T1 (direto), T2 (pela passagem) e o acrescimo por guarda.
- **Boot 1 (kernel normal)**: `rig_microframe` = descoberta, 48 kHz S0 (`rig lead modo=piso kernel`), S1 pelo rig de usuario (`cadeia=vazia
  prime=0 fila=1`, guarda 1,0 ms -> 125 us, `continua`), S1 inline (`rig inline`) e `rig taxas micro` (plano so com 96000/192000 que a Quantum
  declara no GET_RANGE; o que ela nao declara sai N/A).
- **Boot 2 (kernel-rig, `config-rig.txt` por cima de `config.txt`)**: para cada taxa do plano o kernel-rig mede S0 (guarda 1,0/0,5/0,25/0,125 ms,
  20 cliques) e S1 inline (mesmas guardas, 5 s), acrescenta a `/dados/testes/rig/taxas.txt` e reinicia sozinho na proxima taxa; no fim apaga
  o plano. Depois: `config-normal.txt` por cima de `config.txt`.
- O detector agora ignora o que passa do limiar antes da marca t0 (a marca pode estar no futuro, com o clique ainda na fila).

### 13.10 De onde vem o ~8 ms do rig (#0166) e o pacote rig_folgas
- Dado do #0166 (48 kHz, N=6, cadeia vazia, sem folgas): kernel S0 direto 1,82 ms; rig direto 9,63 ms, a diferenca (~7,8 ms) esta toda na
  parcela [4] da decomposicao (escrita -> 2o retorno), ou seja, audio parado na FILA DE SAIDA antes do anel, nao na cadeia nem no transporte.
- Dado do #0167 (mesma config): o acumulo de entrada DURANTE cada passo da varredura foi so ~1,3 ms e o excesso e constante entre os passos
  (o direto cai 125 us por passo junto com a guarda): o atraso foi posto UMA vez, antes dos passos, e ficou.
- **Causa (achada no QEMU com a sonda `laco_voltas_longas`)**: a TELA do rig (`draw`: limpa a tela e reescreve ~10 linhas a cada 500 ms)
  roda DENTRO do laco de audio. Cada desenho para o laco por 4-5 ms no QEMU; o 1o (com os custos de primeira vez) por ~9 ms. Nesse tempo a
  captura acumula; o `pump` le tudo, a fila de entrada enche (teto `blk*64` = 384 quadros = **8 ms** com N=6) e os blocos saem juntos para a
  fila PCM. Dai em diante produtor = consumidor: o MAIOR atraso visto fica PARA SEMPRE (degrau; os seguintes, menores, sao absorvidos por
  ele), e o que passa do teto vira perda de entrada. Com N maior o teto e maior; o /pb de 88 ms (#0163) e o mesmo mecanismo com N=64.
- QEMU, N=6 sem folgas, guarda 125 us: com tela 8,4 ms de direto (degrau de 8000 us aos 10 ms); sem tela 3,5 ms (sobrou a 1a volta,
  3 ms); sem tela + volta de aquecimento antes do dreno 1,72 ms, 0 perdas (sobram degraus de ~1 ms do proprio QEMU).
- Conserto no `rig vivo`: `tela=0` por padrao (o vivo mede audio; `tela=1` reproduz o defeito) e 1 volta de aquecimento antes do dreno.
  O APP rig ao vivo ainda desenha no laco: o conserto la e tirar a tela do laco de audio (thread propria, syscalls 44/46) - pendente.
- A VARREDURA (`varre`) tinha o mesmo defeito por outro caminho: entre passos o rig fica parado (analise + gravar varre_parcial.txt) e o
  acomodar de 400 ms lia a captura acumulada de uma vez. Agora a captura e descartada no INICIO do passo, antes de bombear (fora da medida),
  e a varredura tambem roda sem tela e com aquecimento. QEMU, N=6 sem folgas: 8,4 ms -> 1,6-1,8 ms de direto em todos os passos.
- Backlog: tirar a tela do laco do app (docs/BACKLOG_RIG.md). #0169 = rig_folgas + a varredura S1 N=6 sem tela.
- Hipotese refutada: PRIME/guarda/fila de 32 do tardio NAO explicam os ~8 ms (sao us, nao ms; o kernel com as mesmas folgas mede 1,8 ms).
- A sonda antiga (`q_med` 250 us) so amostrava com a fila PCM vazia: era cega para esse acumulo. A nova (op 15) amostra a cada volta da
  thread de audio o anel a frente do ultimo pacote concluido e a fila PCM (min/media/max, us); no QEMU (aparelho falso) ela fica n 0.
- Instrumentos no `rig vivo`: `laco_voltas_longas` (voltas do laco acima de 700 us, instante e duracao), `acumulo_degraus` (instante desde o inicio do laco e tamanho de cada subida acima de 2 blocos), `fila_saida`
  (sonda do kernel), `dreno=0|1` (padrao 1: descarta a captura acumulada ANTES do laco, nunca durante; durante seria descartar amostras).
- Pacote `rig_folgas` (~5 min, guarda 125 us tardio, cadeia vazia, 15 s cada, uma variavel por vez): N=6 sem folgas com tela=1, com dreno 0 e 1,
  N=6 prime=1 (padrao), N=6 fila=32 (padrao), N=16 sem folgas com dreno 0 e 1, N=32 sem folgas, N=32 com folgas. Instavel e resultado.
- Se o Pi confirmar degraus no meio do laco, o conserto e arquitetural (sem descartar amostras): o rig nao pode ler a captura em rajada e
  escrever tudo; a saida tem de ser escrita contra o relogio do anel (ou o DSP vai para a thread de audio, P-C), nao por disponibilidade.
- **Resultado no Pi (#0169, out\testes\20261203-213416; Quantum em usb0 xhci0@0x1f00200000 porta 2, high-speed; N=6, cadeia vazia, guarda 125 us):**
  - tela=1: direto 2,83 ms e cadeia 3,0 ms. Cada desenho custa ~1,67 ms no Pi e deixa um degrau de ~1,1–1,2 ms a cada 500 ms.
    A fila PCM fica com média de 1,0 ms. A tela sozinha NÃO chega a 8 ms no Pi.
  - O ~8 ms do #0166/#0167 vinha da VARREDURA: parada entre passos, e o acomodar bombeava o acúmulo até o teto de 384 quadros.
    O excesso era constante por passo.
  - tela=0 + aquecimento: nenhum degrau, fila PCM média 0. Direto 1,73–1,83 ms, cadeia p50 2,0 ms, acréscimo p50 141 us,
    0 perdas e 0 violações.
  - dreno 0/1, prime=1 e fila=32 não mudam nada relevante.
  - Varredura S1 N=6 sem tela: estável em TODOS os passos até 125 us. A 125 us: direto p50 1731, cadeia p50 1874,
    acréscimo p50 143 / p99 331 us.
  - N=16: cadeia 2,12 ms (acréscimo 374). N=32: 2,50 ms (707). N=32 com folgas: 2,37 ms (688).
  - O rig de usuário com cadeia vazia chegou ao inline (~2,0 ms).

### 13.11 Taxas altas no rig de usuario, kernel NORMAL, 1 boot (pacote rig_192u, 2026-12-04)
Decisão do usuário: pausar o kernel-rig e testar 192 kHz em espaço de usuário.
- **Mínimo no kernel:**
  - `usb_audio::WANT_RATE` (syscall `audio_soak_ctl` op 17; 0 = 48 kHz) vale no próximo `setup_audio`, nos DOIS kernels.
  - Quem pede reinicia o fluxo por inteiro (op 9 arg 1: reset da porta + enumeração, o mesmo caminho do boot).
  - Um boot novo sempre volta a 48 kHz. O audio.cfg continua só no kernel-rig.
  - Op 18 = linha DIAG (`usb_audio::diag_text`: taxa, GET_CUR, CS_CLOCK_VALID, pacotes IN min/max e vazios, quadros por pacote OUT,
    feedback, erros, underruns, pico c1..c6).
- **No rig:**
  - `rig taxa <pasta> hz=N` (pede, reinicia, confere a taxa ativa, DIAG de 2 s);
  - `rig diag <pasta>`;
  - blocos 11 e 22 aceitos por `block=` (1 microquadro a 88,2/176,4 kHz);
  - o rig lê a taxa do fluxo no início (`hz()`) e converte quadros em tempo por ela: janela do bloco, prazo, acúmulo, decomposição;
  - `vivo_config` e `varre_taxa` mostram a taxa. A cadeia do pacote (EQ etc.) segue calculada para 48 kHz; a cadeia vazia não depende da taxa.
- **Pacote rig_192u (~5 min):**
  - 96000/N=12 (controle), 192000/N=24, 176400/N=22 e 88200/N=11;
  - cada taxa: `rig taxa` + varredura S1 (cadeia vazia, sem folgas, sem tela, guarda 1,0 → 0,125 ms, 4 s por passo) + DIAG depois;
  - no fim volta a 48 kHz.
  - Taxa que não abre: FALHA `taxa_N` e a varredura roda na taxa que ficou; `varre_taxa` diz qual. Nunca simula.
- QEMU (aparelho falso, sem xHCI): o reinício não acontece (FALHA esperada); o roteiro roda inteiro.
