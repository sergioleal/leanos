# Historico do shell entre DOIS boots do mesmo disco (QEMU raspi4b + FAT32 + exFAT /dados), e sem /dados:
#   .\scripts\qemu-historico-test.ps1
# Boot 1 (init.sh): zera o historico, acrescenta comandos (history -s), grava (-w) e deixa a marca /dados/hist_marca.
# Boot 2 (MESMO disco, out\sd.img): o shell abre, carrega /dados/historico_sh.txt sozinho; o init.sh mostra `history` e as expansoes.
# Boot 3 (disco so com a FAT32, sem /dados): o shell funciona igual, sem erro. O cartao real nunca recebe nada daqui.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$extra = Join-Path $env:TEMP 'leanos-historico'
Remove-Item $extra -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory $extra | Out-Null
$h1 = @'
write /dados/hist_marca x
history -c
history -s echo persiste-um
history -s ls /dados
history -s echo persiste-dois
history -w
echo ==B1-FIM==
'@
$h2 = @'
echo ==B2-INI==
history
echo B2-ULT=[$(history -p '!?persiste-dois')]
echo B2-NUM=[$(history -p '!1')]
echo B2-PRE=[$(history -p '!ls')]
echo ==B2-FIM==
'@
$h3 = @'
echo ==B3-INI==
history -s echo sem-dados
history -w
echo B3-GRAVOU=$?
history
history -c
echo B3-LIMPOU=$?
echo ==B3-FIM==
'@
[IO.File]::WriteAllText((Join-Path $extra 'h1.sh'), ($h1 -replace "`r", ''))
[IO.File]::WriteAllText((Join-Path $extra 'h2.sh'), ($h2 -replace "`r", ''))
[IO.File]::WriteAllText((Join-Path $extra 'h3.sh'), ($h3 -replace "`r", ''))
$initCom = @'
sleep 40
drain
test -f /dados/hist_marca && source /h2.sh || source /h1.sh
'@
$initSem = @'
sleep 40
drain
source /h3.sh
'@
$storepack = Join-Path $root 'store\target\x86_64-pc-windows-msvc\release\storepack.exe'
if (-not (Test-Path $storepack)) { throw "storepack nao compilado ($storepack)" }
$img = Join-Path $env:TEMP 'leanos-historico.img'
$bad = 0
function Rodar([string]$imagem, [int]$seg) {
    & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Seconds $seg -Features demo_deck -SdImage $imagem | Out-Null
    return (Get-Content (Join-Path $root 'out\test-serial.txt') -Raw)
}
function InitSh([string]$texto) { [IO.File]::WriteAllText((Join-Path $extra 'init.sh'), ($texto -replace "`r", '')) }
$env:LEANOS_SD_EXTRA = $extra   # o init.sh e os h*.sh entram na FAT quando a imagem e feita
try {
InitSh $initCom
& (Join-Path $PSScriptRoot 'build.ps1') -Board qemu -Features demo_deck | Out-Null
& (Join-Path $PSScriptRoot 'make-sd-image.ps1') -Out $img | Out-Null
$fs = [IO.File]::Open($img, 'Open', 'ReadWrite'); $fs.SetLength(128MB); $fs.Close()
& $storepack mkexfat $img 131072 131072 | Out-Null

$s1 = Rodar $img 90
if ($s1 -notmatch '==B1-FIM==') { Write-Host "  FALTA  boot 1 nao terminou (sem ==B1-FIM==)"; $bad++ } else { Write-Host "  ok     boot 1: historico gravado" }
# Boot 2: o MESMO disco, que o QEMU acabou de modificar (out\sd.img).
# (o build do qemu-test recria out\sd.img: guarda a copia que o boot 1 deixou e a usa como disco do boot 2)
Copy-Item (Join-Path $root 'out\sd.img') $img -Force
$s2 = Rodar $img 90
$m = [regex]::Match($s2, '(?s)==B2-INI==(.*?)==B2-FIM==')
if (-not $m.Success) { Write-Host "  FALTA  boot 2 nao terminou (sem ==B2-FIM==)"; $bad++ }
else {
    $b2 = $m.Groups[1].Value
    Write-Host $b2
    $esp = [ordered]@{ 'B2-ULT=[echo persiste-dois]' = '!?texto (contem)'; 'B2-NUM=[echo persiste-um]' = '!1 (por numero)'; 'B2-PRE=[ls /dados]' = '!ls (por prefixo)' }
    foreach ($k in $esp.Keys) {
        if ($b2.Contains($k)) { Write-Host "  ok     boot 2: $($esp[$k]) expande do arquivo" } else { Write-Host "  FALTA  boot 2: $($esp[$k]) (esperado $k)"; $bad++ }
    }
    foreach ($c in 'echo persiste-um', 'ls /dados', 'echo persiste-dois') {
        if ($b2.Contains($c)) { Write-Host "  ok     boot 2: history traz '$c'" } else { Write-Host "  FALTA  boot 2: history sem '$c'"; $bad++ }
    }
}
# Boot 3: imagem so com a FAT32 (sem exFAT): sem /dados.
InitSh $initSem
& (Join-Path $PSScriptRoot 'make-sd-image.ps1') -Out $img | Out-Null
$s3 = Rodar $img 90
$m = [regex]::Match($s3, '(?s)==B3-INI==(.*?)==B3-FIM==')
if (-not $m.Success) { Write-Host "  FALTA  boot 3 (sem /dados) nao terminou"; $bad++ }
else {
    $b3 = $m.Groups[1].Value
    Write-Host $b3
    if ($b3 -match 'B3-GRAVOU=0' -and $b3 -match 'B3-LIMPOU=0' -and $b3 -notmatch 'ERRO|erro') { Write-Host "  ok     boot 3: sem /dados o shell funciona igual, sem erro" }
    else { Write-Host "  FALTA  boot 3: sem /dados deu erro ou status != 0"; $bad++ }
}
} finally { Remove-Item Env:\LEANOS_SD_EXTRA -ErrorAction SilentlyContinue }
if ($bad -eq 0) { Write-Host "Historico entre boots: ok." } else { Write-Host "Historico entre boots: $bad falha(s)."; exit 1 }
