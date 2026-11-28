# Instala o RustOS num cartão SD do Raspberry Pi OS sem apagar o Linux:
#   config.txt (do Linux) -> config-linux.txt
#   + config.txt do RustOS, rustos.img e /BIN com os programas.
#
#   .\scripts\sd-install.ps1 -Drive D:            instala / atualiza o RustOS
#   .\scripts\sd-install.ps1 -Drive D: -Restore   volta a dar boot no Linux
param(
    [Parameter(Mandatory)] [string]$Drive,
    [switch]$Restore
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$d = $Drive.TrimEnd('\') + '\'

if (-not (Test-Path (Join-Path $d 'start4.elf')) -and -not (Test-Path (Join-Path $d 'bcm2712-rpi-500.dtb'))) {
    throw "$d nao parece a particao de boot de um Raspberry Pi"
}

$cfg = Join-Path $d 'config.txt'
$cfgLinux = Join-Path $d 'config-linux.txt'
$cfgRust = Join-Path $d 'config-rustos.txt'

if ($Restore) {
    if (-not (Test-Path $cfgLinux)) { throw "config-linux.txt nao existe; nada a restaurar" }
    if (Test-Path $cfg) { Move-Item $cfg $cfgRust -Force }
    Move-Item $cfgLinux $cfg
    Write-Host "Pronto: o cartao volta a iniciar o Raspberry Pi OS. (config do RustOS guardado em config-rustos.txt)"
    return
}

# Guarda o config.txt do Linux (só se ainda não foi guardado e se não for o nosso).
if ((Test-Path $cfg) -and -not (Test-Path $cfgLinux)) {
    if ((Get-Content $cfg -Raw) -notmatch 'kernel=rustos.img') { Move-Item $cfg $cfgLinux }
}
Copy-Item (Join-Path $root 'sdcard\config.txt') $cfg -Force
Copy-Item (Join-Path $root 'out\rustos.img') (Join-Path $d 'rustos.img') -Force

$bin = Join-Path $d 'BIN'
New-Item -ItemType Directory -Force $bin | Out-Null
$userDir = Join-Path $root 'target\user\aarch64-unknown-none-softfloat\release'
foreach ($p in 'hello', 'spin', 'crash', 'ls', 'cat', 'eco') {
    Copy-Item (Join-Path $userDir $p) (Join-Path $bin $p.ToUpper()) -Force
}
Set-Content (Join-Path $d 'LEIAME.TXT') "Ola! Este arquivo foi lido do cartao SD pelo RustOS no Raspberry Pi 500." -Encoding ascii

Write-Host "Pronto: RustOS instalado em $d. Para voltar ao Linux: .\scripts\sd-install.ps1 -Drive $Drive -Restore"
