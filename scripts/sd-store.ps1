# Grava a REGIAO CRUA do armazenamento do LeanOS (docs\STORE.md) na particao MBR 0xDA do cartao:
# superbloco + pacote (amps, IRs, boards, setlist, midia...) + log. NAO mexe na FAT32 (isso e o
# sd-install.ps1) e so escreve dentro da particao 0xDA criada pelo sd-wipe.ps1.
#
#   .\scripts\sd-store.ps1 -Dados C:\tmp\apps\vstboard\dados -DryRun   mostra o plano (nao grava)
#   .\scripts\sd-store.ps1 -Dados C:\tmp\apps\vstboard\dados           importa do VSTBoard e grava
#   .\scripts\sd-store.ps1 -Pkg out\store\meu.pkg                      grava um pacote ja montado
#   -Formata   recria a regiao do zero (APAGA o log: presets/estado salvos no cartao)
#   -Drive D:  letra da FAT do cartao (senao acha o removivel com cara de Raspberry Pi)
#
# Sem -Formata, uma regiao que ja existe (mesmo tamanho) so tem o PACOTE regravado: o log, com os
# presets do usuario, e preservado. Queda de energia no meio da gravacao do pacote deixa "sem pacote"
# (o cabecalho vai por ultimo), nunca um pacote pela metade.
#
# Seguranca (tudo conferido ANTES de gravar): disco removivel USB/SD que nao seja o do sistema/boot,
# com uma particao de tipo 0xDA; o pacote e validado; a ferramenta confere o que gravou lendo de volta.
# Escrever no disco fisico exige administrador (o UAC aparece, como no sd-wipe).
param(
    [string]$Drive,
    [string]$Dados,
    [string]$Pkg,
    [switch]$Formata,
    [switch]$DryRun,
    [string]$LogFile
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
function Say($msg) { Write-Host $msg; if ($LogFile) { Add-Content -Path $LogFile -Value $msg -Encoding ascii } }

function Test-SafeDisk($disk) {
    if ($disk.IsSystem -or $disk.IsBoot) { throw "disco $($disk.Number) e o do sistema/boot do Windows; recuso" }
    if ($disk.BusType -notin 'USB', 'SD', 'MMC') { throw "disco $($disk.Number) e do tipo $($disk.BusType), nao USB/SD; recuso" }
    if ($disk.Size -gt 4TB) { throw "disco $($disk.Number) tem $([math]::Round($disk.Size/1GB)) GB: grande demais; recuso" }
}

function Find-Disk {
    if (-not $Drive) {
        $found = @(Get-Volume | Where-Object { $_.DriveType -eq 'Removable' -and $_.DriveLetter } | Where-Object {
            $r = "$($_.DriveLetter):\"
            (Test-Path ($r + 'start4.elf')) -or (Test-Path ($r + 'bcm2712-rpi-500.dtb'))
        })
        if ($found.Count -eq 0) { throw 'nenhum cartao do Raspberry Pi encontrado (removivel com start4.elf)' }
        if ($found.Count -gt 1) { throw 'mais de um cartao encontrado; use -Drive X:' }
        $letter = [string]$found[0].DriveLetter
    } else { $letter = $Drive.Trim().TrimEnd('\', ':').ToUpper() }
    $vol = Get-Volume -DriveLetter $letter -ErrorAction SilentlyContinue
    if (-not $vol) { throw "${letter}: nao existe" }
    if ($vol.DriveType -ne 'Removable') { throw "${letter}: nao e removivel (tipo: $($vol.DriveType)); recuso" }
    $disk = Get-Disk -Number (Get-Partition -DriveLetter $letter).DiskNumber
    Test-SafeDisk $disk
    $disk
}

$disk = Find-Disk
$n = $disk.Number
$raw = @(Get-Partition -DiskNumber $n | Where-Object { $_.MbrType -eq 218 })
if ($raw.Count -eq 0) { throw "o disco $n nao tem particao de tipo 0xDA: rode o passo 'Zerar cartao' (sd-wipe) primeiro" }
if ($raw.Count -gt 1) { throw "o disco $n tem $($raw.Count) particoes 0xDA; so uma e esperada" }
$part = $raw[0]
$off = [int64]($part.Offset / 512)
$setores = [int64]($part.Size / 512)

# Ferramenta e pacote (feitos sem administrador).
$exe = Join-Path $root 'store\target\x86_64-pc-windows-msvc\release\storepack.exe'
# No PowerShell 5.1 o stderr de programa nativo vira erro fatal com 'Stop': roda com 'Continue' e olha o codigo de saida.
function Invoke-Native([scriptblock]$cmd) {
    $old = $ErrorActionPreference; $ErrorActionPreference = 'Continue'
    try { $out = & $cmd 2>&1 | ForEach-Object { "$_" } } finally { $ErrorActionPreference = $old }
    $out
}
$cargoOut = Invoke-Native { cargo build --release --quiet --target x86_64-pc-windows-msvc --manifest-path (Join-Path $root 'store\Cargo.toml') }
if (-not (Test-Path $exe)) { $cargoOut | Select-Object -First 15 | ForEach-Object { Write-Host $_ }; throw 'storepack nao compilou (cargo build --release --target x86_64-pc-windows-msvc --manifest-path store\Cargo.toml)' }
if (-not $Pkg) {
    if (-not $Dados) { throw 'informe -Dados <pasta de dados do VSTBoard> ou -Pkg <arquivo.pkg>' }
    $Pkg = Join-Path $root 'out\store\data.pkg'
    New-Item -ItemType Directory -Force (Split-Path $Pkg) | Out-Null
    Invoke-Native { & $exe import $Dados $Pkg } | ForEach-Object { Write-Host $_ }
    if ($LASTEXITCODE -ne 0) { throw 'storepack import falhou' }
}
if (-not (Test-Path $Pkg)) { throw "pacote nao existe: $Pkg" }
Invoke-Native { & $exe verify $Pkg } | ForEach-Object { Write-Host $_ }
if ($LASTEXITCODE -ne 0) { throw "pacote invalido: $Pkg" }
$pkgMiB = [math]::Round((Get-Item $Pkg).Length / 1MB, 1)

Say ("Disco {0}: {1}, {2:N1} GB, {3}" -f $n, $disk.FriendlyName, ($disk.Size / 1GB), $disk.BusType)
Say ("Particao 0xDA: numero {0}, {1:N2} GB, inicio no setor {2}" -f $part.PartitionNumber, ($part.Size / 1GB), $off)
Say ("Plano: gravar o pacote ({0} MiB) {1}" -f $pkgMiB, $(if ($Formata) { 'e RECRIAR a regiao (superbloco + log vazio: APAGA o log)' } else { 'na regiao (se ja existe com o mesmo tamanho, o log e preservado)' }))

$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
$alvo = "\\.\PhysicalDrive$n"
$extra = @(); if ($Formata) { $extra += '--formata' }

if ($DryRun) {
    if ($isAdmin) { Invoke-Native { & $exe write $alvo $setores $Pkg --base-setor $off --dry @extra } | ForEach-Object { Write-Host $_ } }
    else { Say '[dry-run] (sem administrador nao leio o cartao: o superbloco existente so e conferido na gravacao)' }
    Say '[dry-run] nada foi gravado.'
    return
}

# Nao grava ao mesmo tempo que outra sessao monta a imagem ou grava o cartao.
# (O processo elevado, aberto pelo de fora com -LogFile, NAO pega o mutex: o pai ja o segura.)
$lock = $null
if (-not $LogFile) {
    $lock = New-Object System.Threading.Mutex($false, 'Global\LeanOSSdroot')
    if (-not $lock.WaitOne(120000)) { throw 'outra sessao esta mexendo em out\sdroot ou gravando o cartao' }
}
try {
    if (-not $isAdmin) {
        $log = Join-Path $env:TEMP 'leanos-store.log'
        Remove-Item $log -ErrorAction SilentlyContinue
        Write-Host 'Preciso de administrador para escrever no disco: confirme o aviso do Windows (UAC)...'
        $argList = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$PSCommandPath`"", '-Drive', [string]$(if ($Drive) { $Drive } else { '' }), '-Pkg', "`"$Pkg`"", '-LogFile', "`"$log`"")
        if (-not $Drive) { $argList = $argList | Where-Object { $_ -ne '-Drive' -and $_ -ne '' } }
        if ($Formata) { $argList += '-Formata' }
        try { Start-Process powershell -Verb RunAs -WindowStyle Hidden -Wait -ArgumentList $argList }
        catch { throw "UAC recusado ou falhou: $($_.Exception.Message)" }
        $out = if (Test-Path $log) { Get-Content $log } else { @() }
        $out | ForEach-Object { Write-Host $_ }
        if (-not ($out -contains '[STORE-OK]')) { throw 'a regiao NAO foi gravada (veja o log acima)' }
        return
    }
    # Elevado: o Windows nao deixa escrever num disco com volume montado em cima dos setores; a
    # particao 0xDA nao tem volume, entao a escrita direta nela e aceita.
    try {
        Invoke-Native { & $exe write $alvo $setores $Pkg --base-setor $off @extra } | ForEach-Object { Say "$_" }
        if ($LASTEXITCODE -ne 0) { throw 'storepack write falhou' }
        Say '[STORE-OK]'
    } catch { Say "[ERRO] $($_.Exception.Message)"; exit 1 }
} finally { if ($lock) { $lock.ReleaseMutex() } }
