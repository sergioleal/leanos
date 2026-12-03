# Publica o pacote local (out\sdroot) no bucket R2 do Cloudflare (docs\UPDATE.md). Nao grava no cartao.
#   .\scripts\pkg-publish.ps1 -Keygen     cria o par de chaves de assinatura (uma vez)
#   .\scripts\pkg-publish.ps1 -DryRun     gera e assina o manifesto em out\pkg, sem enviar
#   .\scripts\pkg-publish.ps1 -Verify     confere assinatura e hashes de out\pkg contra out\sdroot
#   .\scripts\pkg-publish.ps1             envia ao bucket (so quando o usuario mandar)
param([switch]$Keygen, [switch]$DryRun, [switch]$Verify)
$ErrorActionPreference = 'Stop'
$py = Join-Path $PSScriptRoot 'pkg_publish.py'
$root = Split-Path -Parent $PSScriptRoot
if ($Keygen) { & python $py keygen }
elseif ($Verify) { & python $py verify (Join-Path $root 'out\pkg') }
elseif ($DryRun) { & python $py publish --dry-run }
else { & python $py publish }
exit $LASTEXITCODE
