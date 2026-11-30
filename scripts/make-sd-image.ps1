# Gera uma imagem de cartão SD com MBR + uma partição FAT32 para testar no QEMU:
#   /LEIAME.TXT
#   /BIN/<programas de usuário>
# Formato FAT32: "Microsoft FAT Specification" (fatgen103) e OSDev Wiki "FAT".
param(
    [string]$Out = (Join-Path (Split-Path -Parent $PSScriptRoot) 'out\sd.img'),
    [string]$UserDir = (Join-Path (Split-Path -Parent $PSScriptRoot) 'target\user\aarch64-unknown-none-softfloat\release'),
    [int]$SizeMB = 64,   # o QEMU exige tamanho potência de 2
    [int]$SectorsPerCluster = 1   # 1 no teste padrão; 8-16 imita um cartão formatado pelo Windows
)
$ErrorActionPreference = 'Stop'

$img = New-Object byte[] ($SizeMB * 1MB)
function Set-U16([long]$o, [long]$v) { $img[$o] = $v -band 0xFF; $img[$o + 1] = ($v -shr 8) -band 0xFF }
function Set-U32([long]$o, [long]$v) { for ($i = 0; $i -lt 4; $i++) { $img[$o + $i] = ($v -shr (8 * $i)) -band 0xFF } }
function Set-Bytes([long]$o, [byte[]]$b) { [Array]::Copy($b, 0, $img, $o, $b.Length) }
function Ascii([string]$s) { [Text.Encoding]::ASCII.GetBytes($s) }

# --- Geometria ------------------------------------------------------------
$partStart = 2048                       # setor onde a partição começa (1 MiB)
$partSectors = $SizeMB * 2048 - $partStart
$rsvd = 32; $nfats = 2; $spc = $SectorsPerCluster   # setores (512 bytes) por cluster
$fatsz = [math]::Ceiling((($partSectors - $rsvd) / $spc + 2) * 4 / 512)
$dataStart = $rsvd + $nfats * $fatsz    # setor (relativo à partição) do cluster 2
$clusters = [math]::Floor(($partSectors - $dataStart) / $spc)
$vol = $partStart * 512                 # byte onde a partição começa na imagem

# --- MBR --------------------------------------------------------------------
$img[446] = 0x00; $img[447] = 0xFE; $img[448] = 0xFF; $img[449] = 0xFF
$img[450] = 0x0C                        # tipo: FAT32 com LBA
$img[451] = 0xFE; $img[452] = 0xFF; $img[453] = 0xFF
Set-U32 454 $partStart; Set-U32 458 $partSectors
$img[510] = 0x55; $img[511] = 0xAA

# --- Setor de boot (BPB) ------------------------------------------------------
Set-Bytes $vol ([byte[]](0xEB, 0x58, 0x90)); Set-Bytes ($vol + 3) (Ascii 'LEANOS  ')
Set-U16 ($vol + 11) 512; $img[$vol + 13] = $spc; Set-U16 ($vol + 14) $rsvd; $img[$vol + 16] = $nfats
$img[$vol + 21] = 0xF8; Set-U16 ($vol + 24) 63; Set-U16 ($vol + 26) 255
Set-U32 ($vol + 28) $partStart; Set-U32 ($vol + 32) $partSectors; Set-U32 ($vol + 36) $fatsz
Set-U32 ($vol + 44) 2; Set-U16 ($vol + 48) 1; Set-U16 ($vol + 50) 6
$img[$vol + 64] = 0x80; $img[$vol + 66] = 0x29; Set-U32 ($vol + 67) 0x52555354
Set-Bytes ($vol + 71) (Ascii 'LEANOS     '); Set-Bytes ($vol + 82) (Ascii 'FAT32   ')
$img[$vol + 510] = 0x55; $img[$vol + 511] = 0xAA
[Array]::Copy($img, $vol, $img, $vol + 6 * 512, 512)   # cópia de segurança do setor de boot

# --- Alocação de clusters ---------------------------------------------------
$script:next = 2
function Set-Fat([long]$cluster, [long]$value) {
    for ($f = 0; $f -lt $nfats; $f++) { Set-U32 ($vol + ($rsvd + $f * $fatsz) * 512 + $cluster * 4) $value }
}
function Get-ClusterOffset([long]$c) { $vol + ($dataStart + ($c - 2) * $spc) * 512 }
function New-Chain([long]$bytes) {
    $n = [math]::Max(1, [math]::Ceiling($bytes / (512 * $spc)))
    $first = $script:next
    for ($i = 0; $i -lt $n; $i++) {
        $c = $first + $i
        Set-Fat $c ($(if ($i -eq $n - 1) { 0x0FFFFFFF } else { $c + 1 }))
    }
    $script:next += $n
    $first
}
Set-Fat 0 0x0FFFFFF8; Set-Fat 1 0x0FFFFFFF

# Entrada de diretório (32 bytes) com nome 8.3
$fatDate = ((2026 - 1980) -shl 9) -bor (11 -shl 5) -bor 28; $fatTime = 12 -shl 11
function New-Entry([string]$name, [string]$ext, [int]$attr, [long]$cluster, [long]$size) {
    $e = New-Object byte[] 32
    [Array]::Copy((Ascii ($name.ToUpper().PadRight(8).Substring(0, 8) + $ext.ToUpper().PadRight(3).Substring(0, 3))), $e, 11)
    $e[11] = $attr
    foreach ($o in 14, 22) { $e[$o] = $fatTime -band 0xFF; $e[$o + 1] = $fatTime -shr 8 }
    foreach ($o in 16, 18, 24) { $e[$o] = $fatDate -band 0xFF; $e[$o + 1] = $fatDate -shr 8 }
    $e[20] = ($cluster -shr 16) -band 0xFF; $e[21] = ($cluster -shr 24) -band 0xFF
    $e[26] = $cluster -band 0xFF; $e[27] = ($cluster -shr 8) -band 0xFF
    for ($i = 0; $i -lt 4; $i++) { $e[28 + $i] = ($size -shr (8 * $i)) -band 0xFF }
    , $e
}
function Write-File([byte[]]$data) {
    $c = New-Chain $data.Length
    Set-Bytes (Get-ClusterOffset $c) $data
    $c
}

# --- Conteúdo -------------------------------------------------------------------
$root = New-Chain 512           # cluster 2 (RootClus no BPB)
$bin = New-Chain 1024           # /BIN (2 clusters = até 32 entradas)

$leiame = (Ascii "Ola! Este arquivo veio do cartao SD, lido pelo driver SDHCI`ne pelo sistema de arquivos FAT32 do LeanOS.`n")
$leiameC = Write-File $leiame

$binEntries = New-Object System.Collections.Generic.List[byte[]]
$binEntries.Add((New-Entry '.' '' 0x10 $bin 0)); $binEntries.Add((New-Entry '..' '' 0x10 0 0))
. (Join-Path $PSScriptRoot 'programs.ps1')
foreach ($prog in Get-ProgramNames) {
    $path = Join-Path $UserDir $prog
    if (-not (Test-Path $path)) { throw "programa nao encontrado: $path (rode scripts\build.ps1 antes)" }
    $data = [IO.File]::ReadAllBytes($path)
    $c = Write-File $data
    $binEntries.Add((New-Entry $prog '' 0x20 $c $data.Length))
}
$o = Get-ClusterOffset $bin
foreach ($e in $binEntries) { Set-Bytes $o $e; $o += 32 }

$o = Get-ClusterOffset $root
Set-Bytes $o (New-Entry 'LEANOS' '' 0x08 0 0); $o += 32        # rótulo do volume
Set-Bytes $o (New-Entry 'LEIAME' 'TXT' 0x20 $leiameC $leiame.Length); $o += 32
Set-Bytes $o (New-Entry 'BIN' '' 0x10 $bin 0); $o += 32
# Modelos NAM convertidos (models\nam\*.nbn, fora do git), para testar o nambench no QEMU.
$models = Join-Path (Split-Path -Parent $PSScriptRoot) 'models\nam'
foreach ($m in Get-ChildItem $models -Filter '*.nbn' -ErrorAction SilentlyContinue) {
    $data = [IO.File]::ReadAllBytes($m.FullName)
    $c = Write-File $data
    Set-Bytes $o (New-Entry ([IO.Path]::GetFileNameWithoutExtension($m.Name).ToUpper()) 'NBN' 0x20 $c $data.Length); $o += 32
}
# IRs convertidas (models\ir\*.nbi, fora do git), para testar as cadeias com IR no QEMU.
$irs = Join-Path (Split-Path -Parent $PSScriptRoot) 'models\ir'
foreach ($m in Get-ChildItem $irs -Filter '*.nbi' -ErrorAction SilentlyContinue) {
    $data = [IO.File]::ReadAllBytes($m.FullName)
    $c = Write-File $data
    Set-Bytes $o (New-Entry ([IO.Path]::GetFileNameWithoutExtension($m.Name).ToUpper()) 'NBI' 0x20 $c $data.Length); $o += 32
}

# Arquivos extras na raiz (so para testes, ex.: scripts do shell): LEANOS_SD_EXTRA=<pasta>.
if ($env:LEANOS_SD_EXTRA -and (Test-Path $env:LEANOS_SD_EXTRA)) {
    foreach ($m in Get-ChildItem $env:LEANOS_SD_EXTRA -File) {
        $data = [IO.File]::ReadAllBytes($m.FullName)
        $c = Write-File $data
        Set-Bytes $o (New-Entry ([IO.Path]::GetFileNameWithoutExtension($m.Name).ToUpper()) ([IO.Path]::GetExtension($m.Name).TrimStart('.').ToUpper()) 0x20 $c $data.Length); $o += 32
    }
}

# --- FSInfo -------------------------------------------------------------------------
$fsi = $vol + 512
Set-U32 $fsi 0x41615252; Set-U32 ($fsi + 484) 0x61417272
Set-U32 ($fsi + 488) ($clusters - ($script:next - 2)); Set-U32 ($fsi + 492) $script:next
Set-U32 ($fsi + 508) 0xAA550000

New-Item -ItemType Directory -Force (Split-Path $Out) | Out-Null
[IO.File]::WriteAllBytes($Out, $img)
Write-Host "SD: $Out ($SizeMB MiB, FAT32, $($script:next - 2) clusters usados de $clusters)"
