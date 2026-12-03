# Compila os plugins LOPS (plugins\<nome>\) como modulos ELF PIE para aarch64-unknown-none e copia
# cada um para out\plugins\<nome>.plg (o sd-stage.ps1 leva ao cartao em /plugins).
#   .\scripts\build-plugins.ps1            -> out\plugins\gain.plg, ir.plg, nam.plg
# Os plugins sao independentes do kernel (artefatos a parte, licenca propria); veja docs/PLUGINS.md.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$out = Join-Path $root 'out\plugins'
New-Item -ItemType Directory -Force $out | Out-Null
Get-ChildItem $out -Filter '*.plg' -ErrorAction SilentlyContinue | Remove-Item -Force

foreach ($dir in Get-ChildItem (Join-Path $root 'plugins') -Directory | Where-Object { Test-Path (Join-Path $_.FullName 'Cargo.toml') }) {
    $name = $dir.Name
    Push-Location $dir.FullName
    try {
        $ErrorActionPreference = 'Continue'
        & cargo build --release --features module 2>&1 | ForEach-Object { "$_" } | Where-Object { $_ -match '^(error|warning: unused)' -or $_ -match 'rust-lld: error' }
        $code = $LASTEXITCODE
        $ErrorActionPreference = 'Stop'
        if ($code -ne 0) { throw "build do plugin $name falhou" }
    } finally { Pop-Location }
    $elf = Join-Path $dir.FullName "target\aarch64-unknown-none\release\plg-$name"
    if (-not (Test-Path $elf)) { throw "plugin nao compilado: $elf" }
    $dest = Join-Path $out ($name.ToLower() + '.plg')
    Copy-Item $elf $dest -Force
    Write-Host ("  {0,-10} {1,8:N0} bytes" -f ($name.ToLower() + '.plg'), (Get-Item $dest).Length)
}
