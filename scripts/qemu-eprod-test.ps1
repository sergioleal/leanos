# Prova no QEMU (raspi4b) a sessao eprod (gestora 07:55/08:10): 3 boots A-C (o reboot vira um arquivo; o plano roda 4 vezes), os 12
# pacotes da matriz CARREGAM no rig sim em bloco 6 (NAM, IR, ganho, gate, EQ) e o autoconf degraus D0/FN1/FL4C8D gera o resumo. Sem audio
# no QEMU: so o ENCANAMENTO; os numeros do QEMU NAO representam o Pi 500.
#   .\scripts\qemu-eprod-test.ps1
param([int]$Seconds = 3600)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root 'out\qemu-eprod'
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
$cab = Join-Path $root 'models\ir\cab.nbi'
if (-not (Test-Path $cab)) { $cab = Join-Path $root '..\os\models\ir\cab.nbi' }
if (-not (Test-Path $cab)) { throw "falta a IR local cab.nbi (models\ir, fora do git)" }
Copy-Item (Join-Path $files 'testes.sh') (Join-Path $extra 'x_testes.sh')
Copy-Item (Join-Path $files 'testes\um.sh') (Join-Path $extra 'x_um.sh')
Copy-Item (Join-Path $files 'testes\resumo.sh') (Join-Path $extra 'x_resumo.sh')
Copy-Item $mesa (Join-Path $extra 'x_mesa.nbn')
Copy-Item $cab (Join-Path $extra 'x_cab.nbi')
foreach ($n in 'nam', 'ir', 'gain', 'gate', 'eq') { Copy-Item (Join-Path $root "out\plugins\$n.plg") (Join-Path $extra "$n.plg") }
$pks = 'fn1', 'fi1', 'fni1', 'fl1c1', 'fl2c1', 'fl4c1', 'fn2', 'fi2', 'fni2', 'fl1c2', 'fl2c2', 'fl4c2', 'fn8', 'fi8', 'fni8', 'fl1c8', 'fl2c8', 'fl4c8', 'fi8d', 'fni8d', 'fl4c8d'
foreach ($p in $pks) { Copy-Item (Join-Path $files "testes\nam\$p\rig.txt") (Join-Path $extra "x_$p.txt") }
$t = [IO.File]::ReadAllText((Join-Path $files 'testes\eprod\teste.sh')) -replace '(?m)\|\| reboot\r?$', '|| write /dados/testes/reboot_$B.txt reboot pedido no boot $B'
if ($t -notmatch 'reboot_\$B') { throw 'teste.sh sem a linha do reboot' }
[IO.File]::WriteAllText((Join-Path $extra 'x_eprod.sh'), ($t -replace "`r", ''))
[IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), "eprod curto limite=2400`n")
$cps = ($pks | ForEach-Object { "mkdir /testes/nam/$_`ncp /x_$_.txt /testes/nam/$_/rig.txt" }) -join "`n"
$init = @'
mkdir /plugins
cp /nam.plg /plugins/nam.plg
cp /ir.plg /plugins/ir.plg
cp /gain.plg /plugins/gain.plg
cp /gate.plg /plugins/gate.plg
cp /eq.plg /plugins/eq.plg
mkdir /rig
mkdir /rig/models
cp /x_mesa.nbn /rig/models/mesa.nbn
mkdir /rig/ir
cp /x_cab.nbi /rig/ir/cab.nbi
mkdir /testes
mkdir /testes/nam
@@CPS@@
mkdir /testes/eprod
cp /x_eprod.sh /testes/eprod/teste.sh
cp /x_testes.sh /testes.sh
cp /x_um.sh /testes/um.sh
cp /x_resumo.sh /testes/resumo.sh
cp /x_lista.txt /testes/lista.txt
write /pacote.txt pacote #TESTE commit abc1234
drain
echo ==TELA-INI==
source /testes.sh
echo ==BOOT-B==
source /testes.sh
echo ==BOOT-C==
source /testes.sh
echo ==BOOT-4==
source /testes.sh
echo ==TELA-FIM==
echo ==INICIO-RESULTADO==
cat /dados/testes/eprod/resultado.txt
cat /dados/testes/eprod.ant/resultado.txt
ls /dados/testes
ls /dados/testes/eprod_hist
ls /dados/testes/eprod_hist/boot_A
cat /dados/testes/eprod_hist/boot_A/real/resumo.txt
cat /dados/testes/eprod_hist/boot_C/sim_fl4c8d/resultado.txt
cat /dados/testes/eprod_hist/boot_A/real/degraus.csv
cat /dados/testes/eprod_hist/boot_A/info_fim.txt
echo ==FIM-RESULTADO==
'@
$init = $init.Replace('@@CPS@@', $cps)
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
if (-not $m.Success) { Write-Host 'FALHOU: o /testes.sh nao chegou ao ==FIM-RESULTADO== (veja out\qemu-eprod\serial.txt)'; exit 1 }
$res = $m.Groups[1].Value
Set-Content (Join-Path $work 'resultado.txt') $res
Write-Host $res
$bad = 0
function Chk($pat, $nome) {
    if ($script:res -notmatch $pat) { Write-Host "  FALTA  $nome"; $script:bad++ } else { Write-Host "  OK     $nome" }
}
Chk 'os 3 boots ja rodaram' '4a rodada nao faz nada (fim_C.txt)'
Chk 'boot C feito: os 3 boots rodaram' 'boot C termina sem reboot'
Chk 'fim_A\.txt' 'fim_A.txt'
Chk 'fim_C\.txt' 'fim_C.txt'
Chk 'reboot_A\.txt' 'reboot pedido no boot A'
Chk 'reboot_B\.txt' 'reboot pedido no boot B'
if ($res -match 'reboot_C\.txt') { Write-Host '  FALHA  reboot pedido no boot C'; $bad++ } else { Write-Host '  OK     boot C nao pede reboot' }
Chk 'degraus da cadeia:' 'resumo do autoconf degraus'
Chk '(?m)^D0 carga 0\.00 S2:' 'linha D0 S2'
Chk '(?m)^FN1 carga 0\.00 S2:' 'linha FN1 S2'
Chk '(?m)^FL4C8D - D0 carga 0\.00 S2' 'FL4C8D - D0 (mesma rodada)'
Chk '(?m)^FN1 carga 0\.00 S2 METRICA: round trip p50' 'linha METRICA'
Chk 'aquec_p50_us,rt_p99_9_us,rt_max_us,erros,underruns,perdas,sem_retorno,recusados,tardios_chamada' 'cabecalho degraus.csv com a metrica'
if (([regex]::Matches($res, '(?m)^D0 carga 0\.00 S2:')).Count -ne 1) { Write-Host '  FALHA  linha D0 S2 repetida (carga 0)'; $bad++ } else { Write-Host '  OK     carga 0 sem linhas repetidas' }
if ($res -match 'FALHA sim_') { Write-Host '  FALHA  algum rig sim nao carregou'; $bad++ } else { Write-Host '  OK     sem FALHA sim_ (as 21 celulas carregaram)' }
Chk 'INFO fl4c8d' 'rig sim fl4c8d carregou (8 cadeias NAM+IR+ganho+gate+2 EQ, defasadas)'
if ($res -match '(?m)^FALHA') { Write-Host '  ATENCAO  ha linhas FALHA (ver acima)' }
Chk 'Ticks/nuc : c0=\d+' 'info_fim com Ticks/nuc'
$t = [regex]::Match($text, '(?s)==TELA-INI==\r?\n(.*?)==TELA-FIM==')
$linhas = @($t.Groups[1].Value -split "\r?\n" | ForEach-Object { $_.TrimEnd() } | Where-Object { $_ -ne '' })
Write-Host '--- tela do runner ---'; $linhas | ForEach-Object { Write-Host "  | $_" }
if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }
Write-Host 'eprod no QEMU: encanamento ok (3 boots, 21 pacotes carregam, degraus com resumo) (os numeros do QEMU nao valem para o Pi).'
