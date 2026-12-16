# Monta a "imagem local" do cartao: out\sdroot\ e uma copia exata do que o LeanOS poe na
# particao FAT do cartao SD (config.txt, leanos.img, bin\, modelos .nbn, leiame.txt), mais
# o MANIFEST.txt (tamanho, SHA-256 e caminho de cada arquivo, e o commit de origem).
# Nada aqui toca o cartao: o sd-install.ps1 so sincroniza esta pasta com ele.
#
#   .\scripts\sd-stage.ps1           monta a partir do que ja esta compilado
#   .\scripts\sd-stage.ps1 -Build    roda scripts\build.ps1 (pi500) antes
#   .\scripts\sd-stage.ps1 -Build -Rig      tambem compila o KERNEL-RIG e poe leanos-rig.img + config-rig.txt + config-normal.txt
#   .\scripts\sd-stage.ps1 -Build -BootRig  idem, e o config.txt ja aponta para o kernel-rig (docs/RIG_KERNEL.md)
#   .\scripts\sd-stage.ps1 -Build -Plano update   pacote PROPRIO de uma sessao: o plano da rodada (/testes/lista.txt) vem de
#                                                 sdcard\planos\update.txt, em vez de sdcard\files\testes\lista.txt
#                                                 (o plano da campanha de audio fica intacto)
#
# Pode abrir out\sdroot no Explorer para conferir o que vai para o cartao.
param([switch]$Build, [switch]$Rig, [switch]$BootRig, [string]$Plano = '', [switch]$SemLayout)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$stage = Join-Path $root 'out\sdroot'

# Uma sessao por vez mexe na imagem local (varias sessoes trabalham neste repositorio).
$lock = New-Object System.Threading.Mutex($false, 'Global\LeanOSSdroot')
if (-not $lock.WaitOne(120000)) { throw 'outra sessao esta mexendo em out\sdroot ha mais de 2 min' }
try {

# Layout do estudio D6 (exportado por sd-run -Step stage): APPS.TXT decide quais programas vao ao
# kernel e ao cartao; o menu sai do LAYOUT.TXT, embutido no leanos.img. Sem a pasta, vale tudo.
# O DECK e gerado (fora do git): um worktree limpo nao o tem. Ordem: (1) exporta de novo do estudio D6
# (C:\tmp\d6\exportar-leanos.py le d6-layout.json, nao precisa do estudio aberto); (2) senao o DECK do checkout
# principal; (3) senao FALHA: nunca monta um pacote GENERICO (todos os apps, menu padrao) sem que se peca -SemLayout.
$deckDir = Join-Path $root 'sdcard\files\DECK'
$deckOrigem = ''
$exportador = if ($env:LEANOS_EXPORTADOR) { $env:LEANOS_EXPORTADOR } else { 'C:\tmp\d6\exportar-leanos.py' }   # a variavel so existe para testar o plano B
if (Test-Path $exportador) {
    & python $exportador --out $deckDir
    if ($LASTEXITCODE -ne 0) { throw 'exportar-leanos.py falhou (layout do estudio D6 nao exportado)' }
    $deckOrigem = 'estudio D6 (exportado agora)'
} else {
    $comum = (& git -C $root rev-parse --git-common-dir 2>$null)
    $comumAbs = if (-not $comum) { '' } elseif ([IO.Path]::IsPathRooted($comum)) { $comum } else { [IO.Path]::GetFullPath((Join-Path $root $comum)) }   # o git devolve absoluto num worktree
    $principal = if ($comumAbs) { Split-Path -Parent $comumAbs.TrimEnd('\', '/') } else { '' }
    $deckPrincipal = if ($principal) { Join-Path $principal 'sdcard\files\DECK' } else { '' }
    if ($deckPrincipal -and (Test-Path (Join-Path $deckPrincipal 'LAYOUT.TXT')) -and ($deckPrincipal -ne $deckDir)) {
        if (Test-Path $deckDir) { Remove-Item $deckDir -Recurse -Force }
        New-Item -ItemType Directory -Force $deckDir | Out-Null
        Copy-Item (Join-Path $deckPrincipal '*') $deckDir -Force
        $idade = [int]((Get-Date) - (Get-Item (Join-Path $deckPrincipal 'LAYOUT.TXT')).LastWriteTime).TotalMinutes
        $deckOrigem = 'copia do checkout principal (' + $principal + '), exportada ha ' + $idade + ' min: se o estudio mudou depois, rode sd-run -Step stage no principal'
    } elseif (Test-Path (Join-Path $deckDir 'LAYOUT.TXT')) {
        $deckOrigem = 'sdcard\files\DECK local (pode estar velho)'
    }
}
if ($SemLayout) { Remove-Item $deckDir -Recurse -Force -ErrorAction SilentlyContinue; $deckOrigem = '' }
$useDeck = Test-Path (Join-Path $deckDir 'LAYOUT.TXT')
if (-not $useDeck -and -not $SemLayout) {
    throw 'sem layout do estudio D6 (sdcard\files\DECK nao existe aqui nem no checkout principal e C:\tmp\d6\exportar-leanos.py nao foi achado): o pacote sairia GENERICO (todos os apps, menu padrao). Corrija o acesso ao estudio ou use -SemLayout de proposito.'
}
if ($useDeck) { Write-Host ('Layout do estudio D6: ' + $deckOrigem) } else { Write-Host '*** ATENCAO: pacote GENERICO (-SemLayout): todos os apps e menu padrao ***' }
if ($useDeck -and -not $Build) { Write-Host 'AVISO: ha layout do estudio, mas sem -Build o leanos.img atual nao o reflete.' }

# Apps dos testes do plano (apps.txt por sessao): entram em APPS.TXT mesmo fora das teclas do Menu, antes do build (o kernel filtra por ele).
if ($useDeck -and (Test-Path (Join-Path $deckDir 'APPS.TXT'))) {
    . (Join-Path $PSScriptRoot 'programs.ps1')
    $extraTest = @(Merge-TestApps (Join-Path $deckDir 'APPS.TXT') @(Get-TestApps $root $Plano))
    if ($extraTest.Count -gt 0) { Write-Host ('Apps so dos testes do plano: ' + ($extraTest -join ', ')) }
}

# Kernel EXPERIMENTAL de um plano (sdcard\planos\<plano>.features.txt = features do Cargo, ex. exp_ablacao): so o -Build do plano que pede.
# Sem esse arquivo nada muda (kernel padrao). Plano de bloqueios, fase 2 (docs/PLANO_MEDIDA_BLOQUEIO.md).
$featHash = @{}
if ($Plano) {
    $featArq = Join-Path $root ('sdcard\planos\' + $Plano + '.features.txt')
    if (Test-Path $featArq) {
        $feats = @((Get-Content $featArq -Raw) -split '[,\s]+' | Where-Object { $_ -and -not $_.StartsWith('#') })
        if ($feats.Count -gt 0) { $featHash['Features'] = $feats; Write-Host ('*** KERNEL EXPERIMENTAL: features ' + ($feats -join ',') + ' (plano ' + $Plano + '); NAO e o kernel padrao ***') }
    }
}
if ($Build) {
    if ($useDeck) { & (Join-Path $PSScriptRoot 'build.ps1') -Board pi500 -Deck $deckDir @featHash }
    else { & (Join-Path $PSScriptRoot 'build.ps1') -Board pi500 @featHash }
    if ($LASTEXITCODE -ne 0 -and $null -ne $LASTEXITCODE) { throw 'build.ps1 falhou' }
    & (Join-Path $PSScriptRoot 'build-plugins.ps1')   # plugins LOPS -> out\plugins\*.plg
    if ($Rig -or $BootRig) {
        if ($useDeck) { & (Join-Path $PSScriptRoot 'build.ps1') -Board pi500 -Rig -Deck $deckDir }
        else { & (Join-Path $PSScriptRoot 'build.ps1') -Board pi500 -Rig }
        if ($LASTEXITCODE -ne 0 -and $null -ne $LASTEXITCODE) { throw 'build.ps1 -Rig falhou' }
    }
}

$img = Join-Path $root 'out\leanos.img'
$userDir = Join-Path $root 'target\user\aarch64-unknown-none-softfloat\release'
if (-not (Test-Path $img)) { throw 'out\leanos.img nao existe: rode .\scripts\sd-stage.ps1 -Build' }
. (Join-Path $PSScriptRoot 'programs.ps1')
. (Join-Path $PSScriptRoot 'historico.ps1')   # historico dos pacotes (historico\HISTORICO.md)

# Recria a pasta do zero, para nao sobrar arquivo antigo.
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Force (Join-Path $stage 'bin') | Out-Null   # minuscula: o kernel distingue a caixa (/bin != /BIN)

Copy-Item (Join-Path $root 'sdcard\config.txt') (Join-Path $stage 'config.txt')
# KERNEL-RIG: segunda imagem no cartao. config-normal.txt e config-rig.txt escolhem o kernel; config.txt e um deles.
# Para alternar sem recompilar: no Windows, copie config-rig.txt ou config-normal.txt por cima de config.txt.
$rigImg = Join-Path $root 'out\leanos-rig.img'
if (($Rig -or $BootRig) -and (Test-Path $rigImg)) {
    Copy-Item $rigImg (Join-Path $stage 'leanos-rig.img')
    $cfgNormal = [IO.File]::ReadAllText((Join-Path $root 'sdcard\config.txt'))
    $cfgRig = $cfgNormal.Replace('kernel=leanos.img', 'kernel=leanos-rig.img')
    $u8 = New-Object System.Text.UTF8Encoding($false)
    [IO.File]::WriteAllText((Join-Path $stage 'config-normal.txt'), $cfgNormal, $u8)
    [IO.File]::WriteAllText((Join-Path $stage 'config-rig.txt'), $cfgRig, $u8)
    if ($BootRig) { [IO.File]::WriteAllText((Join-Path $stage 'config.txt'), $cfgRig, $u8) }
    Write-Host ('KERNEL-RIG no cartao: leanos-rig.img; config.txt aponta para ' + $(if ($BootRig) { 'o kernel-rig' } else { 'o kernel normal' }))
} elseif ($Rig -or $BootRig) { throw 'out\leanos-rig.img nao existe: rode .\scripts\sd-stage.ps1 -Build -Rig' }
Copy-Item $img (Join-Path $stage 'leanos.img')
$apps = Get-ProgramNames
if ($useDeck -and (Test-Path (Join-Path $deckDir 'APPS.TXT'))) {
    $want = @(Get-Content (Join-Path $deckDir 'APPS.TXT') | ForEach-Object { $_.Trim().ToUpper() } | Where-Object { $_ -and -not $_.StartsWith('#') })
    $missing = @($want | Where-Object { $_ -ne 'HOME' -and ($apps | ForEach-Object { $_.ToUpper() }) -notcontains $_ })
    if ($missing.Count -gt 0) { throw "APPS.TXT lista programas que nao existem em user/src/bin: $($missing -join ', ')" }
    $apps = @($apps | Where-Object { $_ -eq 'home' -or $want -contains $_.ToUpper() })
    Write-Host ("Apps no cartao (so os das teclas do estudio): " + (($apps | ForEach-Object { $_.ToLower() }) -join ', '))
}
foreach ($p in $apps) {
    $src = Join-Path $userDir $p
    if (-not (Test-Path $src)) { throw "programa nao compilado: $src (rode com -Build)" }
    Copy-Item $src (Join-Path $stage ('bin\' + $p))
}
# Bibliotecas compartilhadas: so vao ao cartao (LIB\) se algum app escolhido declara "//@ usa: <nome>".
$libs = @(Get-ProgramLibs $apps)
if ($libs.Count -gt 0) {
    New-Item -ItemType Directory -Force (Join-Path $stage 'lib') | Out-Null
    foreach ($l in $libs) {
        $src = Join-Path $userDir $l
        if (-not (Test-Path $src)) { throw "biblioteca nao compilada: $src (rode com -Build)" }
        Copy-Item $src (Join-Path $stage ('lib\' + $l))
    }
    Write-Host ("Bibliotecas no cartao (usadas pelos apps escolhidos): " + (($libs | ForEach-Object { $_.ToLower() }) -join ', '))
}
# Modelos NAM convertidos (models\nam\*.nbn, fora do git): viram /mesa.nbn etc.
foreach ($m in Get-ChildItem (Join-Path $root 'models\nam') -Filter '*.nbn' -ErrorAction SilentlyContinue) {
    Copy-Item $m.FullName (Join-Path $stage $m.Name.ToLower())
}
# IRs convertidas (models\ir\*.nbi, fora do git, licenca T3K): viram /cab.nbi, /room.nbi etc.
foreach ($m in Get-ChildItem (Join-Path $root 'models\ir') -Filter '*.nbi' -ErrorAction SilentlyContinue) {
    Copy-Item $m.FullName (Join-Path $stage $m.Name.ToLower())
}
# Plugins LOPS (out\plugins\*.plg, gerados por build-plugins.ps1): vao para /plugins no cartao.
$plgDir = Join-Path $root 'out\plugins'
$plgs = @(Get-ChildItem $plgDir -Filter '*.plg' -ErrorAction SilentlyContinue)
if ($plgs.Count -gt 0) {
    New-Item -ItemType Directory -Force (Join-Path $stage 'plugins') | Out-Null
    foreach ($m in $plgs) { Copy-Item $m.FullName (Join-Path $stage ('plugins\' + $m.Name.ToLower())) }
    Write-Host ("Plugins LOPS no cartao: " + (($plgs | ForEach-Object { $_.Name }) -join ', '))
}
# Arquivos extras para o cartao (dados de teste, etc.): tudo de sdcard\files\ vai para a raiz.
$extra = Join-Path $root 'sdcard\files'
if (Test-Path $extra) { Copy-Item (Join-Path $extra '*') $stage -Recurse -Force }
# ~\.leanos\update.cfg.cartao (FORA de qualquer repo): o update.cfg do CARTAO com o canal privado de teste (url= com prefixo secreto, auto=on,
# retorno=on). Vira /update.cfg na imagem; nunca entra no git nem no manifesto do pacote (update.cfg esta fora da lista do sistema).
$cfgCartao = Join-Path $env:USERPROFILE '.leanos\update.cfg.cartao'
if (Test-Path $cfgCartao) { Copy-Item $cfgCartao (Join-Path $stage 'update.cfg') -Force; Write-Host 'update.cfg do cartao: ~\.leanos\update.cfg.cartao (canal privado de teste, auto=on)' }
# Pacote proprio de uma sessao (-Plano nome): troca so o plano da rodada; o resto da imagem e o de sempre.
if ($Plano) {
    $planoSrc = Join-Path $root ('sdcard\planos\' + $Plano + '.txt')
    if (-not (Test-Path $planoSrc)) { throw "plano '$Plano' nao existe: $planoSrc" }
    Copy-Item $planoSrc (Join-Path $stage 'testes\lista.txt') -Force
    Write-Host "Plano da rodada: sdcard\planos\$Plano.txt (pacote proprio)"
    # config.txt proprio do plano (sdcard\planos\<plano>.config.txt), p.ex. o do A/B com `include slot.txt` (docs/UPDATE.md)
    $planoCfg = Join-Path $root ('sdcard\planos\' + $Plano + '.config.txt')
    if (Test-Path $planoCfg) { Copy-Item $planoCfg (Join-Path $stage 'config.txt') -Force; Write-Host "config.txt do plano: sdcard\planos\$Plano.config.txt" }
}
# O plano da rodada e lido pelo `eachline` do sh, que le ate 1 KiB (1023 bytes); maior = nada roda (#0199: 1490 bytes, o autorun
# nao rodou nenhuma sessao). Nao monta: encurte os comentarios do plano.
$listaTam = (Get-Item (Join-Path $stage 'testes\lista.txt')).Length
if ($listaTam -ge 1024) { throw "plano da rodada (testes\lista.txt) com $listaTam bytes: o eachline do sh le ate 1023; encurte os comentarios" }
# Pacote de demonstracao do rig (sdcard\files\rig\rig.txt, ja copiado acima): recebe os modelos e IRs
# convertidos que ele cita (models\ nao vai ao git).
$rigDir = Join-Path $stage 'rig'
if (Test-Path (Join-Path $rigDir 'rig.txt')) {
    foreach ($pair in @(@('models\nam\mesa.nbn', 'models'), @('models\ir\cab.nbi', 'ir'), @('models\ir\room.nbi', 'ir'))) {
        $src = Join-Path $root $pair[0]
        if (Test-Path $src) {
            New-Item -ItemType Directory -Force (Join-Path $rigDir $pair[1]) | Out-Null
            Copy-Item $src (Join-Path $rigDir (Join-Path $pair[1] (Split-Path $src -Leaf).ToLower()))
        }
    }
}
# O layout do estudio (DECK) ja esta dentro do leanos.img: nao vai ao cartao.
Remove-Item (Join-Path $stage 'DECK') -Recurse -Force -ErrorAction SilentlyContinue
Set-Content (Join-Path $stage 'leiame.txt') 'Ola! Este arquivo foi lido do cartao SD pelo LeanOS no Raspberry Pi 500.' -Encoding ascii

# O kernel distingue a caixa (/bin != /BIN) e o Windows mantem a caixa de quem criou a pasta primeiro:
# confere que as pastas do sistema ficaram em minusculas na imagem (senao o cartao teria /BIN e nao /bin).
foreach ($want in 'bin', 'lib', 'plugins') {
    $dir = Get-ChildItem $stage -Directory -Force | Where-Object { $_.Name -ieq $want } | Select-Object -First 1
    if ($dir -and $dir.Name -cne $want) { throw "pasta '$($dir.Name)' na imagem local deveria se chamar '$want' (o kernel distingue a caixa)" }
}

# Manifesto: o que esta na imagem local e de que commit saiu.
$commit = (& git -C $root rev-parse --short HEAD 2>$null)
$dirty = if ((& git -C $root status --porcelain 2>$null)) { ' (com alteracoes nao commitadas)' } else { '' }
# pacote.txt vai para o cartao: o proprio cartao diz que pacote ele tem (/pacote.txt).
$pkgId = Get-NextPackageId $root
Set-Content (Join-Path $stage 'pacote.txt') @(
    "pacote #$($pkgId.Substring(1))",
    "montado: $(Get-Date -Format 'yyyy-MM-dd HH:mm')",
    "commit: $commit$dirty",
    ("layout: " + $(if ($useDeck) { 'estudio D6 (LAYOUT.TXT ' + (Get-FileHash (Join-Path $deckDir 'LAYOUT.TXT') -Algorithm SHA256).Hash.ToLower().Substring(0, 8) + ')' } else { 'GENERICO (todos os apps, menu padrao)' })),
    ("apps: " + (($apps | ForEach-Object { $_.ToLower() }) -join ', '))
) -Encoding ascii
$lines = @("# imagem local do cartao LeanOS - commit $commit$dirty - $(Get-Date -Format 'yyyy-MM-dd HH:mm')")
$files = Get-ChildItem $stage -Recurse -File | Where-Object { $_.Name -ne 'MANIFEST.txt' } | Sort-Object FullName
foreach ($f in $files) {
    $rel = $f.FullName.Substring($stage.Length + 1)
    $h = (Get-FileHash $f.FullName -Algorithm SHA256).Hash.ToLower()
    $lines += ('{0,9}  {1}  {2}' -f $f.Length, $h.Substring(0, 16), $rel)
}
Set-Content (Join-Path $stage 'MANIFEST.txt') $lines -Encoding ascii
Write-PackageHistory $root $stage $pkgId @($apps | ForEach-Object { $_.ToLower() }) $useDeck

$total = ($files | Measure-Object Length -Sum).Sum
Write-Host ("Pacote #{4}: imagem local pronta em out\sdroot ({0} arquivos, {1:N0} bytes, commit {2}{3}). Historico: historico\HISTORICO.md" -f $files.Count, $total, $commit, $dirty, $pkgId.Substring(1))
Write-Host 'Para gravar no cartao: .\scripts\sd-install.ps1 -Drive D:  (use -DryRun para so ver o que mudaria)'
} finally { $lock.ReleaseMutex() }
