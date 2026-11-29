# LeanOS

Kernel de estudo, do zero, em Rust, para o Raspberry Pi 500. O roteiro completo e o status estão em
[PLAN.md](PLAN.md).

Já tem: boot em EL1, console HDMI, exceções, GIC + timer, MMU + caches + heap, processos em EL0 com
syscalls, escalonador preemptivo em 4 cores, leitura de cartão SD com FAT32 (fases 1–6 testadas no
Pi 500 real), teclado USB via PCIe + xHCI (fase 7) e um shell com comandos e programas (fase 8).

## Compilar

Basta ter o `rustup` instalado. O `rust-toolchain.toml` baixa sozinho o Rust stable, o alvo AArch64 e o
`llvm-tools`.

```powershell
.\scripts\build.ps1
```

O resultado é `out\leanos.img` (Pi 500). O script compila primeiro os programas de usuário (`user/`),
que o kernel embute, e depois o kernel.

## Rodar no QEMU (no PC)

```powershell
winget install SoftwareFreedomConservancy.QEMU
```

```powershell
.\scripts\qemu.ps1
```

Abre uma janela com a "tela HDMI", e o texto também aparece no terminal (UART). O script gera um
device tree (`out\qemu-raspi4b.dtb`) e um cartão SD virtual com FAT32 (`out\sd.img`) com os
programas em `/BIN`.

Teste automático, sem janela (salva `out\test-serial.txt` e `out\test-screen.png`):

```powershell
.\scripts\qemu-test.ps1 -Seconds 8
```

Placa `virt` do QEMU (PCIe + teclado USB), digitando automaticamente no programa `eco`:

```powershell
.\scripts\qemu-test.ps1 -Board virt -Seconds 4 -Keys 'o','l','a','ret'
```

Para depurar, rode `.\scripts\qemu.ps1 -Debug` e, em outro terminal, conecte um GDB
multi-arquitetura com `target remote :1234` e `file target/aarch64-unknown-none-softfloat/release/leanos`.

## Rodar no Raspberry Pi 500

1. Grave um cartão com o Raspberry Pi OS Lite (Raspberry Pi Imager) e coloque-o no PC.
2. Monte a imagem local do cartão (`out\sdroot`, com `MANIFEST.txt`) e sincronize-a com a partição
   `bootfs` (o Linux continua lá; `-Restore` volta para ele). O `sd-install.ps1` é o único que grava
   no cartão e só copia o que mudou:

   ```powershell
   .\scripts\sd-stage.ps1 -Build
   .\scripts\sd-install.ps1 -Drive D: -DryRun   # só mostra o que mudaria
   .\scripts\sd-install.ps1 -Drive D:
   .\scripts\sd-eject.ps1 -Drive D:        # descarrega o cache e ejeta, sem o Explorer
   ```

3. Ligue o Pi com o monitor no HDMI0. O boot abre o **menu** (`home`), que é comandado pelo
   FIFINE AmpliGame D6 (use um cabo USB-C de dados): cada tecla abre um app e, dentro dele, o D6
   mostra os comandos do app; a tecla **Menu** volta. Apps: Calculadora, Screenshot (grava
   `SCRnnnnn.BMP` na raiz do cartão), MIDI monitor e Shell (digite `help`). Sem o D6 ligado,
   o menu aceita o teclado (1–4, `r` reinicia, `o` desliga).

## Estrutura

| Pasta | O quê |
|---|---|
| `src/arch/` | Só depende da CPU: boot, vetores de exceção, MMU, timer |
| `src/drivers/` | Periféricos: mailbox, framebuffer, ramfb, GIC, UART, SDHCI, PCIe (genérico e BCM2712/RP1), xHCI/USB, DMA |
| `src/mm/` | Memória: mapa da RAM, alocador de páginas, heap, espaços de processo |
| `src/task/` | Threads, escalonador, carregador ELF |
| `src/fs/` | FAT32 sobre o cartão SD |
| `src/board.rs` | Endereços de cada placa (Pi 500 / QEMU) |
| `user/` | Programas de usuário e a mini-libc `ulib` |
| `scripts/` | Build, QEMU, geradores de DTB e de imagem de SD |
