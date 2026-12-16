# Prova no QEMU (raspi4b) do plano de bloqueios (docs/PLANO_MEDIDA_BLOQUEIO.md): (1) o /testes.sh de verdade com as 7 sessoes bloq_g0..g6 em modo `curto`

# (encanamento: pasta propria por rodada, ordem ab/ba, r.sh, G3 com modelo/IR de mentira); (2) `rig memlaco ... ctrl=off|thread|laco` (a mecanica do

# controle e a amostra de nucleo por segundo; o `rig vivo` real nao roda no QEMU: sem aparelho de audio ele para antes); (3) `rig atomicos` (K2).

# Os NUMEROS do QEMU nao representam o Pi 500. Nao grava no cartao.   .\scripts\qemu-bloqueio-test.ps1 [-Seconds 1500] [-SemBuild]

param([int]$Seconds = 1800, [switch]$SemBuild, [switch]$Exp, [string]$So = '', [switch]$Falha)

$ErrorActionPreference = 'Continue'

$root = Split-Path -Parent $PSScriptRoot

Set-Location $root

$work = Join-Path $root ('out\qemu-bloqueio' + $(if ($Exp) { '-exp' } else { '' }))

New-Item -ItemType Directory -Force $work | Out-Null

$extra = Join-Path $work 'extra'

Remove-Item $extra -Recurse -Force -ErrorAction SilentlyContinue

New-Item -ItemType Directory -Force $extra | Out-Null



if (-not $SemBuild) {

    if ($Exp) { & powershell -NoProfile -File (Join-Path $root 'scripts\build.ps1') -Board qemu -Features exp_ablacao | Select-Object -Last 2 }

    else { & powershell -NoProfile -File (Join-Path $root 'scripts\build.ps1') -Board qemu | Select-Object -Last 2 }

    & cargo build --release --manifest-path user/Cargo.toml --target-dir target/user-fp --target aarch64-unknown-none --features fp --bin rig 2>&1 | Select-Object -Last 1

    Copy-Item 'target\user-fp\aarch64-unknown-none\release\rig' 'target\user\aarch64-unknown-none-softfloat\release\rig' -Force

}

Copy-Item (Join-Path $root 'out\leanos-qemu.img') (Join-Path $work 'leanos-qemu.img') -Force



$files = Join-Path $root 'sdcard\files'

Copy-Item (Join-Path $files 'testes.sh') (Join-Path $extra 'x_testes.sh')

Copy-Item (Join-Path $files 'testes\um.sh') (Join-Path $extra 'x_um.sh')

Copy-Item (Join-Path $files 'testes\resumo.sh') (Join-Path $extra 'x_resumo.sh')

Copy-Item (Join-Path $files 'testes\bloqueio\r.sh') (Join-Path $extra 'x_r.sh')

$cp = @(); $mk = @()

$grupos = @('g0','g1','g2','g3','g4','g5','g6','g7','gh1','gh2','gh2b','gh3','gh3b','gh4','gh4b','gh5','gh5b','gh6','gh7','gh8','gh9','gh10','gh11','gh12','gh13','gh14','gh15','ga1','ga5','gb0','gb1','gb2','gb3')

foreach ($g in $grupos) {

    Copy-Item (Join-Path $files "testes\bloq_$g\teste.sh") (Join-Path $extra "x_$g.sh")

    $mk += "mkdir /testes/bloq_$g"

    $cp += "cp /x_$g.sh /testes/bloq_$g/teste.sh"

}

foreach ($k in 'v0','n1','n2','n2t','n4','n4t') {

    Copy-Item (Join-Path $files "testes\bloqueio\pk\$k\rig.txt") (Join-Path $extra "x_pk_$k.txt")

    $mk += "mkdir /testes/bloqueio/pk/$k"

    $cp += "cp /x_pk_$k.txt /testes/bloqueio/pk/$k/rig.txt"

}

$lista = "bloq_g4 ab curto limite=600`nbloq_g0 ab curto limite=600`nbloq_g5 ab curto limite=600`nbloq_g1 ab curto limite=900`nbloq_g2 ba curto limite=900`nbloq_g3 ba curto limite=900`nbloq_g7 ba curto limite=900`nbloq_gh1 ab curto limite=1500`nbloq_gh2 ab curto limite=1500`nbloq_gh2b ba curto limite=1500`nbloq_gh3 ab curto limite=1500`nbloq_gh3b ba curto limite=1500`nbloq_gh4 ab curto limite=1500`nbloq_gh4b ba curto limite=1500`nbloq_gh5 ab curto limite=1500`nbloq_gh5b ba curto limite=1500`nbloq_gh6 ab curto limite=1500`nbloq_gh7 ab curto limite=1500`nbloq_gh8 ab curto limite=1500`nbloq_gh9 ab curto limite=3000`nbloq_gh10 ab curto limite=3500`nbloq_gh11 ab curto limite=1500`nbloq_gh12 ab curto limite=1500`nbloq_gh13 ab curto limite=1500`nbloq_gh14 ab curto limite=1500`nbloq_gh15 ab curto limite=2500`nbloq_g6 ba curto limite=1200`nbloq_ga1 ab curto limite=900`nbloq_ga5 ab curto limite=900`nbloq_gb0 ab curto limite=900`nbloq_gb1 ab curto limite=900`nbloq_gb2 ba curto limite=900`nbloq_gb3 ab curto limite=900`n"

if ($Falha) { $lista = (($lista -split "`n") | ForEach-Object { if ($_ -match 'gh12|gh13|gh14|gh15') { $_ -replace ' limite=', ' ambfalha limite=' } else { $_ } }) -join "`n" }
if ($So) { $lista = (($lista -split "`n") | Where-Object { $_ -match $So }) -join "`n" }
[IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), $lista)

$init = @"

mkdir /testes

mkdir /testes/bloqueio

mkdir /testes/bloqueio/pk

$($mk -join "`n")

mkdir /rig

mkdir /rig/models

mkdir /rig/ir

write /rig/models/mesa.nbn modelo de mentira para o QEMU

write /rig/ir/cab.nbi ir de mentira para o QEMU

cp /x_testes.sh /testes.sh

cp /x_um.sh /testes/um.sh

cp /x_resumo.sh /testes/resumo.sh

cp /x_r.sh /testes/bloqueio/r.sh

cp /x_lista.txt /testes/lista.txt

$($cp -join "`n")

write /pacote.txt pacote #TESTE commit abc1234

drain

echo ==MEMLACO==

rig memlaco /testes/bloqueio/pk/v0 seg=4 block=64 ctrl=off

rig memlaco /testes/bloqueio/pk/v0 seg=4 block=64 ctrl=thread

rig memlaco /testes/bloqueio/pk/v0 seg=4 block=64 ctrl=laco

echo ==INSTR2==

rig memlaco /testes/bloqueio/pk/v0 seg=6 block=6 ctrl=thread instr=2

echo ==INSTR0==

rig memlaco /testes/bloqueio/pk/v0 seg=6 block=6 ctrl=thread instr=0

echo ==FIM-INSTR==

echo ==GUARDA==
rig guarda n=10
echo ==FIM-GUARDA==
echo ==KEXP==

rig kexp 3

rig kexp 0

echo ==FIM-KEXP==

echo ==ATOMICOS==

rig atomicos seg=2

echo ==FIM-MEMLACO==

echo ==TELA-INI==

date

source /testes.sh

date

echo ==TELA-FIM==

echo ==INICIO-RESULTADO==

cat /dados/testes/resumo.txt

echo ==AMBIENTE==

cat /dados/testes/bloq_gh12/AMBIENTE.txt

cat /dados/testes/bloq_gh13/AMBIENTE.txt

cat /dados/testes/bloq_gh14/AMBIENTE.txt

cat /dados/testes/bloq_gh15/AMBIENTE.txt

cat /dados/testes/bloq_gh15/resultado.txt

cat /dados/testes/bloq_gh12/resultado.txt

echo ==PASTAS==

ls /dados/testes/bloq_g0

ls /dados/testes/bloq_g1

ls /dados/testes/bloq_g6

cat /dados/testes/bloq_g0/resultado.txt

echo ==FALHAS==

cat /dados/testes/bloq_g4/resultado.txt

grep FALHA /dados/testes/bloq_g6/resultado.txt

echo ==FIM-RESULTADO==

"@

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

if (-not $m.Success) { Write-Host 'FALHOU: o /testes.sh nao chegou ao ==FIM-RESULTADO== (veja out\qemu-bloqueio\serial.txt)'; exit 1 }

Set-Content (Join-Path $work 'resultado.txt') $m.Groups[1].Value

$ml = [regex]::Match($text, '(?s)==MEMLACO==\r?\n(.*?)==FIM-MEMLACO==').Groups[1].Value

Set-Content (Join-Path $work 'memlaco.txt') $ml

Write-Host '--- memlaco/atomicos ---'; ($ml -split "\r?\n") | Where-Object { $_ -match '^(MEM (ctrl|nucleo_por_s|laco:|vivo_)|\S+ INFO atomicos|RESULTADO atomicos)' } | ForEach-Object { Write-Host "  | $_" }

Write-Host '--- resumo/pastas ---'; Write-Host $m.Groups[1].Value

$res = $m.Groups[1].Value

$bad = 0

foreach ($c in 'off','thread','laco') { if ($ml -notmatch "MEM ctrl: .*ctrl=$c") { Write-Host "  FALTA  MEM ctrl ctrl=$c"; $bad++ } }

if ($ml -notmatch 'MEM nucleo_por_s: 0s:\d') { Write-Host '  FALTA  nucleo por segundo (MEM nucleo_por_s)'; $bad++ }

if ($ml -notmatch 'laco_voltas|MEM laco: \d+ voltas') { Write-Host '  FALTA  MEM laco'; $bad++ }

if ($ml -notmatch 'INFO atomicos_sozinha' -or $ml -notmatch 'INFO atomicos_disputada') { Write-Host '  FALTA  atomicos sozinha/disputada'; $bad++ }

foreach ($k in 'vivo_instr','vivo_efetivo_decorrido','vivo_picos') { if ($ml -notmatch "MEM ${k}: .*") { Write-Host "  FALTA  MEM $k (instr=2)"; $bad++ } }

if ($ml -notmatch 'nivel 0 \(minima') { Write-Host '  FALTA  instr=0 (nivel 0 minima)'; $bad++ }

if ($ml -notmatch 'nivel 2 \(completa') { Write-Host '  FALTA  instr=2 (nivel 2 completa)'; $bad++ }

$gd = [regex]::Match($ml, '(?s)==GUARDA==(.*?)==FIM-GUARDA==').Groups[1].Value
Write-Host '--- guarda do nucleo 2 ---'; ($gd -split "\r?\n") | Where-Object { $_.Trim() } | ForEach-Object { Write-Host "  | $_" }
# No QEMU os ticks dos nucleos 2 e 3 sao sincronos e o 3 ganha sempre a trava: a guarda nao converge (no Pi a chance foi ~43% por tentativa, #0276).
# Aqui so se prova o MECANISMO: as 10 voltas terminam, cada uma com 1 a 40 tentativas, sem travar o processo.
if ($gd -notmatch 'RESULTADO guarda \d+ de 10 no nucleo 2; media de') { Write-Host '  FALTA  a guarda nao terminou as 10 voltas'; $bad++ }
else { Write-Host '  (QEMU: a guarda nao converge por causa dos ticks sincronos; so o mecanismo e provado aqui. A convergencia depende do Pi: gh1.)' }
$kx = [regex]::Match($ml, '(?s)==KEXP==(.*?)==FIM-KEXP==').Groups[1].Value

Write-Host '--- kexp ---'; ($kx -split "\r?\n") | Where-Object { $_.Trim() } | ForEach-Object { Write-Host "  | $_" }

if ($Exp) {

    if ($kx -notmatch 'KEXP mascara=3: .*q_probe_off 1 pcm_spsc 1 selftest 0 erros') { Write-Host '  FALTA  kernel experimental: mascara 3 ligada e selftest da fila SPSC com 0 erros'; $bad++ }

    if ($kx -notmatch 'KEXP desligado: .*q_probe_off 0 pcm_spsc 0') { Write-Host '  FALTA  kexp 0 nao desligou'; $bad++ }

} else {

    if ($kx -notmatch 'mascara=3: kernel SEM exp_ablacao') { Write-Host '  FALTA  kernel PADRAO tem que dizer SEM exp_ablacao'; $bad++ }

}

if ($ml -notmatch 'RESULTADO atomicos OK') { Write-Host '  FALTA  RESULTADO atomicos OK'; $bad++ }

foreach ($g in $grupos) {

    if ($text -notmatch "RESULTADO bloq_$g ") { Write-Host "  FALTA  RESULTADO bloq_g$g"; $bad++ }

}

# pasta propria por rodada: g0 tem b6-r1..r3 e b64-r1..r3; g1 e g6 tambem tem pastas por rodada

foreach ($d in 'b6-r1','b6-r2','b6-r3','b64-r1','b64-r2','b64-r3') { if ($res -notmatch [regex]::Escape($d)) { Write-Host "  FALTA  pasta g0 $d"; $bad++ } }

$ord = @([regex]::Matches($text, '(?m)^\S+ (b6-r1|b64-r1|b6-r2|b64-r2) \|') | ForEach-Object { $_.Groups[1].Value })

if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }

Write-Host 'bloqueio no QEMU: encanamento ok (7 sessoes, pasta por rodada, ctrl=off/thread/laco, nucleo por segundo e atomicos; sem aparelho de audio o rig vivo real nao roda aqui).'

