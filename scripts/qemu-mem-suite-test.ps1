# Roda o roteiro de memoria (ulib::memsuite) no QEMU virt (4 nucleos, teclado USB): abre o shell (tecla 4) e
# digita `calc memsuite /rt`. Na placa virt o cartao nao existe (nada grava), entao o roteiro tambem imprime o resultado na
# UART; e ele que e conferido aqui. No Pi real o arquivo vai para /dados/testes/gfx/resultado.txt (testes/gfx/teste.sh).
#   .\scripts\qemu-gfx-suite-test.ps1
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$cmd = 'calc memsuite /rt'
$names = @{ ' ' = 'spc'; '/' = 'slash' }
$monH = @{ 10 = 'sendkey 4' }
$t = 14
foreach ($ch in $cmd.ToCharArray()) { $k = [string]$ch; if ($names.ContainsKey($k)) { $k = $names[$k] }; $monH[$t] = "sendkey $k"; $t++ }
$monH[$t] = 'sendkey ret'
& (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Seconds ($t + 70) -Monitor $monH | Out-Null
$serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
$m = [regex]::Match($serial, '(?s)RESULTADO mem .*?(?=leanos:/\$|\z)')
if (-not $m.Success) { Write-Host "FALHA: o roteiro nao imprimiu RESULTADO mem na UART"; exit 1 }
$res = $m.Value
Write-Host $res
$bad = 0
foreach ($need in 'INFO ram_total', 'INFO mem_calc', 'INFO mem_showcase', 'INFO mem_raytrace', 'INFO pior_app', 'INFO soma_de_todos', 'INFO veredito_1GiB', 'INFO veredito_2GiB', 'OK heap_dentro_do_limite') {
    if ($res -notmatch [regex]::Escape($need)) { Write-Host "  FALTA  $need"; $bad++ }
}
if ($res -match 'FALHA') { Write-Host "  AVISO  ha FALHA no resultado (veja acima)" }
if ($bad -gt 0) { Write-Host "$bad problema(s). Veja out	est-serial.txt"; exit 1 }
Write-Host "Roteiro mem (memsuite): ok."
