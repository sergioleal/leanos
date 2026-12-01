# Imprime o hash da imagem do quadro de autoteste do ray tracer (tecla k): igual antes/depois de uma otimizacao = nenhum pixel mudou.
#   .\scripts\qemu-raytrace-hash.ps1
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
& (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Seconds 44 -Monitor @{ 26 = 'sendkey f11'; 32 = 'sendkey k' } | Out-Null
$serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
$m = [regex]::Match($serial, '\[raytrace\] hash ([0-9a-f]{16}) soma (\d+)')
if ($m.Success) { Write-Host ("HASH {0} SOMA {1}" -f $m.Groups[1].Value, $m.Groups[2].Value) } else { Write-Host "sem hash na UART"; exit 1 }
