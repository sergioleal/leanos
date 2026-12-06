# Processamento multitaxa e 8 cadeias: estudo (hipóteses, não decisão)

Origem: pedido da gestora (2026-12-06), a partir da observação do usuário de que o octave (pior bloco 648 µs = 48,6 % do orçamento de
1333 µs) mostra que **capacidade de processamento pode disputar prioridade com a latência**. Meta em estudo: **8 cadeias completas
(NAM + IR + efeitos) simultâneas**, possivelmente com os efeitos numa taxa diferente da interface.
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
- Plugins que dependem da taxa em amostras (tuner: janela de 4096 amostras; octave: janela de 40 ms) precisam de teste a 96/192 kHz antes de entrar na matriz de taxas.
