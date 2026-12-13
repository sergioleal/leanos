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
