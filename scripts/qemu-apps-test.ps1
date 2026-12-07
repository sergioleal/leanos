# Teste de todos os apps no QEMU com o D6 simulado (roteiro em src/drivers/deck_d6.rs):
# confere o registro (user/src/registry.rs), roda menu -> calc -> screenshot -> midimon -> shell
# e procura na saida da UART as marcas de cada app. Sai com codigo 1 se algo falhar.
#   .\scripts\qemu-apps-test.ps1                 tudo (demo + reboot + virt)
#   .\scripts\qemu-apps-test.ps1 -Only demo      so o boot com o D6 simulado (apps, shell, fc, estado, gfx, FAT32)
#   .\scripts\qemu-apps-test.ps1 -Only reboot    so o 2o boot com o cartao do ultimo `demo` (estado vindo do /state)
#   .\scripts\qemu-apps-test.ps1 -Only virt      so o teclado sem D6 (F-teclas e Tab) na placa virt
# Rodar so a fase que mudou poupa minutos; antes de commitar, rode tudo.
param(
    [int]$Seconds = 270,
    [ValidateSet('all', 'demo', 'reboot', 'virt')][string]$Only = 'all'
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

& python scripts/make-ui-icons.py --check
if ($LASTEXITCODE -ne 0) { Write-Host "FALHOU: registro de apps"; exit 1 }

# O cartao simulado leva tests\sd\ (INIT.SH e TESTE.SH do shell); o cartao real nunca recebe isso.
$env:LEANOS_SD_EXTRA = Join-Path $root 'tests\sd'
$bad = 0
$menuIcons = (Select-String -Path (Join-Path $root 'user\src\registry.rs') -Pattern '^\s+AppInfo \{').Count + 2
$serial = ''
if ($Only -in 'all', 'demo') {
& (Join-Path $PSScriptRoot 'qemu-test.ps1') -Seconds $Seconds -Features demo_deck | Out-Null
$serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw -ErrorAction Stop

# (descricao, trecho que deve aparecer)
# O menu padrao mostra um icone por app do registro (user/src/registry.rs) + Reiniciar + Desligar.
$bs = [string][char]8   # backspace: o Tab apaga o que foi digitado e escreve o nome completo
$checks = @(
    @("menu: $menuIcons icones",         "STP: $menuIcons imagens"),
    @('calculadora: 15 teclas',        'STP: 15 imagens'),
    @('screenshot: Capturar + Menu',   'STP: 2 imagens'),
    @('monitor MIDI: Pausar/Limpar/Menu', 'STP: 3 imagens'),
    @('shell: so o Menu',              'STP: 1 imagens'),
    @('monitor MIDI pausou',           '-- pausado --'),
    @('screenshot gravou',             'scr0'),
    @('fc: ver arquivo',               'Ver: /'),
    @('fc: copiou',                    'Copiado.'),
    @('fc: moveu (sobrescrevendo)',    'Movido.'),
    @('fc: criou pasta',               'Pasta criada.'),
    @('shell: INIT.SH rodou',            'T-INIT-OK'),
    @('shell: variavel',                 'T-VAR x=42'),
    @('shell: aspas (dupla expande)',    'T-ASPAS dupla=42 simples=$X'),
    @('shell: test e ||',                'T-TEST-OK'),
    @('shell: test -e arquivo',          'T-EXISTE'),
    @('shell: ||',                       'T-OU-OK'),
    @('shell: &&',                       'T-E-OK'),
    @('shell: for (a)',                  'T-FOR a'),
    @('shell: for (c)',                  'T-FOR c'),
    @('shell: source com argumentos',    'T-SCRIPT /teste.sh n=2 a=um b=dois'),
    @('shell: exit em script ($?)',      'T-DEPOIS-SOURCE 7'),
    @('shell: PATH e $#',                'T-PATH /bin 0'),
    @('caixa: test -e /LEIAME.TXT falha', 'T-CAIXA-OK-1'),
    @('caixa: Caixa.txt',                'T-MAIUSC'),
    @('caixa: caixa.txt',                'T-minusc'),
    @('caixa: CAIXA.TXT nao existe',     'T-CAIXA-OK-2'),
    @('nome longo (VFAT)',               'T-LONGO'),
    @('mv dentro da pasta',              'T-MV-OK'),
    @('mv: conteudo no novo nome',       'T-DENTRO'),
    @('cp',                              'T-minusc'),
    @('rm',                              'T-RM-OK'),
    @('rm -r',                           'T-RMR-OK'),
    @('tab: prefixo comum (al -> alfa-)',  "$bs$bs" + 'alfa-'),
    @('tab: o 2o Tab lista as opcoes',     'alfa-dois.txt   alfa-tres.txt   alfa-um.txt'),
    @('tab: nome longo (VFAT) completo',   'zeta-longo-nome-de-arquivo.txt '),
    @('tab: cat do nome longo',            'T-ZETA'),
    @('tab: nome com espaco, escapado',    'arquivo\ com\ espaco.txt '),
    @('tab: cat do nome com espaco',       'T-ESPACO'),
    @('tab: pasta ganha a barra',          "$bs$bs" + 'pasta-x/'),
    @('tab: variavel ($PA -> $PATH)',      "$bs$bs" + 'PATH '),
    @('tab: comando de /bin (mid)',        "$bs$bs$bs" + 'midimon '),
    @('ctrl+c: o kernel mata o programa em primeiro plano', 'Ctrl+C interrompeu o processo'),
    @('ctrl+c imediato: o shell volta ao prompt e ja aceita o comando seguinte', '[eco interrompido]' + [string][char]13 + [string][char]10 + 'leanos:/$   e  c  h  o'),
    @('ctrl+c: o shell avisa e volta ao prompt', '[eco interrompido]'),
    @('redirecao >',                     'T-REDIR'),
    @('redirecao >>',                    'T-APPEND'),
    @('jobs: wait espera o hello',       'terminou (codigo 0)'),
    @('jobs: jobs vazio e continua',     'T-JOBS-FIM'),
    @('date: acerta o relogio',          '2030-05-06 07:08:'),
    @('fc lote: copiou 2 marcados',     'Copiados 2 itens.'),
    @('fc lote: moveu 1 marcado',       'Movido 1 item.'),
    @('fc lote: apagou 3 marcados',     'Apagados 3 itens.'),
    @('fc lote: barra de progresso',    '[1/2] Copiando'),
    @('fc: apagou',                    'Apagado.'),
    @('estado: calc guardou',          '[state] calc:'),
    @('estado: calc restaurou da RAM', 'restaurados da RAM'),
    @('estado: fc guardou e restaurou', '[state] fc:'),
    @('estado: gravado no cartao',     'estado(s) gravados no cartao'),
    @('gfx: biblioteca carregada',     '[shlib] gfx: carregada'),
    @('gfx: mapeada no app',           '[shlib] gfx: mapeada no processo'),
    @('gfx: app entrou no modo grafico', '[gfxdemo] modo grafico'),
    @('gfx: redesenho parcial (retangulos sujos)', 'redesenho parcial'),
    @('gfx: redesenho tela cheia', 'redesenho tela cheia'),
    @('gfx: bench da escrita na tela', '[gfxdemo] BENCH tela')
)
foreach ($c in $checks) {
    if ($serial.Contains($c[1])) { Write-Host ("  ok     " + $c[0]) }
    else { Write-Host ("  FALTA  " + $c[0] + "  (esperado: " + $c[1] + ")"); $bad++ }
}
foreach ($errado in 'T-CAIXA-ERRADA-1', 'T-CAIXA-ERRADA-2', 'T-MV-ERRADO', 'T-RM-ERRADO', 'T-RMR-ERRADO', 'T-TEST-FALHOU') { if ($serial.Contains($errado)) { Write-Host "  FALHA  $errado"; $bad++ } }
if ($serial.Contains('T-NUNCA-DEVE-APARECER')) { Write-Host "  FALHA  exit nao parou o script"; $bad++ }
$nh = ([regex]::Matches($serial, '\r?\nhist-um\r?\n')).Count
if ($nh -ge 3) { Write-Host "  ok     historico: echo + !! + !ec deram $nh linhas hist-um" } else { Write-Host "  FALHA  historico: esperava >=3 linhas hist-um (echo, !!, !ec), vieram $nh"; $bad++ }
if ($serial -match 'ERRO:') { Write-Host "  FALHA  mensagem de erro do File Commander"; $bad++ }
if ($serial -match 'panic') { Write-Host "  FALHA  panic na saida"; $bad++ }
# O File Commander reaberto volta onde estava: com o visualizador aberto no mesmo arquivo.
$m = [regex]::Matches($serial, '\[state\] fc: \d+ bytes restaurados')
$i = if ($m.Count -gt 0) { $m[$m.Count - 1].Index } else { -1 }
if ($i -ge 0 -and $serial.Substring($i, [Math]::Min(4000, $serial.Length - $i)).Contains('Ver: /bin/')) { Write-Host "  ok     estado: fc reabriu com o visualizador aberto" }
else { Write-Host "  FALTA  estado: fc reabriu com o visualizador aberto"; $bad++ }
# A tela final do primeiro boot e a do gfxdemo (modo grafico): confere pixels do desenho.
Copy-Item (Join-Path $root 'out\test-serial.txt') (Join-Path $root 'out\test-serial-apps.txt') -Force
$screen1 = Join-Path $root 'out\test-screen-apps.png'
Copy-Item (Join-Path $root 'out\test-screen.png') $screen1 -Force
& python scripts/check-gfx-screen.py $screen1
if ($LASTEXITCODE -ne 0) { Write-Host "  FALHA  tela do modo grafico"; $bad++ }
# Todo app que abre tem de voltar ao menu: depois do fc o menu reaparece (>= 6 telas de menu: inicial + volta de calc, shot, midimon, shell e fc).
$menus = ([regex]::Matches($serial, "STP: $menuIcons imagens")).Count
if ($menus -lt 6) { Write-Host "  FALTA  voltas ao menu: $menus (esperado >= 6)"; $bad++ } else { Write-Host "  ok     voltas ao menu: $menus" }
}
# Segundo boot com o MESMO cartao: o estado gravado em /STATE volta do cartao (sem a RAM).
if ($Only -in 'all', 'reboot') {
$boot1 = Join-Path ([IO.Path]::GetTempPath()) 'leanos-boot1.img'
Copy-Item (Join-Path $root 'out\sd.img') $boot1 -Force
& (Join-Path $PSScriptRoot 'qemu-test.ps1') -Seconds 14 -Features demo_deck -SdImage $boot1 | Out-Null
$serial2 = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw -ErrorAction Stop
if ($serial2 -match '\[state\] calc: \d+ bytes restaurados do cartao') { Write-Host "  ok     estado: calc voltou do cartao depois do reboot" }
else { Write-Host "  FALTA  estado: calc voltou do cartao depois do reboot"; $bad++ }
}
if ($Only -in 'all', 'demo', 'reboot') {
# O cartao simulado tem de continuar um FAT32 sem defeitos depois das operacoes do File Commander.
& python scripts/fat-check.py (Join-Path $root 'out\sd.img') --dates | Tee-Object -Variable fatout
if (-not ($fatout -match 'DATA /datado.txt 2030-05-06 07:0')) { Write-Host "  FALTA  data do FAT: /datado.txt deveria ter 2030-05-06 07:0x"; $bad++ } else { Write-Host "  ok     data do FAT: arquivo novo com a hora do relogio" }
if ($LASTEXITCODE -ne 0) { Write-Host "  FALHA  FAT32 do cartao simulado"; $bad++ }
}
if ($Only -in 'all', 'virt') {
# Teclado SEM D6 (placa virt, teclado USB): as F-teclas valem como as teclas do D6 de mesmo numero.
# F6 = tecla 6 do menu (File Commander) e Shift+F3 = tecla 15 (Menu) volta ao menu.
& (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Seconds 24 -Monitor @{ 8 = 'sendkey f6'; 18 = 'sendkey shift-f3' } | Out-Null
$serial3 = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw -ErrorAction Stop
if ($serial3.Contains('LeanOS File Commander')) { Write-Host "  ok     teclado: F6 abriu o File Commander (tecla 6 do D6)" }
else { Write-Host "  FALTA  teclado: F6 abriu o File Commander"; $bad++ }
$m3 = ([regex]::Matches($serial3, 'LeanOS - menu inicial')).Count
if ($m3 -ge 2) { Write-Host "  ok     teclado: Shift+F3 voltou ao menu (tecla 15 = Menu)" }
else { Write-Host "  FALTA  teclado: Shift+F3 voltou ao menu ($m3 telas de menu)"; $bad++ }
# Tab completa no shell (placa virt, teclado USB): '4' abre o shell (tecla 4 do menu).
#   mid<Tab> -> midimon;  c<Tab><Tab> -> lista;  ls /b<Tab> -> ls /BIN/
$bs = [string][char]8
& (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Seconds 30 -Keys '4','m','i','d','tab','ctrl-c','c','tab','tab','ctrl-c','l','s','spc','slash','b','tab','ctrl-c','e','h','o','left','left','c','end','spc','t','minus','m','e','i','o','minus','o','k','ret' | Out-Null
$serial4 = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw -ErrorAction Stop
if ($serial4.Contains(($bs * 3) + 'midimon ')) { Write-Host "  ok     shell: Tab completa o comando (mid -> midimon)" }
else { Write-Host "  FALTA  shell: Tab completa o comando"; $bad++ }
if ($serial4.Contains('cat             cd')) { Write-Host "  ok     shell: Tab Tab lista as opcoes" }
else { Write-Host "  FALTA  shell: Tab Tab lista as opcoes"; $bad++ }
if ($serial4.Contains($bs + 'bin/')) { Write-Host "  ok     shell: Tab completa caminho (/b -> /bin/)" }
else { Write-Host "  FALTA  shell: Tab completa caminho"; $bad++ }
if ($serial4 -match ('\r?\nt-meio-ok\r?\nleanos:')) { Write-Host "  ok     shell: edicao no meio da linha (eho + c + end -> echo)" }
else { Write-Host "  FALTA  shell: edicao no meio da linha"; $bad++ }
# O cursor da linha: o console nao tem cursor proprio, o shell desenha a celula sob ele em video reverso
# (SO + caractere + SI + cursor-esquerda). No fim da linha e um bloco (espaco); no meio, a letra sob ele.
$so = [string][char]14; $si = [string][char]15; $cl = [string][char]16
if ($serial4.Contains($so + ' ' + $si + $cl)) { Write-Host "  ok     shell: cursor visivel no fim da linha" }
else { Write-Host "  FALTA  shell: cursor visivel no fim da linha"; $bad++ }
if ($serial4.Contains($so + 'h' + $si + $cl)) { Write-Host "  ok     shell: cursor visivel no meio da linha (sobre o h)" }
else { Write-Host "  FALTA  shell: cursor visivel no meio da linha"; $bad++ }
}
Remove-Item Env:\LEANOS_SD_EXTRA -ErrorAction SilentlyContinue
if ($bad -gt 0) { Write-Host "$bad problema(s). Veja out\test-serial.txt"; exit 1 }
Write-Host "Todos os apps passaram."
