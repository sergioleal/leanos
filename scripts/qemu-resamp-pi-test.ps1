# Prova no QEMU (raspi4b) a sessao de teste `resamp_pi` (sdcard\files\testes\resamp_pi): roda o /testes.sh de verdade com o plano
# `resamp_pi limite=300` (rig sim, 5 boards do plugin resamp, N = 20000) e le so o resultado.txt. NAO representa o Pi 500 (TCG).
# Nao grava no cartao nem toca em out\sdroot: usa out\qemu-resamp-pi\.
#   .\scripts\qemu-resamp-pi-test.ps1 [-Seconds 900]
param([int]$Seconds = 900)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root 'out\qemu-resamp-pi'
New-Item -ItemType Directory -Force $work | Out-Null
$extra = Join-Path $work 'extra'
Remove-Item $extra -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $extra | Out-Null

& powershell -NoProfile -File (Join-Path $root 'scripts\build.ps1') -Board qemu | Select-Object -Last 2
& cargo build --release --manifest-path user/Cargo.toml --target-dir target/user-fp --target aarch64-unknown-none --features fp --bin rig 2>&1 | Select-Object -Last 1
Copy-Item 'target\user-fp\aarch64-unknown-none\release\rig' 'target\user\aarch64-unknown-none-softfloat\release\rig' -Force
& powershell -NoProfile -File (Join-Path $root 'scripts\build-plugins.ps1') | Out-Null
Copy-Item (Join-Path $root 'out\leanos-qemu.img') (Join-Path $work 'leanos-qemu.img') -Force

$files = Join-Path $root 'sdcard\files'
Copy-Item (Join-Path $files 'testes.sh') (Join-Path $extra 'x_testes.sh')
Copy-Item (Join-Path $files 'testes\um.sh') (Join-Path $extra 'x_um.sh')
Copy-Item (Join-Path $files 'testes\resumo.sh') (Join-Path $extra 'x_resumo.sh')
Copy-Item (Join-Path $files 'testes\resamp_pi\teste.sh') (Join-Path $extra 'x_rp.sh')
Copy-Item (Join-Path $files 'testes\resamp_pi\rig.txt') (Join-Path $extra 'x_rig.txt')
Copy-Item (Join-Path $root 'out\plugins\resamp.plg') (Join-Path $extra 'resamp.plg')
[IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), "resamp_pi limite=300`n")
$init = @'
mkdir /plugins
cp /resamp.plg /plugins/resamp.plg
mkdir /testes
mkdir /testes/resamp_pi
cp /x_testes.sh /testes.sh
cp /x_um.sh /testes/um.sh
cp /x_resumo.sh /testes/resumo.sh
cp /x_lista.txt /testes/lista.txt
cp /x_rp.sh /testes/resamp_pi/teste.sh
cp /x_rig.txt /testes/resamp_pi/rig.txt
write /pacote.txt pacote #TESTE commit abc1234
drain
echo ==TELA-INI==
date
source /testes.sh
date
echo ==TELA-FIM==
echo ==INICIO-RESULTADO==
cat /dados/testes/resamp_pi/resultado.txt
echo ==RESUMO==
cat /dados/testes/resumo.txt
echo ==FIM-RESULTADO==
'@
[IO.File]::WriteAllText((Join-Path $extra 'init.sh'), ($init -replace "`r", ''))
'sh' | Set-Content (Join-Path $extra 'autostart') -Encoding ASCII
$env:LEANOS_SD_EXTRA = $extra
$img = Join-Path $work 'sd.img'
& powershell -NoProfile -File (Join-Path $root 'scripts\make-sd-image.ps1') -Out $img | Select-Object -Last 1
# FAT32 de 64 MiB + exFAT de 64 MiB (/dados): 128 MiB, como no qemu-testes-test.ps1
$fs = [IO.File]::Open($img, 'Open', 'ReadWrite'); $fs.SetLength(128MB); $fs.Close()
$storepack = Join-Path $root 'store\target\x86_64-pc-windows-msvc\release\storepack.exe'
if (-not (Test-Path $storepack)) { throw "storepack nao compilado ($storepack): cargo build --release --manifest-path store/Cargo.toml --target x86_64-pc-windows-msvc" }
& $storepack mkexfat $img 131072 131072 | Out-Null
Remove-Item Env:\LEANOS_SD_EXTRA -ErrorAction SilentlyContinue
Copy-Item (Join-Path $root 'out\qemu-raspi4b.dtb') (Join-Path $work 'qemu-raspi4b.dtb') -Force -ErrorAction SilentlyContinue
if (-not (Test-Path (Join-Path $work 'qemu-raspi4b.dtb'))) { & powershell -NoProfile -File (Join-Path $root 'scripts\make-qemu-dtb.ps1') | Out-Null; Copy-Item (Join-Path $root 'out\qemu-raspi4b.dtb') (Join-Path $work 'qemu-raspi4b.dtb') -Force }

$serial = Join-Path $work 'serial.txt'
Remove-Item $serial -Force -ErrorAction SilentlyContinue
$short = (New-Object -ComObject Scripting.FileSystemObject).GetFolder($work).ShortPath.Replace('\', '/')
$qemu = (Get-Command qemu-system-aarch64 -ErrorAction SilentlyContinue).Source
if (-not $qemu) { $qemu = 'C:\Program Files\qemu\qemu-system-aarch64.exe' }
$qargs = @('-M', 'raspi4b', '-kernel', "`"$short/leanos-qemu.img`"", '-dtb', "`"$short/qemu-raspi4b.dtb`"",
           '-serial', "file:$short/serial.txt", '-display', 'none', '-monitor', 'none',
           '-drive', "`"file=$short/sd.img,if=sd,format=raw`"")
$p = Start-Process $qemu -ArgumentList $qargs -PassThru -NoNewWindow
$t0 = Get-Date
while (((Get-Date) - $t0).TotalSeconds -lt $Seconds) {
    Start-Sleep -Seconds 3
    $s = Get-Content $serial -ErrorAction SilentlyContinue -Raw
    if ($s -and $s -match '==FIM-RESULTADO==') { break }
}
if (-not $p.HasExited) { Stop-Process $p -Force; $p.WaitForExit(5000) | Out-Null }
Start-Sleep -Seconds 1
$text = Get-Content $serial -ErrorAction SilentlyContinue -Raw
$m = [regex]::Match($text, '(?s)==INICIO-RESULTADO==\r?\n(.*?)==FIM-RESULTADO==')
if (-not $m.Success) { Write-Host 'FALHOU: o /testes.sh nao chegou ao ==FIM-RESULTADO== (veja out\qemu-carga-real\serial.txt)'; exit 1 }
$res = $m.Groups[1].Value
Set-Content (Join-Path $work 'resultado.txt') $res
Write-Host $res
$bad = 0
if ($res -notmatch 'RESULTADO resamp_pi (OK|FALHA) \d+/\d+') { Write-Host '  FALTA  1a linha RESULTADO resamp_pi'; $bad++ }
if (([regex]::Matches($res, '(?m)^INFO resamp: .*p99,9 .*N 20000')).Count -ne 5) { Write-Host '  FALTA  5 linhas INFO resamp com p99,9 e N 20000'; $bad++ }
if ($res -notmatch '(?m)^INFO config: N 20000 blocos de 64 amostras, 48000 Hz') { Write-Host '  FALTA  INFO config'; $bad++ }
$t = [regex]::Match($text, '(?s)==TELA-INI==\r?\n(.*?)==TELA-FIM==')
$linhas = @($t.Groups[1].Value -split "\r?\n" | ForEach-Object { $_.TrimEnd() } | Where-Object { $_ -ne '' })
Write-Host '--- tela do runner ---'; $linhas | ForEach-Object { Write-Host "  | $_" }
# linhas de progresso levam o uptime 'hh:mm:ss ' na frente (5b687a1): tirado antes de comparar
$tela = @($linhas | Where-Object { $_ -notmatch '^\d{4}-\d\d-\d\d ' } | ForEach-Object { $_ -replace '^\d\d:\d\d:\d\d ', '' })
if ($tela.Count -ne 2 -or $tela[0] -notmatch '^1/1 ' -or $tela[1] -notmatch '^RESULTADO plano ') { Write-Host '  FALHA  a tela deveria ter so: 1/1 e RESULTADO plano ...'; $bad++ }
if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }
Write-Host 'resamp_pi no QEMU: ok (os numeros do QEMU nao valem para o Pi).'
