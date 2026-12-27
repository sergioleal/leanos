# Autorun dos testes no QEMU (raspi4b, SEM o roteiro demo_deck): o /autostart do pacote ("sh autorun") abre o shell no boot, o
# /init.sh do pacote roda o plano sozinho. DOIS boots no MESMO cartao simulado (FAT32 + exFAT /dados):
#   boot 1: roda o plano (sessao sh) e grava /dados/testes/autorun.txt
#   boot 2: NAO repete (linha "ja rodaram"); depois, no mesmo boot: sem_autorun desliga; pacote novo com plano PARCIAL roda e nao
#           grava o marcador (roda de novo); e o mesmo pacote com plano OK grava e para de repetir.
#   boot 3: /state/sh.bin no cartao (estado do sh restaurado): "sh autorun" roda o /init.sh mesmo assim (e nao repete)
#   boot 4: /autostart "sh" sem autorun e com estado: o /init.sh NAO roda (igual a abrir o shell pelo menu, como antes)
# O cartao real nunca recebe nada daqui.   .\scripts\qemu-autorun-test.ps1
# -Deck <pasta>: kernel com o /bin embutido filtrado pelo APPS.TXT da pasta (igual ao pacote: prova que o plano so usa apps que vao)
# -EstadoDe <serial de um boot 1>: o /state/sh.bin do boot 3 leva as variaveis que o `env` listou no fim daquele boot 1 (o estado REAL
#   que o sh salva ao sair pelo menu depois do plano), em vez do estado vazio. Defeito do #0193: o 2o boot repetiu o plano.
# -Cheio N: mais N variaveis de lixo (Z00..) no estado do boot 3 (simula o historico que o /state/sh.bin do Pi acumula entre boots):
#   o 2o boot NAO pode repetir o plano (o #0193 repetiu) e o sh tem de dizer ERRO ao encher a tabela.
param([string]$Deck = '', [string]$EstadoDe = '', [int]$Cheio = 0)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$extra = Join-Path $env:TEMP 'leanos-autorun'
Remove-Item $extra -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory $extra | Out-Null
$files = Join-Path $root 'sdcard\files'
# os arquivos DO PACOTE: /autostart e /init.sh na raiz (como no cartao); o resto vai como x_* e o init.sh do teste monta a arvore
Copy-Item (Join-Path $files 'autostart') (Join-Path $extra 'autostart')
Copy-Item (Join-Path $files 'init.sh') (Join-Path $extra 'x_init.sh')
Copy-Item (Join-Path $files 'testes.sh') (Join-Path $extra 'x_testes.sh')
Copy-Item (Join-Path $files 'testes\um.sh') (Join-Path $extra 'x_um.sh')
Copy-Item (Join-Path $files 'testes\resumo.sh') (Join-Path $extra 'x_resumo.sh')
Copy-Item (Join-Path $files 'testes\sh\teste.sh') (Join-Path $extra 'x_sh.sh')
# /state/sh.bin valido (ulib::state: LEST, versao 2 do sh, cwd "/", 0 historico, 0 variaveis): o boot 3 abre o sh COM estado restaurado
$pl = [byte[]](1, 0, 0x2F, 0, 0)
if ($EstadoDe -or $Cheio -gt 0) {
    # payload do sh (save_state): cwd, 0 historico (u8), n variaveis (u8) e (nome, valor); cada texto = tamanho u16 LE + bytes
    $vars = @()
    if ($EstadoDe) {
        $txt = Get-Content $EstadoDe -Raw
        $m = [regex]::Match($txt, '(?s)==ENV-INI==
?
(.*?)==ENV-FIM==')
        if (-not $m.Success) { throw "sem bloco ==ENV== em $EstadoDe" }
        $vars = @($m.Groups[1].Value -split '
?
' | Where-Object { $_ -match '^[A-Za-z_][A-Za-z0-9_]*=' })
    }
    for ($z = 0; $z -lt $Cheio; $z++) { $vars += ('Z{0:D2}=lixo' -f $z) }
    $bytes = New-Object System.Collections.Generic.List[byte]
    $bytes.Add(1); $bytes.Add(0); $bytes.Add(0x2F); $bytes.Add(0); $bytes.Add([byte][Math]::Min($vars.Count, 255))
    foreach ($v in $vars) {
        $k, $val = $v.Split('=', 2)
        foreach ($t in @($k, $val)) { $b = [Text.Encoding]::UTF8.GetBytes($t); $bytes.Add([byte]($b.Length -band 255)); $bytes.Add([byte]($b.Length -shr 8)); $bytes.AddRange([byte[]]$b) }
    }
    $pl = $bytes.ToArray()
    Write-Host ("estado do boot 3: " + $vars.Count + " variaveis do env do boot 1 (" + (($vars | ForEach-Object { $_.Split('=')[0] }) -join ' ') + ")")
}
$crc = [uint32]::MaxValue; foreach ($x in $pl) { $crc = $crc -bxor $x; for ($k = 0; $k -lt 8; $k++) { if ($crc -band 1) { $crc = ($crc -shr 1) -bxor 0xEDB88320 } else { $crc = $crc -shr 1 } } }
$crc = $crc -bxor [uint32]::MaxValue
$hdr = [BitConverter]::GetBytes([uint32]0x4C455354) + [BitConverter]::GetBytes([uint32]2) + [BitConverter]::GetBytes([uint32]$pl.Length) + [BitConverter]::GetBytes([uint32]$crc)
[IO.File]::WriteAllBytes((Join-Path $extra 'x_shstate.bin'), [byte[]]($hdr + $pl))
[IO.File]::WriteAllText((Join-Path $extra 'x_ok.sh'), "echo RESULTADO ok OK 1/1 > `$1/resultado.txt`n")
[IO.File]::WriteAllText((Join-Path $extra 'x_parc.sh'), "echo RESULTADO parc PARCIAL 1/2 > `$1/resultado.txt`n")
# plano acima de 1 KiB (#0199) e plano so de comentarios: o autorun NAO pode gravar o marcador
[IO.File]::WriteAllText((Join-Path $extra 'x_grande.txt'), (('# comentario longo do plano, como no #0199' + (' x' * 30) + "`n") * 16) + "ok`n")
[IO.File]::WriteAllText((Join-Path $extra 'x_vazio.txt'), "# so comentario`n")
# conferencias do arquivo /dados/testes_arq (gestora 2026-12-07 10:39) fora do init.sh (o source do sh recusa > 12288 bytes)
[IO.File]::WriteAllText((Join-Path $extra 'x_arq1.sh'), @'
test -d /dados/testes_arq/pteste/sh && echo ==ARQ1_SH==
test -d /dados/testes/sh || echo ==ARQ1_SAIU==
test -f /dados/testes/autorun.log && test -f /dados/testes/autorun_env.txt && echo ==ARQ1_FICA==
'@)
[IO.File]::WriteAllText((Join-Path $extra 'x_arq2.sh'), @'
test -d /dados/testes_arq/pteste2/parc && test -d /dados/testes_arq/pteste2/ok && echo ==ARQ2_OK==
test -d /dados/testes/parc || echo ==ARQ2_SAIU==
test -f /dados/testes/ok/resultado.txt && echo ==ARQ2_ATUAL==
echo "==ARQLOG== [$(grep -c 'arquivo: ' /dados/testes/autorun.log)] [$(grep -c 'mesmo pacote' /dados/testes/autorun.log.ant)]"
echo "==DIARIO== [$(grep -c 'inicio do plano' /dados/testes/diario.log)] [$(grep -c 'sessao 1/1 ok fechou' /dados/testes/diario.log)] [$(grep -c 'RESULTADO plano OK' /dados/testes/diario.log)]"
'@)
# /init.sh do TESTE (o do pacote e o x_init.sh, chamado no fim de cada fase): monta a arvore e escolhe a fase pelo /dados/q_boot1
$init = @'
mkdir /testes
mkdir /testes/sh
mkdir /testes/parc
mkdir /testes/ok
cp /x_ok.sh /testes/ok/teste.sh
cp /x_testes.sh /testes.sh
cp /x_um.sh /testes/um.sh
cp /x_resumo.sh /testes/resumo.sh
cp /x_sh.sh /testes/sh/teste.sh
cp /x_parc.sh /testes/parc/teste.sh
test -f /dados/q_b2 && touch /dados/q_b3
test -f /dados/q_b3 && echo ==BOOT3==
test -f /dados/q_boot1 && touch /dados/q_b2
test -f /dados/q_boot1 && echo ==BOOT2==
test -f /dados/q_boot1 || echo ==BOOT1==
test -f /dados/q_boot1 || write /testes/lista.txt sh
test -f /dados/q_boot1 || write /pacote.txt pacote #TESTE commit abc1234
test -f /dados/q_boot1 || echo montado: 2026-12-05 10:00 >> /pacote.txt
test -d /dados && touch /dados/q_boot1
echo ==AUTO-INI==
@@INIT@@
echo ==AUTO-FIM==
echo ==ENV-INI==
env
echo ==ENV-FIM==
echo "==ENVARQ== [$(head 1 /dados/testes/autorun_env.txt)]"
echo "==MARCA== [$(head 1 /dados/testes/autorun.txt)]"
test -f /dados/q_b3 && write /autostart sh
test -f /dados/q_b3 && exit 0
test -f /dados/q_b2 || exit 0
echo ==SEM==
touch /dados/sem_autorun
source /x_init.sh
rm /dados/sem_autorun
echo ==PARC==
write /pacote.txt pacote #TESTE2 commit def5678
echo montado: 2026-12-05 11:00 >> /pacote.txt
write /testes/lista.txt parc
source /x_init.sh
echo "==MARCA2== [$(head 1 /dados/testes/autorun.txt)]"
source /x_arq1.sh
echo ==PARC2==
source /x_init.sh
echo ==OK2==
write /testes/lista.txt ok
source /x_init.sh
echo "==MARCA3== [$(head 1 /dados/testes/autorun.txt)]"
echo ==OK3==
source /x_init.sh
echo ==GRANDE==
write /pacote.txt pacote #TESTE3 commit 0123abc
echo montado: 2026-12-05 12:00 >> /pacote.txt
rm /testes/lista.txt
cp /x_grande.txt /testes/lista.txt
source /x_init.sh
echo "==MARCA4== [$(head 1 /dados/testes/autorun.txt)]"
source /x_arq2.sh
echo ==VAZIO==
write /pacote.txt pacote #TESTE4 commit 4444aaa
echo montado: 2026-12-05 13:00 >> /pacote.txt
rm /testes/lista.txt
cp /x_vazio.txt /testes/lista.txt
source /x_init.sh
echo "==MARCA5== [$(head 1 /dados/testes/autorun.txt)]"
write /pacote.txt pacote #TESTE3 commit 0123abc
echo montado: 2026-12-05 12:00 >> /pacote.txt
write /testes/lista.txt ok
echo ==FIM==
mkdir /state
cp /x_shstate.bin /state/sh.bin
'@
# o /init.sh DO PACOTE vai EMBUTIDO no do teste (mesma profundidade de `source` que no cartao: init > testes > um > teste);
# nas fases do boot 2 ele roda com `source /x_init.sh` (um nivel a mais) e sessoes leves (ok, parc)
$init = $init.Replace('@@INIT@@', (Get-Content (Join-Path $files 'init.sh') -Raw).TrimEnd())
[IO.File]::WriteAllText((Join-Path $extra 'init.sh'), ($init -replace "`r", ''))
$env:LEANOS_SD_EXTRA = $extra
$img = Join-Path $env:TEMP 'leanos-autorun.img'
$storepack = Join-Path $root 'store\target\x86_64-pc-windows-msvc\release\storepack.exe'
if (-not (Test-Path $storepack)) { throw "storepack nao compilado ($storepack): cargo build --release --manifest-path store/Cargo.toml --target x86_64-pc-windows-msvc" }
$serial = @{}
try {
    if ($Deck) { & (Join-Path $PSScriptRoot 'build.ps1') -Board qemu -Deck $Deck | Out-Null } else { & (Join-Path $PSScriptRoot 'build.ps1') -Board qemu | Out-Null }
    & (Join-Path $PSScriptRoot 'make-sd-image.ps1') -Out $img | Out-Null
    $fs = [IO.File]::Open($img, 'Open', 'ReadWrite'); $fs.SetLength(128MB); $fs.Close()
    & $storepack mkexfat $img 131072 131072 | Out-Null
    foreach ($b in 1, 2, 3, 4) {
        & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Seconds 180 -SdImage $img | Out-Null
        Copy-Item (Join-Path $root 'out\sd.img') $img -Force   # o boot seguinte ve o que este gravou
        $serial[$b] = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
        Copy-Item (Join-Path $root 'out\test-serial.txt') (Join-Path $root "out\test-serial-autorun$b.txt") -Force
    }
} finally { Remove-Item Env:\LEANOS_SD_EXTRA -ErrorAction SilentlyContinue }
$bad = 0
function Trecho($txt, $a, $b) { $m = [regex]::Match($txt, "(?s)$a\r?\n(.*?)$b"); if ($m.Success) { $m.Groups[1].Value } else { $null } }
function Confere($nome, $cond) { if ($cond) { Write-Host "  OK     $nome" } else { Write-Host "  FALHA  $nome"; $script:bad++ } }
$s1 = $serial[1]; $s2 = $serial[2]; $s3 = $serial[3]; $s4 = $serial[4]
Confere 'boot 1: o /autostart abriu o shell' ($s1 -match 'autostart: /bin/sh autorun')
Confere 'boot 1: fase 1' ($s1 -match '==BOOT1==')
$a1 = Trecho $s1 '==AUTO-INI==' '==AUTO-FIM=='
Confere 'boot 1: contagem com Ctrl+C' ($a1 -match 'testes do pacote em 5 s \(Ctrl\+C cancela\)')
Confere 'boot 1: o plano rodou (1/1 sh e RESULTADO plano)' ($a1 -match '1/1 sh' -and $a1 -match 'RESULTADO plano')
Confere 'boot 2: env salvo em /dados/testes/autorun_env.txt (no boot 1 a pasta ainda nao existe)' ($s2 -match '==ENVARQ== \[[A-Z_]+=')
Confere 'boot 1: marcador gravado' ($s1 -match '==MARCA== \[montado:2026-12-0510:00\]')
Confere 'boot 2: fase 2' ($s2 -match '==BOOT2==')
$a2 = Trecho $s2 '==AUTO-INI==' '==AUTO-FIM=='
Confere 'boot 2: NAO repetiu (ja rodaram)' ($a2 -match 'ja rodaram' -and $a2 -notmatch '1/1 sh' -and $a2 -notmatch 'em 5 s')
$sem = Trecho $s2 '==SEM==' '==PARC=='
Confere 'sem_autorun desliga' ($sem -match 'autorun desligado' -and $sem -notmatch 'em 5 s')
$p1 = Trecho $s2 '==PARC==' '==MARCA2'
Confere 'pacote novo roda' ($p1 -match 'testes do pacote em 5 s' -and $p1 -match '1/1 parc')
Confere 'PARCIAL nao grava o marcador' ($s2 -match '==MARCA2== \[montado:2026-12-0510:00\]')
$p2 = Trecho $s2 '==PARC2==' '==OK2=='
Confere 'PARCIAL roda de novo' ($p2 -match '1/1 parc' -and $p2 -notmatch 'ja rodaram')
Confere 'plano OK grava o marcador do pacote novo' ($s2 -match '==MARCA3== \[montado:2026-12-0511:00\]')
$o3 = Trecho $s2 '==OK3==' '==GRANDE=='
$g4 = Trecho $s2 '==GRANDE==' '==MARCA4'
Confere 'plano acima de 1 KiB: o app le inteiro e RODA (1/1 ok, RESULTADO plano OK)' ($g4 -match '1/1 ok' -and $g4 -match 'RESULTADO plano OK 1/1')
Confere 'plano acima de 1 KiB: grava o marcador do pacote (#0199 resolvido)' ($s2 -match '==MARCA4== \[montado:2026-12-0512:00\]')
$v5 = Trecho $s2 '==VAZIO==' '==MARCA5'
Confere 'plano so de comentarios (pacote novo, 13:00): ERRO e NAO grava o marcador' ($v5 -match 'ERRO testes: plano sem nenhuma linha de sessao' -and $s2 -match '==MARCA5== \[montado:2026-12-0512:00\]')
# o limite de 1024 B ficou no sd-stage (o eachline do sh le ate 1023); aqui so confere que a recusa continua no script (NAO roda o sd-stage)
Confere 'sd-stage ainda recusa lista >= 1024 B (checagem presente no script; estatica, nada e gravado)' ((Get-Content (Join-Path $PSScriptRoot 'sd-stage.ps1') -Raw) -match 'if \(\$listaTam -ge 1024\) \{ throw')
# arquivo dos pacotes anteriores (gestora 2026-12-07 10:39): pacote novo move o que sobrou para /dados/testes_arq/p<numero anterior>
Confere 'diario do batimento (/dados/testes/diario.log): uma linha de inicio, a sessao fechada e o RESULTADO do plano' ($s2 -match '==DIARIO== \[1\] \[1\] \[1\]')
Confere 'pacote novo (TESTE2): a sessao sh do TESTE foi para /dados/testes_arq/pteste' ($s2 -match '==ARQ1_SH==' -and $s2 -match '==ARQ1_SAIU==')
Confere 'pacote novo: o log e o env do boot ficam em /dados/testes' ($s2 -match '==ARQ1_FICA==')
Confere 'pacote novo (TESTE3): parc e ok do TESTE2 em /dados/testes_arq/pteste2; o ok do TESTE3 ficou em /dados/testes' ($s2 -match '==ARQ2_OK==' -and $s2 -match '==ARQ2_SAIU==' -and $s2 -match '==ARQ2_ATUAL==')
Confere 'pacote novo registra no autorun.log (linha arquivo:)' ($s2 -match '==ARQLOG== \[[1-9]')
Confere 'depois do OK nao repete' ($o3 -match 'ja rodaram' -and $o3 -notmatch '1/1 ok')
# boot 3: /state/sh.bin no cartao (estado restaurado) + /autostart "sh autorun": o /init.sh roda MESMO assim
Confere 'boot 3: sh autorun com estado restaurado roda o /init.sh' ($s3 -match '==BOOT3==')
$a3 = Trecho $s3 '==AUTO-INI==' '==AUTO-FIM=='
if ($Cheio -gt 0) {
    Confere "boot 3 (estado com $Cheio variaveis a mais): NAO repete o plano" (($a3 -match 'ja rodaram' -or $a3 -match 'ERRO autorun') -and $a3 -notmatch '1/1 ' -and $a3 -notmatch 'em 5 s')
    Confere 'boot 3: o sh avisa a tabela cheia (ERRO visivel)' ($s3 -match 'tabela de variaveis cheia')
} else {
    Confere 'boot 3: nao repete o pacote ja rodado' ($a3 -match 'ja rodaram' -and $a3 -notmatch '1/1 ')
}
# boot 4: /autostart "sh" (sem autorun) com estado restaurado = como abrir pelo menu: o /init.sh NAO roda (comportamento de antes)
Confere 'boot 4: o /autostart abriu o sh sem autorun' ($s4 -match 'autostart: /bin/sh' -and $s4 -notmatch 'autostart: /bin/sh autorun')
Confere 'boot 4: sh sem autorun e com estado nao roda o /init.sh' ($s4 -notmatch '==BOOT' -and $s4 -match 'LeanOS shell')
if ($bad -gt 0) { Write-Host "$bad problema(s) (veja out\test-serial-autorun1..4.txt)"; exit 1 }
Write-Host "Autorun dos testes: ok."
