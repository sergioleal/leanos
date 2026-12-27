# Busca no Worker de retorno (cloud/retorno) os logs que o Pi enviou de um pacote de teste (docs/UPDATE.md).
#   .\scripts\cf-log.ps1 -Pacote 8              baixa tudo de #0008 para out\testes\cf\0008\r<rodada>\<nome>
#   .\scripts\cf-log.ps1 -Pacote 8 -Lista       so lista (rodada/nome bytes)
#   .\scripts\cf-log.ps1 -Pacote 8 -Parcial [-Rodada N]   diario de progresso (batimento do teste, docs/UPDATE_VAZAO.md 13.1): baixa so as
#       fatias p0001.txt... e o fim.txt, remonta out\testes\cf\0008\r<rodada>\diario.log e diz PLANO INCOMPLETO / LACUNA / COMPLETO.
#   -Seguir (com -Parcial): repete a cada 60 s e mostra so as linhas novas; avisa SEM SINAL depois de 5 min sem fatia nova.
#   Os blocos b0001.txt... (update retorno) sao remontados em out\testes\cf\<N>\r<rodada>\arvore\<caminho no Pi>, conferindo o SHA-256 de cada arquivo.
# A chave de LEITURA fica fora do repo: variavel de ambiente LEANOS_CF_READ_KEY (o mesmo valor do segredo READ_KEY do Worker).
# URL: LEANOS_CF_RETORNO_URL (padrao https://leanos-retorno.sergio-leal.workers.dev). So le; nunca grava no Worker nem no cartao.
param(
    [Parameter(Mandatory = $true)][int]$Pacote,
    [switch]$Lista,
    [switch]$Parcial,
    [switch]$Seguir,
    [int]$Rodada = 0,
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

# Remonta o diario de uma rodada a partir das fatias p????.txt: `#p NNNN off=O len=L ant=<sha16 da anterior> sha=<sha16 destas bytes>` + bytes.
# Confere sequencia, deslocamento, cadeia ant/sha e o SHA-256 de cada fatia; o fim.txt (total= sha= fatias= resultado=) fecha o plano.
# Devolve @{ Estado; Texto; Fatias; Msg }. Estado: COMPLETO | PLANO INCOMPLETO | LACUNA.
function RemontarDiario([string]$dirRod) {
    $fat = @(Get-ChildItem $dirRod -Filter 'p????.txt' -ErrorAction SilentlyContinue | Sort-Object Name)
    $ms = New-Object IO.MemoryStream
    $esp = 1; $off = 0; $ant = '0000000000000000'; $lac = $null; $n = 0
    foreach ($f in $fat) {
        $seq = [int]($f.BaseName.Substring(1))
        if ($seq -ne $esp) { $lac = ('falta p{0:D4}' -f $esp); break }
        $by = [IO.File]::ReadAllBytes($f.FullName)
        $nl = [Array]::IndexOf($by, [byte]10, 0)
        if ($nl -lt 0) { $lac = ('p{0:D4} sem cabecalho' -f $seq); break }
        $c = [Text.Encoding]::UTF8.GetString($by, 0, $nl)
        if ($c -notmatch '^#p (\d{4}) off=(\d+) len=(\d+) ant=([0-9a-f]{16}) sha=([0-9a-f]{16})$') { $lac = ('p{0:D4} cabecalho invalido' -f $seq); break }
        $o = [int64]$Matches[2]; $len = [int]$Matches[3]; $a = $Matches[4]; $sh = $Matches[5]
        if ($by.Length - $nl - 1 -ne $len) { $lac = ('p{0:D4} tamanho diferente do cabecalho' -f $seq); break }
        $dados = New-Object byte[] $len
        [Array]::Copy($by, $nl + 1, $dados, 0, $len)
        $hh = ([BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($dados)) -replace '-', '').ToLower().Substring(0, 16)
        if ($hh -ne $sh) { $lac = ('p{0:D4} SHA diferente (corrompida)' -f $seq); break }
        if ($o -ne $off) { $lac = ('p{0:D4} comeca em {1} mas eram esperados {2} (falta parte do diario)' -f $seq, $o, $off); break }
        if ($a -ne $ant) { $lac = ('p{0:D4} nao encaixa na anterior (falta p{1:D4} ou foi regravada)' -f $seq, ($seq - 1)); break }
        $ms.Write($dados, 0, $len)
        $off += $len; $ant = $sh; $esp = $seq + 1; $n++
    }
    $txt = [Text.Encoding]::UTF8.GetString($ms.ToArray())
    [IO.File]::WriteAllText((Join-Path $dirRod 'diario.log'), $txt, (New-Object Text.UTF8Encoding($false)))
    $estado = 'PLANO INCOMPLETO'; $msg = ''
    $fim = Join-Path $dirRod 'fim.txt'
    if ($lac) { $estado = 'LACUNA'; $msg = $lac }
    elseif (Test-Path $fim) {
        $t = Get-Content $fim -Raw
        if ($t -match 'total=(\d+) sha=([0-9a-f]{16}) fatias=(\d+) resultado=(\S+)') {
            $tot = [int64]$Matches[1]; $shf = $Matches[2]; $nf = [int]$Matches[3]; $res = $Matches[4]
            $hd = ([BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($ms.ToArray())) -replace '-', '').ToLower().Substring(0, 16)
            if ($tot -eq $off -and $nf -eq $n -and $hd -eq $shf) { $estado = 'COMPLETO'; $msg = "resultado $res" }
            elseif ($nf -gt $n) { $estado = 'LACUNA'; $msg = ('o fim diz {0} fatias, recebi {1} (falta p{2:D4} em diante)' -f $nf, $n, ($n + 1)) }
            else { $estado = 'LACUNA'; $msg = "o fim nao confere (total $tot x $off, sha $shf x $hd)" }
        }
    }
    @{ Estado = $estado; Texto = $txt; Fatias = $n; Msg = $msg }
}

$h = @{ Authorization = "Bearer $chave" }
$p = '{0:D4}' -f $Pacote
if ($Parcial) {
    $dest = Join-Path (Join-Path (Join-Path $PSScriptRoot '..\out\testes\cf') $p) ''
    $vistas = 0; $ultNovo = Get-Date; $mostradas = 0
    while ($true) {
        $txt = (Invoke-WebRequest -UseBasicParsing -Headers $h -Uri "$Url/r/$p").Content
        $lin = @($txt -split "`n" | Where-Object { $_.Trim() } | ForEach-Object { $_ -split ' ' | Select-Object -First 1 } | Where-Object { $_ -match '^\d{1,2}/(p\d{4}|fim)\.txt$' })
        $rods = @($lin | ForEach-Object { [int](($_ -split '/')[0]) } | Sort-Object -Unique)
        $rod = if ($Rodada -gt 0) { $Rodada } elseif ($rods.Count) { $rods[-1] } else { 0 }
        if ($rod -eq 0) { Write-Host "#$p : nenhuma fatia do diario recebida ainda (PLANO INCOMPLETO)" }
        else {
            $d = Join-Path $dest "r$rod"
            New-Item -ItemType Directory -Force $d | Out-Null
            foreach ($l in ($lin | Where-Object { [int](($_ -split '/')[0]) -eq $rod })) {
                $nome = ($l -split '/')[1]
                $r = Invoke-WebRequest -UseBasicParsing -Headers $h -Uri "$Url/r/$p/$rod/$nome"
                [IO.File]::WriteAllText((Join-Path $d $nome), $r.Content, (New-Object Text.UTF8Encoding($false)))
            }
            $res = RemontarDiario $d
            $linhas = @($res.Texto -split "`n" | Where-Object { $_ })
            if ($res.Fatias -gt $vistas) { $vistas = $res.Fatias; $ultNovo = Get-Date }
            $mostrar = if ($Seguir) { $linhas | Select-Object -Skip $mostradas } else { $linhas }
            $mostrar | ForEach-Object { Write-Host $_ }
            $mostradas = $linhas.Count
            $aviso = if ($res.Msg) { ": " + $res.Msg } else { '' }
            $sem = if ($Seguir -and $res.Estado -ne 'COMPLETO' -and ((Get-Date) - $ultNovo).TotalMinutes -ge 5) { ' | SEM SINAL ha {0:N0} min' -f ((Get-Date) - $ultNovo).TotalMinutes } else { '' }
            Write-Host ("== #{0} rodada {1}: {2}{3} ({4} fatia(s), {5} linha(s) de diario){6}" -f $p, $rod, $res.Estado, $aviso, $res.Fatias, $linhas.Count, $sem)
            if ($res.Estado -eq 'COMPLETO') { break }
        }
        if (-not $Seguir) { break }
        Start-Sleep -Seconds 60
    }
    return
}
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
