# Lista dos programas de usuario: os arquivos de user/src/bin/*.rs (mesma fonte do build.rs).
# Uso: . (Join-Path $PSScriptRoot 'programs.ps1'); Get-ProgramNames
function Get-ProgramNames {
    $bin = Join-Path (Split-Path -Parent $PSScriptRoot) 'user\src\bin'
    Get-ChildItem $bin -Filter '*.rs' | ForEach-Object { $_.BaseName } | Sort-Object
}

# Bibliotecas compartilhadas (/LIB/<NOME>) que os programas dados declaram com "//@ usa: <nome>" no
# comeco do arquivo (o build.rs do kernel le a mesma linha). So elas vao ao cartao e ao kernel.
function Get-ProgramLibs([string[]]$Programs) {
    $bin = Join-Path (Split-Path -Parent $PSScriptRoot) 'user\src\bin'
    $libs = @()
    foreach ($p in $Programs) {
        $file = Join-Path $bin ($p + '.rs')
        if (-not (Test-Path $file)) { continue }
        foreach ($line in Get-Content $file) {
            if (-not $line.StartsWith('//')) { break }
            if ($line -match '^//@ usa:\s*(.+)$') {
                foreach ($n in ($Matches[1] -split ',')) { $n = $n.Trim().ToLower(); if ($n -and $libs -notcontains $n) { $libs += $n } }
            }
        }
    }
    $libs | Sort-Object
}

# Todo app precisa de icone: uma linha "nome|emoji|rotulo|cor" em user/app_icons.txt (o `home`, que e o
# menu, fica de fora). Devolve os apps de user/src/bin que ainda nao tem; o build.ps1 falha se houver.
function Get-AppsWithoutIcon([string]$BinDir = '', [string]$IconsFile = '') {
    $userDir = Join-Path (Split-Path -Parent $PSScriptRoot) 'user'
    if (-not $BinDir) { $BinDir = Join-Path $userDir 'src\bin' }
    if (-not $IconsFile) { $IconsFile = Join-Path $userDir 'app_icons.txt' }
    $have = @()
    if (Test-Path $IconsFile) {
        foreach ($line in Get-Content $IconsFile -Encoding UTF8) {
            $f = $line.Split('|')
            if ($line.Trim().StartsWith('#') -or $f.Count -lt 4) { continue }
            if ($f[0].Trim() -and $f[1].Trim() -and $f[2].Trim()) { $have += $f[0].Trim().ToLower() }
        }
    }
    @(Get-ChildItem $BinDir -Filter '*.rs' | ForEach-Object { $_.BaseName } |
        Where-Object { $_ -ne 'home' -and $have -notcontains $_.ToLower() } | Sort-Object)
}

# Apps que as sessoes do PLANO da rodada precisam (sem estarem em tecla do Menu). Fontes:
#   sdcard\files\testes\<sessao>\apps.txt   um app por linha (# comenta)
#   sdcard\files\testes\apps.txt            "padrao: app app" (padrao tipo -like, ex.: rig*: rig)
# A lista da rodada e sdcard\planos\<Plano>.txt (se -Plano) ou sdcard\files\testes\lista.txt (primeira palavra de cada linha).
function Get-TestApps([string]$Root, [string]$Plano = '') {
    $tdir = Join-Path $Root 'sdcard\files\testes'
    $lista = if ($Plano) { Join-Path $Root ('sdcard\planos\' + $Plano + '.txt') } else { Join-Path $tdir 'lista.txt' }
    if (-not (Test-Path $lista)) { return @() }
    $sess = @(Get-Content $lista | ForEach-Object { $_.Trim() } | Where-Object { $_ -and -not $_.StartsWith('#') } |
        ForEach-Object { ($_ -split '\s+')[0].ToLower() } | Sort-Object -Unique)
    $global = Join-Path $tdir 'apps.txt'
    $out = @()
    foreach ($s in $sess) {
        $f = Join-Path $tdir ($s + '\apps.txt')
        if (Test-Path $f) {
            $out += @(Get-Content $f | ForEach-Object { $_.Trim().ToLower() } | Where-Object { $_ -and -not $_.StartsWith('#') })
        }
        if (Test-Path $global) {
            foreach ($l in Get-Content $global) {
                $l = $l.Trim(); if (-not $l -or $l.StartsWith('#') -or -not $l.Contains(':')) { continue }
                $pat, $names = $l.Split(':', 2)
                if ($s -like $pat.Trim().ToLower()) { $out += @($names.Trim().ToLower() -split '\s+' | Where-Object { $_ }) }
            }
        }
    }
    @($out | Sort-Object -Unique)
}

# Acrescenta ao APPS.TXT do estudio (bloco final, refeito a cada montagem) os apps dos testes do plano.
function Merge-TestApps([string]$AppsFile, [string[]]$TestApps) {
    $mark = '# --- apps dos testes do plano (sd-stage, refeito a cada montagem)'
    $lines = @(Get-Content $AppsFile)
    $i = [array]::IndexOf($lines, $mark)
    if ($i -ge 0) { $lines = if ($i -eq 0) { @() } else { $lines[0..($i - 1)] } }
    $have = @($lines | ForEach-Object { $_.Trim().ToLower() })
    $add = @($TestApps | Where-Object { $have -notcontains $_ })
    if ($add.Count -gt 0) { $lines += $mark; $lines += $add.ToUpper() }
    [IO.File]::WriteAllText($AppsFile, (($lines -join "`n") + "`n"), (New-Object System.Text.UTF8Encoding($false)))
    $add
}
