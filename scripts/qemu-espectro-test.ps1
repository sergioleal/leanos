# Testa o analisador de audio (espectro) SO PELO TECLADO, sem D6 (QEMU virt): F10 abre o app (tecla 10 do
# D6). O QEMU nao tem entrada de audio USB, entao o app usa o sinal de DEMONSTRACAO (as 6 cordas do violao,
# 2 s cada): o teste confere que o AFINADOR acerta as notas E2 A2 D3 G3 B3 E4 e que a captura de tela tem o
# osciloscopio, o espectro e a agulha do afinador desenhados.
#   .\scripts\qemu-espectro-test.ps1
param([int]$Seconds = 50)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

& (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Seconds $Seconds -Monitor @{ 26 = 'sendkey f10' } | Out-Null
$serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw -ErrorAction Stop
$bad = 0
if ($serial.Contains('[espectro] modo grafico')) { Write-Host "  ok     espectro em modo grafico" } else { Write-Host "  FALTA  espectro em modo grafico"; $bad++ }
if ($serial.Contains('fonte demo')) { Write-Host "  ok     sem entrada de audio: usou a demonstracao" } else { Write-Host "  FALTA  fonte demo"; $bad++ }
foreach ($n in 'E2', 'A2', 'D3', 'G3', 'B3', 'E4') {
    if ($serial -match "nota $n [+-]\d+ cents") { Write-Host "  ok     afinador acertou $n" }
    else { Write-Host "  FALTA  afinador acertou $n"; $bad++ }
}
if ($serial -match 'panic') { Write-Host "  FALHA  panic na saida"; $bad++ }
& python scripts/check-espectro-shot.py (Join-Path $root 'out\test-screen.png')
if ($LASTEXITCODE -ne 0) { Write-Host "  FALHA  captura do analisador"; $bad++ }
if ($bad -gt 0) { Write-Host "$bad problema(s). Veja out\test-serial.txt"; exit 1 }
Write-Host "Analisador de audio pelo teclado (sem D6): ok."
