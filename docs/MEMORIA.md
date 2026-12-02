# Memória do LeanOS: quanto usa e se cabe em 1 GiB

Pergunta do usuário: *1 GB seria suficiente?* Esta página explica **como medimos** e guarda a tabela por app. O roteiro `mem`
(`sdcard/files/testes/mem/teste.sh`, linha `mem` no plano de `/testes/lista.txt`) mede no Pi real e grava
`/dados/testes/mem/resultado.txt`; os números do QEMU abaixo servem de referência até chegar a medida do Pi.

## Como medimos (`ulib::memsuite`, `<app> memsuite <pasta>`)

- **Fonte:** a syscall `stats` (`ulib::stats`): RAM total e livre (páginas do alocador de quadros do kernel), uso do heap do
  kernel e número de threads. Lida a cada 50 ms enquanto o app roda. Tudo o que o app pede ao kernel entra na conta: páginas do
  programa, pilhas de usuário, buffers (inclusive o buffer gráfico da `/lib/gfx`), tabelas de página e as pilhas de kernel das
  threads (16 KiB cada).
- **Por app:** o roteiro abre o app em autoteste (`<app> teste <arq> gfx ms=1500`, framework `ulib::app`; `sh` não usa o
  framework e é morto depois de 2,5 s), mede o **pico** (RAM livre antes − menor RAM livre vista), o **pico do heap do kernel**, as
  threads e o **resíduo** depois que o app sai (RAM que não voltou: vazamento; limite de 1 MiB, vira `FALHA sem_vazamento_<app>`).
- **Biblioteca `/lib/gfx`:** o modelo compartilhado fica residente no kernel depois da primeira carga; o roteiro a carrega antes
  e informa o custo (`INFO biblioteca_gfx`), para não contar como vazamento do primeiro app gráfico.
- **Telas menores que 1080p** (o QEMU usa 1280x720): o pico dos apps gráficos é multiplicado pela razão de pixels até 1920x1080
  (`INFO mem_1080p`). É um limite superior (parte do pico não é buffer de tela). No Pi (Acer 1080p) o fator é 1.
- **Pico de um pico curto:** uma alocação que dure menos de 50 ms pode escapar da amostragem; a conta final soma uma margem
  de 64 MiB.
- **Arquivos:** `INFO cache_arquivos` mostra se ler um arquivo da FAT e listar o `/dados` (exFAT) mexe no heap do kernel
  (não há cache de arquivos dedicado: o kernel lê sob demanda).
- **Rig/NAM:** só informativo (`INFO arquivo ...`): tamanho dos plugins `/plugins/*.plg`, e dos pacotes de `/rig` e `/pb`, que são
  carregados inteiros na RAM; a memória de trabalho é pelo menos o tamanho do arquivo.

## A conta e o veredito

```
RAM mínima = usado hoje (kernel + menu + processo de teste, medido) + pico do pior app (em 1080p) + margem de 64 MiB
Cabe em 1 GiB? RAM mínima <= ~972 MiB   (região baixa do Pi de 1 GiB = 1012 MiB, menos ~40 MiB de firmware/framebuffer/CMA)
Cabe em 2 GiB? RAM mínima <= ~1996 MiB
```

O roteiro calcula duas versões: **um app por vez** (como o menu funciona) e **todos abertos ao mesmo tempo** (soma de todos os
picos, só teórica). `INFO veredito_1GiB` e `INFO veredito_2GiB` trazem `SIM/NAO` e a conta inteira.

Conhecido do Pi 500 (dmesg do pacote #0042): 2083290 de 2094080 páginas livres no boot (~42 MiB usados pelo kernel), heap do
kernel de 32 MiB, regiões de RAM de 1012 MiB + 3072 MiB + 4096 MiB, reservas do firmware (10 MiB, 8 MiB...).

## Tabela por app (QEMU virt, tela 1280x720; pico em KiB; a medida do Pi substitui esta)

| app | pico medido | pico corrigido p/ 1080p | heap do kernel | threads | resíduo |
|---|---|---|---|---|---|
| calc | 216 KiB | 216 KiB | +1 KiB | 6 | 0 |
| fc (File Commander) | 400 KiB | 400 KiB | +1 KiB | 6 | 0 |
| midimon | 160 KiB | 160 KiB | +1 KiB | 6 | 0 |
| gfxdemo | 8 272 KiB | 18 612 KiB | +32 KiB | 6 | 0 |
| showcase | 25 216 KiB | 56 736 KiB | +64 KiB | 6 | 0 |
| sysmon | 8 276 KiB | 18 621 KiB | +32 KiB | 6 | 0 |
| espectro | 8 424 KiB | 18 954 KiB | +32 KiB | 6 | 0 |
| raytrace (4 threads) | 8 536 KiB | 19 206 KiB | +34 KiB | 9 | 0 |
| netdemo | 192 KiB | 192 KiB | +1 KiB | 6 | 0 |
| sh | 432 KiB | 432 KiB | +2 KiB | 6 | 0 |

- `/lib/gfx` residente: ~16 MiB (inclui o buffer 1280x720 do processo de teste).
- Heap do kernel: ~2,8 MiB em uso dos 32 MiB, pico durante os testes 2,8 MiB.
- Usado depois do boot + menu + processo de teste: 68 MiB (QEMU de 1 GiB).
- Pior app: showcase (partículas e tabelas em RAM), ~57 MiB em 1080p. Soma de todos: ~131 MiB.
- **Conta (QEMU):** 68 + 56 + 64 = **188 MiB** com um app por vez; 68 + 131 + 64 = **263 MiB** com todos abertos.

**Veredito provisório: 1 GiB é mais que suficiente** (um app por vez usa ~190 MiB; todos abertos, ~265 MiB; o limite do Pi
de 1 GiB é ~970 MiB). O que pode mudar isso é o que ainda não foi medido no Pi: o rig com modelos NAM grandes e o áudio (buffers
de USB/DMA), que o roteiro mede só como arquivos (INFO). O heap do kernel de 32 MiB está folgado (2,8 MiB em uso).

## Como rodar

- No Pi: `source /testes.sh` com a linha `mem` em `/testes/lista.txt`; o resultado fica em `/dados/testes/mem/resultado.txt`.
- No QEMU: `scripts/qemu-mem-suite-test.ps1` (a placa virt não tem cartão, então o roteiro imprime o resultado na UART).
- À mão num app qualquer do pacote: `calc memsuite /dados/testes/mem`.
