# Testa o app `update` (docs/UPDATE.md, fase 2) no QEMU virt, de ponta a ponta e SEM internet nem cartao real:
#   - monta um pacote de mentira (arquivos pequenos + 3 MB para exercitar o streaming), assina com a chave REAL do
#     PC (~\.leanos\pkg-sign.key; a publica embutida no app e cloud\pkg-sign.pub) e exporta a arvore do bucket;
#   - serve essa arvore em 127.0.0.1:8090 (o convidado a enxerga em 10.0.2.2:8090);
#   - roda `update apply` no QEMU (feature demo_update) e confere a serial;
#   - repete com um manifesto ADULTERADO (assinatura tem de recusar) e com um arquivo CORROMPIDO (hash tem de recusar).
# Nada e gravado no cartao nem publicado.
#   .\scripts\qemu-update-test.ps1 [-Seconds 40]
param([int]$Seconds = 40)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
# Serializa as execucoes (porta 8090 fixa no host e no kernel: duas execucoes simultaneas se corrompem; a fase 'arquivo corrompido' altera o blob servido).
# O mutex some sozinho se o processo for morto (timeout/cancelamento); a checagem da porta pega servidor orfao ou execucao antiga sem mutex.
$mx = New-Object Threading.Mutex($false, 'Global\leanos-qemu-update-test')
$mxTem = $false
try { $mxTem = $mx.WaitOne(1800000) } catch [Threading.AbandonedMutexException] { $mxTem = $true }
if (-not $mxTem) { throw 'outra execucao do qemu-update-test em andamento (mutex Global\leanos-qemu-update-test); esperei 30 min' }
$dono = Get-NetTCPConnection -State Listen -LocalPort 8090 -ErrorAction SilentlyContinue | Select-Object -First 1
if ($dono) {
    $pn = (Get-Process -Id $dono.OwningProcess -ErrorAction SilentlyContinue).ProcessName
    $mx.ReleaseMutex()
    throw "porta 8090 ocupada (PID $($dono.OwningProcess) $pn): outra execucao ou servidor orfao; nao iniciei (nada foi alterado)"
}
$py = Join-Path $PSScriptRoot 'pkg_publish.py'
$tmp = Join-Path ([IO.Path]::GetTempPath()) ('leanos-upd-' + (Get-Random))
$sd = Join-Path $tmp 'sdroot'; $www = Join-Path $tmp 'www'; $outp = Join-Path $tmp 'pkg'
New-Item -ItemType Directory -Force "$sd\bin", "$sd\lib" | Out-Null
$rng = New-Object Random 42
function Rand([int]$n) { $b = New-Object byte[] $n; $rng.NextBytes($b); $b }
[IO.File]::WriteAllText("$sd\pacote.txt", "pacote #0900`ncommit: teste1`n")
[IO.File]::WriteAllBytes("$sd\bin\hello", (Rand 5000))
[IO.File]::WriteAllBytes("$sd\lib\dados", (Rand 3145728))
[IO.File]::WriteAllBytes("$sd\leanos.img", (Rand 1000000))
& python $py --sdroot $sd export --www $www --out $outp
if ($LASTEXITCODE -ne 0) { throw 'falha ao exportar o pacote de teste (existe ~\.leanos\pkg-sign.key? rode pkg-publish.ps1 -Keygen)' }

$server = Start-Process python -ArgumentList @('-I', '-m', 'http.server', '8090', '--bind', '127.0.0.1', '--directory', "`"$www`"") -PassThru -WindowStyle Hidden -RedirectStandardError (Join-Path $tmp 'srv.log')
Start-Sleep -Seconds 1
# o servidor que responde na 8090 tem de ser o NOSSO (mesmo manifesto da pasta desta execucao)
if ($server.HasExited) { throw ('servidor http nao subiu: ' + (Get-Content (Join-Path $tmp 'srv.log') -Raw -ErrorAction SilentlyContinue)) }
$esp = (Get-FileHash (Join-Path $www 'latest\manifest.txt') -Algorithm SHA256).Hash
$ms = (Invoke-WebRequest 'http://127.0.0.1:8090/latest/manifest.txt' -UseBasicParsing -TimeoutSec 10).RawContentStream
$ms.Position = 0
$got = [BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($ms)).Replace('-', '')
if ($got -ne $esp) { & taskkill /T /F /PID $server.Id 2>&1 | Out-Null; $mx.ReleaseMutex(); throw "a 8090 responde com outro manifesto ($got, esperado $esp): outro servidor na porta" }
$bad = 0
# A/B do kernel (updcore::ab): maquina de estados testada no PC com a FAT simulada, incluindo kernel ruim -> volta ao antigo e
# queda de energia em cada passo (o QEMU virt nao tem disco, entao a prova da logica do A/B e esta).
Write-Host '== A/B (updcore::ab): kernel ruim volta ao antigo; queda de energia em cada passo'
$ep = $ErrorActionPreference; $ErrorActionPreference = 'Continue'
$abOut = & cargo test --manifest-path (Join-Path $root 'updcore\Cargo.toml') --target x86_64-pc-windows-msvc ab:: 2>&1 | Out-String
$ErrorActionPreference = $ep
if ($abOut -match 'test result: ok\. (\d+) passed') { Write-Host ("  ok     {0} testes do A/B passaram (kernel_ruim_volta_ao_antigo, queda_de_energia_em_cada_passo...)" -f $Matches[1]) } else { Write-Host '  FALHA  testes do A/B'; Write-Host $abOut; $bad++ }
function Rodar([string]$titulo, [string[]]$esperado, [string[]]$proibido) {
    Write-Host "== $titulo"
    & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Features demo_update -Net -Seconds $Seconds | Out-Null
    $serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw -ErrorAction Stop
    foreach ($e in $esperado) {
        if ($serial.Contains($e)) { Write-Host "  ok     $e" } else { Write-Host "  FALTA  $e"; $script:bad++ }
    }
    foreach ($p in $proibido) {
        if ($serial.Contains($p)) { Write-Host "  PROIBIDO  $p"; $script:bad++ }
    }
    if ($serial -match 'panic') { Write-Host '  FALHA  panic'; $script:bad++ }
    if ($bad -gt 0) { ($serial -split "`n" | Where-Object { $_ -match 'update|FALHA|OK |INFO ' } | Select-Object -Last 15) -join "`n" | Write-Host }
}
try {
    Rodar 'pacote bom' @('OK assinatura: manifesto do pacote #0900', 'OK baixado bin/hello (5000 bytes)', 'OK baixado lib/dados (3145728 bytes)', 'OK baixado leanos.img (1000000 bytes)', 'RESULTADO update: pacote #0900 baixado e conferido (dry-run: nada foi gravado)') @('FALHA')

    # autoteste do plano `update` (update selftest): rede + manifesto assinado + download com SHA-256, sem gravar nada
    Write-Host '== selftest (plano update)'
    & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Features demo_update_selftest -Net -Seconds $Seconds | Out-Null
    $serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
    foreach ($e in @('OK dhcp', 'OK dns_e_conexao', 'OK manifesto_assinado: pacote #0900', 'OK download_sha256: 4 arquivos', 'INFO latencia_por_get: 6 GETs', 'INFO manifesto_gets: 2 GETs', 'INFO cartao: nada foi gravado', '[selftest update] RESULTADO update OK')) {
        if ($serial.Contains($e)) { Write-Host "  ok     $e" } else { Write-Host "  FALTA  $e"; $bad++ }
    }
    if ($serial -match 'FALHA (?!relatorio)' -or $serial -match 'panic') { Write-Host '  FALHA no selftest'; $bad++ }

    # prova do tryboot (A/B): no QEMU virt nao ha FAT nem DADOS, entao a rodada 1 tem de falhar LIMPO, sem reiniciar
    Write-Host '== tryboot-teste (sem disco)'
    & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Features demo_update_tryboot -Net -Seconds 25 | Out-Null
    $serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
    if ($serial.Contains('[tryboot-teste] RESULTADO update_tryboot FALHA')) { Write-Host '  ok     falha limpa sem disco' } else { Write-Host '  FALTA  falha limpa do tryboot-teste sem disco'; $bad++ }
    if ($serial -match 'reiniciando|tryboot: flag' -or $serial -match 'panic') { Write-Host '  FALHA  reiniciou ou panic'; $bad++ }

    # fase 4: status anonimo. DESLIGADO (sem report=on) nao pode chegar NADA ao servidor; LIGADO manda so s/1/0900/OK.
    $srvLog = Join-Path $tmp 'srv.log'
    Write-Host '== report desligado (padrao)'
    $antes = if (Test-Path $srvLog) { (Get-Content $srvLog -Raw) } else { '' }
    & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Features demo_update_report_off -Net -Seconds 25 | Out-Null
    $serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
    if ($serial.Contains('[report] desligado: nada foi enviado')) { Write-Host '  ok     report desligado avisa e nao envia' } else { Write-Host '  FALTA  aviso de report desligado'; $bad++ }
    Start-Sleep -Seconds 1
    $depois = if (Test-Path $srvLog) { (Get-Content $srvLog -Raw) } else { '' }
    if ($depois -match 'GET /s/') { Write-Host '  FALHA  report desligado chegou ao servidor'; $bad++ } else { Write-Host '  ok     nenhum GET /s/ chegou ao servidor com o report desligado' }
    Write-Host '== report ligado (report=on)'
    & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Features demo_update_report_on -Net -Seconds 40 | Out-Null
    $serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
    # o servidor de teste (python http.server) nao tem a rota /s/ e responde 404: chegar la ja prova o envio; o Worker real responde 200
    if ($serial.Contains('[report] enviado: protocolo 1 pacote #0900 resultado OK') -or $serial.Contains('[report] nao enviado: HTTP 404')) { Write-Host '  ok     report ligado fez o GET (a resposta 404 e do servidor de teste, que nao tem /s/)' } else { Write-Host '  FALTA  [report] tentativa de envio'; $bad++ }
    Start-Sleep -Seconds 1
    $depois = if (Test-Path $srvLog) { (Get-Content $srvLog -Raw) } else { '' }
    $gets = [regex]::Matches($depois, 'GET /s/[^ ]*')
    if ($gets.Count -eq 1 -and $gets[0].Value -eq 'GET /s/1/0900/OK') { Write-Host '  ok     o servidor recebeu exatamente GET /s/1/0900/OK (nada mais)' } else { Write-Host ('  FALHA  GETs /s/ no servidor: ' + ($gets | ForEach-Object { $_.Value }) -join ' '); $bad++ }

    # coleta remota (update coletar) contra um Worker de retorno falso: script proprio (porta 8091, mesmo QEMU virt)
    & (Join-Path $PSScriptRoot 'qemu-coleta-test.ps1') -Seconds 60
    if ($LASTEXITCODE -ne 0) { $bad++ }

    # manifesto adulterado: troca o commit; a assinatura nao pode bater
    $m = Join-Path $www 'latest\manifest.txt'
    [IO.File]::WriteAllText($m, ([IO.File]::ReadAllText($m) -replace 'commit teste1', 'commit hackeado'))
    Rodar 'manifesto adulterado' @('ASSINATURA DO MANIFESTO INVALIDA') @('OK baixado', 'RESULTADO update: pacote')
    [IO.File]::WriteAllText($m, ([IO.File]::ReadAllText($m) -replace 'commit hackeado', 'commit teste1'))

    # arquivo corrompido no servidor: o hash tem de recusar 
    $blob = Get-ChildItem (Join-Path $www 'blobs') | Where-Object { $_.Length -eq 5000 } | Select-Object -First 1
    $b = [IO.File]::ReadAllBytes($blob.FullName); $b[100] = $b[100] -bxor 0xFF; [IO.File]::WriteAllBytes($blob.FullName, $b)
    Rodar 'arquivo corrompido' @('FALHA bin/hello: tamanho ou SHA-256 diferente do manifesto', 'FALHA update:') @('RESULTADO update: pacote')

    # relatorio de problema (so mostra/salva em arquivo; NUNCA usa a rede): confere o formato e que nada pessoal vaza.
    # O QEMU virt nao tem disco, entao o `salvar` tem de falhar com mensagem clara (e nao enviar nada).
    Write-Host '== relatorio de problema'
    & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Features demo_update_relatorio -Net -Seconds 25 | Out-Null
    $serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
    $m = [regex]::Match($serial, '(?s)----- relatorio \(este e o texto exato\) -----(.*?)----- fim -----')
    if (-not $m.Success) { Write-Host '  FALTA  bloco do relatorio na serial'; $bad++ }
    else {
        $rel = $m.Groups[1].Value
        foreach ($e in @('leanos-relatorio 1', 'pacote: desconhecido', 'hardware:', 'usb:', 'ultimo_update: (nenhum registrado)', 'nota: teste QEMU <ip> <mac>', 'log (ultimas linhas do kernel, filtradas):')) {
            if ($rel.Contains($e)) { Write-Host "  ok     $e" } else { Write-Host "  FALTA  $e"; $bad++ }
        }
        foreach ($p in @('10.0.2.15', 'dc:a6:32', '/dados', '/state', 'serial', 'numero de serie')) {
            if ($rel -match [regex]::Escape($p)) { Write-Host "  VAZOU  $p"; $bad++ } else { Write-Host "  ok     sem '$p'" }
        }
    }
    if ($serial -match 'FALHA relatorio: nao consegui salvar') { Write-Host '  ok     salvar sem disco falha com mensagem clara' } else { Write-Host '  FALTA  mensagem de falha ao salvar sem disco'; $bad++ }
    if ($serial -match 'RESULTADO relatorio: salvo') { Write-Host '  ERRO   disse que salvou sem disco'; $bad++ }
    if ($serial -match 'panic') { Write-Host '  FALHA  panic'; $bad++ }
} finally {
    # /T: o launcher do python cria um processo filho que segura a 8090; matar so o pai deixaria o servidor vivo
    & taskkill /T /F /PID $server.Id 2>&1 | Out-Null
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
    if ($mxTem) { try { $mx.ReleaseMutex() } catch {} }
}
if ($bad -gt 0) { Write-Host "update: $bad verificacao(oes) falharam" -ForegroundColor Red; exit 1 }
Write-Host 'update: tudo certo' -ForegroundColor Green
