# Teste do IR com formatos variados (int16/int24/f32, 44,1–96 kHz, mono/estéreo)

Pedido do usuário (gestora, 2026-12-06 09:56): "pro testes de ir temos sample de int24 a f32 e de 44,1k até 96k".
Nenhuma IR vai para o repositório: as listas usam só caminhos locais (`out\ir_matriz.md`, `out\ir_index.json`, fora do git)
e os `.nbi` ficam em `models\ir\` (fora do git) e no cartão local.

## 1. Onde o conversor mora

- `scripts/ir2nbi.py` (já no repo, só numpy). Ele já:
  - lê PCM de 8/16/24/32 bits e float de 32/64 bits, inclusive `WAVE_FORMAT_EXTENSIBLE`;
  - junta os canais pela média;
  - reamostra para `--rate` com sinc de Hann e tira a cauda abaixo de −80 dB;
  - grava `NAMI v1` (f32 a 48 kHz).
- Novo: `scripts/ir_formatos_teste.py`, a conferência no PC. Lê o WAV de dentro do zip, sem extrair para o repo.
  - Converte com o próprio `ir2nbi` e mede a resposta convertida contra a original.
  - Grava o relatório em `out\ir_formatos\` (fora do git).

## 2. Conferência no PC (por IR)

Comparação feita na taxa original. A IR de 48 kHz é reamostrada de volta, e a referência é a original sem reamostrar.

| Medida | Como | Critério provisório |
|---|---|---|
| erro de magnitude | \|H_conv\| − \|H_orig\| em dB, 20 Hz até 0,9 × min(Nyquist) | pior ≤ 0,1 dB até 18 kHz |
| atraso de grupo | diferença média ponderada pela energia, 100 Hz–10 kHz | ≤ 1 amostra a 48 kHz (20,8 µs) |
| 1º pico | posição do pico absoluto em ms | diferença ≤ 1 amostra a 48 kHz |
| ganho | energia total (dB) e ganho a 1 kHz | ≤ 0,05 dB (sem `--peak`) |
| formato | int16/int24/f32 lidos igual a um f64 de referência | int16 ≤ −90 dBFS, int24 ≤ −140 dBFS de erro |

- **Estéreo:** o plugin `ir` é mono (uma convolução por instância). O padrão do conversor é a média L/R.
  - O relatório mede a diferença L−R. Se passar de −20 dB da energia total, marca "estéreo de verdade".
  - Nesse caso o plugin aceitaria duas vias (`--canal L|R` e duas instâncias). É a hipótese H-st, e só é implementada se
    algum representante cair nisso.
- **Consistência entre taxas (validação mais forte):** a biblioteca tem a MESMA IR em várias taxas.
  - Marshall 1960A R121 ConeEdge 6in: 48 / 88,2 / 96 kHz.
  - Gods Cab C02 stereo pres 1: 48 / 96 kHz.
  - Converter 88,2 e 96 → 48 e comparar com a versão nativa de 48 kHz testa a reamostragem contra uma referência real.
    Esse critério é só informativo: as gravações podem diferir.
- **Autoteste sintético** (sem a biblioteca, roda em qualquer máquina): impulso filtrado gerado em
  int16/int24/f32 × 44,1/48/88,2/96 × mono/estéreo, com os mesmos critérios. Entra em `ir2nbi.py --selftest`.

## 3. No Pi (pacote seguinte ao #0207)

- **Só taxas não fracionárias no Pi (usuário, 2026-12-06 15:52: "pare de testar fracionado como 44,1 kHz").** Ficam as 8 células
  de 48/96 kHz (f07–f11, f15–f17, numeração da matriz mantida). As de 44,1/88,2 kHz saem do Pi (#0211 em diante) e seguem só na
  conferência do PC; o `ir2nbi` continua convertendo qualquer taxa. Testes no Pi: só 48, 96 e 192 kHz (usuário 15:54).
  O #0212 leva 9 células: f07–f11, f15–f17 e f18 (192 kHz).
- **192 kHz: célula f18 (usuário, 15:58),** que revoga o "sem célula a 192 kHz" das 15:55: o usuário trouxe uma IR nativa de 192 kHz.
  - Origem: Freesound, licença desconhecida, só local. Nenhum WAV nem `.nbi` vai para repo, site ou pacote publicado.
  - Original: WAV PCM i16 estéreo, 192000 Hz, 1.442.121 quadros (7511 ms).
  - Conversão pelo `ir2nbi` (média L/R, cauda < −80 dB cortada, sem o limite de 2 s; `player-tmp/f18.py`): 339.222 amostras a
    48 kHz = **7067,1 ms**, `.nbi` de 1.356.904 B. É a IR mais longa da matriz.
  - Energia acumulada: 99 % até 1694 ms, 99,9 % até 3085 ms, 99,99 % até 4405 ms. Último ponto acima de −40 dB do pico em 3743 ms;
    acima de −60 dB em 5806 ms.
  - Medidas no PC: ganho a 1 kHz −12,04 dB (esperado 20·log10(48k/192k) = −12,04 dB, resíduo −0,002 dB); pior erro na faixa −20 dB
    com resíduo de 0,013 dB; atraso de grupo −0,06 amostra a 48 kHz; 1º pico em 45,12 ms (deslocado +0,25 amostra); L−R −4,6 dB
    (estéreo de verdade, entra como média). Veredito: ok.
  - No Pi: só no `rig sim` em bloco 6, como a f17 (1 s). Pelo comprimento, fica fora dos degraus (H-len). Se o custo passar do bloco
    (125 µs a 48 kHz, bloco 6), isso entra como medido.
  - **H-balão (não é uma IR medida por varredura):**
    - sustenta: é o estouro de um balão num túnel de aço de 300 m (nome do arquivo), com 45 ms de silêncio antes do 1º pico;
    - refutaria: espectro plano na faixa útil, como o de uma deconvolução de varredura;
    - teste: comparar o espectro da f18 com o das IRs de caixa medidas por varredura. Só informativo: não muda o teste de custo.
- **Lacunas de 192 kHz, a cargo do usuário (16:05: "o que nao der pra fazer com o do balao deixa pra la, depois produzo um"):**
  a f18 (balão) é a única IR de 192 kHz, sem outra fonte, síntese nem reamostragem. Ficam sem cobertura:
  - IR de caixa (cabinet) a 192 kHz: a f18 é um túnel, com 7 s de reverberação, e não uma caixa de 20–200 ms;
  - formatos i24, f32 e mono a 192 kHz (a f18 é i16 estéreo);
  - comprimento curto a 192 kHz: o custo da f18 mede só o extremo longo (H-len).
- O rig continua operando a 48 kHz, com a IR convertida para 48 kHz.
- Sessão `ir_formatos`: degrau D2c com 1 IR de cada célula de 48/96 kHz coberta da matriz (8 células; até o #0210 eram 17 de 24).
  - Mesmo laço do autoconf `degraus`: S1/S2 pareados, cargas 0 e 62,5 µs/mf, 48 kHz.
  - Fonte = um pacote por IR (`ir=ir/<célula>.nbi`).
  - Mede o custo (P99,9 e máx. por chamada de 15 s) e a integridade. O custo depende do comprimento da IR, não do formato
    de origem: depois de convertidas, todas viram f32 a 48 kHz.
  - A cobertura do formato vale no PC; no Pi vale o comprimento (23 ms a 1 s).
- Os `.nbi` são gerados no PC por `ir_formatos_teste.py --nbi models\ir\fmt\` e copiados pelo `sdcard\files` local
  (fora do git). Nunca vão em pacote do Worker.
- **H-len (o custo do IR cresce com o comprimento, não com o formato):**
  - sustenta: depois do `ir2nbi`, toda IR é f32 a 48 kHz;
  - refutaria: duas IRs de mesmo comprimento e formatos de origem diferentes com custo P99,9 diferente além do ruído
    entre chamadas;
  - teste: as células de 48 kHz mono f07/f09/f11 (i16/i24/f32) lado a lado, normalizadas pelo comprimento (até o #0210 eram as de
    ~100 ms de 44,1 kHz, que saíram do Pi).

## 4. Resultado no PC (2026-12-06, `scripts/ir_formatos_teste.py`)

### Autoteste sintético

- Montagem: g(t) analítica, 4 taxas × 3 formatos × mono/estéreo, total 24 células.
- `ir2nbi` atual, contra a convenção h[n] = g(n/sr)/sr: ganho a 1 kHz de +0,735 dB (44,1 kHz), −5,285 dB (88,2 kHz) e
  −6,024 dB (96 kHz). É exatamente 20·log10(48k/sr): o `resample` mantém a amplitude por amostra.
- Com o fator sr/48k aplicado:
  - ganho entre −0,003 e −0,001 dB;
  - pior erro de magnitude: 0,018 dB (44,1), 0,082 dB (88,2), 0,109 dB (96, na borda de 18 kHz);
  - atraso de grupo de −0,17 a +0,73 amostra a 48 kHz; 1º pico deslocado no máximo 0,50 amostra.
- Quantização medida: int16 −96 dBFS, int24 −144 dBFS, f32 −157 dBFS.

### Biblioteca do usuário

17 representantes de `out\ir_matriz.md`, lidos dentro dos zips, mais 2 pares da mesma IR em várias taxas.

- **Pares entre taxas:** a referência é a versão nativa de 48 kHz do mesmo fabricante; conversão pelo `ir2nbi` atual, sem fator.

  | Par | Taxa convertida | Ganho a 1 kHz | Pior erro, faixa −20 dB |
  |---|---|---|---|
  | Marshall 1960A R121 ConeEdge 6in | 44,1 kHz | +0,05 dB | 0,07 dB |
  | Marshall 1960A R121 ConeEdge 6in | 88,2 kHz | −0,00 dB | 0,01 dB |
  | Marshall 1960A R121 ConeEdge 6in | 96 kHz | −0,06 dB | 0,06 dB |
  | Gods Cab C02 stereo pres 1 | 44,1 kHz | +0,00 dB | 0,00 dB |
  | Gods Cab C02 stereo pres 1 | 96 kHz | −0,01 dB | 0,10 dB |

  Com o fator sr/48k, os mesmos pares ficam +5,28 dB (88,2) e +5,96/+6,01 dB (96) acima da versão nativa.
- **Representantes:** a "faixa −20 dB" é a banda até 20 dB abaixo do máximo. O "pior" erro sem esse corte vem dos vales
  profundos, onde o dB relativo explode: 4–18 dB.
  - Descontado o fator esperado 20·log10(48k/sr), 14 de 17 passam: |ganho residual| ≤ 0,05 dB e pior erro residual
    ≤ 0,1 dB na faixa −20 dB.
  - Os 3 que não passam:

    | Representante | Resíduo |
    |---|---|
    | 44,1 kHz f32 mono | ganho 0,053 dB |
    | 88,2 kHz i24 estéreo | 0,38 dB e atraso de grupo de 1,45 amostra |
    | 96 kHz f32 mono, 1 s | 0,32 dB |

  - Estéreo: L−R de −1,4 a −11,6 dB em 5 dos 7 estéreos (−1,4; −7,1; −7,1; −11,1; −11,6). Os outros 2 são cópias mono
    (L−R de −155 e −297 dB).

### Hipóteses

- **H-fab: os fabricantes gravam a mesma IR em várias taxas com o mesmo nível POR AMOSTRA, não com a mesma H(f).**
  - sustenta: os 2 pares acima, em 3 taxas;
  - refutaria: um par de outro fabricante com diferença de nível ≈ 20·log10(sr/48k);
  - teste: mais pares (`PARES` no script).
  - Por isso o `ir2nbi` NÃO muda: aplicar o fator deixaria as IRs de 88,2/96 kHz 5–6 dB mais altas que a versão de 48 kHz do
    próprio fabricante. A H-ganho (convenção g/sr), da seção 2, fica refutada como regra para IRs comerciais.
- **H-st (estéreo de verdade pede duas vias):**
  - sustenta: L−R de −1,4 dB no 44,1 kHz i16 estéreo;
  - refutaria: L−R abaixo de −20 dB em todos os estéreos;
  - teste: ouvir/medir a média contra uma via só. Duas instâncias do plugin `ir` (`--canal`) só se isso for decidido.
  - **Decisão (gestora, 2026-12-06 10:17):** manter mono (média L/R) por enquanto. A decisão de duas vias só vai ao usuário
    se o resultado do Pi justificar.
- Os `.nbi` do Pi (`models\ir\irf01..17.nbi`, fora do git) são do `ir2nbi` atual (`--nbi`).
