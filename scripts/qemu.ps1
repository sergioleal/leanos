# Compila para o QEMU e roda. A saída da UART aparece neste terminal;
# a "tela HDMI" aparece numa janela do QEMU.
#   .\scripts\qemu.ps1          -> roda
#   .\scripts\qemu.ps1 -Debug   -> espera o GDB em localhost:1234
param([switch]$Debug)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot

& (Join-Path $PSScriptRoot 'build.ps1') -Board qemu
& (Join-Path $PSScriptRoot 'make-qemu-dtb.ps1') | Out-Null

$qemu = (Get-Command qemu-system-aarch64 -ErrorAction SilentlyContinue).Source
if (-not $qemu -and (Test-Path 'C:\Program Files\qemu\qemu-system-aarch64.exe')) {
    $qemu = 'C:\Program Files\qemu\qemu-system-aarch64.exe'
}
if (-not $qemu) { throw "QEMU nao encontrado. Instale com: winget install SoftwareFreedomConservancy.QEMU" }

$qemuArgs = @('-M', 'raspi4b', '-kernel', (Join-Path $root 'out\rustos-qemu.img'),
              '-dtb', (Join-Path $root 'out\qemu-raspi4b.dtb'), '-serial', 'stdio',
              '-drive', "file=$(Join-Path $root 'out\sd.img'),if=sd,format=raw")
if ($Debug) { $qemuArgs += @('-s', '-S') }
& $qemu @qemuArgs
