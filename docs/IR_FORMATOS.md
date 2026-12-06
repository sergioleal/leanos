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

- Sessão `ir_formatos`: degrau D2c com 1 IR de cada célula coberta da matriz (17 de 24 células).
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
  - teste: as células de ~100 ms (44,1 i16/i24/f32 mono) lado a lado.
