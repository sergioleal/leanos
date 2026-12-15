# Prova no QEMU virt da COLETA remota (`update coletar demo`) contra um Worker de retorno FALSO no PC (scripts\retorno_fake.py, 127.0.0.1:8091):
#   - o envio em pacotes colheita-NN.txt (arquivos sinteticos: veredito primeiro, arquivo grande limitado ao final de 48 KiB);
#   - 200 com a conexao mantida aberta: o Pi antigo esperava 15 s e dava "nao enviado (15 s)" mesmo com o arquivo gravado (hipotese H1);
#   - resposta perdida (o Worker grava e fecha sem responder): o Pi reenvia o mesmo arquivo (idempotente) e fecha OK;
#   - byte de controle trocado, IP e MAC filtrados; e a volta ao PC com scripts\coletar-remoto.ps1 (layout de testes-colher.ps1).
# Nada e gravado no cartao nem enviado a Cloudflare. Chamado tambem por qemu-update-test.ps1.
#   .\scripts\qemu-coleta-test.ps1 [-Seconds 60]
param([int]$Seconds = 60)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$mx = New-Object Threading.Mutex($false, 'Global\leanos-qemu-coleta-test')
$mxTem = $false
try { $mxTem = $mx.WaitOne(1800000) } catch [Threading.AbandonedMutexException] { $mxTem = $true }
if (-not $mxTem) { throw 'outra execucao do qemu-coleta-test em andamento' }
$bad = 0
$tmp = Join-Path ([IO.Path]::GetTempPath()) ('leanos-col-' + (Get-Random))
New-Item -ItemType Directory -Force $tmp | Out-Null
$fake = $null
try {
    if (Get-NetTCPConnection -State Listen -LocalPort 8091 -ErrorAction SilentlyContinue) { throw 'porta 8091 ocupada' }
    $py = Join-Path $PSScriptRoot 'retorno_fake.py'
    $fake = Start-Process python -ArgumentList @('-I', "`"$py`"", '8091', 'chave-de-teste', 'leitura-de-teste') -PassThru -WindowStyle Hidden -RedirectStandardOutput (Join-Path $tmp 'fake.log') -RedirectStandardError (Join-Path $tmp 'fake.err')
    Start-Sleep -Seconds 1
    if ($fake.HasExited) { throw ('Worker falso nao subiu: ' + (Get-Content (Join-Path $tmp 'fake.err') -Raw -ErrorAction SilentlyContinue)) }
    Write-Host '== coleta remota (update coletar demo)'
    $t0 = Get-Date
    & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Features demo_update_coletar -Net -Seconds $Seconds | Out-Null
    $serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
    if ($serial -match 'RESULTADO coleta OK: 5/5 arquivos em 2 pacote\(s\)') { Write-Host '  ok     coleta: 5/5 arquivos em 2 pacotes' } else { Write-Host '  FALTA  RESULTADO coleta OK: 5/5 arquivos em 2 pacote(s)'; ($serial -split "`n" | Where-Object { $_ -match 'coleta|retorno|FALHA|PUT' } | Select-Object -Last 10) -join "`n" | Write-Host; $bad++ }
    if ($serial -match 'PUT 0000/\d+/colheita-01\.txt -> HTTP 200 em (\d+) ms') {
        if ([int]$Matches[1] -lt 5000) { Write-Host "  ok     200 com a conexao aberta aceito sem esperar o fechamento ($($Matches[1]) ms; antes: 15 s e 'nao enviado')" } else { Write-Host "  FALHA  esperou o fechamento ($($Matches[1]) ms)"; $bad++ }
    } else { Write-Host '  FALTA  PUT colheita-01 -> HTTP 200 (verbose)'; $bad++ }
    if ($serial -match 'FALHOU apos \d{5} ms') { Write-Host '  FALHA  algum PUT esperou 10 s ou mais (resposta com a conexao aberta nao foi aceita)'; $bad++ }
    if ($serial -match 'colheita-02\.txt FALHOU apos \d+ ms \(tentativa 1\)' -and $serial -match 'PUT 0000/\d+/colheita-02\.txt -> HTTP 200') { Write-Host '  ok     resposta perdida (Worker gravou e fechou): o Pi reenviou o mesmo arquivo e fechou OK' } else { Write-Host '  FALTA  reenvio apos resposta perdida'; $bad++ }
    if ($serial -match 'panic') { Write-Host '  FALHA  panic'; $bad++ }

    $env:LEANOS_CF_READ_KEY = 'leitura-de-teste'; $env:LEANOS_CF_RETORNO_URL = 'http://127.0.0.1:8091'
    $dst = Join-Path $tmp 'colhido'
    & (Join-Path $PSScriptRoot 'coletar-remoto.ps1') -Pacote 0 -Destino $dst -SemUltimo | Out-Null
    $pasta = Get-ChildItem $dst -Directory -ErrorAction SilentlyContinue | Where-Object { $_.Name -ne 'cf' } | Select-Object -First 1
    foreach ($e in @('sessao_a\resultado.txt', 'sessao_a\saida.log', 'sessao_b_hist\r-1\resultado.txt', 'sessao_c\saida.log', 'update_dados\progresso-acum.txt', 'coleta-remota.txt')) {
        if ($pasta -and (Test-Path (Join-Path $pasta.FullName $e))) { Write-Host "  ok     PC recebeu $e" } else { Write-Host "  FALTA  no PC: $e"; $bad++ }
    }
    if ($pasta -and (Test-Path (Join-Path $pasta.FullName 'sessao_a\resultado.txt'))) {
        $f = Join-Path $pasta.FullName 'sessao_a\resultado.txt'
        $ra = [IO.File]::ReadAllBytes($f)
        $ctl = @($ra | Where-Object { $_ -lt 32 -and $_ -ne 9 -and $_ -ne 10 -and $_ -ne 13 })
        if ($ra.Length -gt 0 -and $ctl.Count -eq 0) { Write-Host '  ok     byte de controle trocado antes do envio (o Worker recusaria)' } else { Write-Host '  FALHA  byte de controle no resultado.txt'; $bad++ }
        $txt = [IO.File]::ReadAllText($f)
        if ($txt -match '10\.1\.2\.3|dc:a6:32') { Write-Host '  FALHA  IP ou MAC vazou na coleta'; $bad++ } else { Write-Host '  ok     IP e MAC trocados pelo filtro' }
        $sz = (Get-Item (Join-Path $pasta.FullName 'sessao_a\saida.log')).Length
        if ($sz -le 48 * 1024 -and $sz -gt 30000) { Write-Host "  ok     arquivo de 120000 B limitado ao final de 48 KiB ($sz B)" } else { Write-Host "  FALHA  tamanho de sessao_a\saida.log = $sz"; $bad++ }
    }
    $ep = $ErrorActionPreference; $ErrorActionPreference = 'Continue'
    & (Join-Path $PSScriptRoot 'coletar-remoto.ps1') -Pacote 0 -Destino $dst -SemUltimo 2>&1 | Out-Null
    $rc = $LASTEXITCODE
    $ErrorActionPreference = $ep
    if ($rc -eq 2) { Write-Host '  ok     segunda chamada: nada novo (nao duplica a colheita)' } else { Write-Host "  FALHA  segunda chamada saiu com $rc"; $bad++ }
    Write-Host ("  ({0:N0} s no total; log do Worker falso:)" -f ((Get-Date) - $t0).TotalSeconds)
    Get-Content (Join-Path $tmp 'fake.log') -ErrorAction SilentlyContinue | Where-Object { $_ -match 'PUT|GET|teste' } | ForEach-Object { '    ' + $_ }
} finally {
    Remove-Item Env:\LEANOS_CF_READ_KEY, Env:\LEANOS_CF_RETORNO_URL -ErrorAction SilentlyContinue
    if ($fake -and -not $fake.HasExited) { & taskkill /T /F /PID $fake.Id 2>&1 | Out-Null }
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
    if ($mxTem) { try { $mx.ReleaseMutex() } catch {} }
}
if ($bad -gt 0) { Write-Host "coleta: $bad verificacao(oes) falharam" -ForegroundColor Red; exit 1 }
Write-Host 'coleta: tudo certo' -ForegroundColor Green
