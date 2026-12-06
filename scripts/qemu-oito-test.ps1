# Prova no QEMU (raspi4b) a sessao de teste `oito` (sdcard\files\testes\oito): roda o /testes.sh de verdade com o plano `oito curto`
# e confere o ENCANAMENTO: modelo e IR copiados para /testes/nam/oito, as 8 cadeias NAM Full + IR CARREGAM no `rig sim` em bloco 6
# e o autoconf degraus D0/D3/D8 roda (sem Quantum no QEMU: so o resumo vazio). NAO representa o Pi 500 (TCG). Nao grava no cartao.
#   .\scripts\qemu-oito-test.ps1 [-Seconds 1800]
param([int]$Seconds = 1800)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root 'out\qemu-oito'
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
Copy-Item (Join-Path $files 'testes\oito\teste.sh') (Join-Path $extra 'x_oito.sh')
Copy-Item (Join-Path $files 'testes\nam\oito\rig.txt') (Join-Path $extra 'x_r8.txt')
Copy-Item $mesa (Join-Path $extra 'x_mesa.nbn')
Copy-Item (Join-Path $root 'out\plugins\nam.plg') (Join-Path $extra 'nam.plg')
Copy-Item (Join-Path $root 'out\plugins\ir.plg') (Join-Path $extra 'ir.plg')
Copy-Item (Join-Path $files 'testes\nam\namir\rig.txt') (Join-Path $extra 'x_namir.txt')
$cab = Join-Path $root 'models\ir\cab.nbi'
if (-not (Test-Path $cab)) { throw "falta a IR local cab.nbi (models\ir, fora do git)" }
Copy-Item $cab (Join-Path $extra 'x_cab.nbi')
[IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), "oito curto limite=1800`n")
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
mkdir /testes/nam
mkdir /testes/nam/namir
mkdir /testes/nam/oito
mkdir /testes/oito
cp /x_testes.sh /testes.sh
cp /x_um.sh /testes/um.sh
cp /x_resumo.sh /testes/resumo.sh
cp /x_lista.txt /testes/lista.txt
cp /x_oito.sh /testes/oito/teste.sh
cp /x_r8.txt /testes/nam/oito/rig.txt
cp /x_namir.txt /testes/nam/namir/rig.txt
write /pacote.txt pacote #TESTE commit abc1234
drain
echo ==TELA-INI==
date
source /testes.sh
date
echo ==TELA-FIM==
echo ==INICIO-RESULTADO==
cat /dados/testes/oito/resultado.txt
echo ==REAL==
cat /dados/testes/oito/real/resumo.txt
echo ==PROGRESSO==
cat /dados/testes/oito/real/progresso.txt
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
if (-not $m.Success) { Write-Host 'FALHOU: o /testes.sh nao chegou ao ==FIM-RESULTADO== (veja out\qemu-oito\serial.txt)'; exit 1 }
$res = $m.Groups[1].Value
Set-Content (Join-Path $work 'resultado.txt') $res
Write-Host $res
$bad = 0
if ($res -notmatch 'RESULTADO oito (OK|FALHA|PARCIAL) \d+/\d+') { Write-Host '  FALTA  1a linha RESULTADO oito'; $bad++ }
if ($res -match '(?m)^FALHA (pacote_oito|real_)') { Write-Host '  ha FALHA de pacote/real'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_oito_b6: .*INFO oito: media .*N 300') { Write-Host '  FALTA  custo conjunto das 8 cadeias (rig sim, N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_d3_b6: .*INFO nam full \+ ir: media .*p50 .*N 300') { Write-Host '  FALTA  custo de 1 cadeia D3 em bloco 6 (rig sim, N 300)'; $bad++ }
if ($res -notmatch '(?m)^\d\d:\d\d:\d\d degraus 3/3: D\S+ rodada 1/1, cargas') { Write-Host '  FALTA  progresso.txt com uptime e n/N'; $bad++ }
if ($res -notmatch '(?m)^D8 LATENCIA: declarada (\d+|N/A) amostras') { Write-Host '  FALTA  linha LATENCIA do D8 (P0c; NAM e IR Hib declaram 0)'; $bad++ }
if ($res -notmatch 'D8 carga 0.00 PAREADO') { Write-Host '  FALTA  linha D8 no resumo'; $bad++ }
$t = [regex]::Match($text, '(?s)==TELA-INI==\r?\n(.*?)==TELA-FIM==')
$linhas = @($t.Groups[1].Value -split "\r?\n" | ForEach-Object { $_.TrimEnd() } | Where-Object { $_ -ne '' })
Write-Host '--- tela do runner ---'; $linhas | ForEach-Object { Write-Host "  | $_" }
if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }
Write-Host 'oito no QEMU: encanamento ok (os numeros do QEMU nao valem para o Pi).'
