# Mapa das IRs da biblioteca pessoal (formatos, taxas, durações)

Levantamento **somente leitura** (2026-12-06) das respostas ao impulso (IR) da biblioteca pessoal do usuário, em `Fonts\ir\` (recursivo, incluindo o conteúdo de arquivos `.zip`, lidos em memória; nada foi copiado, extraído nem alterado). Objetivo: saber o que existe a 96/192 kHz e o que o loader atual do plugin `ir` (só 48.000 Hz, `user/src/bin/nambench.rs`) exigiria reamostrar.

> **Regra do projeto:** nenhuma IR nem modelo vai para repositório, site ou pacote publicado; cada pessoa traz as suas. Este documento traz **só estatísticas agregadas e nomes de pacote**, nenhum conteúdo de áudio e nenhum caminho absoluto do usuário (caminhos abreviados como `Fonts\ir\<pacote>\...`).

Método: parser próprio de cabeçalho RIFF/WAVE (inclui `WAVE_FORMAT_EXTENSIBLE`, RF64) e AIFF; duração = nº de amostras ÷ taxa; "amostras" = bytes do chunk `data` ÷ bytes por quadro. Só cabeçalhos (primeiros 256 KiB) foram lidos.

## 1. Resumo

- **Arquivos de áudio lidos: 21904** (21900 WAV, 4 AIFF), em **42 pacotes** (pastas/zips de 1º nível). Não lidos: 16 (seção 5).
- Tamanho total das IRs: 918,1 MB (soma dos arquivos descomprimidos).
- Pares nome+tamanho distintos: 14225 de 21904. **Hipótese:** a diferença vem de pacotes repetidos entre si (p.ex. `Complete Impulse Response Pack` contém cópias de outros zips da biblioteca); refutaria: deduplicar por hash do conteúdo (não feito, para não ler o áudio inteiro).

**Taxa de amostragem**

| Taxa | Arquivos | % |
|---|---:|---:|
| 44,1 kHz | 9072 | 41,4 % |
| 48 kHz | 5466 | 25,0 % |
| 88,2 kHz | 2597 | 11,9 % |
| 96 kHz | 4769 | 21,8 % |
| 176,4 kHz | 0 | 0,0 % |
| 192 kHz | 0 | 0,0 % |

**Nenhuma IR a 176,4 kHz ou 192 kHz.** O máximo é 96 kHz.

**Formato/bits**

| Formato | Arquivos | % |
|---|---:|---:|
| PCM int, 24 bits | 21005 | 95,9 % |
| float, 32 bits | 577 | 2,6 % |
| PCM int, 16 bits | 322 | 1,5 % |

**Canais**

| Canais | Arquivos | % |
|---|---:|---:|
| mono | 20288 | 92,6 % |
| estéreo | 1616 | 7,4 % |

**Duração**: mínima 2,1 ms, mediana 81,8 ms, máxima 18000,0 ms.

Faixas de duração:

| Faixa | Arquivos | % |
|---|---:|---:|
| < 50 ms | 6658 | 30,4 % |
| 50–100 ms | 6632 | 30,3 % |
| 100–200 ms | 1592 | 7,3 % |
| 200–500 ms | 3631 | 16,6 % |
| 500–1000 ms | 2659 | 12,1 % |
| > 1000 ms | 732 | 3,3 % |

Arquivos > 500 ms por taxa: 44,1 kHz: 1008, 48 kHz: 191, 88,2 kHz: 1, 96 kHz: 308.

## 2. Tabela por pacote

Pacote = pasta de 1º nível (ou o `.zip` de 1º nível, sem a extensão). "Taxas" em kHz com contagem de arquivos; Mono/Est. = nº de arquivos mono / estéreo; duração mín / mediana / máx em ms; ">500 ms" = nº de arquivos acima de 500 ms. Licença só se houver arquivo de licença/leia-me no pacote.

| Pacote | N | Taxas (kHz: n) | Bits | Mono / Est. | Dur. mín / med / máx (ms) | >500 ms | Licença |
|---|---:|---|---|---|---|---:|---|
| Complete Impulse Response Pack | 11416 | 44,1: 3962, 48: 3318, 88,2: 1557, 96: 2579 | int24 (10889), float32 (304), int16 (223) | 10818 / 598 | 2,1 / 67,8 / 18000,0 | 703 | há leia-me/manual (conteúdo não analisado) |
| celestion | 3829 | 44,1: 1039, 48: 930, 88,2: 930, 96: 930 | int24 (3827), int16 (2) | 3493 / 336 | 81,8 / 200,0 / 5944,3 | 2 | não informada |
| Mesa Boogie 4x12 (Gods Cab) | 2169 | 44,1: 723, 48: 723, 96: 723 | int24 | 2070 / 99 | 23,2 / 23,2 / 185,8 | 0 | há leia-me/manual (conteúdo não analisado) |
| Amps IRs-20210715T164435Z-001 | 847 | 44,1: 722, 48: 105, 96: 20 | int24 (712), float32 (87), int16 (48) | 824 / 23 | 14,4 / 39,0 / 5944,3 | 10 | não informada |
| Peavey | 579 | 44,1: 578, 96: 1 | int24 | 579 / 0 | 45,8 / 81,7 / 1310,6 | 8 | não informada |
| Online Impulses | 543 | 44,1: 398, 48: 1, 96: 144 | int24 (540), int16 (3) | 245 / 298 | 10,0 / 204,8 / 2000,0 | 31 | há leia-me/manual (conteúdo não analisado) |
| 3Sigma Audio | 440 | 44,1: 110, 48: 110, 88,2: 110, 96: 110 | int24 | 440 / 0 | 149,7 / 150,0 / 155,0 | 0 | não informada |
| The Metal Factory Studios | 276 | 44,1: 138, 48: 138 | int24 | 276 / 0 | 37,4 / 600,0 / 1178,0 | 244 | não informada |
| 247 Cabinet IR Impulse Reponses | 246 | 44,1: 246 | int24 | 241 / 5 | 17,3 / 229,9 / 1458,4 | 35 | não informada |
| BestPlugins Pack(1) | 236 | 44,1: 236 | int24 | 231 / 5 | 17,3 / 222,3 / 1458,4 | 33 | não informada |
| BestPlugins Pack | 236 | 44,1: 236 | int24 | 231 / 5 | 17,3 / 222,3 / 1458,4 | 33 | não informada |
| Joey Sturgis | 211 | 44,1: 211 | int24 | 211 / 0 | 498,4 / 498,4 / 498,4 | 0 | há leia-me/manual (conteúdo não analisado) |
| Acoustic Guitar | 134 | 44,1: 31, 48: 103 | float32 (80), int16 (39), int24 (15) | 116 / 18 | 24,1 / 41,7 / 87,2 | 0 | não informada |
| BStarA412 FREE IR PACK | 108 | 96: 108 | int24 | 108 / 0 | 500,0 / 500,0 / 500,0 | 108 | há leia-me/manual (conteúdo não analisado) |
| DSS3 Impulses (Mesa 4x12) | 100 | 44,1: 4, 96: 96 | float32 (96), int24 (4) | 100 / 0 | 1000,0 / 1000,0 / 3607,6 | 100 | há leia-me/manual (conteúdo não analisado) |
| Devil_s Lab | 71 | 44,1: 71 | int24 | 6 / 65 | 500,0 / 1500,0 / 4000,0 | 71 | não informada |
| Vintage Microphones | 65 | 44,1: 60, 48: 5 | int24 | 65 / 0 | 342,9 / 373,2 / 500,0 | 0 | arquivo de licença presente (License.txt; conteúdo não analisado) |
| Rosen Digital | 58 | 96: 58 | int24 | 58 / 0 | 125,0 / 125,0 / 169,0 | 0 | não informada |
| GuitarHacksImpulses | 54 | 44,1: 54 | int24 | 0 / 54 | 200,0 / 312,2 / 1514,8 | 15 | há leia-me/manual (conteúdo não analisado) |
| GuitarHacks Impulses | 54 | 44,1: 54 | int24 | 0 / 54 | 200,0 / 312,2 / 1514,8 | 15 | há leia-me/manual (conteúdo não analisado) |
| Mesa Boogie 24 Impulses 4x12 | 23 | 48: 23 | int24 | 0 / 23 | 9,0 / 9,0 / 9,0 | 0 | não informada |
| Mesa Stiletto 4x12 JSX KT77 Power Amp | 23 | 44,1: 23 | int24 | 23 / 0 | 599,8 / 715,9 / 1500,0 | 23 | não informada |
| Mesa Nomad 55 | 19 | 44,1: 19 | int24 | 19 / 0 | 252,1 / 256,1 / 263,9 | 0 | não informada |
| Burny Mesa OS 6505 HR | 17 | 44,1: 17 | int24 | 17 / 0 | 200,0 / 200,0 / 200,0 | 0 | não informada |
| Mesa Boogie 412 (RECABINET) | 16 | 44,1: 16 | int24 | 16 / 0 | 10,7 / 13,7 / 20,0 | 0 | não informada |
| Mesa Boogie 4x12 E906 | 12 | 44,1: 12 | int24 | 12 / 0 | 2000,0 / 2000,0 / 2000,0 | 12 | não informada |
| Orange | 12 | 44,1: 12 | int24 | 5 / 7 | 248,8 / 922,8 / 1000,0 | 11 | não informada |
| IR Pack JB | 11 | 44,1: 10, 48: 1 | int24 | 8 / 3 | 20,9 / 220,6 / 1000,0 | 4 | não informada |
| Mesa Boogie OS 4x12 V30 | 11 | 44,1: 11 | int24 | 11 / 0 | 500,0 / 500,0 / 500,0 | 11 | não informada |
| Ola Englund - Impulse Pack | 11 | 44,1: 11 | int24 | 9 / 2 | 19,2 / 20,8 / 1828,6 | 1 | não informada |
| Gibson J200 Jumbo | 10 | 44,1: 10 | float32 | 5 / 5 | 67,1 / 67,4 / 67,4 | 0 | não informada |
| CriticalCabs | 8 | 44,1: 8 | int24 | 8 / 0 | 45,9 / 523,0 / 1000,0 | 4 | não informada |
| Mesa Boogie 4x12 V30 | 8 | 44,1: 8 | int24 | 8 / 0 | 500,0 / 1750,0 / 2500,0 | 8 | não informada |
| Mesa Trad 4x12 V30 | 8 | 44,1: 8 | int24 | 8 / 0 | 500,0 / 1750,0 / 2500,0 | 8 | não informada |
| Misc | 8 | 44,1: 5, 48: 3 | int24 (7), int16 (1) | 6 / 2 | 19,2 / 46,7 / 970,5 | 1 | não informada |
| Mesa Boogie 4x12 SM57 V30 (Brohymn) | 6 | 48: 6 | int16 | 0 / 6 | 249,1 / 2000,0 / 2000,0 | 4 | não informada |
| Mesa Oversized 4x12 V30 | 6 | 44,1: 6 | int24 | 6 / 0 | 500,0 / 500,0 / 500,0 | 6 | não informada |
| Travis Mesa Impulses 2 | 6 | 44,1: 6 | int24 | 6 / 0 | 349,6 / 388,6 / 432,3 | 0 | não informada |
| Mesa Stiletto 4x12 V30 SM57 | 5 | 44,1: 5 | int24 | 5 / 0 | 500,0 / 500,0 / 500,0 | 5 | não informada |
| RSHarsh Cab #Week 1-20180226T015608Z-001 | 5 | 44,1: 5 | int24 | 0 / 5 | 92,2 / 92,2 / 92,2 | 0 | não informada |
| Mesa Boogie Studio 22 1x12 | 4 | 44,1: 4 | int24 | 4 / 0 | 416,8 / 584,3 / 793,3 | 2 | não informada |
| IR Guitarist Style Modern Sounds | 3 | 44,1: 3 | int24 | 0 / 3 | 32,6 / 88,5 / 148,5 | 0 | não informada |

Origem (hipótese, pelo nome): vários pacotes levam nome de gabinete/alto-falante (Mesa Boogie, Marshall, Celestion, Orange, Peavey), de produtor/criador (Ola Englund, Joey Sturgis, GuitarHacks, BStar, Rosen Digital, The Metal Factory Studios, Burny) ou são coletâneas (`Complete Impulse Response Pack`, `Misc`, `Online Impulses`). Refutaria: o texto dos leia-me, que não foi lido.

## 3. IRs a 96 kHz ou mais

**4769 arquivos (21,8 %), todos a exatamente 96 kHz**; nenhum a 176,4/192 kHz. Agrupados por pacote e subpasta (a lista arquivo a arquivo teria milhares de linhas e foi omitida; caminhos abreviados, `!/` não aparece: as subpastas incluem o nome do `.zip` quando o arquivo está dentro de um):

| Pacote | Arquivos 96 kHz | de N | Subpastas (arquivos) |
|---|---:|---:|---|
| Complete Impulse Response Pack | 2579 | 11416 | `Fonts\ir\Complete Impulse Response Pack\Marshall 1960A 4x12 (Redwire)\96 KHz-16bit.zip\...` (777); `Fonts\ir\Complete Impulse Response Pack\Marshall 1960A 4x12 (Redwire)\96 KHz-24bit.zip\...` (777); `Fonts\ir\Complete Impulse Response Pack\Mesa Boogie 4x12 700+ Gods Cab BEST.zip\Mesa Boogie 4x12 700+ Gods Cab BEST\...` (723); `Fonts\ir\Complete Impulse Response Pack\Line6 PODxt Cabs.zip\Line6 PODxt Cabs\...` (96); +7 subpastas |
| celestion | 930 | 3829 | `Fonts\ir\celestion\Celestion A-Type 2x12 (Open Back).zip\Celestion A-Type 2x12 (Open Back)\...` (68); `Fonts\ir\celestion\Celestion Blue 2x12 (Open Back).zip\Celestion Blue 2x12 (Open Back)\...` (68); `Fonts\ir\celestion\Celestion Vintage 30 2x12 (Open Back).zip\Celestion Vintage 30  2x12 (Open Back)\...` (68); `Fonts\ir\celestion\Celestion Classic Lead 80 4x12 (Closed).zip\Celestion Classic Lead 80 4x12 (Closed)\...` (66); +10 subpastas |
| Mesa Boogie 4x12 (Gods Cab) | 723 | 2169 | `Fonts\ir\Mesa Boogie 4x12 (Gods Cab).zip\Mesa Boogie 4x12 (Gods Cab)\96\...` (723) |
| Online Impulses | 144 | 543 | `Fonts\ir\Online Impulses.zip\Online Impulses\Unsorted\...` (72); `Fonts\ir\Online Impulses.zip\Online Impulses\Kalthallen IRs\...` (68); `Fonts\ir\Online Impulses.zip\Online Impulses\Lord Awesomeguys Impulses (v0.9)\...` (4) |
| 3Sigma Audio | 110 | 440 | `Fonts\ir\3Sigma Audio.zip\3Sigma Audio\Acoustic\...` (90); `Fonts\ir\3Sigma Audio.zip\3Sigma Audio\4x12\...` (20) |
| BStarA412 FREE IR PACK | 108 | 108 | `Fonts\ir\BStarA412 FREE IR PACK\44.1 kHz (Kemper, etc.)\...` (36); `Fonts\ir\BStarA412 FREE IR PACK\48 kHz ( Fractal, Line 6, QC, Mooer, etc.)\...` (36); `Fonts\ir\BStarA412 FREE IR PACK\96 kHz (Strymoon, Boss, etc.)\...` (36) |
| DSS3 Impulses (Mesa 4x12) | 96 | 100 | `Fonts\ir\DSS3 Impulses (Mesa 4x12).zip\Line6 PODxt Cabs.zip\Line6 PODxt Cabs\...` (96) |
| Rosen Digital | 58 | 58 | `Fonts\ir\Rosen Digital.zip\Rosen Digital\Eds Amp\...` (7); `Fonts\ir\Rosen Digital.zip\Rosen Digital\Marshall Heritage G12H\...` (6); `Fonts\ir\Rosen Digital.zip\Rosen Digital\Bogner Uberkab\...` (6); `Fonts\ir\Rosen Digital.zip\Rosen Digital\Engl 412 ST\...` (6); +11 subpastas |
| Amps IRs-20210715T164435Z-001 | 20 | 847 | `Fonts\ir\Amps IRs-20210715T164435Z-001.zip\Amps IRs\Sigma Fried SS412\...` (20) |
| Peavey | 1 | 579 | `Fonts\ir\Peavey.zip\Peavey\...` (1) |

Bits das IRs a 96 kHz: PCM int 24 bits: 4577, float 32 bits: 192. Duração mediana das de 96 kHz: 79,8 ms (máx 1020,0 ms).

## 4. Fora de 48 kHz e IRs longas

### 4.1 Exigiriam reamostragem para o loader atual (≠ 48 kHz)

**16438 de 21904 arquivos (75,0 %)** não estão a 48 kHz: 44,1 kHz: 9072; 88,2 kHz: 2597; 96 kHz: 4769. Só **5466 (25,0 %)** carregariam sem reamostrar.

Razões de reamostragem para 48 kHz (hipótese: razão inteira é mais simples e barata): 96→48 kHz = 2:1 (inteira); 44,1→48 kHz = 160:147 e 88,2→48 kHz = 80:147 (não inteiras). Se o loader passasse a aceitar 96 kHz, as de 96 kHz não precisariam de reamostragem para operar a 96 kHz.

| Pacote | N | 48 kHz | 44,1 kHz | 88,2 kHz | 96 kHz |
|---|---:|---:|---:|---:|---:|
| Complete Impulse Response Pack | 11416 | 3318 | 3962 | 1557 | 2579 |
| celestion | 3829 | 930 | 1039 | 930 | 930 |
| Mesa Boogie 4x12 (Gods Cab) | 2169 | 723 | 723 | 0 | 723 |
| Amps IRs-20210715T164435Z-001 | 847 | 105 | 722 | 0 | 20 |
| Peavey | 579 | 0 | 578 | 0 | 1 |
| Online Impulses | 543 | 1 | 398 | 0 | 144 |
| 3Sigma Audio | 440 | 110 | 110 | 110 | 110 |
| The Metal Factory Studios | 276 | 138 | 138 | 0 | 0 |
| 247 Cabinet IR Impulse Reponses | 246 | 0 | 246 | 0 | 0 |
| BestPlugins Pack(1) | 236 | 0 | 236 | 0 | 0 |
| BestPlugins Pack | 236 | 0 | 236 | 0 | 0 |
| Joey Sturgis | 211 | 0 | 211 | 0 | 0 |
| Acoustic Guitar | 134 | 103 | 31 | 0 | 0 |
| BStarA412 FREE IR PACK | 108 | 0 | 0 | 0 | 108 |
| DSS3 Impulses (Mesa 4x12) | 100 | 0 | 4 | 0 | 96 |
| Devil_s Lab | 71 | 0 | 71 | 0 | 0 |
| Vintage Microphones | 65 | 5 | 60 | 0 | 0 |
| Rosen Digital | 58 | 0 | 0 | 0 | 58 |
| GuitarHacksImpulses | 54 | 0 | 54 | 0 | 0 |
| GuitarHacks Impulses | 54 | 0 | 54 | 0 | 0 |
| Mesa Boogie 24 Impulses 4x12 | 23 | 23 | 0 | 0 | 0 |
| Mesa Stiletto 4x12 JSX KT77 Power Amp | 23 | 0 | 23 | 0 | 0 |
| Mesa Nomad 55 | 19 | 0 | 19 | 0 | 0 |
| Burny Mesa OS 6505 HR | 17 | 0 | 17 | 0 | 0 |
| Mesa Boogie 412 (RECABINET) | 16 | 0 | 16 | 0 | 0 |
| Mesa Boogie 4x12 E906 | 12 | 0 | 12 | 0 | 0 |
| Orange | 12 | 0 | 12 | 0 | 0 |
| IR Pack JB | 11 | 1 | 10 | 0 | 0 |
| Mesa Boogie OS 4x12 V30 | 11 | 0 | 11 | 0 | 0 |
| Ola Englund - Impulse Pack | 11 | 0 | 11 | 0 | 0 |
| Gibson J200 Jumbo | 10 | 0 | 10 | 0 | 0 |
| CriticalCabs | 8 | 0 | 8 | 0 | 0 |
| Mesa Boogie 4x12 V30 | 8 | 0 | 8 | 0 | 0 |
| Mesa Trad 4x12 V30 | 8 | 0 | 8 | 0 | 0 |
| Misc | 8 | 3 | 5 | 0 | 0 |
| Mesa Boogie 4x12 SM57 V30 (Brohymn) | 6 | 6 | 0 | 0 | 0 |
| Mesa Oversized 4x12 V30 | 6 | 0 | 6 | 0 | 0 |
| Travis Mesa Impulses 2 | 6 | 0 | 6 | 0 | 0 |
| Mesa Stiletto 4x12 V30 SM57 | 5 | 0 | 5 | 0 | 0 |
| RSHarsh Cab #Week 1-20180226T015608Z-001 | 5 | 0 | 5 | 0 | 0 |
| Mesa Boogie Studio 22 1x12 | 4 | 0 | 4 | 0 | 0 |
| IR Guitarist Style Modern Sounds | 3 | 0 | 3 | 0 | 0 |

Pacotes 100 %% a 48 kHz (nada a reamostrar): Mesa Boogie 24 Impulses 4x12, Mesa Boogie 4x12 SM57 V30 (Brohymn).

### 4.2 Mais longas que 500 ms (custo de convolução no Pi)

**1508 arquivos (6,9 %) > 500 ms**; duração mediana dessas 921,5 ms, máxima 18000,0 ms (793800 amostras).

Custo (hipótese, a medir no Pi): a convolução particionada cresce aproximadamente linear com o comprimento; 500 ms = 24.000 amostras a 48 kHz e 48.000 amostras a 96 kHz (2x). Refutaria: medir o plugin `ir` no Pi com IRs de 500 ms e 1000 ms.

| Pacote | > 500 ms | Maior (ms) | Subpastas principais (arquivos) |
|---|---:|---:|---|
| Complete Impulse Response Pack | 703 | 18000,0 | `Fonts\ir\Complete Impulse Response Pack\Marshall 1960A+B JCM800+900 4x12 LOT mics.zip\Marshall 1960A+B JCM800+900 4x12 LOT mics\...` (119); `Fonts\ir\Complete Impulse Response Pack\Line6 PODxt Cabs.zip\Line6 PODxt Cabs\...` (96); `Fonts\ir\Complete Impulse Response Pack\Actual Band and Song IRs.zip\Actual Band and Song IRs\...` (59); +65 subpastas |
| The Metal Factory Studios | 244 | 1178,0 | `Fonts\ir\The Metal Factory Studios.zip\The Metal Factory Studios\Bogner 412 Ubercab\...` (64); `Fonts\ir\The Metal Factory Studios.zip\The Metal Factory Studios\ENGL E412 V60\...` (40); `Fonts\ir\The Metal Factory Studios.zip\The Metal Factory Studios\Framus Dragon 412 V30\...` (40); +4 subpastas |
| BStarA412 FREE IR PACK | 108 | 500,0 | `Fonts\ir\BStarA412 FREE IR PACK\44.1 kHz (Kemper, etc.)\...` (36); `Fonts\ir\BStarA412 FREE IR PACK\48 kHz ( Fractal, Line 6, QC, Mooer, etc.)\...` (36); `Fonts\ir\BStarA412 FREE IR PACK\96 kHz (Strymoon, Boss, etc.)\...` (36) |
| DSS3 Impulses (Mesa 4x12) | 100 | 3607,6 | `Fonts\ir\DSS3 Impulses (Mesa 4x12).zip\Line6 PODxt Cabs.zip\Line6 PODxt Cabs\...` (96); `Fonts\ir\DSS3 Impulses (Mesa 4x12).zip\DSS3 Impulses (Mesa 4x12)\...` (4) |
| Devil_s Lab | 71 | 4000,0 | `Fonts\ir\Devil_s Lab.zip\Devil_s Lab\Liwyatan\...` (18); `Fonts\ir\Devil_s Lab.zip\Devil_s Lab\Buer\...` (17); `Fonts\ir\Devil_s Lab.zip\Devil_s Lab\Cagnazzo\...` (10); +3 subpastas |
| 247 Cabinet IR Impulse Reponses | 35 | 1458,4 | `Fonts\ir\247 Cabinet IR Impulse Reponses.zip\247 Cabinet IR Impulse Reponses\...` (35) |
| BestPlugins Pack(1) | 33 | 1458,4 | `Fonts\ir\BestPlugins Pack(1).zip\BestPlugins Pack\...` (33) |
| BestPlugins Pack | 33 | 1458,4 | `Fonts\ir\BestPlugins Pack.zip\BestPlugins Pack\...` (33) |
| Online Impulses | 31 | 2000,0 | `Fonts\ir\Online Impulses.zip\Online Impulses\Guitarhack Impulses\...` (16); `Fonts\ir\Online Impulses.zip\Online Impulses\Telos IR\...` (5); `Fonts\ir\Online Impulses.zip\Online Impulses\Messiah\...` (4); +2 subpastas |
| Mesa Stiletto 4x12 JSX KT77 Power Amp | 23 | 1500,0 | `Fonts\ir\Mesa Stiletto 4x12 JSX KT77 Power Amp.zip\Mesa Stiletto 4x12 JSX KT77 Power Amp\SM57\...` (19); `Fonts\ir\Mesa Stiletto 4x12 JSX KT77 Power Amp.zip\Mesa Stiletto 4x12 JSX KT77 Power Amp\AKG C1000\...` (4) |
| GuitarHacksImpulses | 15 | 1514,8 | `Fonts\ir\GuitarHacksImpulses.zip\GuitarHacksImpulses\GuitarHacks Impulses\...` (15) |
| GuitarHacks Impulses | 15 | 1514,8 | `Fonts\ir\GuitarHacks Impulses\Multiple Fredman, Straight and 45\...` (9); `Fonts\ir\GuitarHacks Impulses\Original 3 Impulses\...` (3); `Fonts\ir\GuitarHacks Impulses\Single Fredman Style and Sneap Edge\...` (3) |
| Mesa Boogie 4x12 E906 | 12 | 2000,0 | `Fonts\ir\Mesa Boogie 4x12 E906.zip\Mesa Boogie 4x12  E906\...` (12) |
| Mesa Boogie OS 4x12 V30 | 11 | 500,0 | `Fonts\ir\Mesa Boogie OS 4x12 V30.zip\Mesa Boogie OS 4x12 V30\...` (11) |
| Orange | 11 | 1000,0 | `Fonts\ir\Orange.zip\Orange\Orange 4x12 V30\...` (7); `Fonts\ir\Orange.zip\Orange\Orange 2x12\...` (2); `Fonts\ir\Orange.zip\Orange\Orange 4x12 II\...` (2) |
| Amps IRs-20210715T164435Z-001 | 10 | 5944,3 | `Fonts\ir\Amps IRs-20210715T164435Z-001.zip\Amps IRs\AmpegSVT\...` (7); `Fonts\ir\Amps IRs-20210715T164435Z-001.zip\Amps IRs\vox ac120\...` (2); `Fonts\ir\Amps IRs-20210715T164435Z-001.zip\Amps IRs\ToneJunkie\...` (1) |
| Mesa Boogie 4x12 V30 | 8 | 2500,0 | `Fonts\ir\Mesa Boogie 4x12 V30.zip\Mesa Boogie 4x12 V30\...` (8) |
| Mesa Trad 4x12 V30 | 8 | 2500,0 | `Fonts\ir\Mesa Trad 4x12 V30.zip\Mesa Trad 4x12 V30\...` (8) |
| Peavey | 8 | 1310,6 | `Fonts\ir\Peavey.zip\Peavey\Peavey Delta Blues 1x15\...` (8) |
| Mesa Oversized 4x12 V30 | 6 | 500,0 | `Fonts\ir\Mesa Oversized 4x12 V30.zip\Mesa Oversized 4x12 V30\...` (6) |
| Mesa Stiletto 4x12 V30 SM57 | 5 | 500,0 | `Fonts\ir\Mesa Stiletto 4x12 V30 SM57.zip\Mesa Stiletto 4x12 V30 SM57\...` (5) |
| CriticalCabs | 4 | 1000,0 | `Fonts\ir\CriticalCabs.zip\CriticalCabs\Critical.Cabs.Messiah.Impulse.Pack.WAV.AXE.FX-VON.G\...` (4) |
| IR Pack JB | 4 | 1000,0 | `Fonts\ir\IR Pack JB.zip\IR Pack JB\Free IR Pack JB\...` (4) |
| Mesa Boogie 4x12 SM57 V30 (Brohymn) | 4 | 2000,0 | `Fonts\ir\Mesa Boogie 4x12 SM57 V30 (Brohymn).zip\Mesa Boogie 4x12 SM57 V30 (Brohymn)\...` (4) |
| Mesa Boogie Studio 22 1x12 | 2 | 793,3 | `Fonts\ir\Mesa Boogie Studio 22 1x12.zip\Mesa Boogie Studio 22 1x12\...` (2) |
| celestion | 2 | 5944,3 | `Fonts\ir\celestion\Celestion Vintage 30 4x12.zip\Celestion Vintage 30 4x12\...` (2) |
| Misc | 1 | 970,5 | `Fonts\ir\Misc.zip\Misc\...` (1) |
| Ola Englund - Impulse Pack | 1 | 1828,6 | `Fonts\ir\Ola Englund - Impulse Pack.zip\Ola Englund - Impulse Pack\...` (1) |

Arquivos > 2000 ms: 244; o maior tem 18000,0 ms (hipótese: gravações de sala/reverb, não de gabinete; refutaria: ouvir/inspecionar a envoltória).

## 5. O que não pôde ser lido

- **14 arquivos `.mp3`** (pacotes `Online Impulses` e `Complete Impulse Response Pack`; 7 distintos, repetidos nos dois): não são PCM, fora do escopo do parser.
- **2 `.wav` com cabeçalho não reconhecido** (`Mesa Boogie 24 Impulses 4x12`, arquivo `...near_dc.wav`, também repetido em `Complete Impulse Response Pack`): hipótese: arquivo corrompido ou não-RIFF.
- Não há `.rar`/`.7z` na biblioteca. Os `.zip` foram abertos em memória (até 3 níveis de aninhamento); nenhum falhou.
- Arquivos não-áudio (PDF, TXT, RTF de leia-me/manual/licença) foram apenas listados por nome; o conteúdo **não foi lido**, então a licença segue "não informada" onde não há arquivo indicado.
- Os cabeçalhos WAV lidos não trazem fabricante; a origem é inferida só do nome da pasta.

## 6. Deduplicação por conteúdo de áudio

Método: SHA-256 do chunk `data` PCM (cabeçalho e metadados ignorados), lendo cada arquivo inteiro (inclusive dentro de zips, em memória; nada gravado). Dois arquivos são "o mesmo áudio" se têm o mesmo hash, mesmo em pacotes/zips diferentes. Ordem de referência: pacotes específicos primeiro, `Complete Impulse Response Pack` por último; a 1ª ocorrência nessa ordem é a "única" e as demais são "duplicatas de" ela (hipótese: a coletânea reúne cópias dos outros pacotes; refutaria: inverter a ordem de referência e ver se a tabela de origem se inverte).

### 6.1 Totais

| Item | Arquivos | % |
|---|---:|---:|
| Total lido | 21904 | 100,0 % |
| Conteúdos únicos | 17426 | 79,6 % |
| Duplicatas (mesmo áudio já visto) | 4478 | 20,4 % |

Das 4478 duplicatas, 566 (12,6 %) repetem um arquivo do **mesmo pacote** e 3912 (87,4 %) de **outro pacote**. O maior grupo de cópias idênticas tem 6 arquivos.

### 6.2 Por pacote

"Únicos" = arquivos do pacote cujo áudio aparece pela 1ª vez nele; "duplicados" = os que repetem outro já visto; "cópias de" = pacote onde está o original (n).

| Pacote | Arquivos | Únicos | Duplicados | % dup. | Cópias de (pacote: n) |
|---|---:|---:|---:|---:|---|
| Complete Impulse Response Pack | 11416 | 7976 | 3440 | 30,1 % | Mesa Boogie 4x12 (Gods Cab): 2169; Online Impulses: 387; (o próprio pacote): 305; celestion: 172; +17 pacotes |
| BestPlugins Pack(1) | 236 | 0 | 236 | 100,0 % | 247 Cabinet IR Impulse Reponses: 235; BestPlugins Pack: 1 |
| BestPlugins Pack | 236 | 1 | 235 | 99,6 % | 247 Cabinet IR Impulse Reponses: 235 |
| 3Sigma Audio | 440 | 260 | 180 | 40,9 % | (o próprio pacote): 180 |
| Amps IRs-20210715T164435Z-001 | 847 | 693 | 154 | 18,2 % | Acoustic Guitar: 134; 3Sigma Audio: 20 |
| BStarA412 FREE IR PACK | 108 | 36 | 72 | 66,7 % | (o próprio pacote): 72 |
| Online Impulses | 543 | 473 | 70 | 12,9 % | GuitarHacks Impulses: 57; CriticalCabs: 8; (o próprio pacote): 4; Mesa Stiletto 4x12 JSX KT77 Power Amp: 1 |
| GuitarHacksImpulses | 54 | 0 | 54 | 100,0 % | GuitarHacks Impulses: 54 |
| Gibson J200 Jumbo | 10 | 0 | 10 | 100,0 % | Acoustic Guitar: 10 |
| Mesa Trad 4x12 V30 | 8 | 0 | 8 | 100,0 % | Mesa Boogie 4x12 V30: 8 |
| Mesa Oversized 4x12 V30 | 6 | 0 | 6 | 100,0 % | Mesa Boogie OS 4x12 V30: 6 |
| IR Pack JB | 11 | 5 | 6 | 54,5 % | 247 Cabinet IR Impulse Reponses: 6 |
| Rosen Digital | 58 | 55 | 3 | 5,2 % | (o próprio pacote): 3 |
| Orange | 12 | 10 | 2 | 16,7 % | IR Pack JB: 2 |
| Ola Englund - Impulse Pack | 11 | 10 | 1 | 9,1 % | (o próprio pacote): 1 |
| Joey Sturgis | 211 | 210 | 1 | 0,5 % | (o próprio pacote): 1 |
| celestion | 3829 | 3829 | 0 | 0,0 % | - |
| Vintage Microphones | 65 | 65 | 0 | 0,0 % | - |
| Travis Mesa Impulses 2 | 6 | 6 | 0 | 0,0 % | - |
| The Metal Factory Studios | 276 | 276 | 0 | 0,0 % | - |
| RSHarsh Cab #Week 1-20180226T015608Z-001 | 5 | 5 | 0 | 0,0 % | - |
| Peavey | 579 | 579 | 0 | 0,0 % | - |
| Misc | 8 | 8 | 0 | 0,0 % | - |
| Mesa Stiletto 4x12 V30 SM57 | 5 | 5 | 0 | 0,0 % | - |
| Mesa Stiletto 4x12 JSX KT77 Power Amp | 23 | 23 | 0 | 0,0 % | - |
| Mesa Nomad 55 | 19 | 19 | 0 | 0,0 % | - |
| Mesa Boogie Studio 22 1x12 | 4 | 4 | 0 | 0,0 % | - |
| Mesa Boogie OS 4x12 V30 | 11 | 11 | 0 | 0,0 % | - |
| Mesa Boogie 4x12 V30 | 8 | 8 | 0 | 0,0 % | - |
| Mesa Boogie 4x12 SM57 V30 (Brohymn) | 6 | 6 | 0 | 0,0 % | - |
| Mesa Boogie 4x12 E906 | 12 | 12 | 0 | 0,0 % | - |
| Mesa Boogie 4x12 (Gods Cab) | 2169 | 2169 | 0 | 0,0 % | - |
| Mesa Boogie 412 (RECABINET) | 16 | 16 | 0 | 0,0 % | - |
| Mesa Boogie 24 Impulses 4x12 | 23 | 23 | 0 | 0,0 % | - |
| IR Guitarist Style Modern Sounds | 3 | 3 | 0 | 0,0 % | - |
| GuitarHacks Impulses | 54 | 54 | 0 | 0,0 % | - |
| Devil_s Lab | 71 | 71 | 0 | 0,0 % | - |
| DSS3 Impulses (Mesa 4x12) | 100 | 100 | 0 | 0,0 % | - |
| CriticalCabs | 8 | 8 | 0 | 0,0 % | - |
| Burny Mesa OS 6505 HR | 17 | 17 | 0 | 0,0 % | - |
| Acoustic Guitar | 134 | 134 | 0 | 0,0 % | - |
| 247 Cabinet IR Impulse Reponses | 246 | 246 | 0 | 0,0 % | - |

Pacotes mais copiados por outros (originais de cópias em outro pacote): Mesa Boogie 4x12 (Gods Cab) (2169), 247 Cabinet IR Impulse Reponses (476), Online Impulses (387), celestion (172), GuitarHacks Impulses (169), Acoustic Guitar (144).

### 6.3 Distribuições só sobre os 17426 únicos

| Taxa | Únicos | % |
|---|---:|---:|
| 44,1 kHz | 6683 | 38,4 % |
| 48 kHz | 4564 | 26,2 % |
| 88,2 kHz | 2551 | 14,6 % |
| 96 kHz | 3628 | 20,8 % |
| 176,4 kHz | 0 | 0,0 % |
| 192 kHz | 0 | 0,0 % |

Canais: mono 16403 (94,1 %), estéreo 1023 (5,9 %). Bits: int 24 bits: 16879, float 32 bits: 337, int 16 bits: 210.

Duração: mínima 2,1 ms, mediana 82,1 ms, máxima 18000,0 ms; > 500 ms: 972 (5,6 %).

Relevância para o loader de 48 kHz (só únicos): 12862 fora de 48 kHz exigiriam reamostragem (73,8 %); 3628 a 96 kHz; 4372 são 48 kHz, mono, 24 bits ou mais.

### 6.4 Quase-duplicatas: o mesmo conjunto em taxas/bits diferentes (famílias)

Método (barato, sem ler o áudio): **família** = pacote + caminho normalizado (sem pastas de taxa/bits/duração, sem `.zip`, `-`/`_` como espaço) + duração dentro de ±1 ms, só sobre os 17426 conteúdos únicos da seção 6. Uma família com 2 ou mais taxas é "a mesma IR em várias taxas" (hipótese; ver a confirmação abaixo).

| Item | Valor |
|---|---:|
| Conteúdos únicos (seção 6) | 17426 |
| Famílias (estimativa de IRs realmente distintas) | **7524** (43,2 % dos únicos; 34,3 % dos 21904 arquivos) |
| Famílias multi-taxa (2+ taxas) | 2495 (reúnem 12360 arquivos) |
| Famílias de 1 só arquivo | 5007 |
| Tamanho das famílias (arquivos: nº) | 1: 5007, 2: 16, 3: 722, 4: 1001, 5: 2, 7: 1, 8: 775 |

**Hipótese:** há ~7524 IRs realmente distintas, não 21904. Refutaria: (a) correlação baixa entre irmãos de uma família (abaixo); (b) famílias de tamanho 8 ou 5/7 serem na verdade IRs diferentes com o mesmo nome normalizado (conferir os nomes originais); (c) IRs iguais em pacotes diferentes com nomes diferentes não são agrupadas aqui (sub-contagem possível).

#### Por pacote (só pacotes com famílias multi-taxa mostram confirmação)

| Pacote | Únicos | Famílias | Famílias multi-taxa | Amostra confirmada (corr. ≥ 0,99 / amostradas) | Pior corr. da amostra | Controle: corr. entre famílias diferentes (mediana / máx.) |
|---|---:|---:|---:|---|---:|---|
| Complete Impulse Response Pack | 7976 | 2537 | 777 | 20 / 20 | 0,9999 | 0,837 / 0,986 |
| celestion | 3829 | 1039 | 930 | 3 / 20 | 0,9757 | 0,838 / 0,98 |
| Mesa Boogie 4x12 (Gods Cab) | 2169 | 724 | 723 | 20 / 20 | 0,9992 | 0,74 / 0,976 |
| Amps IRs-20210715T164435Z-001 | 693 | 693 | 0 | - | - | - |
| Peavey | 579 | 579 | 0 | - | - | - |
| Online Impulses | 473 | 440 | 0 | - | - | - |
| The Metal Factory Studios | 276 | 276 | 0 | - | - | - |
| 3Sigma Audio | 260 | 65 | 65 | 15 / 20 | 0,9651 | 0,242 / 0,991 |
| 247 Cabinet IR Impulse Reponses | 246 | 246 | 0 | - | - | - |
| Joey Sturgis | 210 | 210 | 0 | - | - | - |
| Acoustic Guitar | 134 | 134 | 0 | - | - | - |
| DSS3 Impulses (Mesa 4x12) | 100 | 100 | 0 | - | - | - |
| Devil_s Lab | 71 | 71 | 0 | - | - | - |
| Vintage Microphones | 65 | 65 | 0 | - | - | - |
| Rosen Digital | 55 | 55 | 0 | - | - | - |
| GuitarHacks Impulses | 54 | 54 | 0 | - | - | - |
| BStarA412 FREE IR PACK | 36 | 36 | 0 | - | - | - |
| Mesa Boogie 24 Impulses 4x12 | 23 | 23 | 0 | - | - | - |
| Mesa Stiletto 4x12 JSX KT77 Power Amp | 23 | 23 | 0 | - | - | - |
| Mesa Nomad 55 | 19 | 19 | 0 | - | - | - |
| Burny Mesa OS 6505 HR | 17 | 17 | 0 | - | - | - |
| Mesa Boogie 412 (RECABINET) | 16 | 16 | 0 | - | - | - |
| Mesa Boogie 4x12 E906 | 12 | 12 | 0 | - | - | - |
| Mesa Boogie OS 4x12 V30 | 11 | 11 | 0 | - | - | - |
| Ola Englund - Impulse Pack | 10 | 10 | 0 | - | - | - |
| Orange | 10 | 10 | 0 | - | - | - |
| CriticalCabs | 8 | 8 | 0 | - | - | - |
| Mesa Boogie 4x12 V30 | 8 | 8 | 0 | - | - | - |
| Misc | 8 | 8 | 0 | - | - | - |
| Mesa Boogie 4x12 SM57 V30 (Brohymn) | 6 | 6 | 0 | - | - | - |
| Travis Mesa Impulses 2 | 6 | 6 | 0 | - | - | - |
| IR Pack JB | 5 | 5 | 0 | - | - | - |
| Mesa Stiletto 4x12 V30 SM57 | 5 | 5 | 0 | - | - | - |
| RSHarsh Cab #Week 1-20180226T015608Z-001 | 5 | 5 | 0 | - | - | - |
| Mesa Boogie Studio 22 1x12 | 4 | 4 | 0 | - | - | - |
| IR Guitarist Style Modern Sounds | 3 | 3 | 0 | - | - | - |
| BestPlugins Pack | 1 | 1 | 0 | - | - | - |

Confirmação: por pacote com famílias multi-taxa, até 20 famílias sorteadas (semente fixa); cada membro foi reamostrado por FFT para a menor taxa da família e comparado ao membro de menor taxa pela correlação cruzada normalizada de pico (1ª canal). **Leitura (hipótese):** em `Complete Impulse Response Pack` (0,9999 no pior caso, controle ≤ 0,986) e `Mesa Boogie 4x12 (Gods Cab)` (0,9992; controle ≤ 0,976) as famílias são a mesma IR; em `3Sigma Audio` 15 de 20 e em `celestion` só 3 de 20 passam de 0,99 (pior 0,965 e 0,976). Em `celestion` o controle (IRs diferentes do mesmo pacote) chega a 0,98, então a correlação sozinha **não separa** bem "mesma IR em outra taxa" de "outra IR parecida"; a evidência a favor é o nome e a duração iguais. Hipótese para a correlação menor: filtros/anti-aliasing diferentes em cada render de taxa (a reamostragem FFT usada aqui é simples, sem janela). Refutaria: comparar cada irmão com o melhor entre as demais famílias do mesmo pacote (o irmão deveria ser o primeiro) ou ouvir/medir a resposta em frequência até 20 kHz.

Dica de uso: no app web (`tools/ir-browser`), a opção **agrupar por família (todas as taxas)** mostra uma linha por família com o contador (×N) e as taxas disponíveis; para o plugin `ir` a 48 kHz, a versão de 48 kHz de cada família evita reamostrar.

