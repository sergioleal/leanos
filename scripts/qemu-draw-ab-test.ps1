# OBSOLETO (2026-12-14): o rig nao tem mais draw/tela, save_presets nem grava_s (decisao do usuario); `tela=` e `grava_s=` sao aceitos e IGNORADOS. Dado da colheita #0268: docs/MEMORIA_RIG.md secoes 9 e 10.
# Prova no QEMU (raspi4b) a sessao de teste `draw_ab` (sdcard\files\testes\draw_ab): roda o /testes.sh de verdade com o plano `draw_ab 6 ab curto`
# (e `draw_ab 64 ba curto`) e confere o ENCANAMENTO: a sessao roda de ponta a ponta, a ordem das condicoes alterna por repeticao e o resultado
# tem o formato certo. O QEMU nao tem aparelho de audio: o `rig vivo` so informa isso; os numeros vem do A/B simulado `rig memmidi ab`
# (o mesmo laco on_tick com demo) e NAO representam o Pi 500. Nao grava no cartao.   .\scripts\qemu-draw-ab-test.ps1 [-Seconds 900] [-SemBuild]
param([int]$Seconds = 900, [switch]$SemBuild)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root 'out\qemu-draw-ab'
New-Item -ItemType Directory -Force $work | Out-Null
$extra = Join-Path $work 'extra'
Remove-Item $extra -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $extra | Out-Null

if (-not $SemBuild) {
    & powershell -NoProfile -File (Join-Path $root 'scripts\build.ps1') -Board qemu | Select-Object -Last 2
    & cargo build --release --manifest-path user/Cargo.toml --target-dir target/user-fp --target aarch64-unknown-none --features fp --bin rig 2>&1 | Select-Object -Last 1
    Copy-Item 'target\user-fp\aarch64-unknown-none\release\rig' 'target\user\aarch64-unknown-none-softfloat\release\rig' -Force
}
Copy-Item (Join-Path $root 'out\leanos-qemu.img') (Join-Path $work 'leanos-qemu.img') -Force

$files = Join-Path $root 'sdcard\files'
Copy-Item (Join-Path $files 'testes.sh') (Join-Path $extra 'x_testes.sh')
Copy-Item (Join-Path $files 'testes\um.sh') (Join-Path $extra 'x_um.sh')
Copy-Item (Join-Path $files 'testes\resumo.sh') (Join-Path $extra 'x_resumo.sh')
Copy-Item (Join-Path $files 'testes\draw_ab\teste.sh') (Join-Path $extra 'x_teste.sh')
Copy-Item (Join-Path $files 'testes\draw_ab\um.sh') (Join-Path $extra 'x_rod.sh')
Copy-Item (Join-Path $files 'testes\draw_ab\pk\rig.txt') (Join-Path $extra 'x_pk.txt')
[IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), "draw_ab 6 ab curto limite=600`ndraw_ab 64 ba curto limite=600`n")
$init = @'
mkdir /testes
mkdir /testes/draw_ab
mkdir /testes/draw_ab/pk
cp /x_testes.sh /testes.sh
cp /x_um.sh /testes/um.sh
cp /x_resumo.sh /testes/resumo.sh
cp /x_lista.txt /testes/lista.txt
cp /x_teste.sh /testes/draw_ab/teste.sh
cp /x_rod.sh /testes/draw_ab/um.sh
cp /x_pk.txt /testes/draw_ab/pk/rig.txt
write /pacote.txt pacote #TESTE commit abc1234
drain
echo ==TELA-INI==
date
source /testes.sh
date
echo ==TELA-FIM==
echo ==INICIO-RESULTADO==
cat /dados/testes/draw_ab/resultado.txt
echo ==SIM==
ls /dados/testes/draw_ab/sim
cat /dados/testes/draw_ab/sim/memmidi.txt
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
if (-not $m.Success) { Write-Host 'FALHOU: o /testes.sh nao chegou ao ==FIM-RESULTADO== (veja out\qemu-draw-ab\serial.txt)'; exit 1 }
Set-Content (Join-Path $work 'resultado.txt') $m.Groups[1].Value
Write-Host $m.Groups[1].Value
$t = [regex]::Match($text, '(?s)==TELA-INI==\r?\n(.*?)==TELA-FIM==')
Set-Content (Join-Path $work 'tela.txt') $t.Groups[1].Value
Write-Host '--- tela do runner ---'; ($t.Groups[1].Value -split "\r?\n") | Where-Object { $_.Trim() -ne '' } | ForEach-Object { Write-Host "  | $($_.TrimEnd())" }
$res = $m.Groups[1].Value
$bad = 0
if ($res -notmatch 'RESULTADO draw_ab OK \d+/\d+') { Write-Host '  FALTA  1a linha RESULTADO draw_ab OK'; $bad++ }
if (([regex]::Matches($res, '(?m)^MEM ab tela=\d( grava_s=1)?: N=')).Count -ne 4) { Write-Host '  FALTA  as 4 linhas MEM ab (tela=0, tela=1, tela=0 grava, tela=1 grava) do A/B simulado'; $bad++ }
if (([regex]::Matches($res, '(?m)^MEM ab tela=\d( grava_s=1)?: N=.*P99,9 [\d.]+ us, maximo [\d.]+ us; violacoes de prazo \d+')).Count -ne 4) { Write-Host '  FALTA  P99, P99,9, maximo e violacoes em cada linha MEM ab'; $bad++ }
if (([regex]::Matches($res, '(?m)^MEM ab .* save: \d+ chamadas de save_presets: media \d+ us, pior \d+ us por chamada; janela de 100 ms .*violacoes de prazo na janela \d+')).Count -ne 2) { Write-Host '  FALTA  as 2 linhas `save:` (condicoes com gravacao forcada) com duracao da chamada e janela de 100 ms'; $bad++ }
# ordem das condicoes por repeticao: ab = c0 c1 c2 c3 (rep 1) e c3 c2 c1 c0 (rep 2); ba = o inverso
$ordem = @([regex]::Matches($text, '(?m)^\S+ (\d+)/32 bloco (\d+) (c\d) rep (\d)') | ForEach-Object { "$($_.Groups[2].Value)-$($_.Groups[4].Value)-$($_.Groups[3].Value)" })
$esperado = @('6-1-c0','6-1-c1','6-1-c2','6-1-c3','6-2-c3','6-2-c2','6-2-c1','6-2-c0','64-1-c3','64-1-c2','64-1-c1','64-1-c0','64-2-c0','64-2-c1','64-2-c2','64-2-c3')
if (($ordem -join ',') -ne ($esperado -join ',')) { Write-Host "  ordem das condicoes diferente do esperado: $($ordem -join ' ')"; $bad++ }
if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }
Write-Host 'draw_ab no QEMU: encanamento ok (16 rodadas em ordem alternada, formato do resultado e A/B simulado; sem aparelho de audio os numeros do rig vivo ficam N/A e os do QEMU nao valem para o Pi).'
