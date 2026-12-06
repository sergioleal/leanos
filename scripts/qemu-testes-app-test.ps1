# Prova do app `testes` no QEMU (raspi4b): o /init.sh do pacote chama `testes autorun`. A prova le o /dados/testes/autorun.log (impresso por
# `cat` na serie; nenhum criterio depende de linha de tela). DOIS boots no MESMO cartao simulado:
#   boot 1: plano de MAIS de 1 KiB (o #0199: o eachline lia ate 1023 bytes) com ok, lenta limite=3 (cortada por tempo), ausente (sem roteiro)
#   boot 2: NAO repete; depois, no mesmo boot: pacote novo com plano PARCIAL (nao grava o marcador, roda de novo) e depois plano OK (grava)
# O cartao real nunca recebe nada daqui.   .\scripts\qemu-testes-app-test.ps1
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$extra = Join-Path $env:TEMP 'leanos-testes-app'
Remove-Item $extra -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory $extra | Out-Null
$files = Join-Path $root 'sdcard\files'
Copy-Item (Join-Path $files 'autostart') (Join-Path $extra 'autostart')
Copy-Item (Join-Path $files 'init.sh') (Join-Path $extra 'x_init.sh')
# variantes do /init.sh para provar o FALLBACK (app ausente; app com erro de execucao)
$ini = Get-Content (Join-Path $files 'init.sh') -Raw
[IO.File]::WriteAllText((Join-Path $extra 'x_init_nb.sh'), (($ini.Replace('test -f /bin/testes ||', 'test -f /bin/nao_existe_testes ||')) -replace "`r", ''))
[IO.File]::WriteAllText((Join-Path $extra 'x_init_fb.sh'), (($ini.Replace('testes autorun', 'testes autorun simula_erro')) -replace "`r", ''))
# sessao que so progride numa SUBPASTA (como o autoconf em real/progresso.txt; #0210/#0212: 21 e 44 avisos espurios): o vigia nao avisa
[IO.File]::WriteAllText((Join-Path $extra 'x_sub.sh'), "mkdir `$1/real`nfor i in 1 2 3 4 5 6 7 do sleep 20 ; echo `$i >> `$1/real/progresso.txt`necho RESULTADO sub OK 1/1 > `$1/resultado.txt`n")
[IO.File]::WriteAllText((Join-Path $extra 'x_parada.sh'), "sleep 125`necho RESULTADO parada OK 1/1 > `$1/resultado.txt`n")
Copy-Item (Join-Path $files 'testes.sh') (Join-Path $extra 'x_testes.sh')
Copy-Item (Join-Path $files 'testes\um.sh') (Join-Path $extra 'x_um.sh')
Copy-Item (Join-Path $files 'testes\resumo.sh') (Join-Path $extra 'x_resumo.sh')
# sessao que emula o update_ab_ciclo: PARCIAL ate a 3a execucao (reentrada entre reinicios), OK na 3a; estado em /dados/ciclo.txt
[IO.File]::WriteAllText((Join-Path $extra 'x_ciclo.sh'), "N=0`ntest -f /dados/ciclo.txt && N=`$(head 1 /dados/ciclo.txt)`nN=`$((N+1))`nwrite /dados/ciclo.txt `$N`ntest `$N -ge 3 && echo RESULTADO ciclo OK 1/1 > `$1/resultado.txt`ntest `$N -lt 3 && echo RESULTADO ciclo PARCIAL `$N/3 > `$1/resultado.txt`n")
[IO.File]::WriteAllText((Join-Path $extra 'x_trava.sh'), "echo comecou > `$1/inicio.txt`nread X`necho RESULTADO trava OK 1/1 > `$1/resultado.txt`n")
[IO.File]::WriteAllText((Join-Path $extra 'x_ok.sh'), "echo RESULTADO ok OK 1/1 > `$1/resultado.txt`n")
[IO.File]::WriteAllText((Join-Path $extra 'x_parc.sh'), "echo RESULTADO parc PARCIAL 1/2 > `$1/resultado.txt`n")
[IO.File]::WriteAllText((Join-Path $extra 'x_lenta.sh'), "echo comecou > `$1/inicio.txt`nsleep 30`necho RESULTADO lenta OK 1/1 > `$1/resultado.txt`n")
$grande = "# plano de teste acima de 1 KiB (o eachline do sh lia no maximo 1023 bytes; o #0199 tinha 1490)`n" + (("# comentario de enchimento do plano, so para passar de 1 KiB`n") * 24) + "ok`nlenta limite=3`nausente`n"
[IO.File]::WriteAllText((Join-Path $extra 'x_grande.txt'), $grande)
$fase = @'
mkdir /testes/trava
cp /x_trava.sh /testes/trava/teste.sh
echo ==TRAVA==
write /pacote.txt pacote #TESTE7 commit 7777777
echo montado: 2026-12-05 16:00 >> /pacote.txt
write /testes/lista.txt trava limite=2
source /x_init.sh
echo ==LOGT-INI==
cat /dados/testes/autorun.log
echo ==LOGT-FIM==
echo "==TMARCA== [$(head 1 /dados/testes/autorun.txt)]"
'@
[IO.File]::WriteAllText((Join-Path $extra 'x_fase_trava.sh'), ($fase -replace "`r", ''))
$faseC = @'
echo ==CICLO==
write /pacote.txt pacote #TESTE5 commit 5555555
echo montado: 2026-12-05 14:00 >> /pacote.txt
write /testes/lista.txt ciclo
source /x_init.sh
echo "==CMARCA1== [$(head 1 /dados/testes/autorun.txt)]"
source /x_init.sh
echo "==CMARCA2== [$(head 1 /dados/testes/autorun.txt)]"
source /x_init.sh
echo "==CMARCA3== [$(head 1 /dados/testes/autorun.txt)]"
'@
[IO.File]::WriteAllText((Join-Path $extra 'x_fase_ciclo.sh'), ($faseC -replace "`r", ''))
$init = @'
mkdir /testes
mkdir /testes/ok
mkdir /testes/parc
mkdir /testes/lenta
mkdir /testes/ciclo
mkdir /testes/parada
cp /x_parada.sh /testes/parada/teste.sh
mkdir /testes/sub
cp /x_sub.sh /testes/sub/teste.sh
cp /x_ciclo.sh /testes/ciclo/teste.sh
cp /x_testes.sh /testes.sh
cp /x_um.sh /testes/um.sh
cp /x_resumo.sh /testes/resumo.sh
cp /x_ok.sh /testes/ok/teste.sh
cp /x_parc.sh /testes/parc/teste.sh
cp /x_lenta.sh /testes/lenta/teste.sh
test -f /dados/q_boot1 && touch /dados/q_b2
test -f /dados/q_boot1 && echo ==BOOT2==
test -f /dados/q_boot1 || echo ==BOOT1==
test -f /dados/q_boot1 || cp /x_grande.txt /testes/lista.txt
test -f /dados/q_boot1 || write /pacote.txt pacote #TESTE commit abc1234
test -f /dados/q_boot1 || echo montado: 2026-12-05 10:00 >> /pacote.txt
test -d /dados && touch /dados/q_boot1
echo ==AUTO-INI==
@@INIT@@
echo ==AUTO-FIM==
echo ==LOG-INI==
cat /dados/testes/autorun.log
echo ==LOG-FIM==
echo "==MARCA== [$(head 1 /dados/testes/autorun.txt)]"
echo "==COLH== [$(head 1 /dados/testes/colheita.txt)]"
test -f /dados/q_b2 || exit 0
echo ==PARC==
write /pacote.txt pacote #TESTE2 commit def5678
echo montado: 2026-12-05 11:00 >> /pacote.txt
write /testes/lista.txt parc
source /x_init.sh
echo ==LOGP-INI==
cat /dados/testes/autorun.log
echo ==LOGP-FIM==
echo "==MARCA2== [$(head 1 /dados/testes/autorun.txt)]"
echo ==PARC2==
source /x_init.sh
echo ==OK2==
write /testes/lista.txt ok
source /x_init.sh
echo "==MARCA3== [$(head 1 /dados/testes/autorun.txt)]"
source /x_fase_ciclo.sh
echo ==PARADA==
write /pacote.txt pacote #TESTE6 commit 6666666
echo montado: 2026-12-05 15:00 >> /pacote.txt
write /testes/lista.txt parada limite=200
source /x_init.sh
echo ==LOGS-INI==
cat /dados/testes/autorun.log
echo ==LOGS-FIM==
echo ==SUB==
write /pacote.txt pacote #TESTE8 commit 8888888
echo montado: 2026-12-05 17:00 >> /pacote.txt
write /testes/lista.txt sub limite=300
source /x_init.sh
echo ==LOGU-INI==
cat /dados/testes/autorun.log
echo ==LOGU-FIM==
source /x_fase_trava.sh
echo ==FBA==
write /pacote.txt pacote #TESTE3 commit 3333333
echo montado: 2026-12-05 12:00 >> /pacote.txt
write /testes/lista.txt ok
source /x_init_fb.sh
echo ==LOGA-INI==
cat /dados/testes/autorun.log
echo ==LOGA-FIM==
echo "==FMARCA1== [$(head 1 /dados/testes/autorun.txt)]"
echo ==FBB==
write /pacote.txt pacote #TESTE4 commit 4444444
echo montado: 2026-12-05 13:00 >> /pacote.txt
source /x_init_nb.sh
echo ==LOGB-INI==
cat /dados/testes/autorun.log
echo ==LOGB-FIM==
echo "==FMARCA2== [$(head 1 /dados/testes/autorun.txt)]"
echo ==LOGF-INI==
cat /dados/testes/autorun.log
echo ==LOGF-FIM==
echo ==FIM==
'@
$init = $init.Replace('@@INIT@@', (Get-Content (Join-Path $files 'init.sh') -Raw).TrimEnd())
[IO.File]::WriteAllText((Join-Path $extra 'init.sh'), ($init -replace "`r", ''))
$env:LEANOS_SD_EXTRA = $extra
$img = Join-Path $env:TEMP 'leanos-testes-app.img'
$storepack = Join-Path $root 'store\target\x86_64-pc-windows-msvc\release\storepack.exe'
if (-not (Test-Path $storepack)) { $storepack = Join-Path (Split-Path -Parent $root) 'os\store\target\x86_64-pc-windows-msvc\release\storepack.exe' }
if (-not (Test-Path $storepack)) { throw "storepack nao compilado: cargo build --release --manifest-path store/Cargo.toml --target x86_64-pc-windows-msvc" }
$serial = @{}
try {
    & (Join-Path $PSScriptRoot 'build.ps1') -Board qemu | Out-Null
    & (Join-Path $PSScriptRoot 'make-sd-image.ps1') -Out $img | Out-Null
    $fs = [IO.File]::Open($img, 'Open', 'ReadWrite'); $fs.SetLength(128MB); $fs.Close()
    & $storepack mkexfat $img 131072 131072 | Out-Null
    foreach ($b in 1, 2) {
        & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Seconds $(if ($b -eq 1) { 150 } else { 720 }) -SdImage $img | Out-Null
        Copy-Item (Join-Path $root 'out\sd.img') $img -Force
        $serial[$b] = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
        Copy-Item (Join-Path $root 'out\test-serial.txt') (Join-Path $root "out\test-serial-testes$b.txt") -Force
    }
} finally { Remove-Item Env:\LEANOS_SD_EXTRA -ErrorAction SilentlyContinue }
$bad = 0
function Trecho($txt, $a, $b) { $m = [regex]::Match($txt, "(?s)$a\r?\n(.*?)$b"); if ($m.Success) { $m.Groups[1].Value } else { $null } }
function Confere($nome, $cond) { if ($cond) { Write-Host "  OK     $nome" } else { Write-Host "  FALHA  $nome"; $script:bad++ } }
$s1 = $serial[1]; $s2 = $serial[2]
$l1 = Trecho $s1 '==LOG-INI==' '==LOG-FIM=='
Confere 'boot 1: log existe (autorun.log)' ($l1 -match 'boot: /init.sh')
Confere 'boot 1: plano acima de 1 KiB lido inteiro (3 linhas de sessao)' ($l1 -match 'plano lido: (\d{4,}) bytes, 3 linha\(s\)')
Confere 'boot 1: sessao ok rodou (1/3) e ficou OK' ($l1 -match '1/3 sessao \[ok\]' -and $l1 -match 'ok: terminou com codigo 0.*RESULTADO ok OK')
Confere 'boot 1: limite efetivo no log (lenta 3 s)' ($l1 -match '2/3 sessao \[lenta\]: limite 3 s')
Confere 'boot 1: lenta cortada por tempo (codigo 124)' ($l1 -match 'lenta: terminou com codigo 124' -and $l1 -match 'cortado_por_tempo')
Confere 'boot 1: ausente = roteiro_ausente (3/3)' ($l1 -match '3/3 sessao \[ausente\]' -and $l1 -match 'roteiro_ausente')
Confere 'boot 1: fim do plano com as 3 linhas rodadas' ($l1 -match 'fim do plano: FALHA \(rodadas 3 de 3; falhas 2')
Confere 'boot 1: marcador gravado (plano inteiro rodado, sem PARCIAL)' ($s1 -match '==MARCA== \[montado:2026-12-0510:00\]' -and $l1 -match 'plano completo: linhas rodadas 3 de 3')
Confere 'boot 1: carimbo da colheita (colheita.txt: hora | pacote | sessoes do plano)' ($s1 -match '==COLH== \[\d\d\d\d-\d\d-\d\d \d\d:\d\d:\d\d \| pacote #TESTE commit abc1234 \| sessoes: ok lenta ausente')
$l2 = Trecho $s2 '==LOG-INI==' '==LOG-FIM=='
Confere 'boot 2: NAO repetiu (log diz que ja rodou)' ($s2 -match '==BOOT2==' -and $l2 -match 'NAO roda: o pacote .* ja rodou' -and $l2 -notmatch '1/3 sessao')
$p1 = Trecho $s2 '==PARC==' '==MARCA2'
Confere 'pacote novo com plano PARCIAL roda' ($p1 -match '1/1 parc' -or $s2 -match 'sessao \[parc\]')
Confere 'PARCIAL nao grava o marcador' ($s2 -match '==MARCA2== \[montado:2026-12-0510:00\]')
Confere 'plano OK grava o marcador do pacote novo' ($s2 -match '==MARCA3== \[montado:2026-12-0511:00\]')
$lf = Trecho $s2 '==LOGP-INI==' '==LOGP-FIM=='
Confere 'log: PARCIAL registrado' ($lf -match 'plano PARCIAL: marcador NAO gravado')
Confere 'reentrada (ciclo emulado, 3 execucoes): marcador so na 3a' ($s2 -match '==CMARCA1== \[montado:2026-12-0511:00\]' -and $s2 -match '==CMARCA2== \[montado:2026-12-0511:00\]' -and $s2 -match '==CMARCA3== \[montado:2026-12-0514:00\]')
$la = Trecho $s2 '==LOGA-INI==' '==LOGA-FIM=='
Confere 'fallback (app sai com codigo 2): log registra e a ponte roda o plano' ($la -match 'simula_erro' -and $la -match 'FALLBACK para source /testes.sh: o app testes saiu com erro de execucao \(codigo 2\)' -and $la -match 'um.sh: linha do plano')
Confere 'fallback (app sai com codigo 2): marcador gravado pela ponte' ($s2 -match '==FMARCA1== \[montado:2026-12-0512:00\]')
$lb = Trecho $s2 '==LOGB-INI==' '==LOGB-FIM=='
Confere 'fallback (app ausente): log registra e a ponte roda o plano' ($lb -match 'FALLBACK para source /testes.sh: /bin/testes ausente' -and $lb -match 'um.sh: linha do plano')
Confere 'fallback (app ausente): marcador gravado pela ponte' ($s2 -match '==FMARCA2== \[montado:2026-12-0513:00\]')
$pd = Trecho $s2 '==PARADA==' '==LOGS-INI=='
Confere 'tela: linha da sessao com prefixo hh:mm:ss e n/N' ($pd -match '(?m)^\d\d:\d\d:\d\d 1/1 parada')
Confere 'tela: "sem progresso ha 1 min" e "ha 2 min" com prefixo hh:mm:ss' ($pd -match '\d\d:\d\d:\d\d parada: sem progresso ha 1 min' -and $pd -match '\d\d:\d\d:\d\d parada: sem progresso ha 2 min')
Confere 'tela: RESULTADO plano com prefixo hh:mm:ss' ($pd -match '(?m)^\d\d:\d\d:\d\d RESULTADO plano OK 1/1')
$lt = Trecho $s2 '==LOGT-INI==' '==LOGT-FIM=='
Confere 'sessao que trava o sh (read sem teclado, limite 2 s): o app mata o sh em limite + 30 s e registra' ($lt -match 'trava: o sh nao cortou no limite; app matou o sh \(limite 2 s \+ 30 s\)')
Confere 'sessao travada: o plano termina (fim do plano) e registra FALHA da sessao, sem pendurar' ($lt -match 'fim do plano: FALHA \(rodadas 1 de 1; falhas 1' -and $lt -match 'plano completo: linhas rodadas 1 de 1')
$ls = Trecho $s2 '==LOGS-INI==' '==LOGS-FIM=='
Confere 'log: sem progresso ha 1 min e ha 2 min' ($ls -match 'parada: sem progresso ha 1 min' -and $ls -match 'parada: sem progresso ha 2 min')
$lu = Trecho $s2 '==LOGU-INI==' '==LOGU-FIM=='
Confere 'sessao que progride so numa subpasta (20 s por passo, 140 s): rodou OK e o vigia NAO avisou sem progresso' ($lu -match 'sub: terminou com codigo 0.*RESULTADO sub OK' -and $lu -notmatch 'sub: sem progresso')
if ($bad -gt 0) { Write-Host "$bad problema(s) (veja out\test-serial-testes1..2.txt)"; exit 1 }
Write-Host "App testes: ok."
