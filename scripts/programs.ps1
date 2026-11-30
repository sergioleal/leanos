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
