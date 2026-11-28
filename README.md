# RustOS

Kernel de estudo, do zero, em Rust, para o Raspberry Pi 500. O roteiro completo e o status estão em
[PLAN.md](PLAN.md).

Já tem: boot em EL1, console HDMI, exceções, GIC + timer, MMU + caches + heap, processos em EL0 com
syscalls, escalonador preemptivo em 4 cores, leitura de cartão SD com FAT32 (fases 1–6 testadas no
Pi 500 real) e teclado USB via PCIe + xHCI (fase 7: o teclado interno do Pi 500 já digita).

## Compilar

Basta ter o `rustup` instalado. O `rust-toolchain.toml` baixa sozinho o Rust stable, o alvo AArch64 e o
`llvm-tools`.

```powershell
.\scripts\build.ps1
```

O resultado é `out\rustos.img` (Pi 500). O script compila primeiro os programas de usuário (`user/`),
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
multi-arquitetura com `target remote :1234` e `file target/aarch64-unknown-none-softfloat/release/rustos`.

## Rodar no Raspberry Pi 500

1. Use um cartão SD **dedicado**. Formate em FAT32, ou grave o Raspberry Pi OS Lite com o
   Raspberry Pi Imager e use a partição `bootfs`.
2. Se gravou o Raspberry Pi OS, renomeie o `config.txt` original para `config-linux.txt`.
3. Copie para a raiz da partição: `out\rustos.img` e `sdcard\config.txt`.
4. (Opcional) Crie uma pasta `BIN` e copie para ela os programas de
   `target\user\aarch64-unknown-none-softfloat\release\` (`hello`, `spin`, `crash`, `ls`, `cat`).
5. Ligue o Pi com o monitor no HDMI0.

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
