# Testa o painel do sistema (sysmon) SO PELO TECLADO, sem D6 (QEMU virt, 4 nucleos): F9 abre o app
# (tecla 9 do D6) e F1 liga 4 "queimadores" de carga; confere pela UART que pelo menos 2 nucleos
# passam de 50% e, na captura de tela, que as linhas coloridas dos nucleos estao desenhadas.
#   .\scripts\qemu-sysmon-test.ps1
param([int]$Seconds = 58)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$mon = @{ 26 = 'sendkey f9'; 32 = 'sendkey f1'; 34 = 'sendkey f1'; 36 = 'sendkey f1'; 38 = 'sendkey f1' }
& (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Seconds $Seconds -Monitor $mon | Out-Null
$serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw -ErrorAction Stop
$bad = 0
if ($serial.Contains('[sysmon] modo grafico')) { Write-Host "  ok     sysmon em modo grafico" } else { Write-Host "  FALTA  sysmon em modo grafico"; $bad++ }
if ($serial -match 'panic') { Write-Host "  FALHA  panic na saida"; $bad++ }
$busy2 = $false; $maxCores = 0
foreach ($m in [regex]::Matches($serial, '\[sysmon\] cargas (\d+)% (\d+)% (\d+)% (\d+)% \| temp (-?\d+) mC \| clock (\d+) MHz \| queimadores (\d+)')) {
    $n = 0; foreach ($i in 1..4) { if ([int]$m.Groups[$i].Value -ge 50) { $n++ } }
    if ($n -gt $maxCores) { $maxCores = $n }
}
if ($maxCores -ge 2) { Write-Host "  ok     carga: ate $maxCores nucleos acima de 50% com os queimadores" }
else { Write-Host "  FALTA  carga: so $maxCores nucleo(s) acima de 50%"; $bad++ }
& python scripts/check-sysmon-shot.py (Join-Path $root 'out\test-screen.png')
if ($LASTEXITCODE -ne 0) { Write-Host "  FALHA  captura do painel"; $bad++ }
if ($bad -gt 0) { Write-Host "$bad problema(s). Veja out\test-serial.txt"; exit 1 }
Write-Host "Painel do sistema pelo teclado (sem D6): ok."
