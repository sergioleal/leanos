# (O netdemo roda `selftest`: o mesmo roteiro do cartao, /testes/rede/teste.sh, com um servidor HTTP no PC.)
# Testa a pilha TCP/IP compartilhada (/LIB/NET) no QEMU virt, de ponta a ponta:
#   - sobe um servidor HTTP no PC (127.0.0.1:8089; o convidado o enxerga em 10.0.2.2);
#   - roda o app netdemo no lugar do menu (feature demo_net): DHCP, GET e conferencia da resposta;
#   - confere o "gating": a /LIB/NET so entra na imagem (kernel e cartao) se um app selecionado a usa.
#   .\scripts\qemu-net-test.ps1
param([int]$Seconds = 30)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# ---- 1) servidor HTTP no PC -------------------------------------------------------------------
$marker = 'LEANOS-REDE-OK-' + (Get-Random -Minimum 10000 -Maximum 99999)
$web = Join-Path ([IO.Path]::GetTempPath()) ('leanos-web-' + (Get-Random))
New-Item -ItemType Directory -Force $web | Out-Null
Set-Content -Path (Join-Path $web 'index.html') -Value "<html><body>$marker</body></html>" -Encoding ascii
$server = Start-Process python -ArgumentList @('-I', '-m', 'http.server', '8089', '--bind', '127.0.0.1', '--directory', "`"$web`"") -PassThru -WindowStyle Hidden
Start-Sleep -Seconds 1
$bad = 0
try {
    # ---- 2) QEMU virt com virtio-net + netdemo ----------------------------------------------
    & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Features demo_net -Net -Seconds $Seconds | Out-Null
    $serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw -ErrorAction Stop
    $checks = @(
        @('placa virtio-net encontrada',   'Rede      : virtio-net'),
        @('biblioteca /LIB/NET carregada', '[shlib] net: carregada'),
        @('selftest: lib_net',             'OK lib_net: carregada e mapeada'),
        @('selftest: placa abre',          'OK placa_abre'),
        @('selftest: DHCP',                'OK dhcp'),
        @('endereco do DHCP do QEMU',      'INFO ip: 10.0.2.15/24'),
        @('gateway',                       'INFO gateway: 10.0.2.2'),
        @('selftest: ping no gateway',     'OK ping_gateway'),
        @('selftest: TCP no gateway (OK ou INFO)', 'tcp_gateway_80:'),
        @('selftest: UDP',                 'OK udp_bind'),
        @('selftest: GET HTTP 200',        'OK http_get: HTTP/1.0 200 OK'),
        @('conteudo vindo do servidor',    $marker),
        @('veredito do selftest',          'RESULTADO rede OK')
    )
    foreach ($c in $checks) {
        if ($serial.Contains($c[1])) { Write-Host ("  ok     " + $c[0]) }
        else { Write-Host ("  FALTA  " + $c[0] + "  (esperado: " + $c[1] + ")"); $bad++ }
    }
    # O texto da pilha tem de chegar inteiro (a /lib/net lia so 96 bytes e cortava as linhas eth* no Pi).
    $mb = [regex]::Match($serial, 'INFO info_bytes_dhcp: (\d+) bytes')
    if ($mb.Success -and [int]$mb.Groups[1].Value -gt 96) { Write-Host ("  ok     texto da pilha inteiro (" + $mb.Groups[1].Value + " bytes)") }
    else { Write-Host '  FALTA  texto da pilha com mais de 96 bytes (info_bytes_dhcp)'; $bad++ }
    if ($serial -match 'panic') { Write-Host '  FALHA  panic na saida'; $bad++ }
} finally {
    Stop-Process $server -Force -ErrorAction SilentlyContinue
    Remove-Item $web -Recurse -Force -ErrorAction SilentlyContinue
}

# ---- 3) gating: a biblioteca so entra se um app escolhido a declara ---------------------------
function Get-EmbeddedLibs([string]$DeckDir) {
    & (Join-Path $PSScriptRoot 'build.ps1') -Board pi500 -Deck $DeckDir | Out-Null
    $f = Get-ChildItem (Join-Path $root 'target\aarch64-unknown-none-softfloat\release\build') -Recurse -Filter programs.rs |
         Where-Object { $_.FullName -like '*\build\leanos*' } | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    $text = Get-Content $f.FullName -Raw
    $m = [regex]::Match($text, 'pub const LIBS:[^=]*=\s*&\[(.*?)\];', 'Singleline')
    return [regex]::Matches($m.Groups[1].Value, '\("([A-Za-z0-9]+)"') | ForEach-Object { $_.Groups[1].Value.ToLower() }
}
$deckWith = Join-Path ([IO.Path]::GetTempPath()) ('leanos-deck-' + (Get-Random))
Copy-Item (Join-Path $PSScriptRoot 'testdata\deck') $deckWith -Recurse
$without = @(Get-EmbeddedLibs (Join-Path $PSScriptRoot 'testdata\deck'))
Add-Content (Join-Path $deckWith 'APPS.TXT') 'NETDEMO'
$with = @(Get-EmbeddedLibs $deckWith)
Remove-Item $deckWith -Recurse -Force -ErrorAction SilentlyContinue
if ($without -notcontains 'net') { Write-Host '  ok     sem app que usa a rede: /LIB/NET fora da imagem' }
else { Write-Host '  FALHA  /LIB/NET entrou na imagem sem nenhum app que a use'; $bad++ }
if ($with -contains 'net') { Write-Host '  ok     com o netdemo selecionado: /LIB/NET entra na imagem' }
else { Write-Host '  FALHA  /LIB/NET ficou de fora com o netdemo selecionado'; $bad++ }

if ($bad -gt 0) { Write-Host "$bad problema(s). Veja out\test-serial.txt"; exit 1 }
Write-Host 'Rede ok.'
