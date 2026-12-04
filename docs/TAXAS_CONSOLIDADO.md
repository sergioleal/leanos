# Números consolidados por taxa: 48, 96 e 192 kHz (rig de usuário, cadeia vazia)

Pedido do usuário (2026-12-04): os números de 48, 96 e 192 kHz em espaço de usuário, com a mesma régua.

**Régua:**
- rig de usuário (`rig vivo ... passa malha`), cadeia vazia;
- tela fora do laço (tela=0) e volta de aquecimento;
- sem folgas (prime=0, fila=1);
- bloco N = 1 microquadro (48k: N=6; 96k: N=12; 192k: N=24);
- guarda do modo tardio 125 µs;
- loopback Main 1 → entrada 1;
- Quantum ES 2 em usb0 xhci0@0x1f00200000, porta 2, high-speed.

**Medidas:**
- **direto** = clique escrito → 1º retorno;
- **cadeia** = 1º retorno → 2º retorno, passando pela captura, pela cadeia vazia e pela saída do rig;
- **acréscimo** = cadeia − direto, por clique.
- Medida ausente = N/A (nunca 0). Cada número traz o pacote e a pasta de onde veio.

## Tabela (rig de usuário, guarda 125 µs)

| taxa / N | direto p50 | cadeia p50 | cadeia p99 | acréscimo p50 / p99 | perdas | estável? | origem |
|---|---|---|---|---|---|---|---|
| 48 kHz / N=6 (varredura, passo 125 µs) | 1731 µs | 1874 µs | N/A (a varredura dá p95 do direto: 1774) | 143 / 331 µs | 0 | sim, todos os passos de 1000 a 125 µs | #0169, out\testes\20261203-213416\rig_folgas\varre_n6 |
| 48 kHz / N=6 (rodada fixa de 15 s) | 1815 µs | 1997 µs | 2001 µs | 141 / 290 µs | 0 | sim (0 violações) | #0169, rig_folgas\n6_sem |
| 96 kHz / N=12 | (em branco até a medida) | | | | | | pacote seguinte (96/192/48 com guarda 0) |
| 192 kHz / N=24 (varredura, passo 125 µs) | 1444 µs | 1625 µs | N/A (a varredura dá p99 da cadeia: 1626) | 181 / 238 µs | 0 erros, 0 underruns | sim, todos os passos de 1000 a 125 µs | #0172, out\testes\20261204-064556\rig_192u\v192000 |

## Referências que NÃO são a mesma régua (não misturar com a tabela)

Estes números ajudam a ler a tabela, mas vêm de outro caminho:
- **48 kHz, kernel normal, S0** (clique da thread de medida, sem rig), guarda 125 µs: mediana 1,81 ms. Origem: #0167 boot 1,
  out\testes\20261203-205432\rig_microframe\s0_48k.
- **48 kHz, passagem INLINE** (cadeia vazia dentro da thread de áudio, sem rig de usuário), guarda 125 µs: direto 1749 µs, pela
  passagem 2000 µs (p99 2001), acréscimo 250 µs. Origem: #0167 boot 1, rig_microframe\s1i_48k_n6.
- **96 kHz, kernel-rig, passagem INLINE**, guarda 125 µs: direto 1374 µs, pela passagem 1500 µs (p99 1500), acréscimo p50 126 µs,
  jitter 5 µs, estável nos 4 leads. Origem: #0167 boot 2, out\testes\20261203-211013\rig\taxas.txt.
  - Nos outros leads o acréscimo varia entre 0, 126 e 250 µs, conforme a fase: é quantizado em 125 µs.
  - É o kernel-rig (outro kernel) e a passagem inline, não o rig de usuário.
- **96 kHz, kernel-rig, S0** (thread de medida): 2,8–3,1 ms, com picos de 200–300 ms e erros +1/+2 em 3 dos 4 leads. Origem: #0167
  boot 2. Não é comparável ao inline (método diferente).
- **Inválidos por defeito do rig de usuário (não usar):** 48 kHz/N=6 do #0166 e do #0167 (direto ~9,6–10,4 ms). Eram a varredura
  bombeando o acúmulo entre passos até o teto de 8 ms; corrigido no #0169 (docs/RIG.md §13.10).

## Outros N a 48 kHz (rig de usuário, sem folgas, guarda 125 µs, #0169)

| N | cadeia p50 | acréscimo p50 / p99 | perdas |
|---|---|---|---|
| 16 | 2124 µs | 374 / 518 µs | 0 |
| 32 | 2499 µs | 707 / 833 µs | 0 |
| 32 com folgas (prime=1, fila=32) | 2374 µs | 688 / 832 µs | 0 |

## Para fechar a tabela
- **192 kHz:** medido no #0172. Abertura e fim conferidos pela DIAG:
  - GET_CUR 192000, clock válido;
  - IN 576–600 B (24–25 quadros), 0 pacotes vazios; OUT 24–25 quadros por pacote;
  - feedback 24,000;
  - 0 erros e 0 underruns.
  O pico por canal saiu 0% porque o `audio info` zera os picos a cada leitura; a partir do #0174 a DIAG tem um pico próprio.
- **Pacote seguinte (decisão do usuário, 2026-12-04): só 48, 96 e 192 kHz**, ordem 96000/N=12, 192000/N=24, 48000/N=6 (48 por último,
  refeito na mesma régua; o #0169 fica como comparação). Varredura de 1000 até 125 µs e mais a **guarda 0**.
  - Guarda 0 = modo tardio com 0 pacote de guarda: o áudio pode ser escrito no primeiro pacote ainda não concluído, que o xHC talvez já
    esteja lendo. Corta até 125 µs do atraso se o controlador ainda não leu o pacote; senão o clique sai mais tarde ou cortado.
  - Precisou de código: o kernel tratava lead 0 como "desliga o modo de baixa latência" e o mínimo do tardio era 1 pacote; agora
    `LATE_FLAG` com lead 0 é guarda 0, e a varredura aceita `min=0`. Instável é resultado.
