# Prova no QEMU virt do download em SEGMENTOS (HTTP Range) do `update` (pacote de teste com 2 arquivos de 5000 bytes, seg=2048):
#   1) servidor COM Range (206): o pacote baixa em segmentos e o SHA-256 do todo confere;
#   2) servidor SEM Range (responde 200) e SEM partes publicadas (404): o update cai no download inteiro e termina igual;
#   3) servidor SEM Range mas com as PARTES blobs/<sha>.pNNN publicadas (pkg_publish.py; aqui de 2048 B): baixa por GETs simples das partes.
# Sem disco no QEMU a gravacao/montagem dos segmentos (Writer) so o Pi prova; aqui vale o protocolo e o hash dos segmentos.
#   .\scripts\qemu-range-test.ps1 [-Seconds 40]
param([int]$Seconds = 40)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$mx = New-Object Threading.Mutex($false, 'Global\leanos-qemu-update-test')
$mxTem = $false
try { $mxTem = $mx.WaitOne(1800000) } catch [Threading.AbandonedMutexException] { $mxTem = $true }
if (-not $mxTem) { throw 'outra execucao do teste de update em andamento' }
if (Get-NetTCPConnection -State Listen -LocalPort 8093 -ErrorAction SilentlyContinue) { $mx.ReleaseMutex(); throw 'porta 8093 ocupada' }
$py = Join-Path $PSScriptRoot 'pkg_publish.py'
$tmp = Join-Path ([IO.Path]::GetTempPath()) ('leanos-range-' + (Get-Random))
$sd = Join-Path $tmp 'sdroot'; $www = Join-Path $tmp 'www'; $outp = Join-Path $tmp 'pkg'
New-Item -ItemType Directory -Force "$sd\bin" | Out-Null
$rng = New-Object Random 11
$b = New-Object byte[] 5000; $rng.NextBytes($b)
[IO.File]::WriteAllText("$sd\pacote.txt", "pacote #0900`ncommit: teste2`n")
[IO.File]::WriteAllBytes("$sd\bin\hello", $b)
[IO.File]::WriteAllBytes("$sd\leanos.img", $b)
& python $py --sdroot $sd export --www $www --out $outp | Out-Null
if ($LASTEXITCODE -ne 0) { $mx.ReleaseMutex(); throw 'falha ao exportar o pacote de teste' }
$www2 = Join-Path $tmp 'www2'
$env:LEANOS_PARTE_TAM = '2048'
& python $py --sdroot $sd export --www $www2 --out (Join-Path $tmp 'pkg2') | Out-Null
Remove-Item Env:\LEANOS_PARTE_TAM -ErrorAction SilentlyContinue
if ($LASTEXITCODE -ne 0) { $mx.ReleaseMutex(); throw 'falha ao exportar o pacote com partes' }
$srvpy = Join-Path $tmp 'srv.py'
@'
import http.server, os, re, sys
raiz, modo = sys.argv[1], sys.argv[2]
class H(http.server.SimpleHTTPRequestHandler):
    protocol_version = "HTTP/1.0"
    def __init__(self, *a, **k): super().__init__(*a, directory=raiz, **k)
    def do_GET(self):
        r = self.headers.get("Range")
        p = self.translate_path(self.path)
        if modo == "range" and r and os.path.isfile(p):
            m = re.match(r"bytes=(\d+)-(\d+)", r)
            d = open(p, "rb").read(); a, b = int(m.group(1)), min(int(m.group(2)), len(d) - 1)
            self.send_response(206); self.send_header("Content-Length", str(b - a + 1))
            self.send_header("Content-Range", "bytes %d-%d/%d" % (a, b, len(d))); self.end_headers()
            self.wfile.write(d[a:b + 1]); sys.stderr.write("RANGE206 %s\n" % r); sys.stderr.flush(); return
        return super().do_GET()
http.server.ThreadingHTTPServer(("127.0.0.1", 8093), H).serve_forever()
'@ | Set-Content -Encoding ASCII $srvpy
$bad = 0
foreach ($c in @(@{ t = 'servidor COM Range'; modo = 'range'; www = $www; id = 'range' }, @{ t = 'servidor SEM Range e SEM partes'; modo = 'inteiro'; www = $www; id = 'inteiro' }, @{ t = 'servidor SEM Range, COM partes'; modo = 'inteiro'; www = $www2; id = 'partes' })) {
    $log = Join-Path $tmp ("srv-$($c.id).log")
    $server = Start-Process python -ArgumentList @('-I', "`"$srvpy`"", "`"$($c.www)`"", $c.modo) -PassThru -WindowStyle Hidden -RedirectStandardError $log
    try {
        Start-Sleep -Seconds 1
        Write-Host "== $($c.t)"
        & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Features demo_update_range -Net -Seconds $Seconds | Out-Null
        $serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
        $slog = if (Test-Path $log) { Get-Content $log -Raw } else { '' }
        if ($serial.Contains('RESULTADO update: pacote #0900 baixado e conferido')) { Write-Host '  ok     pacote baixado e conferido' } else { Write-Host '  FALTA  pacote baixado e conferido'; $bad++ }
        foreach ($p in @('FALHA', 'nao confere', 'panic')) { if ($serial.Contains($p)) { Write-Host "  PROIBIDO  $p"; $bad++ } }
        $n206 = ([regex]::Matches($slog, 'RANGE206')).Count
        if ($c.modo -eq 'range') { if ($n206 -ge 3) { Write-Host "  ok     $n206 pedidos Range atendidos (206)" } else { Write-Host "  FALTA  pedidos Range (vistos $n206)"; $bad++ } }
        else { if ($n206 -eq 0) { Write-Host '  ok     sem Range: nenhum 206' } else { Write-Host '  PROIBIDO  Range atendido'; $bad++ } }
        if ($c.id -eq 'partes') { if ($serial -match 'em partes de 1 MiB' -and $slog -match '\.p000') { Write-Host '  ok     baixou pelas partes .pNNN' } else { Write-Host '  FALTA  download pelas partes .pNNN'; $bad++ } }
        if ($c.id -eq 'inteiro') { if ($serial -match 'servidor sem as partes') { Write-Host '  ok     sem partes (404): voltou ao arquivo inteiro' } else { Write-Host '  FALTA  aviso servidor sem as partes'; $bad++ } }
    } finally { & taskkill /T /F /PID $server.Id 2>&1 | Out-Null }
}
Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
try { $mx.ReleaseMutex() } catch {}
if ($bad -gt 0) { Write-Host "range: $bad verificacao(oes) falharam" -ForegroundColor Red; exit 1 }
Write-Host 'range: tudo certo' -ForegroundColor Green
