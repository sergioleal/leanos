# Prova no QEMU (raspi4b) a sessao rtl_decomp do #0221 (P3): os 2 boots (o reboot do boot 1 vira um arquivo; o plano roda 2 vezes na mesma
# maquina) e as 3 taxas x 5 aberturas x (traco, controle) com os nomes certos. Sem Quantum no QEMU o rig vivo nao mede: o rtl_cliques.csv
# NAO sai aqui (encanamento so). NAO representa o Pi 500.
#   .\scripts\qemu-rtl-decomp-test.ps1
param([int]$Seconds = 2400, [switch]$SemRetorno)
# -SemRetorno: simula o loopback sem retorno (a 1a abertura com traco vira 'nenhum clique voltou'); prova que o rtl_decomp para cedo
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root 'out\qemu-rtl-decomp'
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
# o reboot do boot 1 vira um arquivo (reboot_pedido_b<B>.txt; o eco nao chega a serial: o runner grava a saida da sessao) (o QEMU raspi4b nao reinicia pelo watchdog); o resto do roteiro e o do cartao
$t = [IO.File]::ReadAllText((Join-Path $files 'testes\rtl_decomp\teste.sh')) -replace '(?m)&& reboot\r?$', '&& write /dados/testes/reboot_pedido_b$B.txt reboot pedido no boot $B'
if ($t -notmatch 'reboot_pedido_b') { throw 'teste.sh sem a linha do reboot' }
[IO.File]::WriteAllText((Join-Path $extra 'x_rtl_teste.sh'), ($t -replace "`r", ''))
Copy-Item (Join-Path $files 'testes\rtl_decomp\um.sh') (Join-Path $extra 'x_rtl_um.sh')
$ab = [IO.File]::ReadAllText((Join-Path $files 'testes\rtl_decomp\ab.sh'))
if ($SemRetorno) {
    $ab2 = $ab.Replace('grep -q "nenhum clique voltou" $1/t$2/a${4}t/resultado.txt &&', 'test -d $1/t$2/a${4}t &&')
    if ($ab2 -eq $ab) { throw 'ab.sh sem a checagem do retorno' }
    $ab = $ab2
}
[IO.File]::WriteAllText((Join-Path $extra 'x_rtl_ab.sh'), ($ab -replace "`r", ''))
[IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), "rtl_decomp curto limite=3000`n")
$init = @'
mkdir /testes
mkdir /testes/rtl_decomp
cp /x_rtl_teste.sh /testes/rtl_decomp/teste.sh
cp /x_rtl_um.sh /testes/rtl_decomp/um.sh
cp /x_rtl_ab.sh /testes/rtl_decomp/ab.sh
cp /x_testes.sh /testes.sh
cp /x_um.sh /testes/um.sh
cp /x_resumo.sh /testes/resumo.sh
cp /x_lista.txt /testes/lista.txt
write /pacote.txt pacote #TESTE commit abc1234
drain
echo ==TELA-INI==
source /testes.sh
echo ==BOOT2==
source /testes.sh
echo ==TELA-FIM==
echo ==INICIO-RESULTADO==
cat /dados/testes/rtl_decomp/resultado.txt
cat /dados/testes/rtl_decomp.ant/resultado.txt
ls /dados/testes/rtl_decomp_b1
ls /dados/testes/rtl_decomp_b2
ls /dados/testes/rtl_decomp_b2/t96000
cat /dados/testes/rtl_decomp_b1/feito.txt
ls /dados/testes
cat /dados/testes/reboot_pedido_b1.txt
cat /dados/testes/rtl_decomp_b1/sem_retorno.txt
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
if (-not $m.Success) { Write-Host 'FALHOU: o /testes.sh nao chegou ao ==FIM-RESULTADO== (veja out\qemu-rtl-decomp\serial.txt)'; exit 1 }
$res = $m.Groups[1].Value
Set-Content (Join-Path $work 'resultado.txt') $res
Write-Host $res
$bad = 0
function Chk($pat, $nome) {
    if ($script:res -notmatch $pat) { Write-Host "  FALTA  $nome"; $script:bad++ } else { Write-Host "  OK     $nome" }
}
Chk 'RESULTADO rtl_decomp (OK|FALHA|PARCIAL) \d+/\d+' 'RESULTADO rtl_decomp'
if ($SemRetorno) {
    Chk '(?m)^FALHA retorno_loopback' 'ck retorno_loopback FALHA'
    Chk 'sem retorno no loopback na abertura 1 a 48000 Hz' 'sem_retorno.txt da abertura 1 a 48 kHz'
    if ($res -match 'taxa_96000|csv_48000_a2|reboot pedido') { Write-Host '  FALHA  seguiu depois da 1a abertura sem retorno'; $bad++ } else { Write-Host '  OK     parou na 1a abertura (sem 96 kHz, sem reboot)' }
    if ($text -notmatch 'SEM RETORNO no loopback') { Write-Host '  FALHA  aviso SEM RETORNO fora da tela'; $bad++ } else { Write-Host '  OK     aviso SEM RETORNO na tela' }
    if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }
    Write-Host 'rtl_decomp -SemRetorno no QEMU: parou cedo, sem reiniciar.'; exit 0
}
Chk 'boot 1 do rtl_decomp' 'boot 1 (sem feito.txt)'
Chk 'boot 2 do rtl_decomp' 'boot 2 (viu o feito.txt do boot 1)'
Chk '(?m)^boot1' 'feito.txt gravado no boot 1'
foreach ($hz in 48000, 96000, 192000) {
    Chk "(?m)^(OK|FALHA) taxa_$hz" "troca para $hz"
    foreach ($a in 1..5) { Chk "(?m)^(OK|FALHA) csv_${hz}_a$a" "abertura $a com traco a $hz"; Chk "(?m)^(OK|FALHA) ab_${hz}_a$a" "abertura $a controle a $hz" }
}
Chk 'a5t/' 'pasta a5t no boot 2 (96 kHz)'
Chk 'a5c/' 'pasta a5c no boot 2 (96 kHz)'
Chk 'reboot pedido no boot 1' 'reboot pedido no boot 1'
if ($res -match 'reboot_pedido_b2') { Write-Host '  FALHA  reboot pedido tambem no boot 2'; $bad++ } else { Write-Host '  OK     boot 2 nao pede reboot' }
$t = [regex]::Match($text, '(?s)==TELA-INI==\r?\n(.*?)==TELA-FIM==')
$linhas = @($t.Groups[1].Value -split "\r?\n" | ForEach-Object { $_.TrimEnd() } | Where-Object { $_ -ne '' })
Write-Host '--- tela do runner ---'; $linhas | ForEach-Object { Write-Host "  | $_" }
if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }
Write-Host 'rtl_decomp no QEMU: encanamento ok (2 boots, 3 taxas x 5 aberturas x traco/controle) (os numeros do QEMU nao valem para o Pi).'
