# Prova no QEMU virt do `update` com manifesto MAIOR que 64 KiB (o #0369 tinha 62.647 bytes e passou do limite de 60 KiB do ulib::fs::write):
# pacote de teste com 800 arquivos pequenos e distintos; o app baixa o manifesto (buffer de 256 KiB), confere a assinatura e baixa tudo (dry-run).
# A gravacao do manifest.txt em pedacos (Writer) precisa de disco /dados: so o Pi prova; aqui vale o download/parse do manifesto grande.
#   .\scripts\qemu-manifesto-grande-test.ps1 [-Seconds 150] [-Arquivos 800]
param([int]$Seconds = 150, [int]$Arquivos = 800)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$mx = New-Object Threading.Mutex($false, 'Global\leanos-qemu-update-test')
$mxTem = $false
try { $mxTem = $mx.WaitOne(1800000) } catch [Threading.AbandonedMutexException] { $mxTem = $true }
if (-not $mxTem) { throw 'outra execucao do teste de update em andamento' }
if (Get-NetTCPConnection -State Listen -LocalPort 8090 -ErrorAction SilentlyContinue) { $mx.ReleaseMutex(); throw 'porta 8090 ocupada' }
$py = Join-Path $PSScriptRoot 'pkg_publish.py'
$tmp = Join-Path ([IO.Path]::GetTempPath()) ('leanos-mg-' + (Get-Random))
$sd = Join-Path $tmp 'sdroot'; $www = Join-Path $tmp 'www'; $outp = Join-Path $tmp 'pkg'
New-Item -ItemType Directory -Force "$sd\bin" | Out-Null
[IO.File]::WriteAllText("$sd\pacote.txt", "pacote #0900`ncommit: teste3`n")
for ($i = 0; $i -lt $Arquivos; $i++) { [IO.File]::WriteAllText(("$sd\bin\arquivo_de_teste_{0:d4}" -f $i), ("conteudo distinto numero {0}`n" -f $i)) }
& python $py --sdroot $sd export --www $www --out $outp | Out-Null
if ($LASTEXITCODE -ne 0) { $mx.ReleaseMutex(); throw 'falha ao exportar o pacote de teste' }
$mani = Get-ChildItem $www -Recurse -Filter manifest.txt | Select-Object -First 1
$tam = $mani.Length
Write-Host "manifesto de teste: $tam bytes ($Arquivos arquivos)"
$bad = 0
if ($tam -le 65536) { Write-Host '  FALHA  o manifesto de teste nao passou de 64 KiB: aumente -Arquivos'; $bad++ }
$server = Start-Process python -ArgumentList @('-I', '-m', 'http.server', '8090', '--bind', '127.0.0.1', '--directory', "`"$www`"") -PassThru -WindowStyle Hidden -RedirectStandardError (Join-Path $tmp 'srv.log')
try {
    Start-Sleep -Seconds 1
    & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Features demo_update_auto -Net -Seconds $Seconds | Out-Null
    $serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
    foreach ($e in @("update: pacote #0900: 0 iguais ao instalado, $($Arquivos + 1) a baixar", 'RESULTADO update: pacote #0900 baixado e conferido')) { if ($serial.Contains($e)) { Write-Host "  ok     $e" } else { Write-Host "  FALTA  $e"; $bad++ } }
    foreach ($p in @('FALHA', 'recusou o corpo', 'MAIOR QUE O BUFFER', 'panic')) { if ($serial.Contains($p)) { Write-Host "  PROIBIDO  $p"; $bad++ } }
} finally {
    & taskkill /T /F /PID $server.Id 2>&1 | Out-Null
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
    try { $mx.ReleaseMutex() } catch {}
}
if ($bad -gt 0) { Write-Host "manifesto grande: $bad verificacao(oes) falharam" -ForegroundColor Red; exit 1 }
Write-Host 'manifesto grande: tudo certo' -ForegroundColor Green
