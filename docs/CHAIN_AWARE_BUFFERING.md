# Chain-aware buffering: plano preliminar (frente nova do roadmap)

Registrado em 2026-12-06 09:02 (PC), a pedido da gestora (09:00). Decisão do usuário (09:10): **só blocos alinhados ao USB**.
Este doc é só plano; nada aqui foi medido. A frente entra **depois** da varredura de aberturas e da reprodutibilidade entre
boots. Ela não muda a varredura.

**Tese:** o que importa é a menor quantidade de áudio esperando em qualquer ponto da cadeia, não o menor buffer.

## Comparativo

- **Blocos:** 6/12/24/48 amostras a 48 kHz, que são 1/2/4/8 microquadros (0,125/0,25/0,5/1,0 ms). Em outras taxas vale o
  mesmo número de microquadros: 12/24/48/96 a 96 kHz e 24/48/96/192 a 192 kHz. **32/64/128 ficam fora** (decisão do
  usuário). O 64 de hoje (10,67 microquadros, docs/AUDIO.md §9) não entra no comparativo.
- **Despacho:**
  - imediato: S2, bloco variável, a cadeia roda assim que chega o que houver;
  - periódico: S1, bloco fixo de N microquadros, espera o bloco fechar.
- **Ocupação das filas:** o áudio esperando em cada ponto (entrada → coleta → cadeia → anel de saída → USB), em amostras e µs.
- **Cadeias:**
  - leves: vazia, ganho;
  - pesadas: NAM, NAM+IR, octave;
  - múltiplas cadeias ao mesmo tempo.

## O que o rig já parametriza

| Eixo | Onde | Observação |
|---|---|---|
| Bloco alinhado ao USB | `rig vivo block=6/12/24/48…` | Só pela linha de comando. O contrato do `rig.txt` segue 16/32/64/128. |
| Despacho imediato × periódico | `bloco=fixo\|var\|ab` | `ab` mede S1 e S2 na mesma abertura. `ordem=alt` alterna quem vai primeiro. |
| Carga sintética da cadeia | `atrasos=` / `atraso_por=quadro` | Espera ocupada por chamada, em µs por microquadro. |
| Profundidade da fila | `fila=1` | |
| Ocupação ao longo do tempo | `serie=1` | Fila do anel/PCM e acúmulo na entrada, 1 vez por segundo. |
| Tempo por estágio | `traco=1` | Traço T0–T10. |
| Cadeia real (fora da medida de latência) | `rig sim` com `rig.txt` | `plugins_custo`, `carga_real`, `resamp_pi`, todos em bloco 64. |

O autoconf **já mede em blocos alinhados ao USB**: `block = N × fs/8000`, com S2 N=1 e S1 N=1 (e N=2/4 com `todos=1`). A 48
kHz isso dá 6, 12 e 24 amostras. Ele sempre mede com **cadeia vazia** (`cadeia=vazia`, só passa) e carga sintética.

## O que falta

1. **Plugins em 6/12/24/48:**
   - o NAM hoje aceita 16–128 em potência de 2, mais 48/256/512; falta 6/12/24 (a engine já foi validada bit a bit em blocos
     de 1/5/7/13);
   - o IR aceita só 16–128 em potência de 2; falta uma cabeça de convolução direta pequena, ou um anel que agrupe pacotes.
2. **Contrato do `rig.txt`** aceitar 6/12/24/48: é o `rigpkg`, compartilhado com o app, e precisa do OK do usuário.
3. **Custo por bloco no Pi** com orçamento de 125/250/500/1000 µs. O `plugins_custo`, o `carga_real` e o `resamp_pi`
   precisam de variantes nesses blocos; o custo fixo por chamada decide se o 6 é viável. O `nambench` já imprime os blocos
   6–48, mas isso ainda não foi medido no Pi.
4. **Anel de adaptação** entre o USB (5–7 amostras por pacote) e o DSP de bloco fixo.
5. **Métrica de "áudio esperando por ponto":** somar as ocupações de `serie`/`traco` por estágio numa linha só, por passo.
6. **Múltiplas cadeias ao vivo:** hoje só existe uma cadeia ao vivo. O `carga_real` roda várias em `rig sim` (fora do laço
   USB).
7. **Autoconf com degraus de cadeia real** (D1 ganho → D2 NAM → D3 NAM+IR) no bloco escolhido. Hoje a latência medida vale
   para o bloco de N microquadros com cadeia vazia, não para o bloco 64 do app nem para uma cadeia real.
