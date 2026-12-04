# Valida no QEMU o apps.txt por sessao (docs/TESTES.md regra 6), SEM tocar em out\sdroot nem montar pacote:
#   - parte de scripts\testdata\deck (Menu: calc, midimon, shot; as paginas Testes vazias = nenhum outro app em tecla);
#   - junta os apps das sessoes do plano (Get-TestApps) a uma COPIA do APPS.TXT em out\deck-apps-test;
#   - compila/roda o QEMU com essa pasta e confere que o kernel embute as teclas + os apps de teste, e so eles.
# Compila em out\ e target\ do repositorio onde roda: use um worktree limpo se outra sessao monta pacote
# (git worktree add <pasta> HEAD; rode o script la).   .\scripts\qemu-apps-testes-test.ps1 [-Plano nome]
param([string]$Plano = '', [int]$Seconds = 25)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
. (Join-Path $PSScriptRoot 'programs.ps1')

$deck = Join-Path $root 'out\deck-apps-test'
if (Test-Path $deck) { Remove-Item $deck -Recurse -Force }
New-Item -ItemType Directory -Force (Split-Path $deck) | Out-Null
Copy-Item (Join-Path $root 'scripts\testdata\deck') $deck -Recurse
$testApps = @(Get-TestApps $root $Plano)
$added = @(Merge-TestApps (Join-Path $deck 'APPS.TXT') $testApps)
$menu = @('calc', 'midimon', 'shot')
Write-Host ("apps de teste do plano: " + ($testApps -join ', ') + " | novos no APPS.TXT: " + ($added -join ', '))

$bad = 0
function Check($ok, $what) { if ($ok) { Write-Host "  ok     $what" } else { Write-Host "  FALTA  $what"; $script:bad++ } }
Check ($testApps.Count -gt 0) 'o plano tem apps de teste (apps.txt)'
$exist = Get-ProgramNames
foreach ($a in $testApps) { Check ($exist -contains $a) "app de teste '$a' existe em user/src/bin" }
Check ((Get-AppsWithoutIcon).Count -eq 0) 'todo app tem icone'

& (Join-Path $PSScriptRoot 'qemu-test.ps1') -Seconds $Seconds -Features demo_deck -Deck $deck | Out-Null
$serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
Check (-not ($serial -match 'panic')) 'sem panic'
$txt = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes((Join-Path $root 'out\leanos-qemu.img')))
foreach ($a in $menu + $testApps) { Check ($txt.Contains($a.ToUpper())) "kernel com '$a' (tecla do Menu ou apps.txt)" }
foreach ($a in ($exist | Where-Object { $_ -ne 'home' -and $menu -notcontains $_ -and $testApps -notcontains $_ -and $_.Length -ge 5 })) {
    Check (-not $txt.Contains($a.ToUpper())) "kernel SEM '$a' (fora das teclas e do plano)"
}
if ($bad -gt 0) { Write-Host "$bad problema(s). Veja out\test-serial.txt"; exit 1 }
Write-Host 'apps.txt por sessao: ok.'
