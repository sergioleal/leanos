# Prova no QEMU (raspi4b) a sessao de teste `fronteira` (sdcard\files\testes\fronteira, #0214): roda o /testes.sh de verdade com o plano
# `fronteira curto` e confere o ENCANAMENTO: 1/2/4/6/8 cadeias NAM Full + IR CARREGAM no `rig sim` em bloco 6 e o autoconf degraus
# D0/D4/D8 x blocos=6,24 roda (sem Quantum no QEMU: so o resumo vazio), com a 1a linha contando travamentos. NAO representa o Pi 500.
# Nao grava no cartao.   .\scripts\qemu-fronteira-test.ps1 [-Seconds 2400]
param([int]$Seconds = 2400)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root 'out\qemu-fronteira'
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
Copy-Item (Join-Path $files 'testes\fronteira\teste.sh') (Join-Path $extra 'x_fronteira.sh')
Copy-Item (Join-Path $files 'testes\nam\oito\rig.txt') (Join-Path $extra 'x_r8.txt')
Copy-Item $mesa (Join-Path $extra 'x_mesa.nbn')
Copy-Item (Join-Path $root 'out\plugins\nam.plg') (Join-Path $extra 'nam.plg')
Copy-Item (Join-Path $root 'out\plugins\ir.plg') (Join-Path $extra 'ir.plg')
Copy-Item (Join-Path $files 'testes\nam\namir\rig.txt') (Join-Path $extra 'x_namir.txt')
Copy-Item (Join-Path $files 'testes\decomp\teste.sh') (Join-Path $extra 'x_decomp.sh')
Copy-Item (Join-Path $files 'testes\decomp\pk\rig.txt') (Join-Path $extra 'x_decomppk.txt')
foreach ($p in 'dois', 'quatro', 'seis') { Copy-Item (Join-Path $files "testes\nam\$p\rig.txt") (Join-Path $extra "x_$p.txt") }
$cab = Join-Path $root 'models\ir\cab.nbi'
if (-not (Test-Path $cab)) { throw "falta a IR local cab.nbi (models\ir, fora do git)" }
Copy-Item $cab (Join-Path $extra 'x_cab.nbi')
foreach ($n in 'irt1000', 'irt1500', 'irt2000', 'irt3000', 'irt4000', 'irf18') {
    $nbi = Join-Path $root "models\ir\$n.nbi"
    if (-not (Test-Path $nbi)) { throw "falta a IR local $n.nbi (models\ir, fora do git; player-tmp\f18len.py e f18.py)" }
    Copy-Item $nbi (Join-Path $extra "$n.nbi")
}
Copy-Item (Join-Path $files 'testes\f18len\teste.sh') (Join-Path $extra 'x_f18len.sh')
Copy-Item (Join-Path $files 'testes\f18len\pk\rig.txt') (Join-Path $extra 'x_f18pk.txt')
[IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), "f18len curto limite=600`ndecomp curto limite=1200`nfronteira curto limite=2400`n")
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
mkdir /testes/decomp
mkdir /testes/decomp/pk
cp /x_decomp.sh /testes/decomp/teste.sh
cp /x_decomppk.txt /testes/decomp/pk/rig.txt
mkdir /testes/nam/dois
mkdir /testes/nam/quatro
mkdir /testes/nam/seis
mkdir /testes/fronteira
mkdir /testes/f18len
mkdir /testes/f18len/pk
cp /x_f18len.sh /testes/f18len/teste.sh
cp /x_f18pk.txt /testes/f18len/pk/rig.txt
cp /x_testes.sh /testes.sh
cp /x_um.sh /testes/um.sh
cp /x_resumo.sh /testes/resumo.sh
cp /x_lista.txt /testes/lista.txt
cp /x_fronteira.sh /testes/fronteira/teste.sh
cp /x_dois.txt /testes/nam/dois/rig.txt
cp /x_quatro.txt /testes/nam/quatro/rig.txt
cp /x_seis.txt /testes/nam/seis/rig.txt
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
cat /dados/testes/f18len/resultado.txt
cat /dados/testes/decomp/resultado.txt
cat /dados/testes/decomp/sim_b6/resultado.txt
grep gravacoes_dados /dados/testes/fronteira/sim_dois/resultado.txt
grep gap_audio /dados/testes/fronteira/sim_dois/resultado.txt
cat /dados/testes/fronteira/resultado.txt
echo ==REAL==
cat /dados/testes/fronteira/real/resumo.txt
echo ==PROGRESSO==
cat /dados/testes/fronteira/real/progresso.txt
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
if (-not $m.Success) { Write-Host 'FALHOU: o /testes.sh nao chegou ao ==FIM-RESULTADO== (veja out\qemu-fronteira\serial.txt)'; exit 1 }
$res = $m.Groups[1].Value
Set-Content (Join-Path $work 'resultado.txt') $res
Write-Host $res
$bad = 0
if ($res -notmatch 'RESULTADO fronteira (OK|FALHA|PARCIAL) \d+/\d+') { Write-Host '  FALTA  1a linha RESULTADO fronteira'; $bad++ }
if ($res -match '(?m)^FALHA (pacote_fronteira|real_)') { Write-Host '  ha FALHA de pacote/real'; $bad++ }
if ($res -notmatch "(?m)^INFO custo_1_b6: .*INFO nam full \+ ir: media .*N 300") { Write-Host '  FALTA  custo de 1 cadeia em bloco 6 (rig sim, N 300)'; $bad++ }
foreach ($p in 'dois', 'quatro', 'seis', 'oito') {
    if ($res -notmatch "(?m)^INFO custo_${p}_b6: .*INFO ${p}: media .*N 300") { Write-Host "  FALTA  custo de $p cadeias em bloco 6 (rig sim, N 300)"; $bad++ }
}
if ($res -notmatch '(?m)^\d\d:\d\d:\d\d degraus 6/6: D\S+b(6|24) rodada 1/1, cargas') { Write-Host '  FALTA  progresso.txt com 6 itens (3 degraus x 2 blocos)'; $bad++ }
if ($res -notmatch 'chamadas travadas \(vivo_travou\) \d+; assentar sem retorno no loopback \d+') { Write-Host '  FALTA  contagem de travamentos na 1a linha do resumo'; $bad++ }
if ($res -notmatch 'D4b24 - D0 carga 0.00 S1 \(mesma rodada\)') { Write-Host '  FALTA  D4b24 - D0 (D0 do mesmo bloco)'; $bad++ }
if ($res -notmatch '(?m)^INFO gravacoes_dados: \d+ gravacoes do rig; ultimas \(ms_desde_boot:duracao_ms:bytes\):( \d+:\d+:\d+)* \(agora \d+ ms\)') { Write-Host '  FALTA  INFO gravacoes_dados no resultado do rig (H-46)'; $bad++ }
if ($res -notmatch '(?m)^INFO gap_audio: ') { Write-Host '  FALTA  INFO gap_audio no resultado do rig (H-46)'; $bad++ }
if ($res -notmatch 'RESULTADO f18len (OK|FALHA|PARCIAL) \d+/\d+') { Write-Host '  FALTA  RESULTADO f18len'; $bad++ }
foreach ($t in 1000, 1500, 2000, 3000, 4000, 7067) { foreach ($k in 1, 2) { if ($res -notmatch "(?m)^INFO custo_t${t}_${k}: INFO t${t}: media .*N 300") { Write-Host "  FALTA  custo da f18 cortada t$t execucao $k (rig sim, N 300)"; $bad++ } } }
foreach ($k in 1, 2) { if ($res -notmatch "(?m)^INFO custo_d8_b24_${k}: INFO oito: media .*N 300") { Write-Host "  FALTA  H-46 rig sim D8 b24 execucao $k"; $bad++ } }
if ($res -notmatch 'RESULTADO decomp (OK|FALHA|PARCIAL) \d+/\d+') { Write-Host '  FALTA  RESULTADO decomp'; $bad++ }
foreach ($b in 6, 12, 24, 48) { foreach ($n in 'nam8', 'ir8', 'ir8def', 'namir8') { if ($res -notmatch "(?m)^INFO ${n}_b${b}: INFO ${n}: media .*N 300") { Write-Host "  FALTA  decomp $n em bloco $b (rig sim, N 300)"; $bad++ } } }
foreach ($n in 'lops1', 'lops8a', 'lops8b', 'octave1', 'tuner1', 'tuner8', 'nam1', 'ir1', 'namir1') { if ($res -notmatch "(?m)^INFO ${n}: media .*N 300") { Write-Host "  FALTA  board $n no rig sim b6 do decomp"; $bad++ } }
if ($res -notmatch 'D8b24 carga 0.00 PAREADO') { Write-Host '  FALTA  linha D8b24 no resumo'; $bad++ }
$t = [regex]::Match($text, '(?s)==TELA-INI==\r?\n(.*?)==TELA-FIM==')
$linhas = @($t.Groups[1].Value -split "\r?\n" | ForEach-Object { $_.TrimEnd() } | Where-Object { $_ -ne '' })
Write-Host '--- tela do runner ---'; $linhas | ForEach-Object { Write-Host "  | $_" }
if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }
Write-Host 'fronteira no QEMU: encanamento ok (os numeros do QEMU nao valem para o Pi).'
