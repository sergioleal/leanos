# Gera uma imagem de cartão SD com MBR + uma partição FAT32 para testar no QEMU:
#   /leiame.txt
#   /bin/<programas de usuário>   (nomes em minúsculas e a caixa conta: VFAT/flags NT, como o kernel grava)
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

# Nomes como o kernel e o Windows gravam: 8.3 numa caixa só = entrada curta + flags NT (0x08 base
# minuscula, 0x10 extensao minuscula); o resto = entradas VFAT (nome longo UTF-16) + apelido "BASE~N.EXT".
$script:shortChars = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!#$%&()-@^_{}~' + "'" + '`'
function Test-ShortPart([string]$part) { foreach ($c in $part.ToCharArray()) { if ($script:shortChars.IndexOf($c) -lt 0) { return $false } }; $true }
function Get-LfnChecksum([byte[]]$short) { $sum = 0; foreach ($b in $short) { $sum = ((($sum -band 1) -shl 7) + ($sum -shr 1) + $b) -band 0xFF }; $sum }
function New-Entries([string]$name, [int]$attr, [long]$cluster, [long]$size, $taken) {
    $dot = $name.LastIndexOf('.')
    if ($dot -gt 0) { $base = $name.Substring(0, $dot); $ext = $name.Substring($dot + 1) } else { $base = $name; $ext = '' }
    $mixed = { param($t) ($t -cmatch '[a-z]') -and ($t -cmatch '[A-Z]') }
    $pure = $base.Length -ge 1 -and $base.Length -le 8 -and $ext.Length -le 3 -and (Test-ShortPart $base) -and (Test-ShortPart $ext) -and -not $name.EndsWith('.') -and -not (& $mixed $base) -and -not (& $mixed $ext)
    $nt = 0
    if ($pure) {
        $short = $base.ToUpper().PadRight(8) + $ext.ToUpper().PadRight(3)
        if ($taken.Contains($short)) { $pure = $false }
        else {
            if ($base -cmatch '[a-z]') { $nt = $nt -bor 0x08 }
            if ($ext -cmatch '[a-z]') { $nt = $nt -bor 0x10 }
        }
    }
    $lfn = @()
    if (-not $pure) {
        $clean = (-join ($base.ToUpper().ToCharArray() | Where-Object { $script:shortChars.IndexOf($_) -ge 0 }))
        if ($clean.Length -gt 6) { $clean = $clean.Substring(0, 6) }
        if ($clean.Length -eq 0) { $clean = '_' }
        $e3 = (-join ($ext.ToUpper().ToCharArray() | Where-Object { $script:shortChars.IndexOf($_) -ge 0 }))
        if ($e3.Length -gt 3) { $e3 = $e3.Substring(0, 3) }
        for ($n = 1; $n -le 9999; $n++) {
            $tail = "~$n"; $keep = [math]::Min($clean.Length, 8 - $tail.Length)
            $short = ($clean.Substring(0, $keep) + $tail).PadRight(8) + $e3.PadRight(3)
            if (-not $taken.Contains($short)) { break }
        }
        $chk = Get-LfnChecksum (Ascii $short)
        $units = [Text.Encoding]::Unicode.GetBytes($name)
        $count = [math]::Ceiling($units.Length / 26)
        $offs = 1, 3, 5, 7, 9, 14, 16, 18, 20, 22, 24, 28, 30
        for ($ord = $count; $ord -ge 1; $ord--) {
            $e = New-Object byte[] 32
            $e[0] = $ord -bor $(if ($ord -eq $count) { 0x40 } else { 0 }); $e[11] = 0x0F; $e[13] = $chk
            for ($k = 0; $k -lt 13; $k++) {
                $idx = ($ord - 1) * 13 + $k
                if ($idx * 2 + 1 -lt $units.Length) { $lo = $units[$idx * 2]; $hi = $units[$idx * 2 + 1] }
                elseif ($idx * 2 -eq $units.Length) { $lo = 0; $hi = 0 }
                else { $lo = 0xFF; $hi = 0xFF }
                $e[$offs[$k]] = $lo; $e[$offs[$k] + 1] = $hi
            }
            $lfn += , $e
        }
    }
    [void]$taken.Add($short)
    $se = New-Object byte[] 32
    [Array]::Copy((Ascii $short), $se, 11)
    $se[11] = $attr; $se[12] = $nt
    foreach ($o in 14, 22) { $se[$o] = $fatTime -band 0xFF; $se[$o + 1] = $fatTime -shr 8 }
    foreach ($o in 16, 18, 24) { $se[$o] = $fatDate -band 0xFF; $se[$o + 1] = $fatDate -shr 8 }
    $se[20] = ($cluster -shr 16) -band 0xFF; $se[21] = ($cluster -shr 24) -band 0xFF
    $se[26] = $cluster -band 0xFF; $se[27] = ($cluster -shr 8) -band 0xFF
    for ($i = 0; $i -lt 4; $i++) { $se[28 + $i] = ($size -shr (8 * $i)) -band 0xFF }
    return , ($lfn + , $se)
}
function Add-Entries([long]$offset, $entries) { foreach ($e in $entries) { Set-Bytes $offset $e; $offset += 32 }; $offset }
function Write-File([byte[]]$data) {
    $c = New-Chain $data.Length
    Set-Bytes (Get-ClusterOffset $c) $data
    $c
}

# --- Conteúdo -------------------------------------------------------------------
# cluster 2 (RootClus no BPB): raiz com folga para nomes longos. Cresce com os arquivos da raiz (modelos, IRs, extras;
# ate 4 entradas de 32 B por nome longo): com 2 KiB fixos so cabem 64 entradas e o resto invadia o /bin.
$nRaiz = @(Get-ChildItem (Join-Path (Split-Path -Parent $PSScriptRoot) 'models\nam') -Filter '*.nbn' -ErrorAction SilentlyContinue).Count +
    @(Get-ChildItem (Join-Path (Split-Path -Parent $PSScriptRoot) 'models\ir') -Filter '*.nbi' -ErrorAction SilentlyContinue).Count
if ($env:LEANOS_SD_EXTRA -and (Test-Path $env:LEANOS_SD_EXTRA)) { $nRaiz += @(Get-ChildItem $env:LEANOS_SD_EXTRA -File).Count }
$root = New-Chain ([math]::Max(2048, 512 + 128 * $nRaiz))
$bin = New-Chain 4096           # /bin
$plg = New-Chain 1024           # /plugins (plugins LOPS, out\plugins\*.plg)

$leiame = (Ascii "Ola! Este arquivo veio do cartao SD, lido pelo driver SDHCI`ne pelo sistema de arquivos FAT32 do LeanOS.`n")
$leiameC = Write-File $leiame

$binEntries = New-Object System.Collections.Generic.List[byte[]]
$binEntries.Add((New-Entry '.' '' 0x10 $bin 0)); $binEntries.Add((New-Entry '..' '' 0x10 0 0))
$binTaken = New-Object 'System.Collections.Generic.HashSet[string]'
$rootTaken = New-Object 'System.Collections.Generic.HashSet[string]'
. (Join-Path $PSScriptRoot 'programs.ps1')
foreach ($prog in Get-ProgramNames) {
    $path = Join-Path $UserDir $prog
    # Com layout do estudio (LEANOS_DECK_DIR) so os apps das teclas sao compilados: o resto fica de fora do cartao simulado.
    if (-not (Test-Path $path) -and $env:LEANOS_DECK_DIR) { continue }
    if (-not (Test-Path $path)) { throw "programa nao encontrado: $path (rode scripts\build.ps1 antes)" }
    $data = [IO.File]::ReadAllBytes($path)
    $c = Write-File $data
    foreach ($e in (New-Entries $prog 0x20 $c $data.Length $binTaken)) { $binEntries.Add($e) }
}
$o = Get-ClusterOffset $bin
foreach ($e in $binEntries) { Set-Bytes $o $e; $o += 32 }

# /plugins: modulos de plugin LOPS gerados por scripts\build-plugins.ps1 (se existirem).
$plgEntries = New-Object System.Collections.Generic.List[byte[]]
$plgEntries.Add((New-Entry '.' '' 0x10 $plg 0)); $plgEntries.Add((New-Entry '..' '' 0x10 0 0))
$plgSrc = Join-Path (Split-Path -Parent $PSScriptRoot) 'out\plugins'
$plgTaken = New-Object 'System.Collections.Generic.HashSet[string]'
foreach ($m in Get-ChildItem $plgSrc -Filter '*.plg' -ErrorAction SilentlyContinue) {
    $data = [IO.File]::ReadAllBytes($m.FullName)
    $c = Write-File $data
    foreach ($e in (New-Entries ($m.Name.ToLower()) 0x20 $c $data.Length $plgTaken)) { $plgEntries.Add($e) }
}
$o = Get-ClusterOffset $plg
foreach ($e in $plgEntries) { Set-Bytes $o $e; $o += 32 }

$o = Get-ClusterOffset $root
Set-Bytes $o (New-Entry 'LEANOS' '' 0x08 0 0); $o += 32        # rótulo do volume
$o = Add-Entries $o (New-Entries 'leiame.txt' 0x20 $leiameC $leiame.Length $rootTaken)
$o = Add-Entries $o (New-Entries 'bin' 0x10 $bin 0 $rootTaken)
$o = Add-Entries $o (New-Entries 'plugins' 0x10 $plg 0 $rootTaken)
# Modelos NAM convertidos (models\nam\*.nbn, fora do git), para testar o nambench no QEMU.
$models = Join-Path (Split-Path -Parent $PSScriptRoot) 'models\nam'
foreach ($m in Get-ChildItem $models -Filter '*.nbn' -ErrorAction SilentlyContinue) {
    $data = [IO.File]::ReadAllBytes($m.FullName)
    $c = Write-File $data
    $o = Add-Entries $o (New-Entries ($m.Name.ToLower()) 0x20 $c $data.Length $rootTaken)
}
# IRs convertidas (models\ir\*.nbi, fora do git), para testar as cadeias com IR no QEMU.
$irs = Join-Path (Split-Path -Parent $PSScriptRoot) 'models\ir'
foreach ($m in Get-ChildItem $irs -Filter '*.nbi' -ErrorAction SilentlyContinue) {
    $data = [IO.File]::ReadAllBytes($m.FullName)
    $c = Write-File $data
    $o = Add-Entries $o (New-Entries ($m.Name.ToLower()) 0x20 $c $data.Length $rootTaken)
}

# Arquivos extras na raiz (so para testes, ex.: scripts do shell): LEANOS_SD_EXTRA=<pasta>.
if ($env:LEANOS_SD_EXTRA -and (Test-Path $env:LEANOS_SD_EXTRA)) {
    foreach ($m in Get-ChildItem $env:LEANOS_SD_EXTRA -File) {
        $data = [IO.File]::ReadAllBytes($m.FullName)
        $c = Write-File $data
        $o = Add-Entries $o (New-Entries $m.Name 0x20 $c $data.Length $rootTaken)   # o nome exato do arquivo (a caixa conta)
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
