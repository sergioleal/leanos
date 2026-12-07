# Prova no QEMU (raspi4b) as sessoes do #0219: `longos` (rig sim com blocos >= 40 ms datados e tempo=, N 300 + 2 s) e `decomp_rt`
# (os 3 um.sh e os 12 ab.sh com os nomes certos; sem Quantum no QEMU rig taxa/vivo nao medem nada). NAO representa o Pi 500.
#   .\scripts\qemu-decomp-rt-test.ps1
param([int]$Seconds = 2400)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root 'out\qemu-decomp-rt'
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
$mesa = Join-Path $root 'models\nam\mesa.nbn'
if (-not (Test-Path $mesa)) { $mesa = Join-Path $root '..\os\models\nam\mesa.nbn' }
if (-not (Test-Path $mesa)) { throw "falta o modelo local mesa.nbn (models\nam, fora do git)" }
Copy-Item (Join-Path $files 'testes.sh') (Join-Path $extra 'x_testes.sh')
Copy-Item (Join-Path $files 'testes\um.sh') (Join-Path $extra 'x_um.sh')
Copy-Item (Join-Path $files 'testes\resumo.sh') (Join-Path $extra 'x_resumo.sh')
foreach ($n in 'teste.sh', 'um.sh', 'ab.sh') { Copy-Item (Join-Path $files "testes\decomp_rt\$n") (Join-Path $extra "x_drt_$n") }
Copy-Item (Join-Path $files 'testes\longos\teste.sh') (Join-Path $extra 'x_longos.sh')
Copy-Item (Join-Path $files 'testes\longos\pk\rig.txt') (Join-Path $extra 'x_longospk.txt')
Copy-Item $mesa (Join-Path $extra 'x_mesa.nbn')
foreach ($n in 'nam', 'ir') { Copy-Item (Join-Path $root "out\plugins\$n.plg") (Join-Path $extra "$n.plg") }
$cab = Join-Path $root 'models\ir\cab.nbi'
if (-not (Test-Path $cab)) { throw "falta a IR local cab.nbi (models\ir, fora do git)" }
Copy-Item $cab (Join-Path $extra 'x_cab.nbi')
[IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), "longos curto limite=600`ndecomp_rt curto limite=1200`n")
$init = @'
mkdir /plugins
cp /nam.plg /plugins/nam.plg
cp /ir.plg /plugins/ir.plg
mkdir /rig
mkdir /rig/models
cp /x_mesa.nbn /rig/models/mesa.nbn
mkdir /rig/ir
cp /x_cab.nbi /rig/ir/cab.nbi
mkdir /testes
mkdir /testes/longos
mkdir /testes/longos/pk
cp /x_longos.sh /testes/longos/teste.sh
cp /x_longospk.txt /testes/longos/pk/rig.txt
mkdir /testes/decomp_rt
cp /x_drt_teste.sh /testes/decomp_rt/teste.sh
cp /x_drt_um.sh /testes/decomp_rt/um.sh
cp /x_drt_ab.sh /testes/decomp_rt/ab.sh
cp /x_testes.sh /testes.sh
cp /x_um.sh /testes/um.sh
cp /x_resumo.sh /testes/resumo.sh
cp /x_lista.txt /testes/lista.txt
write /pacote.txt pacote #TESTE commit abc1234
drain
echo ==TELA-INI==
date
source /testes.sh
date
echo ==TELA-FIM==
echo ==INICIO-RESULTADO==
cat /dados/testes/longos/resultado.txt
cat /dados/testes/longos/sim_b6/resultado.txt
cat /dados/testes/decomp_rt/resultado.txt
ls /dados/testes/decomp_rt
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
if (-not $m.Success) { Write-Host 'FALHOU: o /testes.sh nao chegou ao ==FIM-RESULTADO== (veja out\qemu-decomp-rt\serial.txt)'; exit 1 }
$res = $m.Groups[1].Value
Set-Content (Join-Path $work 'resultado.txt') $res
Write-Host $res
$bad = 0
if ($res -notmatch 'RESULTADO decomp_rt (OK|FALHA|PARCIAL) \d+/\d+') { Write-Host '  FALTA  RESULTADO decomp_rt'; $bad++ }
if ($res -notmatch '(?m)^(OK|FALHA) taxa_48000') { Write-Host '  FALTA  troca para 48000'; $bad++ }
if ($res -notmatch '(?m)^(OK|FALHA) rodou_g0_48000_b6') { Write-Host '  FALTA  passo g0_48000_b6'; $bad++ }
if ($res -notmatch '(?m)^(OK|FALHA) rodou_g0_48000_b12') { Write-Host '  FALTA  passo g0_48000_b12'; $bad++ }
if ($res -notmatch '(?m)^(OK|FALHA) rodou_g250_48000_b6') { Write-Host '  FALTA  passo g250_48000_b6'; $bad++ }
if ($res -notmatch '(?m)^(OK|FALHA) rodou_g250_48000_b12') { Write-Host '  FALTA  passo g250_48000_b12'; $bad++ }
if ($res -notmatch '(?m)^(OK|FALHA) taxa_96000') { Write-Host '  FALTA  troca para 96000'; $bad++ }
if ($res -notmatch '(?m)^(OK|FALHA) rodou_g0_96000_b12') { Write-Host '  FALTA  passo g0_96000_b12'; $bad++ }
if ($res -notmatch '(?m)^(OK|FALHA) rodou_g0_96000_b24') { Write-Host '  FALTA  passo g0_96000_b24'; $bad++ }
if ($res -notmatch '(?m)^(OK|FALHA) rodou_g250_96000_b12') { Write-Host '  FALTA  passo g250_96000_b12'; $bad++ }
if ($res -notmatch '(?m)^(OK|FALHA) rodou_g250_96000_b24') { Write-Host '  FALTA  passo g250_96000_b24'; $bad++ }
if ($res -notmatch '(?m)^(OK|FALHA) taxa_192000') { Write-Host '  FALTA  troca para 192000'; $bad++ }
if ($res -notmatch '(?m)^(OK|FALHA) rodou_g0_192000_b24') { Write-Host '  FALTA  passo g0_192000_b24'; $bad++ }
if ($res -notmatch '(?m)^(OK|FALHA) rodou_g0_192000_b48') { Write-Host '  FALTA  passo g0_192000_b48'; $bad++ }
if ($res -notmatch '(?m)^(OK|FALHA) rodou_g250_192000_b24') { Write-Host '  FALTA  passo g250_192000_b24'; $bad++ }
if ($res -notmatch '(?m)^(OK|FALHA) rodou_g250_192000_b48') { Write-Host '  FALTA  passo g250_192000_b48'; $bad++ }
if ($res -notmatch 'RESULTADO longos OK \d+/\d+') { Write-Host '  FALTA  RESULTADO longos OK'; $bad++ }
if ($res -notmatch '(?m)^INFO longos ir8def: \d+ blocos >= 40 ms em [0-9.]+ s de execucao da medida \(N 300\); inicio da medida em cntpct \d+') { Write-Host '  FALTA  INFO longos ir8def'; $bad++ }
if ($res -notmatch '(?m)^INFO tempo namir8: \d+ blocos >= 40 ms em 2\.\d+ s \(\d+ blocos, pior [0-9.]+ ms\); nucleo \d+ no inicio') { Write-Host '  FALTA  INFO tempo namir8 (2 s)'; $bad++ }
if ($res -notmatch '(?m)^INFO ticks ir8def: N/D') { Write-Host '  FALTA  INFO ticks'; $bad++ }
if ($res -notmatch '(?m)^INFO ir8def: media .*N 300') { Write-Host '  FALTA  INFO ir8def media (N 300)'; $bad++ }
$t = [regex]::Match($text, '(?s)==TELA-INI==\r?\n(.*?)==TELA-FIM==')
$linhas = @($t.Groups[1].Value -split "\r?\n" | ForEach-Object { $_.TrimEnd() } | Where-Object { $_ -ne '' })
Write-Host '--- tela do runner ---'; $linhas | ForEach-Object { Write-Host "  | $_" }
if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }
Write-Host 'decomp_rt+longos no QEMU: encanamento ok (os numeros do QEMU nao valem para o Pi).'
