# Zera o cartao SD do Pi 500: apaga TUDO (todas as particoes), recria uma particao FAT32 (boot) com
# o firmware do Pi guardado numa copia local, mais uma particao de DADOS CRUAS (MBR tipo 0xDA, sem
# letra de unidade) para o armazenamento do LeanOS (docs\STORE.md), e deixa o cartao pronto para o
# sd-install.ps1.
# O cartao fica sem sistema operacional ate voce rodar Montar + Gravar.
#
#   .\scripts\sd-wipe.ps1 -Drive D: -DryRun    so valida e mostra o plano (nao apaga, nao pede UAC)
#   .\scripts\sd-wipe.ps1 -Drive D:            pede o UAC (administrador) e apaga
#   .\scripts\sd-wipe.ps1 -DiskNumber 1        cartao JA apagado (sem particoes): so recria a particao
#
# Seguranca (tudo conferido ANTES de apagar):
#   - so disco removivel USB/SD, que nao seja o do sistema nem o de boot do Windows;
#   - a particao precisa ter cara de Raspberry Pi (start4.elf ou bcm2712-rpi-500.dtb);
#   - antes de apagar, copia o conteudo da particao para out\sd-backup\<data>\ e guarda o firmware em
#     sdcard\firmware\ (copia local, fora do git); se faltar o dtb do Pi 500, aborta sem apagar.
# Windows nao formata FAT32 acima de 32 GB: a FAT32 usa -SizeGB (padrao 2: firmware, leanos.img,
# BIN\ e modelos). A particao crua vem logo depois, com -DataGB (padrao 8; 0 = nao criar), e fica
# perto do inicio do cartao de proposito: o MBR e o endereco de bloco do SDXC tem 32 bits (2 TiB),
# entao um cartao de 2 TB inteiro continua enderecavel. O resto do cartao fica sem particao.
# A particao crua so recebe superbloco/pacote/log depois (store\storepack + script de gravacao,
# ainda a combinar); aqui ela fica vazia.
param(
    [string]$Drive,
    [int]$DiskNumber = -1,
    [string]$Label = 'LEANOS',
    [int]$SizeGB = 2,
    [int]$DataGB = 8,
    [switch]$DryRun,
    [string]$LogFile
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$fw = Join-Path $root 'sdcard\firmware'
$letter = if ($Drive) { $Drive.Trim().TrimEnd('\', ':').ToUpper() } else { '' }
if ($letter.Length -gt 1) { throw 'use uma letra de unidade, ex.: -Drive D:' }
if (-not $letter -and $DiskNumber -lt 0) { throw 'informe -Drive D: ou -DiskNumber N' }

function Say($msg) { Write-Host $msg; if ($LogFile) { Add-Content -Path $LogFile -Value $msg -Encoding ascii } }

function Test-SafeDisk($disk) {
    if ($disk.IsSystem -or $disk.IsBoot) { throw "disco $($disk.Number) e o do sistema/boot do Windows; recuso" }
    if ($disk.BusType -notin 'USB', 'SD', 'MMC') { throw "disco $($disk.Number) e do tipo $($disk.BusType), nao USB/SD; recuso" }
    if ($disk.Size -gt 512GB) { throw "disco $($disk.Number) tem $([math]::Round($disk.Size/1GB)) GB: grande demais para um cartao; recuso" }
}

# Plano: ou pela letra (cartao com a particao do Pi) ou pelo numero do disco (cartao ja sem particoes).
function Get-Plan {
    if ($DiskNumber -ge 0 -and -not $letter) {
        $disk = Get-Disk -Number $DiskNumber
        Test-SafeDisk $disk
        $parts = @(Get-Partition -DiskNumber $DiskNumber -ErrorAction SilentlyContinue)
        if ($parts.Count -gt 0) { throw "disco $DiskNumber ainda tem particoes; use -Drive para zerar com backup" }
        return [pscustomobject]@{ Disk = $disk; Parts = @(); Empty = $true }
    }
    $d = "${letter}:\"
    $vol = Get-Volume -DriveLetter $letter -ErrorAction SilentlyContinue
    if (-not $vol) { throw "${letter}: nao existe" }
    if ($vol.DriveType -ne 'Removable') { throw "${letter}: nao e removivel (tipo: $($vol.DriveType)); recuso" }
    $part = Get-Partition -DriveLetter $letter
    $disk = Get-Disk -Number $part.DiskNumber
    Test-SafeDisk $disk
    if (-not ((Test-Path ($d + 'start4.elf')) -or (Test-Path ($d + 'bcm2712-rpi-500.dtb')))) {
        throw "${letter}: nao parece um cartao de Raspberry Pi (sem start4.elf nem bcm2712-rpi-500.dtb); recuso"
    }
    [pscustomobject]@{ Disk = $disk; Parts = @(Get-Partition -DiskNumber $disk.Number); Empty = $false }
}

# Tamanho (GB) da particao crua: -DataGB, limitado ao que sobra no disco (deixa 1 GB livre).
function Get-DataGB($diskSize, $fatGB) {
    if ($DataGB -le 0) { return 0 }
    return [math]::Max(0, [math]::Min($DataGB, [math]::Floor($diskSize / 1GB) - $fatGB - 1))
}

function Show-Plan($p) {
    Say ("Disco {0}: {1}, {2:N1} GB, {3}" -f $p.Disk.Number, $p.Disk.FriendlyName, ($p.Disk.Size / 1GB), $p.Disk.BusType)
    foreach ($x in $p.Parts) { Say ("  particao {0}: {1:N2} GB {2}" -f $x.PartitionNumber, ($x.Size / 1GB), $x.Type) }
    $new = [math]::Min($SizeGB, [math]::Floor($p.Disk.Size / 1GB) - 1)
    $dat = Get-DataGB $p.Disk.Size $new
    $extra = if ($dat -gt 0) { " + 1 particao crua 0xDA de $dat GB (sem letra)" } else { '' }
    if ($p.Empty) { Say "Plano: disco sem particoes; criar 1 particao FAT32 '$Label' de $new GB$extra e copiar o firmware de sdcard\firmware." }
    else { Say "Plano: apagar TODAS as particoes acima; criar 1 particao FAT32 '$Label' de $new GB$extra; copiar o firmware de sdcard\firmware." }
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
    $argList = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$PSCommandPath`"", '-Label', $Label, '-SizeGB', $SizeGB, '-DataGB', $DataGB, '-LogFile', "`"$log`"")
    if ($letter) { $argList += @('-Drive', $letter) }
    if ($DiskNumber -ge 0) { $argList += @('-DiskNumber', $DiskNumber) }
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

    if (-not $p.Empty) {
        # Backup do conteudo atual da particao (inclui o Pi OS da bootfs) e copia local do firmware.
        $d = "${letter}:\"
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
    }
    # Sem o dtb do Pi 500 na copia local nao ha como o cartao iniciar: aborta ANTES de apagar.
    if (-not (Test-Path (Join-Path $fw 'bcm2712-rpi-500.dtb'))) {
        throw 'sem bcm2712-rpi-500.dtb em sdcard\firmware: abortando SEM apagar'
    }
    Say ("Firmware em sdcard\firmware ({0} arquivos)." -f (Get-ChildItem $fw -Recurse -File).Count)

    if (-not $p.Empty) {
        Say "Apagando o disco $n ..."
        Set-Location $env:SystemRoot   # nao deixar o shell dentro do cartao
        Clear-Disk -Number $n -RemoveData -RemoveOEM -Confirm:$false
    }
    # Depois do Clear-Disk o disco continua inicializado (ou fica RAW): garante tabela MBR vazia.
    $style = (Get-Disk -Number $n).PartitionStyle
    if ($style -eq 'RAW') { Initialize-Disk -Number $n -PartitionStyle MBR }
    elseif ($style -ne 'MBR') { Set-Disk -Number $n -PartitionStyle MBR }

    $size = [math]::Min([int64]$SizeGB * 1GB, $p.Disk.Size - 1GB)
    if ($letter) { $part = New-Partition -DiskNumber $n -Size $size -DriveLetter $letter -IsActive -MbrType FAT32 }
    else { $part = New-Partition -DiskNumber $n -Size $size -AssignDriveLetter -IsActive -MbrType FAT32 }
    $letter = [string]$part.DriveLetter
    Format-Volume -DriveLetter $letter -FileSystem FAT32 -NewFileSystemLabel $Label -Confirm:$false -Force | Out-Null
    Say "Particao FAT32 '$Label' criada em ${letter}:"

    # Particao de dados crus (tipo MBR 0xDA = "dados sem sistema de arquivos"), sem letra de unidade.
    $dgb = Get-DataGB $p.Disk.Size ([math]::Floor($size / 1GB))
    if ($dgb -gt 0) {
        $dp = New-Partition -DiskNumber $n -Size ([int64]$dgb * 1GB) -MbrType IFS
        try { Set-Partition -DiskNumber $n -PartitionNumber $dp.PartitionNumber -MbrType ([uint16]0xDA) } catch { }
        # Confere no setor 0 (so leitura) se o tipo ficou 0xDA; o Windows pode nao aceitar este valor.
        $tipos = @()
        try {
            $fsd = [IO.File]::Open("\\.\PhysicalDrive$n", 'Open', 'Read', 'ReadWrite')
            $mbr = New-Object byte[] 512
            [void]$fsd.Read($mbr, 0, 512)
            $fsd.Close()
            $tipos = 0..3 | ForEach-Object { $mbr[446 + 16 * $_ + 4] }
        } catch { }
        if ($tipos -contains 0xDA) { Say "Particao crua 0xDA de $dgb GB criada (numero $($dp.PartitionNumber))." }
        else { Say "[AVISO] particao de dados criada ($dgb GB), mas o tipo 0xDA nao foi confirmado (tipos no MBR: $($tipos -join ',')); o kernel so reconhece 0xDA." }
    }

    Copy-Item (Join-Path $fw '*') "${letter}:\" -Recurse -Force
    Say 'Firmware copiado. Agora rode Montar imagem e Gravar para instalar o LeanOS.'
    Say '[WIPE-OK]'
} catch {
    Say "[ERRO] $($_.Exception.Message)"
    exit 1
}
