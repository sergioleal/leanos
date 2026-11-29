# Testa o app showcase SO PELO TECLADO, sem D6 (QEMU virt com teclado USB virtual): F8 abre o showcase
# (tecla 8 do D6), depois F1/F2/F3 trocam o efeito; uma captura de tela por efeito. Confere a serial
# (um relatorio por efeito) e as capturas (nao vazias, cheias de cor e diferentes entre si).
#   .\scripts\qemu-showcase-test.ps1
param([int]$Seconds = 62)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# O monitor do QEMU nao lida com espacos no caminho: capturas numa pasta temporaria sem espacos.
$shots = Join-Path ([IO.Path]::GetTempPath()) 'leanos-showcase'
New-Item -ItemType Directory -Force $shots | Out-Null
Remove-Item "$shots\*" -ErrorAction SilentlyContinue
$short = (New-Object -ComObject Scripting.FileSystemObject).GetFolder($shots).ShortPath -replace '\\', '/'

$mon = @{
    26 = 'sendkey f8'                          # abre o showcase (plasma)
    36 = "screendump $short/plasma.ppm"
    37 = 'sendkey f2'                          # fractal
    48 = "screendump $short/fractal.ppm"
    49 = 'sendkey f3'                          # particulas
    60 = "screendump $short/particulas.ppm"
}
& (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Seconds $Seconds -Monitor $mon | Out-Null
$serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw -ErrorAction Stop
$bad = 0
foreach ($c in @(
    @('showcase em modo grafico',   '[showcase] modo grafico'),
    @('plasma rodou',               '[showcase] plasma:'),
    @('fractal rodou',              '[showcase] fractal:'),
    @('particulas rodaram',         '[showcase] particulas:'))) {
    if ($serial.Contains($c[1])) { Write-Host ("  ok     " + $c[0]) }
    else { Write-Host ("  FALTA  " + $c[0] + "  (esperado: " + $c[1] + ")"); $bad++ }
}
if ($serial -match 'panic') { Write-Host "  FALHA  panic na saida"; $bad++ }
& python scripts/check-showcase-shots.py $shots
if ($LASTEXITCODE -ne 0) { Write-Host "  FALHA  capturas do showcase"; $bad++ }
if ($bad -gt 0) { Write-Host "$bad problema(s). Veja out\test-serial.txt e $shots"; exit 1 }
Write-Host "Showcase pelo teclado (sem D6): ok."
