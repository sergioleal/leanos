# Processamento multitaxa e 8 cadeias: estudo (hipóteses, não decisão)

Origem: pedido da gestora (2026-12-06), a partir da observação do usuário de que o octave (pior bloco 648 µs = 48,6 % do orçamento de
1333 µs) mostra que **capacidade de processamento pode disputar prioridade com a latência**. Meta em estudo: **8 cadeias completas
(NAM + IR + efeitos) simultâneas**, possivelmente com os efeitos numa taxa diferente da interface.
> **Atualização de 2026-12-06 (decisão do usuário):** o sistema NÃO usará blocos de 32 a 128 amostras; só blocos alinhados ao USB:
> **6, 12, 24 e 48 amostras a 48 kHz** (1, 2, 4 e 8 microquadros de 125 µs; orçamento do bloco = 125, 250, 500 e 1000 µs). Os §1 a §6 abaixo
> foram escritos para o bloco de 64 amostras (1333 µs); o **§7** refaz a conta para os blocos alinhados. A 96/192 kHz os blocos
> alinhados são 12/24 e 24/48 amostras; com a multitaxa de razão 4, o bloco de 24 amostras a 192 kHz vira **6 amostras a 48 kHz**.

Regra de leitura: **dado medido é dado; o resto é hipótese** (H), cada uma com o que a sustenta, o que a refutaria e o teste que decide.
Nada aqui foi medido no Pi; as medidas novas são do QEMU (TCG), que **não representa o Pi 500**: servem só para comparar variantes.

## 1. Orçamento de CPU (dado medido no Pi + conta)

Custos medidos no Pi (bloco de 64 amostras a 48 kHz; `docs/RIG.md` §4 item 5 e `docs/TAXAS_CONSOLIDADO.md` #0201): NAM Full 68 µs,
IR de caixa (4 mil taps) 10 µs, gate 0,8 µs, eq 0,8 µs, delay 6,5 µs, octave 648 µs no **pior bloco** (média 21 µs: roda em rajadas).
Cadeia completa de referência (sem octave): 0,8 + 68 + 10 + 0,8 + 6,5 = **86,1 µs por bloco de 64** (o `rig sim` mediu boards de 92, 80
e 36 µs). Orçamento do bloco de 64 amostras = 64 / taxa: **1333 µs (48 kHz), 667 µs (96 kHz), 333 µs (192 kHz)**.
Núcleos: o Pi 500 tem 4; com o áudio de baixa latência o **núcleo 3 é exclusivo da thread de áudio** (tick desligado) e o resto roda nos
núcleos 0 a 2 (`docs/AUDIO.md` §16). Logo, para DSP fora da thread de áudio, **3 núcleos**.
"Pior caso" abaixo = nominal x 2 (derivado de `RIG.md`: 4 cadeias NAM Full + caixa + sala medem 54,6 % de pior caso; nominal 4 x 92 µs =
27,6 % de 1333 µs; razão 1,98). É uma regra de bolso, não uma medida por cadeia.

### 1.1 Tudo na taxa da interface ("nativo")
Hipótese de custo: NAM, gate, eq, delay custam o mesmo por amostra em qualquer taxa; a IR, para a mesma duração em segundos, tem
M x mais taps (M = taxa / 48 kHz) e custa até M x mais (limite superior: a convolução particionada por FFT cresce menos).
Cadeia nativa: 86,1 µs (48k), 96,1 µs (96k), 116,1 µs (192k). **Um modelo NAM treinado a 48 kHz não carrega a 96/192 kHz** (§3).
Mesmo assim, para a conta de CPU, % do orçamento no núcleo mais carregado (nominal / pior caso):

| Taxa | Orçamento do bloco | 1 cadeia | 4 cadeias, 1 núcleo | 4 cadeias, 3 núcleos (2+1+1) | 8 cadeias, 3 núcleos (3+3+2) |
|---|---|---|---|---|---|
| 48 kHz | 1333 µs | 6,5 % / 12,9 % | 25,8 % / 51,7 % | 12,9 % / 25,8 % | 19,4 % / 38,7 % |
| 96 kHz | 667 µs | 14,4 % / 28,8 % | 57,7 % / 115 % | 28,8 % / 57,7 % | 43,2 % / 86,5 % |
| 192 kHz | 333 µs | 34,8 % / 69,7 % | 139 % / 279 % | 69,7 % / 139 % | **104 % / 209 %** |

Conta (8 cadeias, 192 kHz, 3 núcleos): 3 cadeias x 116,1 µs = 348 µs no núcleo mais carregado; 348 / 333 = 104 %. Passa do orçamento mesmo
no nominal. A 48 kHz: 3 x 86,1 = 258 µs; 258 / 1333 = 19,4 %.

### 1.2 Multitaxa (efeitos a 48 kHz, interface a 96/192 kHz)
Por bloco de 64 amostras da interface, o processamento a 48 kHz cobre 64 / M amostras: custo da cadeia = 86,1 / M + custo da reamostragem R
(subida + descida, medida no §2). Exemplo 192 kHz: 86,1 / 4 = 21,5 µs + R por cadeia; 3 cadeias por núcleo = 64,6 + 3 R µs de 333 µs.
Com R = 15 µs (estimativa conservadora do Pi, §2; qualidade 1) a cadeia multitaxa custa 21,5 + 15 = 36,5 µs a 192 kHz e 43 + 15 = 58 µs a 96 kHz.
8 cadeias em 3 núcleos (3 no mais carregado): **192 kHz: 110 µs de 333 µs = 33 % nominal / 66 % pior caso** (nativo: 104 % / 209 %);
**96 kHz: 174 µs de 667 µs = 26 % / 52 %** (nativo: 43 % / 86 %). Cabe com folga na CPU; a conta não inclui o octave (§1.3).

### 1.3 O octave
Nativo, a janela do octave (40 ms) vale M x mais amostras: pior bloco estimado **648 µs (48k) -> 1296 µs (96k) -> 2592 µs (192k)** contra
orçamentos de 1333 / 667 / 333 µs (H: o custo da rajada cresce com a taxa; a 96/192 kHz nativo ele passa de 100 % do bloco). Em multitaxa
(octave a 48 kHz) o pior bloco continua 648 µs numa rajada, mas medido em blocos de 1333 µs de tempo real; o que muda é que o orçamento
da interface (333 µs) deixa de ser o do octave, desde que ele rode numa thread/bloco próprio (§4). 8 octaves de 648 µs = 5184 µs contra
3 núcleos x 1333 µs x 50 % = 2000 µs: **8 octaves simultâneos não cabem nem a 48 kHz** com o pior bloco; só com a rajada espalhada
(`octavesp`, aguardando o dado do Pi) ou com poucos octaves.

### 1.4 Gargalos, em ordem de suspeita (H)
- **H-cpu**: a 48 kHz a CPU não é o gargalo (19,4 % / 38,7 % com 8 cadeias). Sustenta: conta acima. Refutaria: P99,9 de 8 instâncias em 3 núcleos > 50 %. Teste: `nambench` com 8 processos em 3 núcleos, núcleo 3 com o áudio ligado.
- **H-cache/memória**: L2 por núcleo e L3 compartilhado do Cortex-A76 podem inflar o NAM quando 3 núcleos rodam o mesmo tipo de carga (pesos do NAM + anéis de histórico + IR). Sustenta: `nambench` multiprocesso já mostrou razão ~2 entre nominal e pior caso. Refutaria: custo por bloco igual com 1 e com 3 núcleos ocupados. Teste: o mesmo `nambench` com 1, 2 e 3 processos e comparar P99,9 por processo.
- **H-sinc**: a sincronização entre núcleos (fila `PCM.lock` compartilhada, entrega ao núcleo 3) pesa mais que a CPU quando há 8 produtores. Sustenta: a trava é compartilhada com `pcm_write`. Refutaria: jitter e `gap_audio` iguais com 1 e com 8 produtores. Teste: `rig lead` com 3 processos de NAM Full ligados.
- **H-rajada**: o gargalo real são as rajadas (octave, tuner/YIN) que não somam em média mas somam no pior bloco quando alinham. Teste: duas cadeias com octave com deslocamentos de fase diferentes (`rig sim`).

## 2. Reamostragem: custo e atraso (protótipo `resamp`, medido)

Protótipo: plugin LOPS `com.leanos.resamp` (projeto `lops-plugins/resamp`, commit cc3368c e seguintes): FIR polifásico de fase linear,
janela de Kaiser, taxa baixa fixa em 48 kHz; decima, aplica um ganho e interpola de volta. 6 testes de áudio no PC (ganho DC, passagem,
rejeição, bypass bit a bit, independência do bloco, atraso do impulso) + 4 de contrato, todos passando.

Projeto (dado, do código): **qualidade 1** = 90 dB de rejeição, passa até 20 kHz, rejeita a partir de 24 kHz; **qualidade 0** = 60 dB, passa
até 16 kHz. Taps N e atraso medido pelo pico do impulso (ida e volta, em amostras da taxa alta):

| Razão | Qualidade | N (taps) | Atraso medido (amostras alta) | Atraso (ms) | MACs por amostra alta (2N/M) |
|---|---|---|---|---|---|
| 2 (96 kHz) | 0 | 45 | 44 | 0,458 | ~45 |
| 2 (96 kHz) | 1 | 139 | 138 | 1,438 | ~139 |
| 4 (192 kHz) | 0 | 89 | 88 | 0,458 | ~45 |
| 4 (192 kHz) | 1 | 277 | 276 | 1,438 | ~140 |

O atraso em **ms** é o mesmo nas duas razões: ele depende da largura da transição em Hz e da rejeição, não da taxa
(atraso ~ (A - 8) / (28,7 x transição em Hz) s por sentido, dobrado na ida e volta).
Comparação: a ida e volta da cadeia vazia medida é ~1,75 ms (`TAXAS_CONSOLIDADO` #0189, carga 0: 1749 µs). **A qualidade 1 soma 1,44 ms
(+82 %); a qualidade 0 soma 0,46 ms (+26 %).**

Custo por bloco de 64 amostras da taxa alta (**QEMU, não vale para o Pi**; `rig sim`, N = 6000, média / pior bloco): razão 4 qualidade 1:
**63,2 µs / 1076 µs**; razão 2 qualidade 1: **57,5 / 1291 µs**; razão 4 qualidade 0: **23,3 / 487 µs**. A média acompanha o número de MACs
(140, 139 e 45 por amostra); o pior bloco do QEMU é ruído do emulador (o octave tem o mesmo padrão), não conclui nada.
Estimativa para o Pi (H): a 140 MACs por amostra x 64 = 8960 MACs por bloco; a ~1,7 ns por MAC (soma em cadeia, latência de 4 ciclos a
2,4 GHz) dá ~15 µs; com 4 acumuladores/NEON, ~4 µs. Em qualquer caso, o custo do reamostrador (~4 a 15 µs por bloco) é **pequeno**
frente ao do NAM (68 µs); o preço da multitaxa é a **latência**, não a CPU.

Alternativas para reduzir o atraso (todas H, não implementadas): FIR de fase mínima (atraso de poucas amostras, fase não linear);
meia-banda IIR (atraso ~ amostras, fase não linear); transição maior (passa até 16 kHz: já é a qualidade 0). Teste que decide: ouvir/medir
o desvio de fase em guitarra (pergunta de som, não de CPU).

## 3. Quais efeitos toleram taxa menor; o NAM é treinado a taxa fixa?

**Dado (verificado no código e nos modelos):**
- Os dois `.nam` locais (`models/nam/jcm800`, `models/nam/mesa-drec`) trazem `"sample_rate": 48000`; `scripts/nam2nbn.py` grava esse campo
  no `.nbn` (padrão 48000 se ausente) e o plugin NAM **recusa** o modelo se a taxa do modelo for diferente da do host
  (`plugins/nam/src/lib.rs:62`, `AssetError::BadData`). Ou seja: **hoje nenhum modelo NAM carrega a 96 ou 192 kHz.**
- O campo receptivo do JCM800 (submodelo grande) é de ~6347 amostras e a maior dilatação é de 239 amostras. As dilatações são em **amostras**:
  a 48 kHz alcançam 132 ms e 5 ms; a 192 kHz a mesma rede alcançaria 33 ms e 1,2 ms.
- As IRs `.nbi` só são aceitas a 48 kHz (`nambench.rs:476`).
**Hipóteses:**
- H-nam: um NAM treinado a 48 kHz rodado a 96/192 kHz muda de som (as constantes de tempo da rede encolhem M x), logo não é um uso válido;
  precisaria de modelo treinado na taxa alta (custo por amostra igual, mas M x mais amostras por segundo) ou de reamostragem. Sustenta: dilatações em amostras. Refutaria: o NAM de 48 kHz rodado a 96 kHz com sinal reamostrado soando igual. Teste: no PC, comparar a saída do modelo a 48 kHz com o caminho 48->96->(NAM em 96)->48.
- H-ir: a IR toleraria taxa menor (é só convolução, passa-baixas natural da caixa em ~5 a 8 kHz) e o delay também; o gate e o eq a 48 kHz
  perdem só a banda acima de 24 kHz. Teste: espectro das IRs/caixas acima de 20 kHz.
- H-octave: o octave (SOLA) tolera 48 kHz para guitarra (fundamental < 1,5 kHz); o `tuner` a taxa menor até ganha (menos amostras por janela).
- Reverb: não existe plugin ainda; a mesma lógica da IR de sala (H).

## 4. Como caberia no padrão LOPS

Hoje: ABI v1, plugin mono, **mesma taxa na entrada e na saída**, `create(host, sample_rate, max_block)`, latência **estática** no
descritor (`PluginDesc.latency`, lops/src/lib.rs:126), blocos de 1 a 256 amostras.
Opções (H):
1. **Plugin-envelope** (o `resamp` é a prova de conceito): um plugin que reamostra por dentro e chama o efeito. Cabe na ABI v1 sem mudar nada, mas o efeito interno não é outro plugin LOPS (o host só instancia plugins do pacote): teria de embutir o efeito.
2. **Taxa por cadeia no `rig.txt`** (ABI v1 intacta): uma instrução `rate 48000` por board; o host insere os reamostradores entre a interface e a cadeia e cria os plugins com `sample_rate` = 48000. O NAM e a IR continuam como estão. Sustenta: o host já passa `sample_rate` ao `create`. Refutaria: o custo do reamostrador no host quebra o orçamento (improvável pelo §2). É o caminho de menor mudança.
3. **ABI v2**: latência dinâmica (`get_latency`), porque a latência do envelope depende da configuração (2 razões x 2 qualidades = atrasos de 0,46 ou 1,44 ms) e hoje o descritor só guarda um número fixo; taxa de entrada/saída distintas no `create`.

## 5. Avaliação crítica da estratégia (pedido de 2026-12-06 08:00)

Enviada à gestora em 2026-12-06 (mensagem, não neste arquivo); pontos que viram teste estão em §6.

## 6. Pendências
- Medir o custo do reamostrador no Pi (uma sessão curta, `resamp` com `rig sim`), antes de qualquer rodada longa em 96/192 kHz.
- 8 instâncias de NAM Full em 3 núcleos com o áudio ligado (H-cpu, H-cache, H-sinc).
- Rodar `plugins_custo_bloco` no Pi (curva fixo + por amostra em 6/12/24/48); depois `plugins_custo_alt` e `carga_real` com `block=6` (§7).
- Plugins que dependem da taxa em amostras (tuner: janela de 4096 amostras; octave: janela de 40 ms) precisam de teste a 96/192 kHz antes de entrar na matriz de taxas.

## 7. Blocos alinhados ao USB (6/12/24/48 amostras a 48 kHz)

Dados novos: sessão `plugins_custo_bloco` (14 boards x blocos 6, 12, 24, 48 e 64, `rig sim block=N`, N = 3000 chamadas por board), **medida
no QEMU** (TCG, não vale em µs para o Pi: só a forma da curva), guardada em `out/qemu-plugins-custo-bloco/b<N>.txt`. A mesma sessão está pronta para o Pi
(`plugins_custo_bloco limite=900`, N = 20000, < 5 min). Dado do Pi já existente: com `rig sim block=32` os boards de 92/80/36 µs por 64 amostras
ficaram em ~80/59/23 µs por 64 amostras (`rigpkg::block_overhead`, `docs/RIG.md`); **o Pi nunca foi medido em 6, 12 ou 24**.
Mudança de código desta etapa: o plugin NAM passou a aceitar os blocos 6, 12 e 24 (`supports_block`); o IR continua só em 16..128 potência de 2.

### 7.1 Custo fixo por chamada x custo por amostra (QEMU; ajuste linear custo(B) = fixo + por_amostra x B sobre B = 6, 12, 24, 48, 64)

| Board | fixo (µs) | por amostra (µs) | custo(6) / custo(64) x 64/6 (> 1 = pior por amostra) |
|---|---|---|---|
| gate | 0,2 | 0,10 | 1,4 |
| 1 eq | 0,7 | 0,07 | 2,5 |
| delay padrão | 2,6 | 0,94 | 1,5 |
| mute / meter / metronome | 0,5 / 1,9 / 1,1 | 0,04 / 0,03 / 0,05 | 3,7 / 5,8 / 3,6 (valores de ~1 µs: ruído do QEMU) |
| tuner ligado | ~0 | 13,6 | 0,9 |
| NAM Full | 143 | 107,7 | **1,25** |
| NAM Lite | 41 | 26,3 | 1,26 |
| octave +12 st (média) | 7,6 | 1,15 | 1,6; **a rajada não escala** (ver abaixo) |

**H-fixo:** o custo fixo por chamada é pequeno: ~2 % de uma chamada de 64 amostras no NAM (143 de 7253 µs no QEMU) e ≤ 8 µs nos leves; então
**ir de 64 para 6 amostras custa até ~25 % a mais por amostra no NAM, não 10x** (a 6 amostras o fixo vale ~17 % da chamada).
Sustenta: o ajuste acima. Refutaria: no Pi o custo(6) do NAM Full > 1,5 x (6/64 x 68 µs) = 9,6 µs. Teste: `plugins_custo_bloco` no Pi.
Contra-evidência a respeitar: no Pi o bloco 32 saiu 15 % mais barato por amostra (cache), não mais caro; o QEMU pode superestimar o fixo.

### 7.2 Projeção para o Pi (âncora = custo medido no Pi a 64; forma = ajuste do QEMU; H, não medida)

Custo por chamada em µs; orçamento por chamada = B/48 ms; "ok" = cabe em 50 % do orçamento (limite do rigpkg).

| Plugin | B = 6 (125 µs; 50 % = 62,5) | B = 12 (250; 125) | B = 24 (500; 250) | B = 48 (1000; 500) |
|---|---|---|---|---|
| gate, eq, mute, meter, metronome | < 1: ok | < 1: ok | < 1: ok | ~1: ok |
| delay | 0,8: ok | 1,3: ok | 2,3: ok | 4,3: ok |
| tuner (ligado, pior bloco) | 6,0: ok | 12,0: ok | 24,1: ok | 48,2: ok |
| NAM Full | 7,6: ok | 13,9: ok | 26,4: ok | 51,3: ok |
| NAM Lite | 2,8: ok | 5,0: ok | 9,4: ok | 18,1: ok |
| IR de caixa (4 mil taps) | exige bloco potência de 2: ver §7.3 | idem | idem | idem |
| **octave (pior bloco: rajada de ~648 µs)** | **518 % do orçamento: NÃO** | **259 %: NÃO** | **130 %: NÃO** | **65 %: NÃO (50 % = 500 µs)** |

A rajada do octave (busca do SOLA) é de ~648 µs no Pi **em qualquer tamanho de bloco** (a QEMU mostra o mesmo pico de 2,7 a 4,9 ms em 6, 12, 24, 48 e 64;
só muda quantas chamadas a contêm: 13 em 3000 chamadas a 6, 94 a 64). **Conclusão (H-octave):** com blocos alinhados ao USB o octave original **não cabe
em nenhum tamanho**, inclusive a 48 (65 % do orçamento de 1000 µs). Fica obrigatório **espalhar a rajada** (`octavesp`: meta de pior bloco <= ~50 µs a 6 amostras
e <= 250 µs a 48, a decidir pelo dado do Pi na `plugins_custo_alt`) ou rodar o octave **fora do caminho de menor latência** (em outro núcleo, com bloco
interno maior e atraso declarado, §7.3). Isto **troca o parecer anterior** ("octave estável, medição ao lado sem prioridade"): a medida do octavesp passa a ter prioridade.
Refutaria: pior bloco do `octavesp` <= 50 % do orçamento em 6 amostras. Teste: `plugins_custo_alt` com `block=6` (hoje só roda a 64; pequena mudança no teste.sh).

### 7.3 O que cabe, o que exige espalhar e o que exige bloco interno maior

- **Cabem nativos em 6 a 48 amostras (a 50 %):** gate, eq, delay, mute, meter, metronome, tuner, NAM Full e Lite. Cadeia completa (gate + NAM + IR + eq + delay), com o IR
  escalado como o NAM (H): 9,9 µs a 6 amostras (7,9 % de 125 µs); 8 cadeias em 3 núcleos (3 no mais cheio) = **23,7 % nominal / 47,4 % no pior caso x2 a 6 amostras**, 20 a 21 % / ~40 % a 12 a 48 amostras.
  O pior caso a 6 amostras fica a 2,6 pontos do limite de 50 %: **sem folga para o octave nem para o custo de sincronização**.
- **O que a conta não inclui (H-sinc, o maior risco a 6 amostras):** a 6 amostras cada cadeia é chamada **8000 vezes por segundo**; trocas de contexto, a trava `PCM.lock`, a fila entre núcleos e a entrega ao núcleo 3
  por chamada não estão na tabela. Refutaria: `carga_real` com blocos de 6 (hoje 64) mostrando jitter/gap_audio iguais à referência. Teste: `carga_real` com `block=6` (pequena mudança).
- **Exigem espalhar:** octave (`octavesp`). O `tunerlite` (arquivado) não é mais necessário: o tuner custa ~6 µs a 6 amostras.
- **Exigem bloco interno maior (buffer próprio com atraso declarado):** o **IR** (os convolvers precisam de bloco potência de 2 >= 4: 6, 12, 24 e 48 não servem): o plugin acumularia internamente em blocos de 8 (6 amostras
  entrando, 8 saindo: atraso de até 8 amostras = 167 µs a 48 kHz; 12 -> 16, 24 -> 32, 48 -> 64: atraso entre 4 e 16 amostras), **declarado como latência do plugin**. É o caso concreto que pede o `get_latency` dinâmico da ABI v2.
  Alternativa: o convolver não uniforme (`LongConvolver`) com partição base de 2/4 amostras, sem atraso, a custo maior (H, a medir).
- **Resamp (multitaxa) a 192 kHz:** o bloco de 24 amostras da interface vira 6 a 48 kHz; o atraso do FIR (§2: 1,44 ms qualidade 1, 0,46 ms qualidade 0) é muito maior que o bloco (0,125 ms): a latência da reamostragem domina e **não se paga com o bloco pequeno**.

### 7.4 O que muda no `COST_LIMIT_US` do rigpkg (proposta; nada alterado)

Hoje `COST_LIMIT_US = BLOCK_BUDGET_US x 0,5 = 666,5 µs`, comparado ao custo somado dos plugins **por 64 amostras** (`board_cost_us_at` converte tudo para o equivalente de 64). Se o custo fosse linear em B, o limite
equivalente continuaria o mesmo (a razão custo/orçamento não depende de B). Não é linear em dois pontos:
1. **Custo fixo por chamada:** `block_overhead(B)` deve subir para B pequeno: hipótese de partida 1,3 (B = 6), 1,2 (12), 1,1 (24), 1,0 (48) (o QEMU sugere 1,25 para o NAM; o Pi a 32 deu 0,85, então só o dado de `plugins_custo_bloco` no Pi decide; conservador até lá).
2. **Plugins de rajada (octave) não escalam com B:** o `cost_us` deles é o pior bloco absoluto (648 µs) e deve ser comparado com **B/48 ms x 0,5 por chamada**, não escalado por B/64. Proposta: `KnownPlugin` ganha `burst: bool` (ou um `peak_us` separado do `cost_us` médio) e o limite
   por board vira `soma(cost_us escalado dos suaves) + soma(peak_us dos de rajada) <= 0,5 x B/48 ms`. Com isso o rigpkg recusa o octave original em qualquer bloco alinhado ao USB (a medida acima).

O `BLOCK_BUDGET_US` deixa de ser constante e passa a ser função do bloco do pacote (6/12/24/48); hoje o contrato do `rig.txt` só aceita 16/32/64/128, e a verificação `block ` precisa trocar pelos quatro valores novos.

### 7.5 ABI v2: `get_latency` e bloco declarado (proposta)

- **`get_latency(instance) -> u32`** (amostras na taxa do plugin): hoje a latência é um campo estático do descritor (`PluginDesc.latency`, lops/src/lib.rs:126); o IR com buffer interno, o `resamp` (2 razões x 2 qualidades) e o octave espalhado têm latência que depende do bloco e dos parâmetros. O host soma as latências ao informar a latência total e ao alinhar o `dry` do octave.
- **Blocos aceitos:** `supports_block` hoje devolve sim/não; a ABI v2 pode declarar uma lista (6, 12, 24, 48) ou "qualquer", para o host recusar na carga e não no meio do áudio. O NAM já aceita qualquer bloco (6, 12, 24 e 48 liberados nesta etapa); o IR declararia "potência de 2 >= 4" e usaria o buffer interno com latência declarada.
- Compatibilidade: a v1 continua válida (latência do descritor); o host trata `get_latency` ausente como o campo estático.
- **Implementado (2026-12-06, §9):** `lops` v2 (`get_latency`, `blocks`, v1 compatível), `Instance::latency`, `rigpkg::chain_latency` e a linha `INFO latencia` do `rig sim`; exemplos `resamp` (q0/q1/q2/bypass) e `irbuf` (IR com buffer interno).

### 7.6 Provas das sessões a block=6 no QEMU (2026-12-06; só o encanamento e a forma, o QEMU não representa o Pi)

- `carga_real_b6` (plano `carga_real_b6 limite=1800`, ~7 min no Pi): cadeia gate + NAM Full + eq + delay **sem IR** (o IR não aceita 6/12/24/48), `block=6`,
  N = 6.000.000 chamadas; no QEMU (curto) passou 11/11. Os números do QEMU (média ~770–1140 µs por chamada) não valem para o Pi (TCG ≈ 4–6× mais lento).
- `plugins_custo_alt_b6` (plano `plugins_custo_alt_b6 limite=300`): octave original × octavesp e tuner × tunerlite a `block=6`, N = 20.000 chamadas; passou no QEMU
  (N 2.000). No QEMU o pior bloco do octavesp ficou em 7–12% do pior do original (160–382 µs contra 2.335–3.190 µs); dividindo por ~5 (hipótese de fator TCG→Pi)
  dá ~30–76 µs, **na vizinhança da meta de ≤ ~50 µs**, mas o pior bloco do QEMU mistura a rajada com ruído do host (o tunerlite, de média 3,0 µs, mostrou pior 429 µs).
  **Decide o Pi**: se o pior bloco do octavesp a 6 amostras passar de ~50 µs, o passo seguinte é reduzir `spread_max`/o custo por candidato (hipótese H1: o
  pior bloco é a soma de `per` pontuações de candidatos num só bloco; refutaria: pior bloco que não cai ao reduzir `per`).

### 7.7 Medido no Pi (#0203, colheita 20261206-092333, bloco 64, N=20000; fonte: Lab, `docs/resultados_quantum.json`)

- Reamostrador FIR (média / pior, µs): 192k q1 7,7/10,1; 192k q0 2,9/4,1; 96k q1 8,0/9,2; 96k q0 3,0/4,1; bypass 0,3/1,2. A previsão do QEMU (63/1076 µs) estava ~8× alta, como esperado do TCG.
  Contra o limite pré-registrado de ~6 µs de média para 8 cadeias a 192 kHz: **q1 excede (7,7–8,0 µs), q0 atende (2,9–3,0 µs)**. O atraso (1,44/0,46 ms) segue do protótipo no PC, não medido no Pi.
  `KNOWN.resamp.cost_us` passou de 15,0 (provisório) para 8,0 (pior média medida).
- Octavesp (bloco 64): pior bloco 111,7 µs (8,4%) contra 648 µs do original; falta o dado a block=6 (`plugins_custo_alt_b6`).

## 8. Prioridades do usuário depois do #0203 (2026-12-06): latência do reamostrador, equivalência do octavesp e do tunerlite, reverb

Regra de leitura: dado medido é dado; interpretação é hipótese (H1/H2) com o que sustenta, o que refutaria e o teste que decide. Tudo aqui foi medido no PC
(`cargo test --release --target x86_64-pc-windows-msvc`, `python -I scripts/resamp_latencia.py`), salvo onde diz Pi. Nada disso mede o Pi.

### 8.1 Latência algorítmica do reamostrador (ida e volta) contra o critério < 499 µs

**Conclusão:** a latência do `resamp` do protótipo (FIR de fase linear) é 1437,5 µs na qualidade 1 (**não atende**) e 458,3 µs na qualidade 0 (**atende**, folga de 41 µs);
um FIR de **fase mínima** com os requisitos da q1 de áudio (passa até 20 kHz, rejeição ≥ 90 dB a partir de 28 kHz) dá **~99 µs** (5× menor que o critério) com **menos** taps que a q1 (129 contra 277).
Um IIR não foi projetado (H3).

Medido (taxa baixa 48 kHz fixa; "ida e volta" = decimador + interpolador, sem efeito no meio; a fase de alinhamento do decimador soma 0 a (m−1) amostras = até 15,6 µs a 192 kHz,
já contada no pico do impulso do plugin real: 276/138/88/44 amostras = N−1):

| Filtro (razão 4 = 192 kHz) | taps | ida e volta | atraso de grupo 0,1 / 1 / 5 / 10 / 15 / 18 kHz (µs) | ondulação 0,1–18 kHz | rejeição | atende < 499 µs? |
|---|---|---|---|---|---|---|
| q1 do plugin: linear, 90 dB, 20→24 kHz | 277 | 1437,5 µs (276 amostras) | 1437 em todas (fase linear) | 0,00 dB | 91,6 dB de 24 kHz em diante | não |
| q0 do plugin: linear, 60 dB, 16→24 kHz | 89 | 458,3 µs (88 amostras) | 458 em todas | 1,03 dB | 60,1 dB de 24 kHz em diante | **sim** (passa só até 16 kHz) |
| linear 60 dB, 20→28 kHz | 89 | 458,3 µs | 458 em todas | 0,01 dB | 59,4 dB de 28 kHz em diante | **sim** (passa até 20 kHz, só 60 dB) |
| linear 75 dB, 20→28 kHz | 115 | 593,8 µs | 594 em todas | 0,00 dB | 75,3 dB | não |
| linear 90 dB, 20→28 kHz | 139 | 718,7 µs | 719 em todas | 0,00 dB | 89,9 dB | não |
| **fase mínima 90 dB, 20→28 kHz** | **129** | **~99 µs** | 92 / 103 / 131 / 167 (variação de 78,7 µs entre 0,1 e 18 kHz) | 0,00 dB | 89,9 dB | **sim** |
| fase mínima 75 dB, 20→28 kHz | 105 | ~86 µs | variação 68,9 µs | 0,00 dB | 74,3 dB | **sim** |
| fase mínima 60 dB, 20→28 kHz | 80 | ~74 µs | variação 58,3 µs | 0,01 dB | 58,0 dB | **sim** |
| fase mínima da q1 (20→24 kHz, 90 dB) | 278 | ~124 µs | variação 157,5 µs | 0,00 dB | 91,6 dB | **sim** (mesmos taps da q1) |

A 96 kHz (razão 2) os atrasos em µs dos filtros lineares são os mesmos (mesma banda de transição em Hz, metade dos taps) e os de fase mínima ficam em ~55–105 µs
(`python -I scripts/resamp_latencia.py` imprime todas as linhas, inclusive o atraso de grupo por frequência). Custo já medido no Pi (#0203): q0 2,9 µs e q1 7,7 µs de média por 64 amostras.

- **H1 (sustenta o desenho de fase mínima):** o custo escala com os taps (MAC por amostra alta ≈ 2·taps/razão); a fase mínima 20→28 kHz de 90 dB tem 129 taps contra 277 da q1,
  então o custo deveria ficar perto de 7,7 × 129/277 ≈ **3,6 µs** de média por 64 amostras a 192 kHz (abaixo do limite de ~6 µs para 8 cadeias), com latência de ~99 µs.
  **Refutaria:** custo medido no Pi acima de 6 µs. **Teste:** implementar a qualidade 2 no `resamp` com coeficientes gerados por `scripts/resamp_latencia.py` (tabela fixa; o cepstro não vai para o `no_std`),
  `rig sim` no Pi (`resamp_pi`) e o teste de impulso do PC (esperado: pico em torno de 19 amostras a 192 kHz).
- **H2 (o preço é a fase):** o atraso de grupo da fase mínima varia 79 µs entre 0,1 e 18 kHz; a fase linear não varia. Numa cadeia de guitarra com NAM/IR (que já deformam a fase muito mais) isso deveria ser inaudível.
  **Refutaria:** um ouvinte distinguir, em ABX, a cadeia com fase mínima da com fase linear num trecho de guitarra limpa. **Teste:** ABX e, objetivo, comparar a resposta da cadeia completa com os dois reamostradores (módulo < 0,1 dB de diferença).
- **H3 (IIR, não coberto):** um IIR elíptico de 6.ª–8.ª ordem teria atraso de grupo de dezenas de µs na banda útil e poucos MAC por amostra, mas distorce mais a fase perto de 20 kHz; não foi projetado (sem `scipy` no ambiente).
  **Teste:** projetar com biblioteca elíptica e medir atraso de grupo e custo; só vale se o FIR de fase mínima passar de 6 µs no Pi.
- **No Pi:** a latência em amostras é determinística (o `process` é amostra a amostra, sem buffering além da fase do decimador) e o código é o mesmo, então o valor do PC deveria valer (hipótese); **não foi medido no Pi**
  (o `rig sim` não devolve o áudio). Teste que decide: sessão no Pi que alimenta um impulso e lê a saída (não existe hoje).

### 8.2 Equivalência sonora do octavesp contra o octave (`plugins/octavesp/tests/equivalencia.rs`)

Entradas (48 kHz, 4 s): seno de 220 Hz; corda sintética E2 (Karplus-Strong, semente fixa); acorde E2+B2; melodia A2–C3–E3. **Não há gravação de guitarra no repositório**: a equivalência com guitarra real é hipótese.
Parâmetros: dry mudo, wet 0 dB, blocos de 64. O erro de forma de onda NÃO é critério (o SOLA escolhe as emendas por correlação e o espalhado decide mais tarde: sinais equivalentes ao ouvido, com emendas diferentes).

| Entrada | shift (st) | distância espectral média (dB) | diferença de nível (dB) | diferença de afinação (cents, pico espectral) |
|---|---|---|---|---|
| seno 220 Hz | −24 / −12 | 0,00 / 0,00 | 0,00 | 0,00 |
| seno 220 Hz | −5 / +7 / +12 / +19 | 0,02 / 0,09 / 0,12 / 0,12 | 0,00 | −0,03 a +0,01 |
| corda E2 | −24 / −12 / −5 | 0,26 / 0,26 / 0,13 | 0,00 | +0,73 / +0,12 / −0,01 |
| corda E2 | +7 / +12 | 1,00 / 0,56 | 0,00 | −0,14 / −0,05 |
| corda E2 | +19 | 13,54 | −0,64 | −1899 (o pico caiu em outro harmônico) |
| acorde E2+B2 | −24 a +12 | 2,3 a 5,8 | −0,08 a +0,02 | +0,03 a +7,3 (em −5 e +7 st: ±4060, o pico dominante trocou de harmônico) |
| melodia A2–C3–E3 | −24 a +12 | 0,4 a 2,9 | −0,02 a +0,01 | −0,36 a +0,92 |

Latência de ataque (nota E2 a partir do silêncio; instante em que a saída passa de 10% do seu máximo): original 25,85 / 20,08 / 39,31 / 4,60 / 6,02 ms em −24 / −12 / −5 / +7 / +12 st; o espalhado dá **os mesmos valores (diferença 0,00 ms)**.
Já medidos antes (spread.rs, seno 220 Hz): afinação idêntica e SDR mediana igual ou até 5,2 dB melhor (−5 st: 62,7 → 67,9 dB).

- **Dado:** nas transposições de guitarra (−12, −5, +7, +12 st) o octavesp tem nível igual (|Δ| ≤ 0,02 dB) e a mesma latência de ataque; a afinação é igual (|Δ| ≤ 0,73 cents) nas entradas de um tom só; a distância espectral média vai de 0,1 a 5,8 dB
  (a maior no acorde). Em +19 st a diferença é grande (13,5 dB na corda): fora do uso previsto, não corrigido.
- **H1:** a distância de 2–6 dB no acorde e na melodia vem de bins com pouca energia (a −50 dB do pico) onde o ruído das emendas difere, não de mudança de timbre. **Refutaria:** a distância restrita aos 20 maiores picos continuar > 1 dB, ou um ouvinte distinguir os dois.
  **Teste:** repetir com guitarra gravada (a Quantum, via rig), restringir a métrica aos picos e fazer ABX.
- **H2:** a afinação medida por pico espectral some quando o harmônico dominante muda (acorde, +19 st): é limite da métrica, não do plugin. **Refutaria:** a fundamental por autocorrelação (YIN) diferir mais de 5 cents entre os plugins. **Teste:** YIN na corda e no acorde.

### 8.3 Equivalência funcional do tunerlite contra o tuner (`plugins/tunerlite/tests/comparacao.rs`)

| Medida | tuner (original) | tunerlite |
|---|---|---|
| varredura de afinação, A2 110 Hz de −50 a +50 cents (11 pontos): erro de leitura | ≤ 0,01 cents | ≤ 0,02 cents |
| varredura de afinação, E4 329,63 Hz de −50 a +50 cents (11 pontos) | ≤ 0,04 cents | ≤ 0,18 cents |
| 16 notas de 30,87 a 1500 Hz | ≤ 0,35 cents até 1100 Hz; 0,43–0,83 cents em 1318–1500 Hz | ≤ 1,36 cents até 1100 Hz; 2,98–3,08 cents em 1318–1500 Hz |
| 37 tons de 82 a 1000 Hz | — | erro máximo 1,66 cents; diferença máxima leve−original 1,41 cents (≤ 0,52 cents até 700 Hz) |
| menor frequência lida com erro < 5 cents | 24 Hz | 24 Hz |
| tempo de resposta até leitura dentro de 5 cents (consulta a cada 1,33 ms): início após silêncio a 110 Hz / 440 Hz; troca 110→196 Hz | 181,3 / 181,3 / 181,3 ms | **114,7 / 101,3 / 98,7 ms** |
| custo no Pi (#0203, bloco 64) | 55,6 µs média, 63,9 µs pior | 1,2 µs média, 22,4 µs pior |

**Dado:** o tunerlite lê a nota certa em toda a faixa testada, com erro ≤ 1,7 cents até 1000 Hz (≤ 3,1 cents até 1500 Hz) e responde mais rápido (≈ 100–115 ms contra 181 ms), a ~1/46 do custo médio.
- **H1:** o erro de até 3 cents acima de 1,3 kHz vem da resolução da janela curta e não afeta a guitarra (a nota mais aguda da guitarra padrão é ~1,3 kHz, traste 24 da corda mi aguda). **Refutaria:** erro > 1 cent em notas até 1 kHz com sinal real. **Teste:** guitarra real, ou corda sintética com inarmonicidade.

### 8.4 Viabilidade de duas reverberações de 2 s na carga multicadeia (P2)

**O que existe hoje:** não há plugin de reverb algorítmico. Existe a **IR no modo sala** (`com.leanos.ir`, `mode=1`): convolução com a resposta de uma sala (a IR vem do usuário, `/rig/ir/*.nbi`; nenhuma IR é distribuída), somada ao seco.
Medida no Pi (RIG.md §4): **sala de 2 s ≈ 9 µs por bloco de 64 amostras** (0,14 µs por amostra), 0,7% do orçamento de 1333 µs.
Em blocos 6/12/24/48 a IR passa pelo `Hib` do Player (commit 7148859 da branch `pacote-nam`: cabeça direta de 16 taps + cauda num `LongConvolver` de bloco 16 com FIFO, latência zero).
O `LongConvolver` espalha o acúmulo entre as chamadas e só tem um pico (uma FFT direta e uma inversa) na fronteira de cada período (64 e 256 amostras).

Estimativa por chamada (**hipótese H1**; base: 0,14 µs/amostra medido a bloco 64, fator 1,0–1,4 para o bloco 16 do convolver e os blocos pequenos; sem dado do Pi):

| Bloco | orçamento | 1 sala de 2 s (média) | 2 salas (média) | 2 salas no pior bloco (picos coincidindo, H2) | 2 salas / orçamento (média … pior) |
|---|---|---|---|---|---|
| 6 | 125 µs | 0,8–1,2 µs | 1,7–2,4 µs | 12–24 µs | 1,4–1,9% … 10–19% |
| 12 | 250 µs | 1,7–2,4 µs | 3,4–4,8 µs | 14–26 µs | 1,4–1,9% … 6–10% |
| 24 | 500 µs | 3,4–4,8 µs | 6,8–9,6 µs | 18–30 µs | 1,4–1,9% … 4–6% |
| 48 | 1000 µs | 6,7–9,6 µs | 13–19 µs | 24–38 µs | 1,3–1,9% … 2,4–3,8% |

O pior bloco supõe ~5–10 µs de pico por sala nas FFT da fronteira de período mais a média: é suposição, não medida. Para **8 cadeias com 2 salas cada** (16 salas) a média seria 16 × 0,8–1,2 µs = 13–19 µs por chamada a 6 amostras
(10–15% do orçamento somado, ~3–5% por núcleo nos 3 núcleos de DSP); com **barramento de reverb compartilhado** (as 8 cadeias somadas numa entrada e só 2 salas, equivalente se a IR é a mesma e a mistura é linear) fica em 1,7–2,4 µs: 8× menos.

- **H1:** a média das 2 salas fica abaixo de 2% do orçamento em qualquer bloco 6/12/24/48. **Refutaria:** média medida acima de 5% do orçamento a 6 amostras (fixo por chamada do `Hib` maior que o suposto).
  **Teste:** sessão `reverb_custo_bloco` (a criar quando o `Hib` entrar na branch dos plugins): `rig sim block=6/12/24/48` com um board "ir mode=1, sala de 2 s" e outro com duas, N = 20000; a IR sai de `models/ir/room.nbi` (fora do git).
- **H2:** o pior bloco (pico das FFT na fronteira de período) é o que limita a 6 amostras, e as duas salas picam juntas porque têm o mesmo bloco. **Refutaria:** pior bloco medido menos de 2 µs acima da média.
  **Teste:** o mesmo `rig sim`, olhando o pior bloco; se sustentar, deslocar a fase do contador de chamadas da 2.ª sala em meio período para os picos não coincidirem.
- **H3 (desenho mais barato, se a convolução não servir):** reverb algorítmico (FDN de 8 linhas com matriz de Hadamard e amortecimento por linha; RT60 de 2 s por ganho de realimentação; ~100 ms de memória por linha), sem IR, sem pico e sem material de terceiros:
  0,03–0,06 µs por amostra (≈ 60 flops por amostra), isto é, 0,2–0,4 µs por chamada a 6 amostras para 2 reverbs e ~3 µs a 48, **abaixo da convolução (0,14 µs por amostra)**, mas com timbre de sala sintética (não é a sala gravada).
  **Refutaria:** custo medido acima de 0,14 µs por amostra, ou um ouvinte rejeitar o timbre. **Teste:** plugin `reverb` no PC e `rig sim` no Pi com a mesma sessão `reverb_custo_bloco`.

### 8.5 Qualidade 2 do resamp implementada (FIR de fase mínima, 2026-12-06)

`quality=2` no `plugins/resamp` (tabela gerada por `scripts/resamp_gerar_q2.py`, 129 taps a 192 kHz e 64 a 96 kHz). Medido no PC com o plugin real (`cargo test --release --target x86_64-pc-windows-msvc`):
atraso de ida e volta a 192 kHz: **pico do impulso em 20 amostras = 104 µs**, centroide de energia 27,6 amostras = 144 µs, atraso de grupo em DC 88,5 µs (a 96 kHz: pico 83 µs, centroide 120 µs); todos **< 499 µs** (3,5× de folga no pior).
Passagem 100 Hz–19,5 kHz com ganho 1 ± 0,02, DC 0,5 → 0,5 ± 5e-4, rejeição 93–102 dB em 28/30/40 kHz, saída idêntica em qualquer tamanho de bloco, troca de qualidade em voo sem NaN.
No QEMU (só forma; TCG) a q2 custou 26,9 µs contra 57,6 µs da q1 (razão 0,47, a mesma de 129/277 = 0,466): sustenta H1 de §8.1 (custo ∝ taps), o valor no Pi vem da sessão `resamp_q2_pi` (plano `resamp_q2_pi limite=300`, < 1 min). A latência não é medida no Pi (o `rig sim` não devolve áudio).

### 8.6 Sessões entregues para o Pi (resamp_q2_pi e reverb_custo_bloco; provadas no QEMU em 2026-12-06)

- `resamp_q2_pi` (plano `resamp_q2_pi limite=300`, < 1 min no Pi): bypass, 192k q1, 192k q2, 96k q2, N = 20000. Critério pré-registrado: média da q2 a 192 kHz ≤ ~6 µs (H1: ~3,6 µs). Só custo: o `rig sim` não devolve áudio, então a latência fica no teste de impulso do PC (§8.5).
- `reverb_custo_bloco` (plano `reverb_custo_bloco limite=600`, < 3 min no Pi): 1, 2 ("barramento compartilhado") e 8 ("uma sala por cadeia") salas de 2 s (IR modo 1, `/rig/ir/room.nbi`, vem do usuário) a block = 6, 12, 24, 48 e 64, N = 20000.
  **Precisa do `Hib` do IR (commit 7148859 da branch `pacote-nam`)**: a branch `inscenity/plugins` não o tem, então a prova no QEMU rodou num worktree temporário desse commit (já removido) e o `ir.plg` do pacote tem de ser o da `pacote-nam`.
  Decisão que o resultado alimenta: barramento compartilhado (2 salas para as 8 cadeias) contra uma sala por cadeia (8 salas).
- QEMU (só a forma; TCG ≈ 4–6× mais lento que o Pi; N = 3000; média / p50 / pior em µs): 1 sala a 6 amostras 143,8 / 3,0 / 1464; 2 salas 464,9 / 8,4 / 2808; 8 salas 1716 / 22,7 / 11523.
  **Dado:** a 6 amostras a média é ~50× a mediana (143,8 contra 3,0 µs): quase todas as chamadas são baratas e o custo está concentrado em poucas. **H2 (sustentada pela forma, não confirmada):** são as FFT da fronteira de período do `LongConvolver`;
  **refutaria:** o Pi mostrar média ≈ mediana a 6 amostras. Os valores de pior bloco do QEMU incluem soluços do host de ~1 ms (o bypass também mostra), então não valem como estimativa do Pi.

## 9. ABI v2 implementada (2026-12-06)

Rascunho do §7.5 feito no `lops` (host e plugin), no `rigpkg`/`rig` e em dois plugins de exemplo; descrição binária em `docs/LOPS.md` (seção "ABI v2") e em `lops/include/lops.h`. **Não alterei `COST_LIMIT_US` nem o check do `rig.txt`** (decisão do usuário pendente).

- **Compatibilidade v1 (testada):** um módulo v1 montado à mão com `PluginTableV1`/`PluginDescV1` (80 e 88 bytes, sem `get_latency`/`blocks`) carrega, processa e tem `latency()` = campo do descritor (11); `abi` = 0 ou 3 continua recusada. O layout é fixado por teste (v1: 88/80 bytes; v2: 96/88, `n_blocks` em 84, `blocks` em 88, `get_latency` em 80).
- **Latência por instância:** `Instance::latency()`. `resamp`: 276/88/138/44 amostras (q1/q0 a 192/96 kHz, fase linear), **17 (192 kHz) e 7 (96 kHz) na q2**, 0 em bypass, acompanhando os parâmetros em tempo de execução.
  `irbuf` (exemplo, bloco fixo de 16 por dentro, `AdaptadorBloco<16>`): **16 amostras (333 µs a 48 kHz) nos blocos 6/12/24, 0 nos múltiplos de 16** (16/32/48/64/128), a saída confere com a convolução direta (erro < 2e-4) deslocada pela latência declarada, e na sala o seco é atrasado igual.
- **Lista de blocos:** o `irbuf` declara 6/12/16/24/32/48/64/128; 1/5/7/20/96/256 são recusados na criação (`BadBlock`).
- **O rig soma:** `rigpkg::chain_latency(&[(amostras, taxa)], taxa_do_board)`; teste com uma cadeia mista: resamp q2 a 192 kHz (17 amostras = 88,5 µs) + `irbuf` bloco 6 (16 = 333,3 µs) + gate (0) + plugin v1 (11 = 229,2 µs) = **651,0 µs** (32 amostras a 48 kHz).
  No `rig sim` cada board imprime `INFO latencia <board>: declarada N amostras na taxa do plugin (... us se essa taxa for 48000 Hz; o resamp conta em amostras da taxa alta)` (confirmado no QEMU com o `resamp_q2_pi`: 0/276/17/7 amostras).
- **Pendente (decisão do usuário):** mudar o `COST_LIMIT_US` e o check do `rig.txt` para 6/12/24/48; o Player já usa o `Hib` (latência zero) no IR, o `irbuf` é só o exemplo da ABI com latência declarada.
- Cuidado achado nos testes: `Module::from_table(&lops::table::<P>())` com a tabela **temporária** deixa o `Module` com ponteiro solto (basta para ler o descritor, não para `Instance::latency`/`process`); use `static T: PluginTable = lops::table::<P>();`.

## 10. Transporte x processamento: os quatro cenários A–D (proposta do usuário, 2026-12-07 07:40)

Ideia do usuário: **desacoplar a taxa do transporte (USB) da taxa do processamento**. O transporte a 192 kHz encurta o caminho USB/xHCI; o DSP continua
a 48 kHz (a taxa dos modelos NAM e das IRs gravadas). O sinal é reamostrado em tempo real nos dois sentidos, sem acumular vários
microquadros para converter. Pacotes: o **custo** (`multitaxa sim`, só `rig sim`, ~5 min) vai no pacote logo depois do `escala` (plano `multitaxa_sim`). O **round trip** (`multitaxa real`, plano `multitaxa`, ~105 min, limite 25200 s) vai no pacote seguinte.

Cenários, **todos com o mesmo arquivo de IR gravado a 48 kHz** (o do cartão: `/mesa412.nbi`, senão `/rig/ir/cab.nbi`):

| Cenário | USB | Plugins | IR | `rig.txt` | NAM |
|---|---|---|---|---|---|
| A (referência) | 48 kHz | 48 kHz | 48 kHz, sem reamostrar | `taxa_dsp fluxo` | sim |
| B | 96 kHz | 96 kHz | reamostrada no carregamento | `taxa_dsp fluxo` | N/A (o NAM só roda a 48 kHz) |
| C | 192 kHz | 192 kHz | reamostrada no carregamento | `taxa_dsp fluxo` | N/A |
| D (multitaxa) | 192 kHz | **48 kHz** | 48 kHz, sem reamostrar; o **host** desce e sobe o sinal (q2, fase mínima) | `taxa_dsp 48000 q2` | sim |

### 10.1 O que mudou no código (commit desta etapa)

- **`rig.txt`: instrução nova `taxa_dsp fluxo | 48000 [q0|q1|q2]`** (rigpkg `TaxaDsp`).
  - Sem ela (legado), os plugins são criados a 48 kHz e processam as amostras do fluxo como vierem (só correto a 48 kHz). É como sempre foi: os pacotes antigos não mudam.
  - `fluxo`: os plugins, o gate e o eq são criados na taxa do fluxo (`hz()`).
  - `48000`: com o fluxo a 96/192 kHz, o host põe `nam::multitaxa::Multitaxa` em volta do board.
- **`nam::multitaxa::Multitaxa`** (reamostrador do host, em blocos):
  - Usa os mesmos filtros do plugin `resamp` (q0/q1 de fase linear; q2 de fase mínima; a tabela `nam/src/minfase.rs` é cópia exata da do plugin, e um teste confere).
  - `desce` decima o bloco do fluxo. A cadeia inteira roda nas amostras de 48 kHz (bloco 24 a 192 kHz = 6 amostras). `sobe` devolve exatamente as `n` amostras do fluxo.
  - A amostra baixa calculada no instante *s* já sai no instante *s*, como no `resamp` amostra a amostra. **Não há buffer além do atraso do FIR e da fase de alinhamento (0 a 3 amostras a 192 kHz, 0 a 15,6 µs).**
  - Saída idêntica bit a bit com blocos de 1, 24, 48 e variáveis (S2): teste `bloco_nao_muda_a_saida`.
  - A latência declarada do board passa a ser contada em amostras do fluxo: plugins × razão + reamostrador (q2 a 192 kHz: 17 amostras = 88,5 µs).
- **Plugin `ir`:** uma IR de 48 kHz num host de 96/192 kHz é **reamostrada no carregamento** (`nam::multitaxa::sobe_ir`).
  - Interpolador de fase linear **centrado** (atraso zero), Kaiser 100 dB, passa até 20 kHz, rejeita as imagens a partir de 28 kHz, saída × 1/razão.
  - Teste `ir_de_48k_reamostrada_no_carregamento`: igual à convolução direta com a IR reamostrada; 44,1 kHz continua recusada.
- **`rig sim ... hz=96000|192000`**: mede o custo na taxa do fluxo pedida sem tocar no aparelho. O orçamento passa a ser bloco/taxa: 24 amostras a 192 kHz = 125 µs.
  Cada board ganha a linha `INFO dsp <board>` (como roda) e a latência em amostras do fluxo.

### 10.2 Medido no PC (o código é o mesmo do Pi; `cargo test --release --target x86_64-pc-windows-msvc --test multitaxa -- --nocapture` em `nam/`)

Atraso de ida e volta do reamostrador sozinho, 192 kHz (pico do impulso / atraso de grupo):

| Qualidade | taps | pico | atraso de grupo a 0,1 / 1 / 5 / 10 / 18 kHz | magnitude a 18 / 20 kHz | imagens > 24 kHz (impulso unitário) |
|---|---|---|---|---|---|
| q2 (fase mínima) | 129 | 20 amostras = 104,2 µs | 88,3 / 88,4 / 91,6 / 103,3 / 167,0 µs | 0,000 / 0,000 dB | −27,1 dB |
| q0 (linear, 60 dB) | 89 | 88 = 458,3 µs | 458,3 em todas | −2,04 / −12,05 dB | −76,5 dB |
| q1 (linear, 90 dB) | 277 | 276 = 1437,5 µs | 1437,5 em todas | 0,000 / 0,000 dB | −111,3 dB |

A 96 kHz, q2: pico de 8 amostras = 83,3 µs; declarada 7 amostras = 72,9 µs.
As "imagens" do impulso unitário medem o filtro sozinho com entrada plana até 24 kHz. Com as IRs de caixa, que têm pouca energia acima de 20 kHz, a mesma medida dá −66 a −87 dB (abaixo).

Fidelidade contra a IR original de 48 kHz, por IR (sintética de 2048 taps com passa-baixas de 4 polos em 5 kHz; `mesa412.nbi` de 1115 taps; `cab.nbi` de 3960 taps; as duas últimas são locais, fora do git):

| Cenário | Medida | sintética | mesa412 | cab |
|---|---|---|---|---|
| A | (é a referência: `Hib` = convolução direta, `plugins/ir/tests/bitexact.rs`) | 0 | 0 | 0 |
| B 96 kHz | erro complexo 20 Hz–20 kHz (magnitude e fase) | −45,4 dB | −46,7 dB | −54,4 dB |
| B 96 kHz | magnitude por 1/3 de oitava, maior erro até 16 kHz | 0,042 dB | 2,07 dB (em bandas a −45 dB do pico, ver H-mt4) | 0,197 dB |
| C 192 kHz | erro complexo 20 Hz–20 kHz | −42,0 dB | −42,5 dB | −51,3 dB |
| C 192 kHz | magnitude por 1/3 de oitava, maior erro até 16 kHz | 0,066 dB | 3,24 dB (idem) | 0,283 dB |
| B/C | imagens acima de 24 kHz | −51,0 / −53,0 dB | −51,2 / −51,3 dB | −56,8 / −59,3 dB |
| D q2 | magnitude por 1/3 de oitava, maior erro até 16 / 20 kHz | 0,000 / 0,000 dB | 0,000 / 0,000 dB | 0,000 / 0,000 dB |
| D q2 | imagens acima de 24 kHz | −66,1 dB | −87,3 dB | −68,6 dB |
| D q2 | atraso | = o do reamostrador (tabela acima): 88–167 µs, depende da frequência | | |

### 10.3 Hipóteses pré-registradas (dado medido é dado; o resto é H)

- **H-mt0 (modelo aditivo do usuário; hipótese, NÃO medida):**
  - O modelo: ~100 µs de custo de reamostragem em cada sentido; round trip de 2000 µs a 48 kHz nativo contra 1601 µs a 192 kHz em multitaxa; ganho potencial de 399 µs.
  - Já medido:
    - cadeia vazia D0b6 a 48 kHz: p50 1750 µs (#0213, S1, carga 0);
    - cadeia vazia a 192 kHz: p50 entre 1250 e 1500 µs (`TAXAS_CONSOLIDADO`, varredura do atraso sintético de 0 a 120 µs);
    - reamostrador q2 no PC: ida e volta de 88–104 µs em 0,1–1 kHz (não são 2 × 100 µs);
    - custo do `resamp` q2 no Pi: média 3,9 µs por bloco de 64 a 192 kHz.
  - **Sustenta:** FDI (D, 192 kHz) com round trip p50 menor que FAI (A, 48 kHz) no mesmo número de microquadros (FDIb24 contra FAIb6), carga 0, S1, nas 3 rodadas.
  - **Refutaria:** FDIb24 ≥ FAIb6.
  - **Teste:** esta sessão (degraus FAI/FAN/FA8 a 48 kHz contra FDI/FDN/FD8 a 192 kHz).
- **H-mt1 (o atraso da reamostragem no Pi é o do PC):** FDRb24 − D0b24 (192 kHz, mesma rodada) p50 entre ~90 e ~125 µs (88 µs de atraso de grupo em DC, 104 µs de pico, mais a fase de 0 a 15,6 µs e o eq de 0 dB).
  **Refutaria:** diferença fora de 50–250 µs. **Teste:** esta sessão. A latência do reamostrador nunca foi medida no Pi (só no PC).
- **H-mt2 (custo: o D custa o mesmo que o A mais o reamostrador):** por microquadro, o D roda a mesma cadeia em 6 amostras de 48 kHz (igual ao A em bloco 6) mais o reamostrador.
  Estimativa: 3,9 µs × 24/64 ≈ 1,5 µs. Logo, custo p50 de d_ir/d_namir/d_oito em bloco 24 a 192 kHz ≈ a_ir/a_namir/a_oito em bloco 6 + 1 a 3 µs.
  O C custa mais que o A: a IR a 192 kHz tem 4× os taps e roda 4× mais amostras.
  **Refutaria:** D − A > 10 µs no p50, ou mais violações do prazo de 125 µs no D que no A.
  **Teste:** `rig sim` desta sessão (N 20000; p50/p99/p99,9/pior e blocos acima de 100 % do prazo).
- **H-mt3 (não há bufferização adicional no D):** por construção, o bloco do fluxo entra e sai no mesmo ciclo. A única espera é a fase do decimador: 0 a 3 amostras a 192 kHz.
  **Sustenta:** `bloco_nao_muda_a_saida` (PC).
  **Refutaria:** no Pi, FDRb24 − D0b24 > FDRb48 − D0b48 + 125 µs (um bloco a mais de espera).
  **Teste:** esta sessão (blocos 24 e 48).
- **H-mt4 (fidelidade de B/C):** o erro de −42 a −54 dB vem só de cortar o pré-eco do interpolador antes do 1.º tap (o preço do atraso zero).
  **Sustenta (PC):** com 1 ms de zeros na frente da IR, o mesmo interpolador dá −114 a −126 dB nas três IRs.
  O preço de não cortar seria um atraso de meia janela: ~406 µs a 96 e a 192 kHz. Os 2–3 dB por terço de oitava da `mesa412` estão em bandas de 8 a 13 kHz que ficam 40–45 dB abaixo das principais. Hipótese: inaudível.
  **Refutaria:** ABX distinguir B/C de A com guitarra.
  **Teste:** ABX (fora desta sessão; a sessão mede custo e latência).
- **H-mt5 (fidelidade do D):** a magnitude é a da IR (erro 0,000 dB até 20 kHz). O que muda é a fase: o atraso cresce de 88 µs (graves) a 167 µs (18 kHz).
  **Refutaria:** ABX distinguir D de A.
  **Teste:** ABX.

### 10.4 Sessão `multitaxa` (sdcard/files/testes/multitaxa; prova no QEMU: `scripts\qemu-multitaxa-test.ps1`)

Ordem pedida pelo usuário: reamostrador sozinho → + IR → + NAM → oito cadeias completas.
Pacotes em `/testes/nam/<f..>` (modelo e IR copiados de `/rig`, que fica fora do git e só no cartão local):

- A: `fai` (IR), `fan` (NAM Full + IR), `fa8` (8 cadeias).
- B: `fbi` (IR).
- C: `fci` (IR).
- D:
  - `fdr`: o reamostrador sozinho, com um eq de 0 dB porque o rig não aceita board vazio;
  - `fdi`: IR;
  - `fdn`: NAM + IR;
  - `fd8`: 8 cadeias com um único reamostrador.

1. **Custo** (`rig sim`, N 20000; ~5 min):
   - em 1 e 2 microquadros de cada taxa: A blocos 6/12 a 48 kHz, B 12/24 a 96 kHz, C e D 24/48 a 192 kHz;
   - por board: média, p50, p99, p99,9, pior, % do prazo e blocos acima de 50 % e de 100 % do prazo (a 1 microquadro, prazo de 125 µs);
   - mais a latência declarada e a linha `dsp`.
2. **Round trip** (`autoconf degraus`, 3 rodadas, S1/S2 pareados, cargas 0 e 62,5 µs/mf, toda chamada assentada; ~100 min):
   - 48 kHz: D0/FAI/FAN/FA8 × blocos 6, 12;
   - `rig taxa` 96 kHz: D0/FBI × 12, 24;
   - `rig taxa` 192 kHz: D0/FCI/FDR/FDI/FDN/FD8 × 24, 48;
   - `rig taxa` 48 kHz de volta.
   - O degrau − D0 da mesma rodada dá o custo de latência de cada etapa. FDR − D0 dá o atraso do reamostrador no Pi (H-mt1).
3. **Fidelidade:** no PC (§10.2). A sessão não devolve áudio.

## 11. Validação da arquitetura multitaxa (diretriz do usuário, gestora 2026-12-07 10:48)

**Latency First, pacotes incrementais.**
- **Cenários:**
  - A 48/48; B 96/96; C 192/192.
  - D: transporte 192 kHz, DSP 48 kHz (4:1 e 1:4).
  - **E: transporte 96 kHz, DSP 48 kHz (2:1 e 1:2)**. O E usa os MESMOS pacotes do D (`taxa_dsp 48000 q2`), com a taxa da USB em 96 kHz: o host deduz m = 2.
- **Blocos** alinhados ao microquadro (6/12/24 amostras); o DSP interno recebe nominalmente 6 amostras por microquadro.
- **Referências do usuário** (experimentais, não critérios):
  - RTL p99 nativo 48/96/192 kHz = 2000/1875/1501 µs;
  - projeção aditiva D = 1590 a 1605 µs. É PROJEÇÃO: o USB pode quantizar em microquadros.
- **Atraso algorítmico não é custo computacional.** Os dois são medidos separadamente.

### 11.1 Medido no PC: atraso REAL do reamostrador por impulso (`nam/tests/multitaxa_atraso.rs`; o código é o do Pi)

`cargo test --release --target x86_64-pc-windows-msvc --test multitaxa_atraso -- --nocapture` em `nam/`. Impulso único, blocos de 1 microquadro.
Pico = posição do maior |y|; início = 1ª amostra acima de −60 dB do pico; atraso de grupo = −dφ/dω.

| Reamostrador | Declarado ida e volta | Pico | Início | Atraso de grupo 0,1/1/5/10/15/18 kHz (amostras altas) |
|---|---|---|---|---|
| q2, 192 kHz (m=4, 129 taps) | 17 = 88,54 µs | 20 = 104,17 µs | 6 = 31,25 µs | 16,9/17,0/17,6/19,8/25,2/32,1 |
| q2, 96 kHz (m=2, 64 taps) | 7 = 72,92 µs | 8 = 83,33 µs | 2 = 20,83 µs | 6,7/6,7/7,0/8,1/10,7/14,2 |
| q0, 192 kHz (89 taps) | 88 = 458,33 µs | 88 | 35 | 88,0 em todas (fase linear) |
| q0, 96 kHz (45 taps) | 44 = 458,33 µs | 44 | 18 | 44,0 em todas |
| q1, 192 kHz (277 taps) | 276 = 1437,50 µs | 276 | 158 | 276,0 em todas |
| q1, 96 kHz (139 taps) | 138 = 1437,50 µs | 138 | 79 | 138,0 em todas |

- **Fase de entrada:** a ida e volta deu a MESMA resposta nas m fases (0 a m−1), com igualdade na impressão de 0,01 amostra. O "+ fase 0 a m−1" declarado não apareceu na resposta ao impulso.
- **Só o desce** (q2): pico 11 amostras altas depois do impulso a 192 kHz (57,29 µs); 5 a 96 kHz (52,08 µs).
- **Só o sobe** (q2): pico 10 amostras altas depois do instante da amostra baixa a 192 kHz (52,08 µs); 4 a 96 kHz (41,67 µs).
- **Contagens variáveis do transporte:**
  - Microquadros de 22 a 26 amostras a 192 kHz, e de 10 a 14 a 96 kHz, deram saída **idêntica bit a bit** à de blocos fixos de 24/12.
  - Cada bloco devolve as suas amostras baixas na hora (5/6/7 por bloco). O total de amostras baixas é exatamente o total de altas / m: nenhuma fica esperando o microquadro seguinte.
  - Com bloco fixo, sempre 6 por microquadro.
- **Pico no mesmo microquadro?** Com impulso em cada posição do microquadro:
  - a 192 kHz q2, o pico sai no mesmo microquadro em 4 de 24 posições e no seguinte em 20;
  - a 96 kHz, em 4 de 12 e no seguinte em 8.
  - Isso é o atraso algorítmico (17/7 amostras), não fila: não há buffer entre blocos. Se isso custa um microquadro inteiro no RTL é o que o round trip no Pi decide.

### 11.2 Hipóteses HM1–HM9 (pré-registradas antes da execução no Pi; dado medido é dado)

- **HM1 — o multitaxa reduz o RTL contra o 48 nativo.**
  - **Sustenta:** p50 E p99 do RTL de D menores que os do A na mesma abertura/boot, em ≥ 3 aberturas e 2 boots, sem perdas.
  - **Refutaria:** p99 de D ≥ p99 de A.
  - **Inconclusivo:** diferença menor que a variação entre aberturas.
- **HM2 — atraso real compatível com o declarado.**
  - **Sustenta (PC):** atraso de grupo a 1 kHz dentro de declarado + fase ± 1 amostra. Medido: 16,97 contra 17 (q2, 192 kHz); 6,70 contra 7 (96 kHz). O teste falha se sair disso.
  - **No Pi:** RTL(D) − RTL(C) entre 17 e 17 + 24 amostras de 192 kHz (88 a 213 µs).
  - **Refutaria:** acima de 213 µs.
- **HM3 — reamostra sem acumular vários microquadros.**
  - **Sustenta:** a saída é idêntica com contagens variáveis e não há amostra baixa pendente entre blocos (medido no PC: igual bit a bit).
  - **No Pi:** RTL(D) − RTL(C) < 1 microquadro (125 µs) + 17 amostras.
  - **Refutaria:** um degrau de ≥ 1 microquadro extra.
- **HM4 — preserva a qualidade do 48 nativo** dentro de tolerâncias fixadas antes:
  - resposta de 20 Hz a 20 kHz dentro de ±0,1 dB;
  - imagens e aliasing abaixo de −60 dB na banda audível;
  - erro complexo da cadeia A × D abaixo de −40 dB depois de alinhar atraso e ganho (§10.2 deu −42 a −54 dB com a IR; Pacote 3).
- **HM5 — q2 é a melhor relação qualidade/custo/latência.**
  - **Sustenta:** q2 dentro das tolerâncias de HM4 com o menor atraso. q0 tem −12 dB a 20 kHz (fora); q1 tem 1437 µs.
  - **Refutaria:** q2 fora de HM4 numa medida em que q0/q1 ficam dentro.
- **HM6 — preserva ~a capacidade computacional do 48 nativo.**
  - **Sustenta:** custo médio e p99,9 de D8 dentro de +10 % de A8 no `rig sim` (8 cadeias); a referência do usuário é 117,3 contra 120,5 µs.
  - **Refutaria:** > +25 %.
- **HM7 — a IR na taxa original é mais eficiente que reamostrar a IR para 192.**
  - **Sustenta:** custo de D_ir < custo de C_ir com a mesma IR (rig sim).
  - **Refutaria:** o contrário.
- **HM8 — transporte a 96 com DSP a 48 pode ser compromisso superior em certas cadeias.**
  - **Sustenta:** E com RTL p99 ≤ D e menor custo/maior folga numa cadeia.
  - **Refutaria:** E pior que D em RTL e em custo em todas as cadeias.
- **HM9 — reduz a latência sem mudar a granularidade dos plugins.**
  - **Sustenta:** os plugins recebem 6 amostras por microquadro em D e E (como no A b6); a linha `INFO dsp` dá "bloco de até 6/7".
  - **Refutaria:** um plugin recebendo outro tamanho nominal.

**Adoção operacional** só com tudo isto, e nunca só pela média:
- RTL menor que o nativo equivalente;
- qualidade dentro de HM4;
- sem perdas;
- margem de CPU;
- estabilidade prolongada;
- reprodutível entre aberturas e boots;
- sem bufferização extra.

Os picos de ~46 ms são uma investigação à parte (sessão `longos`, BLOCOS_OITO). Não se atribuem ao multitaxa sem evidência, e o buffer não sobe sem achar a origem.
