# Prova no QEMU (raspi4b) a sessao usb_retry (gestora 14:57): o roteiro roda, o info tem as linhas Ticks/nuc, IRQs/nuc e Espurias e os
# ticks crescem em 30 s. O QEMU nao tem xHCI: a nova tentativa da Scarlett (Disable Slot, reset, esquema antigo) NAO e exercitada aqui,
# so compila; ela se prova no Pi. NAO representa o Pi 500.
#   .\scripts\qemu-usb-retry-test.ps1
param([int]$Seconds = 600)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root 'out\qemu-usb-retry'
New-Item -ItemType Directory -Force $work | Out-Null
$extra = Join-Path $work 'extra'
Remove-Item $extra -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $extra | Out-Null

& powershell -NoProfile -File (Join-Path $root 'scripts\build.ps1') -Board qemu | Select-Object -Last 2
Copy-Item (Join-Path $root 'out\leanos-qemu.img') (Join-Path $work 'leanos-qemu.img') -Force

$files = Join-Path $root 'sdcard\files'
Copy-Item (Join-Path $files 'testes.sh') (Join-Path $extra 'x_testes.sh')
Copy-Item (Join-Path $files 'testes\um.sh') (Join-Path $extra 'x_um.sh')
Copy-Item (Join-Path $files 'testes\resumo.sh') (Join-Path $extra 'x_resumo.sh')
$t = [IO.File]::ReadAllText((Join-Path $files 'testes\usb_retry\teste.sh'))
[IO.File]::WriteAllText((Join-Path $extra 'x_ur_teste.sh'), ($t -replace "`r", ''))
[IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), "usb_retry limite=600`n")
$init = @'
mkdir /testes
mkdir /testes/usb_retry
cp /x_ur_teste.sh /testes/usb_retry/teste.sh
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
cat /dados/testes/usb_retry/resultado.txt
cat /dados/testes/usb_retry/info_30.txt
ls /dados/testes/usb_retry
echo ==FIM-RESULTADO==
'@
[IO.File]::WriteAllText((Join-Path $extra 'init.sh'), ($init -replace "`r", ''))
'sh' | Set-Content (Join-Path $extra 'autostart') -Encoding ASCII
$env:LEANOS_SD_EXTRA = $extra
$img = Join-Path $work 'sd.img'
& powershell -NoProfile -File (Join-Path $root 'scripts\make-sd-image.ps1') -Out $img | Select-Object -Last 1
$fs = [IO.File]::Open($img, 'Open', 'ReadWrite'); $fs.SetLength(128MB); $fs.Close()
$storepack = Join-Path $root 'store\target\x86_64-pc-windows-msvc\release\storepack.exe'
if (-not (Test-Path $storepack)) { throw "storepack nao compilado ($storepack)" }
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
if (-not $m.Success) { Write-Host 'FALHOU: o /testes.sh nao chegou ao ==FIM-RESULTADO== (veja out\qemu-usb-retry\serial.txt)'; exit 1 }
$res = $m.Groups[1].Value
Set-Content (Join-Path $work 'resultado.txt') $res
Write-Host $res
$bad = 0
function Chk($pat, $nome) {
    if ($script:res -notmatch $pat) { Write-Host "  FALTA  $nome"; $script:bad++ } else { Write-Host "  OK     $nome" }
}
Chk 'RESULTADO usb_retry OK \d+/\d+' 'RESULTADO usb_retry OK'
Chk '(?m)^INFO tentativas: ' 'tinfo tentativas'
Chk '(?m)^OK contadores' 'ck contadores'
Chk '(?m)^INFO midi: 0 linha' 'tinfo midi (QEMU sem USB: 0)'
Chk 'IRQs/nuc  : c0=\d+' 'linha IRQs/nuc'
Chk 'Espurias  : c0=\d+' 'linha Espurias'
# ticks do c0 crescem entre info_0 e info_30 (30 s)
$a = [regex]::Match($res, 'INFO ticks_0: Ticks/nuc : c0=(\d+)'); $b = [regex]::Match($res, 'INFO ticks_30: Ticks/nuc : c0=(\d+)')
if ($a.Success -and $b.Success -and [int64]$b.Groups[1].Value -gt [int64]$a.Groups[1].Value) { Write-Host "  OK     ticks do c0 cresceram ($($a.Groups[1].Value) -> $($b.Groups[1].Value) em 30 s)" } else { Write-Host '  FALHA  ticks do c0 nao cresceram'; $bad++ }
if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }
Write-Host 'usb_retry no QEMU: roteiro e contadores ok (a nova tentativa da Scarlett so se prova no Pi).'
