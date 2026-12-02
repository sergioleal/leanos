# KERNEL-RIG: um segundo kernel enxuto só para o rig

Decisão do usuário (2026-12-01): "pode fazer uma otimização extrema do software porque podemos ter um segundo kernel
*stripped down* só para rodar o rig". Isso libera a opção "kernel appliance" que `docs/RIG.md` §7 reservava. O kernel
normal continua como está e como **fallback**; o kernel-rig é uma segunda imagem (`leanos-rig.img`) do **mesmo repositório
e das mesmas crates** (feature `rig_kernel`), para não virar um segundo projeto a manter.

Contexto de números: o loopback da Quantum mede ~3,9 ms (lead de software 2,5 ms + USB ~0,4 ms estimado + hardware ~1,0 ms
estimado) e o `rig` soma bloco + folga + DSP (`docs/AUDIO.md` §5 e §7). O que um kernel enxuto pode ganhar está
**no nosso lado**: lead, passagem pelo app (coleta de bloco e folga) e jitter. O hardware da Quantum não muda.

## 1. Como o usuário alterna entre os kernels

O firmware do Pi só lê o `kernel=` do `config.txt`. A imagem local (`out\sdroot`) passa a poder levar as duas:

```powershell
.\scripts\sd-stage.ps1 -Build -Rig        # leanos.img (normal) + leanos-rig.img; config.txt segue no kernel NORMAL
.\scripts\sd-stage.ps1 -Build -BootRig    # idem, e o config.txt já aponta para o kernel-rig
```

Com `-Rig` ou `-BootRig` a raiz do cartão ganha também `config-normal.txt` (`kernel=leanos.img`) e `config-rig.txt`
(`kernel=leanos-rig.img`). **Para alternar sem recompilar nem regravar tudo:** no Windows, copie um deles por cima de
`config.txt` na raiz do cartão (ou monte com `-BootRig` e use o `sd-install` de sempre). Para **voltar ao normal** (por
exemplo, se o kernel-rig não subir): `config-normal.txt` por cima de `config.txt`; o `leanos.img` normal está sempre no
cartão. O `sd-install` aceita os dois nomes de kernel no `config.txt` (não confunde com o config do Linux).

Sem `-Rig`, nada muda: o `leanos-rig.img` não vai ao cartão. Nenhum script grava no cartão por conta própria.

## 2. O que o kernel-rig tem e o que perde

| Parte | Kernel normal | Kernel-rig (v0) | Alvo final |
|---|---|---|---|
| Boot, MMU/caches, 4 cores, escalonador | sim | sim | sim (core de áudio sem escalonador, §3) |
| xHCI/USB, UAC2 (Quantum), MIDI | sim | xHCI e UAC2 sim; **sem MIDI** | sim (MIDI volta na etapa 5) |
| FAT32 (cartão) e `/dados` (exFAT) | sim | sim (montado no boot, sem uso) | só leitura do pacote (etapa 6) |
| Rede (TCP/IP, driver) | sim | **cortada** | cortada |
| Menu/`home`, teclas do D6, apps gráficos | sim | **sem nada** (nenhum processo de usuário) | decisão do usuário (§6; etapa 7) |
| Shell | sim | **não** (volta ao kernel normal pelo `config-normal.txt`) | mínimo ou nenhum |
| Boot | menu (ou `/autostart`) | **direto na medida de ida e volta** (varredura do lead na tela) | direto no rig, tela de status mínima |
| DSP | app `rig` (espaço de usuário) | nenhum | **dentro da thread de áudio do kernel** (§3; etapas 1 a 4) |

Como funciona hoje (**v0**, ver §4): `cargo build --features rig_kernel` (via `build.ps1 -Rig`, em `target/rigk`, sem tocar o build
normal) -> `out\leanos-rig.img`. No boot não há rede, nem teclado/D6/MIDI, nem processo de usuário: sobem só a thread de
áudio e a thread de medida (`src/rigk.rs`), que esperam a interface USB e rodam a varredura do lead na tela, em ciclos.

## 3. Arquitetura-alvo da "otimização extrema" (a construir por etapas)

1. **Core de áudio dedicado.** Um core (hoje 2 e 3 já são reservados ao áudio) roda **só** a thread de áudio, com
   interrupções e tick mascarados e **sem escalonador**: um laço de polling do xHCI (anel de eventos 1) que consome
   eventos de captura e alimenta a saída. Os outros cores ficam com o resto (MIDI, tela, cartão).
2. **DSP dentro dessa thread, por bloco/pacote USB, sem passar por app.** O motor do rig (NAM, IR, EQ, gate...) é
   compilado como **módulo PIE hardfloat** (o mesmo mecanismo dos `.plg`: o kernel já sabe carregar e relocar PIE) e a
   thread de áudio o chama a cada bloco com o FP/NEON habilitado **só naquele core**. O kernel em si continua softfloat.
   Isso elimina: a coleta do bloco pelo app, a folga inicial (`PRIME`), duas travessias de syscall por bloco e a
   dependência do escalonador.
3. **Sem alocação e sem locks no caminho quente.** Buffers pré-alocados; filas de um produtor/um consumidor sem trava;
   estatísticas em contadores atômicos relaxados.
4. **IOC a cada pacote, anéis mínimos e o modo tardio** (`docs/AUDIO.md` §6) como padrão, com o menor lead que passar no
   critério de aceite (0 perdas, 0 underruns, jitter baixo).
5. **Medir sempre dividido em software × USB × hardware** (tabela de `docs/AUDIO.md` §7).

**Metas explícitas** (iguais às de `docs/AUDIO.md` §7): lead ≤ 1,0 ms; loopback ≤ 2,5 ms; guitarra → fone ≤ 3 ms (bloco
16 a 32, depois por pacote de 125 µs se o DSP permitir). Os números de USB e hardware são **estimativas**; só vira
resultado o que o usuário medir no Pi.

## 4. Etapas: v0 mínima e acréscimos um a um, remedindo com a mesma régua

**Ajuste de escopo do usuário (2026-12-01):** a primeira versão tira o MIDI e tudo o que não for o caminho de áudio; o foco
é a **latência mínima de ida e volta**. Depois acrescenta-se **uma coisa por vez**, medindo de novo, para descobrir qual
acréscimo faz a latência subir.

**v0 (feita, QEMU ok com aparelho falso; falta o Pi):** o kernel-rig tem só boot, MMU/caches, xHCI e UAC2 isócrono da
Quantum, a thread de áudio (modo atual e tardio) e uma **thread de medida em `src/rigk.rs`** que, sozinha e em ciclos,
faz a varredura do lead (cabo Main 1 → entrada 1; modo atual 3,0/2,5/2,4/2,3 ms e modo tardio 2,5 a 0,25 ms, 20 cliques por
passo) e imprime na tela **uma linha por passo**: total medido, mínimo, máximo, jitter, a divisão **soft (o lead) +
usb/hw (o resto)**, perdas, erros e underruns. Sem MIDI, sem teclado/D6, sem rede, sem processos de usuário (nem shell), sem
DSP. A tela é só o texto do boot e essas linhas. USB e hardware **não se separam** nessa medida (são estimativas); o que
se mede é o total.

Acréscimos, nesta ordem (cada um: commit, pacote montado, a mesma varredura, e uma linha na tabela de resultados):

| # | Acréscimo | O que o usuário mede (régua: o ciclo de medida do kernel-rig; no kernel normal, `lead*.sh`) |
|---|---|---|
| v0 | só o caminho de áudio + medida | Linha de base: menor lead estável, total, jitter, perdas |
| 1 | passa-direto (a entrada vai à saída dentro da thread de áudio) | Total guitarra → fone sem DSP; o lead mínimo muda? |
| 1b | **blocos alinhados ao pacote USB: 6, 12, 24, 48 amostras** (64 de controle), passa-direto e ganho (`docs/AUDIO.md` §9) | Lead mínimo, round trip, jitter e perdas por tamanho de bloco; custo por bloco do NAM (`nambench`) |
| 2 | um bloco de DSP simples (ganho) na thread de áudio | Custo por bloco e o efeito no lead/jitter |
| 3 | NAM (módulo PIE hardfloat, FP só no core de áudio) | Idem; o piso sobe? |
| 4 | IR (convolução) | Idem |
| 5 | MIDI de controle | Idem: o polling MIDI atrapalha o áudio? |
| 6 | leitura do pacote/cartão (FAT/exFAT, só leitura) | Idem: o cartão no boot ou em uso mexe no jitter? |
| 7 | tela/D6 | Idem: a tela e o D6 estragam o jitter? |

**Tabela de resultados** (em `docs/AUDIO.md` §8, preenchida só com o que o usuário medir no Pi): etapa, lead mínimo estável,
round trip, jitter, perdas e "onde engasgou".

QEMU não tem áudio USB: cada etapa valida a **lógica** no PC/QEMU (testes do `audiotest`, boot, o aparelho falso
`rigk_fake`, `rig sim`), e a medida de latência fica para o Pi, sem fingir resultado. O E1 anterior (rig no boot, rede
cortada) foi substituído por esta v0; o kernel normal continua como fallback.

## 5. Riscos

- **Dois kernels = dois caminhos de manutenção.** Mitigação: mesmo repositório, **uma só base de código** com a feature
  `rig_kernel`; drivers (`usb`, `xhci`, `usb_audio`), `rigpkg` e `losp` são compartilhados e só o `main.rs`/inicialização
  e o laço de áudio mudam. Todo teste do kernel normal deve continuar passando (a feature só corta e redireciona).
- **O que o kernel-rig perde:** rede e o menu (e, em E6, talvez o D6 e a tela rica). O kernel normal segue disponível por
  `config-normal.txt`.
- **FP/NEON no core de áudio:** o kernel é softfloat; o DSP hardfloat entra como módulo PIE, com o FP habilitado só no core
  de áudio. É onde mais pode dar errado (estado de registradores, alinhamento) e só se valida no Pi.
- **Depurar sem serial:** só pela tela (fotos). Por isso o kernel-rig mantém o texto no boot e o shell como saída de
  emergência até a etapa E6.
- **Máscara de interrupções num core:** perde-se o tick nesse core (sem preempção e sem timers do escalonador); o core
  só pode fazer áudio. Falha = sem som, e o remédio é o `config-normal.txt`.
- **Os ganhos não são garantidos:** o lead mínimo atual (2,3 a 2,5 ms) tem **causa ainda desconhecida**
  (`docs/AUDIO.md` §6.1). Se for o prefetch do controlador, nenhum kernel enxuto baixa o lead abaixo dele; o ganho então
  vem do bloco, da folga e do jitter (E3 a E5).

## 6. Decisões que dependem do usuário

1. **Manter o D6 e a tela no kernel-rig?** Hoje (E1) o driver do D6 continua no kernel e a tela de texto aparece; em E6
   dá para cortar o D6 e deixar só uma tela mínima de status (ou nenhuma). Cortar dá menos código e interrupções, mas tira
   a troca de board por tecla (o MIDI continuaria).
2. **O shell no kernel-rig:** manter como saída de emergência (recomendado até a E6) ou tirar para o rig ser tudo?
3. **Onde fica o pacote do rig:** `/rig` no FAT (como hoje) ou `/dados/rig` (exFAT)? O kernel-rig só precisa ler.
