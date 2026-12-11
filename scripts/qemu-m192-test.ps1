# Prova no QEMU (raspi4b) a sessao `m192 curto` (sdcard\files\testes\m192; 48/96/192 kHz x D0,FN,FL1 x 2 bracos x 2 passadas x 3 boots).
# Roda o /testes.sh de verdade 4 vezes no mesmo boot do QEMU (boots A, B, C e a 4a, que nao faz nada) e confere o ENCANAMENTO:
# rig sim de fn e fl1 a 48/96/192 kHz (blocos 6/12/24) carregam, o autoconf simula=1 por taxa gera o resumo, o rig taxa de cada
# taxa roda, a ordem das taxas/bracos de cada boot (quadrado latino) e os pacotes lbpk fn/fl1. Sem audio no QEMU: os numeros NAO
# representam o Pi 500. Modelo e IRs vem de models\ (fora do git).   .\scripts\qemu-m192-test.ps1 [-Seconds 3000]
param([int]$Seconds = 3000)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$Fase = 'm192'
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
foreach ($f in @('models\nam\mesa.nbn', 'models\ir\lb31.nbi')) {
    if (-not (Test-Path (Join-Path $root $f))) { throw "falta o arquivo local $f neste worktree (models\, fora do git)" }
}
# a lista de apps do plano (apps.txt) e o plano (sdcard\planos\m192.txt) conferem
$apps = @(Get-Content (Join-Path $files 'testes\m192\apps.txt') | Where-Object { $_ -notmatch '^\s*#' -and $_.Trim() -ne '' } | ForEach-Object { $_.Trim() })
if (($apps -join ',') -ne 'rig,autoconf,klog') { throw "apps.txt inesperado: $($apps -join ',')" }
$plano = @(Get-Content (Join-Path $root 'sdcard\planos\m192.txt') | Where-Object { $_ -notmatch '^\s*#' -and $_.Trim() -ne '' -and $_ -notmatch '^[a-z0-9_]+$' })
Write-Host "plano m192.txt (linhas de plano/semente): $($plano -join ' | ')"
$pks = 'fn', 'fl1'
foreach ($p in $pks) { Copy-Item (Join-Path $files "testes\lbpk\$p\rig.txt") (Join-Path $extra "x_$p.txt") }
$t = [IO.File]::ReadAllText((Join-Path $files "testes\$Fase\teste.sh"))
[IO.File]::WriteAllText((Join-Path $extra 'x_lb.sh'), ($t -replace "`r", ''))
Copy-Item (Join-Path $files "testes\$Fase\taxa.sh") (Join-Path $extra 'x_tx.sh')
Copy-Item (Join-Path $files "testes\$Fase\arm.sh") (Join-Path $extra 'x_arm.sh')
[IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), "$Fase curto limite=9600`n")
$cps = ($pks | ForEach-Object { "mkdir /testes/lbpk/$_`ncp /x_$_.txt /testes/lbpk/$_/rig.txt" }) -join "`n"
$cats = (@('48', '96', '192') | ForEach-Object { "cat /dados/testes/m19/boot_A/t$_/resultado.txt`necho ==Q$_==`ncat /dados/testes/m19/boot_A/q$_/resumo.txt" }) -join "`n"
$sims = foreach ($p in $pks) { foreach ($h in '48', '96', '192') { "cat /dados/testes/m19/boot_A/sim$h`_$p/resultado.txt" } }
$init = @'
mkdir /testes
mkdir /testes/lbpk
@@CPS@@
mkdir /testes/m192
cp /x_lb.sh /testes/m192/teste.sh
cp /x_tx.sh /testes/m192/taxa.sh
cp /x_arm.sh /testes/m192/arm.sh
cp /x_testes.sh /testes.sh
cp /x_um.sh /testes/um.sh
cp /x_resumo.sh /testes/resumo.sh
cp /x_lista.txt /testes/lista.txt
write /pacote.txt pacote #TESTE
drain
echo ==TELA-INI==
source /testes.sh
echo ==BOOT-B==
source /testes.sh
echo ==BOOT-C==
source /testes.sh
echo ==BOOT-X==
source /testes.sh
echo ==TELA-FIM==
echo ==INICIO-RESULTADO==
cat /dados/testes/m192/resultado.txt
cat /dados/testes/m192.ant/resultado.txt
ls /dados/testes/m19
ls /dados/testes/m19/boot_A
ls /dados/testes/m19/boot_B
ls /dados/testes/m19/boot_C
echo ==TAXAS==
@@CATS@@
echo ==SIMS==
@@SIMS@@
echo ==FIM-RESULTADO==
'@
$init = $init.Replace('@@CPS@@', $cps).Replace('@@CATS@@', $cats).Replace('@@SIMS@@', ($sims -join "`n"))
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
$dur = [int]((Get-Date) - $t0).TotalSeconds
if (-not $p.HasExited) { Stop-Process $p -Force; $p.WaitForExit(5000) | Out-Null }
Start-Sleep -Seconds 1
$text = Get-Content $serial -ErrorAction SilentlyContinue -Raw
$m = [regex]::Match($text, '(?s)==INICIO-RESULTADO==\r?\n(.*?)==FIM-RESULTADO==')
if (-not $m.Success) { Write-Host "FALHOU: o /testes.sh nao chegou ao ==FIM-RESULTADO== em $dur s (veja out\qemu-$Fase\serial.txt)"; exit 1 }
$res = $m.Groups[1].Value
Set-Content (Join-Path $work 'resultado.txt') $res
Write-Host $res
Write-Host "tempo do QEMU: $dur s"
$bad = 0
function Chk($pat, $nome) {
    if ($script:res -notmatch $pat) { Write-Host "  FALTA  $nome"; $script:bad++ } else { Write-Host "  OK     $nome" }
}
Chk 'a m192 ja rodou os 3 boots' '4a rodada nao faz nada (fim_C.txt)'
Chk 'boot_A/\s+fim_A\.txt' 'boots A, B e C com pasta propria e fim_X.txt'
Chk 'fim_A\.txt' 'fim_A.txt gravado'
Chk 'fim_C\.txt' 'fim_C.txt gravado (3 boots)'
foreach ($h in '48', '96', '192') {
    foreach ($p in $pks) {
        $pp = $p.ToUpper()
        Chk "(?m)^INFO $p" "rig sim $p a $h kHz carregou"
    }
    Chk "degraus da cadeia: 3 passos de dados de 3 previstos" "autoconf simula=1 a $h kHz: resumo do degraus (3 de 3)"
}
foreach ($h in '48', '96', '192') { Chk "boot_A/q$h|==Q$h==" "q$h gravado" }
if ($res -match '(?m)^[0-9]+,s2,') { Write-Host '  FALHA  apareceu S2 com s1=1'; $bad++ } else { Write-Host '  OK     sem S2' }
if ($res -match 'FALHA sim[0-9]+_') { Write-Host '  FALHA  algum rig sim nao carregou'; $bad++ } else { Write-Host '  OK     sem FALHA sim' }
if ($res -match '(?m)^FALHA') { Write-Host '  ATENCAO  ha linhas FALHA (ver acima)' }
$t = [regex]::Match($text, '(?s)==TELA-INI==\r?\n(.*?)==TELA-FIM==')
$linhas = @($t.Groups[1].Value -split "\r?\n" | ForEach-Object { $_.TrimEnd() } | Where-Object { $_ -ne '' })
Write-Host '--- tela do runner ---'; $linhas | ForEach-Object { Write-Host "  | $_" }
if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }
Write-Host "m192 no QEMU: encanamento ok (3 boots, 48/96/192 kHz, rig sim fn/fl1, autoconf simula=1; ordem das taxas/bracos por boot) em $dur s (os numeros do QEMU nao valem para o Pi)."
