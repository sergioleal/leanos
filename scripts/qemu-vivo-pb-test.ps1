# Teste (QEMU raspi4b, aparelho de audio FALSO do kernel rigk_fake) do `rig vivo pb fonte=teste`: o /pb do PluginBoard tem de tocar com o
# sinal de teste, SAIR SOZINHO em secs= e gravar o resultado.txt (custo com sinal, perdas, gaps). Usa os modelos/IRs locais de
# sdcard\files\pb (gitignored). Nao grava no cartao nem toca em out\sdroot: usa out\qemu-vivo\.
#   .\scripts\qemu-vivo-pb-test.ps1 [-Seconds 240] [-Secs 10]
param([int]$Seconds = 240, [int]$Secs = 10, [switch]$Trava, [switch]$Dsp, [switch]$Rep, [switch]$Malha, [switch]$Camp, [string]$MaisArgs = '', [string]$PbRig = '', [int]$Block = 64, [string]$Modo = 'pb', [string]$Teste = '', [string]$Cmd = '', [string]$Antes = '')
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root 'out\qemu-vivo'
New-Item -ItemType Directory -Force $work | Out-Null
$extra = Join-Path $work 'extra'
Remove-Item $extra -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $extra | Out-Null
$pb = Join-Path $root 'sdcard\files\pb'
if (-not (Test-Path (Join-Path $pb 'models\mesa.nbn'))) { Write-Host 'FALHOU: faltam os modelos locais em sdcard\files\pb (cada pessoa traz os seus)'; exit 1 }

& cargo build --release --manifest-path user/Cargo.toml --target-dir target/user 2>&1 | Select-Object -Last 1
& cargo build --release --manifest-path user/Cargo.toml --target-dir target/user-fp --target aarch64-unknown-none --features fp --bin rig 2>&1 | Select-Object -Last 1
Copy-Item 'target\user-fp\aarch64-unknown-none\release\rig' 'target\user\aarch64-unknown-none-softfloat\release\rig' -Force
& powershell -NoProfile -File (Join-Path $root 'scripts\build-plugins.ps1') | Out-Null
& cargo build --release --features board_qemu,rigk_fake --target-dir target/fake-qemu 2>&1 | Select-Object -Last 1
$objcopy = Join-Path ((& rustc --print sysroot).Trim()) 'lib\rustlib\x86_64-pc-windows-msvc\bin\llvm-objcopy.exe'
& $objcopy -O binary 'target\fake-qemu\aarch64-unknown-none-softfloat\release\leanos' (Join-Path $work 'leanos-qemu.img')

# o /pb vai em arquivos planos (o make-sd-image so poe arquivos na raiz); o init.sh monta a arvore
$rigSrc = if ($PbRig) { $PbRig } else { Join-Path $pb 'rig.txt' }
Copy-Item $rigSrc (Join-Path $extra 'pb_rig.txt')
Copy-Item (Join-Path $pb 'models\mesa.nbn') (Join-Path $extra 'pb_mesa.nbn')
Copy-Item (Join-Path $pb 'ir\cab.nbi') (Join-Path $extra 'pb_cab.nbi')
Copy-Item (Join-Path $pb 'ir\room.nbi') (Join-Path $extra 'pb_room.nbi')
$passaLines = ''
if ($Modo -eq 'passa') {
    Copy-Item (Join-Path $root 'sdcard/files/testes/rig/passa/rig.txt') (Join-Path $extra 'x_passa.txt')
    $passaLines = "mkdir /testes`nmkdir /testes/rig`nmkdir /testes/rig/passa`ncp /x_passa.txt /testes/rig/passa/rig.txt"
}
$travaArg = if ($Trava) { 'trava=teste' } else { '' }
# -Rep: o cenario B (rig_pb_rep, 3 rodadas "curto") com o teste.sh e o um.sh reais do pacote
Copy-Item (Join-Path $root 'sdcard\files\testes\rig_pb_rep\teste.sh') (Join-Path $extra 'x_rep_teste.sh')
Copy-Item (Join-Path $root 'sdcard\files\testes\rig_pb_rep\um.sh') (Join-Path $extra 'x_rep_um.sh')
Copy-Item (Join-Path $root 'sdcard/files/testes/rig_malha/teste.sh') (Join-Path $extra 'x_mal_teste.sh')
Copy-Item (Join-Path $root 'sdcard/files/testes/rig_malha/um.sh') (Join-Path $extra 'x_mal_um.sh')
# -Antes '<linhas>': comandos do sh antes do teste (p.ex. apagar de /bin o que o pacote nao leva)
# -Teste <nome>: roda sdcard\files\testes\<nome>\teste.sh com o argumento `curto` (todos os .sh e .txt da pasta vao para /testes/<nome>/)
$testeLines = ''
if ($Teste) {
    $testeLines = "mkdir /testes" + "`n" + "mkdir /testes/$Teste"
    foreach ($f in Get-ChildItem (Join-Path $root "sdcard\files\testes\$Teste") | Where-Object { $_.Extension -in @('.sh', '.txt') }) {
        Copy-Item $f.FullName (Join-Path $extra ("t_" + $f.Name))
        $testeLines += "`ncp /t_" + $f.Name + " /testes/$Teste/" + $f.Name
    }
    $testeLines += "`nmkdir /dados/testes/$Teste`nsource /testes/$Teste/teste.sh /dados/testes/$Teste curto`ncat /dados/testes/$Teste/resultado.txt"
}
$cmd = if ($Cmd) { $Cmd } elseif ($Teste) { $testeLines } elseif ($Camp) { "mkdir /testes`nmkdir /testes/rig_malha`ncp /x_mal_um.sh /testes/rig_malha/um.sh`nsource /x_mal_teste.sh /dados/testes/rig_pb curto`ncat /dados/testes/rig_pb/resultado.txt" } elseif ($Malha) { "rig vivo /dados/testes/rig_pb $Modo malha block=$Block secs=$Secs $MaisArgs" } elseif ($Rep) { "mkdir /testes`nmkdir /testes/rig_pb_rep`ncp /x_rep_um.sh /testes/rig_pb_rep/um.sh`nsource /x_rep_teste.sh /dados/testes/rig_pb curto`ncat /dados/testes/rig_pb/resultado.txt" } elseif ($Dsp) { 'rig dsp /dados/testes/rig_pb etapa=ganho secs=5 reps=1 nucleo=2' } else { "rig vivo /dados/testes/rig_pb pb fonte=teste secs=$Secs $travaArg" }
@"
$passaLines
mkdir /pb
mkdir /pb/models
mkdir /pb/ir
cp /pb_rig.txt /pb/rig.txt
cp /pb_rig.txt /pb/rig_e1.txt
cp /pb_mesa.nbn /pb/models/mesa.nbn
cp /pb_cab.nbi /pb/ir/cab.nbi
cp /pb_room.nbi /pb/ir/room.nbi
mkdir /dados
mkdir /dados/testes
mkdir /dados/testes/rig_pb
date
$Antes
$cmd
date
cat /dados/testes/rig_pb/resultado.txt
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
$qargs = @('-M', 'raspi4b', '-kernel', "`"$short/leanos-qemu.img`"", '-dtb', "`"$short/qemu-raspi4b.dtb`"",
           '-serial', "file:$short/serial.txt", '-display', 'none', '-monitor', 'none',
           '-drive', "`"file=$short/sd.img,if=sd,format=raw`"")
$p = Start-Process $qemu -ArgumentList $qargs -PassThru -NoNewWindow
$t0 = Get-Date
while (((Get-Date) - $t0).TotalSeconds -lt $Seconds) {
    Start-Sleep -Seconds 3
    $s = Get-Content $serial -ErrorAction SilentlyContinue -Raw
    if ($s -and $s -match 'FIM-TESTE') { break }
}
if (-not $p.HasExited) { Stop-Process $p -Force; $p.WaitForExit(5000) | Out-Null }
Start-Sleep -Seconds 1
$text = Get-Content $serial -ErrorAction SilentlyContinue -Raw
$i = [Math]::Max($text.LastIndexOf('RESULTADO rig'), $text.LastIndexOf('RESULTADO dsp'))
if ($i -ge 0) { Write-Host $text.Substring($i) } else { Write-Host ($text -split "`n" | Select-Object -Last 25) }
if ($Teste) {
    if ($text -match "RESULTADO $Teste" -and $text -match 'FIM-TESTE') { Write-Host "PASSOU: o $Teste rodou e gravou o resumo"; exit 0 }
    Write-Host "FALHOU: o $Teste nao gravou o resumo"; exit 1
}
if ($Camp) {
    if ($text -match 'RESULTADO rig_malha' -and $text -match 'FIM-TESTE') { Write-Host 'PASSOU: a campanha rodou e gravou o resumo'; exit 0 }
    Write-Host 'FALHOU: a campanha nao gravou o resumo'; exit 1
}
if ($Malha) {
    if (($text -match 'malha_tabela' -or $text -match 'varre_piso') -and $text -match 'FIM-TESTE') { Write-Host 'PASSOU: a malha mediu o clique pela cadeia'; exit 0 }
    Write-Host 'FALHOU: a malha nao gerou a tabela'; exit 1
}
if ($Rep) {
    if ($text -match 'RESULTADO rig_pb_rep' -and $text -match 'FIM-TESTE') { Write-Host 'PASSOU: o rig_pb_rep rodou as rodadas e gravou o resumo'; exit 0 }
    Write-Host 'FALHOU: o rig_pb_rep nao gravou o resumo'; exit 1
}
if ($Dsp) {
    if ($text -match 'RESULTADO dsp' -and $text -match 'perdidos 0' -and $text -match 'FIM-TESTE') { Write-Host 'PASSOU: o rig dsp mediu o clique (n>0, perdidos 0) e gravou o resultado'; exit 0 }
    Write-Host 'FALHOU: o rig dsp nao terminou ou o clique nao voltou'; exit 1
}
if ($Trava) {
    if ($text -match 'FALHA vivo_travou' -and $text -match 'FIM-TESTE') { Write-Host 'PASSOU: o vigia encerrou o laco preso e gravou a fase'; exit 0 }
    Write-Host 'FALHOU: o vigia nao agiu'; exit 1
}
if ($text -match 'RESULTADO rig OK' -and $text -match 'FIM-TESTE') { Write-Host 'PASSOU: o vivo com o /pb terminou sozinho e gravou o resultado'; exit 0 }
Write-Host 'FALHOU: o vivo nao terminou/gravou como esperado (veja a saida acima)'
exit 1
