# Prova no QEMU (raspi4b) a sessao nucleo46 (Lab NUCLEO46 v6): os 4 boots A-D (o reboot vira um arquivo; o plano roda 5 vezes na mesma
# maquina: A, B, C, D e uma 5a que nao faz nada), a ordem das condicoes/boards por boot, a variante e os 3 CSVs com os cabecalhos.
# Execucoes de 3 s; sem Quantum o rt_com_fluxo nao abre o fluxo (n46_fluxo FALHA esperado). NAO representa o Pi 500.
#   .\scripts\qemu-nucleo46-test.ps1
param([int]$Seconds = 2400)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root 'out\qemu-nucleo46'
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
# o reboot vira um arquivo (reboot_<boot>.txt): o QEMU raspi4b nao reinicia pelo watchdog; o resto do roteiro e o do cartao
$t = [IO.File]::ReadAllText((Join-Path $files 'testes\nucleo46\teste.sh')) -replace '(?m)\|\| reboot\r?$', '|| write /dados/testes/reboot_$B.txt reboot pedido no boot $B'
if ($t -notmatch 'reboot_\$B') { throw 'teste.sh sem a linha do reboot' }
[IO.File]::WriteAllText((Join-Path $extra 'x_n46_teste.sh'), ($t -replace "`r", ''))
foreach ($n in 'um.sh', 'var2.sh') { Copy-Item (Join-Path $files "testes\nucleo46\$n") (Join-Path $extra "x_n46_$n") }
# no QEMU nao ha blocos >= 40 ms: a regra "0 nas duas = nao roda" sai daqui para a variante e a volta rodarem (o resto do var.sh e o do cartao)
$v = [IO.File]::ReadAllText((Join-Path $files 'testes\nucleo46\var.sh')) -replace '(?m)^test \$N1 -eq 0 && test \$N2 -eq 0 && V=nenhuma\r?$', 'tinfo qemu "QEMU: variante forcada"'
if ($v -notmatch 'variante forcada') { throw 'var.sh sem a linha do V=nenhuma' }
[IO.File]::WriteAllText((Join-Path $extra 'x_n46_var.sh'), ($v -replace "`r", ''))
[IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), "nucleo46 curto limite=1200`n")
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
mkdir /testes/nucleo46
cp /x_n46_teste.sh /testes/nucleo46/teste.sh
cp /x_n46_um.sh /testes/nucleo46/um.sh
cp /x_n46_var.sh /testes/nucleo46/var.sh
cp /x_n46_var2.sh /testes/nucleo46/var2.sh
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
echo ==BOOT-D==
source /testes.sh
echo ==BOOT-5==
source /testes.sh
echo ==TELA-FIM==
echo ==INICIO-RESULTADO==
cat /dados/testes/nucleo46/resultado.txt
cat /dados/testes/nucleo46.ant/resultado.txt
ls /dados/testes
ls /dados/testes/nucleo46_hist
ls /dados/testes/nucleo46_hist/boot_A
ls /dados/testes/nucleo46_hist/boot_B
cat /dados/testes/nucleo46_hist/nucleo46_execucoes.csv
cat /dados/testes/nucleo46_hist/nucleo46_eventos.csv
cat /dados/testes/nucleo46_hist/nucleo46_nucleo_1s.csv
cat /dados/testes/nucleo46_hist/boot_A/longos0219/resultado.txt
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
if (-not $m.Success) { Write-Host 'FALHOU: o /testes.sh nao chegou ao ==FIM-RESULTADO== (veja out\qemu-nucleo46\serial.txt)'; exit 1 }
$res = $m.Groups[1].Value
Set-Content (Join-Path $work 'resultado.txt') $res
Write-Host $res
$bad = 0
function Chk($pat, $nome) {
    if ($script:res -notmatch $pat) { Write-Host "  FALTA  $nome"; $script:bad++ } else { Write-Host "  OK     $nome" }
}
Chk 'os 4 boots ja rodaram' '5a rodada nao faz nada (fim_D.txt)'
Chk 'boot D feito: os 4 boots rodaram' 'boot D termina sem reboot'
Chk 'fim_A\.txt' 'fim_A.txt'
Chk 'fim_D\.txt' 'fim_D.txt'
Chk 'reboot_A\.txt' 'reboot pedido no boot A'
Chk 'reboot_C\.txt' 'reboot pedido no boot C'
if ($res -match 'reboot_D\.txt') { Write-Host '  FALHA  reboot pedido no boot D'; $bad++ } else { Write-Host '  OK     boot D nao pede reboot' }
Chk '(?m)^boot,boot_unix,plano,board,condicao,observadores,nucleo_real_ini,nucleo_real_fim,nucleo_dominante,frac_nucleo_dominante,duracao_s,blocos,ordem_no_boot,cartao_id,versao,desde_boot_s_inicio,n_gt125us,n_gt1ms,n_gt5ms,n_gt10ms,n_ge40ms,obs_cobertura,maior_lacuna_us_nucleo,pior_us,fluxo' 'cabecalho execucoes'
Chk '(?m)^boot,plano,board,condicao,observadores,nucleo_real,inicio_cntpct,duracao_us,desde_boot_s,desde_plano_s,observadores_max_us,atividade_grav_cntpct' 'cabecalho eventos'
Chk '(?m)^boot,plano,board,condicao,observadores,t_s,nucleo_real' 'cabecalho nucleo_1s'
foreach ($b in 'A', 'B', 'C', 'D') {
    foreach ($c in 'nao_rt_sem_fluxo', 'rt_sem_fluxo', 'rt_com_fluxo') {
        foreach ($bd in 'ir8def', 'namir8') { Chk "(?m)^$b,\d+,matriz,$bd,$c,com," "boot $b $c $bd (linha do csv)" }
    }
}
# ordem: A = nao_rt primeiro (ordem 1 ir8def); B = rt_com primeiro (ordem 1 namir8)
Chk '(?m)^A,\d+,matriz,ir8def,nao_rt_sem_fluxo,com,\d+,\d+,\d+,[0-9.]+,[0-9.]+,\d+,1,' 'boot A: ordem 1 = nao_rt ir8def'
Chk '(?m)^B,\d+,matriz,namir8,rt_com_fluxo,com,\d+,\d+,\d+,[0-9.]+,[0-9.]+,\d+,1,' 'boot B: ordem 1 = rt_com namir8'
Chk '(?m)^A,\d+,matriz,namir8,rt_com_fluxo,com,\d+,\d+,\d+,[0-9.]+,[0-9.]+,\d+,8,' 'boot A: ordem 8 = rt_com namir8'
Chk 'variante em (ir8def|namir8)' 'escolha da variante'
foreach ($b in 'A', 'B', 'C', 'D') { Chk "(?m)^$b,\d+,variante,\w+,nao_rt_sem_fluxo,sem," "boot $b variante sem observadores em nao_rt"; Chk "(?m)^$b,\d+,volta,\w+,nao_rt_sem_fluxo,com," "boot $b volta do padrao em nao_rt" }
Chk '(?m)^A,\d+,variante,\w+,nao_rt_sem_fluxo,sem,\d+,\d+,\d+,[0-9.]+,[0-9.]+,\d+,3,' 'boot A: variante na ordem 3'
Chk '(?m)^A,\d+,matriz,ir8def,rt_sem_fluxo,com,\d+,\d+,\d+,[0-9.]+,[0-9.]+,\d+,5,' 'boot A: rt_sem ir8def na ordem 5'
Chk '(?m)^B,\d+,matriz,ir8def,nao_rt_sem_fluxo,com,\d+,\d+,\d+,[0-9.]+,[0-9.]+,\d+,6,' 'boot B: nao_rt ir8def na ordem 6'
Chk '(?m)^B,\d+,volta,\w+,nao_rt_sem_fluxo,com,\d+,\d+,\d+,[0-9.]+,[0-9.]+,\d+,8,' 'boot B: volta na ordem 8'
Chk 'INFO tempo namir8:' 'longos0219 rodou'
$t = [regex]::Match($text, '(?s)==TELA-INI==\r?\n(.*?)==TELA-FIM==')
$linhas = @($t.Groups[1].Value -split "\r?\n" | ForEach-Object { $_.TrimEnd() } | Where-Object { $_ -ne '' })
Write-Host '--- tela do runner ---'; $linhas | ForEach-Object { Write-Host "  | $_" }
if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }
Write-Host 'nucleo46 no QEMU: encanamento ok (4 boots, ordem, variante, 3 csv) (os numeros do QEMU nao valem para o Pi).'
