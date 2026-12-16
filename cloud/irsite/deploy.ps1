# Publica o navegador de IRs (so metadados) em ir.sergioleal.org. Quem roda e o usuario, na aba do Terminal dele, com o wrangler logado
# (npx wrangler@4 login). O token vem de out\ir_token.txt (fora do git) e NUNCA e impresso.
#   cd cloud\irsite; .\deploy.ps1
$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = Split-Path -Parent (Split-Path -Parent $here)
Push-Location $here
try {
    $tok = Join-Path $root 'out\ir_token.txt'
    if (-not (Test-Path $tok)) { throw "falta $tok" }
    if ((Get-Item $tok).Length -lt 32) { throw 'token curto demais' }
    & python build.py
    & python (Join-Path $root 'tools\ir-browser\export_meta.py')
    $toml = Get-Content wrangler.toml -Raw
    if ($toml -match 'COLOQUE_O_ID_DO_KV') {
        $out = (& npx --yes wrangler@4 kv namespace create DADOS 2>&1 | Out-String)
        if ($out -notmatch '"?id"?\s*[:=]\s*"([0-9a-f]{32})"') { Write-Host $out; throw 'nao achei o id do KV (se ele ja existe, ponha o id em wrangler.toml)' }
        Set-Content wrangler.toml ($toml -replace 'COLOQUE_O_ID_DO_KV', $Matches[1]) -Encoding ascii -NoNewline
    }
    & npx --yes wrangler@4 kv key put data --path (Join-Path $root 'out\irsite\data.json') --binding DADOS --remote
    if ($LASTEXITCODE -ne 0) { throw 'kv put falhou' }
    Get-Content $tok -Raw | & npx --yes wrangler@4 secret put TOKEN
    if ($LASTEXITCODE -ne 0) { throw 'secret put falhou' }
    & npx --yes wrangler@4 deploy
    if ($LASTEXITCODE -ne 0) { throw 'deploy falhou (a zona sergioleal.org precisa estar na sua conta Cloudflare)' }
    Write-Host 'Publicado em https://ir.sergioleal.org (token em out\ir_token.txt).'
} finally { Pop-Location }
