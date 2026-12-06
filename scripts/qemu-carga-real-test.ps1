# Prova no QEMU (raspi4b) a sessao de teste `carga_real` (sdcard\files\testes\carga_real): roda o /testes.sh de verdade com o plano
# `carga_real curto` (N pequeno) e confere o ENCANAMENTO: modelo e IR copiados para o pacote, 5 passos, processos `rig sim` em segundo
# plano, `rig lead` (sem Quantum no QEMU: so INFO), resultado.txt composto com as linhas por processo (media, p50, p99, p99,9, pior).
# NAO representa o Pi 500 (TCG) e nao mede a Quantum. Nao grava no cartao nem toca em out\sdroot: usa out\qemu-carga-real\.
#   .\scripts\qemu-carga-real-test.ps1 [-Seconds 900]
param([int]$Seconds = 900, [switch]$B6)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root $(if ($B6) { 'out\qemu-carga-real-b6' } else { 'out\qemu-carga-real' })
$ses = if ($B6) { 'carga_real_b6' } else { 'carga_real' }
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
$modelos = Join-Path $root '..\os\models'
$mesa = Join-Path $modelos 'nam\mesa.nbn'
$cab = Join-Path $modelos 'ir\cab.nbi'
if (-not (Test-Path $mesa) -or -not (Test-Path $cab)) { throw "faltam os modelos locais ($mesa, $cab): nao ha como provar a cadeia com NAM" }
Copy-Item (Join-Path $files 'testes.sh') (Join-Path $extra 'x_testes.sh')
Copy-Item (Join-Path $files 'testes\um.sh') (Join-Path $extra 'x_um.sh')
Copy-Item (Join-Path $files 'testes\resumo.sh') (Join-Path $extra 'x_resumo.sh')
Copy-Item (Join-Path $files 'testes\carga_real\teste.sh') (Join-Path $extra 'x_cr.sh')
Copy-Item (Join-Path $files 'testes\carga_real\nam\rig.txt') (Join-Path $extra 'x_nam.txt')
Copy-Item (Join-Path $files 'testes\carga_real\oct\rig.txt') (Join-Path $extra 'x_oct.txt')
Copy-Item $mesa (Join-Path $extra 'x_mesa.nbn')
Copy-Item $cab (Join-Path $extra 'x_cab.nbi')
foreach ($n in 'nam', 'ir', 'delay', 'octave') { Copy-Item (Join-Path $root "out\plugins\$n.plg") (Join-Path $extra "$n.plg") }
Copy-Item (Join-Path $files 'testes\carga_real\nam6\rig.txt') (Join-Path $extra 'x_nam6.txt')
Copy-Item (Join-Path $files 'testes\carga_real_b6\teste.sh') (Join-Path $extra 'x_crb6.sh')
[IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), "$ses curto limite=600`n")
$init = @'
mkdir /plugins
cp /nam.plg /plugins/nam.plg
cp /ir.plg /plugins/ir.plg
cp /delay.plg /plugins/delay.plg
cp /octave.plg /plugins/octave.plg
mkdir /rig
mkdir /rig/models
mkdir /rig/ir
cp /x_mesa.nbn /rig/models/mesa.nbn
cp /x_cab.nbi /rig/ir/cab.nbi
mkdir /testes
mkdir /testes/carga_real
mkdir /testes/carga_real/nam
mkdir /testes/carga_real/oct
mkdir /testes/carga_real/nam6
mkdir /testes/carga_real_b6
cp /x_nam6.txt /testes/carga_real/nam6/rig.txt
cp /x_crb6.sh /testes/carga_real_b6/teste.sh
cp /x_testes.sh /testes.sh
cp /x_um.sh /testes/um.sh
cp /x_resumo.sh /testes/resumo.sh
cp /x_lista.txt /testes/lista.txt
cp /x_cr.sh /testes/carga_real/teste.sh
cp /x_nam.txt /testes/carga_real/nam/rig.txt
cp /x_oct.txt /testes/carga_real/oct/rig.txt
write /pacote.txt pacote #TESTE commit abc1234
drain
echo ==TELA-INI==
date
source /testes.sh
date
echo ==TELA-FIM==
echo ==INICIO-RESULTADO==
cat /dados/testes/$SES/resultado.txt
echo ==RESUMO==
cat /dados/testes/resumo.txt
echo ==FIM-RESULTADO==
'@
$init = $init.Replace('$SES', $ses)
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
if ($res -notmatch "RESULTADO $ses (OK|FALHA) \d+/\d+") { Write-Host '  FALTA  1a linha RESULTADO carga_real'; $bad++ }
if (([regex]::Matches($res, '(?m)^INFO cadeia_c\d[abc]: .*p99,9 ')).Count -ne 8) { Write-Host '  FALTA  8 linhas INFO cadeia_c* com p99,9'; $bad++ }
if (([regex]::Matches($res, '(?m)^INFO cfg_c\d[abc]: .*N 3000|^INFO cfg_c4o: .*N 6000')).Count -ne 9) { Write-Host '  FALTA  9 linhas INFO cfg_* com N'; $bad++ }
if ($res -notmatch '(?m)^INFO octave_c4o: .*p99,9 ') { Write-Host '  FALTA  INFO octave_c4o com p99,9'; $bad++ }
foreach ($c in 'c0', 'c1', 'c2', 'c3', 'c4') { if ($res -notmatch "(?m)^INFO leadinfo_${c}:") { Write-Host "  FALTA  INFO leadinfo_$c (resultado do rig lead)"; $bad++ } }
if ($res -notmatch '(?m)^INFO config: ') { Write-Host '  FALTA  INFO config'; $bad++ }
if ($res -match '(?m)^FALHA (pacote|cadeia|octave)') { Write-Host '  ha FALHA de pacote/cadeia/octave'; $bad++ }
$t = [regex]::Match($text, '(?s)==TELA-INI==\r?\n(.*?)==TELA-FIM==')
$linhas = @($t.Groups[1].Value -split "\r?\n" | ForEach-Object { $_.TrimEnd() } | Where-Object { $_ -ne '' })
Write-Host '--- tela do runner ---'; $linhas | ForEach-Object { Write-Host "  | $_" }
$tela = @($linhas | Where-Object { $_ -notmatch '^\d{4}-\d\d-\d\d ' })
if ($tela.Count -ne 6 -or $tela[0] -notmatch '^1/5 ' -or $tela[4] -notmatch '^5/5 ' -or $tela[5] -notmatch '^RESULTADO plano ') { Write-Host '  FALHA  a tela deveria ter so: 1/5 a 5/5 e RESULTADO plano ...'; $bad++ }
if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }
Write-Host 'carga_real no QEMU: encanamento ok (os numeros do QEMU nao valem para o Pi).'
