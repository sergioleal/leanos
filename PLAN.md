# LeanOS — um SO do zero para o Raspberry Pi 500

**Objetivo:** aprender, construindo um kernel **monolítico simples**, em **modo texto**, escrito em **Rust**,
que roda direto no hardware do Raspberry Pi 500 (sem Linux, sem U-Boot, sem UEFI).

**Ponto de partida:** sem experiência prévia em assembly ARM / bare metal, e **sem adaptador serial**.

---

## Status (2026-11-28; atualizado em 2026-12-03)

> **Atualização de 2026-12-03:** o Release 1 (fases 1–8) está completo e o Release 2 está bem adiantado: áudio USB
> com round trip de ~1,64 ms, rig e plugins (NAM, IR, ganho), pilha de rede e driver do Pi, `/dados` (exFAT), atualização
> pela nuvem e site. O estado vigente de cada área está em `docs/` (veja `docs/CONFORMIDADE.md`); a tabela abaixo e as
> seções antigas deste arquivo são o histórico da fase em que foram escritas. Onde houver conflito, vale o código.

| Fase | Situação | Testado em |
|---|---|---|
| 1. Boot + HDMI | ✅ pronta | QEMU raspi4b + **Pi 500** |
| 2. Exceções, GIC, timer | ✅ pronta | QEMU raspi4b + **Pi 500** |
| 3. Memória (DTB, frames, MMU, heap) | ✅ pronta (sem *higher half*) | QEMU raspi4b + **Pi 500** (8 GB lidos do DTB) |
| 4. Processos (threads, EL0, syscalls, ELF) | ✅ pronta | QEMU raspi4b + **Pi 500** |
| 5. Multicore (4 cores) | ✅ pronta | QEMU (spin table) + **Pi 500 (PSCI)** |
| 6. Cartão SD + FAT32 | ✅ pronta (leitura e escrita, VFAT) | QEMU raspi4b + **Pi 500** |
| 7. Teclado USB (PCIe + xHCI + HID) | ✅ pronta | QEMU virt + **Pi 500 (teclado interno)** |
| 8. Shell e userland | ✅ pronta | QEMU virt + **Pi 500** |

**Release 1 completo (2026-11-28):** as 8 fases rodam no Pi 500 real. Próximo: Release 2.

**Primeiro boot no Pi 500 real (2026-11-28):** fases 1–6 funcionando. Confirmados no hardware: mailbox
(`0x10_7C01_3880`), GIC (`0x10_7FFF_9000`), SDHCI (`0x10_00FF_F000`, com o clock base assumido),
PSCI `CPU_ON` via `smc`, grupos do GIC no mundo não-seguro e os caches.

> **Lição do Pi real:** o firmware ignorou o pedido de 32 bpp e entregou framebuffer de 16 bpp
> (o padrão é `framebuffer_depth=16`), deixando as cores trocadas e o texto sobreposto. A correção:
> `framebuffer_depth=32` no `config.txt`, e o kernel passou a *perguntar* ao firmware a profundidade
> real e a suportar 16 e 32 bpp (`-Features fb16` testa o modo 16 no QEMU).
> Para atualizar o cartão: `.\scripts\sd-install.ps1 -Drive D:` (e `-Restore` volta ao Linux).

**Três placas no mesmo código** (`src/board.rs`):

| Placa | Para quê | Build |
|---|---|---|
| Raspberry Pi 500 | O alvo real | `.\scripts\build.ps1` |
| QEMU `raspi4b` | Fases 1–6 (mailbox, SDHCI, spin table) | `-Board qemu` |
| QEMU `virt` | Fase 7+ (PCIe, xHCI, teclado USB; entra em EL2 e usa PSCI como o Pi 500) | `-Board virt` |

O QEMU `raspi4b` não emula PCIe nem USB, por isso a fase 7 foi desenvolvida na `virt`. O driver xHCI
é o mesmo no Pi 500: o USB do RP1 é uma DWC3 (v3.30b), que fala xHCI padrão.

**Fase 7 no Pi 500 real (2026-11-28):** o teclado interno (`2e8a:0010`, full-speed, porta 2 da
usb0) digitou no programa `eco`. Como chegamos lá:
1. 1ª tentativa, com `pciex4_reset=0` (RP1 deixado pelo firmware): o USB lia `0xDEADDEAD` e o
   kernel caía num acesso desalinhado. Solução parcial: o driver passou a validar o que lê.
2. 2ª tentativa: o kernel **reseta e configura sozinho o PCIe do BCM2712 e o RP1**
   (`src/drivers/pcie_brcm.rs`: rescal, reset da ponte, PLL de 54 MHz, janelas de entrada/saída,
   PERST#, link, BARs). Funcionou de primeira. A janela de DMA que o kernel configura (RAM vista em
   `0x10_0000_0000`) foi confirmada pelo No-Op do xHCI.
3. O teclado usa pacotes de controle de 64 bytes; o *Evaluate Context* corrigiu isso.

> Brinde do teste: no Pi real, o mesmo laço de leitura leva 183.834 µs sem cache e 438 µs com
> MMU e cache ligados (~420x).

> **Ideia para o Release 2:** se o QEMU para Windows suportar `usb-host`, dá para repassar o
> **MIDImix real** para dentro da VM `virt` e desenvolver o driver MIDI sem o Pi.

> **Lição da fase 7:** quando o hardware lê uma estrutura que montamos na memória (DMA), é preciso
> uma barreira (`compiler_fence` + `dsb`) antes de avisar o hardware. Sem ela o ramfb só funcionava
> com um `println!` no meio, que servia de barreira sem querer.

### Testes automáticos
`.\scripts\qemu-test.ps1` compila tudo, gera o DTB e o cartão SD, roda o QEMU sem janela e salva
`out\test-serial.txt` + `out\test-screen.png`. Opções: `-Seconds N`, `-NoSd`, `-Features demo_fault`
(testa a tela de exceção).

### Pendências conhecidas (anotadas para fases futuras)
- Kernel no *higher half*: hoje o kernel usa mapeamento identidade, e os processos ficam no GiB
  `0x40_0000_0000` com as entradas do kernel copiadas, protegidas como "só EL1".
- FAT32 (limitação da fase 6, **resolvida depois**: hoje o kernel lê e grava nomes longos VFAT, com caixa preservada;
  veja R2 mais abaixo).
- SD: polling com IRQs desligadas e um bloco por comando, ou seja, lento e bloqueia o core. Melhorias:
  CMD18 (vários blocos), DMA e interrupção.
- Syscalls de arquivo sem descritores (`readfile`/`readdir` inteiros); `open/read/close` na fase 8.
- Kernel e programas sem ponto flutuante (`softfloat`) na fase 4. No Release 2 a feature `fp` e `src/arch/fp.s` salvam
  e restauram q0–q31 na troca de contexto (usado pelo `nambench` e pelo DSP).

---

## 1. O que é o Raspberry Pi 500 por dentro

| Componente | Detalhe | Por que importa |
|---|---|---|
| SoC | Broadcom **BCM2712** (mesmo do Pi 5) | Todos os endereços de periféricos vêm daqui |
| CPU | 4× **Cortex-A76**, ARMv8.2-A, 64 bits | Assembly AArch64, níveis de exceção EL0–EL3 |
| Interrupções | **GIC-400** (GICv2) | Fase 3 |
| Timer | ARM Generic Timer (`CNTPCT_EL0`, `CNTP_*`) | Fase 3 (tick do escalonador) |
| I/O | Chip **RP1**, ligado por PCIe | USB, Ethernet, GPIO e UART ficam **atrás** dele |
| Teclado | Interno, **USB HID** (via RP1) | Ler tecla = driver xHCI + USB. É a parte mais difícil |
| Vídeo | Firmware oferece **framebuffer via mailbox** | Saída de texto no HDMI desde o dia 1 |
| Boot | Bootloader na EEPROM, lê `config.txt` no SD | Não precisamos escrever bootloader |

### Como o boot acontece

1. A EEPROM liga, lê a partição FAT do cartão SD e processa o `config.txt`.
2. O firmware (que inclui o TF-A em EL3) carrega o nosso `leanos.img` no endereço `0x80000`.
3. Só o **core 0** pula para `_start`, em **EL2**, com o endereço do device tree em `x0`.
   Os cores 1–3 ficam presos no firmware (PSCI) até pedirmos para acordá-los (fase 6).

---

## 2. Estratégia sem cabo serial

Quem tem serial hoje em dia, né? Então o plano se apoia em três coisas:

1. **Saída pela tela HDMI.** O framebuffer do firmware dá um "printf" na tela já na fase 1.
   Panics e dumps de registradores aparecem ali.
2. **QEMU para depurar.** O QEMU não emula o Pi 5, mas emula o **Pi 4** (`-M raspi4b`): mesma
   família de CPU, mesmo mailbox e framebuffer, só que com outros endereços. Lá temos
   `-serial stdio` (UART "de graça") e **GDB** (`-s -S`). A regra é: tudo que é genérico de
   AArch64 (MMU, exceções, escalonador) se desenvolve e depura no QEMU. No Pi 500 a gente só valida.
3. **Evitar ficar trocando o cartão SD** (opcional, a partir da fase 2): configurar o **boot pela
   rede** da EEPROM (TFTP pelo cabo Ethernet, com um servidor TFTP no Windows como o tftpd64).
   Aí cada build novo é só reiniciar o Pi.

> **Se um dia quiser serial:** um adaptador USB-TTL de 3,3 V (CP2102/CH340) custa uns R$ 20–40.
> Outra opção é um Raspberry Pi Pico com o firmware `debugprobe`. Liga nos pinos 6 (GND),
> 8 (TX/GPIO14) e 10 (RX/GPIO15) do conector traseiro. No `config.txt`: `pciex4_reset=0` e
> `enable_rp1_uart=1`. Isso não é obrigatório para nada no plano.

---

## 3. Estrutura do código

```
os/
├── PLAN.md                 este arquivo
├── README.md               como compilar e rodar
├── Cargo.toml / build.rs   crate do kernel (no_std, no_main)
├── rust-toolchain.toml     Rust stable + alvo aarch64-unknown-none-softfloat
├── .cargo/config.toml      alvo padrão do build
├── linker.ld               mapa de memória (kernel em 0x80000)
├── src/
│   ├── main.rs             kernel_main + panic handler
│   ├── board.rs            endereços por placa (pi500 / qemu / virt)
│   ├── console.rs, gfx.rs, screenshot.rs   texto, gráficos e capturas
│   ├── arch/               boot.s, vectors.s, fp.s, exception.rs, mmu.rs, timer.rs
│   ├── drivers/            uart, mailbox, framebuffer, gic, sdhci, pcie_brcm, xhci, usb*, dma...
│   ├── mm/                 frame, heap, vm, memmap
│   ├── fs/                 fat32 (VFAT, escrita), initramfs, /dados (exFAT)
│   ├── task/               escalonador, ELF, threads
│   ├── net/                nic, rp1_gem, virtio (a pilha TCP/IP é a /lib/net)
│   └── syscall.rs, shlib.rs, state.rs, storage.rs, rigk.rs, sync.rs, irq.rs, input.rs, smp.rs, clock.rs
├── sdcard/config.txt       config do firmware para o Pi 500
└── scripts/                build.ps1, qemu.ps1
```

Regra de arquitetura (vai crescer a partir da fase 3):
- `src/arch/`: só depende da CPU (exceções, MMU, troca de contexto, timer).
- `src/board.rs` e `src/drivers/`: dependem da placa (endereços, periféricos).
- O resto do kernel não sabe em que placa está rodando.

Por que o alvo **`aarch64-unknown-none-softfloat`**: o kernel não usa registradores de ponto
flutuante/NEON. Isso evita salvar 32 registradores de 128 bits a cada interrupção (o Linux faz o
mesmo). Programas de usuário poderão usar FP depois.

---

## 4. Fases

Cada fase termina com algo **visível**. Os prazos são uma estimativa para quem está aprendendo e
trabalha algumas horas por semana.

### Fase 0: ambiente (½ semana)
- [ ] Rust stable + alvo `aarch64-unknown-none-softfloat` (automático via `rust-toolchain.toml`)
- [ ] QEMU para Windows (`winget install SoftwareFreedomConservancy.QEMU`)
- [ ] Cartão SD dedicado, formatado em FAT32 (ou gravado com Raspberry Pi OS Lite pelo Imager)
- [ ] Ler: *Learn the Architecture* da ARM: "AArch64 Exception model" e "AArch64 memory management"

**Pronto quando:** `scripts/build.ps1` gera `out/leanos.img` sem erro.

### Fase 1: hello, HDMI (1–2 semanas) ← **o esqueleto já faz isto**
- [x] `_start` em assembly: identifica o core, sai de EL2 para EL1, monta a pilha, zera o BSS
- [x] Pular para Rust (`kernel_main`) com panic handler
- [x] Mailbox: pedir um framebuffer ao firmware
- [x] Console de texto com fonte bitmap 8×8 (escala 2×), quebra de linha e rolagem
- [x] `println!` funcionando (tela + UART no QEMU)
- [x] Mostrar EL atual, modelo da CPU, frequência do timer, endereço do device tree
- [ ] **Rodar no Pi 500 real** e ver o texto na tela

**Para estudar:** registradores `CurrentEL`, `SPSR_EL2`, `ELR_EL2`, `HCR_EL2`, a instrução `eret`.
Por que `#![no_std]` e `#![no_main]`. O que o linker script faz.

### Fase 2: exceções e tempo (2–3 semanas) ✅
- [x] Tabela de vetores (`VBAR_EL1`): salvar/restaurar os 31 registradores (`src/arch/vectors.s`)
- [x] Tela de "kernel panic" bonita: tipo da exceção, `ESR_EL1`, `FAR_EL1`, `ELR_EL1`
- [x] Driver do GIC-400 (distribuidor + interface de CPU)
- [x] Timer físico do EL1 gerando interrupção a cada 10 ms
- [x] Relógio de "uptime" atualizado pela interrupção, sem busy-wait
- [ ] (Opcional) boot por rede para parar de trocar o cartão

> **Lição do QEMU:** sem firmware, o GIC trata o kernel como mundo *seguro*. Interrupções do grupo 1
> nunca chegavam (o IAR devolvia 1022). A solução foi usar o grupo 0, que no Pi real é ignorado,
> porque lá o firmware já configurou os grupos. Veja o comentário em `src/drivers/gic.rs`.

**Pronto quando:** `unsafe { core::ptr::read_volatile(0xdead_0000 as *const u32) }` mostra uma
tela de erro explicando o que aconteceu, e o relógio anda sozinho.

### Fase 3: memória (3–4 semanas) ✅
- [x] Ler o device tree (crate `fdt`): quanta RAM existe e onde
- [x] Alocador de páginas físicas (bitmap de páginas de 4 KiB)
- [x] MMU: tabelas de página com granule de 4 KiB, RAM *Normal cacheável*, periféricos *Device*,
      framebuffer *Normal sem cache*
- [x] Ligar os caches (há um benchmark no boot; no QEMU não muda nada porque ele não emula cache)
- [ ] Kernel no *higher half* (`0xFFFF_0000_0000_0000+`): adiado, veja Pendências
- [x] Heap do kernel com `#[global_allocator]`, o que libera `alloc::{Vec, String, Box}`
- [x] Trocar o `NullLock` por um spinlock de verdade (que também desliga IRQs)

**Pronto quando:** `let v: Vec<u32> = (0..1000).collect();` funciona no kernel.

### Fase 4: processos (3–4 semanas) ✅
- [x] Threads de kernel e troca de contexto. O tratador de exceção devolve qual `TrapFrame`
      restaurar; trocar de thread é só devolver o de outra.
- [x] Escalonador round-robin preemptivo (usa o timer da fase 2)
- [x] Espaço de endereçamento por processo (`TTBR0_EL1`) e execução em EL0
- [x] Syscalls via `svc #0`: `write`, `exit`, `yield`, `sleep`, `getpid`, `uptime`
- [x] Carregar ELF de usuário (crate `user/` com a mini-libc `ulib` e programas em `user/src/bin/`)

**Pronto quando:** dois programas de usuário imprimem alternadamente na tela, e um deles travar
num loop infinito não trava o sistema.

### Fase 5: multicore (1–2 semanas) ✅
- [x] Acordar os cores 1–3: PSCI `CPU_ON` via `smc` no Pi 500 (não testado), spin table no QEMU
- [x] Pilha, timer e thread idle por core; fila global de threads (que migram entre cores)
- [x] Mostrar "rodando no core N" (syscall `cpu`) e o uso de cada core na barra de status

### Fase 6: cartão SD e arquivos (3–4 semanas) ✅ (leitura)
- [x] Driver SDHCI (modo de polling, sem DMA)
- [x] Ler a tabela de partições MBR + sistema de arquivos FAT32 (leitura na fase 6; a escrita e os nomes longos VFAT vieram no Release 2)
- [x] Syscalls `readfile`, `readdir`, `spawn` (VFS com descritores fica para a fase 8)
- [x] Carregar programas de usuário do cartão (sem cartão, usa os embutidos)

### Fase 7: o teclado do Pi 500 (4–8 semanas, a mais difícil) ✅
- [x] PCIe mínimo (ECAM, BAR, bus master) para a placa `virt` (`src/drivers/pci.rs`)
- [x] Driver **xHCI**: command ring, event ring, transfer rings, doorbells (`src/drivers/xhci.rs`)
- [x] Enumeração USB: reset de porta, Enable Slot, Address Device, descritores, SET_CONFIGURATION
- [x] Classe **HID boot protocol** (teclado): relatórios de 8 bytes, layout US com Shift e Backspace
- [x] Pool de DMA sem cache (`src/drivers/dma.rs`) e MMU com granularidade de 2 MiB onde preciso
- [x] Syscall `getchar` + programa `eco`; o teste automático digita via `sendkey` do QEMU
- [x] No Pi 500: reset/configuração do PCIe e do RP1 pelo kernel, USB do RP1 em `XHCI_FIXED`
- [ ] VBUS das portas externas (GPIO 42/43 do RP1, função `vbus1`), para dispositivos nas portas de trás
- [ ] Layout ABNT2 (ç, acentos), Caps Lock, LEDs do teclado
- [ ] Suporte a hub USB (necessário para o Release 2: 5 equipamentos, 3 portas)
- [ ] Interrupções em vez de polling (a thread `usb` hoje acorda a cada 5 ms)

**Pronto quando:** você digita no teclado do próprio Pi 500 e as letras aparecem na tela.

### Fase 8: userland e shell (2–4 semanas) ✅
- [x] "libc" mínima em Rust para os programas de usuário (`ulib`), com argumentos (`ulib::args()`)
- [x] Shell `sh` (`user/src/bin/sh.rs`): `help`, `ls`, `cd`, `pwd`, `cat`, `echo`, `ps`, `kill`,
      `info`, `uptime`, `clear`, `reboot`, `poweroff`, `exit`; roda `/bin/<nome>`; `&` = segundo plano;
      histórico com setas, Ctrl+C, Ctrl+L
- [x] Syscalls `wait`, `ps`, `kill`, `sysinfo`, `reboot` (PSCI no Pi 500 e na virt, watchdog no raspi4b)
- [x] O kernel age como "init": inicia o shell e o reabre se ele terminar
- [x] "initramfs": programas embutidos no kernel aparecem em `/bin` sem cartão (QEMU virt)
- [ ] Descritores de arquivo (`open`/`read`/`close`), escrita no FAT32, pipes (`|`), argumentos múltiplos (argv)

**Marco final:** liga o Pi 500, aparece um prompt, você digita comandos. Um SO de verdade, seu.
**Atingido em 2026-11-28** no Pi 500 real: `help`, `ls`, `info`, `hello`, `ps` e `reboot` funcionando.

> **Lições da fase 8 (Pi real):**
> - *Carregador de ELF:* a `.bss` dividia página com a `.rodata` e herdava "somente leitura".
>   Agora as permissões de segmentos na mesma página são somadas, e o linker script separa as páginas.
> - *Cache de instruções:* `spin &` logo depois de `hello` saltou para um endereço lixo. O `spin`
>   reaproveitou páginas físicas do `hello`, e o cache de instruções ainda tinha o código antigo
>   (no ARM, os caches de dados e de instruções não são coerentes entre si). Depois de copiar código,
>   o carregador agora faz `dc cvau` + `ic ialluis` (`mmu::sync_icache`). O QEMU não emula caches,
>   então esse tipo de bug só aparece no hardware. Reteste no Pi: `hello` e depois `spin &` rodam
>   normalmente (~359 milhões de voltas/s no A76 real, contra ~45 milhões no QEMU).

---

## Release 2: equipamentos de música

Objetivo: o LeanOS reconhecer e usar o seu setup de música, ligado nas portas USB do Pi 500.

| Equipamento | Tipo USB (provável) | O que o kernel precisa |
|---|---|---|
| **Akai MIDImix** | USB-MIDI 1.0, *class compliant* | Classe MIDI: endpoints *bulk*, pacotes de 4 bytes. LEDs dos botões são controlados mandando notas de volta |
| **Faderfox EC4** | USB-MIDI, *class compliant* | Mesmo driver MIDI. O display OLED e os nomes dos knobs são configuráveis por SysEx |
| **Arturia KeyStep** | USB-MIDI, *class compliant* | Mesmo driver MIDI. Clock MIDI (24 PPQN) para sincronizar o sequenciador |
| **PreSonus Quantum ES 2** | USB Audio Class 2.0 (confirmar) | Classe de áudio: transferências **isócronas**, endpoint de *feedback* para o clock assíncrono, 24 bits, 44,1–192 kHz. **É o item mais difícil** |
| **Ampligame (15 teclas com tela)** | HID com protocolo **proprietário** | Teclas chegam como relatórios HID de entrada. As imagens das teclas vão como JPEG em relatórios de saída. É preciso descobrir o protocolo (veja abaixo) |

### Pré-requisitos (tudo depende da fase 7)
1. **xHCI completo:** além de controle e interrupção (teclado), também transferências *bulk* (MIDI) e
   **isócronas** (áudio).
2. **Suporte a hub USB:** o Pi 500 tem 3 portas USB e são 5 equipamentos, então vai precisar de um hub.
3. **Camada de classes USB:** HID genérico, MIDI (subclasse de Audio) e Audio Class 2.0.
4. **Tempo real "suave":** threads de áudio com prioridade alta e buffers pequenos. Aqui o
   escalonador da fase 4 e o multicore da fase 5 fazem diferença (dá para dedicar um core ao áudio).
5. **API para programas de usuário:** algo como `/dev/midiN` e `/dev/audio` no VFS da fase 6.

### Fases do Release 2
- **R2.0 Base USB** (2026-11-28): driver xHCI reestruturado em "dispositivo + driver de classe";
  **hub USB 2.0** com enumeração recursiva e Transaction Translator (testado no QEMU com
  `qemu-test.ps1 -UsbHub`); nome do produto lido do descritor de texto; comando `lsusb`;
  **VBUS das portas de trás** (GPIO42/43 do RP1 na função `vbus1`): confirmado no Pi (o EC4 liga).
  Hub USB ainda não testado no Pi real.
  **Hotplug nas portas raiz** (2026-11-28): o kernel varre as portas a cada 1 s e enumera o que
  aparecer depois do boot (3 tentativas por porta), remove o que sumir (Disable Slot) e o boot
  imprime o `PORTSC` de cada porta. Nasceu do D6, que ligava (tela de abertura dele acesa) mas não
  era visto na única varredura do boot. Testado no QEMU com `qemu-test.ps1 -Monitor @{ 6 = 'device_add ...' }`.
  Dispositivos atrás de hubs ainda só são vistos no boot.
- **R2.1 MIDI (entrada)** ✅ **confirmado no Pi 500 (2026-11-28) com o Faderfox EC4** (`2256:2010`,
  full-speed, porta 2 da usb0): o `midimon` mostra botões como nota ON/OFF e os knobs como `CC 17 = ..`
  com barra proporcional. Driver em `src/drivers/usb_midi.rs`, programa em `user/src/bin/midimon.rs`.
  Faltam testar MIDImix, KeyStep e os três atrás de um hub real.
  *Lição:* o reset do xHCI desliga o VBUS (que segue o bit PP da porta); o EC4, alimentado pela USB,
  ainda estava iniciando e "aparecia conectado mas não habilitava". Resolvido com 1,5 s de espera
  depois do PP e até 4 resets da porta, com pausa entre eles. Descrição original: driver USB-MIDI. Um programa mostra na tela, ao vivo, cada knob, fader e tecla
  do MIDImix, do EC4 e do KeyStep. É o mais fácil e dá retorno rápido.
- **R2.2 MIDI (saída):** acender os LEDs do MIDImix e mudar o display do EC4 a partir do Pi.
- **R2.3 Áudio:** driver UAC2 para a Quantum ES 2. Primeiro tocar uma senoide, depois gravar das
  entradas.
  *Descritor lido no Pi 500 (2026-11-29, `lsusb`):* Quantum ES 2 = `194f:0609`, **high-speed**, UAC2 2.00,
  clock interno programável (id 7) e também USB-MIDI (já funciona como dispositivo MIDI). **Saída
  (iface 2 alt 1):** 4 canais, PCM 24 bits em 4 B/amostra, endpoint isócrono OUT `0x03` assíncrono
  (pacote até 400 B, 1 por microquadro) + **endpoint de feedback `0x85`** (isócrono IN, 4 B, a cada 1 ms).
  **Entrada (iface 1 alt 1):** 6 canais, 24 bits, isócrono IN `0x83` (até 600 B) com feedback implícito.
  *Alimentação:* a Quantum **não liga numa porta USB-A comum** (nem no Windows); funciona ligando a porta
  **Aux (USB-C)** a uma fonte e o cabo de dados no Pi.
  *Driver (2026-11-29, 1ª etapa, **testado no Pi 500**):* `usb_audio.rs` (decodificador, achar as
  alternativas de reprodução e captura, fila de PCM, estatísticas) + xHCI isócrono em `xhci.rs`
  (`AudioStream`: um TD por microquadro, amostras por pacote seguindo o feedback 16.16, anel de 64 ms
  com ~58 ms adiantados, eventos só a cada 32/8 pacotes; os fluxos começam na 1ª volta da thread USB);
  syscalls `audio_write`/`audio_info` (26/27); comando `audio [seg] [hz]` no shell (e programa
  `audiotest`). Taxa fixa de 48 kHz, saída estéreo copiada nos 2 pares (principal + fones).
  **Resultado:** o clock aceita 48 kHz, o feedback do aparelho lê 6,000 amostras/microquadro estável e a
  senoide **chega à interface** (medidor Main da Quantum acende L e R); não se ouviu som no fone
  (roteamento/volume do painel, não investigado). Erros `14` (ring underrun) raros (2–3 por vários
  minutos); a thread USB às vezes passa de 20 ms entre voltas. **Captura (entrada, 6 canais, EP `0x83`):**
  ligada, com medidor de pico por canal no `audio info`; ainda sem teste com a guitarra. Falta: latência
  baixa (hoje ~58 ms, só para teste), entrada para o programa de usuário, integrar ao nambench/cadeia.
- **R2.4 Juntar tudo:** um sintetizador ou mixer simples. O KeyStep toca notas, o MIDImix controla
  volume e filtros, o som sai pela Quantum.
- **R2.5 Ampligame (FIFINE AmpliGame D6)** ✅ **ícones confirmados no Pi 500 (2026-11-28)**: o
  `deck` mostrou as 15 teclas da página "Inicio" nas posições e orientação certas. O D6 é
  high-speed, 1 interface HID com IN `0x82` (512 B) e OUT `0x01` (512 B); as imagens foram pelo
  endpoint OUT (o `SET_REPORT` não foi necessário). **Teclas também confirmadas**: Reuniao (linha 3,
  coluna 1) trocou de página, Inicio voltou e Chrome só avisou a tecla; o mapa de toques linear do
  projeto Python está certo. *Causa da demora:* o cabo USB-C anterior era só de carga.
  Próximo: dar ações de verdade às teclas no LeanOS (hoje só as de página fazem algo).
  Histórico do desenvolvimento:
  O protocolo veio do projeto Python do usuário (`C:\tmp\d6`, `SPEC.md` + `d6.py`, testado no
  aparelho `3142:0007`; é um clone do Mirabox StreamDock 293S, protocolo v1): relatórios HID de
  512 bytes com `CRT\0\0` + `DIS`/`LIG`/`CONNECT`/`CLE`/`BAT`/`STP`, JPEG 100x100 girado 180°,
  imagens com índice espelhado e toques lineares. Reescrito em Rust, sem Python em tempo de execução:
  `src/drivers/deck_d6.rs` (protocolo, fila de envio, eventos, keepalive de 8 s), escrita em
  endpoints no xHCI (interrupt OUT, ou SET_REPORT se o aparelho não tiver OUT), escolha da
  interface HID pela usage page `0xFFA0`, syscall `deck` e o programa `deck`
  (`user/src/bin/deck.rs`): mostra o layout configurado (1 perfil, 5 páginas) e navega pelas
  teclas de página; as demais ações (apps/atalhos do Windows) só avisam a tecla na tela.
  Os ícones (JPEG) e `layout.rs` foram exportados uma vez do layout do usuário, **sem acentos**
  (`user/deck_assets/`). No QEMU o D6 é simulado (`-Features demo_deck`): confere BAT/JPEG/STP e
  navega entre páginas. Console agora desenha Latin-1 (é, ã, ç).
  *Descritor lido no Windows (hidapi, só leitura):* 1 interface HID, usage page `0xFFA0`/usage 1,
  PID `0007` rev 3.00; relatórios de 512 bytes nos dois sentidos, sem report ID. O Windows não diz
  se há endpoint OUT; o boot do LeanOS mostra isso na linha do D6.
  *Lição do cabo:* com um cabo USB-C só de carga o D6 acende a tela de abertura mas nada enumera
  (nem no Windows). Com um cabo de dados o app da Fifine o reconhece. No Pi 500 ainda sem
  detecção: o boot agora mostra, por porta, conexão/habilitação/energia/**sobrecorrente**/velocidade
  (suspeita: a chave de energia das portas cortando por corrente; a opção `usb_max_current_enable=1`
  do config.txt só se o PORTSC mostrar sobrecorrente e a fonte for de 5 A). Descrição original:
- **R2.5 Ampligame (original):** capturar o protocolo no Windows com **Wireshark + USBPcap** enquanto o software
  oficial troca as imagens, ou procurar projetos open source de decks do mesmo fabricante (muitos
  "clones" de Stream Deck compartilham protocolo). Depois: desenhar ícones, codificar em JPEG e enviar.

- **R2.6 Sistema mono-aplicativo comandado pelo D6** (2026-11-28, testado no QEMU; falta o Pi real):
  o boot abre o menu `home` (`user/src/bin/home.rs`), cujas teclas do D6 lançam os apps; dentro de
  cada app o D6 passa a mostrar os comandos dele, e a tecla **Menu** volta. Navegação só pelo D6
  (teclado só como reserva quando o D6 está ausente). Apps: `calc` (calculadora com 10 dígitos,
  encadeamento, memória, Ans, %, ±, √, x², 1/x, fita; as 15 teclas do D6 são as funções),
  `shot` (screenshot: tira uma foto da tela, mostra a prévia e grava `SCRnnnnn.BMP` 24 bits na
  raiz do cartão), `midimon` (Menu/Pausar/Limpar) e `sh`. Isso exigiu **escrita no SD** (CMD24/25
  em `sdhci.rs`) e **criação de arquivos FAT32** (`fat32.rs`: cadeia de clusters, as duas FATs,
  entrada de diretório, FSInfo). Verificado no QEMU: roteiro simulado do D6 (menu → calc → Menu →
  shot → Capturar → Menu), BMP de 1280x720 aberto num leitor externo com a tela da calculadora,
  FATs idênticas, `12+3*4=` dá 60. Reboot/desligar ficam nas teclas 13/14 do menu (confirmação dupla).
  Pendente no Pi real: D6 no menu, calculadora, gravação do BMP no cartão.
  *Framework de apps (2026-11-29, QEMU ok; falta o Pi real):* tudo que é comum aos apps foi para a
  `ulib`: trait `App` + `app::run` (`user/src/app.rs`: laço, presença do D6, tecla Menu padrão =
  posição 14/`F`, plano B `q`, sleep, fechamento), `ulib::registry` (lista `APPS` do menu) e ícones
  unificados em `user/ui_assets/`. Teclado do menu em hexa (1-5 abrem, `E` reinicia, `F` desliga).
  Guia para apps novos: `user/APPS.md`. Depois: `ulib::text` (`Text<N>`, antes duplicado em calc e sh),
  `ulib::util`, `app::header`/`key_label` (rótulo hexa), `make-ui-icons.py` gera o ícone que falta e
  confere o registro (`--check`), e `scripts/qemu-apps-test.ps1` percorre todos os apps no QEMU
  (roteiro `DEMO_SCRIPT`: menu, calc, shot, midimon, shell) — passa.
  Teclado vale SEMPRE, com ou sem D6 (menu em hexa, `q` volta ao menu, Enter captura, `exit` no shell);
  confirmado no Pi 500 (menu e D6 funcionam juntos). Falta no Pi: screenshot/BMP, midimon, shell, calc.
- **R2.10 Biblioteca gráfica compartilhada (`/lib/gfx`)** (2026-11-29, QEMU ok; falta o Pi real): primeira
  biblioteca **dinâmica** do LeanOS. O kernel carrega o ELF `/lib/<nome>` uma vez (`src/shlib.rs`) e o mapeia
  em cada app que a pede (syscall `lib`, 40): código/constantes = as mesmas páginas na RAM, `.data/.bss`
  privados. `gfx` (`user/lib/gfx.rs`, cliente `ulib::gfx::Gfx`): back buffer 1920x1080, formas, texto 8x8,
  blit, BMP e `present` só das linhas alteradas; modo gráfico da tela principal (`src/gfx.rs`, syscall `gfx`,
  41: o console e a barra de status calam enquanto o dono vive; se ele morre a tela volta). **Só vai ao
  kernel e ao cartão se um app escolhido declarar `//@ usa: gfx`** (`build.rs`, `sd-stage.ps1`, `sd-install.ps1`).
  App de exemplo `gfxdemo` (menu, tecla 7). `qemu-apps-test.ps1` confere carga, mapeamento e os pixels da
  tela capturada (`scripts/check-gfx-screen.py`).
- **R2.10 Pilha de rede TCP/IP compartilhada (`/lib/net`)** (2026-11-29, QEMU ok; sem driver no Pi na época; o driver foi validado depois no Pi 500, pacote #0042, plano `rede` 14/14, ver `docs/UPDATE.md`): para
  apps que querem rede (por exemplo os de modo gráfico). Biblioteca compartilhada `user/lib/net.rs` (smoltcp sem
  heap: ARP, IPv4, ICMP, UDP, TCP, DHCP, DNS), carregada pelo `shlib` como a `/lib/gfx`: só entra no kernel e no
  cartão se um app escolhido declara `//@ usa: net`. O kernel só fornece a placa crua (syscall `nic`, 30; posse
  exclusiva por processo; `src/net`) com o driver virtio-net do QEMU virt; cliente `ulib::net`; exemplo
  `netdemo`. `scripts/qemu-net-test.ps1`: DHCP, GET HTTP num servidor do PC e o gating (passa). Corrigido junto:
  a `mailbox::call` travava no QEMU virt (sem VideoCore), e por isso a `virt` não subia desde o clock do ARM.
  *Pi 500 (2026-11-29, 1ª etapa, **não testada no aparelho**):* driver da Ethernet do RP1 em `src/net/rp1_gem.rs`
  (MAC Cadence GEM em 0x1F_0010_0000, descritores de 64 bits com a janela de DMA 0x10_0000_0000, MDIO, PHY
  BCM54213PE no endereço 1 anunciando só 1000BASE-T full duplex, MAC do firmware pelo mailbox, polling). **Só é
  ligado quando o app de rede abre a placa** (o boot não toca nela) e mostra o diagnóstico na tela (`eth=`).
  Incógnitas, porque o kernel reseta o RP1 no boot: relógio da Ethernet do RP1 (e o do RGMII por velocidade, por
  isso só gigabit), reset do PHY (GPIO do RP1), atrasos RGMII. App `rp1dbg` (fora do menu) lê/escreve registradores
  do RP1 (syscall `nic` 5/6) para descobrir isso. **Falta:** o teste no Pi, a configuração dos relógios do RP1,
  adaptadores USB, TLS/HTTPS, compartilhar a concessão DHCP entre apps.
  **Resultado no Pi 500 (2026-11-29, só com o switch):** a GEM responde (MID 0x70109, relógio do RP1 já ligado); o PHY
  só respondeu depois de pulsar **ETH_RST_N = GPIO 32 do RP1** (o driver faz isso sozinho); PHY BCM54213PE id
  0x600d84a2; **link 1000 Mb/s full** com o switch (BMSR 0x796d, GBSR 0x2800). 
  **Pacote #0042 (2026-12-02, com roteador DHCP): VALIDADO de ponta a ponta no Pi 500** — `RESULTADO rede OK 14/14`:
  DHCP (~7 s, 192.168.1.101/24), tx/rx de quadros, ping no gateway, TCP, UDP, DNS e GET HTTP 200; o roteiro
  `testes/rede/teste.sh` (`netdemo selftest`) roda sozinho. Falta: 10/100 Mb/s (relógio do RGMII), adaptadores USB, TLS.
- **R2.13 Shell e fc mais completos, relógio e testes em fases** (2026-11-30, QEMU ok; falta o Pi real): o shell
  edita no meio da linha (cursor sem apagar no console: SO/SI + `\x10`/`\x11`), tem `>`/`>>` para comandos internos
  (`ulib::redirect`), `jobs`/`wait`/`fg` (`ulib::util::try_wait`) e `date`; relógio por software (`src/clock.rs`,
  syscall `state` ops 4/5, hora guardada em `/state/clock.bin`) e as entradas novas do FAT levam a data/hora.
  O fc marca vários arquivos (Insert/Espaço, `*`) com cópia/mover/apagar em lote e barra de progresso. Convenção
  de teclas dos apps no `user/APPS.md`. `qemu-apps-test.ps1 -Only demo|reboot|virt` roda só uma fase.
  Pendente: RTC de verdade, pipe (`|`) e redirecionar programas de `/bin`.
- **R2.12 Nomes minúsculos e case sensitive, como no Unix** (2026-11-30, QEMU ok; falta o Pi real): o FAT32 do kernel
  lê e grava **nomes longos (VFAT)** (até 255 caracteres, caixa preservada; nomes 8.3 de uma caixa só usam os flags NT
  como o Windows) e compara os nomes **iguais**: `Leia.txt`, `leia.txt` e `LEIA.TXT` são três arquivos. Tudo do SO ficou
  minúsculo: `/bin/<nome>`, `/lib/<nome>`, `/state/<nome>.bin`, `/init.sh`, `/dados`, `scr00001.bmp`, e o initramfs, o
  registro, o estado, as bibliotecas e os scripts de cartão (`sd-stage`, `make-sd-image` com VFAT) seguem a regra. O
  `sd-install` renomeia no cartão o que ainda estiver em maiúsculas (o Windows não distingue a caixa) e apaga o `STATE`
  antigo. O shell ganhou `mkdir`, `touch`, `rm [-r]`, `mv`, `cp` e `write`; o fc mostra e opera nomes longos. Verificação:
  16 testes de host do FAT32 (9 de VFAT), `scripts/fat-check.py` agora valida VFAT (ordem, checksum, apelidos e nomes
  únicos) e o `qemu-apps-test.ps1` confere caixa, nomes longos, `mv`/`cp`/`rm`/`rm -r`. Pendente: gravar no cartão real
  (a migração das maiúsculas acontece no `sd-install`) e adaptar quem ainda usa maiúsculas (plugins `/PLUGINS`, exFAT
  `/dados` e seu up-case).
- **R2.9 Estado dos apps** (2026-11-29, QEMU ok; falta o Pi real): o framework oferece `state_version`/
  `save_state`/`load_state` no trait `App` (`ulib::state`: `StateWriter`/`StateReader`, versão + CRC). O kernel
  guarda o bloco por programa na RAM (`src/state.rs`, syscall `state`, 24) e o menu o grava em `/state/<nome>.bin`
  ao reiniciar/desligar; depois do boot o primeiro `get` lê do cartão. calc, fc, shell e midimon migrados:
  trocar de app pelo menu ou reiniciar não perde calculadora (memória/fita), pastas do fc, histórico do shell.
  `qemu-apps-test.ps1` confere guardar/restaurar na RAM e, num segundo boot com o mesmo cartão, do cartão.
- **R2.8 File Commander (`fc`)** ✅ (2026-11-29, QEMU ok e **confirmado no Pi 500**): gerenciador de arquivos no estilo
  Norton Commander (tecla 6 do menu): dois painéis, ver texto/hex (64 KiB), copiar, mover/renomear,
  criar pasta e apagar, inclusive pastas inteiras (recursivo); D6 (14 teclas + Menu) e teclado (F1-F10).
  Kernel: escrita no FAT32 (`src/fs/fat32.rs`: criar arquivo/pasta em qualquer diretório, apagar,
  mover sem copiar dados, espaço livre), syscall `fs` (23), teclas F1-F10/Home/End/PgUp/PgDn/Del/Ins
  no teclado USB e vídeo reverso no console (SO/SI). Nesta etapa só nomes 8.3 (depois vieram os nomes longos VFAT e o
  relógio por software com data real; entradas VFAT de arquivos movidos ou apagados são removidas junto). Verificação: `scripts/fat-check.py` confere
  o FAT32 (correntes, cruzamentos, perdidos, FSInfo) e o `qemu-apps-test.ps1` roda o roteiro no QEMU.
  Confirmado no Pi 500: painéis, D6/teclado e as operações de escrita no cartão físico funcionam.

- **R2.7 Tons de guitarra: NAM + IR (TONE3000)** (decidido 2026-11-28; **R2.7a ✅ medido no Pi 500**; próximos: R2.7b IR, R2.7c cadeia).
  *Decisão:* em vez de um host de plugins (VST/CLAP, que exigiria `dlopen`, libc e libstdc++, coisas
  que o LeanOS não tem), suportar só as capturas do [TONE3000](https://www.tone3000.com/): modelos
  **NAM** (Neural Amp Modeler, rede neural de amps/pedais) e **IR** (resposta ao impulso de caixas e
  reverbs). Tudo nativo em Rust `no_std`, dentro do kernel/userland. Host CLAP fica como meta distante.
  Referência do formato e da rede: NeuralAmpModelerCore (MIT, C++). Os arquivos entram, no começo,
  copiados para o cartão SD (a API do TONE3000 pede rede + TLS, que o LeanOS ainda não tem; licença
  de cada captura e escopo da API ainda não verificados).
  - **R2.7a Benchmark de NAM ✅ (2026-11-28; resultado final no fim desta seção):** medir quanto da CPU do Pi 500 cada tipo de modelo
    consome, **antes** de desenhar a API de áudio. Isso decide se NAM em tempo real é viável e de
    que tipo.
    - *Modelos a medir* (baixar do TONE3000 um de cada, com o mesmo tipo de fonte, ex. um amp
      high-gain): arquiteturas **WaveNet** (standard, lite, feather, nano), **LSTM** (tamanhos
      variados) e os **A2** citados no site; ver `config.architecture` no `.nam` de cada um.
      Registrar para cada: arquivo, arquitetura, nº de parâmetros, sample rate do modelo.
    - *Modelos reais baixados (2026-11-28, em `models/nam/`, fora do git: licença T3K proíbe
      redistribuir):* Mesa Dual Rectifier (AmalgamAudio) e Marshall JCM800 (flaviospanker). **A1 foi
      descartado (obsoleto)**; só A2. Descoberta: cada `.nam` A2 é um `SlimmableContainer`
      (versão 0.7.0, 48 kHz) com **2 submodelos WaveNet** no mesmo arquivo: **Lite** (`max_value`
      0.5; 3 canais, 1.871 pesos) e **Full** (`max_value` 1; 8 canais, 12.146 pesos). Ambos:
      1 array de 23 camadas, `kernel_sizes` 6 (e 15 em duas), dilatações até 239, LeakyReLU 0,01,
      `layer1x1` ativo, `head1x1` inativo, sem gating, sem FiLM, grupos = 1, campo receptivo
      ~6.347 amostras, `head_scale` por modelo. O inferidor tem de suportar o contêiner e essas
      opções do NAM Core 0.7 (as inativas podem ser rejeitadas com erro claro).
      Estimativa grosseira (a confirmar): Full ~13k MACs/amostra (~0,6 GMAC/s a 48 kHz), Lite ~1,5k.
    - **Feito (2026-11-28):** crate `nam/` (`no_std` + `alloc`): leitor `.nbn`, motor WaveNet em
      blocos, contêiner slimmable (`Nam::set_size`/`select`/`process`); conversor
      `scripts/nam2nbn.py` (.nam → .nbn, com referência numpy independente); 6 testes no PC
      (`cd nam; cargo test --release --target x86_64-pc-windows-msvc`: invariância de bloco, oráculo
      f64, parser, seleção slimmable, modelos reais vs numpy com erro máx ~5e-7) e
      `examples/bench.rs`. *Limite:* a referência segue a minha leitura da spec do NAM Core; não
      foi comparada com o plugin oficial. Referências lidas: NeuralAmpModelerCore (MIT).
      Bench no PC (x86, só indicativo; Full = 8 canais, ~11,8k MACs/amostra): 1ª versão 11–16
      µs/amostra; com pesos em layout "axpy" ~5 µs/amostra (Full), ~1,5–2,3 µs (Lite). Falta
      especializar C/B com const generics e NEON.
    - **Programa `nambench` (2026-11-28, testado no QEMU; falta rodar no Pi 500):**
      `user/src/bin/nambench.rs`, compilado à parte para `aarch64-unknown-none` (hardfloat/NEON;
      `scripts/build.ps1` faz isso e embute no kernel; só ele usa FP, ver nota abaixo). Lê
      `/MESA.NBN` e `/JCM800.NBN` da raiz do cartão (o `sd-install.ps1` copia `models\nam\*.nbn`),
      ou um modelo sintético de mesma forma se não achar. Mede cada chamada com `CNTPCT_EL0`
      (liberado ao EL0 via `CNTKCTL_EL1` no `boot.s`) e imprime mediana, p99 e pior caso, em µs e
      em % do orçamento do bloco, para Lite/Full × blocos de 64/128/256. Argumentos: arquivos e
      `n=NUM` (padrão 1000 chamadas). No QEMU a feature `demo_nambench` roda no lugar do menu
      (`qemu-test.ps1 -Features demo_nambench`); os tempos do QEMU **não valem** (NEON emulado).
      Rodar no Pi: `scripts\build.ps1`, `scripts\sd-install.ps1 -Drive X:`, abrir o shell (tecla 4
      do menu) e digitar `nambench`; tirar screenshot com o app `shot`.
    - **Resultado no Pi 500 real (2026-11-28, 1ª versão do motor: escalar `f32` com layout
      "axpy", sem especialização; contador a 54 MHz = 18,5 ns; 1000 chamadas por linha; Mesa e JCM800
      deram o mesmo):**

      | Submodelo | MACs/amostra | Bloco | Mediana (µs) | Pior caso (µs) | % do orçamento (mediana / pior) |
      |---|---|---|---|---|---|
      | Lite (3 canais) | 1.731 | 64 | 317,9 | 325,1 | 23,8% / 24% |
      | Lite | | 128 | 627,5 | 629,4 | 23,5% / 24% |
      | Lite | | 256 | 1246,7 | 1253,7 | 23,4% / 24% |
      | Full (8 canais) | 11.776 | 64 | 703,1 | 705,4 | 52,7% / 53% |
      | Full | | 128 | 1384,2 | 1391,3 | 51,9% / 52% |
      | Full | | 256 | 2746,3 | 2753,8 | 51,5% / 52% |

      Leitura: tempo **por amostra constante** (Lite ~4,9 µs, Full ~10,8 µs, orçamento 20,8 µs) e
      **sem jitter** (pior caso ≈ mediana, p99 ≈ mediana): é limitado por cálculo, não por cache
      nem escalonador. Lite passa no critério (< 50%); Full fica em ~52% de **1 core**, só 1
      modelo, mono, sem IR: **não passa ainda**. Full roda a ~1,1 GMAC/s, perto de 6% do pico
      NEON do A76 (~19 GMAC/s a 2,4 GHz), então há muito espaço para otimizar. A suspeitar/medir:
      clock real do ARM (o firmware pode estar numa frequência baixa; ler `GET_CLOCK_RATE` pelo
      mailbox), atributos de cache das páginas de usuário, laços com tamanho dinâmico (C/B por
      const generics + NEON explícito, `fmla` por lane) e o custo por MAC do Lite (2,9 ns, pior
      que o do Full, por laços muito curtos).
    - **Otimização NEON (2026-11-28, verificada no QEMU; falta medir no Pi):** canais e bottleneck
      completados com zeros até múltiplo de 4 (Lite 3→4, Full 8); núcleo NEON em
      `nam/src/wavenet.rs` (módulo `neon`) que processa **4 amostras por vez** com `fmla` por
      elemento (cada vetor de pesos é reaproveitado 4×), soma no head e 1×1 também em NEON;
      caminho escalar mantido como referência (`set_force_generic`). Estimativa teórica do Full:
      ~2,6k `fmla`/amostra ≈ 0,5 µs/amostra a 2,4 GHz (hoje 10,8 µs), a confirmar. O `nambench`
      agora (1) compara NEON × escalar no próprio aparelho (erro máx ~4e-7 no QEMU), (2) mede os
      dois caminhos, (3) mede 1 a 4 instâncias do Full em série na mesma thread. Os 6 testes do PC
      cobrem o layout com enchimento. **Ainda não feito:** ler o clock real do ARM (mailbox
      `GET_CLOCK_RATE`) e conferir os atributos de cache das páginas de usuário.
    - **Resultado NEON no Pi 500 (2026-11-28; contador 54 MHz; Mesa = JCM800; verificação NEON ×
      escalar ok no hardware, erro máx ~4e-7):**

      | Caminho | Submodelo | Mediana por bloco de 64 | % do orçamento | µs/amostra |
      |---|---|---|---|---|
      | NEON | Lite (4 canais c/ enchimento) | 182,9 µs | 13,7% | 2,86 |
      | NEON | Full (8 canais) | 479,9 µs | 36,0% | 7,50 |
      | escalar | Lite | 417,3 µs | 31,3% | 6,52 |
      | escalar | Full | 709,6 µs | 53,2% | 11,1 |

      Pior caso ≈ mediana (sem jitter), tempo por amostra igual para blocos de 64/128/256.
      Full em série (bloco 64): 1 = 36%, 2 = 72%, 3 = 108%, 4 = 145% (linear): **no máximo 2
      Full por core** nesta versão. *Ganho do NEON só 1,5× (Full) e 2,3× (Lite), muito abaixo do
      esperado (~10×):* a contagem de instruções do núcleo (136 `fmla` na função do Full, 64 por
      passo de convolução, 4 amostras por vez) prevê ~0,7 µs/amostra, 10× menos que o medido.
      Descartado: cache das páginas de usuário (MAIR 0xFF, write-back, inner shareable) e custo
      fixo por bloco (o tempo por amostra não muda com o tamanho do bloco). Suspeita principal: clock
      do ARM baixo no bare metal. O boot agora imprime "Clock ARM" (atual e máximo, via mailbox) e,
      se estiver abaixo do máximo, pede o máximo; o `nambench` repete a linha no topo.
    - **Clock do ARM (2026-11-28, medido no Pi 500):** o firmware informou **1500 MHz** (máx.
      2400) no bare metal; o kernel pediu o máximo e a resposta foi "ficou 2400 MHz", **mas os tempos
      do benchmark não mudaram em nada** (Full NEON 479,6 µs, igual aos 479,9 de antes). Então ou
      o pedido não tem efeito real, ou o gargalo não é o clock da CPU. Para separar, o `nambench`
      ganhou a **calibração** (cadeia de somas dependentes = GHz efetivos; 8 `fmla` independentes =
      pico NEON em GMAC/s; leitura sequencial NEON de 16 KiB a 4 MiB = banda de L1/L2/L3). Rodar e
      comparar: se o GHz efetivo for 1,5, o pedido de clock não vale (investigar `arm_freq` /
      `arm_boost` no config.txt); se for 2,4 e o pico NEON for ~19 GMAC/s, o gargalo está no
      meu laço (memória/latência), não na CPU.
    - **Calibração no Pi 500 (2026-11-28) e CAUSA da lentidão:** CPU efetiva **2,40 GHz** (o pedido
      de clock funcionou; o `Clock ARM` do boot é 1500 → 2400 MHz) e pico NEON **19,2 GMAC/s** (= 8 ×
      GHz, o teórico). Mas a leitura sequencial NEON deu **3 GB/s para 16 KiB a 4 MiB**, igual no L1 e
      na DRAM. Causa (vista no disassembly): o alvo `aarch64-unknown-none` vem com `+strict-align` e
      o LLVM expande **cada `vld1q_f32`/`vst1q_f32` em `ldrb`/`strb` + shifts + `str`/`ldr q` pela
      pilha**; o código não era limitado por clock nem por cache, e sim por essas cargas de bytes.
      Correção: `rustflags = ["-C", "target-feature=-strict-align"]` em `[target.aarch64-unknown-none]`
      no `.cargo/config.toml` (só o `nambench`; o kernel softfloat segue com strict-align; programas de
      usuário rodam com MMU e cache ligados, onde acesso desalinhado a memória Normal é permitido).
      Efeito: `ldrb` no binário 5.571 → 255, binário 33,9k → 17,1k instruções. **Aviso do rustc:**
      `strict-align` como `-Ctarget-feature` é "unstable... will become a hard error"
      (rust-lang/rust#162235): se quebrar numa versão futura, usar alvo customizado/nightly ou
      alinhar os dados e usar `ptr.read` alinhado.
    - **RESULTADO FINAL R2.7a, medido no Pi 500 (2026-11-28; CPU a 2,40 GHz, Mesa = JCM800,
      verificação NEON × escalar `ok`, erro máx ~4e-7):** com `-strict-align` a leitura sequencial NEON
      foi de 3 GB/s para **21,8 / 20,0 / 18,3 / 15,9 GB/s** (16K/128K/1M/4M) e o NEON ficou
      **6,5× a 8,2× mais rápido que antes**.

      | NEON | Bloco | Mediana | Pior caso | % do orçamento (mediana / pior) | µs/amostra |
      |---|---|---|---|---|---|
      | **Full** (8 canais) | 64 | 74,1 µs | 75,9 µs | **5,6% / 5,7%** | 1,16 |
      | Full | 128 | 125,1 µs | 127,0 µs | 4,7% / 4,8% | 0,98 |
      | Full | 256 | 226,0 µs | 228,0 µs | 4,2% / 4,3% | 0,88 |
      | **Lite** (4 c/ enchimento) | 64 | 28,2 µs | 30,2 µs | 2,1% / 2,3% | 0,44 |
      | Lite | 256 | 76,5 µs | 183,8 µs | 1,4% / 3,4% | 0,30 |

      (Lite a 128 deu 107 µs: o Lite é dominado por custo fixo por bloco, ver abaixo.) Escalar,
      por comparação: Full 436 µs (32,7%) e Lite 382 µs (28,6%) no bloco de 64.
      **Várias instâncias do Full em série, bloco 64: 1 = 5,5%, 2 = 11,2%, 3 = 16,9%, 4 = 22,6%**
      (pior caso 23%): custo linear de ~5,6% de um core por Full, ou seja, **dezenas de NAM por core**
      e ainda sobram 3 cores. **Critério (pior caso < 50% do orçamento): atendido com folga.**
      Decisão: o LeanOS suporta **NAM A2 (WaveNet, Lite e Full)**; A1 descartado (obsoleto);
      LSTM/AIDA-X não medidos (só se algum dia fizerem falta).
      Pendências de otimização (não bloqueiam): (1) custo fixo por bloco: `finish_block` copia o
      histórico inteiro (~200 KB no Full, 100 KB no Lite) com `memmove` da libcore (compilada com
      strict-align, lenta); trocar por buffer circular ou avançar o ponteiro, o que ajuda blocos
      pequenos (latência de 32/64 amostras); (2) buffers alinhados em 16 bytes (hoje a leitura
      chega a 22 GB/s no L1, longe dos ~76 teóricos); (3) salvar v0–v31 no contexto de tarefa antes
      de usar FP em mais de uma tarefa (R2.7c); (4) o aviso do `rustc` sobre `-strict-align`.
    - **Salvar FP/NEON no contexto (2026-11-29) ✅ no QEMU, falta o Pi:** `src/arch/fp.s`
      (`fp_save`/`fp_restore`: q0–q31 + FPCR + FPSR, 528 B por processo) e `Thread.fp` em
      `src/task/mod.rs`; `Scheduler::switch` salva o FP de quem sai e restaura o de quem entra, sob a
      trava do escalonador, com o estado pré-alocado no `spawn_user` (nunca aloca dentro da
      interrupção). Confirmado no disassembly que o kernel softfloat não usa v0–v31 além dessas duas
      rotinas. O assembler do alvo softfloat exige `.arch_extension fp` e `.arch_extension simd`, e
      `stp x,x` aceita deslocamento só até 504 (usar `str`/`ldr` para FPCR/FPSR em +512/+520).
      **Teste `nambench fpcheck`:** N processos (até 8, mais que os 4 cores, com migração entre cores)
      fazem 16 milhões de somas exatas em 8 acumuladores NEON e conferem no fim. **Com** o salvamento:
      8/8 ok. **Sem** ele (controle): 8/8 `REGISTRADOR CORROMPIDO` (valores 16777216 ou trocados entre
      processos). Também roda no fim do `nambench` padrão (tecla 5).
      **Pendência aberta (não é o FP):** no teste de 16 Full em paralelo (`par_test`) a soma de
      verificação das saídas do modelo difere da referência em alguns processos, por poucos bits
      (somas na mesma faixa, não lixo), mesmo com o FP íntegro; e dentro do mesmo processo às vezes
      repete e às vezes não. Todos carregaram o modelo do arquivo (nada sintético). Causa desconhecida
      (suspeitas: dependência de algo que varia com a carga; leitura fora dos limites; coerência de
      memória entre cores). Próximo passo: modo que roda a mesma passagem duas vezes no mesmo
      processo e mostra a primeira chamada/amostra que diverge e o tamanho da diferença.
    - **SUBTENSÃO no Pi 500 (2026-11-29) — medidas a 1,0 GHz NÃO valem:** numa rodada o `nambench`
      mediu `CPU efetiva 1.00 GHz`/`NEON 8.0 GMAC/s` (nas rodadas boas: 2,40 GHz/19,2) e o Pi
      **desligou** ao começar a configuração com 2 processos da varredura. O kernel passou a ler do
      firmware (mailbox: `GET_TEMPERATURE` 0x30006, `GET_CLOCK_RATE_MEASURED` 0x30047,
      `GET_THROTTLED` 0x30046) e a mostrar na linha `Firmware` do `sysinfo` e nas linhas `firmware:`
      do `nambench`. Resultado: **`0x50005` = subtensão agora + estrangulado agora + subtensão já
      ocorreu + estrangulamento já ocorreu, ARM medido 1000 MHz, temperatura 37,8–38,9 °C**, já na
      primeira linha, com o Pi ocioso. Logo: **não é térmico, é a alimentação** (fonte ou cabo que
      não entrega 5 V/5 A, ou carga de USB demais: o kernel liga o VBUS das portas de trás). O
      `config.txt` não tem opção de corrente/frequência/tensão. `nambench` agora detecta `SUBTENSAO
      agora` e pula a varredura e o teste de registradores com vários cores, avisando. Ação: usar a fonte
      oficial de 27 W com cabo de 5 A, desligar dispositivos USB para testar, e só então repetir; os
      números válidos continuam sendo os de 2,40 GHz acima.
    - **Escala em paralelo no Pi 500, com a fonte oficial (2026-11-29; firmware: 38–43 °C, ARM
      medido 2400 MHz, sem estrangulamento; calibração 2,40 GHz / 19,2 GMAC/s; leitura
      22,5/20,5/18,7/16,4 GB/s; Lite 27,7 µs = 2,1%, Full 73,2 µs = 5,5% no bloco 64; somas
      `iguais` em todas as configurações; registradores NEON íntegros em 4 processos):**

      | Processos × Full | Total | Mediana do processo mais lento | % do orçamento |
      |---|---|---|---|
      | 1 × 4 | 4 | 298 µs | 22,4% |
      | 2 × 4 | 8 | 298 µs | 22,3% |
      | 4 × 1 | 4 | 73 µs | 5,5% |
      | 4 × 2 | 8 | 1449 µs | **108,7%** |
      | 4 × 4 | 16 | 3893 µs | **292%** |

      Leitura: escala **perfeitamente** com 2 cores × 4 Full e com 4 cores × 1 Full (cada processo
      tão rápido quanto sozinho), mas **desaba** (10 a 13×) com 4 processos de ≥ 2 Full. Não é CPU
      (pico NEON e clock ok) nem FP (íntegro). Hipótese (NÃO confirmada): contenção no sistema de
      memória quando 4 cores têm ~600 KB–1,2 MB cada (L2 de 512 KB por core, L3 compartilhado):
      cada instância relia ~660 KB de pesos por chamada (4 amostras por passada) e copiava ~200 KB
      de histórico por bloco. **Mudança feita (2026-11-29, falta medir no Pi):** janela deslizante
      (`RING_BLOCKS = 8` em `nam/src/wavenet.rs`): o histórico só é copiado a cada 8 blocos, não a
      cada bloco (−94% do tráfego do `memmove`). 7 testes no PC (inclui `many_window_rebases_match_oracle`)
      e NEON × escalar sobre 6000 amostras no QEMU (cruza o fim da janela). Próximos passos se ainda
      colapsar: bloquear 8 amostras por passada de pesos (metade do tráfego de pesos), compartilhar
      os pesos entre instâncias do mesmo modelo, e mapear o precipício com mais configurações
      (3×2, 2×3, 3×3...).
    - **Resultado da janela = 8 blocos no Pi 500 (2026-11-29, fonte oficial, sem estrangulamento):**
      **melhorou** o que tinha muito tráfego de cópia: Full no bloco 64 73 → **53 µs** (4,0%), Lite
      28 → **17 µs**, 4 Full em série 298 → **242 µs**, 1×4 298 → 221 µs, 4×2 1449 → 814 µs, 4×4
      3893 → 1867 µs. **Piorou** os que eram perfeitos: **4×1 73 → 260 µs** e 2×4 298 → 532 µs.
      Leitura: a janela de 8 blocos inflou cada instância de ~300 KB para ~580 KB (a janela tem
      `hist + 8×64` linhas **em cada uma das 23 camadas**), passando dos 512 KB de L2 por core; com
      os 4 cores disputando o L3, o custo explode. Há dois efeitos opostos (tráfego da cópia ×
      tamanho do conjunto de trabalho). **Experimento montado:** o `nambench` agora varre a janela
      em {1, 2, 4, 8} blocos × {4×1, 2×4, 4×2, 4×4} (`Nam::new_with_ring`, token `ring=N`; heap de
      56 MiB). Ideias para o ponto ideal: janela por camada proporcional ao seu histórico (as
      camadas de dilatação pequena quase não precisam de janela), histórico em f16, e compartilhar
      os pesos entre instâncias do mesmo modelo.
    - **Varredura da janela no Pi 500 (2026-11-29; mediana do processo mais lento, bloco 64, % do
      orçamento de 1333 µs; somas `iguais`, FP íntegro, firmware limpo):**

      | Janela | 4×1 | 2×4 | 4×2 | 4×4 |
      |---|---|---|---|---|
      | 1 (copia todo bloco) | 72,9 µs (5,5%) | 297,9 (22,3%) | 1521 (114%) | 3862 (290%) |
      | 2 | 73,5 (5,5%) | 308 (23,1%) | 1120 (84%) | 2647 (199%) |
      | **4** | **70,0 (5,2%)** | 391,5 (29,4%) | 905 (67,9%) | 2003 (150%) |
      | 8 | 252 (18,9%) | 506 (38,0%) | 801 (60,1%) | 1857 (139%) |

      Conclusões: **janela 4 é o melhor compromisso** (mantém o 4×1 perfeito e quase metade do custo
      nos casos pesados), e passou a ser o padrão (`RING_BLOCKS = 4`). Com janela 8 o 4×1 desaba
      (a instância passa de 512 KB de L2). **Usar mais cores não ajuda:** os mesmos 8 Full custam
      22–29% em 2 cores (2×4) e 68% em 4 cores (4×2); 16 Full em 4 cores (4×4) não cabem em nenhuma
      janela (≥ 139%). Modelo mental: cada core precisa de um conjunto de trabalho ≲ 512 KB (L2) e
      mais de ~2 cores brigando pelo L3 degrada tudo. **8 Full em tempo real: sim** (2×4 = 22%;
      4×2 = 68% é apertado). Mono, só NAM, sem IR/efeitos. "% do orçamento" = tempo de cálculo ÷ tempo
      do bloco (64/48000 s = 1,333 ms) **em um core**, não capacidade total do chip (18% de um core
      ≈ 4,5% dos 4 cores). **Próxima medição montada (gravada no cartão, aguardando o Pi):** a
      varredura agora roda janelas {1, 2, 4} × {4×1, 2×4, 3×4, 1×8, 2×8}, para decidir se
      **16 Full em 2 cores (2×8)** cabem (estimativa linear ≈ 44%; não medido).
    - **Resultado dessa medição (Pi 500, 2026-11-29, firmware limpo 39–46 °C / 2400 MHz, somas
      `iguais`, FP íntegro; mediana do processo mais lento, % do orçamento de 1333 µs):**

      | Config (processos × Full = total) | Janela 1 | Janela 2 | Janela 4 |
      |---|---|---|---|
      | 4 × 1 = 4 | 73,3 µs (5,5%) | 73,6 (5,5%) | 68,4 (5,1%) |
      | 2 × 4 = 8 | **298 (22,4%)** | **299,6 (22,5%)** | 385 (28,9%) |
      | 1 × 8 = 8 (em série, 1 core) | 628 (47,1%) | 741 (55,6%) | 640 (48,0%) |
      | 3 × 4 = 12 | 1060 (79,5%) | 921 (69,1%) | 1105 (82,9%) |
      | 2 × 8 = 16 | 2616 (196%) | 2042 (153%) | 1828 (137%) |

      **16 Full NÃO cabem** com este motor (2×8 ≥ 137% em qualquer janela; a estimativa linear de
      ~44% errou por 3–4×). **8 Full cabem com folga em 2 cores (2×4 = 22%)**; em 1 core ficam em
      47–56% (no limite); 12 Full (3×4) em 69–83% (apertado demais). Nenhuma janela vence em tudo:
      para o que cabe (até 2 cores × 4 Full) as janelas 1–2 são melhores (22% contra 29%); a janela 4
      só ajuda nos casos que não cabem. **Padrão passou a `RING_BLOCKS = 2`.** O custo por Full
      cresce com o conjunto de trabalho total (1×4 = 55 µs/Full, 1×8 = 79 µs/Full, 2×8 = 130+
      µs/Full): o gargalo é o sistema de memória, não a CPU. **Para chegar a 16 Full:** reduzir o
      conjunto de trabalho por instância (histórico em f16 corta o maior pedaço, ~200 KB dos
      ~300 KB), compartilhar pesos entre instâncias do mesmo modelo, ou misturar com Lite (cerca
      de 3× mais barato e menor).
    - **DECISÃO (2026-11-29): a meta do R2.7 é 8 NAM Full em tempo real** (2 cores × 4 Full = 22% do
      orçamento por core, com folga para IR, EQ e o resto da cadeia; sobram 2 cores). 16 Full ficam
      fora do escopo por ora; histórico em f16 e compartilhamento de pesos ficam como ideias futuras
      (ver acima). Janela padrão 2 blocos. Próximas fases do R2.7: IR (R2.7b) e cadeia (R2.7c).
    - **Tecla 5 do menu (2026-11-28):** o `nambench` virou o app "NAM bench" (tecla 5 do D6, `5` no
      teclado); ícone gerado por `scripts/make-ui-icons.py`; sem argumentos mede só o Mesa; no
      fim mantém o resultado na tela até apertar Menu no D6 (ou `q`); `nowait` desliga a espera
      (usado pelo `demo_nambench`). Depois de fechar, o `screenshot` (tecla 2) captura o resultado.
    - **Nota FP:** `boot.s` já liga `CPACR_EL1.FPEN`, mas o **TrapFrame não salva v0–v31**: só pode
      haver 1 tarefa usando FP por vez (ok para o benchmark; para a cadeia de áudio R2.7c é preciso
      salvar/restaurar FP no contexto). Por isso só o `nambench` é hardfloat.
    - *Como medir:* primeiro um **inferidor de referência** em `f32` escalar, depois com NEON.
      Processar blocos de 64/128/256 amostras a 48 kHz (e 44,1 kHz) com um sinal sintético, lendo
      o contador de ciclos (`CNTPCT_EL0`) em volta de cada bloco.
      Medir média, **pior caso** (p99/máx.) e uso em % do orçamento de tempo do bloco (bloco de N
      amostras = N/48000 s). Em um core dedicado e com todos os cores ocupados.
    - *Critério de sucesso:* pior caso < 50% do orçamento do bloco (sobra para IR, EQ e o resto da
      cadeia). Em 1 core, e depois quantos modelos cabem em paralelo.
    - *Validação de correção:* comparar a saída com a do NeuralAmpModelerCore no PC (mesmo arquivo
      de entrada); erro máximo pequeno (ex. < 1e-4).
    - *Entrega:* tabela modelo × (média, pior caso, % do orçamento) no PLAN, e decisão de quais tipos
      de NAM o LeanOS suporta.
  - **R2.7b Convolução de IR (2026-11-29; implementada e testada no PC/QEMU; falta medir no Pi):**
    - `nam/src/conv.rs` (`no_std` + `alloc`, sem libm): **convolução por partições uniformes com FFT**
      (overlap-save). Bloco `b` = 64 (o mesmo do NAM), IR cortada em `ceil(len/b)` partições, cada uma
      transformada uma vez (FFT real de 2b pontos feita com FFT complexa de b pontos + passo de
      desembaralhar; tabelas de seno/cosseno em f64 por série de Taylor). A cada bloco: 1 FFT da
      entrada, `p` produtos complexos acumulados na linha de atraso em frequência, 1 FFT inversa.
      **Latência zero** além do bloco. Espectros com partes real/imaginária separadas e bins
      completados até múltiplo de 4 (o laço `mac` vetoriza em NEON: confirmado no disassembly,
      4 `fmul` + `fsub` + 3 `fadd` em 4 lanes). API: `Convolver::new(ir, b)`, `process_block`,
      `process` (múltiplo de `b`), `reset`, `partitions`, `taps`, `memory_bytes`.
    - **`scripts/ir2nbi.py`** (só `numpy`): WAV (PCM 8/16/24/32, float 32/64, EXTENSIBLE) →
      mono (média dos canais) → reamostra para 48 kHz (sinc de Hann) → corta silêncio do final
      (< −80 dB) → limita a `--max-ms` (padrão 2000) com fade de 5 ms → `.nbi` (`"NAMI"`, versão 1,
      taxa, n, f32[n]). `--ref DIR` gera referência numpy; `--selftest` confere os 3 formatos
      (energia 0,989 preservada; seno de 1 kHz reamostrado com erro 9e-7).
    - **Testes (`nam/tests/conv.rs`, 10, todos ok):** IR em delta atrasa a entrada; contra a
      convolução direta em f64 para IRs de 1 a 20.000 amostras; blocos de 4 a 512; bloco a bloco =
      tudo de uma vez; reset; silêncio/IR zero; parser `.nbi`; e **IRs de verdade**: WAV sintético de
      44,1 kHz/24 bits → conversor → `Ir::parse` → `Convolver` contra o numpy (erro máx 1,7e-6 para
      2880 taps, 7,6e-6 para 57.600 taps).
    - **`nambench` (padrão, tecla 5) agora mede:** custo da IR por bloco de 64 para 1152, 2400, 9600,
      48.000 e 96.000 taps (0,024 a 2 s), e **cadeias NAM Full + IR de caixa de 2400 taps** em
      1×1, 1×4, 2×4 (**as 8 cadeias da meta**) e 4×2 processos. A varredura da janela do NAM ficou atrás
      do token `sweep`. Usa IRs sintéticas (ruído com decaimento); falta validar com IRs reais.
    - **Limitações conhecidas / próximos passos:** partição uniforme de 64 faz o custo crescer
      linearmente com o tamanho da IR (reverbs de 1–2 s ficam caros; a saída é partição **não
      uniforme**: partições pequenas no começo e grandes depois). Memória: ~0,83 KB por 64 amostras
      de IR (espectros + linha de atraso); 1,2 s ≈ 0,9 MB por instância, mais a pressão de cache já
      vista no NAM. IR estéreo hoje vira mono. Ainda sem arquivo `.nbi` no cartão (o `nambench`
      não lê `/CAB.NBI`): precisa de uma IR real da TONE3000 (licença T3K, não redistribuir).
    - **RESULTADO no Pi 500 (2026-11-29; firmware 39–44 °C / 2400 MHz / sem estrangulamento; somas
      `iguais`; FP íntegro; IRs sintéticas; bloco 64; orçamento 1333 µs):**

      | IR | Partições | Memória | Mediana | Pior | % orçamento (med / pior) |
      |---|---|---|---|---|---|
      | 1152 taps (24 ms) | 18 | 19 KB | 3,8 µs | 3,9 | 0,3% / 0,3% |
      | **2400 taps (50 ms, caixa)** | 38 | 40 KB | **5,0 µs** | 5,0 | **0,4% / 0,4%** |
      | 9600 taps (200 ms) | 150 | 159 KB | 10,4 µs | 12,7 | 0,8% / 1,0% |
      | 48.000 taps (1 s) | 750 | 796 KB | 48,8 µs | 51,9 | 3,7% / 3,9% |
      | **96.000 taps (2 s, sala)** | 1500 | 1593 KB | **80,9 µs** | 84,6 | **6,1% / 6,3%** |

      **Cadeias NAM Full + IR de caixa (2400 taps):** 1×1 = 78 µs (5,9%); 1×4 = 320 µs (24,0%);
      **2×4 = 8 cadeias = 359 µs (26,9%)**; 4×2 = 1167 µs (87,5%). **A meta de 8 cadeias
      (NAM Full + IR de caixa) em tempo real está cumprida** com 2 cores a ~27% cada (4 cores: 87%,
      de novo pior; usar 2 cores). Conclusões: **a convolução uniforme de 64 já basta** — uma caixa
      custa 0,4% e uma sala de **2 s custa só 6,1%** do orçamento, então a partição **não uniforme não é
      necessária** por ora. Pendente: validar com IRs reais da TONE3000; medir a cadeia completa
      (gate → NAM → IR → EQ/volume, mais uma sala em barramento) com a IR de 2 s dentro das
      cadeias do 2×4 (cada convolver de 2 s ocupa 1,6 MB: a pressão de cache pode subir); e o
      áudio de verdade depende do R2.3 (USB Audio da Quantum ES 2).
  - **R2.7c Cadeia de efeitos (2026-11-29; implementada e testada no PC; falta medir no Pi):**
    gate → NAM → IR de caixa → EQ → (sala em paralelo) → volume. O controle pelo MIDImix/D6 e o áudio
    de verdade dependem de R2.3 (áudio pela Quantum ES 2).
    - `nam/src/fx.rs` (`no_std`, sem libm: `exp`, `sqrt` e seno/cosseno próprios em f64, só na
      configuração): **`Gate`** (detector de pico de 8 ms, histerese, hold, ataque/release e piso em
      dB), **`Eq`** (fila de biquads do "Audio EQ Cookbook": passa-altas, passa-baixas, prateleiras
      grave/agudo e pico; forma transposta II), **`Gain`** (ganho com rampa de 1 polo, sem clique;
      `snap` vai direto ao alvo) e `db_to_lin`.
    - `nam/src/chain.rs`: **`Chain`** mono, em blocos de 64, latência zero além do bloco: ganho de
      entrada → gate → NAM → caixa (`Convolver`) → EQ → sala em paralelo (IR normalizada a norma L2 = 1,
      misturada em dB) → volume. `set_gate/cab/eq/room/volume_db/input_gain_db`, `reset` (zera estados e
      leva os ganhos aos alvos), `ir_memory_bytes`.
    - **11 testes** (`nam/tests/chain.rs`, todos ok): EQ atinge o ganho de projeto (pico ±6/9 dB,
      passa-altas/baixas, prateleiras longe do canto), gate passa sinal alto e fecha em ruído baixo,
      volume sem clique, **cadeia reta = NAM sozinho (idêntica bit a bit)**, cadeia com caixa = convolução
      direta em f64 do NAM, volume −6 dB = metade, sala em paralelo = seco × (1 + mix), cadeia completa
      repete após `reset`. Total do crate: 28 testes.
    - **IRs reais baixadas (2026-11-29, T3K, em `models/ir/`, fora do git):** caixa "Mesa Oversized 4x12 V30"
      (3 IRs a 48 kHz mono: 16 ms, 15 ms e **82 ms "5150 Power"**, que traz o amp de potência
      embutido) e reverb "Plate Reverb 1964" (2 IRs **estéreo de 15 s**: Plate Large a 96 kHz e Plate
      Medium a 44,1 kHz). Convertidas com `ir2nbi.py` (`cab.nbi` 3960 taps; `room.nbi` 2 s = 96.000
      taps a partir do Plate Large; `room4s.nbi` 4 s do Plate Medium) e validadas contra o numpy
      (erro máx 1,1e-6 e 1,5e-5 com pico 55; a placa precisa de nível de mistura: a IR não é
      normalizada). `sd-stage.ps1` e `make-sd-image.ps1` copiam `models\ir\*.nbi` para a raiz do cartão.
    - **`nambench` (padrão, tecla 5):** IR por tamanho + **8 cadeias COMPLETAS com IR real**, cada uma
      com a sua (gate, NAM Full, caixa de 3960 taps, EQ de 4 bandas, volume), em 1×1, 2×4 e 4×2 e em
      três modos: **A** só caixa, **B** sala de 2 s própria em cada cadeia, **C** uma sala por processo
      (alimentada pela soma das cadeias). As tabelas do NAM e as cadeias sintéticas ficaram atrás de `full`.
    - **RESULTADO no Pi 500 (2026-11-29; firmware 37–45 °C / 2400 MHz / sem estrangulamento; somas
      `iguais`; FP íntegro; IRs REAIS: caixa Mesa Oversized 3960 taps = 82 ms, sala Plate Large 2 s;
      bloco 64; orçamento 1333 µs; mediana do processo mais lento):**

      | Modo | 1×1 | **2×4 = 8 cadeias** | 4×2 = 8 cadeias |
      |---|---|---|---|
      | **A: gate + NAM Full + caixa + EQ + volume** | 81,6 µs (6,1%) | **553 µs (41,5%)** | 1280 µs (96,0%) |
      | B: A + sala de 2 s própria em cada cadeia | 162 µs (12,2%) | 3866 µs (289,9%) | 5445 µs (408%) |
      | C: A + uma sala de 2 s por processo (soma das cadeias) | 164 µs (12,3%) | 1585 µs (118,9%) | 3355 µs (251,6%) |

      **Meta cumprida para o modo A: 8 NAM Full, cada um com a sua IR de caixa real, mais gate, EQ e volume, a
      41,5% do orçamento por core em 2 cores** (4 cores: 96%, de novo pior). **Com sala de 2 s não cabe:** nem
      uma por cadeia (290%) nem uma por processo (119%). Em 1×1 a sala custa os ~82 µs esperados (8,2→12,3%), mas
      com 4 cadeias por processo o espectro da sala (1,6 MB lido/escrito a cada bloco) **vara o L2 e
      polui o cache do NAM**, e o custo dispara além da soma (553 + 82 → 1585 µs). Em 2×4 a cadeia A também
      ficou mais cara que a sintética (553 contra 359 µs): caixa mais longa (63 partições), EQ, gate e
      mais memória. **Próximos passos para a sala:** convolução **não uniforme** (partições de 64
      no início e blocos grandes na cauda, o que reduz ~10× o tráfego por bloco), espectros em f16,
      sala mais curta (≤ 0,5 s) ou reverb a meia taxa (24 kHz); e medir a combinação com a caixa longa.
      O ganho de entrada, o gate e o volume não pesam (todos juntos < 3 µs por cadeia).
    - **Sala não uniforme: `LongConvolver` (2026-11-29; implementada, 16 testes de convolução ok no PC;
      falta medir no Pi):** cabeça uniforme (as primeiras 16 partições de 64 = 1024 taps) + etapa de
      partições de 256 (8 partições, taps 1024–3072) + etapa de partições de 1024 (o resto). Cada etapa
      maior calcula **uma vez a cada `m` amostras** (a de 1024: a cada 16 blocos), com o acúmulo
      `Y_{k+1} = Σ H_p · G_{k+1−q−p}` espalhado pelas chamadas do período anterior (as partições da
      etapa começam em `q·m` com `q ≥ 2`, então todos os quadros de entrada já existem um período
      antes): na fronteira só sobram **uma FFT direta e uma inversa** (pico previsto ~25–40 µs a cada
      16 blocos). Latência zero, igual ao uniforme. Para 96.000 taps são ~125 partições em vez de 1500
      (≈ 13× menos multiplicações complexas por bloco, e o espectro de 1,6 MB passa a ser tocado a cada
      16 blocos, não a cada bloco). Testes: IR em delta em todos os atrasos de fronteira (0, 63–65, 255,
      256, 1023–1025, 1279, 1280, 3071–3073, 4095, 4096, 5000, 8000), convolução direta em f64 de 1 a
      20.000 amostras, igual ao convolver uniforme numa sala de 2 s (erro < 2e-4 do pico), blocos de 32 e
      128, bloco a bloco = tudo de uma vez, reset. `Chain::set_room`, o modo B/C do `nambench` e a tabela de IR
      (agora **uniforme × não uniforme, com pior caso**) usam o novo convolver. Itens a medir no Pi: custo
      da sala de 2 s, o **pior caso** (picos nas fronteiras) e as cadeias B/C em 2×4.
    - **RESULTADO da sala não uniforme no Pi 500 (2026-11-29; firmware 38–50 °C / 2400 MHz / sem
      estrangulamento; somas `iguais`; FP íntegro; IRs reais; orçamento 1333 µs; mediana / pior em µs):**

      | IR por bloco de 64 | Uniforme | **Não uniforme** |
      |---|---|---|
      | 2400 taps (50 ms) | 4,7 / 4,8 (0,4%) | 4,3 / 20,1 (0,3%) |
      | 9600 taps (200 ms) | 11,9 / 13,6 (0,9%) | 5,1 / 86,3 (0,4%) |
      | 48.000 taps (1 s) | 48,7 / 51,9 (3,7%) | 7,0 / 87,4 (0,5%) |
      | **96.000 taps (2 s)** | 94,9 / 98,6 (7,1%) | **9,4 / 88,2 (0,7% / 6,6%)** |

      **A mediana cai 10×** (sala de 2 s: 95 → 9,4 µs); o **pior caso é ~88 µs**, o pico da fronteira da
      etapa de 1024 (uma FFT direta e uma inversa a cada 16 blocos), igual ao custo médio do uniforme mas
      só de vez em quando (6,6% do orçamento).

      | Cadeia completa (caixa 3960 taps + sala 2 s) | 1×1 | **2×4 = 8 cadeias** | 4×2 |
      |---|---|---|---|
      | A: gate + NAM + caixa + EQ + volume | 82,0 / 83,0 (6,2%) | 452 / 1071 (33,9% / 80,4%) | 1315 / 2067 (98,6% / 155%) |
      | B: A + sala própria por cadeia | 92,3 / 171,9 (6,9% / 12,9%) | 1034 / 2102 (77,6% / 157,7%) | 1832 / 3110 (137% / 233%) |
      | **C: A + uma sala por processo** | 92,4 / 172,5 (6,9% / 12,9%) | **609,6 / 1065,6 (45,7% / 79,9%)** | 1632 / 2500 (122% / 188%) |

      **O modo C cabe:** 8 NAM Full, cada um com a sua IR de caixa real, mais uma sala de 2 s por processo
      (alimentada pela soma das cadeias), a **45,7% da mediana** em 2 cores (antes, com sala uniforme,
      119%): a convolução não uniforme resolveu a sala. O modo B (sala própria em cada cadeia) continua
      não cabendo (pior 157,7%); em 4 cores é sempre pior (usar 2 cores).
      **Achado novo (pior caso):** com 2 processos o pior caso é **2–2,4× a mediana mesmo sem sala** (A 2×4:
      452 → 1071 µs; C 2×4: 610 → 1066 µs), enquanto 1×1 quase não tem jitter (82 / 83). As medições
      anteriores do NAM mostravam só a mediana, então esse jitter nunca tinha aparecido. A hipótese (não
      confirmada) é a interferência de threads periódicas do kernel/UI (barra de status a 1 Hz, varredura
      USB, ticks) que o escalonador round-robin, sem afinidade nem prioridade, deixa rodar nos cores de
      áudio. **O critério antigo (pior caso < 50%) NÃO é atendido em 2×4** (pior ≈ 80%): para áudio
      sem estouro é preciso **reservar cores para o áudio** (afinidade/prioridade no escalonador,
      item "tempo real suave" dos pré-requisitos do R2) e medir de novo; o resto do R2.7 está cumprido.
    - **Reserva de cores para o áudio (2026-11-29; medido no Pi 500, 2,4 GHz, sem estrangulamento):**
      syscall `rt(on)` (`SYS_RT` = 25, `ulib::rt`): com ao menos uma thread rt viva e 4 cores, os cores 2 e 3
      só rodam threads rt e o resto do sistema fica nos cores 0 e 1 (a thread migra na hora; as threads
      ociosas ficam isentas). O nambench compara RT=não/sim em 2×4 (1000 blocos, mediana / pior, % do orçamento):

      | modo (2×4 = 8 NAM Full) | RT=não | RT=sim |
      |---|---|---|
      | A: só caixa | 399 / 1141 µs (29,9% / 85,6%) | 451 / 749 µs (33,8% / 56,2%) |
      | C: caixa + sala por processo | 572 / 1056 µs (42,9% / 79,2%) | 569 / 1006 µs (42,7% / 75,5%) |

      Com RT, 1×1 fica em ~82–92 / 175 µs (A 82/82,5; B 92/175; C 92/174). B 2×4 segue inviável (1025 / 2000 µs =
      76,9% / 150%). **4 processos × 2 em 2 cores reservados dá pior caso de ~10 ms** (7,7× o orçamento): é a
      fatia de tempo do round-robin com mais processos que cores; nunca usar mais processos de áudio que cores.
      **Conclusão:** a reserva ajuda bastante no modo A (pior caso 85,6% → 56,2%) mas quase nada no modo C
      (79,2% → 75,5%); a hipótese de threads do kernel/UI nos cores de áudio explica só uma parte. O jitter
      restante (~1 ms em cima de 0,57 ms) deve vir de contenção de memória/L3 entre os cores e das
      interrupções de timer; fica como ponto de atenção para o R2.3 (se o áudio USB estourar, fazer os
      blocos em processamento por thread com buffer de 2 blocos). **Fechamento do R2.7:** o alvo "8 NAM Full,
      cada um com a sua caixa + sala de 2 s" roda no modo C com RT em 2 cores, com **pior caso 75,5% (< 100%)
      em 1000 blocos** (≈1,3 s): cabe, mas com folga menor que os 50% planejados, e 1000 blocos é pouco para
      afirmar zero estouros: repetir com mais blocos (`n=20000`) antes de depender disso ao vivo.

- **R2.11 Plugins de som (LOPS, Low-latency Optimized Plugin Standard)** (2026-11-30; **só plano e arquitetura**, sem código):
  em vez de um host VST3 (que exigiria um Linux inteiro por baixo), um formato próprio: **plugins são
  módulos ELF externos ao SO** (`/plugins/*.plg`, qualquer licença), ABI C versionada com descritor,
  parâmetros em unidades reais, assets (modelo NAM, IR) e `process` mono em bloco, carregados por um loader
  de módulos (PIE com relocações) num host de áudio. **O NAM e a IR são os primeiros plugins** (migração com
  critérios: bit-exata e custo +2% no máximo, 8 NAM Full com caixa e sala em 75% de pior caso ou menos);
  depois portes de efeitos (Airwindows, Faust/Guitarix) com teste de referência no PC. Decisões: crate
  `lops` separado, mono na v1, licença livre por serem externos; módulo independente de posição, fontes em
  `plugins/`, extensão `.plg` (confirmados). Fases P0–P6 em `docs/PLUGINS.md`.
  **P1 pronta (2026-11-30):** `docs/LOPS.md` (ABI v1), `lops/include/lops.h` e o crate `lops/` (`no_std`:
  tipos `repr(C)` com layout conferido por teste, trait `Plugin`, `export_plugin!`, `HostAlloc`, wrapper
  `lops::host` que valida o descritor e confere índices, bloco e intervalo dos parâmetros); 10 testes no PC.
  **P2 e P3 feitas e medidas no Pi 500 (2026-11-30):** loader de módulos PIE no kernel (`elf::load_module`,
  syscall `plugin` 45, relocações `R_AARCH64_RELATIVE`); `plugins/{gain,nam,ir}` (módulos `.plg` via
  `scripts/build-plugins.ps1`, levados ao cartão em `/plugins` pelo `sd-stage.ps1`); o `nambench` (tecla 5)
  virou o host: carrega os módulos, confere a saída contra a cadeia nativa (bit a bit) e mede o
  sobrecusto de 1 e 4 cadeias (critérios: bit-exata e +2% no máximo). PC: testes bit a bit passam com os
  arquivos reais. QEMU: módulos carregam, descritores e ganho ok; a comparação do NAM lá não vale (o NAM
  NEON nativo difere de si mesmo entre instâncias no QEMU). As tabelas antigas ficam em `nambench old`. **Resultado no Pi 500 (1 core, sem reserva RT):** saída dos plugins
  **igual bit a bit** à da cadeia nativa em 600 blocos; 1 cadeia 91,2 µs nativa contra 92,0 µs por plugins
  (+0,9% na mediana), 4 cadeias 455,3 contra 455,5 µs (+0,0%, 34,2% do orçamento na mediana e 54,6% no pior
  caso). Critérios da migração atendidos (bit-exata, sobrecusto até 2%); falta repetir o 8 NAM Full em 2 processos
  com a reserva de cores (P4).
  **P4 planejada (2026-11-30, `docs/PLUGINS.md` §7):** o app de rig é o player do VSTBoard (agora PluginBoard,
  `C:\tmp\apps\vstboard`) adequado ao LeanOS: o PluginBoard ganha um **modo LeanOS** (só plugins LOPS, só
    nós que o Pi toca, 48 kHz, orçamento de CPU, assets convertidos), um verificador e **Gerar pacote LeanOS**
  (pasta em `/dados` com manifesto, boards, setlist, `.plg`, modelos e IRs); o `rig` toca o pacote. Os plugins
  LOPS também compilam para x86_64 e rodam dentro do PluginBoard como um formato a mais (mesma DSP nos dois
  lados). Subfases P4a a P4e e decisões em aberto no documento.
  **P4a e P4e (v0) feitas (2026-11-30):** contrato `docs/RIG.md` + crate `rigpkg` (leitor/escritor/verificador do
  `rig.txt`, 10 testes) e o app `rig` (carrega o pacote, monta todos os boards com NAM e IR por plugins LOPS,
  `rig sim` mede o custo, ao vivo toca entrada→cadeia→saída com troca por fade, mudo e CPU na tela). QEMU: o
  `rig sim` lê o pacote, monta, pula o board com arquivo ausente e mede. **Falta testar no Pi** e baixar a latência
  (hoje ~70 ms) com uma thread de áudio no kernel. O PluginBoard (modo LeanOS, P4b-d) está com outra sessão.
  **Latência (2026-11-30, `docs/RIG.md` §7):** a thread de áudio do kernel passou a ter interrupter 1 próprio do xHCI
  (sem a trava dos controladores) e um modo de baixa latência (`audio_latency`, syscall 47: roda sem dormir num core
  reservado, fila de saída de poucos ms); o `rig` usa `lat=3` por padrão. `audio lat [ms]` no shell mede a latência
  escrita→leitura com um cabo saída L → entrada 1. Estimativa 8 a 10 ms; **falta medir no Pi** antes de decidir pelo
  kernel "appliance".
  **Blocos menores e jitter (2026-11-30):** LOPS ganhou `BLOCK_IS_ARG`; NAM e IR (v2) aceitam blocos de 16 a 128
  (NAM idêntico em qualquer bloco, testes no PC), `rig.txt` ganhou `block N` (`rigpkg` 11 testes) e o `rig` ganhou
  `block=` e `jitter` (laço num core reservado com carga: piso de jitter do sistema). Meta de referência: 3 ms
  de ponta a ponta (pedaleiras 1 a 3 ms), `docs/RIG.md` §7.1. Jitter medido no Pi: nenhum intervalo >5 us num core reservado; bloco 32 sai mais barato por amostra.
  **Controle MIDI no rig (2026-11-30):** instruções `midi ...` no `rig.txt` (CC/nota/Program Change → próximo, anterior,
  mudo, board n, volume e ganho de entrada contínuos), `rigpkg` 13 testes, testado no QEMU com o dispositivo MIDI de
  demonstração. Isso é só CONTROLE: tocar instrumentos MIDI exige instrumentos LOPS (ver `docs/PLUGINS.md` §8).
  **Parâmetros por CC e boot direto (2026-12-01):** `midi cc N param <plugin>[:k] <nome> <min> <max>` move um parâmetro de
  plugin do board atual (QEMU: o CC de demonstração varreu o `size` do NAM de 0,06 a 0,87); o arquivo `/autostart`
  (`rig /rig lat=3`) faz o LeanOS ligar direto no rig e cair no menu quando ele termina (QEMU: ok). `docs/RIG.md` §8.

- **R2.14 KERNEL-RIG: segundo kernel enxuto só para o rig** (2026-12-01; **E1 feita**, QEMU ok; falta o Pi): decisão do
  usuário de liberar um kernel *appliance* (mesmo repositório, feature `rig_kernel`, `leanos-rig.img`; o kernel normal fica
  como fallback; alterna por `config-rig.txt`/`config-normal.txt`, ver `docs/RIG_KERNEL.md` §1). **E1:** `build.ps1 -Rig`,
  `sd-stage -Rig/-BootRig`, rede cortada e boot direto no `rig lat=2.5`. Próximas etapas (cada uma com commit, pacote e o que
  medir): E2 core de áudio sem escalonador, E3 caminho quente sem syscalls, E4 **DSP dentro da thread de áudio** (módulo
  PIE hardfloat), E5 modo tardio/IOC por pacote/anéis mínimos, E6 pacote sem app. Metas: lead ≤ 1,0 ms, loopback ≤ 2,5 ms,
  guitarra → fone ≤ 3 ms (estimativas de USB/hardware; só vale o medido no Pi). Riscos: dois caminhos de manutenção e a
  causa ainda desconhecida do piso de lead (`docs/AUDIO.md` §6).

> **Antes de começar o R2:** ligue cada equipamento num Pi com Raspberry Pi OS e rode `lsusb -v`.
> A saída mostra as classes, os endpoints e os formatos reais. É o "manual" que os drivers vão seguir.
> Vale guardar essas saídas em `docs/usb/`.

---

### Depois (escolha o que achar divertido)
Ethernet + UDP/TCP (smoltcp) · edição de texto · cores ANSI · áudio HDMI · GPIO (piscar LEDs) ·
modo gráfico com janelas · portar um joguinho.

---

## 5. Armadilhas conhecidas (leia antes de travar nelas)

- **Acesso desalinhado com a MMU desligada gera exceção.** Sem MMU, toda memória é tratada como
  *Device*. O alvo `softfloat` já usa `+strict-align`. Não remova isso.
- **Atômicos (`AtomicBool`, spinlocks) podem travar sem MMU/cache.** Por isso existe o `NullLock`
  até a fase 3.
- **Memória compartilhada com o firmware (mailbox):** com cache ligado (fase 3+), é preciso limpar
  e invalidar o cache do buffer antes e depois da chamada, ou o firmware lê lixo.
- **IDs dos cores no A76:** o número do core fica no campo *Aff1* do `MPIDR_EL1` (bits 8–15), não
  no Aff0 como no Pi 3/4. O `boot.s` trata os dois casos.
- **Endereços do Pi 5/500 vs. Pi 4:** quase todo tutorial na internet é para o Pi 3/4
  (periféricos em `0x3F00_0000` / `0xFE00_0000`). No BCM2712 o mailbox fica em `0x10_7C01_3880`.
  Em caso de dúvida, a fonte da verdade é o device tree `bcm2712.dtsi` do kernel Linux da
  Raspberry Pi.
- **Tela preta no Pi real:** confira se o `leanos.img` e o `config.txt` estão na raiz da partição
  FAT. Se o LED de atividade piscar num padrão repetido, é o código de erro do bootloader
  (veja a documentação oficial de "LED warning flash codes").

---

## 6. Referências

- **ARM:** *Learn the Architecture* (exception model, memory management, generic timer, GIC),
  *ARM Architecture Reference Manual for A-profile*, *Cortex-A76 TRM*, *GIC-400 TRM*
- **Raspberry Pi:** documentação oficial de `config.txt` e boot da EEPROM, *RP1 Peripherals*
  (PDF), device trees em `github.com/raspberrypi/linux` (`arch/arm64/boot/dts/broadcom/bcm2712*`),
  wiki do mailbox em `github.com/raspberrypi/firmware/wiki/Mailbox-property-interface`
- **Tutoriais:** `rust-embedded/rust-raspberrypi-OS-tutorials` (Rust, Pi 3/4, o melhor material
  didático, siga junto), *Writing an OS in Rust* (Philipp Oppermann, x86, ótimo para conceitos),
  `bztsrc/raspi3-tutorial` (C, curtinho), **Circle** (C++, já suporta Pi 5: bom para conferir
  endereços e sequências de inicialização), OSDev Wiki
