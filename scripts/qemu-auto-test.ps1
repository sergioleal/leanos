# Prova no QEMU virt do `update auto` (docs/UPDATE.md) contra um servidor de pacotes do PC (127.0.0.1:8090, mesma fixture do qemu-update-test):
#   - pacote MAIOR que o instalado: baixa e confere (stage=- = dry-run) e NAO diz "em dia" nem FALHA;
#   - EM DIA (instalado=900 = o do servidor): termina com sucesso, sem FALHA e sem olhar o staging (bug do #0306: "FALHA staging ... codigo 13").
#   .\scripts\qemu-auto-test.ps1 [-Seconds 40]
param([int]$Seconds = 40)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$mx = New-Object Threading.Mutex($false, 'Global\leanos-qemu-update-test')
$mxTem = $false
try { $mxTem = $mx.WaitOne(1800000) } catch [Threading.AbandonedMutexException] { $mxTem = $true }
if (-not $mxTem) { throw 'outra execucao do teste de update em andamento' }
if (Get-NetTCPConnection -State Listen -LocalPort 8090 -ErrorAction SilentlyContinue) { $mx.ReleaseMutex(); throw 'porta 8090 ocupada' }
$py = Join-Path $PSScriptRoot 'pkg_publish.py'
$tmp = Join-Path ([IO.Path]::GetTempPath()) ('leanos-auto-' + (Get-Random))
$sd = Join-Path $tmp 'sdroot'; $www = Join-Path $tmp 'www'; $outp = Join-Path $tmp 'pkg'
New-Item -ItemType Directory -Force "$sd\bin" | Out-Null
$rng = New-Object Random 7
$b = New-Object byte[] 5000; $rng.NextBytes($b)
[IO.File]::WriteAllText("$sd\pacote.txt", "pacote #0900`ncommit: teste1`n")
[IO.File]::WriteAllBytes("$sd\bin\hello", $b)
[IO.File]::WriteAllBytes("$sd\leanos.img", $b)
& python $py --sdroot $sd export --www $www --out $outp
if ($LASTEXITCODE -ne 0) { $mx.ReleaseMutex(); throw 'falha ao exportar o pacote de teste' }
$server = Start-Process python -ArgumentList @('-I', '-m', 'http.server', '8090', '--bind', '127.0.0.1', '--directory', "`"$www`"") -PassThru -WindowStyle Hidden -RedirectStandardError (Join-Path $tmp 'srv.log')
$bad = 0
try {
    Start-Sleep -Seconds 1
    foreach ($c in @(
        @{ f = 'demo_update_auto'; t = 'pacote maior'; ok = @('update: iniciando (canal publico)', 'rede: aguardando DHCP (ate 60 s)', 'rede: DHCP ok em', 'servidor: pacote #0900 (instalado #0000)', 'update: pacote #0900: 0 iguais ao instalado, 3 a baixar', 'update: baixando o pacote #0900 (3 arquivos', 'OK assinatura: manifesto do pacote #0900', 'RESULTADO update: pacote #0900 baixado e conferido'); no = @('em dia', 'FALHA', 'codigo') },
        @{ f = 'demo_update_auto_em_dia'; t = 'em dia (instalado=900)'; ok = @('update: iniciando (canal publico)', 'servidor: pacote #0900 (instalado #0900)', 'update: em dia, seguindo', 'RESULTADO update: em dia (o pacote do servidor #0900 nao e mais novo que o instalado #0900)'); no = @('FALHA', 'staging', 'codigo 1', 'baixado') })) {
        Write-Host "== update auto: $($c.t)"
        & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Features $c.f -Net -Seconds $Seconds | Out-Null
        $serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
        foreach ($e in $c.ok) { if ($serial.Contains($e)) { Write-Host "  ok     $e" } else { Write-Host "  FALTA  $e"; $bad++ } }
        foreach ($p in $c.no) { if ($serial -match [regex]::Escape($p)) { Write-Host "  PROIBIDO  $p"; $bad++ } }
        if ($serial -match 'panic') { Write-Host '  FALHA  panic'; $bad++ }
    }
} finally {
    & taskkill /T /F /PID $server.Id 2>&1 | Out-Null
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
    try { $mx.ReleaseMutex() } catch {}
}
if ($bad -gt 0) { Write-Host "auto: $bad verificacao(oes) falharam" -ForegroundColor Red; exit 1 }
Write-Host 'auto: tudo certo' -ForegroundColor Green
