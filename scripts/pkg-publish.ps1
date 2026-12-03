# Publica o pacote local (out\sdroot) no bucket R2 do Cloudflare (docs\UPDATE.md). Nao grava no cartao.
#   .\scripts\pkg-publish.ps1 -Keygen     cria o par de chaves de assinatura (uma vez)
#   .\scripts\pkg-publish.ps1 -DryRun     gera e assina o manifesto em out\pkg, sem enviar
#   .\scripts\pkg-publish.ps1 -Verify     confere assinatura e hashes de out\pkg contra out\sdroot
#   .\scripts\pkg-publish.ps1 -Site       exporta para cloud\pkgsite\public e publica no site de pacotes (Worker de arquivos
#                                           estaticos, wrangler deploy; precisa de `wrangler login`; so quando o usuario mandar)
#   .\scripts\pkg-publish.ps1             envia ao bucket R2 (so quando o usuario mandar; R2 ainda nao esta ativo na conta)
param([switch]$Keygen, [switch]$DryRun, [switch]$Verify, [switch]$Site)
$ErrorActionPreference = 'Stop'
$py = Join-Path $PSScriptRoot 'pkg_publish.py'
$root = Split-Path -Parent $PSScriptRoot
if ($Keygen) { & python $py keygen }
elseif ($Verify) { & python $py verify (Join-Path $root 'out\pkg') }
elseif ($Site) {
    & python $py export --www (Join-Path $root 'cloud\pkgsite\public')
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Push-Location (Join-Path $root 'cloud\pkgsite'); try { & npx --yes wrangler@4 deploy } finally { Pop-Location }
}
elseif ($DryRun) { & python $py publish --dry-run }
else { & python $py publish }
exit $LASTEXITCODE
