# Abre o navegador de IRs (somente leitura, só 127.0.0.1). Uso:
#   .\tools\ir-browser\start.ps1 -Lib "C:\caminho\para\Fonts\ir" [-Port 8770]
# ou defina a variavel de ambiente LEANOS_IR_DIR. O indice fica em out\ir_index.json (fora do git).
param([string]$Lib = $env:LEANOS_IR_DIR, [int]$Port = 8770)
if (-not $Lib) { Write-Host "Informe -Lib <pasta das IRs> ou defina LEANOS_IR_DIR"; exit 1 }
$srv = Join-Path $PSScriptRoot 'server.py'
$idx = Join-Path (Split-Path (Split-Path $PSScriptRoot)) 'out\ir_index.json'
Start-Process "http://127.0.0.1:$Port/"
python -I $srv --lib $Lib --port $Port --index $idx
