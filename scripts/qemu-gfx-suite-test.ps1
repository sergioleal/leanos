# Roda o roteiro de testes da sessao gfx (ulib::gfxsuite) no QEMU virt (4 nucleos, teclado USB): abre o shell (tecla 4) e
# digita `showcase suite /rt`. Na placa virt o cartao nao existe (nada grava), entao o roteiro tambem imprime o resultado na
# UART; e ele que e conferido aqui. No Pi real o arquivo vai para /dados/testes/gfx/resultado.txt (testes/gfx/teste.sh).
#   .\scripts\qemu-gfx-suite-test.ps1
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$cmd = 'showcase suite /rt'
$names = @{ ' ' = 'spc'; '/' = 'slash' }
$monH = @{ 10 = 'sendkey 4' }
$t = 14
foreach ($ch in $cmd.ToCharArray()) { $k = [string]$ch; if ($names.ContainsKey($k)) { $k = $names[$k] }; $monH[$t] = "sendkey $k"; $t++ }
$monH[$t] = 'sendkey ret'
& (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Seconds ($t + 55) -Monitor $monH | Out-Null
$serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
$m = [regex]::Match($serial, '(?m)^RESULTADO gfx .*$(?s).*?(?=leanos:/\$|\z)')
if (-not $m.Success) { Write-Host "FALHA: o roteiro nao imprimiu RESULTADO gfx na UART"; exit 1 }
$res = $m.Value
Write-Host $res
$bad = 0
if ($res -notmatch 'OK lib_gfx_abre') { Write-Host "  FALTA  OK lib_gfx_abre"; $bad++ }
foreach ($a in 'showcase', 'sysmon', 'gfxdemo', 'espectro', 'raytrace') { if ($res -notmatch "OK app_$a") { Write-Host "  FALTA  OK app_$a"; $bad++ } }
if ($res -notmatch 'OK raytrace_ganho') { Write-Host "  FALTA  OK raytrace_ganho"; $bad++ }
if ($res -notmatch 'OK memoria_devolvida') { Write-Host "  FALTA  OK memoria_devolvida"; $bad++ }
if ($bad -gt 0) { Write-Host "$bad problema(s). Veja out\test-serial.txt"; exit 1 }
Write-Host "Roteiro gfx (suite): ok."
