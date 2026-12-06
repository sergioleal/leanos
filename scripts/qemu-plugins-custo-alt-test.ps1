# Prova no QEMU (raspi4b) a sessao de teste `plugins_custo_alt` (sdcard\files\testes\plugins_custo_alt): roda o /testes.sh de verdade com o plano
# `plugins_custo_alt limite=300` (rig sim duas vezes, N=6000, 4 boards: octave -12/+12/+7 st e tuner; originais x octavesp/tunerlite com o mesmo id) e le so o resultado.txt gravado em /dados,
# o resumo e a tela do runner. NAO representa o Pi 500 (TCG): o octave pode dar FALHA no criterio de 50% do orcamento, o que e esperado aqui.
# Nao grava no cartao nem toca em out\sdroot: usa out\qemu-plgcustoalt\.
#   .\scripts\qemu-plugins-custo-test.ps1 [-Seconds 600]
param([int]$Seconds = 600, [switch]$B6)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root $(if ($B6) { 'out\qemu-plgcustoalt-b6' } else { 'out\qemu-plgcustoalt' })
$ses = if ($B6) { 'plugins_custo_alt_b6' } else { 'plugins_custo_alt' }
$nn = if ($B6) { 2000 } else { 6000 }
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
Copy-Item (Join-Path $files 'testes\plugins_custo_alt\teste.sh') (Join-Path $extra 'x_pc.sh')
Copy-Item (Join-Path $files 'testes\plugins_custo_alt\rig_orig.txt') (Join-Path $extra 'x_rig_orig.txt')
Copy-Item (Join-Path $files 'testes\plugins_custo_alt\rig_alt.txt') (Join-Path $extra 'x_rig_alt.txt')
foreach ($n in 'octave', 'tuner', 'octavesp', 'tunerlite') { Copy-Item (Join-Path $root "out\plugins\$n.plg") (Join-Path $extra "$n.plg") }
Copy-Item (Join-Path $files 'testes\plugins_custo_alt_b6\teste.sh') (Join-Path $extra 'x_pcb6.sh')
$arg = if ($B6) { ' curto' } else { '' }
[IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), "$ses$arg limite=300`n")
$init = @'
mkdir /plugins
cp /octave.plg /plugins/octave.plg
cp /tuner.plg /plugins/tuner.plg
cp /octavesp.plg /plugins/octavesp.plg
cp /tunerlite.plg /plugins/tunerlite.plg
mkdir /testes
mkdir /testes/plugins_custo_alt
mkdir /testes/plugins_custo_alt_b6
cp /x_pcb6.sh /testes/plugins_custo_alt_b6/teste.sh
cp /x_testes.sh /testes.sh
cp /x_um.sh /testes/um.sh
cp /x_resumo.sh /testes/resumo.sh
cp /x_lista.txt /testes/lista.txt
cp /x_pc.sh /testes/plugins_custo_alt/teste.sh
cp /x_rig_orig.txt /testes/plugins_custo_alt/rig_orig.txt
cp /x_rig_alt.txt /testes/plugins_custo_alt/rig_alt.txt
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
if (-not $m.Success) { Write-Host 'FALHOU: o /testes.sh nao chegou ao ==FIM-RESULTADO== (veja out\qemu-plgcustoalt\serial.txt)'; exit 1 }
$res = $m.Groups[1].Value
Set-Content (Join-Path $work 'resultado.txt') $res
Write-Host $res
$bad = 0
if ($res -notmatch "RESULTADO $ses (OK|FALHA) \d+/4") { Write-Host '  FALTA  1a linha RESULTADO plugins_custo_alt ... /4'; $bad++ }
if (([regex]::Matches($res, "(?m)^INFO plugin: .*N $nn")).Count -ne 4) { Write-Host '  FALTA  4 linhas INFO por board com N esperado'; $bad++ }
if (([regex]::Matches($res, '(?m)^INFO comparativo plugin: .*media original .* alternativo ')).Count -ne 4) { Write-Host '  FALTA  4 linhas INFO comparativo (original x alternativo)'; $bad++ }
if ($res -notmatch "(?m)^INFO config: N $nn blocos de (6|64) amostras") { Write-Host '  FALTA  INFO config'; $bad++ }
if ($res -notmatch 'p99 ') { Write-Host '  FALTA  p99'; $bad++ }
$t = [regex]::Match($text, '(?s)==TELA-INI==\r?\n(.*?)==TELA-FIM==')
$linhas = @($t.Groups[1].Value -split "\r?\n" | ForEach-Object { $_.TrimEnd() } | Where-Object { $_ -ne '' })
Write-Host '--- tela do runner ---'; $linhas | ForEach-Object { Write-Host "  | $_" }
$tela = @($linhas | Where-Object { $_ -notmatch '^\d{4}-\d\d-\d\d ' })
if ($tela.Count -ne 3 -or $tela[0] -notmatch '^1/2 originais' -or $tela[1] -notmatch '^2/2 alternativos' -or $tela[2] -notmatch '^RESULTADO plano ') { Write-Host '  FALHA  a tela deveria ter so: 1/2, 2/2 e RESULTADO plano ...'; $bad++ }
if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }
Write-Host 'plugins_custo_alt no QEMU: ok (o veredito OK/FALHA do octave aqui nao vale para o Pi).'
