# Zera o cartao SD do Pi 500: apaga TUDO (todas as particoes), recria UMA particao FAT32 com
# o firmware do Pi guardado numa copia local, e deixa o cartao pronto para o sd-install.ps1.
# O cartao fica sem sistema operacional ate voce rodar Montar + Gravar.
#
#   .\scripts\sd-wipe.ps1 -Drive D: -DryRun    so valida e mostra o plano (nao apaga, nao pede UAC)
#   .\scripts\sd-wipe.ps1 -Drive D:            pede o UAC (administrador) e apaga
#
# Seguranca (tudo conferido ANTES de apagar):
#   - so disco removivel USB/SD, que nao seja o do sistema nem o de boot do Windows;
#   - a particao precisa ter cara de Raspberry Pi (start4.elf ou bcm2712-rpi-500.dtb);
#   - antes de apagar, copia o conteudo da particao para out\sd-backup\<data>\ e guarda o firmware em
#     sdcard\firmware\ (copia local, fora do git); se faltar o dtb do Pi 500, aborta sem apagar.
# Windows nao formata FAT32 acima de 32 GB: a particao usa no maximo -SizeGB (padrao 16); o resto
# do cartao fica sem particao (o LeanOS nao precisa dele).
param(
    [Parameter(Mandatory)] [string]$Drive,
    [string]$Label = 'LEANOS',
    [int]$SizeGB = 16,
    [switch]$DryRun,
    [switch]$Elevated,
    [string]$LogFile
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$letter = $Drive.Trim().TrimEnd('\', ':').ToUpper()
if ($letter.Length -ne 1) { throw 'use uma letra de unidade, ex.: -Drive D:' }
$d = "${letter}:\"
$fw = Join-Path $root 'sdcard\firmware'

function Say($msg) { Write-Host $msg; if ($LogFile) { Add-Content -Path $LogFile -Value $msg -Encoding ascii } }

function Get-Plan {
    $vol = Get-Volume -DriveLetter $letter -ErrorAction SilentlyContinue
    if (-not $vol) { throw "$letter`: nao existe" }
    if ($vol.DriveType -ne 'Removable') { throw "$letter`: nao e removivel (tipo: $($vol.DriveType)); recuso" }
    $part = Get-Partition -DriveLetter $letter
    $disk = Get-Disk -Number $part.DiskNumber
    if ($disk.IsSystem -or $disk.IsBoot) { throw "disco $($disk.Number) e o do sistema/boot do Windows; recuso" }
    if ($disk.BusType -notin 'USB', 'SD', 'MMC') { throw "disco $($disk.Number) e do tipo $($disk.BusType), nao USB/SD; recuso" }
    if ($disk.Size -gt 512GB) { throw "disco $($disk.Number) tem $([math]::Round($disk.Size/1GB)) GB: grande demais para um cartao; recuso" }
    if (-not ((Test-Path ($d + 'start4.elf')) -or (Test-Path ($d + 'bcm2712-rpi-500.dtb')))) {
        throw "$letter`: nao parece um cartao de Raspberry Pi (sem start4.elf nem bcm2712-rpi-500.dtb); recuso"
    }
    [pscustomobject]@{ Vol = $vol; Disk = $disk; Parts = @(Get-Partition -DiskNumber $disk.Number) }
}

function Show-Plan($p) {
    Say ("Disco {0}: {1}, {2:N1} GB, {3}" -f $p.Disk.Number, $p.Disk.FriendlyName, ($p.Disk.Size / 1GB), $p.Disk.BusType)
    foreach ($x in $p.Parts) { Say ("  particao {0}: {1:N2} GB {2}" -f $x.PartitionNumber, ($x.Size / 1GB), $x.Type) }
    $new = [math]::Min($SizeGB, [math]::Floor($p.Disk.Size / 1GB) - 1)
    Say "Plano: apagar TODAS as particoes acima; criar 1 particao FAT32 '$Label' de $new GB como $letter`:; copiar o firmware de sdcard\firmware."
}

# ---------------------------------------------------------------- DryRun: so valida
if ($DryRun) {
    $p = Get-Plan
    Show-Plan $p
    Say "[dry-run] nada foi apagado."
    return
}

# ---------------------------------------------------------------- 1) sem admin: reabre elevado
$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    $log = Join-Path $env:TEMP 'leanos-wipe.log'
    Remove-Item $log -ErrorAction SilentlyContinue
    Write-Host 'Preciso de administrador: confirme o aviso do Windows (UAC) para apagar o cartao...'
    $argList = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$PSCommandPath`"", '-Drive', $letter, '-Label', $Label,
                 '-SizeGB', $SizeGB, '-Elevated', '-LogFile', "`"$log`"")
    try {
        Start-Process powershell -Verb RunAs -WindowStyle Hidden -Wait -ArgumentList $argList
    } catch { throw "UAC recusado ou falhou: $($_.Exception.Message)" }
    $out = if (Test-Path $log) { Get-Content $log } else { @() }
    $out | ForEach-Object { Write-Host $_ }
    if (-not ($out -contains '[WIPE-OK]')) { throw 'o cartao NAO foi zerado (veja o log acima)' }
    return
}

# ---------------------------------------------------------------- 2) elevado: valida, guarda, apaga
try {
    $p = Get-Plan
    Show-Plan $p
    $n = $p.Disk.Number

    # Backup do conteudo atual da particao (inclui o Pi OS da bootfs) e copia local do firmware.
    $bk = Join-Path $root ("out\sd-backup\" + (Get-Date -Format 'yyyyMMdd-HHmm') + '\bootfs')
    New-Item -ItemType Directory -Force $bk | Out-Null
    Say "Guardando uma copia da particao em $bk ..."
    & robocopy $d $bk /E /XD 'System Volume Information' /NFL /NDL /NJH /NJS /NP | Out-Null
    if ($LASTEXITCODE -ge 8) { throw "robocopy falhou ($LASTEXITCODE); nada foi apagado" }

    New-Item -ItemType Directory -Force $fw | Out-Null
    foreach ($pat in '*.dtb', 'start*.elf', 'fixup*.dat', 'bootcode.bin', 'LICENCE.broadcom') {
        Copy-Item (Join-Path $bk $pat) $fw -Force -ErrorAction SilentlyContinue
    }
    if (Test-Path (Join-Path $bk 'overlays')) { Copy-Item (Join-Path $bk 'overlays') $fw -Recurse -Force }
    if (-not (Test-Path (Join-Path $fw 'bcm2712-rpi-500.dtb'))) {
        # Ja havia uma copia local de uma vez anterior?
        throw 'sem bcm2712-rpi-500.dtb no cartao nem em sdcard\firmware: abortando SEM apagar'
    }
    Say ("Firmware guardado em sdcard\firmware ({0} arquivos)." -f (Get-ChildItem $fw -Recurse -File).Count)

    # Apaga e recria.
    Say "Apagando o disco $n ..."
    Set-Location $env:SystemRoot   # nao deixar o shell dentro do cartao
    Clear-Disk -Number $n -RemoveData -RemoveOEM -Confirm:$false
    Initialize-Disk -Number $n -PartitionStyle MBR
    $size = [math]::Min([int64]$SizeGB * 1GB, $p.Disk.Size - 1GB)
    New-Partition -DiskNumber $n -Size $size -DriveLetter $letter -IsActive -MbrType FAT32 | Out-Null
    Format-Volume -DriveLetter $letter -FileSystem FAT32 -NewFileSystemLabel $Label -Confirm:$false -Force | Out-Null
    Say "Particao FAT32 '$Label' criada em $letter`:"

    Copy-Item (Join-Path $fw '*') $d -Recurse -Force
    Say 'Firmware copiado. Agora rode Montar imagem e Gravar para instalar o LeanOS.'
    Say '[WIPE-OK]'
} catch {
    Say "[ERRO] $($_.Exception.Message)"
    exit 1
}
