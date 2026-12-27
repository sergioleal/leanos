# Autorun com /pendente.txt no QEMU (raspi4b): a espera do ab-boot (ate 600 s) tem de MOSTRAR na tela "aguardando o ab-boot terminar (N s ...)"
# A saida por tecla NAO e testavel aqui: o QEMU raspi4b nao tem teclado USB (sem xHCI) e o `virt` nao tem cartao; so no Pi.
# Cartao simulado; nada vai ao cartao real.   .\scripts\qemu-pendente-test.ps1 [-Seconds 60]
param([int]$Seconds = 60)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$extra = Join-Path $env:TEMP 'leanos-pendente'
Remove-Item $extra -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory $extra | Out-Null
$files = Join-Path $root 'sdcard\files'
Copy-Item (Join-Path $files 'autostart') (Join-Path $extra 'autostart')
Copy-Item (Join-Path $files 'init.sh') (Join-Path $extra 'x_init.sh')
Copy-Item (Join-Path $files 'testes.sh') (Join-Path $extra 'x_testes.sh')
Copy-Item (Join-Path $files 'testes\um.sh') (Join-Path $extra 'x_um.sh')
Copy-Item (Join-Path $files 'testes\resumo.sh') (Join-Path $extra 'x_resumo.sh')
[IO.File]::WriteAllText((Join-Path $extra 'x_ok.sh'), "echo RESULTADO ok OK 1/1 > `$1/resultado.txt`n")
$init = @'
mkdir /testes
mkdir /testes/ok
cp /x_ok.sh /testes/ok/teste.sh
cp /x_testes.sh /testes.sh
cp /x_um.sh /testes/um.sh
cp /x_resumo.sh /testes/resumo.sh
write /testes/lista.txt ok
write /pacote.txt pacote #TESTE commit abc1234
echo montado: 2026-12-05 10:00 >> /pacote.txt
write /pendente.txt x
echo ==PEND-INI==
@@INIT@@
echo ==PEND-FIM==
exit 0
'@
$init = $init.Replace('@@INIT@@', (Get-Content (Join-Path $files 'init.sh') -Raw).TrimEnd())
[IO.File]::WriteAllText((Join-Path $extra 'init.sh'), ($init -replace "`r", ''))
$env:LEANOS_SD_EXTRA = $extra
$img = Join-Path $env:TEMP 'leanos-pendente.img'
$storepack = Join-Path $root 'store\target\x86_64-pc-windows-msvc\release\storepack.exe'
try {
    & (Join-Path $PSScriptRoot 'build.ps1') -Board qemu | Out-Null
    & (Join-Path $PSScriptRoot 'make-sd-image.ps1') -Out $img | Out-Null
    $fs = [IO.File]::Open($img, 'Open', 'ReadWrite'); $fs.SetLength(128MB); $fs.Close()
    & $storepack mkexfat $img 131072 131072 | Out-Null
    & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Seconds $Seconds -SdImage $img | Out-Null
} finally { Remove-Item Env:\LEANOS_SD_EXTRA -ErrorAction SilentlyContinue }
$s = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
$bad = 0
function Confere($nome, $cond) { if ($cond) { Write-Host "  OK     $nome" } else { Write-Host "  FALHA  $nome"; $script:bad++ } }
Confere 'autorun viu o /pendente.txt e esperou' ($s -match 'atualizacao em curso: autorun espera o ab-boot')
Confere 'a tela mostra "aguardando o ab-boot terminar (N s ...)" mais de uma vez' (([regex]::Matches($s, 'aguardando o ab-boot terminar \(\d+ s')).Count -ge 2)
Confere 'o contador usa o relogio (linhas a cada ~5 s: 0 e 5 s presentes)' ($s -match 'terminar \(0 s' -and $s -match 'terminar \(5 s')
Confere 'sem panic' ($s -notmatch 'panic')
if ($bad -gt 0) { Write-Host "$bad problema(s) (out\test-serial.txt)"; exit 1 }
Write-Host 'pendente: tudo certo'
