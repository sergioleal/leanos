# Prova no QEMU (aparelho de audio FALSO, kernel rigk_fake) do travamento do rig no nucleo 3 (#0276, docs/PLANO_MEDIDA_BLOQUEIO.md) e da correcao do
# escalonador (leaving[core]). Roda N rodadas curtas de `rig vivo` (v0 passa-direto) SEM guarda (nucleo=livre) e diz em que nucleo o laco caiu e se travou.
# No QEMU os ticks dos nucleos 2 e 3 sao sincronos e o 3 ganha sempre: o rig cai no nucleo 3 em toda rodada, entao a falha e reproduzivel.
#   .\scripts\qemu-nucleo3-test.ps1 [-Rodadas 6] [-Secs 4] [-Esperado travar|passar] [-SemBuild]
param([int]$Rodadas = 6, [int]$Secs = 4, [ValidateSet('travar', 'passar')][string]$Esperado = 'passar', [switch]$SemBuild, [int]$Seconds = 420, [string]$Mais = 'nucleo=livre', [switch]$Exclusivo, [switch]$Ping)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root 'out\qemu-nucleo3'
New-Item -ItemType Directory -Force $work | Out-Null
$extra = Join-Path $work 'extra'
Remove-Item $extra -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $extra | Out-Null
if (-not $SemBuild) {
    & cargo build --release --manifest-path user/Cargo.toml --target-dir target/user 2>&1 | Select-Object -Last 1
    & cargo build --release --manifest-path user/Cargo.toml --target-dir target/user-fp --target aarch64-unknown-none --features fp --bin rig 2>&1 | Select-Object -Last 1
    Copy-Item 'target\user-fp\aarch64-unknown-none\release\rig' 'target\user\aarch64-unknown-none-softfloat\release\rig' -Force
    & cargo build --release --features board_qemu,rigk_fake --target-dir target/fake-qemu 2>&1 | Select-Object -Last 1
}
$objcopy = Join-Path ((& rustc --print sysroot).Trim()) 'lib\rustlib\x86_64-pc-windows-msvc\bin\llvm-objcopy.exe'
& $objcopy -O binary 'target\fake-qemu\aarch64-unknown-none-softfloat\release\leanos' (Join-Path $work 'leanos-qemu.img')
Copy-Item (Join-Path $root 'sdcard\files\testes\bloqueio\pk\v0\rig.txt') (Join-Path $extra 'x_v0.txt')
$lista = (1..$Rodadas) -join ' '
$PINGCMD = if ($Ping) { "rig ping /dados/testes/n3/ping pings=500 ; grep 'ping_\|^RESULTADO rig' /dados/testes/n3/ping/resultado.txt" } else { 'echo sem-ping' }
@"
mkdir /testes
mkdir /testes/bloqueio
mkdir /testes/bloqueio/pk
mkdir /testes/bloqueio/pk/v0
cp /x_v0.txt /testes/bloqueio/pk/v0/rig.txt
mkdir /dados
mkdir /dados/testes
mkdir /dados/testes/n3
for x in $lista do mkdir /dados/testes/n3/r`$x ; rig vivo /dados/testes/n3/r`$x pacote=/testes/bloqueio/pk/v0 assentar=off block=6 secs=$Secs ctrl=thread instr=1 $Mais ; echo ==RODADA-`$x ; grep 'vivo_travou\|vivo_nucleo_por_s\|vivo_partida\|vivo_eventos\|vivo_init_instantes\|vivo_marcos_kernel\|vivo_sequencia\|vivo_prontidao\|vivo_evolucao\|vivo_fila_abs\|vivo_sincronia\|vivo_espera\|vivo_config\|FALHA vivo_sincronia\|^RESULTADO rig' /dados/testes/n3/r`$x/resultado.txt
$PINGCMD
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
if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force; $p.WaitForExit(5000) | Out-Null }
Start-Sleep -Seconds 1
$text = Get-Content $serial -ErrorAction SilentlyContinue -Raw
$ls = $text -split "`r?`n"
$ok = 0; $trav = 0; $n3 = 0; $n2 = 0
foreach ($l in $ls) {
    if ($l -match 'vivo_nucleo_por_s.*depois (\d), no fim') { if ($Matches[1] -eq '3') { $n3++ } elseif ($Matches[1] -eq '2') { $n2++ } }
    if ($l -match 'vivo_travou') { $trav++ }
    if ($l -match '^RESULTADO rig (OK|PARCIAL)') { $ok++ }  # no QEMU o rig fica PARCIAL por outros motivos (sem aparelho real); o que importa aqui e terminar
}
$ls | Where-Object { $_ -match '==RODADA|vivo_travou|vivo_nucleo_por_s|vivo_partida|vivo_eventos|vivo_init_instantes|vivo_marcos_kernel|vivo_sequencia|vivo_prontidao|vivo_evolucao|vivo_fila_abs|vivo_sincronia|vivo_espera|vivo_config|ping_|^RESULTADO rig|FIM-TESTE' } | ForEach-Object { Write-Host ('  | ' + $_.Substring(0, [Math]::Min(2600, $_.Length))) }
# -Exclusivo (G1, docs/PLANO_ISOLAMENTO_E_RECUPERACAO.md): o laco do rig fica no nucleo 2 a rodada TODA e as threads comuns (ctrl) nunca sao vistas nos nucleos 2 e 3
$fora2 = 0; $comum23 = 0; $linhasNuc = 0; $linhasCtrl = 0
foreach ($l in $ls) {
    if ($l -match 'vivo_nucleo_por_s.*por segundo de laco: (.*)$') { $linhasNuc++; if ($Matches[1] -match '\ds:[013]') { $fora2++ } }
    if ($l -match 'vivo_ctrl:.*nucleos vistos 0b([01]+)') { $linhasCtrl++; $m = $Matches[1].PadLeft(4, '0'); if ($m[1] -eq '1' -or $m[0] -eq '1') { $comum23++ } }
}
Write-Host "exclusivo: rodadas com o laco fora do nucleo 2 em algum segundo = $fora2 de $linhasNuc; thread de controle (comum) vista nos nucleos 2/3 = $comum23 de $linhasCtrl"
if ($Exclusivo -and ($fora2 -gt 0 -or $comum23 -gt 0 -or $linhasNuc -lt $Rodadas)) { Write-Host 'FALHOU: isolamento (G1) violado'; exit 1 }
Write-Host "nucleo3: rodadas com o laco no nucleo 3 = $n3, no nucleo 2 = $n2; travadas = $trav; terminaram (OK ou PARCIAL) = $ok de $Rodadas"
if ($text -notmatch 'FIM-TESTE') { Write-Host 'FALHOU: o teste nao terminou'; exit 1 }
if ($Esperado -eq 'travar') { if ($trav -gt 0) { Write-Host 'CONFIRMADO: o kernel sem correcao trava o rig no nucleo 3 (reproduzido no QEMU)'; exit 0 } Write-Host 'NAO reproduziu o travamento'; exit 1 }
if ($trav -eq 0 -and $ok -eq $Rodadas) { Write-Host 'PASSOU: nenhuma rodada travou'; exit 0 }
Write-Host 'FALHOU: ha rodadas travadas ou nao OK'; exit 1
