# Prova no QEMU virt do RETRY automatico do download (docs/UPDATE_VAZAO.md 15): o servidor manda cabecalho + metade do 1o arquivo e fica
# MUDO por 40 s (mais que o timeout por inatividade de 30 s) so na 1a vez; o update deve dizer 'parou de enviar (30 s)', esperar 2 s,
# refazer o arquivo do zero ('nova tentativa 2 de 3') e terminar com o pacote baixado e conferido. Segunda variavel: o 2o arquivo normal.
#   .\scripts\qemu-retry-test.ps1 [-Seconds 110]
param([int]$Seconds = 110)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$mx = New-Object Threading.Mutex($false, 'Global\leanos-qemu-update-test')
$mxTem = $false
try { $mxTem = $mx.WaitOne(1800000) } catch [Threading.AbandonedMutexException] { $mxTem = $true }
if (-not $mxTem) { throw 'outra execucao do teste de update em andamento' }
if (Get-NetTCPConnection -State Listen -LocalPort 8093 -ErrorAction SilentlyContinue) { $mx.ReleaseMutex(); throw 'porta 8093 ocupada' }
$py = Join-Path $PSScriptRoot 'pkg_publish.py'
$tmp = Join-Path ([IO.Path]::GetTempPath()) ('leanos-retry-' + (Get-Random))
$sd = Join-Path $tmp 'sdroot'; $www = Join-Path $tmp 'www'; $outp = Join-Path $tmp 'pkg'
New-Item -ItemType Directory -Force "$sd\bin" | Out-Null
$rng = New-Object Random 11
$b = New-Object byte[] 5000; $rng.NextBytes($b)
[IO.File]::WriteAllText("$sd\pacote.txt", "pacote #0900`ncommit: teste2`n")
[IO.File]::WriteAllBytes("$sd\bin\hello", $b)
[IO.File]::WriteAllBytes("$sd\leanos.img", $b)
& python $py --sdroot $sd export --www $www --out $outp | Out-Null
if ($LASTEXITCODE -ne 0) { $mx.ReleaseMutex(); throw 'falha ao exportar o pacote de teste' }
$srvpy = Join-Path $tmp 'srv.py'
@'
import http.server, os, sys, time
raiz = sys.argv[1]
travou = [False]
class H(http.server.SimpleHTTPRequestHandler):
    protocol_version = "HTTP/1.0"
    def __init__(self, *a, **k): super().__init__(*a, directory=raiz, **k)
    def do_GET(self):
        p = self.translate_path(self.path)
        if "/blobs/" in self.path and not self.headers.get("Range") and not travou[0] and os.path.isfile(p):
            travou[0] = True
            d = open(p, "rb").read()
            self.send_response(200); self.send_header("Content-Length", str(len(d))); self.end_headers()
            self.wfile.write(d[: len(d) // 2]); self.wfile.flush()
            sys.stderr.write("TRAVOU %s\n" % self.path[-12:]); sys.stderr.flush()
            time.sleep(40)
            return
        return super().do_GET()
http.server.ThreadingHTTPServer(("127.0.0.1", 8093), H).serve_forever()
'@ | Set-Content -Encoding ASCII $srvpy
$bad = 0
$log = Join-Path $tmp 'srv.log'
$server = Start-Process python -ArgumentList @('-I', "`"$srvpy`"", "`"$www`"") -PassThru -WindowStyle Hidden -RedirectStandardError $log
try {
    Start-Sleep -Seconds 1
    Write-Host '== servidor que trava uma vez (40 s mudo no meio do 1o arquivo)'
    & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Features demo_update_range -Net -Seconds $Seconds | Out-Null
    $serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
    $slog = if (Test-Path $log) { Get-Content $log -Raw } else { '' }
    if ($slog -match 'TRAVOU') { Write-Host '  ok     o servidor travou de verdade uma vez' } else { Write-Host '  FALTA  o servidor nao travou (teste sem efeito)'; $bad++ }
    if ($serial -match 'parou de enviar \(30 s\)') { Write-Host '  ok     o update detectou a inatividade de 30 s' } else { Write-Host '  FALTA  parou de enviar (30 s)'; $bad++ }
    if ($serial -match 'nova tentativa 2 de 3') { Write-Host '  ok     refez o arquivo (tentativa 2 de 3)' } else { Write-Host '  FALTA  nova tentativa 2 de 3'; $bad++ }
    if ($serial.Contains('RESULTADO update: pacote #0900 baixado e conferido')) { Write-Host '  ok     pacote baixado e conferido depois do retry' } else { Write-Host '  FALTA  pacote baixado e conferido'; $bad++ }
    foreach ($p in @('nao confere', 'panic')) { if ($serial.Contains($p)) { Write-Host "  PROIBIDO  $p"; $bad++ } }
} finally { & taskkill /T /F /PID $server.Id 2>&1 | Out-Null }
Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
try { $mx.ReleaseMutex() } catch {}
if ($bad -gt 0) { Write-Host "retry: $bad verificacao(oes) falharam" -ForegroundColor Red; exit 1 }
Write-Host 'retry: tudo certo' -ForegroundColor Green
