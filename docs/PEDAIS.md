# Pedais da vista 3 do app cadeia

A vista 3 do app `cadeia` mostra a cadeia LOPS como uma pedaleira: cada plugin é um pedal fotográfico, ligado
ao seguinte por cabo. Este documento explica de onde vêm os pedais, como o app escolhe um pedal para um plugin
que não tem o seu, e como um autor de plugin gera o pedal do próprio plugin.

## De onde vêm os pedais

Os corpos são renderizados uma vez no PC e embutidos no app; nada é renderizado no Pi.

| Etapa | Ferramenta | Saída |
|---|---|---|
| Modelo e render (Cycles) | `scripts/blender-palco.py` | `pedal<N>_<paleta>_boss.png`, botão, LED |
| Máscara da serigrafia | `scripts/blender-palco.py --mascara` | `mascara<N>.png` + `.txt` (uma cor de ID por texto) |
| Teste de pixels | `scripts/verifica-serigrafia.py` | PASSA/FALHA por pedal; sai com código 1 se algum falhar |
| Pacote do app | `scripts/make-pedaleira.py --render <pasta> --paleta A\|B` | `user/ui_assets/cadeia/pedaleira/pedaleira.pak` |

Em tempo real o app compõe por cima do corpo os **botões** (64 ângulos, com o arco de posição), o **LED** no
topo, a etiqueta **desligado** e os **cabos**. A grade é a mesma em todos os pedais: até 3 botões por fileira,
2 fileiras (y 116 e 188), colunas a 70 px, LED em (120, 22), placa pisável embaixo (pixels de projeto de um
pedal de 240 x 330).

## Pedais próprios

Os plugins do catálogo (NAM, IR, gate, gain, EQ, octave, delay, tuner, resamp, metronome, meter, mute) e o EQ
interno do board têm pedal próprio, com nome, categoria, pictograma e rótulos serigrafados, nas paletas A
(joias vivas, padrão) e B (neon).

## Pedais genéricos

Um plugin **sem pedal próprio** (fora do catálogo, de terceiros) aparece num dos 8 pedais genéricos. A arte é
neutra: nada é impresso. O app escreve em tempo real, com a fonte Inter, o **nome** na placa pisável, a
**categoria** no topo, o **rótulo de cada botão** e, nos modelos com display, o **parâmetro do botão
selecionado e o valor** (verde, como um display de LED).

| Sprite | Botões | Display | Esmalte nominal | Cor medida no render | Tinta | Contraste medido (pior 5% / mediana) |
|---|---|---|---|---|---|---|
| 20 | 1 | não | `#7C8496` ardósia | `#B9C0D2` | escura | 9,3:1 / 10,3:1 |
| 21 | 2 | não | `#A39E93` pedra | `#ECE2CF` | escura | 12,9:1 / 14,7:1 |
| 22 | 3 | não | `#55605A` musgo | `#8E988E` | escura | 5,5:1 / 6,3:1 |
| 23 | 4 | não | `#16191F` grafite | `#585859` | creme | 3,7:1 / 6,0:1 |
| 24 | 6 | não | `#8C7A66` areia | `#D0B79B` | escura | 8,5:1 / 9,8:1 |
| 25 | 1 | sim | `#101114` carvão | `#535251` | creme | 3,8:1 / 6,6:1 |
| 26 | 3 | sim | `#6B7480` aço | `#A8B0BA` | escura | 7,4:1 / 8,6:1 |
| 27 | 6 | sim | `#A9A498` marfim | `#F6EDD7` | escura | 13,9:1 / 16,1:1 |

O contraste foi medido nos pixels do render (renders de 2026-12-14, Cycles 128 amostras), dentro das faixas
onde o app escreve; o "pior 5%" inclui os reflexos do verniz. A tinta de cada genérico é a de maior contraste
**medido**: a luz clareia os cinzas, e a escolha pela cor nominal errava em 3 dos 8 (por isso 23, 25 e 27
foram escurecidos).

### Como o app escolhe

1. **Categoria** pelo id do plugin (a última parte, sem maiúsculas): `tuner` → AFINADOR, `meter`/`scope` →
   MEDIDOR, `metro`/`clock`/`bpm`/`tempo`/`loop` → TEMPO (estas três com display); `delay`/`echo` → ECO,
   `reverb`/`hall`/`room` → AMBIÊNCIA, `chorus`/`flang`/`phas`/`trem` → MODULAÇÃO, `comp`/`limit`/`gate` →
   DINÂMICA, `dist`/`fuzz`/`drive` → SATURAÇÃO, `eq`/`filt`/`wah` → FILTRO, `pitch`/`octa`/`harm` → TOM; o resto,
   LOPS.
2. **Número de botões** = número de parâmetros (até 6): o genérico com menos botões que ainda cabem todos,
   com ou sem display conforme a categoria. Um plugin de 5 parâmetros usa o de 6 (uma porca fica vazia).
3. Plugin sem parâmetros, ou pacote sem os genéricos: o pedal PLUGIN de sempre.

Os parâmetros de um plugin fora do catálogo vêm dos argumentos numéricos da linha do `rig.txt`
(`plugin com.exemplo.chorus rate=0.3 depth=0.6 mix=0.5`); sem a faixa do parâmetro, o botão mostra o valor
quando ele está entre 0 e 1 e fica no meio nos outros casos. No editor, `:plugin <id> nome=valor ...` acrescenta
um plugin pelo id (o rig só aceita o pacote quando o plugin existir no catálogo).

### Faixas reservadas

O texto do app só pode cair em faixas que o teste de pixels já conferiu. Elas existem só na máscara (retângulos
com a marca `faixa:*`) e o teste as trata como texto: nenhum botão, arco, LED, etiqueta ou borda da placa pode
encostar nelas (folga de 2 px de projeto).

| Faixa | Centro (x, y) | Largura x altura (px de projeto) | Estilos tentados |
|---|---|---|---|
| nome | (120, 262), na placa | 190 x 24 | título, valor, corpo |
| categoria | (120, 48) | 150 x 12 | rótulo, mini |
| rótulo de cada botão | (x do botão, y do botão + 35) | 62 x 12 | rótulo, mini |
| display | (120, 72) | 144 x 20 | valor, corpo, mini |

O app tenta os estilos na ordem; se nem o menor couber na largura, corta com "…" (no mínimo 3 letras; senão não
escreve). O texto nunca sai da faixa.

Teste de pixels (2026-12-14): 22 de 22 pedais passam (14 próprios + 8 genéricos); a menor folga entre um botão
e uma faixa é de 3 px de projeto (genéricos de 4 e 6 botões, entre o rótulo da 1ª fileira e o arco da 2ª).

## Pedais de terceiros

O autor de um plugin LOPS gera o pedal do seu plugin com `tools/pedal-render/` (ver o README dele):
descrição em JSON, o Blender portátil do próprio autor, prévia rápida (EEVEE) e render final (Cycles), teste de
pixels e contraste medido, saída no formato do app. **Ainda não feito:** o app não carrega esses pedais pelo id
do plugin; por enquanto o plugin aparece num genérico.

## Tamanhos

| Item | Tamanho |
|---|---|
| `pedaleira.pak` (paleta A, 14 próprios + 8 genéricos, botões, LED, cabos) | 6.902.554 bytes |
| variante B (`variantes/pedaleira_b.pak`, fora do git) | 6.732.937 bytes |
| Os 8 genéricos (tamanhos x e p) | cerca de 1,8 MB do pacote |
| Binário `cadeia` (embute o pacote A) | 8.590.512 bytes (era 6.746.208 antes dos genéricos) |

## O que não foi provado

- Nada disso foi visto no Pi 500 real: as capturas são do QEMU a 1080 linhas.
- O tempo de desenho dos textos dos genéricos no Pi não foi medido (no QEMU o redesenho da vista 3 com 3
  genéricos ficou em 24 a 27 ms).
