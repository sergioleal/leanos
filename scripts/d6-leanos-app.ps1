# Poe um app (ou todos) numa tecla do perfil LeanOS do estudio D6, SEM abrir o estudio.
# Serve para as sessoes que precisam de um app no pacote (so entram no kernel e no cartao os apps que estao
# numa tecla; veja user/APPS.md e docs/TESTES.md, regra 6).
#
#   .\scripts\d6-leanos-app.ps1 -App rdbench                  poe na primeira tecla livre das paginas 'Testes'
#   .\scripts\d6-leanos-app.ps1 -App rdbench -Rotulo "Leitura"  (rotulo opcional; padrao: o de user\app_icons.txt)
#   .\scripts\d6-leanos-app.ps1 -Todos                         todos os apps de user\src\bin (menos o home)
#   .\scripts\d6-leanos-app.ps1 -App rdbench -DryRun           so mostra o que faria
#
# Seguranca:
#   - SO mexe no perfil chamado exatamente 'LeanOS'. Os outros perfis (ex.: 'Sergio', que controla o D6 do
#     Windows) nunca sao alterados: o script confere antes de salvar e falha se o perfil LeanOS nao existir.
#   - Mutex Global\LeanOSD6Layout (uma sessao por vez) e backup d6-layout.bak-AAAAMMDD-HHMMSS.json antes de
#     mudar (ficam os 20 mais recentes).
#   - Idempotente: app que ja esta numa pagina 'Testes' nao muda nada (e nao faz backup).
#   - Com o estudio aberto o script passa por ele (API com a revisao do layout: o estudio acompanha sozinho e
#     nenhuma aba antiga sobrescreve); com o estudio fechado edita d6-layout.json direto.
#   - Nao grava no cartao. Depois de acrescentar, o proximo Montar imagem (sd-stage) inclui o app no pacote.
#
# Paginas: 'Testes', 'Testes 2', ... (13 apps por pagina: teclas 2 a 14; tecla 1 = Menu; tecla 15 = proxima
# pagina). A pagina 'Menu' ganha uma tecla 'Testes' que leva a elas.
param(
    [string]$App,
    [string]$Rotulo,
    [switch]$Todos,
    [string]$Pagina = 'Testes',
    [string]$StudioDir = 'C:\tmp\d6',
    [int]$Porta = 8766,
    [switch]$DryRun
)
$ErrorActionPreference = 'Stop'
if (-not $Todos -and -not $App) { throw 'informe -App <nome> ou -Todos' }
if ($Todos -and $App) { throw 'use -App <nome> OU -Todos, nao os dois' }

$root = Split-Path -Parent $PSScriptRoot
$binDir = Join-Path $root 'user\src\bin'
$iconsFile = Join-Path $root 'user\app_icons.txt'
$layoutFile = Join-Path $StudioDir 'd6-layout.json'
$perfilNome = 'LeanOS'
$apiUrl = "http://127.0.0.1:$Porta/api/layout"

# ---------------------------------------------------------------- apps e icones (user\app_icons.txt)
function Get-AppIcons {
    $m = @{}
    if (-not (Test-Path $iconsFile)) { throw "nao achei $iconsFile" }
    foreach ($line in Get-Content $iconsFile -Encoding UTF8) {
        $f = $line.Split('|')
        if ($line.Trim().StartsWith('#') -or $f.Count -lt 4) { continue }
        if ($f[0].Trim() -and $f[1].Trim() -and $f[2].Trim()) {
            $bg = if ($f[3].Trim()) { $f[3].Trim() } else { '#2b2f38' }
            $m[$f[0].Trim().ToLower()] = @{ icon = $f[1].Trim(); label = $f[2].Trim(); bg = $bg }
        }
    }
    $m
}

function Get-AllApps {
    @(Get-ChildItem $binDir -Filter '*.rs' | ForEach-Object { $_.BaseName } | Where-Object { $_ -ne 'home' } | Sort-Object)
}

# ---------------------------------------------------------------- leitura e gravacao do layout
function Read-Layout {
    try {
        $wc = New-Object System.Net.WebClient
        $wc.Encoding = [System.Text.Encoding]::UTF8
        $r = $wc.DownloadString($apiUrl) | ConvertFrom-Json
        if ($r.layout -and $null -ne $r.rev) { return @{ Layout = $r.layout; Rev = [int]$r.rev; ViaApi = $true } }
    } catch { }
    if (-not (Test-Path $layoutFile)) { throw "nao achei o layout do estudio ($layoutFile) e o estudio nao responde em $apiUrl" }
    @{ Layout = (Get-Content $layoutFile -Raw -Encoding UTF8 | ConvertFrom-Json); Rev = $null; ViaApi = $false }
}

function Backup-Layout {
    if (-not (Test-Path $layoutFile)) { return $null }
    $bak = Join-Path $StudioDir ('d6-layout.bak-' + (Get-Date -Format 'yyyyMMdd-HHmmss') + '.json')
    Copy-Item $layoutFile $bak
    Get-ChildItem $StudioDir -Filter 'd6-layout.bak-*.json' | Sort-Object Name -Descending | Select-Object -Skip 20 | Remove-Item -Force
    $bak
}

# Devolve $true se salvou; $false se o estudio recusou (409: o layout mudou no meio do caminho).
function Save-Layout($state) {
    if ($state.ViaApi) {
        $body = @{ layout = $state.Layout; rev = $state.Rev } | ConvertTo-Json -Depth 30 -Compress
        $wc = New-Object System.Net.WebClient
        $wc.Headers.Add('Content-Type', 'application/json')
        try {
            [void]$wc.UploadData($apiUrl, 'POST', [System.Text.Encoding]::UTF8.GetBytes($body))
            return $true
        } catch [System.Net.WebException] {
            if ($_.Exception.Response -and [int]$_.Exception.Response.StatusCode -eq 409) { return $false }
            throw
        }
    }
    $json = $state.Layout | ConvertTo-Json -Depth 30
    $tmp = $layoutFile + '.tmp'
    [System.IO.File]::WriteAllText($tmp, $json, (New-Object System.Text.UTF8Encoding($false)))
    Move-Item $tmp $layoutFile -Force
    $true
}

# ---------------------------------------------------------------- edicao do perfil LeanOS (so ele)
function New-Key($icon, $label, $bg, $type, $value) {
    [pscustomobject]@{ icon = $icon; label = $label; bg = $bg; fg = '#ffffff'; type = $type; value = $value; proc = ''; note = '' }
}

function New-TestPage($name) {
    # [object[]]::new e nao New-Object: o PowerShell 5.1 serializa o array do New-Object como {"value":[...]}
    $keys = [object[]]::new(15)
    [pscustomobject]@{ name = $name; keys = $keys }
}

# Confere o JSON que seria gravado: todas as paginas do LeanOS com 15 teclas em lista (e nao em objeto).
function Test-Shape($layout) {
    $rt = $layout | ConvertTo-Json -Depth 30 -Compress | ConvertFrom-Json
    $p = @($rt.profiles | Where-Object { $_.name -ceq $perfilNome })[0]
    foreach ($pg in $p.pages) {
        if (-not ($pg.keys -is [System.Array]) -or $pg.keys.Count -ne 15) { throw "ERRO INTERNO: a pagina '$($pg.name)' sairia malformada no JSON; nada foi gravado" }
    }
}

function Get-OthersJson($layout) {
    ($layout.profiles | Where-Object { $_.name -cne $perfilNome } | ConvertTo-Json -Depth 30 -Compress)
}

function Get-TestPages($profile) {
    $esc = [regex]::Escape($Pagina)
    @($profile.pages | Where-Object { $_.name -ceq $Pagina -or $_.name -cmatch ("^$esc \d+$") })
}

# Poe as teclas de navegacao: Menu (tecla 1) e proxima pagina (tecla 15) em cada pagina de testes, e a tecla
# 'Testes' na pagina Menu. So preenche o que esta vazio ou e a propria navegacao (nunca apaga o trabalho do usuario).
function Update-Navigation($profile) {
    $pages = @(Get-TestPages $profile)
    if ($pages.Count -eq 0) { return }
    $menu = @($profile.pages | Where-Object { $_.name -ceq 'Menu' })[0]
    if (-not $menu) { $menu = $profile.pages[0] }
    foreach ($p in $pages) {
        if ($null -eq $p.keys[0]) { $p.keys[0] = New-Key ([char]::ConvertFromUtf32(0x1F3E0)) 'Menu' '#2b2f38' 'page' $menu.name }
    }
    for ($i = 0; $i -lt $pages.Count; $i++) {
        $k = $pages[$i].keys[14]
        $isNav = ($null -ne $k) -and $k.type -eq 'page' -and $k.label -ceq 'Proxima'
        if ($pages.Count -gt 1) {
            $next = $pages[($i + 1) % $pages.Count].name
            if ($null -eq $k) { $pages[$i].keys[14] = New-Key ([char]::ConvertFromUtf32(0x27A1) + [char]::ConvertFromUtf32(0xFE0F)) 'Proxima' '#3e63dd' 'page' $next }
            elseif ($isNav) { $k.value = $next }
        } elseif ($isNav) { $pages[$i].keys[14] = $null }
    }
    # tecla que leva da pagina Menu as paginas de testes
    $first = $pages[0].name
    $has = $false
    foreach ($k in $menu.keys) { if ($k -and $k.type -eq 'page' -and $k.value -ceq $first) { $has = $true } }
    if (-not $has) {
        $slot = -1
        for ($i = 0; $i -lt 15 -and $slot -lt 0; $i++) { if ($null -eq $menu.keys[$i]) { $slot = $i } }
        if ($slot -lt 0) { throw "a pagina '$($menu.name)' esta cheia: libere uma tecla no estudio para o atalho '$first'" }
        $menu.keys[$slot] = New-Key ([char]::ConvertFromUtf32(0x1F9EA)) $first '#8e4ec6' 'page' $first
    }
}

# Poe um app na primeira tecla livre (2 a 14) das paginas de testes; cria pagina nova se encher.
# Devolve um texto descrevendo o que fez, e $script:Mudou fica $true se alterou o layout.
function Add-App($profile, [string]$name, $icons, [string]$rotulo) {
    $look = $icons[$name.ToLower()]
    if (-not $look) { throw "app sem icone: $name. Acrescente uma linha 'nome|emoji|rotulo|cor' em user\app_icons.txt (regra: nenhum app existe sem icone)" }
    $label = if ($rotulo) { $rotulo } else { $look.label }
    $pages = @(Get-TestPages $profile)
    foreach ($p in $pages) {
        for ($i = 0; $i -lt 15; $i++) {
            $k = $p.keys[$i]
            if ($k -and $k.type -eq 'leanos' -and $k.value -ieq "/bin/$name") { return "$name ja esta: pagina '$($p.name)', tecla $($i + 1)" }
        }
    }
    $target = $null; $slot = -1
    foreach ($p in $pages) {
        for ($i = 1; $i -le 13 -and $slot -lt 0; $i++) { if ($null -eq $p.keys[$i]) { $slot = $i; $target = $p } }
        if ($slot -ge 0) { break }
    }
    if ($slot -lt 0) {
        $newName = if ($pages.Count -eq 0) { $Pagina } else { "$Pagina $($pages.Count + 1)" }
        $target = New-TestPage $newName
        $profile.pages = @($profile.pages) + $target
        $slot = 1
    }
    $target.keys[$slot] = New-Key $look.icon $label $look.bg 'leanos' "/bin/$name"
    $script:Mudou = $true
    "$name -> pagina '$($target.name)', tecla $($slot + 1)"
}

# ---------------------------------------------------------------- principal
$mutex = New-Object System.Threading.Mutex($false, 'Global\LeanOSD6Layout')
if (-not $mutex.WaitOne(60000)) { throw 'outra sessao esta mexendo no layout do D6 ha mais de 1 min (Global\LeanOSD6Layout)' }
try {
    $icons = Get-AppIcons
    $names = if ($Todos) { Get-AllApps } else { @($App.Trim().ToLower()) }
    foreach ($n in $names) {
        if ($n -eq 'home') { throw "'home' e o menu do sistema: nao vai numa tecla" }
        if (-not (Test-Path (Join-Path $binDir "$n.rs"))) { throw "o app '$n' nao existe em user\src\bin" }
    }

    $done = $false
    for ($try = 1; $try -le 3 -and -not $done; $try++) {
        $state = Read-Layout
        $profiles = @($state.Layout.profiles | Where-Object { $_.name -ceq $perfilNome })
        if ($profiles.Count -ne 1) { throw "o perfil '$perfilNome' precisa existir (exatamente um) no layout do estudio; achei $($profiles.Count). Nada foi alterado." }
        $profile = $profiles[0]
        $others = Get-OthersJson $state.Layout
        $script:Mudou = $false
        $msgs = @()
        foreach ($n in $names) { $msgs += (Add-App $profile $n $icons $Rotulo) }
        Update-Navigation $profile
        Test-Shape $state.Layout
        if ((Get-OthersJson $state.Layout) -cne $others) { throw 'ERRO INTERNO: os outros perfis seriam alterados; nada foi gravado' }

        $msgs | ForEach-Object { Write-Host "  $_" }
        if (-not $script:Mudou) {
            # nada novo (idempotente); a navegacao pode ter sido completada, mas sem app novo nao regravamos
            Write-Host 'Nada a fazer: o layout ja esta como pedido.'
            $done = $true
        } elseif ($DryRun) {
            Write-Host '[dry-run] nada foi gravado.'
            $done = $true
        } else {
            $bak = Backup-Layout
            if (Save-Layout $state) {
                $via = if ($state.ViaApi) { 'pelo estudio' } else { 'direto no d6-layout.json (estudio fechado)' }
                Write-Host ("OK: layout gravado $via." + $(if ($bak) { " Backup: $(Split-Path $bak -Leaf)" } else { '' }))
                Write-Host 'O proximo Montar imagem (sd-stage) inclui o app no pacote. Nada foi gravado no cartao.'
                $done = $true
            } else {
                Write-Host "o layout mudou no meio do caminho; tentando de novo ($try/3)..."
            }
        }
    }
    if (-not $done) { throw 'nao consegui gravar: o layout mudou 3 vezes seguidas (alguem esta editando?)' }
} finally { $mutex.ReleaseMutex() }
