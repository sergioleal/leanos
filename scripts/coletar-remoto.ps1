# COLETAR sem cartao (docs/UPDATE.md, "Atualizar e coletar sem cartao"): traz ao PC os resultados que o Pi mandou ao Worker de retorno
# com `update coletar` (o /testes.sh ja chama isso ao fim da rodada) e os desfaz na MESMA estrutura de testes-colher.ps1:
# out\testes\AAAAMMDD-HHMMSS\<sessao>\resultado.txt, logs, <sessao>_hist\..., update_dados\..., colheita.txt, resumo.txt. Analise sempre
# pela pasta datada ('ultimo' e so copia de conveniencia). So le do Worker; nao toca o cartao nem o Pi.
#
#   .\scripts\coletar-remoto.ps1                 pacote = o de out\sdroot\pacote.txt; traz as rodadas ainda nao colhidas
#   .\scripts\coletar-remoto.ps1 -Esperar 1800   espera ate 30 min o Pi mandar (o Pi roda `testes`, o PC fica aqui)
#   .\scripts\coletar-remoto.ps1 -Pacote 289     outro pacote
#   .\scripts\coletar-remoto.ps1 -Rodada 3 -Refazer   uma rodada especifica, mesmo ja colhida
#   .\scripts\coletar-remoto.ps1 -Lista          so lista o que o Worker guarda para o pacote
#
# A chave de LEITURA fica fora do repo: LEANOS_CF_READ_KEY (ambiente do usuario). URL: LEANOS_CF_RETORNO_URL (padrao
# https://leanos-retorno.sergio-leal.workers.dev). O que ja foi colhido fica em out\testes\cf\remoto-visto.txt (rodada + hash).
# Cada pacote de coleta (colheita-NN.txt, ate 60 KiB) tem a linha `@@@ <caminho> <bytes>` seguida de exatamente <bytes> bytes.
param(
    [int]$Pacote = -1,
    [int]$Rodada = 0,
    [int]$Esperar = 0,
    [switch]$Refazer,
    [switch]$Lista,
    [switch]$SemUltimo,
    [string]$Destino = '',
    [string]$Url = $(if ($env:LEANOS_CF_RETORNO_URL) { $env:LEANOS_CF_RETORNO_URL } else { 'https://leanos-retorno.sergio-leal.workers.dev' })
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if (-not $Destino) { $Destino = Join-Path $root 'out\testes' }
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false) } catch { }
$chave = if ($env:LEANOS_CF_READ_KEY) { $env:LEANOS_CF_READ_KEY } else { [Environment]::GetEnvironmentVariable('LEANOS_CF_READ_KEY', 'User') }
if (-not $chave) { throw 'Defina LEANOS_CF_READ_KEY (chave de leitura do Worker de retorno; nao esta no repo).' }
$h = @{ Authorization = "Bearer $chave" }
if ($Pacote -lt 0) {
    $pt = Join-Path $root 'out\sdroot\pacote.txt'
    if (Test-Path $pt) { $m = [regex]::Match((Get-Content $pt -TotalCount 1), '#(\d+)'); if ($m.Success) { $Pacote = [int]$m.Groups[1].Value } }
    if ($Pacote -lt 0) { throw 'informe -Pacote N (nao achei out\sdroot\pacote.txt)' }
}
$p = '{0:D4}' -f $Pacote
$visto = Join-Path $Destino 'cf\remoto-visto.txt'
New-Item -ItemType Directory -Force (Split-Path $visto) | Out-Null
$jaVisto = @(if (Test-Path $visto) { Get-Content $visto })
function Hhmm { Get-Date -Format 'HH:mm' }

function Get-Bytes($rel) {
    $r = Invoke-WebRequest -UseBasicParsing -Headers $h -Uri "$Url/r/$rel"
    $ms = New-Object IO.MemoryStream
    $r.RawContentStream.Position = 0
    $r.RawContentStream.CopyTo($ms)
    return , $ms.ToArray()
}
function Sha([byte[]]$b) { [BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($b)).Replace('-', '').ToLower() }

# rodadas -> pacotes colheita-NN.txt guardados no Worker
function Get-Rodadas {
    try { $txt = (Invoke-WebRequest -UseBasicParsing -Headers $h -Uri "$Url/r/$p").Content } catch { throw "Worker de retorno inacessivel ($Url): $($_.Exception.Message)" }
    $por = @{}
    foreach ($l in @($txt -split "`n" | Where-Object { $_.Trim() })) {
        $c = $l.Trim() -split ' '
        $rod, $nome = $c[0] -split '/', 2
        if ($nome -match '^colheita-(\d{2})\.txt$') { if (-not $por.ContainsKey([int]$rod)) { $por[[int]$rod] = @() }; $por[[int]$rod] += , @($nome, [int]$c[1]) }
    }
    return $por
}

$t0 = Get-Date
$novas = @()
while ($true) {
    $por = Get-Rodadas
    if ($Lista) {
        if ($por.Count -eq 0) { Write-Host "[$(Hhmm)] Nada guardado para o pacote #$p (os logs expiram em 30 dias)." }
        foreach ($r in ($por.Keys | Sort-Object)) { '{0}: rodada {1}: {2}' -f $p, $r, (($por[$r] | ForEach-Object { '{0} ({1} B)' -f $_[0], $_[1] }) -join ', ') }
        return
    }
    foreach ($r in ($por.Keys | Sort-Object)) {
        if ($Rodada -gt 0 -and $r -ne $Rodada) { continue }
        $primeiro = ($por[$r] | Sort-Object { $_[0] } | Select-Object -First 1)[0]
        $b1 = Get-Bytes "$p/$r/$primeiro"
        $id = "$p/$r/" + (Sha $b1).Substring(0, 16)
        if ($Refazer -or $Rodada -gt 0 -or $jaVisto -notcontains $id) { $novas += , @($r, $id) }
    }
    if ($novas.Count -gt 0) { break }
    if ($Esperar -le 0 -or ((Get-Date) - $t0).TotalSeconds -ge $Esperar) {
        Write-Host "[$(Hhmm)] Nada novo para o pacote #$p no Worker (rodadas ja colhidas: $(@($jaVisto | Where-Object { $_ -like "$p/*" }).Count)). Use -Esperar N, -Rodada N -Refazer ou -Lista."
        exit 2
    }
    Write-Host "[$(Hhmm)] aguardando o Pi mandar a coleta do pacote #$p ..."
    Start-Sleep -Seconds 20
}

$utf8 = New-Object Text.UTF8Encoding($false)
foreach ($nv in $novas) {
    $r = $nv[0]; $id = $nv[1]
    $stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
    $dest = Join-Path $Destino $stamp
    $n = 2; while (Test-Path $dest) { $dest = Join-Path $Destino "$stamp-$n"; $n++ }
    New-Item -ItemType Directory -Force $dest | Out-Null
    $nomes = @($por[$r] | ForEach-Object { $_[0] } | Sort-Object)
    $arqs = 0; $falta = @(); $truncados = 0
    $esperado = 1
    foreach ($nome in $nomes) {
        $num = [int]($nome -replace '\D', '')
        while ($esperado -lt $num) { $falta += ('colheita-{0:D2}.txt' -f $esperado); $esperado++ }
        $esperado = $num + 1
        $b = Get-Bytes "$p/$r/$nome"
        $pos = 0
        # 1a linha: cabecalho do pacote
        $nl = [Array]::IndexOf($b, [byte]10, $pos); if ($nl -lt 0) { Write-Warning "$nome vazio"; continue }
        $pos = $nl + 1
        while ($pos -lt $b.Length) {
            $nl = [Array]::IndexOf($b, [byte]10, $pos)
            if ($nl -lt 0) { Write-Warning "$nome corrompido (cabecalho sem fim)"; break }
            $cab = $utf8.GetString($b, $pos, $nl - $pos)
            $m = [regex]::Match($cab, '^@@@ (\S+) (\d+)$')
            if (-not $m.Success) { Write-Warning "$nome corrompido em '$cab'"; break }
            $rel = $m.Groups[1].Value; $tam = [int]$m.Groups[2].Value
            $ini = $nl + 1
            if ($ini + $tam > $b.Length) { Write-Warning "$nome truncado em $rel"; $truncados++; break }
            if ($rel -notmatch '^[A-Za-z0-9_.-]+(/[A-Za-z0-9_.-]+)*$' -or $rel -match '(^|/)\.\.?(/|$)') { Write-Warning "caminho recusado: $rel"; $pos = $ini + $tam + 1; continue }
            $alvo = Join-Path $dest ($rel -replace '/', '\')
            New-Item -ItemType Directory -Force (Split-Path $alvo) | Out-Null
            $fs = [IO.File]::Create($alvo); try { $fs.Write($b, $ini, $tam) } finally { $fs.Dispose() }
            $arqs++
            $pos = $ini + $tam + 1
        }
    }
    $resumo = @("coleta remota (sem cartao): pacote #$p rodada $r", "colhido em $(Get-Date -Format 'yyyy-MM-dd HH:mm') do Worker de retorno", "pacotes de coleta: $($nomes -join ' ')", "arquivos: $arqs")
    if ($falta.Count) { $resumo += "FALTAM pacotes de coleta: $($falta -join ' ')" }
    if ($truncados) { $resumo += "pacotes truncados: $truncados" }
    [IO.File]::WriteAllText((Join-Path $dest 'coleta-remota.txt'), (($resumo -join "`n") + "`n"), $utf8)
    Add-Content -Path $visto -Value $id
    Write-Host "[$(Hhmm)] pacote #$p rodada ${r}: $arqs arquivo(s) em $dest"
    if ($falta.Count) { Write-Warning "faltam pacotes de coleta ($($falta -join ' ')): o Worker recusou ou o Pi parou; rode `update coletar` de novo no Pi" }
    Get-ChildItem $dest -Recurse -Filter resultado.txt | Sort-Object FullName | ForEach-Object {
        '  {0}: {1}' -f $_.Directory.Name, (Get-Content $_.FullName -TotalCount 1)
    }
    if (-not $SemUltimo) {
        $ult = Join-Path $Destino 'ultimo'
        if (Test-Path $ult) { Remove-Item $ult -Recurse -Force }
        Copy-Item $dest $ult -Recurse
    }
}
