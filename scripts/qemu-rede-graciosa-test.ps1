# Prova no QEMU virt de que a rede ausente/lenta NAO prende o /testes.sh (decisao do usuario 2026-12-16):
# `update auto gracioso prazo=10` e `update coletar prazo=10` devem terminar em ~10 s com a linha
# "update: <passo> FALHOU (<causa>), seguindo sem rede" e SEM "codigo 1"/panic.
#   1) servidor lento: aceita a conexao TCP e nunca responde (127.0.0.1:8092)
#   2) servidor ausente: nada escutando em 8092 (conexao recusada)
#   3) sem placa de rede (QEMU sem -Net)
#   .\scripts\qemu-rede-graciosa-test.ps1 [-Seconds 40]
param([int]$Seconds = 40)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$mx = New-Object Threading.Mutex($false, 'Global\leanos-qemu-update-test')
$mxTem = $false
try { $mxTem = $mx.WaitOne(1800000) } catch [Threading.AbandonedMutexException] { $mxTem = $true }
if (-not $mxTem) { throw 'outra execucao do teste de update em andamento' }
if (Get-NetTCPConnection -State Listen -LocalPort 8092 -ErrorAction SilentlyContinue) { $mx.ReleaseMutex(); throw 'porta 8092 ocupada' }
$tmp = Join-Path ([IO.Path]::GetTempPath()) ('leanos-lento-' + (Get-Random))
New-Item -ItemType Directory -Force $tmp | Out-Null
$lento = Join-Path $tmp 'lento.py'
@'
import socket
s = socket.socket(); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
s.bind(("127.0.0.1", 8092)); s.listen(8)
conns = []
while True:
    c, _ = s.accept(); conns.append(c)   # aceita e nunca responde
'@ | Set-Content -Encoding ASCII $lento
$bad = 0
$casos = @(
    @{ t = 'servidor lento (auto gracioso)'; f = 'demo_update_lento'; net = $true; srv = $true; ok = @('update: iniciando', 'FALHOU (', 'seguindo sem rede', '=== uptime', 'causa:', 'placa:', 'rede_diag.txt', '=== update_falha v1', 'servidor <oculto>', 'FALHA etapa=') },
    @{ t = 'servidor lento (coletar prazo=10)'; f = 'demo_update_coletar_lento'; net = $true; srv = $true; ok = @('update: coleta iniciando (ate', 'FALHOU (', 'seguindo sem rede', '=== uptime', 'causa:') },
    @{ t = 'servidor ausente (auto gracioso)'; f = 'demo_update_lento'; net = $true; srv = $false; ok = @('update: iniciando', 'FALHOU (', 'seguindo sem rede', '=== uptime', 'causa:', 'placa:', 'rede_diag.txt', '=== update_falha v1', 'servidor <oculto>', 'FALHA etapa=') },
    @{ t = 'sem placa de rede (auto gracioso)'; f = 'demo_update_lento'; net = $false; srv = $false; ok = @('update: iniciando', 'update: abrir a rede FALHOU (este sistema nao tem placa de rede), seguindo sem rede') })
foreach ($c in $casos) {
    $server = $null
    try {
        if ($c.srv) { $server = Start-Process python -ArgumentList @('-I', "`"$lento`"") -PassThru -WindowStyle Hidden; Start-Sleep -Seconds 1 }
        Write-Host "== $($c.t)"
        $a = @{ Board = 'virt'; Features = $c.f; Seconds = $Seconds }
        if ($c.net) { $a.Net = $true }
        & (Join-Path $PSScriptRoot 'qemu-test.ps1') @a | Out-Null
        $serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
        foreach ($e in $c.ok) { if ($serial.Contains($e)) { Write-Host "  ok     $e" } else { Write-Host "  FALTA  $e"; $bad++ } }
        # o bloco do update_falha.log nao pode levar URL/porta/token do servidor
        $iF = $serial.IndexOf('=== update_falha v1')
        if ($iF -ge 0) { $bl = $serial.Substring($iF); $iFim = $bl.IndexOf("`nfim"); if ($iFim -lt 0) { Write-Host '  FALTA  fim do update_falha.log'; $bad++ } elseif ($bl.Substring(0, $iFim).Contains('8092')) { Write-Host '  PROIBIDO  URL/porta no update_falha.log'; $bad++ } else { Write-Host '  ok     update_falha.log termina em fim, sem URL' } }
        foreach ($p in @('codigo 1', 'panic', 'PANIC')) { if ($serial.Contains($p)) { Write-Host "  PROIBIDO  $p"; $bad++ } }
        $m = [regex]::Match($serial, '\[(\d\d):(\d\d):(\d\d)\] update: iniciando')
        $f = [regex]::Match($serial, '\[(\d\d):(\d\d):(\d\d)\] update: [^\r\n]*FALHOU')
        if ($m.Success -and $f.Success) {
            $s0 = [int]$m.Groups[1].Value * 3600 + [int]$m.Groups[2].Value * 60 + [int]$m.Groups[3].Value
            $s1 = [int]$f.Groups[1].Value * 3600 + [int]$f.Groups[2].Value * 60 + [int]$f.Groups[3].Value
            Write-Host "  tempo do app ate a linha FALHOU: $($s1 - $s0) s (prazo 10 s)"
            if (($s1 - $s0) -gt 14) { Write-Host '  FALHA  passou do prazo'; $bad++ }
        }
    } finally {
        if ($server) { & taskkill /T /F /PID $server.Id 2>&1 | Out-Null }
    }
}
Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
try { $mx.ReleaseMutex() } catch {}
if ($bad -gt 0) { Write-Host "rede graciosa: $bad verificacao(oes) falharam" -ForegroundColor Red; exit 1 }
Write-Host 'rede graciosa: tudo certo' -ForegroundColor Green
