# Compila o kernel e gera a imagem binária crua que o firmware/QEMU carrega.
#   .\scripts\build.ps1            -> out\leanos.img       (Raspberry Pi 500)
#   .\scripts\build.ps1 -Board qemu -> out\leanos-qemu.img (QEMU raspi4b)
#   .\scripts\build.ps1 -Board virt -> out\leanos-virt.img (QEMU virt: PCIe + USB)
#   .\scripts\build.ps1 -Rig        -> out\leanos-rig.img   (KERNEL-RIG enxuto, docs/RIG_KERNEL.md; Pi 500)
#   .\scripts\build.ps1 -Deck sdcard\files\DECK  -> usa o layout do estudio D6: so os apps que estao em
#       alguma tecla entram no kernel, e o menu (home) sai do LAYOUT.TXT (veja user/build.rs)
param(
    [ValidateSet('pi500', 'qemu', 'virt')]
    [string]$Board = 'pi500',
    # Features extras do Cargo, ex.: -Features demo_fault
    [string[]]$Features = @(),
    # Pasta exportada pelo estudio D6 (LAYOUT.TXT, APPS.TXT e icones). Vazio = todos os apps e menu padrao.
    [string]$Deck = '',
    # KERNEL-RIG: feature rig_kernel, build em target\rigk, imagem out\leanos-rig.img (o kernel normal nao e tocado).
    [switch]$Rig
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# Nenhum app pode existir sem icone (user/app_icons.txt): o menu e o estudio D6 dependem dele.
. (Join-Path $PSScriptRoot 'programs.ps1')
$noIcon = Get-AppsWithoutIcon
if ($noIcon.Count -gt 0) {
    throw ("app(s) sem icone: " + ($noIcon -join ', ') + ". Acrescente uma linha 'nome|emoji|rotulo|cor' em user/app_icons.txt para cada um.")
}

# O build.rs do kernel e o do user/ leem LEANOS_DECK_DIR; nunca herde um valor antigo do ambiente.
$deckApps = $null
if ($Deck) {
    $deckDir = if ([IO.Path]::IsPathRooted($Deck)) { $Deck } else { Join-Path $root $Deck }
    if (-not (Test-Path (Join-Path $deckDir 'LAYOUT.TXT'))) { throw "layout do estudio nao encontrado em $deckDir" }
    $env:LEANOS_DECK_DIR = $deckDir
    $appsFile = Join-Path $deckDir 'APPS.TXT'
    if (Test-Path $appsFile) { $deckApps = @(Get-Content $appsFile | ForEach-Object { $_.Trim().ToUpper() } | Where-Object { $_ -and -not $_.StartsWith('#') }) }
    Write-Host "Layout do estudio: $deckDir"
} else {
    Remove-Item Env:LEANOS_DECK_DIR -ErrorAction SilentlyContinue
}

$cargoArgs = @('build', '--release', '--locked')
if ($Board -eq 'qemu') { $Features = @('board_qemu') + $Features }
if ($Board -eq 'virt') { $Features = @('board_virt') + $Features }
if ($Rig) { $Features = @('rig_kernel') + $Features; $cargoArgs += @('--target-dir', 'target/rigk') }
if ($Features.Count -gt 0) { $cargoArgs += @('--features', ($Features -join ',')) }
# O cargo escreve progresso no stderr; no PowerShell 5.1 isso viraria erro fatal.
$ErrorActionPreference = 'Continue'
# 1) Programas de usuário (o kernel os embute com include_bytes!).
& cargo build --release --locked --manifest-path user/Cargo.toml --target-dir target/user 2>&1 | ForEach-Object { "$_" }
if ($LASTEXITCODE -ne 0) { throw "build dos programas de usuario falhou" }
# 1b) nambench: unico programa com ponto flutuante/NEON (hardfloat), compilado a parte e
#     colocado junto dos outros para o kernel embutir e o sd-install copiar.
#     Com layout do estudio sem o NAM numa tecla, nem compila (o app nao vai ao cartao nem ao kernel).
if ($null -eq $deckApps -or $deckApps -contains 'NAMBENCH') {
    & cargo build --release --locked --manifest-path user/Cargo.toml --target-dir target/user-fp `
        --target aarch64-unknown-none --features fp --bin nambench 2>&1 | ForEach-Object { "$_" }
    if ($LASTEXITCODE -ne 0) { throw "build do nambench falhou" }
    Copy-Item (Join-Path $root 'target\user-fp\aarch64-unknown-none\release\nambench') `
              (Join-Path $root 'target\user\aarch64-unknown-none-softfloat\release\nambench') -Force
} else {
    Write-Host 'nambench fora das teclas do estudio: nao compilado.'
}
# 1c) rig (player de boards, docs/RIG.md): tambem hardfloat; so entra se estiver numa tecla do estudio.
if ($null -eq $deckApps -or $deckApps -contains 'RIG') {
    & cargo build --release --locked --manifest-path user/Cargo.toml --target-dir target/user-fp `
        --target aarch64-unknown-none --features fp --bin rig 2>&1 | ForEach-Object { "$_" }
    if ($LASTEXITCODE -ne 0) { throw "build do rig falhou" }
    Copy-Item (Join-Path $root 'target\user-fp\aarch64-unknown-none\release\rig') `
              (Join-Path $root 'target\user\aarch64-unknown-none-softfloat\release\rig') -Force
} else {
    Write-Host 'rig fora das teclas do estudio: nao compilado.'
}
# 1d) cadeia (editor grafico da cadeia LOPS): hardfloat como o rig (usa rigpkg); so entra se estiver numa tecla do estudio.
if ($null -eq $deckApps -or $deckApps -contains 'CADEIA') {
    & cargo build --release --locked --manifest-path user/Cargo.toml --target-dir target/user-fp `
        --target aarch64-unknown-none --features fp --bin cadeia 2>&1 | ForEach-Object { "$_" }
    if ($LASTEXITCODE -ne 0) { throw "build do cadeia falhou" }
    Copy-Item (Join-Path $root 'target\user-fp\aarch64-unknown-none\release\cadeia') `
              (Join-Path $root 'target\user\aarch64-unknown-none-softfloat\release\cadeia') -Force
} else {
    Write-Host 'cadeia fora das teclas do estudio: nao compilado.'
}
# 2) Kernel.
& cargo @cargoArgs 2>&1 | ForEach-Object { "$_" }
$code = $LASTEXITCODE
$ErrorActionPreference = 'Stop'
if ($code -ne 0) { throw "cargo build falhou" }

# llvm-objcopy vem com o componente llvm-tools do rustup.
$sysroot = (& rustc --print sysroot).Trim()
$hostTriple = ((& rustc -vV) | Select-String '^host: ').ToString().Substring(6).Trim()
$objcopy = Join-Path $sysroot "lib\rustlib\$hostTriple\bin\llvm-objcopy.exe"
if (-not (Test-Path $objcopy)) { throw "llvm-objcopy nao encontrado em $objcopy (rustup component add llvm-tools)" }

$elf = Join-Path $root 'target\aarch64-unknown-none-softfloat\release\leanos'
if ($Rig) { $elf = Join-Path $root 'target\rigk\aarch64-unknown-none-softfloat\release\leanos' }
New-Item -ItemType Directory -Force (Join-Path $root 'out') | Out-Null
$img = switch ($Board) { 'qemu' { 'out\leanos-qemu.img' } 'virt' { 'out\leanos-virt.img' } default { 'out\leanos.img' } }
if ($Rig) { $img = 'out\leanos-rig.img' }
& $objcopy -O binary $elf (Join-Path $root $img)
if ($LASTEXITCODE -ne 0) { throw "objcopy falhou" }

$size = (Get-Item (Join-Path $root $img)).Length
Write-Host "OK: $img ($size bytes)"
if ($Board -eq 'qemu') { & (Join-Path $PSScriptRoot 'make-sd-image.ps1') }
if ($Board -eq 'pi500') {
    Write-Host "Copie out\leanos.img e sdcard\config.txt para a raiz da particao FAT do cartao SD."
}
