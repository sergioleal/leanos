# Prova no QEMU (raspi4b) uma fase da linha de base (lb1 = no maximo 1 NAM; lb2 = 2/4/8 x 5.x em paralelo e serie; aprovada 2026-12-08,
# fases 2026-12-09): 1 boot, 48/96/192 kHz x 2 passadas (o plano roda 2 vezes: a 2a nao faz nada); os pacotes da fase CARREGAM no rig sim
# PARALELO somados; x8 com o custo estimado acima da meta so como aviso) e o autoconf degraus s1=1 (so S1) gera o resumo e o degraus.csv
# com o registro por celula. Sem audio no QEMU: so o ENCANAMENTO; os numeros do QEMU NAO representam o Pi 500.
# Modelo e IRs vem de models\ (fora do git; as IRs lb31..lb36 sao da colecao local do usuario).
#   .\scripts\qemu-lb-test.ps1 -Fase lb1      (ou -Fase lb2; -Fase lb3 = a lb2 em 2 threads, pacotes testes\lbpk2)
param([ValidateSet('lb1', 'lb1r', 'lb2', 'lb3', 'mt48x96')][string]$Fase = 'lb1', [int]$Seconds = 9000)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root "out\qemu-$Fase"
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
# mesa.nbn e lb3N.nbi entram na raiz pelo make-sd-image (models\nam\*.nbn, models\ir\*.nbi deste worktree): so confere
foreach ($f in @('models\nam\mesa.nbn') + (1..6 | ForEach-Object { "models\ir\lb3$_.nbi" })) {
    if (-not (Test-Path (Join-Path $root $f))) { throw "falta o arquivo local $f neste worktree (models\, fora do git)" }
}
$pkd = if ($Fase -eq 'lb3') { 'lbpk2' } else { 'lbpk' }
$npk = if ($Fase -eq 'lb3') { 36 } else { 55 }
$pks = @(Get-ChildItem (Join-Path $files "testes\$pkd") -Directory | ForEach-Object { $_.Name })
if ($pks.Count -ne $npk) { throw "esperava $npk pacotes em testes\$pkd, ha $($pks.Count)" }
foreach ($p in $pks) { Copy-Item (Join-Path $files "testes\$pkd\$p\rig.txt") (Join-Path $extra "x_$p.txt") }
$t = [IO.File]::ReadAllText((Join-Path $files "testes\$Fase\teste.sh"))
if ($Fase -ne 'mt48x96' -and $t -match '(?m)^[^#]*\breboot\b') { throw "teste.sh da $Fase nao deve reiniciar (1 boot so)" }
[IO.File]::WriteAllText((Join-Path $extra 'x_lb.sh'), ($t -replace "`r", ''))
Copy-Item (Join-Path $files "testes\$Fase\taxa.sh") (Join-Path $extra 'x_tx.sh')
if (Test-Path (Join-Path $files "testes\$Fase\arm.sh")) { Copy-Item (Join-Path $files "testes\$Fase\arm.sh") (Join-Path $extra 'x_arm.sh') }
[IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), "$Fase curto limite=9600`n")
$cps = ($pks | ForEach-Object { "mkdir /testes/$pkd/$_`ncp /x_$_.txt /testes/$pkd/$_/rig.txt" }) -join "`n"
$init = @'
mkdir /testes
mkdir /testes/@@PKD@@
@@CPS@@
mkdir /testes/@@FASE@@
cp /x_lb.sh /testes/@@FASE@@/teste.sh
cp /x_tx.sh /testes/@@FASE@@/taxa.sh
cp /x_arm.sh /testes/@@FASE@@/arm.sh
cp /x_testes.sh /testes.sh
cp /x_um.sh /testes/um.sh
cp /x_resumo.sh /testes/resumo.sh
cp /x_lista.txt /testes/lista.txt
write /pacote.txt pacote #TESTE
drain
echo ==TELA-INI==
source /testes.sh
echo ==BOOT-2==
source /testes.sh
echo ==TELA-FIM==
echo ==INICIO-RESULTADO==
cat /dados/testes/@@FASE@@/resultado.txt
cat /dados/testes/@@FASE@@.ant/resultado.txt
ls /dados/testes/@@FASE@@_hist
ls /dados/testes/@@FASE@@_hist/boot_A
cat /dados/testes/@@FASE@@_hist/boot_A/r48p1q/resumo.txt
cat /dados/testes/@@FASE@@_hist/boot_A/r48p1q/degraus.csv
cat /dados/testes/@@FASE@@_hist/boot_A/r48p2q/degraus.csv
cat /dados/testes/@@FASE@@_hist/boot_A/r96p1q/degraus.csv
cat /dados/testes/@@FASE@@_hist/boot_A/r192p2q/degraus.csv
@@CATS@@
echo ==FIM-RESULTADO==
'@
$sims = if ($Fase -eq 'lb1') { 'sim48_fl6', 'sim96_fn', 'sim192_fi6', 'sim192_fni6' } elseif ($Fase -eq 'lb1r') { 'sim48_fi3', 'sim48_fl5', 'sim96_fn', 'sim192_fi6' } else { 'sim48_fp8x6', 'sim48_fs8x6', 'sim48_fs8x4', 'sim96_fp8x6', 'sim192_fs8x6' }
$cats = ($sims | ForEach-Object { "cat /dados/testes/$Fase`_hist/boot_A/$_/resultado.txt" }) -join "`n"
$init = $init.Replace('@@CPS@@', $cps).Replace('@@FASE@@', $Fase).Replace('@@PKD@@', $pkd).Replace('@@CATS@@', $cats)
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
if (-not $m.Success) { Write-Host "FALHOU: o /testes.sh nao chegou ao ==FIM-RESULTADO== (veja out\qemu-$Fase\serial.txt)"; exit 1 }
$res = $m.Groups[1].Value
Set-Content (Join-Path $work 'resultado.txt') $res
Write-Host $res
$bad = 0
function Chk($pat, $nome) {
    if ($script:res -notmatch $pat) { Write-Host "  FALTA  $nome"; $script:bad++ } else { Write-Host "  OK     $nome" }
}
$nq = if ($Fase -eq 'lb1') { 5 } elseif ($Fase -eq 'lb1r') { 4 } else { 4 }
Chk "a $Fase ja rodou" '2a rodada nao faz nada (fim_A.txt)'
Chk "$Fase feita: 48, 96 e 192 kHz" 'boot unico termina com as 3 taxas x 2 passadas'
Chk "degraus da cadeia: $nq passos de dados de $nq previstos" "degraus s1=1: 1 passo por celula ($nq de $nq)"
# o QEMU nao tem audio: o autoconf le a taxa da saida ativa e cai em 48000; a taxa real (taxa_hz) so se ve no Pi. Aqui: os 4 CSVs
# (48 p1/p2, 96 p1, 192 p2) foram gravados pelas chamadas do taxa.sh
if ([regex]::Matches($res, 'tardios_chamada,pacote').Count -ge 4) { Write-Host '  OK     degraus.csv de 48/96/192 kHz gravados (4 de 4)' } else { Write-Host '  FALTA  degraus.csv de 48/96/192 kHz (menos de 4)'; $bad++ }
Chk 'tardios_chamada,pacote,commit,semente,seg,passada,topologia,ramos,n_nam,n_ir,n_plugins,nbn,nbn_bytes,nbn_sha256,nam_size,nbi,nbi_bytes,nbi_sha256,taxa_dsp,threads,saida_db,porta_ms,saida,custo_medio_us,blocos_tardios' 'cabecalho do degraus.csv com o registro (+ ganho de medida, porta, saida, custo medio e blocos tardios)'
Chk 's1n1,chamada' 'so S1 no degraus.csv'
if ($res -match '(?m)^[0-9]+,s2,') { Write-Host '  FALHA  apareceu S2 com s1=1'; $bad++ } else { Write-Host '  OK     sem S2' }
if ($res -match 'FALHA sim[0-9]+_') { Write-Host '  FALHA  algum rig sim nao carregou'; $bad++ } else { Write-Host '  OK     sem FALHA sim (os pacotes da fase carregaram)' }
if ($Fase -eq 'lb1r') {
    Chk ',D0,.*,1,vazia,0,0,0,0,,,,,,,,,1,0,25,' 'D0 passada 1: cadeia vazia sem ganho, porta 25 ms'
    Chk ',D0G,.*,2,vazia,0,0,0,0,,,,,,,,,1,18,25,' 'D0G passada 2: cadeia vazia com ganho de medida 18 dB, porta 25 ms'
    Chk ',FI3,.*,serie,0,0,1,1,,,,,ir/ir\.nbi,\d+,[0-9a-f]{64},fluxo,1,0,25,' 'registro FI3 (so IR, porta 25 ms)'
    Chk ',FNG,.*,serie,0,1,0,1,models/mesa\.nbn,.*,48000_q2,1,18,25,' 'registro FNG (FN com o ganho de medida de 18 dB: controle)'
    Chk 'OK sim48_fi3' 'rig sim fi3 a 48 kHz carregou'
    Chk 'OK sim48_fl5' 'rig sim fl5 carregou'
    Chk 'OK sim192_fi6' 'rig sim fi6 a 192 kHz carregou'
    if ($res -match '(?m)^OK sim48_f[ps]') { Write-Host '  FALHA  a lb1r rodou pacote da lb2'; $bad++ } else { Write-Host '  OK     lb1r so com celulas da fase 1' }
} elseif ($Fase -eq 'lb1') {
    Chk ',1,vazia,0,0,0,0,' 'passada 1 no degraus.csv (D0)'
    Chk ',2,vazia,0,0,0,0,' 'passada 2 no degraus.csv (D0)'
    Chk ',vazia,0,0,0,0,,,,,,,,,1,18,96q,original,' 'D0 com saida=original e ganho de medida 18 dB'
    Chk ',FI6,.*,serie,0,0,1,1,,,,,ir/ir\.nbi,768024,[0-9a-f]{64},fluxo' 'registro FI6: so IR (192002 amostras) na taxa do fluxo'
    Chk ',FNI6,.*,serie,0,1,1,2,models/mesa\.nbn,\d+,[0-9a-f]{64},1,ir/ir\.nbi,768024,[0-9a-f]{64},48000_q2' 'registro FNI6: NAM+IR, taxa_dsp 48000 q2'
    Chk ',FL1,.*,serie,0,1,1,6,models/mesa\.nbn,.*,ir/ir\.nbi,4476,' 'registro FL1: 6 plugins, IR de 1115 amostras'
    Chk ',FN,.*,serie,0,1,0,1,models/mesa\.nbn,' 'registro FN: 1 NAM'
    Chk 'OK sim96_fn' 'rig sim fn a 96 kHz carregou (multitaxa, bloco 12)'
    Chk 'OK sim192_fi6' 'rig sim fi6 a 192 kHz carregou (IR na taxa do fluxo, bloco 24)'
    Chk 'OK sim192_fni6' 'rig sim fni6 a 192 kHz carregou (multitaxa)'
    Chk 'INFO fl6' 'rig sim fl6 carregou'
    if ($res -match '(?m)^OK sim48_f[ps]') { Write-Host '  FALHA  a lb1 rodou pacote da lb2'; $bad++ } else { Write-Host '  OK     lb1 so com pacotes de no maximo 1 NAM' }
} else {
    Chk ',1,paralelo2,' 'passada 1 no degraus.csv (FP2X1)'
    Chk ',2,paralelo8,' 'passada 2 no degraus.csv (FP8X6)'
    $th = if ($Fase -eq 'lb3') { 2 } else { 1 }
    Chk ",FP8X6,.*,paralelo8,7,8,8,48,models/mesa\.nbn,\d+,[0-9a-f]{64},1,ir/ir\.nbi,768024,[0-9a-f]{64},48000_q2,$th,18,96q,original," "registro FP8X6 (paralelo8, 8 NAM, 8 IR, IR de 768024 B, 48000 q2, threads $th, saida=original +18 dB)"
    if ($Fase -eq 'lb3') {
        Chk 'INFO threads fp8x6: 2 threads \(fork-join, sem pipeline\): [1-9]\d* blocos' 'rig sim fp8x6: 2 threads em fork-join (blocos com nucleo contado)'
        if ($res -match 'INFO threads fs8x6') { Write-Host '  FALHA  serie com fork-join (nao divide serie)'; $bad++ } else { Write-Host '  OK     serie fs8x6 sem fork-join (controle)' }
        $mfp = [regex]::Match($res, 'INFO fp8x6: media ([\d.]+) us')
        Write-Host "  INFO   fp8x6 no QEMU (TCG, nao vale para o Pi): media $($mfp.Groups[1].Value) us"
    } else {
        if ($res -match 'INFO threads ') { Write-Host '  FALHA  fork-join ligado sem threads 2'; $bad++ } else { Write-Host '  OK     1 thread (sem fork-join)' }
    }
    Chk ',FS8X6,.*,serie,0,8,8,48,' 'registro FS8X6 (serie, 48 plugins)'
    Chk 'OK sim96_fp8x6' 'rig sim fp8x6 a 96 kHz carregou (multitaxa, bloco 12)'
    Chk 'OK sim192_fs8x6' 'rig sim fs8x6 a 192 kHz carregou (multitaxa, bloco 24)'
    Chk 'INFO fp8x6' 'rig sim fp8x6 carregou (8 ramos em paralelo)'
    Chk 'INFO fs8x4' 'rig sim fs8x4 carregou (x8 acima da estimativa: so aviso na medida)'
    if ($res -match '(?m)^OK sim48_f(n|i|l)') { Write-Host '  FALHA  a lb2 rodou pacote da lb1'; $bad++ } else { Write-Host '  OK     lb2 so com 2/4/8 x 5.x' }
}
if ($res -match '(?m)^FALHA') { Write-Host '  ATENCAO  ha linhas FALHA (ver acima)' }
$t = [regex]::Match($text, '(?s)==TELA-INI==\r?\n(.*?)==TELA-FIM==')
$linhas = @($t.Groups[1].Value -split "\r?\n" | ForEach-Object { $_.TrimEnd() } | Where-Object { $_ -ne '' })
Write-Host '--- tela do runner ---'; $linhas | ForEach-Object { Write-Host "  | $_" }
if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }
Write-Host "$Fase no QEMU: encanamento ok (1 boot, 48/96/192 x 2 passadas, pacotes da fase carregam, degraus s1 com registro) (os numeros do QEMU nao valem para o Pi)."
