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
