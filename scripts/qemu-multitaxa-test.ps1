# Prova no QEMU (raspi4b) a sessao de teste `multitaxa` (sdcard\files\testes\multitaxa; docs/MULTITAXA.md secao 10): roda o /testes.sh
# de verdade com o plano `multitaxa curto` e confere o ENCANAMENTO: os 9 pacotes (A 48k, B 96k, C 192k, D 192k com DSP a 48 kHz) carregam
# no `rig sim hz=...` nos 2 blocos de cada taxa, a linha INFO dsp diz como cada um roda, e o autoconf degraus FAI/FDR/FDI roda na taxa
# ativa (o QEMU nao troca de taxa, sem Quantum: so o resumo vazio). NAO representa o Pi 500.   .\scripts\qemu-multitaxa-test.ps1 [-Seconds 2400]
param([int]$Seconds = 2400)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root 'out\qemu-multitaxa'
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
Copy-Item (Join-Path $files 'testes\multitaxa\teste.sh') (Join-Path $extra 'x_multitaxa.sh')
Copy-Item (Join-Path $files 'testes\escala\teste.sh') (Join-Path $extra 'x_escala.sh')
Copy-Item (Join-Path $files 'testes\escala\pk\rig.txt') (Join-Path $extra 'x_escalapk.txt')
Copy-Item $mesa (Join-Path $extra 'x_mesa.nbn')
foreach ($n in 'nam', 'ir', 'eq') { Copy-Item (Join-Path $root "out\plugins\$n.plg") (Join-Path $extra "$n.plg") }
foreach ($p in 'fai', 'fan', 'fa8', 'fbi', 'fci', 'fdr', 'fdi', 'fdn', 'fd8') { Copy-Item (Join-Path $files "testes\nam\$p\rig.txt") (Join-Path $extra "x_$p.txt") }
$cab = Join-Path $root 'models\ir\cab.nbi'
if (-not (Test-Path $cab)) { throw "falta a IR local cab.nbi (models\ir, fora do git)" }
Copy-Item $cab (Join-Path $extra 'x_cab.nbi')
[IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), "escala curto limite=1800`nmultitaxa curto limite=2400`n")
$init = @'
mkdir /plugins
cp /nam.plg /plugins/nam.plg
cp /ir.plg /plugins/ir.plg
cp /eq.plg /plugins/eq.plg
mkdir /rig
mkdir /rig/models
cp /x_mesa.nbn /rig/models/mesa.nbn
mkdir /rig/ir
cp /x_cab.nbi /rig/ir/cab.nbi
mkdir /testes
mkdir /testes/nam
mkdir /testes/nam/fai
cp /x_fai.txt /testes/nam/fai/rig.txt
mkdir /testes/nam/fan
cp /x_fan.txt /testes/nam/fan/rig.txt
mkdir /testes/nam/fa8
cp /x_fa8.txt /testes/nam/fa8/rig.txt
mkdir /testes/nam/fbi
cp /x_fbi.txt /testes/nam/fbi/rig.txt
mkdir /testes/nam/fci
cp /x_fci.txt /testes/nam/fci/rig.txt
mkdir /testes/nam/fdr
cp /x_fdr.txt /testes/nam/fdr/rig.txt
mkdir /testes/nam/fdi
cp /x_fdi.txt /testes/nam/fdi/rig.txt
mkdir /testes/nam/fdn
cp /x_fdn.txt /testes/nam/fdn/rig.txt
mkdir /testes/nam/fd8
cp /x_fd8.txt /testes/nam/fd8/rig.txt
mkdir /testes/escala
mkdir /testes/escala/pk
cp /x_escala.sh /testes/escala/teste.sh
cp /x_escalapk.txt /testes/escala/pk/rig.txt
mkdir /testes/multitaxa
cp /x_multitaxa.sh /testes/multitaxa/teste.sh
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
cat /dados/testes/escala/resultado.txt
cat /dados/testes/multitaxa/resultado.txt
cat /dados/testes/multitaxa/sim_fd8_b24/resultado.txt
cat /dados/testes/multitaxa/sim_fci_b24/resultado.txt
echo ==REAL==
cat /dados/testes/multitaxa/cd/resumo.txt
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
if (-not $m.Success) { Write-Host 'FALHOU: o /testes.sh nao chegou ao ==FIM-RESULTADO== (veja out\qemu-multitaxa\serial.txt)'; exit 1 }
$res = $m.Groups[1].Value
Set-Content (Join-Path $work 'resultado.txt') $res
Write-Host $res
$bad = 0
if ($res -notmatch 'RESULTADO multitaxa (OK|FALHA|PARCIAL) \d+/\d+') { Write-Host '  FALTA  1a linha RESULTADO multitaxa'; $bad++ }
if ($res -match '(?m)^FALHA pacote_multitaxa') { Write-Host '  FALTA  pacotes copiados'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_fai_b6: INFO a_ir: media .*N 300') { Write-Host '  FALTA  rig sim fai a 48000 Hz bloco 6 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_fan_b6: INFO a_namir: media .*N 300') { Write-Host '  FALTA  rig sim fan a 48000 Hz bloco 6 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_fa8_b6: INFO a_oito: media .*N 300') { Write-Host '  FALTA  rig sim fa8 a 48000 Hz bloco 6 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_fai_b12: INFO a_ir: media .*N 300') { Write-Host '  FALTA  rig sim fai a 48000 Hz bloco 12 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_fan_b12: INFO a_namir: media .*N 300') { Write-Host '  FALTA  rig sim fan a 48000 Hz bloco 12 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_fa8_b12: INFO a_oito: media .*N 300') { Write-Host '  FALTA  rig sim fa8 a 48000 Hz bloco 12 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_fbi_b12: INFO b_ir: media .*N 300') { Write-Host '  FALTA  rig sim fbi a 96000 Hz bloco 12 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_fbi_b24: INFO b_ir: media .*N 300') { Write-Host '  FALTA  rig sim fbi a 96000 Hz bloco 24 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_fci_b24: INFO c_ir: media .*N 300') { Write-Host '  FALTA  rig sim fci a 192000 Hz bloco 24 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_fdr_b24: INFO d_resamp: media .*N 300') { Write-Host '  FALTA  rig sim fdr a 192000 Hz bloco 24 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_fdi_b24: INFO d_ir: media .*N 300') { Write-Host '  FALTA  rig sim fdi a 192000 Hz bloco 24 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_fdn_b24: INFO d_namir: media .*N 300') { Write-Host '  FALTA  rig sim fdn a 192000 Hz bloco 24 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_fd8_b24: INFO d_oito: media .*N 300') { Write-Host '  FALTA  rig sim fd8 a 192000 Hz bloco 24 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_fci_b48: INFO c_ir: media .*N 300') { Write-Host '  FALTA  rig sim fci a 192000 Hz bloco 48 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_fdr_b48: INFO d_resamp: media .*N 300') { Write-Host '  FALTA  rig sim fdr a 192000 Hz bloco 48 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_fdi_b48: INFO d_ir: media .*N 300') { Write-Host '  FALTA  rig sim fdi a 192000 Hz bloco 48 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_fdn_b48: INFO d_namir: media .*N 300') { Write-Host '  FALTA  rig sim fdn a 192000 Hz bloco 48 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO custo_fd8_b48: INFO d_oito: media .*N 300') { Write-Host '  FALTA  rig sim fd8 a 192000 Hz bloco 48 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO nam1_r1_b6: INFO nam1: media .*N 300') { Write-Host '  FALTA  escala nam1 bloco 6 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO nam2_r1_b6: INFO nam2: media .*N 300') { Write-Host '  FALTA  escala nam2 bloco 6 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO nam3_r1_b6: INFO nam3: media .*N 300') { Write-Host '  FALTA  escala nam3 bloco 6 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO nam4_r1_b6: INFO nam4: media .*N 300') { Write-Host '  FALTA  escala nam4 bloco 6 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO nam6_r1_b6: INFO nam6: media .*N 300') { Write-Host '  FALTA  escala nam6 bloco 6 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO nam8_r1_b6: INFO nam8: media .*N 300') { Write-Host '  FALTA  escala nam8 bloco 6 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO ir8_r1_b6: INFO ir8: media .*N 300') { Write-Host '  FALTA  escala ir8 bloco 6 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO ir8def_r1_b6: INFO ir8def: media .*N 300') { Write-Host '  FALTA  escala ir8def bloco 6 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO namir8_r1_b6: INFO namir8: media .*N 300') { Write-Host '  FALTA  escala namir8 bloco 6 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO namir8def_r1_b6: INFO namir8def: media .*N 300') { Write-Host '  FALTA  escala namir8def bloco 6 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO nam1_r1_b24: INFO nam1: media .*N 300') { Write-Host '  FALTA  escala nam1 bloco 24 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO nam2_r1_b24: INFO nam2: media .*N 300') { Write-Host '  FALTA  escala nam2 bloco 24 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO nam3_r1_b24: INFO nam3: media .*N 300') { Write-Host '  FALTA  escala nam3 bloco 24 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO nam4_r1_b24: INFO nam4: media .*N 300') { Write-Host '  FALTA  escala nam4 bloco 24 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO nam6_r1_b24: INFO nam6: media .*N 300') { Write-Host '  FALTA  escala nam6 bloco 24 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO nam8_r1_b24: INFO nam8: media .*N 300') { Write-Host '  FALTA  escala nam8 bloco 24 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO ir8_r1_b24: INFO ir8: media .*N 300') { Write-Host '  FALTA  escala ir8 bloco 24 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO ir8def_r1_b24: INFO ir8def: media .*N 300') { Write-Host '  FALTA  escala ir8def bloco 24 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO namir8_r1_b24: INFO namir8: media .*N 300') { Write-Host '  FALTA  escala namir8 bloco 24 (N 300)'; $bad++ }
if ($res -notmatch '(?m)^INFO namir8def_r1_b24: INFO namir8def: media .*N 300') { Write-Host '  FALTA  escala namir8def bloco 24 (N 300)'; $bad++ }
if ($res -notmatch 'RESULTADO escala (OK|FALHA|PARCIAL) \d+/\d+') { Write-Host '  FALTA  RESULTADO escala'; $bad++ }
if ($res -notmatch '(?m)^INFO extra d_oito: p95 [0-9.]+ us, p99,99 [0-9.]+ us, violacoes consecutivas: maior sequencia \d+, \d+ sequencias \(N 300\)') { Write-Host '  FALTA  p95/p99,99/violacoes consecutivas (Lab)'; $bad++ }
if ($res -notmatch '(?m)^INFO nucleo d_oito: \d+ no inicio, \d+ no fim') { Write-Host '  FALTA  INFO nucleo (Lab)'; $bad++ }
if ($res -notmatch '(?m)^INFO log d_oito: 0 gravacoes do rig no /dados durante a medida') { Write-Host '  FALTA  INFO log (Lab)'; $bad++ }
if ($res -notmatch '(?m)^INFO config: N 300 blocos de 24 amostras, 192000 Hz, orcamento 125 us') { Write-Host '  FALTA  rig sim hz=192000 bloco 24 com orcamento de 125 us'; $bad++ }
if ($res -notmatch 'INFO dsp_d: INFO dsp d_ir: multitaxa: fluxo a 192000 Hz, plugins a 48000 Hz com bloco de ate 6, reamostrador do host q2 \(129 taps, ida e volta 17 amostras') { Write-Host '  FALTA  linha dsp do cenario D (q2, 129 taps, 17 amostras)'; $bad++ }
if ($res -notmatch 'INFO dsp_c: INFO dsp c_ir: nativo: plugins e fluxo a 192000 Hz, bloco 24') { Write-Host '  FALTA  linha dsp do cenario C (nativo 192 kHz)'; $bad++ }
if ($res -notmatch 'INFO lat_d: INFO latencia d_oito: declarada 17 amostras') { Write-Host '  FALTA  latencia declarada do D8 (17 amostras do fluxo: NAM/IR com 0)'; $bad++ }
if ($res -notmatch 'chamadas travadas \(vivo_travou\) \d+') { Write-Host '  FALTA  1a linha do resumo do autoconf'; $bad++ }
if ($res -notmatch 'FDIb24 carga 0.00 PAREADO') { Write-Host '  FALTA  linha FDIb24 no resumo do autoconf'; $bad++ }
$t = [regex]::Match($text, '(?s)==TELA-INI==\r?\n(.*?)==TELA-FIM==')
$linhas = @($t.Groups[1].Value -split "\r?\n" | ForEach-Object { $_.TrimEnd() } | Where-Object { $_ -ne '' })
Write-Host '--- tela do runner ---'; $linhas | ForEach-Object { Write-Host "  | $_" }
if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }
Write-Host 'multitaxa no QEMU: encanamento ok (os numeros do QEMU nao valem para o Pi).'
