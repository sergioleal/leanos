# Busca no Worker de retorno (cloud/retorno) os logs que o Pi enviou de um pacote de teste (docs/UPDATE.md).
#   .\scripts\cf-log.ps1 -Pacote 8              baixa tudo de #0008 para out\testes\cf\0008\r<rodada>\<nome>
#   .\scripts\cf-log.ps1 -Pacote 8 -Lista       so lista (rodada/nome bytes)
#   Os blocos b0001.txt... (update retorno) sao remontados em out\testes\cf\<N>\r<rodada>\arvore\<caminho no Pi>, conferindo o SHA-256 de cada arquivo.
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

# Remonta a arvore a partir dos blocos b????.txt de uma rodada: cada bloco = "#b NNNN\n" + entradas "@@ caminho desloc tam sha16\n<bytes>\n".
function Remontar([string]$dirRod) {
    $blocos = @(Get-ChildItem $dirRod -Filter 'b????.txt' | Sort-Object Name)
    if ($blocos.Count -eq 0) { return }
    $raiz = Join-Path $dirRod 'arvore'
    if (Test-Path $raiz) { Remove-Item $raiz -Recurse -Force }
    New-Item -ItemType Directory -Force $raiz | Out-Null
    $shas = @{}
    $partes = 0
    $esperado = 1
    $faltam = New-Object System.Collections.Generic.List[string]
    foreach ($b in $blocos) {
        $seq = [int]($b.BaseName.Substring(1))
        while ($esperado -lt $seq) { $faltam.Add(('b{0:D4}' -f $esperado)); $esperado++ }
        $esperado = $seq + 1
        $by = [IO.File]::ReadAllBytes($b.FullName)
        $nl = [Array]::IndexOf($by, [byte]10, 0)
        $i = $nl + 1
        while ($i -lt $by.Length) {
            $nl = [Array]::IndexOf($by, [byte]10, $i)
            if ($nl -lt 0) { Write-Warning "$($b.Name): cabecalho truncado"; break }
            $h = ([Text.Encoding]::UTF8.GetString($by, $i, $nl - $i)).Split(' ')
            if ($h.Count -lt 5 -or $h[0] -ne '@@') { Write-Warning "$($b.Name): cabecalho invalido"; break }
            $cam = $h[1]; $off = [int64]$h[2]; $len = [int]$h[3]; $shas[$cam] = $h[4]
            $i = $nl + 1
            $rel = ($cam -replace '^/dados/', '').TrimStart('/')
            if ($rel -match '(^|/)\.\.(/|$)') { Write-Warning "caminho recusado: $cam"; $i += $len + 1; continue }
            $dest = Join-Path $raiz ($rel -replace '/', '\')
            New-Item -ItemType Directory -Force (Split-Path $dest) | Out-Null
            $fs = New-Object IO.FileStream($dest, $(if ($off -eq 0) { [IO.FileMode]::Create } else { [IO.FileMode]::OpenOrCreate }), [IO.FileAccess]::Write)
            $fs.Seek($off, [IO.SeekOrigin]::Begin) | Out-Null
            $fs.Write($by, $i, $len)
            $fs.Close()
            $partes++
            $i += $len + 1
        }
    }
    $ok = 0; $ruim = New-Object System.Collections.Generic.List[string]
    foreach ($cam in $shas.Keys) {
        $rel = ($cam -replace '^/dados/', '').TrimStart('/')
        $f = Join-Path $raiz ($rel -replace '/', '\')
        $hh = (Get-FileHash $f -Algorithm SHA256).Hash.ToLower().Substring(0, 16)
        if ($hh -eq $shas[$cam]) { $ok++ } else { $ruim.Add($cam) }
    }
    $fim = Join-Path $dirRod 'fim.txt'
    $nfim = if (Test-Path $fim) { ((Get-Content $fim | Where-Object { $_ -like 'blocos *' }) -split ' ')[1] } else { '?' }
    Write-Host ("{0}: {1} arquivo(s) remontados ({2} partes), SHA-256 ok {3}, divergentes {4}, blocos recebidos {5} de {6}, ausentes: {7}{8}" -f (Split-Path $dirRod -Leaf), $shas.Count, $partes, $ok, $ruim.Count, $blocos.Count, $nfim, $(if ($faltam.Count) { $faltam -join ',' } else { 'nenhum' }), $(if (-not (Test-Path $fim)) { ' (SEM fim.txt: rodada incompleta)' } else { '' }))
    foreach ($x in $ruim) { Write-Warning "SHA-256 divergente: $x" }
}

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
Get-ChildItem $dest -Directory -Filter 'r*' | ForEach-Object { Remontar $_.FullName }
Get-ChildItem $dest -Recurse -Filter resultado.txt | ForEach-Object { '{0}: {1}' -f $_.Directory.Name, (Get-Content $_.FullName -TotalCount 1) }
