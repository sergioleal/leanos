# Prova no QEMU (raspi4b, 4 nucleos) do microbenchmark do WFE isolado (docs/PLANO_WFE_ISOLADO.md): preflight + uma rodada de cada braco (M0 e M1) + sem sinalizacao curta.
# Os NUMEROS do QEMU nao representam o Pi 500 (so provam o encanamento). Nao grava no cartao.   .\scripts\qemu-wfe-test.ps1 [-Seconds 600] [-SemBuild] [-Cmd "wfeiso ..."]
param([int]$Seconds = 600, [switch]$SemBuild, [string]$Cmd = '', [switch]$Plano, [switch]$Falha)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root 'out\qemu-wfe'
New-Item -ItemType Directory -Force $work | Out-Null
$extra = Join-Path $work 'extra'
Remove-Item $extra -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $extra | Out-Null
if (-not $SemBuild) { & powershell -NoProfile -File (Join-Path $root 'scripts\build.ps1') -Board qemu | Select-Object -Last 2 }
Copy-Item (Join-Path $root 'out\leanos-qemu.img') (Join-Path $work 'leanos-qemu.img') -Force
$cmds = if ($Cmd) { $Cmd } else {
    $l = @('wfeiso pre')
    foreach ($b in 'A','B','C','D','E') { $l += "wfeiso run $b 0 1000 200"; if ($b -ne 'D') { $l += "wfeiso run $b 1 1000 200" } }
    $l += 'wfeiso run A 0 125 2000'
    $l += 'wfeiso nosig B 1 2'
    $l += 'wfeiso nosig C 1 2'
    $l += 'wfeiso run A 1 1000 100 0 1'
    $l -join "`n"
}
if ($Plano) {
    # o /testes.sh de verdade com o plano bloqueio18 (bloq_wfe1 em modo curto): prova o roteiro, o preflight e os dois ramos (-Falha)
    $files = Join-Path $root 'sdcard\files'
    Copy-Item (Join-Path $files 'testes.sh') (Join-Path $extra 'x_testes.sh')
    Copy-Item (Join-Path $files 'testes\um.sh') (Join-Path $extra 'x_um.sh')
    Copy-Item (Join-Path $files 'testes\resumo.sh') (Join-Path $extra 'x_resumo.sh')
    Copy-Item (Join-Path $files 'testes\bloq_wfe1\teste.sh') (Join-Path $extra 'x_w1.sh')
    $lista = if ($Falha) { "bloq_wfe1 ab curto ambfalha limite=900" } else { "bloq_wfe1 ab curto limite=900" }
    [IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), $lista)
    $cmds = "mkdir /testes`
mkdir /testes/bloq_wfe1`
cp /x_testes.sh /testes.sh`
cp /x_um.sh /testes/um.sh`
cp /x_resumo.sh /testes/resumo.sh`
cp /x_lista.txt /testes/lista.txt`
cp /x_w1.sh /testes/bloq_wfe1/teste.sh`
write /pacote.txt pacote #TESTE commit abc1234`
source /testes.sh`
echo ==RESULTADO==`
cat /dados/testes/bloq_wfe1/AMBIENTE.txt`
cat /dados/testes/bloq_wfe1/resultado.txt"
}
@"
mkdir /dados
mkdir /dados/testes
date
$cmds
date
echo FIM-TESTE
"@ | Set-Content (Join-Path $extra 'init.sh') -Encoding ASCII
'sh' | Set-Content (Join-Path $extra 'autostart') -Encoding ASCII
$env:LEANOS_SD_EXTRA = $extra
& powershell -NoProfile -File (Join-Path $root 'scripts\make-sd-image.ps1') -Out (Join-Path $work 'sd.img') | Select-Object -Last 1
Copy-Item (Join-Path $root 'out\qemu-raspi4b.dtb') (Join-Path $work 'qemu-raspi4b.dtb') -Force
$serial = Join-Path $work 'serial.txt'
Remove-Item $serial -Force -ErrorAction SilentlyContinue
$short = (New-Object -ComObject Scripting.FileSystemObject).GetFolder($work).ShortPath.Replace('\', '/')
$qemu = (Get-Command qemu-system-aarch64 -ErrorAction SilentlyContinue).Source
if (-not $qemu) { $qemu = 'C:\Program Files\qemu\qemu-system-aarch64.exe' }
$qargs = @('-M', 'raspi4b', '-kernel', "`"$short/leanos-qemu.img`"", '-dtb', "`"$short/qemu-raspi4b.dtb`"", '-serial', "file:$short/serial.txt", '-display', 'none', '-monitor', 'none', '-drive', "`"file=$short/sd.img,if=sd,format=raw`"")
$p = Start-Process $qemu -ArgumentList $qargs -PassThru -NoNewWindow
$t0 = Get-Date
while (((Get-Date) - $t0).TotalSeconds -lt $Seconds) {
    Start-Sleep -Seconds 3
    $s = Get-Content $serial -ErrorAction SilentlyContinue -Raw
    if ($s -and $s -match 'FIM-TESTE') { break }
}
if (-not $p.HasExited) { Stop-Process $p -Force; $p.WaitForExit(5000) | Out-Null }
$text = Get-Content $serial -ErrorAction SilentlyContinue -Raw
Write-Host $text
if ($Plano -and $Falha) { if ($text -match 'RESULTADO bloq_wfe1 AMBIENTE NAO PRONTO' -and $text -match 'FIM-TESTE') { Write-Host 'PASSOU: AMBIENTE NAO PRONTO nao gasta o pacote'; exit 0 }; Write-Host 'FALHOU'; exit 1 }
if ($Plano) { if ($text -match 'RESULTADO bloq_wfe1 OK' -and $text -match 'FIM-TESTE') { Write-Host 'PASSOU: bloq_wfe1 curto OK'; exit 0 }; Write-Host 'FALHOU: bloq_wfe1'; exit 1 }
if ($text -match 'AMBIENTE PRONTO' -and $text -match 'FIM-TESTE') { Write-Host 'PASSOU: o microbenchmark rodou no QEMU'; exit 0 }
Write-Host 'FALHOU: o microbenchmark nao completou'; exit 1
