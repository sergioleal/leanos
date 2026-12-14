# Memória do rig no caminho de tempo real (alocador bump, `midi_poll`)

Origem: pedido "esse modelo de gestão de memória precisa ser visto e otimizado". Escopo: só o que o caminho entrada → cadeia LOPS → saída
aloca. Nada de escalonador, afinidade ou driver. Medida com `rig memmidi` (`scripts\qemu-memmidi-test.ps1`, QEMU raspi4b, sem Pi).
Dado medido é dado; interpretação está como hipótese (H1…).

## 1. Modelo de memória hoje

| Camada | O que é | Arquivo |
|---|---|---|
| Kernel | `linked_list_allocator` em 32 MiB, com liberação, atrás de SpinLock | `src/mm/heap.rs` |
| Apps de usuário (`rig`, `cadeia`, `autoconf`, `nambench`) | `#[global_allocator]` **bump**: bloco fixo no `.bss` (rig: 56 MiB), `NEXT` só avança, `dealloc` não faz nada | `user/src/bin/rig.rs:41-70` |
| Plugins LOPS | `HostAlloc` repassa ao `h_alloc` do rig, portanto o mesmo bump | `lops/src/global_alloc.rs`, `rig.rs:74-79` |

Consequência: qualquer `Vec`, `String`, `format!` ou `clone` que rode depois da montagem do pacote consome heap **para sempre**; o heap de 56 MiB
acaba (alocação devolve null, o app aborta) e não há reaproveitamento.

## 2. Alocações no laço de tempo real (antes da mudança)

O laço é `on_tick` → `pump` (spin de ~0,5 ms) → `midi_poll` → `draw`, tudo na mesma thread do rig.

| Onde (arquivo:linha original) | O que aloca | Bytes | Frequência |
|---|---|---|---|
| `rig.rs:1342` `midi_poll` | `self.midi.clone()` (Vec de `MidiMap` + 2 `String` por mapa `Param`) | ~500 B com 6 mapas (cresce com o nº de mapas, máx. 64) | **por evento MIDI** |
| `rig.rs:1346-1374` | `format!` para `last_midi` | ~16–60 B | por evento que casa um mapa |
| `rig.rs:1485` `draw` | `format!`/`to_string` do adiantamento | ~16 B | a cada 500 ms (2/s) |
| `rig.rs:1265-1274` `save_presets` | `String` nova + 1 `format!` por entrada | ~50 B × entradas, com crescimento do `String` | a cada ≥ 1 s enquanto um parâmetro se move |
| `rig.rs:1259-1261` `remember` | 2 `String` na 1ª vez de cada (board, plugin, nth, parâmetro) | ~30 B | limitado (uma vez por parâmetro) |
| `rig.rs:1179,1220` `degraus`, `click_log` | crescimento de `Vec` (limite 32 e 4096) | até ~256 KiB (modo MALHA) | limitado |
| `pump`, `process_block`, `BoardRt::process`, plugins `process` | **nada** (buffers pré-dimensionados, `mem::take` de `Vec` vazio) | 0 | — |
| Plugin `ir`, `set_param` de modo/fase (`plugins/ir/src/lib.rs:194,205`) | `rebuild()` refaz o convolver inteiro | centenas de KiB | por mudança de modo/fase por CC; **não tratado aqui** (fora de rig/ulib) |

`ulib::midi_read` e `_print` usam buffer em pilha (não alocam).

## 3. Medida (QEMU, bloco 64 quadros a 48 kHz = 1333 µs, 6 mapas MIDI, 2 boards, N por linha)

Heap após montar o pacote: 4 472 KiB antes, 4 604 KiB depois (+132 KiB = `click_log` pré-dimensionado). Contador a 62,5 MHz.

| Cenário | N | Antes: heap | Depois: heap |
|---|---|---|---|
| Sem MIDI, `on_tick` por 5 s (≈ 3 700 blocos) | 3 684 / 3 732 blocos | +140 B (1 680 B/min, vem do `format!` do `draw`) | **+0 B** |
| CC de parâmetro (cc 9) | 2 000 eventos | 575 B/evento | **0 B/evento** |
| CC de volume (cc 7) | 2 000 | 512 B/evento | **0** |
| CC de ganho de entrada (cc 8) | 2 000 | 512 B/evento | **0** |
| Nota (mudo) | 2 000 | 511 B/evento | **0** |
| Program Change | 2 000 | 504 B/evento | **0** |
| CC sem mapa (cc 100) | 2 000 | 503 B/evento | **0** |
| Laço completo: 1 CC por volta do `on_tick` + `draw` + `presets.txt`, 5 s | 8 096 (antes) / 9 089 (depois) eventos | +4 665 104 B (576 B/evento; ≈ 56 MB/min) | +293 B no total (únicos: `remember`, buffers do `save_presets`); 0 B/evento |

Custo por evento (ns, QEMU, **indicativo**; o QEMU varia de rodada para rodada: a nota deu 4 020 ns na 1ª rodada "antes" e 7 897 ns na 2ª):

| Evento | Antes (2ª rodada) | Depois |
|---|---|---|
| CC param | 10 930 ns | 3 506 ns |
| CC volume | 9 831 ns | 1 948 ns |
| Nota | 7 897 ns | 1 086 ns |
| Program Change | 7 704 ns | 1 090 ns |
| CC sem mapa | 5 874 ns | 353 ns |

Orçamento do bloco: 1 333 µs; o custo por evento (2–11 µs no QEMU) é 0,1–0,8 % dele. Em ciclos do Pi não medido.

Pior caso do esgotamento (aritmética sobre a medida, 6 mapas): heap livre ≈ 56 MiB − 4,6 MiB ≈ 51,4 MiB ÷ 512 B ≈ 100 000 eventos antes do `alloc` falhar.
A 100 eventos/s isso é ≈ 17 min; a 1 000 eventos/s (CC girando em USB) ≈ 100 s. A hipótese inicial (~280 mil eventos) subestimava o tamanho por evento
(512 B, não 200 B) e o `Vec` clonado cresce com o número de mapas.

## 4. Hipóteses

- **H1 (esgotamento do heap por MIDI).** Com o bump, um CC girando por minutos esgota os 56 MiB e o rig aborta.
  Sustenta: crescimento de 503–575 B/evento medido no QEMU (0 B sem MIDI). Refutaria: no Pi, `NEXT` antes/depois de 10 min de um CC girando crescer ≈ 0.
  Teste que decide: 10 min com um CC girando no Pi, lendo `heap_usado()` (o `NEXT`) antes e depois. **Só o Pi decide** o ritmo real de eventos.
- **H2 (jitter por cópia/alocação no laço).** O clone e os `format!` somam µs no meio do prazo de 125 µs/bloco.
  Sustenta: antes, 5,9–10,9 µs por evento no QEMU; depois, 0,35–3,5 µs. Refutaria: folga dos blocos (`viol`, `worst`) igual com e sem MIDI no Pi.
  Teste: folga dos blocos no Pi com um CC girando, antes x depois. O QEMU não representa o tempo do Pi.
- **H3 (o ruído restante é `save_presets` e `draw`).** `save_presets` escreve arquivo na FAT na mesma thread do áudio, no máximo 1 vez por segundo
  durante o movimento de um botão. Não foi tratado: o custo é de E/S, não de alocação. Sustenta: bloco longo (`worst`) coincidindo com a gravação.
  Refutaria: nenhum bloco longo coincide com o salvamento. Teste: no Pi, `tb`/`hist` com um CC girando 10 min, cruzando com os instantes de gravação.
  Se confirmar: adiar a gravação para quando o laço estiver ocioso (decisão de projeto, não feita aqui).
- **H4 (o `ir` aloca em `set_param`).** Um CC mapeado ao modo ou à fase do `ir` reconstrói o convolver e vaza o antigo no bump.
  Sustenta: `rebuild()` em `set_param` (leitura do código). Refutaria: `heap_usado()` não crescer ao mover esse parâmetro no QEMU/Pi.
  Teste: `rig memmidi` com um mapa `param com.leanos.ir mode`. Não corrigido (plugin, fora do escopo rig/ulib).
- **H5 (o bump é aceitável para o que NÃO é RT).** Montagem do pacote e carga de modelos usam o bump uma vez (4,6 MiB de 56). Sustenta: `sem_midi` = 0 B em 5 s.
  Refutaria: recarregar pacote/preset várias vezes na mesma sessão somar além do heap. Teste: contar recargas no uso real. Alocador com liberação
  ou arena não foi feito: a medida não o justifica enquanto o laço não aloca.

## 5. O que mudou (commits na ordem)

1. `rig memmidi` + `midi_events` separado do `midi_poll` (medida; sem mudar comportamento).
2. Evento MIDI sem alocar: o Vec de mapas sai do `self` com `mem::take` durante o evento e volta; `last_midi` virou `TextoFixo` (160 B no struct).
3. `draw` sem `String` (`Adiant` com `Display`), `save_presets` reutiliza buffer e caminho, `degraus`/`click_log`/`presets` pré-dimensionados.
4. `rig memmidi` passa a medir `draw`, `save_presets`, a fila de entrada com atraso e a troca de board.
5. `pump`: cursor de leitura na fila de entrada (um único `drain` por passada em vez de um por bloco).

Comportamento externo igual: mesmos textos (o `last_midi` é truncado em 160 B; antes não tinha limite), mesmo `rig.txt`, mesmo `presets.txt`.

## 5b. Itens da análise externa (hipóteses; QEMU indicativo, N na linha)

| # | Item | Medida no QEMU | Estado |
|---|---|---|---|
| 2 | `midi_poll` clona mapas e aloca | ver seção 3: 0 B por evento depois | feito (commits 2 e 3). Resolver destinos por índice ao carregar o pacote **não** foi necessário: o `mem::take` já tira o clone, e a busca do plugin/parâmetro por nome (`apply_param`) não aloca |
| 1 | `draw` e `save_presets` no mesmo laço do `pump` | `draw`: média 4 394 µs, maior 7 954 µs (N=20; domina a serial do QEMU); `save_presets`: média 3 091 µs, maior 4 367 µs (N=10, 1 entrada, grava arquivo) | **Backlog (decisão do usuário, 2026-12-13): primeiro MEDER o impacto (H-draw, seção 8).** Nada escolhido nem implementado: tirar do laço = outra thread, e um processo marcado `rt` roda só nos cores 2 e 3, os do áudio (afinidade/escalonador) |
| 3 | `inq.drain(..n)` por bloco | micro-medida da fila com 1 bloco: 425 ns por bloco; com 64 blocos (teto): 4 697 ns (N=20 000, inclui cópia e reposição) | feito: cursor de leitura, um `drain` por passada. Mesmo estado final; QEMU: mesmos ~3 700 blocos em 5 s |
| 2b | `ir`: `rebuild()` ao mudar `mode`/fase | sem medida (precisa de IR, que não vai ao repo) | hipótese H4; teste no Pi/QEMU com IR local |
| 4 | `pcm_write`/`pcm_take` com spinlock que desliga IRQ; alocação na 1ª escrita dentro da trava (`usb_audio.rs` ~933, `xhci.rs` `fill_late` ~592) | não medido | **fora do escopo (driver)**; só listado |
| 5 | `fill_late()` chama `q_probe()` (7 atômicos) por volta (`usb_audio.rs` ~758, `xhci.rs` ~628) | não medido | **fora do escopo (driver)**; custo da instrumentação |
| 6 | Picos do DSP: NAM `rebase()`, FFT da convolução longa, fade na troca de board | troca de board (fade de 15 blocos, cadeia interna): pior bloco 80 e 137,6 µs em duas rodadas (N=40 trocas), contra 486 e 566 µs de pior bloco sem troca (a 1ª volta do laço domina o pior bloco do QEMU); NAM e FFT: não medidos (precisam de modelo/IR) | só medir; sem otimizar |

Ressalva: o fade processa duas cadeias; no QEMU o custo extra não se destacou do ruído com a cadeia interna (poucos estágios). Com NAM+IR o efeito deve ser
outro: **só o Pi com a cadeia real decide**. Métricas por etapa (latência total, P99, P99,9, máximo, perdas, underruns) exigem o aparelho: o QEMU não
tem o USB de áudio.

## 6. O que só se prova no Pi

- Ritmo real de eventos MIDI e o tempo de esgotamento (H1): `heap_usado()` antes/depois de 10 min com um CC girando.
- Folga dos blocos e jitter com MIDI (H2), e o efeito da gravação do `presets.txt` na thread do áudio (H3).
- Tempos em ciclos do Cortex-A76 (o QEMU serve só para comparar antes x depois).

## 7. Como reproduzir

```powershell
.\scripts\qemu-memmidi-test.ps1 -Rotulo depois   # grava out\qemu-memmidi\resultado-depois.txt
```

## 7. Backlog (nada implementado; cada item com hipótese)

| Item | Hipótese | Sustenta | Refutaria | Teste que decide |
|---|---|---|---|---|
| `draw`/`save_presets` fora do laço do `pump` (thread, `tela=0` no áudio, gravação diferida) | H-draw e H-save (seção 8) | pior bloco/P99,9/perdas piores com tela ligada (H-draw) ou durante/depois da gravação (H-save) | iguais com a condição ligada e desligada | plano `draw_ab` no Pi |
| `pcm_write`/`pcm_take`/ocupação com spinlock que desliga IRQ e alocação da 1ª escrita dentro da trava (`usb_audio.rs` ~933, `xhci.rs` `fill_late` ~592) | H-trava: a trava e a alocação somam jitter no caminho do áudio | blocos longos coincidentes com a 1ª escrita; tempo na trava medido > poucos µs | nenhuma volta longa ligada à trava | medir o tempo dentro da trava no Pi (instrumento só se a medida simples não explicar) — **driver: precisa decisão do usuário** |
| `fill_late()` chama `q_probe()` (7 atômicos) por volta (`usb_audio.rs` ~758, `xhci.rs` ~628) | H-probe: o custo da própria instrumentação entra na volta | volta de `fill_late` mais curta sem a sonda | igual com e sem a sonda | A/B com a sonda desligada — **driver: decisão do usuário** |
| Picos do DSP: NAM `rebase()` (`nam/src/wavenet.rs` ~251), FFT direta/inversa nas fronteiras da convolução longa (`nam/src/conv.rs` ~413), fade da troca de board com duas cadeias | H-pico: o pior bloco vem desses três pontos, não do custo médio | bloco longo coincidindo com `rebase`/fronteira de partição/fade | pior bloco igual com e sem esses eventos | `rig sim`/`vivo` com NAM+IR no Pi: pior bloco nos 3 cenários (QEMU: troca de board com cadeia interna não se destacou, seção 5b) |
| `ir` `rebuild()` em `set_param` (`plugins/ir/src/lib.rs` ~194, ~205) | H4 (seção 4) | `heap_usado()` cresce e há bloco longo ao mover `mode`/fase | sem crescimento nem bloco longo | `rig memmidi` com mapa `param ... ir mode` e IR local |

## 8. H-draw: o `draw()` no mesmo laço do `pump()` piora o áudio? (plano de medida para o Pi, NÃO executado)

**Hipótese.** O `draw()` (várias linhas de tela a cada 500 ms) e o `save_presets` (gravação no cartão) rodam na mesma thread do `pump()`; durante eles o
rig não lê a captura nem escreve a saída. **Sustenta:** o `draw` levou ~4,4 ms no QEMU (domina a serial, não vale para o Pi) contra o prazo de 125 µs (bloco 6,
48 kHz) e 1,33 ms (bloco 64); e o laço já tem volta de 0,5 ms. **Refutaria:** P99,9 do custo do bloco, acúmulo de entrada, perdas e underruns iguais com
tela ligada e desligada na mesma cadeia. **Teste que decide:** A/B no Pi (abaixo). Os números do QEMU são só indicativos.

**Instrumento: nenhum novo no kernel.** Usa o `rig vivo` (custo por bloco com P99/P99,9/máximo, violações de prazo, acúmulo de entrada e
degraus, voltas do laço acima de 700 µs com a marca "tela no laço", gap da thread de áudio, perdas/erros/underruns) e o que já existe:
`tela=0|1`. Novo só no rig (app): `grava_s=N` força `save_presets` a cada N s no laço (grava `presets_teste.txt` na pasta do resultado, com 8 entradas),
e `rig memmidi ab` (A/B simulado, QEMU).

**Plano `draw_ab`** (`sdcard/planos/draw_ab.txt`, `draw_ab_ba.txt`; sessão `sdcard/files/testes/draw_ab`; **não montado**, o usuário aprova antes).
Mesma cadeia (passa-direto: ganho, EQ 0 dB, volume −20 dB, `pk/rig.txt`), 48 kHz do boot, mesmo boot e **mesma abertura do fluxo** (`assentar=off`,
sem reabrir: assim a diferença vem da condição e não do patamar da abertura), entrada real da interface (sem cabo necessário), adiantamento padrão
(tardio 1,0 ms).

| Condição | `tela` | `grava_s` | O que mede |
|---|---|---|---|
| c0 | 0 | 0 | controle: laço sem tela nem gravação |
| c1 | 1 | 0 | tela como o app: `draw` a cada 500 ms |
| c2 | 0 | 5 | só a gravação de presets a cada 5 s (efeito do cartão) |
| c3 | 1 | 5 | tela + gravação |

Por bloco (6 quadros = 125 µs; 64 quadros = 1,33 ms), N = 4 repetições por condição, **60 s por rodada** (bloco 6: ≈ 480 000 blocos por rodada;
bloco 64: ≈ 45 000: P99,9 tem ≥ 45 amostras acima do corte), 16 rodadas por bloco, ≈ 75 s cada com a carga do pacote = ≈ 20 min por bloco.
Limite da linha do plano: 5 400 s (≈ 4,5× o esperado; o teto do runner é 7 200 s por linha). Ordem das condições **alternada por repetição**
(c0 c1 c2 c3 nas ímpares, c3 c2 c1 c0 nas pares) e **por boot** (`draw_ab 6 ab` no 1º boot; no 2º boot o plano `draw_ab_ba` inverte). Só 48 kHz:
96/192 kHz exigem a Quantum e reabrir o fluxo e ficam para depois, se o 48 kHz sustentar a hipótese.

Métricas (todas com unidade, por rodada; o resultado fica em `/dados/testes/draw_ab/b<bloco>-c<n>-r<rep>/resultado.txt` e resumido em `INFO` no
`resultado.txt` da sessão): tempo do pior bloco (µs), P99 e P99,9 do tempo do bloco (µs), violações de prazo (blocos acima da janela), maior acúmulo de
entrada (µs; 1 bloco = 125 ou 1 333 µs), voltas do laço acima de 700 µs (instante → duração em µs), gap da thread de áudio (µs), perdas de entrada e
saída (contagem), erros e underruns do USB (contagem). Folga de prazo = bloco − pior bloco (µs). Tela do Pi: só `n/N`, `hh:mm:ss` e o resultado final;
detalhes em arquivo.

**Critérios de decisão** (comparando c1, c2, c3 com c0, mesmas repetições, nos dois boots; "pior" = mediana das 4 repetições):
- **H-draw sustentada** se, em qualquer bloco, c1 (ou c3) tiver **qualquer** volta do laço > 700 µs ligada ao `draw`, **ou** acúmulo de entrada ≥ 1 bloco
  que c0 não tem, **ou** P99,9 do bloco acima de c0 em mais de 20 % e mais de 5 µs, **ou** perdas/underruns > 0 onde c0 tem 0. Em c2: o mesmo com a gravação.
- **Refutada** se c1, c2 e c3 ficarem dentro de 10 % de c0 em P99,9 e pior bloco, sem volta > 700 µs, sem acúmulo ≥ 1 bloco e com perdas e underruns iguais
  (os dois boots).
- Caso intermediário: repetir com mais N ou outro bloco antes de decidir.

**O que o plano não mede:** a thread real da tela do app (o `rig vivo` não é o app, só o mesmo laço); chain com NAM+IR (só passa-direto: o efeito do `draw`
sobre um bloco já caro fica de fora); 96 e 192 kHz; efeito de MIDI intenso junto com a tela; o custo de `draw` em ciclos do framebuffer do Pi fora do laço;
a latência total fim a fim (precisa de round trip com cabo, outro plano); variação entre sessões de dias diferentes. QEMU: só o encanamento
(`scripts\qemu-draw-ab-test.ps1`: 16 rodadas por linha na ordem certa, formato do resultado, e o A/B simulado `rig memmidi ab`, ex.: pior volta do laço
1 304 µs com tela=0, 1 721 µs com tela=1 e 5 245 µs com gravação a cada 1 s em 5 s de laço, N≈3 750 blocos por linha; indicativo, QEMU).

### 8.1 H-save (hipótese própria, pedido do usuário: "e o save também")

**Hipótese.** A gravação de `presets.txt` (`save_presets`: formata o texto e escreve na FAT do cartão) roda na thread do áudio (via `draw`, no máximo 1 vez
por segundo enquanto um parâmetro se move) e **prende o laço durante a chamada e piora os blocos logo depois** (fila de entrada acumulada, escrita do
cartão ainda em andamento no kernel). **Sustenta:** a chamada leva milissegundos (QEMU, indicativo: média 3–9 ms, pior 4–11 ms por chamada, N=5–10;
o cartão do Pi pode ser mais lento ou mais rápido) contra o prazo de 125 µs ou 1,33 ms. **Refutaria:** chamada < 1 bloco e blocos da janela depois da
gravação iguais aos de fora dela. **Teste que decide:** o plano `draw_ab`, condições c0 x c2 (e c1 x c3).

**Mapeamento do pedido às condições do plano:**

| Pedido | Condição | `tela` | `grava_s` | Observação |
|---|---|---|---|---|
| C1: tela ligada + save normal | c1 | 1 | 0 | save "normal" = o do app: só grava depois de mover um parâmetro por MIDI; sem MIDI na rodada não há gravação, então c1 isola a tela |
| C2: tela desligada, sem save | c0 | 0 | 0 | controle |
| C3: tela desligada + save forçado | c2 | 0 | 5 | isola a gravação no cartão |
| C4: tela ligada + save forçado | c3 | 1 | 5 | combinado |

**N = 5 s justificado:** o app grava no máximo 1 vez por segundo; 5 s dá ≈ 12 gravações por rodada de 60 s, cada uma com a sua janela de 100 ms
bem separada da seguinte (nenhuma janela sobrepõe a outra) e cobre as mesmas 12 oportunidades que um botão girando por 1 minuto daria a cada 5 s. A taxa
máxima do app (1 s) fica para uma rodada de repetição se H-save for sustentada.

**Medidas novas no rig (linha `vivo_save` do `resultado.txt` de cada rodada com gravação, `INFO b<bloco>-c<n>-r<rep>-save` na sessão):** número de
chamadas, **duração da própria chamada** (média e **pior caso**, µs) e o custo dos blocos na **janela de 100 ms depois de cada gravação** (histograma
próprio: número de blocos, médio, P99, P99,9, máximo em µs, e violações de prazo na janela). 100 ms ≈ 800 blocos (bloco 6) ou 75 (bloco 64) por gravação.
Tardios e underruns: contagens da rodada inteira (c2 x c0), mais as voltas do laço acima de 700 µs com o instante (cruze com a hora das gravações).

**Critérios de decisão:**
- **H-save sustentada** se, em c2 (ou c3 x c1), qualquer chamada de `save_presets` passar de **1 bloco** (125 µs ou 1 333 µs), **ou** a janela depois da
  gravação tiver P99,9 acima do P99,9 de c0 em mais de 20 % e mais de 5 µs, **ou** violações de prazo na janela > 0 onde c0 tem 0, **ou** acúmulo de entrada ≥ 1 bloco /
  perdas / underruns > 0 que c0 não tem (nos dois boots).
- **Refutada** se a chamada ficar abaixo de 1 bloco no pior caso **e** a janela e a rodada ficarem dentro de 10 % de c0 em P99,9 e pior bloco, com violações,
  perdas e underruns iguais (nos dois boots). Caso intermediário: repetir com `grava_s=1` e mais N antes de decidir.
- Não depende da H-draw: cada hipótese é decidida pela comparação do seu par (c1 x c0 e c3 x c2 para a tela; c2 x c0 e c3 x c1 para a gravação).

**QEMU (indicativo; `rig memmidi ab`, 5 s por condição, gravação a cada 1 s):** chamada de `save_presets` média 8,2–9,2 ms e pior 9,3–11,3 ms (N=5–6
chamadas), maior volta do laço 9 819–12 156 µs com gravação contra 1 569–2 140 µs sem; blocos da janela de 100 ms sem violação de prazo. Não vale para o Pi:
o QEMU emula o cartão por software.

## 9. Colheita do draw_ab (pacote #0268, Pi real, Quantum, 2026-12-13/14; colheita `out/testes/20261213-214807`)

**Dado, não interpretação.** O plano deu `FALHA 8/17` (bloco 64) e `FALHA 9/17` (bloco 6). Os resultados do bloco 6 **não se perderam**: o
`um.sh` move a pasta da linha anterior para `<sessao>.ant` ao começar a seguinte, então estão em `draw_ab.ant/` (bloco 6) e `draw_ab/`
(bloco 64). 48 kHz, passa-direto, 60 s por rodada; N = rodadas que terminaram.

| bloco | condição | rodadas que rodaram (de 4) | custo/bloco P99,9 (µs) | máximo (µs) | voltas > 700 µs | acúmulo de entrada (µs) | perdas de entrada | gap do áudio (µs) |
|---|---|---|---|---|---|---|---|---|
| 6 (125 µs) | c0 tela=0, sem save | 3 | 0,25 | 0,98–2,02 | nenhuma | 250 | 0 | 45–46 |
| 6 | c1 tela=1, sem save | 3 | 0,25 | 0,91–2,24 | nenhuma | 250 | 0 | 46–48 |
| 6 | c2 tela=0, save 5 s | 1 | 0,25 | 0,94 | 12 voltas de 94,9–96,2 ms | 8 000 | 46 051 | 48 |
| 6 | c3 tela=1, save 5 s | 1 | 0,25 | 0,37 | 13 voltas de 45,6–128,4 ms | 8 000 | 60 673 | 46 |
| 64 (1 333 µs) | c0 | 2 | 0,75 | 1,04–1,28 | nenhuma (r2: 7 voltas de 45,6 ms entre 459 e 789 ms do início) | 1 458 e 46 229 | 0 | 45–46 |
| 64 | c1 | 2 | 0,75 | 1,17–1,76 | nenhuma | 1 437–1 458 | 0 | 46–48 |
| 64 | c2 | 2 | 0,75 | 0,59–1,02 | 12 voltas de 88,6–95,1 ms | 85 333 | 4 595–4 745 | 47 e 10 847 |
| 64 | c3 | 1 | 0,75 | 0,59 | (ver arquivo) | 85 333 | 14 762 | 16 317 |

`save_presets` (cada chamada bloqueia o laço): bloco 6 média 92,7 ms (pior 95,7) e 110,0 ms (pior 127,9); bloco 64 média 90,6–107,1 ms
(pior 94,2–130,3). 13 chamadas por rodada (N = 5 rodadas com save, **todas** com perdas de entrada). A janela de 100 ms depois de cada
gravação teve custo por bloco igual ao das rodadas sem save (0,09 µs no bloco 6; 0,56 µs no bloco 64; 0 violações): o atraso é a própria
chamada, que prende o laço por 90–130 ms (≈ 720–1 020 blocos de 125 µs, ou 68–98 blocos de 1,33 ms). Qualquer escrita em `/dados` custou
≈ 67–70 ms mesmo com 163 bytes (`gravacoes_dados`, o resultado do próprio rig), no Pi; no QEMU a mesma chamada levou 8–11 ms.

**H-save (save_presets prejudica o áudio): SUSTENTADA nesta amostra.** Sustenta: 5 de 5 rodadas com save tiveram perdas de entrada
(4 595–60 673 amostras) e acúmulo ≥ 8 000 µs; 0 de 10 rodadas sem save (c0/c1) tiveram. Refutaria: uma rodada com save sem perda. Ressalva:
N pequeno (1–2 por célula); o dado independe de ordem porque c2/c3 vieram em posições variadas.

**H-draw (draw() a cada 500 ms prejudica): NÃO SUSTENTADA nesta amostra, amostra pequena.** c1 x c0: mesmo P99,9, mesmo máximo (dentro de
0,9–2,2 µs), 0 voltas > 700 µs, mesmo acúmulo e 0 perdas em 5 rodadas (3 + 2). Refutaria: volta > 700 µs ligada à tela ou perda só com tela.
Falta repetir com N maior, depois de resolvida a trava abaixo.

### 9.1 A trava do laço (`vivo_travou`): 9 de 16 rodadas por bloco, também sem tela e sem save

Dado: 17 de 32 rodadas travaram (a rodada em que o vigia corta aos 68 s). Das travadas, cada uma está numa de duas famílias:

| família | rodadas (bloco 6 + 64) | o que o vigia viu |
|---|---|---|
| A: laço visto no **núcleo 3** (`nucleos vistos 0b1000`), voltas 17–18 em 68 s, bloco 0–20 | 2 + 5 = 7 | a thread do laço andou na CPU 3 e quase não avançou |
| B: **nenhuma volta** (voltas 0, fase 2 = rig ligado, `local 21`) | 6 + 5 = 11 | o rig não chegou ao laço; o núcleo nunca foi amostrado |

Todas as 15 rodadas que terminaram mostram o laço no **núcleo 2** (`0b0100`), nenhuma no 3. `erros 6807` no kernel é **o mesmo número em todas** as
travadas (acumulado do boot; veja o `[1780663 ms]` do `dmesg.txt`, remoção e reconexão do USB da Quantum, antes do teste começar): não cresceu
durante o plano, então não explica as travas. Distribuição no tempo: as 5 últimas rodadas do bloco 64 travaram em sequência (ver ordem
no `autorun.log`).

Hipóteses (nenhuma testada; o núcleo e o escalonador estão fora do meu escopo, só proponho o teste):
- **HT1: a thread do rig cai no núcleo 3, reservado à thread de áudio pinada (`AUDIO_CORE`), e fica sem CPU.** Sustenta: família A (núcleo 3,
  17–18 voltas em 68 s); 15/15 rodadas OK no núcleo 2. `src/task/mod.rs:269-286`: com a thread de áudio pinada viva só ela usa o núcleo 3; antes
  de pinar, uma thread `rt` pode ser colocada nos núcleos 2–3 e a pinada depois ocupa o 3 em laço ocupado. Refutaria: rodada travada que o vigia vê
  no núcleo 2, ou rodada OK vista no 3. Teste que decide: registrar `ulib::cpu()` no início de cada rodada e a cada volta (+3 linhas, sem custo) e
  repetir 16 rodadas; se as travadas coincidirem com `cpu()==3`, o problema é de afinidade (escalonador).
- **HT2: a rodada seguinte começa antes de a anterior soltar o aparelho** (o processo morre por vigia/kill e a thread de áudio pinada, ainda viva, ocupa o
  núcleo 3). Sustenta: depois de uma travada, a próxima trava com mais frequência (B nas rodadas 3-4 do bloco 64, 4 seguidas). Refutaria: uma travada
  logo depois de uma rodada que terminou sozinha com pausa. Teste: pausa de 10 s entre rodadas e registro do estado (`audio_info`) no início.
- **HT3: limite de 68 s contra 60 s da rodada.** Refutada pelos dados: as travadas têm 17–18 voltas ou 0 em 68 s, não "quase terminou".
- **HT4: estado do xHCI depois da rodada anterior (erros 6807, gaps).** Refutada em parte: `erros` não varia entre rodadas e `thread USB: maior
  intervalo 44–63 ms` aparece só em uma rodada B (c3-r4); os gaps grandes (40–895 ms) aparecem no fim das rodadas B, quando o vigia grava e
  imprime o resultado, e não durante a trava.

O plano `draw_ab` fica **OBSOLETO** pela decisão do usuário de remover `draw`/`save_presets` do rig (seção 10); o dado acima fica como registro.

## 10. Rig mínimo: remoção de MIDI, tela, presets e troca de board (decisão do usuário, 2026-12-14)

Decisão (via gestora): "remova isso do rig, nada de atualização. Apenas abrir o rig.txt e rodar. Remova o MIDI e qualquer coisa que possa
impactar a thread de áudio." **Interpretação adotada (confirmar):** nenhum ajuste de parâmetro ao vivo e nenhuma escrita em disco durante o
áudio; o rig lê o `rig.txt` UMA vez no início e roda IO → cadeia LOPS → IO.

### 10.1 Inventário do laço do rig (o que fazia por volta/bloco) e classificação

Custo: **medido no Pi** (colheita #0268) ou **QEMU** (indicativo; o QEMU emula cartão e serial por software) ou **estimado** (leitura do código, sem medida).

| o quê | onde (antes) | custo | usado por | classificação | situação |
|---|---|---|---|---|---|
| captura → fila de entrada (`pump`, leitura da captura) | `pump` | essencial (0,56 µs/bloco 64 no total da cadeia passa-direto, Pi) | tudo | MANTER | mantido |
| cadeia (`process_block`, boards, `Rt`) e escrita da saída | `process_block`, `pump` | o custo da cadeia | tudo | MANTER | mantido |
| contadores do `vivo` (`hist`, `viol`, acúmulo, degraus, `tot_*`, `clip`, `pre_peak`, perdas) | `process_block`, `pump` | ≈ 1–2 ticks por bloco, sem I/O nem alocação (estimado) | `vivo`, `malha varre`, autoconf, planos | MANTER | mantido |
| `midi_poll` (syscall `midi_read` a cada volta de ~0,5 ms) | `on_tick` | 1 syscall por volta (estimado; só rodava com mapa `midi` no pacote) | só pacotes com linhas `midi` | REMOVER | removido |
| mapa MIDI, `midi_events`, `fire`, `apply_param*`, `cc_on`, `mbuf`, `last_midi` | `Rig` | 0 B/evento após o commit 9ceeb04; 0,2–2,7 µs/evento (QEMU) | `rig memmidi` | REMOVER | removido |
| `in_gain` e `master` (ganhos por MIDI `volume`/`in_gain`) | `pump` | 2 passadas multiplicando o bloco (estimado); a 0 dB multiplicam por 1,0 (saída idêntica) | só MIDI | REMOVER | removidos (saída bit a bit igual a 0 dB) |
| `draw()` / `TELA` | `on_tick` | 4,4 ms médio, 8 ms pior no QEMU; no Pi o desenho não mudou P99,9 nem máximo (c1 x c0, N=5) | só o app interativo; `tela=1` em `rig_folgas` | REMOVER | removido; `tela=` aceito e ignorado |
| `save_presets`, `presets`, `presets_dirty_ms`, `load_presets` | `draw`, `on_tick`, `main` | **90–128 ms por chamada no Pi** (13 chamadas por rodada, N=5 rodadas, todas com perdas) | só MIDI + app | REMOVER | removido |
| `grava_s=` | `on_tick`/`vivo` | só instrumento do draw_ab | draw_ab | REMOVER | aceito e ignorado |
| troca de board: `step`, `goto`, fade (`prev`, `fade_left`, `o_old`), teclas 1/2/3, `p/n/m` | `on_press`, `on_char`, MIDI | pior bloco 80–138 µs (QEMU) na troca | só interativo | REMOVER | removido (toca o primeiro board pronto) |
| `mute` | `Rig` | 1 teste por bloco | `fonte=teste` (saída muda), `malha` | MANTER (campo) | mantido; sem tecla/MIDI que o altere |
| `check_presets` no `selftest` | `selftest_package` | só leitura | `rig selftest` | REMOVER | vira `INFO presets_<tag>: removido…` |
| `TextoFixo`, `Adiant` (texto da tela) | auxiliares | — | tela | REMOVER | removidos |
| `peak_in`/`peak_out`, `work`/`worst`/`blocks` (janela de 1 s da tela) | `pump`, `process_block` | 3 comparações por amostra (estimado) | só a tela | REMOVER | removidos |
| vigia do `vivo` (thread, `WD_*`) | `vivo` | thread fora do laço | `vivo`, autoconf | MANTER | mantido |
| framework `app::run` (teclado/D6 entre voltas, `q`/Menu para sair) | `ulib::app` | polling por volta; não alterado | app interativo | DECIDIR | mantido |
| `println!` no laço | — | nenhum restante no laço; só `on_start` (1x) | — | MANTER (nada) | ok |

### 10.2 O que foi mudado (`user/src/bin/rig.rs`; rigpkg, kernel, escalonador, afinidade, driver e reamostrador intactos)

- Removidos os campos e métodos listados acima; `on_tick` virou "gira o `pump` por ~0,5 ms"; `process_block` sem fade nem janela de save.
- As linhas `midi` do `rig.txt` continuam sendo lidas pelo `rigpkg` (gramática inalterada) e **ignoradas**; um aviso sai UMA vez
  (`rig: N linha(s) midi do rig.txt ignoradas…` no app e no `vivo` como `INFO midi_ignorado`).
- `tela=` e `grava_s=` na linha de comando são aceitos e ignorados (planos antigos ainda os passam); a linha `INFO laco_voltas_longas` do `vivo`
  mantém o formato e diz `tela no laco: nao (a tela foi removida do rig; tela= e ignorado)`.
- `rig memmidi` deu lugar a `rig memlaco <pasta> [seg=S] [block=N] [arq=<arquivo>]` (heap por bloco e por volta, custo por bloco, maior volta).
- **Mudou o fim de linha de `rig.rs`**: o commit 907925f (meu) tinha gravado o arquivo inteiro em LF, enquanto a base e a branch do Lab usam CRLF;
  isso faria o merge dar conflito no arquivo inteiro. Nesta branch o arquivo voltou a CRLF (diff líquido vs. a base do Lab: pequeno).

### 10.3 Prova no QEMU, antes × depois (QEMU raspi4b, bloco 64 a 48 kHz = 1 333 µs, pacote de 2 boards com 6 linhas `midi`, laço de 10 s, N = blocos na linha; **indicativo: o QEMU não representa o Pi**)

| medida | antes (`8b97421`, `rig memmidi`) | depois (`rig memlaco`) |
|---|---|---|
| heap do rig depois de montar o pacote | 4 748 125 B (4 636 KiB) | 4 709 188 B (4 598 KiB) |
| laço parado 10 s: heap por bloco / por minuto | +0 B / 0 B (N = 7 492 blocos) | +0 B / 0 B (N = 7 500 blocos, 19 285 voltas) |
| pior bloco | 727 µs (inclui a 1ª volta) | 658,9 µs (P99 61,3 µs; P99,9 233,5 µs; N = 7 500; violações de prazo 0) |
| maior volta do laço / voltas > 700 µs | não medido antes | 2 290 µs / 346 de 19 285 (ruído do QEMU; não comparável: faltou o "antes" desta métrica) |
| `draw` por chamada (serial do QEMU) | 4 876 µs médio, 7 816 µs pior (N = 20) | removido |
| `save_presets` por chamada (QEMU) | 4 066 µs médio, 6 349 µs pior (N = 10); **90–128 ms no Pi** | removido |
| troca de board: pior bloco | 186,7 µs (N = 40 trocas) | removido |
| evento MIDI (CC de parâmetro) | 2 747 ns, +0 B | removido (`midi_poll` não é chamado) |
| pacote com 6 linhas `midi` | carrega e age | carrega, aviso `rig: 6 linha(s) midi do rig.txt ignoradas…` uma vez; `rig sim` mede os 2 boards normalmente |
| `rig vivo … tela=1 grava_s=1` | desenha e grava | tokens aceitos e ignorados (no QEMU o vivo só responde "sem aparelho") |

O que o QEMU **não** prova: o efeito no Pi (perdas, P99,9, travas), nem a comparação de voltas longas antes × depois. Isso só a colheita do Pi decide.

### 10.4 O que isso quebra ou muda para o usuário

| item | efeito |
|---|---|
| app `rig` interativo | não troca mais de board (teclas 1/2/3, `p/n/m`, D6), não tem mudo nem tela de status; abre, toca o primeiro board pronto e `q`/Menu volta (framework) |
| linhas `midi` do `rig.txt` e presets | linhas aceitas e ignoradas (aviso 1x); `presets.txt` não é mais lido nem gravado (arquivos existentes ficam sem uso) |
| editor `cadeia` | `user/src/bin/cadeia.rs` só tem o texto-modelo com exemplos de `midi ...` (linhas 41–49); não há "MIDI learn" no código atual. **Complemento do usuário (2026-12-14): o MIDI learn fica no `cadeia` e continua gravando as linhas `midi` nos arquivos do rig (`rig.txt` e o histórico); a gramática do `rigpkg` e o parser/validação dessas linhas não foram tocados, e o rig preserva as linhas na leitura**; só não as executa |
| sessões antigas (`rig_folgas`, `decomp_rt`, `rig_p*` com `tela=`) | `tela=` ignorado: o experimento "tela=1" de `rig_folgas` (reproduz #0…) agora roda igual ao base (o dado já medido fica) |
| `draw_ab`, `qemu-memmidi-test`, `qemu-draw-ab-test` | **OBSOLETOS** (cabeçalho nos arquivos; não apagados). Substituto: `scripts/qemu-memlaco-test.ps1` |
| docs | `docs/RIG.md` ganhou o aviso no topo (seções 7.1/7.2, MIDI e tela descrevem o comportamento anterior); `docs/MEMORIA_RIG.md` seções 1–8 são histórico |
| selftest | `presets_<tag>` vira `INFO … removido`; sem exigir `/testes/rig/presets.txt` |
| Lab / AutoCfg | `autoconf.rs` não usa MIDI, tela nem presets (grep); as linhas de resultado que ele lê (`vivo_*`, `acumulo_*`, `INFO vivo_threads`) permanecem |

### 10.5 Coordenação com o Lab (`claude/acfg2`, commit `720d929`)

O Lab acrescentou 5 linhas em `varre_lead` (`INFO vivo_threads`), região que esta mudança não toca; os demais trechos que eu removi ficam em
`Rig`, `on_tick`, `pump`, `vivo` (aquecimento/tela/presets) e `main`. `git merge-tree HEAD claude/acfg2` **sem conflito** com `rig.rs` em CRLF (com o
arquivo em LF dava conflito no arquivo inteiro: ver 10.2).

### 10.6 Decisões que ainda são do usuário

1. **Confirmar a interpretação** de "nada de atualização" (sem ajuste de parâmetro ao vivo, sem escrita em disco no áudio, `rig.txt` lido uma vez).
2. **Encerrar o rig (feito, a confirmar):** `q`/Menu agora numa thread de controle fora do laço do áudio (10.7). Opções: (a) manter; (b) ler o teclado
   fora da thread de áudio (outra thread: afinidade, decisão de escalonador); (c) só ao final por tempo/arquivo-sinal.
3. **Tela de status:** nenhuma (hoje) ou uma tela mínima fora do laço (ex.: no `on_start` e na saída).
4. **Trava do `vivo_travou` (seção 9.1, HT1/HT2):** é afinidade/escalonador (fora deste escopo); decidir quem investiga (teste: registrar `ulib::cpu()` por rodada).
5. **Quem executa o mapa MIDI em tempo de execução: indefinido.** Hipótese a decidir: (a) nada por ora (as linhas ficam gravadas e o rig as ignora, com um INFO uma vez no início); (b) no futuro, um processo ou thread FORA do áudio que leia o MIDI e aja no rig (exige canal rig↔processo e decisão de afinidade/escalonador). O MIDI learn do `cadeia` segue gravando as linhas.
6. **Plugins/`Rt::Plug` e campos mortos** (`names`, `dir`, `problems`, avisos do compilador): limpar numa rodada separada (não mexi para não ampliar o conflito com o Lab).

### 10.7 Coluna BLOQUEIO do inventário (regra do usuário, 2026-12-14: "nada pode ser bloqueante na thread de áudio")

Critério de aceite: o caminho do áudio (captura → cadeia → saída, por bloco) só faz trabalho de tempo limitado, sem I/O, sem print, sem heap e sem esperar lock de outra thread.
Classes: **NÃO** = não bloqueia (tempo máximo limitado e medido ou limitado pelo código); **SIM** = bloqueia (removido do caminho, movido ou limitado); **MEDIR** = desconhecido.
Medida de QEMU = indicativo (N na linha); Pi = colheita #0268 quando houver.

| item no laço/thread do áudio | bloqueia? | por quê / prova | ação |
|---|---|---|---|
| `capture::read` (syscall, anel de captura) | NÃO (código) | kernel: só cargas/stores atômicos (`cap_read`), sem lock; QEMU: N = 3 066 229 chamadas, média 2,30 µs, P99 4,75 µs, P99,9 19,25 µs, máximo 1 774 µs (cauda do QEMU, ver 11.1) | mantido; medida nova `vivo_syscalls_dist` no Pi |
| `audio_write` (syscall, fila PCM) | MEDIR | kernel: `pcm_write` toma `PCM.lock` (SpinLock com IRQ desligada, compartilhado com `pcm_take` da thread de áudio do kernel); a seção crítica copia ≤ 2048 quadros; **sem medida no Pi** (o `rig` só media `process_block`) | medida nova (`vivo_syscalls_dist`, escrita por bloco); kernel: seção 10.8 |
| `uptime_ms` (syscall) no `pump` | NÃO | só no modo `malha` (1 por bloco) e ao registrar degrau (≤ 32 por rodada); leitura do contador, sem lock | mantido |
| `audio_soak_ctl(14)` no clique | NÃO | só no modo `malha` (ferramenta de medida), 1 por clique | mantido (só medida) |
| heap: alocação no laço | NÃO | 0 B por bloco e por volta (QEMU, N = 7 501 blocos, 19 161 voltas); `dealloc` é no-op e não há lock (bump atômico) | mantido |
| heap: plugins LOPS (`h_alloc`) em `set_param` (ex.: `ir` `rebuild`) | NÃO no laço | só no carregamento; `set_param` ao vivo foi removido junto com o MIDI | n/a |
| `println!`/console/tela | NÃO | removidos do laço; resta 1 `println!` em `on_start` (antes do laço) e 1 aviso `midi` | mantido |
| I/O de disco/FAT (`grava`, `read_file`) | NÃO | `save_presets`/`load_presets` removidos (eram 90–128 ms no Pi); `grava` só no fim do `vivo` | removido |
| `midi_read` | NÃO | removido do laço | removido |
| `ulib::rt`, `audio_latency`, `audio_soak_ctl(16)` | NÃO no laço | só em `on_start`/`on_exit` | mantido |
| laços sem limite no laço do áudio | NÃO | `on_tick` gira no máximo ~0,5 ms (`f/2000` ticks); `pump` lê até 512 quadros por chamada e sai; o `while` dos blocos termina quando a fila esvazia | mantido |
| `atraso` artificial (`ATRASO_NS`, espera ativa) | SIM, por projeto | só em ferramentas de medida (`lat=`/`atraso`), desligado por padrão | só medida |
| fork-join com 2ª thread (`threads 2`, `fj_espera`) | SIM, por projeto | o laço ESPERA a thread auxiliar (`FJ_DONE`); `yield_now` a cada 1 024 giros | decisão do usuário: só com `threads 2` no pacote; ver 10.8 |
| pico do DSP: rebase do NAM, FFT/IR, plugin com bloco longo | MEDIR | item 6 do backlog; `rig sim` mostra cauda por board (ex.: `octave +7 st` 9,3 µs médio, 2 353 µs pior, QEMU, N = 400); sem medida no Pi | só listar |
| teclado e D6 (antes `app::run` por volta) | NÃO no laço do áudio | movidos para uma thread de controle não-`rt` (`controle`, criada antes do `on_start`); o laço do áudio só lê 1 atômico (`PARAR`) por volta; sair = Menu/`q`/F-tecla; `parar=S` encerra sozinho (prova no QEMU: o `rig /pk parar=3` saiu e o roteiro seguiu, N = 1). Hipótese a medir no Pi: a thread de controle (acorda a cada 20 ms) pode dividir o núcleo 2 com o rig; refutaria: P99,9 e voltas > 700 µs iguais com e sem ela | feito |
| vigia do `vivo` (thread) e klog | NÃO no laço | thread à parte; `grava`/`println` só quando a rodada termina ou trava | mantido |
| `inq.drain` por passada | NÃO | `memmove` limitado (≤ 64 blocos), 4,7–5,8 µs com 64 blocos (QEMU) | mantido |

### 10.8 Bloqueios do kernel/driver no caminho do áudio (documentado e proposto; kernel, driver, escalonador e afinidade NÃO foram alterados)

A decisão de mudar o kernel continua sendo do usuário (concordou em documentar a medida e propor a opção).

**K1. `PCM` (SpinLock) entre `audio_write` (rig, core 2) e `pcm_take` (thread de áudio do kernel, core 3).** `src/drivers/usb_audio.rs`: `pcm_write` e `pcm_take` usam o
mesmo `SpinLock` (`src/sync.rs`: IRQ desligada + `compare_exchange` em laço). A 1ª chamada de `pcm_write` aloca `p.buf` (`vec![0; 19 200]`) **dentro** do lock (heap do kernel).
- Medido: no Pi **nada** (o rig não media a chamada). QEMU: sem aparelho, `audio_write` nem roda. O Pi mostrou `fila_pcm` média ≈ 14 930 µs na rodada OK, ou seja, a fila quase sempre está cheia (o rig é o produtor), mas isso não mede espera de lock.
- H1: o rig fica esperando o lock enquanto a thread de áudio está dentro de `pcm_take` (pior caso = 1 pacote). Sustenta: spinlock real com 2 cores. Refutaria: P99,9 e máximo de `audio_write` (por bloco) < 1 µs no Pi. Teste que decide: `vivo_syscalls_dist` (escrita), N ≥ 45 000 blocos por rodada (bloco 64), nos dois blocos.
- H2: a 1ª escrita paga a alocação de 150 KiB sob o lock (uma vez por boot). Sustenta: a volta de aquecimento do `vivo` custa 62–109 ms (rodadas com save) e 0,5 ms sem save. Refutaria: aquecimento ≈ 0,5 ms em todas as rodadas. Teste: manter o aquecimento fora da medida (já é).
- Opção A (sem kernel): nenhuma; o rig só mede. Opção B (kernel): fila PCM sem lock (SPSC com índices atômicos, como o anel de captura que já é lock-free) e alocar `p.buf` no boot. Custo: mudança no driver de áudio; risco: regressão em toda a cadeia USB; exige refazer a linha de base. **Decisão pendente do usuário** (só depois de a medida H1 mostrar espera > 1 µs).

**K2. `q_probe` na thread de áudio do kernel.** `q_probe` faz 7 operações atômicas (`fetch_min/max/add`) por volta da thread de áudio: **não usa lock** e não bloqueia o rig; o custo é sua duração na própria thread de áudio (cacheline compartilhada com o leitor `q_text`).
- Medido: `fila_saida` amostrada a cada volta (N = 181 175 759 voltas na rodada b64-c0-r1, Pi, 60 s). Custo da própria `q_probe` não medido.
- H1: ela alonga a volta da thread de áudio. Sustenta: 7 RMW atômicas por volta. Refutaria: maior intervalo entre voltas 44–52 µs com a sonda ligada (colheita #0268, todas as rodadas) e sem a sonda igual. Teste: `rig vivo` com a sonda desligada (`audio_soak_ctl` 15 não zera/ligar), comparar o maior intervalo da thread de áudio.
- Opção: desligar a sonda fora de medida (kernel: flag). Custo baixo, risco baixo. **Decisão pendente do usuário.**

**K3. Escalonador/afinidade: o laço do rig caindo no núcleo 3 (seção 9.1, HT1).** 15 de 15 rodadas que terminaram rodaram no núcleo 2; 7 travadas no 3. É um bloqueio de CPU (a thread de áudio pinada em laço ocupado) e não de lock.
- Opção: registrar `ulib::cpu()` no início de cada rodada (no rig; já proposto) e, se HT1 se confirmar, o kernel só deve admitir threads `rt` comuns no núcleo 2 antes de pinar a de áudio no 3. Custo médio (mexe em `src/task/mod.rs`), risco alto (escalonador). **Decisão pendente do usuário.**

### 10.9 Cauda de `capture::read` no QEMU

Máximo de 1 774 µs em 3 066 229 chamadas (0,00003 %): no QEMU a thread do rig pode ser interrompida pelo hospedeiro; **não é medida do Pi**. No Pi a mesma linha (`vivo_syscalls_dist`) decide.
