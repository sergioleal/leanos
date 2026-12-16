# Remonta, como pasta datada COMUM (layout do testes-colher.ps1), os blocos b0001.txt.. do retorno em blocos (update.rs: ret_anda/ret_arquivo)
# que o Pi manda ao Worker de retorno. Cada entrada: `@@ <caminho no Pi> <deslocamento> <bytes> <sha16>` + exatamente <bytes> bytes + \n;
# arquivo grande vem em partes (mesmo caminho, deslocamentos crescentes). /dados/testes/X -> X ; /dados/update/X -> update_dados/X.
#   .\scripts\coletar-blocos.ps1 -Pasta out\testes\cf\0306\r16       blocos ja baixados (cf-log.ps1)
#   .\scripts\coletar-blocos.ps1 -Pacote 306 -Rodada 16              baixa do Worker (LEANOS_CF_READ_KEY) e remonta
# Saida: out\testes\AAAAMMDD-HHMMSS\<sessao>\...  + coleta-remota.txt (arquivos, partes, hashes que nao batem). So le; nao toca o Pi.
param([string]$Pasta = '', [int]$Pacote = 0, [int]$Rodada = 0, [string]$Destino = '', [switch]$SemUltimo,
      [string]$Url = $(if ($env:LEANOS_CF_RETORNO_URL) { $env:LEANOS_CF_RETORNO_URL } else { 'https://leanos-retorno.sergio-leal.workers.dev' }))
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if (-not $Destino) { $Destino = Join-Path $root 'out\testes' }
$utf8 = New-Object Text.UTF8Encoding($false)
if (-not $Pasta) {
    if ($Pacote -le 0 -or $Rodada -le 0) { throw 'use -Pasta <blocos> ou -Pacote N -Rodada R' }
    $k = if ($env:LEANOS_CF_READ_KEY) { $env:LEANOS_CF_READ_KEY } else { [Environment]::GetEnvironmentVariable('LEANOS_CF_READ_KEY', 'User') }
    $h = @{ Authorization = "Bearer $k" }; $p = '{0:D4}' -f $Pacote
    $Pasta = Join-Path $Destino "cf\$p\r$Rodada"; New-Item -ItemType Directory -Force $Pasta | Out-Null
    $lista = (Invoke-WebRequest -UseBasicParsing -Headers $h -Uri "$Url/r/$p").Content -split "`n" | Where-Object { $_ -match "^$Rodada/" }
    foreach ($l in $lista) { $nome = ($l.Split(' ')[0]).Split('/')[1]; [IO.File]::WriteAllText((Join-Path $Pasta $nome), (Invoke-WebRequest -UseBasicParsing -Headers $h -Uri "$Url/r/$p/$Rodada/$nome").Content, $utf8) }
}
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'; $dest = Join-Path $Destino $stamp
$n = 2; while (Test-Path $dest) { $dest = Join-Path $Destino "$stamp-$n"; $n++ }
New-Item -ItemType Directory -Force $dest | Out-Null
$sha = [Security.Cryptography.SHA256]::Create()
$partes = @{}   # caminho -> lista (off, bytes)
$sha16 = @{}
foreach ($f in (Get-ChildItem $Pasta | Where-Object { $_.Name -match '^b\d{4}\.txt$' } | Sort-Object Name)) {
    $b = [IO.File]::ReadAllBytes($f.FullName); $pos = 0
    $nl = [Array]::IndexOf($b, [byte]10, 0); $pos = $nl + 1   # "#b NNNN"
    while ($pos -lt $b.Length) {
        $nl = [Array]::IndexOf($b, [byte]10, $pos); if ($nl -lt 0) { break }
        $m = [regex]::Match($utf8.GetString($b, $pos, $nl - $pos), '^@@ (\S+) (\d+) (\d+) ([0-9a-f]{16})$')
        if (-not $m.Success) { Write-Warning "$($f.Name): cabecalho invalido na posicao $pos"; break }
        $cam = $m.Groups[1].Value; $off = [int]$m.Groups[2].Value; $tam = [int]$m.Groups[3].Value
        $ini = $nl + 1
        if ($ini + $tam > $b.Length) { Write-Warning "$($f.Name): truncado em $cam"; break }
        if (-not $partes.ContainsKey($cam)) { $partes[$cam] = New-Object Collections.ArrayList; $sha16[$cam] = $m.Groups[4].Value }
        $dat = New-Object byte[] $tam; [Array]::Copy($b, $ini, $dat, 0, $tam); [void]$partes[$cam].Add([pscustomobject]@{ Off = $off; Dat = $dat })
        $pos = $ini + $tam + 1
    }
}
$ruim = @(); $arqs = 0
foreach ($cam in ($partes.Keys | Sort-Object)) {
    $rel = if ($cam -like '/dados/testes/*') { $cam.Substring(13) } elseif ($cam -like '/dados/update/*') { 'update_dados/' + $cam.Substring(14) } else { $cam.TrimStart('/') }
    if ($rel -match '(^|/)\.\.(/|$)' -or $rel -notmatch '^[A-Za-z0-9_.+/-]+$') { Write-Warning "caminho recusado: $cam"; continue }
    $ms = New-Object IO.MemoryStream
    foreach ($pt in ($partes[$cam] | Sort-Object Off)) { $ms.Write($pt.Dat, 0, $pt.Dat.Length) }
    $all = $ms.ToArray()
    $h16 = ([BitConverter]::ToString($sha.ComputeHash($all)).Replace('-', '').ToLower()).Substring(0, 16)
    if ($h16 -ne $sha16[$cam]) { $ruim += $cam }
    $alvo = Join-Path $dest ($rel -replace '/', '\'); New-Item -ItemType Directory -Force (Split-Path $alvo) | Out-Null
    [IO.File]::WriteAllBytes($alvo, $all); $arqs++
}
$res = @("remontado dos blocos de $Pasta", "arquivos: $arqs", "partes: $(($partes.Values | ForEach-Object { $_.Count } | Measure-Object -Sum).Sum)", "sha16 que NAO bate: $($ruim.Count)") + $ruim
$fim = Join-Path $Pasta 'fim.txt'; if (Test-Path $fim) { $res += '--- fim.txt do Pi ---'; $res += (Get-Content $fim) }
[IO.File]::WriteAllText((Join-Path $dest 'coleta-remota.txt'), (($res -join "`n") + "`n"), $utf8)
Write-Host "[$(Get-Date -Format 'HH:mm')] $arqs arquivo(s) em $dest (sha16 divergente: $($ruim.Count))"
if (-not $SemUltimo) { $u = Join-Path $Destino 'ultimo'; if (Test-Path $u) { Remove-Item $u -Recurse -Force }; Copy-Item $dest $u -Recurse }
