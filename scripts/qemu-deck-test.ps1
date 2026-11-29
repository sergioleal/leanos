# Teste do layout do estudio D6 no QEMU: com scripts\testdata\deck (3 apps nas teclas: calc, midimon,
# shot; duas paginas) confere que
#   - o menu sai do LAYOUT.TXT (pagina 1/2, 5 teclas, "Extra" leva a outra pagina);
#   - os apps que nao estao em tecla (nambench, tela2...) NAO estao embutidos no leanos.img;
#   - o kernel nao entra em panic.
# Sai com codigo 1 se algo falhar.   .\scripts\qemu-deck-test.ps1
param([int]$Seconds = 25)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

& (Join-Path $PSScriptRoot 'qemu-test.ps1') -Seconds $Seconds -Features demo_deck -Deck 'scripts\testdata\deck' | Out-Null
$serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw -ErrorAction Stop

$bad = 0
function Check($ok, $what) { if ($ok) { Write-Host "  ok     $what" } else { Write-Host "  FALTA  $what"; $script:bad++ } }

Check ($serial.Contains('(pagina 1/2: Menu)')) 'menu: pagina 1/2 vinda do layout'
Check ($serial.Contains('STP: 5 imagens')) 'menu: 5 teclas no D6 (calc, midi, extra, reiniciar, desligar)'
Check ($serial.Contains('Extra') -and $serial.Contains('(outra pagina)')) 'menu: tecla de troca de pagina'
Check (-not ($serial -match 'Shell|File Commander')) 'menu: apps fora das teclas nao aparecem'
Check (-not ($serial -match 'panic')) 'sem panic'

# Imagem: o /BIN embutido so tem os apps das teclas (mais o home).
$img = [IO.File]::ReadAllBytes((Join-Path $root 'out\leanos-qemu.img'))
$txt = [Text.Encoding]::ASCII.GetString($img)
foreach ($gone in 'TELA2', 'CRASH', 'HELLO') {
    Check (-not $txt.Contains($gone)) "kernel sem o programa $gone (fora das teclas)"
}
foreach ($kept in 'MIDIMON', 'CALC', 'SHOT') {
    Check ($txt.Contains($kept)) "kernel com o programa $kept (em tecla)"
}
if ($bad -gt 0) { Write-Host "$bad problema(s). Veja out\test-serial.txt"; exit 1 }
Write-Host 'Layout do estudio: ok.'
