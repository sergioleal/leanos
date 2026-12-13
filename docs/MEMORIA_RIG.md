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
| 1 | `draw` e `save_presets` no mesmo laço do `pump` | `draw`: média 4 394 µs, maior 7 954 µs (N=20; domina a serial do QEMU); `save_presets`: média 3 091 µs, maior 4 367 µs (N=10, 1 entrada, grava arquivo) | **não feito: precisa de decisão.** Tirar do laço = outra thread, e um processo marcado `rt` roda só nos cores 2 e 3, os do áudio: é decisão de escalonador/afinidade. Opções sem thread: `tela=0` durante o áudio (já existe) e adiar o `save_presets` para parada do fluxo |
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
