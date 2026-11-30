# Testa o ray tracer com THREADS SO PELO TECLADO, sem D6 (QEMU virt, 4 nucleos): F11 abre o app (tecla 11 do D6),
# F1 mede com 1 thread, F4 mede com 4 threads (todas no mesmo processo). Confere pela UART que as threads
# auxiliares nasceram e que 4 threads rendem mais Mpix/s que 1, e na captura que a cena foi desenhada.
#   .\scripts\qemu-raytrace-test.ps1
param([int]$Seconds = 66)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

& (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Seconds $Seconds -Monitor @{ 26 = 'sendkey f11'; 30 = 'sendkey f1'; 48 = 'sendkey f4' } | Out-Null
$serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw -ErrorAction Stop
$bad = 0
if ($serial.Contains('[raytrace] modo grafico')) { Write-Host "  ok     raytrace em modo grafico" } else { Write-Host "  FALTA  raytrace em modo grafico"; $bad++ }
if ($serial.Contains('[raytrace] 3 threads auxiliares')) { Write-Host "  ok     3 threads auxiliares criadas no mesmo processo" } else { Write-Host "  FALTA  3 threads auxiliares"; $bad++ }
if ($serial -match 'panic') { Write-Host "  FALHA  panic na saida"; $bad++ }
$rate = @{}
foreach ($m in [regex]::Matches($serial, '\[raytrace\] threads (\d) \| (\d+) quadros/s \| render (\d+) us \| resolucao 1:(\d+) \| (\d+) Mpix/s\*10')) {
    $rate[[int]$m.Groups[1].Value] = [int]$m.Groups[5].Value   # a ultima medida de cada contagem
}
if ($rate.ContainsKey(1) -and $rate.ContainsKey(4) -and $rate[1] -gt 0) {
    $ganho = [math]::Round($rate[4] / $rate[1], 2)
    Write-Host ("  info   1 thread = {0}.{1} Mpix/s; 4 threads = {2}.{3} Mpix/s (ganho x{4})" -f [int][math]::Floor($rate[1] / 10), ($rate[1] % 10), [int][math]::Floor($rate[4] / 10), ($rate[4] % 10), $ganho)
    if ($ganho -ge 1.8) { Write-Host "  ok     4 threads rendem pelo menos 1,8x mais que 1" } else { Write-Host "  FALTA  ganho de 4 threads (x$ganho, esperado >= 1,8)"; $bad++ }
} else { Write-Host "  FALTA  medidas de 1 e de 4 threads na UART"; $bad++ }
& python scripts/check-raytrace-shot.py (Join-Path $root 'out\test-screen.png')
if ($LASTEXITCODE -ne 0) { Write-Host "  FALHA  captura do ray tracer"; $bad++ }
if ($bad -gt 0) { Write-Host "$bad problema(s). Veja out\test-serial.txt"; exit 1 }
Write-Host "Ray tracer com threads (sem D6): ok."
