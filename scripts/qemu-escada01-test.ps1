# Prova no QEMU (raspi4b) a sessao escada01 (gestora 23:50): E0 (laco vazio) e E1 (+1 observador) em rt_com_fluxo e o controle nao_rt, com
# as colunas do PRODUTO (nucleo da thread de audio, trocas, pulos do tardio, ticks/IRQs do nucleo 3). Sem Quantum no QEMU o fluxo nao abre
# (e0_fluxo/e1_fluxo FALHA esperado; as colunas saem com o que houver). Execucoes de 3 s. NAO representa o Pi 500.
#   .\scripts\qemu-escada01-test.ps1
param([int]$Seconds = 2400)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root 'out\qemu-escada01'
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
Copy-Item (Join-Path $files 'testes\longos\pk\rig.txt') (Join-Path $extra 'x_longospk.txt')
Copy-Item $mesa (Join-Path $extra 'x_mesa.nbn')
foreach ($n in 'nam', 'ir') { Copy-Item (Join-Path $root "out\plugins\$n.plg") (Join-Path $extra "$n.plg") }
$cab = Join-Path $root 'models\ir\cab.nbi'
if (-not (Test-Path $cab)) { throw "falta a IR local cab.nbi (models\ir, fora do git)" }
Copy-Item $cab (Join-Path $extra 'x_cab.nbi')
Copy-Item (Join-Path $files 'testes\escada01\teste.sh') (Join-Path $extra 'x_e01_teste.sh')
[IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), "escada01 curto limite=600`n")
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
cp /x_longospk.txt /testes/longos/pk/rig.txt
mkdir /testes/escada01
cp /x_e01_teste.sh /testes/escada01/teste.sh
cp /x_testes.sh /testes.sh
cp /x_um.sh /testes/um.sh
cp /x_resumo.sh /testes/resumo.sh
cp /x_lista.txt /testes/lista.txt
write /pacote.txt pacote #TESTE commit abc1234
drain
echo ==TELA-INI==
source /testes.sh
echo ==TELA-FIM==
echo ==INICIO-RESULTADO==
cat /dados/testes/escada01/resultado.txt
ls /dados/testes/escada01_hist
cat /dados/testes/escada01_hist/nucleo46_execucoes.csv
cat /dados/testes/escada01_hist/nucleo46_nucleo_1s.csv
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
if (-not $m.Success) { Write-Host 'FALHOU: o /testes.sh nao chegou ao ==FIM-RESULTADO== (veja out\qemu-escada01\serial.txt)'; exit 1 }
$res = $m.Groups[1].Value
Set-Content (Join-Path $work 'resultado.txt') $res
Write-Host $res
$bad = 0
function Chk($pat, $nome) {
    if ($script:res -notmatch $pat) { Write-Host "  FALTA  $nome"; $script:bad++ } else { Write-Host "  OK     $nome" }
}
Chk 'RESULTADO escada01 (OK|FALHA|PARCIAL) \d+/\d+' 'RESULTADO escada01'
Chk '(?m),audio_nucleo_ini,audio_nucleo_fim,audio_trocas_nucleo,tardio_pulos,tardio_concluidos,ticks_c3_janela,irqs_c3_janela,obs_n,laco\r?$' 'cabecalho execucoes com o produto'
Chk '(?m),audio_nucleo,audio_trocas_nucleo,tardio_pulos,tardio_concluidos\r?$' 'cabecalho 1 s com o produto'
Chk '(?m)^1,\d+,E0,N/D,rt_com_fluxo,sem,.*,0,vazio\r?$' 'E0: laco vazio, 0 observadores'
Chk '(?m)^1,\d+,E1,N/D,rt_com_fluxo,1,.*,1,vazio\r?$' 'E1: laco vazio, 1 observador'
Chk '(?m)^1,\d+,controle,namir8,nao_rt_sem_fluxo,com,.*,2,dsp\r?$' 'controle: nao_rt namir8 com 2 observadores'
Chk '(?m)^OK e0\r?$' 'E0 rodou'
Chk '(?m)^OK e1\r?$' 'E1 rodou'
Chk '(?m)^OK controle\r?$' 'controle rodou'
Chk 'INFO e0: INFO n46_produto: thread de audio no nucleo' 'linha do produto na tela/resultado'
$t = [regex]::Match($text, '(?s)==TELA-INI==\r?\n(.*?)==TELA-FIM==')
$linhas = @($t.Groups[1].Value -split "\r?\n" | ForEach-Object { $_.TrimEnd() } | Where-Object { $_ -ne '' })
Write-Host '--- tela do runner ---'; $linhas | ForEach-Object { Write-Host "  | $_" }
if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }
Write-Host 'escada01 no QEMU: encanamento ok (E0, E1, controle, colunas do produto) (os numeros do QEMU nao valem para o Pi).'
