# Busca no Worker de retorno (cloud/retorno) os logs que o Pi enviou de um pacote de teste (docs/UPDATE.md).
#   .\scripts\cf-log.ps1 -Pacote 8              baixa tudo de #0008 para out\testes\cf\0008\r<rodada>\<nome>
#   .\scripts\cf-log.ps1 -Pacote 8 -Lista       so lista (rodada/nome bytes)
# A chave de LEITURA fica fora do repo: variavel de ambiente LEANOS_CF_READ_KEY (o mesmo valor do segredo READ_KEY do Worker).
# URL: LEANOS_CF_RETORNO_URL (padrao https://leanos-retorno.sergio-leal.workers.dev). So le; nunca grava no Worker nem no cartao.
param(
    [Parameter(Mandatory = $true)][int]$Pacote,
    [switch]$Lista,
    [string]$Url = $(if ($env:LEANOS_CF_RETORNO_URL) { $env:LEANOS_CF_RETORNO_URL } else { 'https://leanos-retorno.sergio-leal.workers.dev' })
)
$ErrorActionPreference = 'Stop'
$chave = if ($env:LEANOS_CF_READ_KEY) { $env:LEANOS_CF_READ_KEY } else { [Environment]::GetEnvironmentVariable('LEANOS_CF_READ_KEY', 'User') }   # sessao aberta antes de a variavel existir
if (-not $chave) { throw 'Defina a variavel de ambiente LEANOS_CF_READ_KEY (chave de leitura do Worker de retorno; nao esta no repo).' }
$h = @{ Authorization = "Bearer $chave" }
$p = '{0:D4}' -f $Pacote
$txt = (Invoke-WebRequest -UseBasicParsing -Headers $h -Uri "$Url/r/$p").Content
$linhas = @($txt -split "`n" | Where-Object { $_.Trim() })
if ($linhas.Count -eq 0) { Write-Host "Nada guardado para o pacote #$p (os logs expiram em 30 dias)."; return }
if ($Lista) { $linhas; return }
$dest = Join-Path (Join-Path (Join-Path $PSScriptRoot '..\out\testes\cf') $p) ''
$n = 0
foreach ($l in $linhas) {
    $chave = ($l -split ' ')[0]                      # <rodada>/<nome>
    $rod, $nome = $chave -split '/', 2
    if ($nome -notmatch '^[a-z0-9_.-]{1,48}$' -or $rod -notmatch '^\d{1,2}$') { Write-Warning "ignorado: $chave"; continue }
    $d = Join-Path $dest "r$rod"
    New-Item -ItemType Directory -Force $d | Out-Null
    $r = Invoke-WebRequest -UseBasicParsing -Headers $h -Uri "$Url/r/$p/$rod/$nome"
    [IO.File]::WriteAllText((Join-Path $d $nome), $r.Content, (New-Object Text.UTF8Encoding($false)))
    $n++
}
Write-Host "$n arquivo(s) do pacote #$p em $((Resolve-Path $dest).Path)"
Get-ChildItem $dest -Recurse -Filter resultado.txt | ForEach-Object { '{0}: {1}' -f $_.Directory.Name, (Get-Content $_.FullName -TotalCount 1) }
