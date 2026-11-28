# LeanOS — um SO do zero para o Raspberry Pi 500

**Objetivo:** aprender, construindo um kernel **monolítico simples**, em **modo texto**, escrito em **Rust**,
que roda direto no hardware do Raspberry Pi 500 (sem Linux, sem U-Boot, sem UEFI).

**Ponto de partida:** sem experiência prévia em assembly ARM / bare metal, e **sem adaptador serial**.

---

## Status (2026-11-28)

| Fase | Situação | Testado em |
|---|---|---|
| 1. Boot + HDMI | ✅ pronta | QEMU raspi4b + **Pi 500** |
| 2. Exceções, GIC, timer | ✅ pronta | QEMU raspi4b + **Pi 500** |
| 3. Memória (DTB, frames, MMU, heap) | ✅ pronta (sem *higher half*) | QEMU raspi4b + **Pi 500** (8 GB lidos do DTB) |
| 4. Processos (threads, EL0, syscalls, ELF) | ✅ pronta | QEMU raspi4b + **Pi 500** |
| 5. Multicore (4 cores) | ✅ pronta | QEMU (spin table) + **Pi 500 (PSCI)** |
| 6. Cartão SD + FAT32 | ✅ leitura pronta (escrita pendente) | QEMU raspi4b + **Pi 500** |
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
- FAT32: só leitura, só nomes 8.3 (nomes longos/VFAT são ignorados). Cartões formatados no Windows
  terão os arquivos acessíveis pelo nome curto (ex.: `LEIAME~1.TXT`).
- SD: polling com IRQs desligadas e um bloco por comando, ou seja, lento e bloqueia o core. Melhorias:
  CMD18 (vários blocos), DMA e interrupção.
- Syscalls de arquivo sem descritores (`readfile`/`readdir` inteiros); `open/read/close` na fase 8.
- Kernel e programas sem ponto flutuante (`softfloat`). Para DSP de áudio no Release 2 será preciso
  salvar/restaurar os registradores de FP na troca de contexto.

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
│   ├── boot.s              _start: estaciona cores, EL2→EL1, pilha, BSS
│   ├── main.rs             kernel_main + panic handler
│   ├── board.rs            endereços por placa (pi500 / qemu)
│   ├── mailbox.rs          conversa com o firmware (VideoCore)
│   ├── framebuffer.rs      pixels no HDMI
│   ├── console.rs          terminal de texto + print!/println!
│   ├── uart.rs             PL011 (útil no QEMU)
│   └── sync.rs             "lock" de core único (até termos MMU)
├── sdcard/config.txt       config do firmware para o Pi 500
└── scripts/                build.ps1, qemu.ps1
```

Regra de arquitetura (vai crescer a partir da fase 3):
- `arch/aarch64/`: só depende da CPU (exceções, MMU, troca de contexto, timer).
- `board/`: só depende da placa (endereços, drivers de periféricos).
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
- [x] Ler a tabela de partições MBR + sistema de arquivos FAT32 (só leitura; escrita pendente)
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
      `info`, `uptime`, `clear`, `reboot`, `poweroff`, `exit`; roda `/BIN/<NOME>`; `&` = segundo plano;
      histórico com setas, Ctrl+C, Ctrl+L
- [x] Syscalls `wait`, `ps`, `kill`, `sysinfo`, `reboot` (PSCI no Pi 500 e na virt, watchdog no raspi4b)
- [x] O kernel age como "init": inicia o shell e o reabre se ele terminar
- [x] "initramfs": programas embutidos no kernel aparecem em `/BIN` sem cartão (QEMU virt)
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
