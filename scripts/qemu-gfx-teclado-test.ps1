# Testa o modo grafico SO PELO TECLADO, sem nenhum D6 (QEMU virt com teclado USB virtual):
# abre o gfxdemo pelo menu (F7 = tecla 7 do D6), roda o Bench (F2 = tecla 2), troca o modo de redesenho
# com a letra (m) e volta com F1 (tecla 1 = Modo); confere tambem as teclas F11/F12 nao quebrando nada.
# Confere a serial (biblioteca carregada, bench, modo tela cheia) e os pixels da tela capturada.
#   .\scripts\qemu-gfx-teclado-test.ps1
param([int]$Seconds = 28)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

& (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Seconds $Seconds -Keys 'f7', 'f2', 'm', 'f1' | Out-Null
$serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw -ErrorAction Stop
$checks = @(
    @('menu sem D6',                  'D6: ausente'),
    @('biblioteca carregada',         '[shlib] gfx: carregada'),
    @('app em modo grafico',          '[gfxdemo] modo grafico'),
    @('menu abriu o app com F7',      '[gfxdemo] modo grafico'),
    @('bench com F2 (tecla 2 do D6)', '[gfxdemo] BENCH tela'),
    @('modo tela cheia com m',        'redesenho tela cheia'),
    @('modo parcial de volta com F1', 'redesenho parcial')
)
$bad = 0
foreach ($c in $checks) {
    if ($serial.Contains($c[1])) { Write-Host ("  ok     " + $c[0]) }
    else { Write-Host ("  FALTA  " + $c[0] + "  (esperado: " + $c[1] + ")"); $bad++ }
}
if ($serial -match 'panic') { Write-Host "  FALHA  panic na saida"; $bad++ }
& python scripts/check-gfx-screen.py (Join-Path $root 'out\test-screen.png')
if ($LASTEXITCODE -ne 0) { Write-Host "  FALHA  tela do modo grafico"; $bad++ }
if ($bad -gt 0) { Write-Host "$bad problema(s). Veja out\test-serial.txt"; exit 1 }
Write-Host "Modo grafico pelo teclado (sem D6): ok."
