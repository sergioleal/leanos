# Colhe os resultados dos testes automaticos do Pi (docs\TESTES.md): copia \testes do volume exFAT DADOS do cartao
# para out\testes\AAAAMMDD-HHMMSS\ e replica em out\testes\ultimo\. SOMENTE LEITURA no cartao: nunca escreve nele
# (so le e copia para o PC). Cada sessao le o seu resultado em out\testes\ultimo\<sessao>\resultado.txt.
#
#   .\scripts\testes-colher.ps1                  acha o volume DADOS (cartao no leitor) e colhe
#   .\scripts\testes-colher.ps1 -Drive E:        usa essa letra (se houver mais de um volume DADOS)
#   .\scripts\testes-colher.ps1 -Origem <pasta>  colhe de uma pasta qualquer (teste do script, imagem extraida do QEMU)
#
# Sai com codigo 1 (e uma mensagem clara) se o volume DADOS ou a pasta \testes nao existirem.
param(
    [string]$Drive,
    [string]$Origem,
    [string]$Destino
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if (-not $Destino) { $Destino = Join-Path $root 'out\testes' }
# Acentos do resultado na tela: UTF-8 (o PowerShell 5.1 usa a pagina OEM por padrao).
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false) } catch { }
$utf8 = New-Object System.Text.UTF8Encoding($false)

function Falha($msg) { Write-Host "[ERRO] $msg" -ForegroundColor Red; exit 1 }

# ---------------------------------------------------------------- onde estao os resultados
if ($Origem) {
    if (-not (Test-Path -LiteralPath $Origem)) { Falha "pasta de origem nao existe: $Origem" }
    $fonte = (Resolve-Path -LiteralPath $Origem).Path
    $rotulo = "pasta $fonte"
} else {
    if ($Drive) {
        $letra = $Drive.Trim().TrimEnd('\', ':').ToUpper()
        $vol = Get-Volume -DriveLetter $letra -ErrorAction SilentlyContinue
        if (-not $vol) { Falha "${letra}: nao existe" }
        if ($vol.FileSystemLabel -ne 'DADOS') { Falha "${letra}: nao tem o rotulo DADOS (rotulo '$($vol.FileSystemLabel)'); recuso, para nao colher do volume errado" }
    } else {
        $achados = @(Get-Volume | Where-Object { $_.FileSystemLabel -eq 'DADOS' -and $_.DriveLetter })
        if ($achados.Count -eq 0) { Falha "volume DADOS (exFAT do cartao) nao encontrado: ponha o cartao no leitor do PC (ejete antes no Pi com poweroff)" }
        if ($achados.Count -gt 1) { Falha "mais de um volume DADOS ($(($achados | ForEach-Object { $_.DriveLetter }) -join ', ')): use -Drive X:" }
        $letra = [string]$achados[0].DriveLetter
    }
    $fonte = "${letra}:\testes"
    $rotulo = "volume DADOS (${letra}:)"
    if (-not (Test-Path -LiteralPath $fonte)) {
        Falha "a pasta \testes nao existe no volume DADOS (${letra}:): rode 'source /testes.sh' no Pi e desligue com poweroff antes de tirar o cartao"
    }
}

# ---------------------------------------------------------------- copia (so le do cartao)
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$pasta = Join-Path $Destino $stamp
if (Test-Path -LiteralPath $pasta) { Falha "ja existe $pasta (rode de novo em um segundo)" }
New-Item -ItemType Directory -Force $pasta | Out-Null
Copy-Item -Path (Join-Path $fonte '*') -Destination $pasta -Recurse -Force
# Diario do update (so no cartao real): /dados/update fica FORA de \testes; traz o diario acumulado, os .log dos testes, os estados
# real-*.txt e ultimo.txt para <colheita>\update_dados\ (arquivos pequenos, so leitura).
if (-not $Origem) {
    $du = "${letra}:\update"
    if (Test-Path -LiteralPath $du) {
        $dd = Join-Path $pasta 'update_dados'
        New-Item -ItemType Directory -Force $dd | Out-Null
        foreach ($f in @(Get-ChildItem -LiteralPath $du -File | Where-Object { $_.Name -in @('progresso-acum.txt', 'ultimo.txt') -or $_.Extension -eq '.log' -or $_.Name -like 'real-*.txt' })) {
            if ($f.Length -le 1MB) { Copy-Item -LiteralPath $f.FullName -Destination $dd -Force }
        }
    }
}
$arquivos = @(Get-ChildItem -LiteralPath $pasta -Recurse -File)
if ($arquivos.Count -eq 0) { Falha "a pasta \testes de $rotulo esta vazia: nada a colher" }

# 'ultimo' = copia da colheita atual (apaga o 'ultimo' antigo; so mexe dentro de out\testes).
$ultimo = Join-Path $Destino 'ultimo'
if (((Split-Path -Leaf $ultimo) -ne 'ultimo') -or ((Split-Path -Parent $ultimo) -ne $Destino)) { Falha "caminho inesperado para 'ultimo': $ultimo" }
New-Item -ItemType Directory -Force $ultimo | Out-Null
# Espelha a colheita em 'ultimo' com robocopy /MIR: apaga o que sobrou do anterior SEM remover a pasta em si, entao nao falha
# quando outro processo (um terminal parado em out\testes\ultimo\<sessao>) a esta usando. So mexe dentro de out\testes.
& robocopy $pasta $ultimo /MIR /NFL /NDL /NJH /NJS /NP /R:2 /W:1 | Out-Null
if ($LASTEXITCODE -ge 8) { Falha "nao consegui atualizar $ultimo (robocopy codigo $LASTEXITCODE)" }
$global:LASTEXITCODE = 0

# ---------------------------------------------------------------- resumo curto
Write-Host ("Colhido de {0}: {1} arquivos -> {2}" -f $rotulo, $arquivos.Count, $pasta)
$resumo = Join-Path $pasta 'resumo.txt'
if (Test-Path -LiteralPath $resumo) {
    $linhas = [IO.File]::ReadAllLines($resumo, $utf8)
    foreach ($l in ($linhas | Select-Object -First 6)) { Write-Host "  $l" }
}
$sessoes = @(Get-ChildItem -LiteralPath $pasta -Directory | Sort-Object Name)
if ($sessoes.Count -eq 0) { Write-Host '  (nenhuma pasta de sessao em \testes)' }
# Mostra so as sessoes do PLANO desta rodada (linha 'plano:' do resumo.txt); as pastas de rodadas antigas continuam
# coletadas em out\testes, mas saem do resumo na tela.
$plano = @()
if (Test-Path -LiteralPath $resumo) {
    $lp = [IO.File]::ReadAllLines($resumo, $utf8) | Where-Object { $_ -like 'plano:*' } | Select-Object -First 1
    if ($lp) { $plano = @(($lp -replace '^plano:\s*', '') -split '\s+' | Where-Object { $_ }) }
}
if ($plano.Count -gt 0) {
    $antigas = @($sessoes | Where-Object { $plano -notcontains $_.Name })
    $sessoes = @($sessoes | Where-Object { $plano -contains $_.Name })
    if ($antigas.Count -gt 0) { Write-Host ("  ({0} pastas de rodadas antigas ocultas)" -f $antigas.Count) }
}
foreach ($d in $sessoes) {
    $res = Join-Path $d.FullName 'resultado.txt'
    if (Test-Path -LiteralPath $res) {
        $primeira = [IO.File]::ReadAllLines($res, $utf8) | Select-Object -First 1
        $falhas = @([IO.File]::ReadAllLines($res, $utf8) | Where-Object { $_ -like 'FALHA *' }).Count
        Write-Host ("  {0,-8} {1}{2}" -f $d.Name, $primeira, $(if ($falhas -gt 0) { "   ($falhas linhas FALHA)" } else { '' }))
    } else {
        Write-Host ("  {0,-8} SEM resultado.txt" -f $d.Name) -ForegroundColor Yellow
    }
}
Write-Host "Cada sessao le: $ultimo\<sessao>\resultado.txt"
