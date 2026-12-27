# Prova no QEMU virt do BATIMENTO (`update batimento demo`, docs/UPDATE_VAZAO.md 13.1) contra o Worker de retorno FALSO do PC
# (scripts\retorno_fake.py, 127.0.0.1:8091): fatias p0001..p0003 de um diario sintetico de 19200 B (8192 + 8192 + 2816), a fatia p0002
# com a resposta PERDIDA (o Worker grava e fecha sem responder: o Pi reenvia a mesma fatia, idempotente), o fim.txt, e a remontagem no
# PC com `cf-log.ps1 -Pacote 0 -Parcial` (COMPLETO) e com uma fatia removida (LACUNA) e sem o fim (PLANO INCOMPLETO).
# O QEMU nao tem disco com rede: o diario em /dados e o cursor sao provados pelo qemu-autorun-test.ps1. Nada vai a Cloudflare nem ao cartao.
#   .\scripts\qemu-batimento-test.ps1 [-Seconds 60]
param([int]$Seconds = 60)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$mx = New-Object Threading.Mutex($false, 'Global\leanos-qemu-coleta-test')
$mxTem = $false
try { $mxTem = $mx.WaitOne(1800000) } catch [Threading.AbandonedMutexException] { $mxTem = $true }
if (-not $mxTem) { throw 'outra execucao de teste com o Worker falso em andamento' }
$bad = 0
$tmp = Join-Path ([IO.Path]::GetTempPath()) ('leanos-bat-' + (Get-Random))
New-Item -ItemType Directory -Force $tmp | Out-Null
$fake = $null
function Confere($nome, $cond) { if ($cond) { Write-Host "  ok     $nome" } else { Write-Host "  FALHA  $nome"; $script:bad++ } }
try {
    if (Get-NetTCPConnection -State Listen -LocalPort 8091 -ErrorAction SilentlyContinue) { throw 'porta 8091 ocupada' }
    $py = Join-Path $PSScriptRoot 'retorno_fake.py'
    $fake = Start-Process python -ArgumentList @('-I', "`"$py`"", '8091', 'chave-de-teste', 'leitura-de-teste') -PassThru -WindowStyle Hidden -RedirectStandardOutput (Join-Path $tmp 'fake.log') -RedirectStandardError (Join-Path $tmp 'fake.err')
    Start-Sleep -Seconds 1
    if ($fake.HasExited) { throw ('Worker falso nao subiu: ' + (Get-Content (Join-Path $tmp 'fake.err') -Raw -ErrorAction SilentlyContinue)) }
    Write-Host '== batimento (update batimento demo)'
    & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Features demo_update_batimento -Net -Seconds $Seconds | Out-Null
    $serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
    Confere 'diario sintetico: 19200 de 19200 bytes em 3 fatias, fim.txt enviado' ($serial -match 'demo: 19200 de 19200 bytes enviados em 3 fatia\(s\), fim\.txt enviado')
    Confere 'p0001 e p0003: HTTP 200' ($serial -match 'PUT 0000/\d+/p0001\.txt -> HTTP 200' -and $serial -match 'PUT 0000/\d+/p0003\.txt -> HTTP 200')
    Confere 'p0002: resposta perdida, o Pi reenviou a MESMA fatia e fechou 200' ($serial -match 'p0002\.txt FALHOU apos \d+ ms \(tentativa 1\)' -and $serial -match 'PUT 0000/\d+/p0002\.txt -> HTTP 200')
    Confere 'fim.txt: HTTP 200' ($serial -match 'PUT 0000/\d+/fim\.txt -> HTTP 200')
    Confere 'sem panic' ($serial -notmatch 'panic')
    $env:LEANOS_CF_READ_KEY = 'leitura-de-teste'; $env:LEANOS_CF_RETORNO_URL = 'http://127.0.0.1:8091'
    $cf = Join-Path $PSScriptRoot 'cf-log.ps1'
    $o = (& $cf -Pacote 0 -Parcial *>&1 | Out-String)
    Confere 'cf-log -Parcial: COMPLETO (3 fatias, sequencia, cadeia de SHA e fim.txt conferem)' ($o -match 'COMPLETO.*3 fatia')
    $dlog = Join-Path $root 'out\testes\cf\0000\r1\diario.log'
    $ok = (Test-Path $dlog) -and ((Get-Item $dlog).Length -eq 19200)
    Confere 'diario.log remontado com 19200 bytes' $ok
    # sem o fim.txt: PLANO INCOMPLETO; sem a p0002: LACUNA
    $d = Join-Path $root 'out\testes\cf\0000\r1'
    Move-Item (Join-Path $d 'fim.txt') (Join-Path $tmp 'fim.txt')
    $o2 = (& $cf -Pacote 0 -Parcial *>&1 | Out-String)   # baixa tudo de novo (o fim volta); por isso conferimos o ramo no remontador direto abaixo
    Move-Item (Join-Path $d 'p0002.txt') (Join-Path $tmp 'p0002.txt')
    Remove-Item (Join-Path $d 'fim.txt') -ErrorAction SilentlyContinue
    Confere '(info) segunda chamada do cf-log rebaixou o fim.txt e ficou COMPLETO' ($o2 -match 'COMPLETO')
    Write-Host '  (os ramos LACUNA e PLANO INCOMPLETO sao conferidos no PC com os arquivos de teste abaixo)'
    $fakeDir = Join-Path $tmp 'rod'
    New-Item -ItemType Directory -Force $fakeDir | Out-Null
    Copy-Item (Join-Path $d 'p0001.txt') $fakeDir; Copy-Item (Join-Path $tmp 'p0002.txt') $fakeDir; Copy-Item (Join-Path $d 'p0003.txt') $fakeDir
    Remove-Item (Join-Path $fakeDir 'p0002.txt')
    $f = & { $s = Get-Content $cf -Raw; $i = $s.IndexOf('function RemontarDiario'); $j = $s.IndexOf('$h = @{ Authorization'); $s.Substring($i, $j - $i) }
    Invoke-Expression $f
    $r = RemontarDiario $fakeDir
    Confere 'sem a p0002: LACUNA (falta p0002)' ($r.Estado -eq 'LACUNA' -and $r.Msg -match 'falta p0002')
    Copy-Item (Join-Path $tmp 'p0002.txt') $fakeDir -Force
    $r = RemontarDiario $fakeDir
    Confere 'sem o fim.txt: PLANO INCOMPLETO' ($r.Estado -eq 'PLANO INCOMPLETO')
    Write-Host '  (log do Worker falso:)'
    Get-Content (Join-Path $tmp 'fake.log') -ErrorAction SilentlyContinue | Select-Object -Last 8 | ForEach-Object { Write-Host "    $_" }
} finally {
    if ($fake -and -not $fake.HasExited) { Stop-Process -Id $fake.Id -Force }
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
    $mx.ReleaseMutex()
}
if ($bad -gt 0) { Write-Host "FALHOU: $bad conferencia(s)"; exit 1 }
Write-Host 'OK: batimento provado no QEMU (fatias, reenvio idempotente, fim, remontagem COMPLETO/LACUNA/INCOMPLETO)'
