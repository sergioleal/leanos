# Lista dos programas de usuario: os arquivos de user/src/bin/*.rs (mesma fonte do build.rs).
# Uso: . (Join-Path $PSScriptRoot 'programs.ps1'); Get-ProgramNames
function Get-ProgramNames {
    $bin = Join-Path (Split-Path -Parent $PSScriptRoot) 'user\src\bin'
    Get-ChildItem $bin -Filter '*.rs' | ForEach-Object { $_.BaseName } | Sort-Object
}
