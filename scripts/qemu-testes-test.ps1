# Roda o /testes.sh de verdade no QEMU (placa raspi4b com o D6 simulado: o roteiro demo_deck abre o shell) com um cartao simulado que tem a FAT32 de boot
# E a particao exFAT /dados (storepack mkexfat), e confere o que ele grava em /dados/testes. O cartao real nunca recebe nada daqui.
#   .\scripts\qemu-testes-test.ps1
# Cartao simulado: /init.sh (so no simulado) monta a mesma arvore do sd-stage (/testes.sh, /testes/um.sh, /testes/lista.txt,
# /testes/sh/teste.sh) a partir de arquivos x_*, acrescenta duas sessoes de mentira (naoexiste = sem roteiro, trava = roteiro que
# nao termina) e roda `source /testes.sh` com limite de 40 s por roteiro.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$extra = Join-Path $env:TEMP 'leanos-testes'
Remove-Item $extra -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory $extra | Out-Null
$files = Join-Path $root 'sdcard\files'
Copy-Item (Join-Path $files 'testes.sh') (Join-Path $extra 'x_testes.sh')
Copy-Item (Join-Path $files 'testes\um.sh') (Join-Path $extra 'x_um.sh')
Copy-Item (Join-Path $files 'testes\resumo.sh') (Join-Path $extra 'x_resumo.sh')
Copy-Item (Join-Path $files 'testes\sh\teste.sh') (Join-Path $extra 'x_sh.sh')
Copy-Item (Join-Path $files 'testes\sh\glob.sh') (Join-Path $extra 'x_glob.sh')
[IO.File]::WriteAllText((Join-Path $extra 'x_lista.txt'), "# plano de teste`n`nsh`nnaoexiste`nargs limite=30 alfa beta`nruim`ntrava limite=3`n")
[IO.File]::WriteAllText((Join-Path $extra 'x_args.sh'), "#passos 3`ntstep primeiro passo`nhello passo do filho`ntstep terceiro passo`necho RESULTADO args OK 1/1 > `$1/resultado.txt`necho INFO args: `$2 `$3 >> `$1/resultado.txt`n")
[IO.File]::WriteAllText((Join-Path $extra 'x_ruim.sh'), "echo RESULTADO ruim FALHA 0/1 > `$1/resultado.txt`necho FALHA ab_include: NAO veio >> `$1/resultado.txt`n")
[IO.File]::WriteAllText((Join-Path $extra 'x_parc.sh'), "echo RESULTADO parc PARCIAL 1/2 > `$1/resultado.txt`n")
[IO.File]::WriteAllText((Join-Path $extra 'x_trava.sh'), "echo travando`nsleep 100`necho NUNCA-DEVE-APARECER`n")
$init = @'
mkdir /testes
mkdir /testes/sh
mkdir /testes/trava
cp /x_testes.sh /testes.sh
cp /x_um.sh /testes/um.sh
mkdir /testes/args
cp /x_args.sh /testes/args/teste.sh
cp /x_resumo.sh /testes/resumo.sh
cp /x_lista.txt /testes/lista.txt
cp /x_sh.sh /testes/sh/teste.sh
cp /x_glob.sh /testes/sh/glob.sh
cp /x_trava.sh /testes/trava/teste.sh
mkdir /testes/ruim
mkdir /testes/parc
cp /x_parc.sh /testes/parc/teste.sh
cp /x_ruim.sh /testes/ruim/teste.sh
write /pacote.txt pacote #TESTE commit abc1234
TS_LIMITE=40
sleep 45
drain
echo ==TELA-INI==
source /testes.sh
echo ==TELA-FIM==
echo ==INICIO-RESULTADO==
cat /dados/testes/sh/resultado.txt
echo ==RESUMO==
cat /dados/testes/resumo.txt
echo ==TRAVA==
cat /dados/testes/trava/resultado.txt
echo ==ARGS==
cat /dados/testes/args/resultado.txt
echo ==NAOEXISTE==
cat /dados/testes/naoexiste/resultado.txt
echo velho > /dados/testes/sh/resto.txt
R1=$(head 1 /dados/testes/sh/resultado.txt)
source /testes/um.sh sh
R2=$(head 1 /dados/testes/sh/resultado.txt)
echo "==REPETE== [$R1] [$R2]"
test -e /dados/testes/sh/resto.txt && echo RESTO-FICOU
test -f /dados/testes/sh.ant/resto.txt && echo ANT-TEM-RESTO
echo ==DIRETO==
unset TS_LIMITE
rm /dados/testes/resumo.txt
source /testes/um.sh naoexiste
cat /dados/testes/naoexiste/resultado.txt
cat /dados/testes/resumo.txt
echo ==FIM-RESULTADO==
# 2a rodada: so uma sessao PARCIAL (neutro, nao e falha)
write /testes/lista.txt parc
echo ==TELA2-INI==
source /testes.sh
echo ==TELA2-FIM==
# update (so verificacao local, sem rede nem cartao): toda linha de log leva hh:mm:ss
echo ==UPD-INI==
update selftest /dados/updtest url=127.0.0.1:9/x verbose
echo ==UPD-FIM==
'@
[IO.File]::WriteAllText((Join-Path $extra 'init.sh'), ($init -replace "`r", ''))
$env:LEANOS_SD_EXTRA = $extra
$img = Join-Path $env:TEMP 'leanos-testes.img'
$storepack = Join-Path $root 'store\target\x86_64-pc-windows-msvc\release\storepack.exe'
if (-not (Test-Path $storepack)) { throw "storepack nao compilado ($storepack): cargo build --release --manifest-path store/Cargo.toml --target x86_64-pc-windows-msvc" }
try {
    & (Join-Path $PSScriptRoot 'build.ps1') -Board qemu -Features demo_deck | Out-Null
    & (Join-Path $PSScriptRoot 'make-sd-image.ps1') -Out $img | Out-Null
    # FAT32 de 64 MiB + exFAT de 64 MiB (o QEMU exige potencia de 2): 128 MiB.
    $fs = [IO.File]::Open($img, 'Open', 'ReadWrite'); $fs.SetLength(128MB); $fs.Close()
    & $storepack mkexfat $img 131072 131072 | Out-Null
    & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Seconds 200 -Features demo_deck -SdImage $img | Out-Null
} finally { Remove-Item Env:\LEANOS_SD_EXTRA -ErrorAction SilentlyContinue }
$serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
Copy-Item (Join-Path $root 'out\test-serial.txt') (Join-Path $root 'out\test-serial-testes.txt') -Force
$m = [regex]::Match($serial, '(?s)==INICIO-RESULTADO==\r?\n(.*?)==FIM-RESULTADO==')
if (-not $m.Success) { Write-Host "FALHA: o /testes.sh nao terminou (sem ==FIM-RESULTADO== na UART; veja out\test-serial-testes.txt)"; exit 1 }
$res = $m.Groups[1].Value
Write-Host $res
$bad = 0
if ($res -notmatch '(?s)^\s*RESULTADO sh (OK|FALHA) \d+/\d+') { Write-Host "  FALTA  1a linha 'RESULTADO sh ...' no resultado do sh"; $bad++ }
$resSh = $res.Substring(0, $res.IndexOf('==RESUMO=='))
if ($resSh -match '(?m)^FALHA ') { Write-Host "  FALHA  o roteiro do sh tem verificacoes que falharam (acima)"; $bad++ }
if ($res -notmatch '(?m)^RESULTADO sh OK ') { Write-Host "  FALTA  RESULTADO sh OK"; $bad++ }
if ($res -notmatch '(?s)RESUMO==.*pacote: pacote #TESTE') { Write-Host "  FALTA  /pacote.txt no resumo"; $bad++ }
if ($res -notmatch '(?m)^RESULTADO trava FALHA 0/0') { Write-Host "  FALTA  roteiro travado deveria dar RESULTADO trava FALHA 0/0"; $bad++ }
if ($res -notmatch '(?m)^FALHA roteiro: roteiro_ausente') { Write-Host "  FALTA  roteiro ausente deveria ser FALHA roteiro_ausente"; $bad++ }
if ($res -notmatch ('==REPETE== \[(RESULTADO sh OK \d+/\d+)\] \[' + [char]92 + '1\]')) { Write-Host "  FALTA  2a execucao do sh igual a 1a"; $bad++ }
if ($res -match 'RESTO-FICOU') { Write-Host "  FALHA  a pasta da sessao nao foi limpa antes da 2a execucao"; $bad++ }
if ($res -notmatch 'ANT-TEM-RESTO') { Write-Host "  FALTA  execucao anterior guardada em <sessao>.ant"; $bad++ }
$direto = $res.Substring($res.IndexOf('==DIRETO=='))
if ($direto -notmatch 'limite 60 s') { Write-Host "  FALTA  um.sh direto (sem TS_LIMITE) deveria usar o padrao 60 s"; $bad++ }
if ($direto -notmatch '(?m)^RESULTADO naoexiste FALHA 0/0') { Write-Host "  FALTA  um.sh direto: resumo.txt sem a linha da sessao"; $bad++ }
if ($res -notmatch 'INFO args: alfa beta') { Write-Host "  FALTA  sessao com argumentos (args alfa beta) nao recebeu ""alfa beta"""; $bad++ }
if ($res -notmatch '(?m)^plano: .*sh naoexiste args limite=30 alfa beta ruim trava limite=3') { Write-Host "  FALTA  plano da rodada no topo do resumo"; $bad++ }
if ($res -match '(?m)^plano: .*#') { Write-Host "  FALHA  comentario no plano do resumo"; $bad++ }
if ($res -notmatch '(?m)^RESULTADO trava FALHA 0/0 \| .*limite 3 s \| CORTADO POR TEMPO') { Write-Host "  FALTA  trava limite=3 deveria ser CORTADO POR TEMPO com limite 3 s no resumo"; $bad++ }
if ($res -notmatch ('(?m)^RESULTADO args OK 1/1 \| .*limite 30 s'+[char]92+'r?$')) { Write-Host "  FALTA  args limite=30: terminou, limite 30 s no resumo e sem CORTADO"; $bad++ }
if ($res -match 'INFO args: limite') { Write-Host "  FALHA  limite= foi repassado ao teste.sh"; $bad++ }
if ($res -match 'NUNCA-DEVE-APARECER') { Write-Host "  FALHA  o timeout nao cortou o roteiro travado"; $bad++ }
# Tela (UART = o que aparece na tela): so "n/N descricao" por passo e a linha final; nada de "=== teste", INFO, travando, resumo.
$t = [regex]::Match($serial, '(?s)==TELA-INI==\r?\n(.*?)==TELA-FIM==')
if (-not $t.Success) { Write-Host "  FALTA  marcadores ==TELA-INI==/==TELA-FIM== na UART"; $bad++ }
else {
    $linhas = @($t.Groups[1].Value -split "\r?\n" | ForEach-Object { $_.TrimEnd() } | Where-Object { $_ -ne '' })
    # regra do usuario (2026-12-11): toda linha de log na tela leva hh:mm:ss (uptime). Confere e tira o prefixo para comparar o texto.
    $semHora = @($linhas | Where-Object { $_ -notmatch '^(\d+/\d+ )?\d{2,}:\d{2}:\d{2} ' })
    if ($semHora.Count -gt 0) { Write-Host "  FALHA  linhas da tela sem hh:mm:ss: $($semHora -join ' | ')"; $bad++ }
    $linhas = @($linhas | ForEach-Object { $_ -replace '^(\d+/\d+ )?\d{2,}:\d{2}:\d{2} ', '$1' })
    Write-Host "--- tela do runner ---"; $linhas | ForEach-Object { Write-Host "  | $_" }
    # timestamps (5b687a1): toda linha da tela comeca com o uptime 'hh:mm:ss '; exige o prefixo e o tira antes de comparar
    if (@($linhas | Where-Object { $_ -notmatch '^\d\d:\d\d:\d\d ' }).Count -gt 0) { Write-Host "  FALHA  linha da tela sem o uptime hh:mm:ss na frente"; $bad++ }
    $linhas = @($linhas | ForEach-Object { $_ -replace '^\d\d:\d\d:\d\d ', '' })
    $esperado = @('1/7 sh', '2/7 naoexiste', '3/7 primeiro passo', '4/7 do filho', '5/7 terceiro passo', '6/7 ruim', '7/7 trava', 'RESULTADO plano FALHOU 4/7: naoexiste')
    if (($linhas -join "`n") -ne ($esperado -join "`n")) { Write-Host "  FALHA  a tela do runner deveria ter so: $($esperado -join ' | ')"; $bad++ }
}
$t2 = [regex]::Match($serial, '(?s)==TELA2-INI==\r?\n(.*?)==TELA2-FIM==')
if (-not $t2.Success) { Write-Host "  FALTA  marcadores ==TELA2-INI==/==TELA2-FIM=="; $bad++ }
else {
    $l2 = @($t2.Groups[1].Value -split "\r?\n" | ForEach-Object { $_.TrimEnd() } | Where-Object { $_ -ne '' })
    $l2 = @($l2 | ForEach-Object { $_ -replace '^(\d+/\d+ )?\d{2,}:\d{2}:\d{2} ', '$1' })
    Write-Host "--- tela da 2a rodada (PARCIAL) ---"; $l2 | ForEach-Object { Write-Host "  | $_" }
    if (@($l2 | Where-Object { $_ -notmatch '^\d\d:\d\d:\d\d ' }).Count -gt 0) { Write-Host "  FALHA  linha da 2a tela sem o uptime hh:mm:ss na frente"; $bad++ }
    $l2 = @($l2 | ForEach-Object { $_ -replace '^\d\d:\d\d:\d\d ', '' })
    if (($l2 -join "`n") -ne (@('1/1 parc', 'RESULTADO plano PARCIAL: rode source /testes.sh de novo') -join "`n")) { Write-Host "  FALHA  PARCIAL deveria ser neutro: 1/1 parc + PARCIAL (sem FALHOU)"; $bad++ }
}
$u = [regex]::Match($serial, '(?s)==UPD-INI==\r?\n(.*?)==UPD-FIM==')
if (-not $u.Success) { Write-Host "  FALTA  marcadores ==UPD-INI==/==UPD-FIM=="; $bad++ }
else {
    $lu = @($u.Groups[1].Value -split "\r?\n" | ForEach-Object { $_.TrimEnd() } | Where-Object { $_ -ne '' -and $_ -notmatch '^\[update terminou' })
    Write-Host "--- update selftest (log com hora) ---"; $lu | Select-Object -First 12 | ForEach-Object { Write-Host "  | $_" }
    $semU = @($lu | Where-Object { $_ -notmatch '^(\d+/\d+ )?\d{2,}:\d{2}:\d{2} ' })
    if ($lu.Count -eq 0) { Write-Host "  FALTA  update selftest nao imprimiu nada"; $bad++ }
    elseif ($semU.Count -gt 0) { Write-Host "  FALHA  update: linhas sem hh:mm:ss: $($semU -join ' | ')"; $bad++ }
    else { Write-Host "  ok     update: as $($lu.Count) linhas de log levam hh:mm:ss" }
}
if ($bad -gt 0) { Write-Host "$bad problema(s)"; exit 1 }
Write-Host "Testes automaticos no cartao: ok."
