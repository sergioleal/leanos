# Prova no QEMU (raspi4b) a sessao `acfg1 curto` (sdcard\files\testes\acfg1; AutoCfg bloco 1: cenarios A, B, D, F, G, 16 candidatas, mais os
# controles fixos; plano congelado em lab/docs/PLANO_AUTOCFG_BLOCO1.md). Roda o /testes.sh de verdade 4 vezes no mesmo boot do QEMU (boots
# A, B, C e a 4a, que nao faz nada) e confere o ENCANAMENTO: rig sim das cadeias (lbpk e lbpk2 com threads 2) a 96 e 192 kHz, `autoconf
# bloco1= simula=1` por boot (16 candidatas, escolhas, metricas), controles simula=1, tamanho dos args do rig (<= 255 B), ordem AutoCfg x
# controles por boot (A e C: AutoCfg primeiro; B: controles primeiro), hashes dos lbpk iguais aos do #0247 (git), limite do plano >= 4x.
# Sem audio no QEMU: os numeros NAO representam o Pi 500 e nada do QEMU decide. Modelo e IRs vem de models\ (fora do git).
#   .\scripts\qemu-acfg1-test.ps1 [-Seconds 3000]
param([int]$Seconds = 3000)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$Fase = 'acfg1'
$work = Join-Path $root "out\qemu-$Fase"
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
foreach ($f in @('models\nam\mesa.nbn', 'models\ir\lb31.nbi')) {
    if (-not (Test-Path (Join-Path $root $f))) { throw "falta o arquivo local $f neste worktree (models\, fora do git)" }
}
$bad = 0
# hashes dos lbpk (e lbpk2) iguais aos do #0247 (pacote mt48x96, commit 7ebd21a: lbpk nao mudou desde d2584d5)
& git diff --quiet 7ebd21a -- sdcard/files/testes/lbpk
if ($LASTEXITCODE -eq 0) { Write-Host '  OK     sdcard\files\testes\lbpk identico ao do commit 7ebd21a (#0247)' } else { Write-Host '  FALHA  lbpk difere do #0247'; $bad++ }
# lbpk2 = lbpk + `threads 2` (so essa linha e o comentario diferem)
foreach ($p in 'fp2x1', 'fp4x1') {
    $a = @(Get-Content (Join-Path $files "testes\lbpk\$p\rig.txt") | Where-Object { $_ -notmatch '^\s*#' -and $_.Trim() -ne '' })
    $b = @(Get-Content (Join-Path $files "testes\lbpk2\$p\rig.txt") | Where-Object { $_ -notmatch '^\s*#' -and $_.Trim() -ne '' })
    $d = @(Compare-Object $a $b)
    if ($d.Count -eq 1 -and $d[0].InputObject.Trim() -eq 'threads 2') { Write-Host "  OK     lbpk2\$p = lbpk\$p + 'threads 2'" } else { Write-Host "  FALHA  lbpk2\$p difere de mais que 'threads 2'"; $bad++ }
}
$apps = @(Get-Content (Join-Path $files 'testes\acfg1\apps.txt') | Where-Object { $_ -notmatch '^\s*#' -and $_.Trim() -ne '' } | ForEach-Object { $_.Trim() })
if (($apps -join ',') -ne 'rig,autoconf,klog') { throw "apps.txt inesperado: $($apps -join ',')" }
$planoTxt = Get-Content (Join-Path $root 'sdcard\planos\acfg1.txt')
$plano = @($planoTxt | Where-Object { $_ -notmatch '^\s*#' -and $_.Trim() -ne '' -and $_ -notmatch '^[a-z0-9_]+$' })
Write-Host "plano acfg1.txt (linhas de plano/semente): $($plano -join ' | ')"
$lim = [int]([regex]::Match(($plano -join ' '), 'acfg1 limite=(\d+)').Groups[1].Value)
$esperado_s = 2760   # estimativa por conta (~46 min/boot, docs do Lab): nao medida
if ($lim -ge 4 * $esperado_s) { Write-Host "  OK     limite do plano $lim s >= 4x a estimativa ($esperado_s s)" } else { Write-Host "  FALHA  limite $lim s < 4x $esperado_s s"; $bad++ }
foreach ($p in 'fn', 'fl1', 'fp2x1', 'fp4x1') { Copy-Item (Join-Path $files "testes\lbpk\$p\rig.txt") (Join-Path $extra "x_$p.txt") }
foreach ($p in 'fp2x1', 'fp4x1') { Copy-Item (Join-Path $files "testes\lbpk2\$p\rig.txt") (Join-Path $extra "y_$p.txt") }
foreach ($f in 'teste', 'taxa', 'cel', 'ac') {
    $t = [IO.File]::ReadAllText((Join-Path $files "testes\$Fase\$f.sh"))
    [IO.File]::WriteAllText((Join-Path $extra "x_a$f.sh"), ($t -replace "`r", ''))
}
[IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), "$Fase curto limite=$lim`n")
$cps = (@('fn', 'fl1', 'fp2x1', 'fp4x1') | ForEach-Object { "mkdir /testes/lbpk/$_`ncp /x_$_.txt /testes/lbpk/$_/rig.txt" }) -join "`n"
$cps += "`nmkdir /testes/lbpk2`n" + ((@('fp2x1', 'fp4x1') | ForEach-Object { "mkdir /testes/lbpk2/$_`ncp /y_$_.txt /testes/lbpk2/$_/rig.txt" }) -join "`n")
$cats = (@('A', 'B', 'C') | ForEach-Object { "echo ==AC$_==`ncat /dados/testes/ax/boot_$_/ac/resumo.txt`ncat /dados/testes/ax/boot_$_/ac/autocfg_metricas.txt`necho ==CSV$_==`ncat /dados/testes/ax/boot_$_/ac/bloco1.csv`necho ==PROG$_==`ncat /dados/testes/ax/boot_$_/ac/progresso.txt`necho ==K$_==`ncat /dados/testes/ax/boot_$_/k192p1a/resumo.txt`ncat /dados/testes/ax/boot_$_/k192p1b/resumo.txt`ncat /dados/testes/ax/boot_$_/k96p2b/resumo.txt" }) -join "`n"
$sims = (@('fn', 'fl1', 'fp2x1', 'fp4x1') | ForEach-Object { foreach ($h in '96', '192') { "cat /dados/testes/ax/boot_A/sim${h}_$_/resultado.txt" } }) + (@('fp2x1', 'fp4x1') | ForEach-Object { foreach ($h in '96', '192') { "cat /dados/testes/ax/boot_A/sim${h}t2_$_/resultado.txt" } })
$init = @'
mkdir /testes
mkdir /testes/lbpk
@@CPS@@
mkdir /testes/acfg1
cp /x_ateste.sh /testes/acfg1/teste.sh
cp /x_ataxa.sh /testes/acfg1/taxa.sh
cp /x_acel.sh /testes/acfg1/cel.sh
cp /x_aac.sh /testes/acfg1/ac.sh
cp /x_testes.sh /testes.sh
cp /x_um.sh /testes/um.sh
cp /x_resumo.sh /testes/resumo.sh
cp /x_lista.txt /testes/lista.txt
write /pacote.txt pacote #TESTE
drain
echo ==TELA-INI==
source /testes.sh
echo ==BOOT-B==
source /testes.sh
echo ==BOOT-C==
source /testes.sh
echo ==BOOT-X==
source /testes.sh
echo ==TELA-FIM==
echo ==INICIO-RESULTADO==
cat /dados/testes/acfg1/resultado.txt
cat /dados/testes/acfg1.ant/resultado.txt
ls /dados/testes/ax
ls /dados/testes/ax/boot_A
ls /dados/testes/ax/boot_B/ac
echo ==DADOS==
@@CATS@@
echo ==SIMS==
@@SIMS@@
echo ==FIM-RESULTADO==
'@
$init = $init.Replace('@@CPS@@', $cps).Replace('@@CATS@@', $cats).Replace('@@SIMS@@', ($sims -join "`n"))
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
$dur = [int]((Get-Date) - $t0).TotalSeconds
if (-not $p.HasExited) { Stop-Process $p -Force; $p.WaitForExit(5000) | Out-Null }
Start-Sleep -Seconds 1
$text = Get-Content $serial -ErrorAction SilentlyContinue -Raw
$m = [regex]::Match($text, '(?s)==INICIO-RESULTADO==\r?\n(.*?)==FIM-RESULTADO==')
if (-not $m.Success) { Write-Host "FALHOU: o /testes.sh nao chegou ao ==FIM-RESULTADO== em $dur s (veja out\qemu-$Fase\serial.txt)"; exit 1 }
$res = $m.Groups[1].Value
Set-Content (Join-Path $work 'resultado.txt') $res
Write-Host $res
Write-Host "tempo do QEMU: $dur s"
function Chk($pat, $nome) {
    if ($script:res -notmatch $pat) { Write-Host "  FALTA  $nome"; $script:bad++ } else { Write-Host "  OK     $nome" }
}
Chk 'a acfg1 ja rodou os 3 boots' '4a rodada nao faz nada (fim_C.txt)'
Chk 'fim_A\.txt' 'fim_A.txt gravado'
Chk 'fim_C\.txt' 'fim_C.txt gravado (3 boots)'
foreach ($h in '96', '192') {
    foreach ($p in 'fn', 'fl1', 'fp2x1', 'fp4x1') { Chk "(?m)^INFO $p" "rig sim $p a $h kHz carregou" }
    foreach ($p in 'fp2x1', 'fp4x1') { Chk "(?m)^INFO threads $p" "rig sim $p (lbpk2, threads 2) a $h kHz: linha INFO threads (V1)" }
}
foreach ($b in 'A', 'B', 'C') {
    Chk "==AC$b==" "boot ${b}: AutoCfg gravou resumo/metricas"
}
$nres = ([regex]::Matches($res, '(?m)^bloco1 AutoCfg: 5 cenarios, 5 validados, 0 nao decididos')).Count
if ($nres -ge 3) { Write-Host "  OK     bloco1 AutoCfg: 5 cenarios e 5 validados em cada um dos 3 boots (modelo simulado)" } else { Write-Host "  FALHA  resumo do bloco1 em $nres de 3 boots"; $bad++ }
$ncand = ([regex]::Matches($res, '(?m)^# AutoCfg bloco 1 .*16 candidatas')).Count
if ($ncand -ge 3) { Write-Host '  OK     16 candidatas por boot' } else { Write-Host "  FALHA  16 candidatas so em $ncand boots"; $bad++ }
foreach ($m in 'tempo_total_s', 'calibracao_s', 'busca_s', 'selecao_s', 'validacao_s', 'candidatas 16', 'repeticoes_de_validacao') { Chk "(?m)^$m" "metricas: $m" }
# tamanho dos args do rig (simula calcula o comando real): maximo <= 255 B
$tam = @([regex]::Matches($res, 'args do rig (\d+) bytes') | ForEach-Object { [int]$_.Groups[1].Value })
if ($tam.Count -gt 0) { $mx = ($tam | Measure-Object -Maximum).Maximum; if ($mx -le 255) { Write-Host "  OK     args do rig: $($tam.Count) comandos simulados, maior $mx bytes (<= 255)" } else { Write-Host "  FALHA  args do rig com $mx bytes (> 255)"; $bad++ } } else { Write-Host '  FALHA  nenhum "args do rig N bytes" lido'; $bad++ }
if ($res -match 'ERRO: argumentos do rig') { Write-Host '  FALHA  ERRO de argumentos do rig'; $bad++ }
# candidatas distintas do CSV: A 3, B 2, D 2, F 5, G 4 (fase busca) no boot A
foreach ($c in 'A,busca', 'B,busca', 'D,busca', 'F,busca', 'G,busca') { $n = ([regex]::Matches($res, "(?m)^$($c.Split(',')[0]),busca,")).Count; $esp = @{A=3;B=2;D=2;F=5;G=4}[$c.Split(',')[0]]; if ($n -ge 3 * $esp) { Write-Host "  OK     busca do cenario $($c.Split(',')[0]): $esp candidatas por boot" } else { Write-Host "  FALHA  busca do cenario $($c.Split(',')[0]): $n linhas (esperado $(3 * $esp))"; $bad++ } }
# nenhuma candidata de S2 fora de A, de 192 kHz fora de F/G, de threads 2 fora de F/G (poda)
if ($res -match '(?m)^[BDFG],busca,[^,]*,[0-9]+,S2,') { Write-Host '  FALHA  S2 fora de A'; $bad++ } else { Write-Host '  OK     S2 so em A' }
if ($res -match '(?m)^[ABD],busca,[^,]*,192000,') { Write-Host '  FALHA  192 kHz em A, B ou D'; $bad++ } else { Write-Host '  OK     192 kHz so em F e G' }
if ($res -match '(?m)^[ABD],busca,[^,]*,[0-9]+,S[12],2,') { Write-Host '  FALHA  threads 2 em A, B ou D'; $bad++ } else { Write-Host '  OK     threads 2 so em F e G' }
if ($res -match 'FALHA sim[0-9]+') { Write-Host '  FALHA  algum rig sim nao carregou'; $bad++ } else { Write-Host '  OK     sem FALHA sim' }
$t = [regex]::Match($text, '(?s)==TELA-INI==\r?\n(.*?)==TELA-FIM==')
$linhas = @($t.Groups[1].Value -split "\r?\n" | ForEach-Object { $_.TrimEnd() } | Where-Object { $_ -ne '' })
Write-Host '--- tela do runner ---'; $linhas | ForEach-Object { Write-Host "  | $_" }
# ordem AutoCfg x controles por boot, da tela (A e C: AutoCfg primeiro; B: controles primeiro)
$partes = [regex]::Split($t.Groups[1].Value, '==BOOT-[BCX]==')
$esp = @{0 = 'A'; 1 = 'B'; 2 = 'C'}
for ($i = 0; $i -lt 3; $i++) {
    $iac = $partes[$i].IndexOf('AutoCfg bloco 1')
    $ic = $partes[$i].IndexOf('192 kHz: rig taxa')
    $primeiro = if ($iac -ge 0 -and $ic -ge 0) { if ($iac -lt $ic) { 'AutoCfg' } else { 'controles' } } else { '?' }
    $deve = if ($i -eq 1) { 'controles' } else { 'AutoCfg' }
    if ($primeiro -eq $deve) { Write-Host "  OK     boot $($esp[$i]): $primeiro primeiro" } else { Write-Host "  FALHA  boot $($esp[$i]): $primeiro primeiro (esperado $deve)"; $bad++ }
}
# ordem sorteada dos cenarios por boot (semente 1101/2202/3303): lida do progresso
foreach ($b in 'A', 'B', 'C') { $m = [regex]::Match($res, "(?s)==PROG$b==(.*?)==K$b=="); $ord = @([regex]::Matches($m.Groups[1].Value, 'bloco1 \d+/\d+: ([ABDFG]) ') | ForEach-Object { $_.Groups[1].Value } | Where-Object { $_ } ); $uni = @(); foreach ($x in $ord) { if ($uni -notcontains $x) { $uni += $x } }; Write-Host "  ordem dos cenarios no boot ${b}: $($uni -join ' > ') (calibracao conta como A)" }
if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }
Write-Host "acfg1 no QEMU: encanamento ok (3 boots; AutoCfg bloco1 com 16 candidatas em modelo simulado; controles; args do rig <= 255 B; hashes lbpk = #0247) em $dur s (os numeros do QEMU nao valem para o Pi)."
