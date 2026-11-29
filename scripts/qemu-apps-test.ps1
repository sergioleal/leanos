# Teste de todos os apps no QEMU com o D6 simulado (roteiro em src/drivers/deck_d6.rs):
# confere o registro (user/src/registry.rs), roda menu -> calc -> screenshot -> midimon -> shell
# e procura na saida da UART as marcas de cada app. Sai com codigo 1 se algo falhar.
#   .\scripts\qemu-apps-test.ps1
param([int]$Seconds = 75)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

& python scripts/make-ui-icons.py --check
if ($LASTEXITCODE -ne 0) { Write-Host "FALHOU: registro de apps"; exit 1 }

& (Join-Path $PSScriptRoot 'qemu-test.ps1') -Seconds $Seconds -Features demo_deck | Out-Null
$serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw -ErrorAction Stop

# (descricao, trecho que deve aparecer)
$checks = @(
    @('menu: 8 icones',                'STP: 8 imagens'),
    @('calculadora: 15 teclas',        'STP: 15 imagens'),
    @('screenshot: Capturar + Menu',   'STP: 2 imagens'),
    @('monitor MIDI: Pausar/Limpar/Menu', 'STP: 3 imagens'),
    @('shell: so o Menu',              'STP: 1 imagens'),
    @('monitor MIDI pausou',           '-- pausado --'),
    @('screenshot gravou',             'SCR0'),
    @('fc: ver arquivo',               'Ver: /'),
    @('fc: copiou',                    'Copiado.'),
    @('fc: moveu (sobrescrevendo)',    'Movido.'),
    @('fc: criou pasta',               'Pasta criada.'),
    @('fc: apagou',                    'Apagado.')
)
$bad = 0
foreach ($c in $checks) {
    if ($serial.Contains($c[1])) { Write-Host ("  ok     " + $c[0]) }
    else { Write-Host ("  FALTA  " + $c[0] + "  (esperado: " + $c[1] + ")"); $bad++ }
}
if ($serial -match 'ERRO:') { Write-Host "  FALHA  mensagem de erro do File Commander"; $bad++ }
if ($serial -match 'panic') { Write-Host "  FALHA  panic na saida"; $bad++ }
# O cartao simulado tem de continuar um FAT32 sem defeitos depois das operacoes do File Commander.
& python scripts/fat-check.py (Join-Path $root 'out\sd.img')
if ($LASTEXITCODE -ne 0) { Write-Host "  FALHA  FAT32 do cartao simulado"; $bad++ }
# Todo app que abre tem de voltar ao menu: depois do fc o menu reaparece (>= 6 telas de menu: inicial + volta de calc, shot, midimon, shell e fc).
$menus = ([regex]::Matches($serial, 'STP: 8 imagens')).Count
if ($menus -lt 6) { Write-Host "  FALTA  voltas ao menu: $menus (esperado >= 6)"; $bad++ } else { Write-Host "  ok     voltas ao menu: $menus" }
if ($bad -gt 0) { Write-Host "$bad problema(s). Veja out\test-serial.txt"; exit 1 }
Write-Host "Todos os apps passaram."
