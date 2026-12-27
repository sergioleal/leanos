# Prova no QEMU virt do `update vazao n=3` (teste repetivel de rede, docs/UPDATE_VAZAO.md 15) contra um servidor HTTP do PC:
# 3 downloads do mesmo blob (bin/hello), SHA conferido, linha por download, mediana/quartis no RESULTADO. A vazao do QEMU nao vale como medida.
#   .\scripts\qemu-vazao-test.ps1 [-Seconds 45]
param([int]$Seconds = 45)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$mx = New-Object Threading.Mutex($false, 'Global\leanos-qemu-update-test')
$mxTem = $false
try { $mxTem = $mx.WaitOne(1800000) } catch [Threading.AbandonedMutexException] { $mxTem = $true }
if (-not $mxTem) { throw 'outra execucao do teste de update em andamento' }
if (Get-NetTCPConnection -State Listen -LocalPort 8093 -ErrorAction SilentlyContinue) { $mx.ReleaseMutex(); throw 'porta 8093 ocupada' }
$py = Join-Path $PSScriptRoot 'pkg_publish.py'
$tmp = Join-Path ([IO.Path]::GetTempPath()) ('leanos-vazao-' + (Get-Random))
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
        if False:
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
    Write-Host '== update vazao n=3 (QEMU virt)'
    & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Features demo_update_vazao -Net -Seconds $Seconds | Out-Null
    $serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
    $slog = if (Test-Path $log) { Get-Content $log -Raw } else { '' }
    if ($serial -match 'rede_vazao (OK|FALHA): n=3 ok=3 falhas=0') { Write-Host '  ok     3 de 3 downloads do mesmo blob, SHA conferido, 0 falha' } else { Write-Host '  FALTA  rede_vazao n=3 ok=3 falhas=0'; $bad++ }
    if ($serial -match 'vazao 1/3: \d+ KB/s .*conexao \d+ ms, 1o byte \d+ ms') { Write-Host '  ok     log por download: KB/s, conexao, 1o byte, corpo' } else { Write-Host '  FALTA  linha por download'; $bad++ }
    if ($serial -match 'mediana \d+ KB/s, quartis') { Write-Host '  ok     mediana e quartis no resultado' } else { Write-Host '  FALTA  mediana/quartis'; $bad++ }
    foreach ($p in @('nao confere', 'panic')) { if ($serial.Contains($p)) { Write-Host "  PROIBIDO  $p"; $bad++ } }
} finally { & taskkill /T /F /PID $server.Id 2>&1 | Out-Null }
Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
try { $mx.ReleaseMutex() } catch {}
if ($bad -gt 0) { Write-Host "vazao: $bad verificacao(oes) falharam" -ForegroundColor Red; exit 1 }
Write-Host 'vazao: tudo certo' -ForegroundColor Green
