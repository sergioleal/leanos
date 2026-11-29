# Ejeta o cartao SD com seguranca, sem usar o Explorer:
# confere que e um disco removivel, descarrega o cache de escrita, ejeta e confirma que sumiu.
#
#   .\scripts\sd-eject.ps1 -Drive D:
param([Parameter(Mandatory)] [string]$Drive)
$ErrorActionPreference = 'Stop'
$letter = $Drive.Trim().TrimEnd('\', ':').ToUpper()
if ($letter.Length -ne 1) { throw "use uma letra de unidade, ex.: -Drive D:" }
$d = "${letter}:"

$vol = Get-Volume -DriveLetter $letter -ErrorAction SilentlyContinue
if (-not $vol) { throw "$d nao existe (ja foi ejetado?)" }
if ($vol.DriveType -ne 'Removable') { throw "$d nao e um disco removivel (tipo: $($vol.DriveType)); nao vou ejetar" }

# Nao ejeta com o PowerShell dentro do cartao (o Windows recusaria por "em uso").
if ((Get-Location).Path.ToUpper().StartsWith("$d\")) { Set-Location $env:SystemDrive\ }

# 1) Descarrega o que ainda esta no cache do Windows.
Write-VolumeCache -DriveLetter $letter
Write-Host "Cache de $d descarregado."

# 2) Ejeta (o mesmo comando do "Ejetar" do Explorer, sem abrir janela).
$shell = New-Object -ComObject Shell.Application
$shell.Namespace(17).ParseName($d).InvokeVerb('Eject')

# 3) Confirma que a unidade sumiu.
for ($i = 0; $i -lt 20; $i++) {
    Start-Sleep -Milliseconds 500
    if (-not (Test-Path "$d\")) {
        Write-Host "Pronto: $d ejetado. Pode tirar o cartao."
        return
    }
}
throw "$d continua montado: algum programa esta usando o cartao (Explorer, antivirus, outra sessao). Feche e rode de novo."
