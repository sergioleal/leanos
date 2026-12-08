# Prova no QEMU (raspi4b) a sessao rampa (gestora 09:02): 3 boots A-C (o reboot vira um arquivo; o plano roda 4 vezes), a grade da
# rampa (simulada: grosso ate o 1o estouro, depois fino) e 1 degrau real em X = 0 chamando o rig. Sem audio no QEMU: so o ENCANAMENTO.
#   .\scripts\qemu-rampa-test.ps1
param([int]$Seconds = 3600)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root 'out\qemu-rampa'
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
$t = [IO.File]::ReadAllText((Join-Path $files 'testes\rampa\teste.sh')) -replace '(?m)\|\| reboot\r?$', '|| write /dados/testes/reboot_$B.txt reboot pedido no boot $B'
if ($t -notmatch 'reboot_\$B') { throw 'teste.sh sem a linha do reboot' }
[IO.File]::WriteAllText((Join-Path $extra 'x_rampa.sh'), ($t -replace "`r", ''))
[IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), "rampa curto limite=1200`n")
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
mkdir /testes/rampa
cp /x_rampa.sh /testes/rampa/teste.sh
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
cat /dados/testes/rampa/resultado.txt
cat /dados/testes/rampa.ant/resultado.txt
ls /dados/testes
ls /dados/testes/rampa_hist
ls /dados/testes/rampa_hist/boot_A
cat /dados/testes/rampa_hist/boot_A/simula/resumo.txt
cat /dados/testes/rampa_hist/boot_A/simula/rampa.csv
cat /dados/testes/rampa_hist/boot_A/real/resumo.txt
cat /dados/testes/rampa_hist/boot_A/real/rampa.csv
cat /dados/testes/rampa_hist/boot_A/real/g0_x00000/comando.txt
cat /dados/testes/rampa_hist/boot_A/info_fim.txt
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
if (-not $m.Success) { Write-Host 'FALHOU: o /testes.sh nao chegou ao ==FIM-RESULTADO== (veja out\qemu-rampa\serial.txt)'; exit 1 }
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
Chk 'reboot_A\.txt' 'reboot pedido no boot A'
Chk 'reboot_B\.txt' 'reboot pedido no boot B'
if ($res -match 'reboot_C\.txt') { Write-Host '  FALHA  reboot pedido no boot C'; $bad++ } else { Write-Host '  OK     boot C nao pede reboot' }
Chk '(?m)^guarda 0 us: X_ok 118\.0 us/mf, X_falha 120\.0 us/mf' 'simulada g0 (modelo 120): grosso 0-120, fino 112-118 -> X_ok 118, X_falha 120'
Chk '(?m)^guarda 125 us: X_ok 114\.0 us/mf, X_falha 116\.0 us/mf' 'simulada g125 (modelo 115): fino para no 1o estouro (116)'
Chk '(?m)^boot,taxa_hz,estrategia,bloco_quadros,prazo_us,guarda_us,x_us_mf,fase,passos,duracao_s,n_blocos_nominal,blocos_tardios,pulos_tardio,concluidos_tardio,underruns,erros,perdas,sem_retorno,passos_integros,rt_p50_us,rt_p99_9_us,custo_bloco_p99_9_us,custo_bloco_max_us,estouro\r?$' 'cabecalho rampa.csv'
Chk ',0,0\.0,grosso,' 'degrau real em X=0'
Chk '(?m)atrasos=0\.00\r?$' 'comando do rig com a carga do degrau'
Chk 'rampa de carga: 1 degraus' 'resumo real (1 degrau, max=0)'
Chk 'Ticks/nuc : c0=\d+' 'info_fim com Ticks/nuc'
$t = [regex]::Match($text, '(?s)==TELA-INI==\r?\n(.*?)==TELA-FIM==')
$linhas = @($t.Groups[1].Value -split "\r?\n" | ForEach-Object { $_.TrimEnd() } | Where-Object { $_ -ne '' })
Write-Host '--- tela do runner ---'; $linhas | ForEach-Object { Write-Host "  | $_" }
if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }
Write-Host 'rampa no QEMU: encanamento ok (3 boots, grade simulada, degrau real chama o rig) (os numeros do QEMU nao valem para o Pi).'
