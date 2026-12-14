# Mede no QEMU (raspi4b) o laco do rig depois da remocao de MIDI/tela/presets (docs/MEMORIA_RIG.md, secao 10): heap por bloco e por volta, custo por bloco,
# maior volta; `rig sim` do pacote com linhas `midi` (aceitas e ignoradas) e o `rig vivo` com `tela=1 grava_s=1` (tokens aceitos e ignorados).
# Usa `rig memlaco`; nao grava no cartao nem toca em out\sdroot: usa out\qemu-memlaco\. Nao precisa de modelo nem IR.
# ATENCAO: no QEMU os tempos NAO representam o Pi 500 (so servem para comparar antes x depois).
#   .\scripts\qemu-memlaco-test.ps1 [-Seconds 240] [[-Seg 5] [-Block 64] [-SemBuild] [-Rotulo depois]
param([int]$Seconds = 240, [int]$Seg = 5, [int]$Block = 64, [switch]$SemBuild, [string]$Rotulo = 'medida')
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root 'out\qemu-memlaco'
New-Item -ItemType Directory -Force $work | Out-Null
$extra = Join-Path $work 'extra'
Remove-Item $extra -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $extra | Out-Null

if (-not $SemBuild) {
    & powershell -NoProfile -File (Join-Path $root 'scripts\build.ps1') -Board qemu | Select-Object -Last 2
    & cargo build --release --manifest-path user/Cargo.toml --target-dir target/user-fp --target aarch64-unknown-none --features fp --bin rig 2>&1 | Select-Object -Last 1
    Copy-Item 'target\user-fp\aarch64-unknown-none\release\rig' 'target\user\aarch64-unknown-none-softfloat\release\rig' -Force
    & powershell -NoProfile -File (Join-Path $root 'scripts\build-plugins.ps1') | Out-Null
}
Copy-Item (Join-Path $root 'out\leanos-qemu.img') (Join-Path $work 'leanos-qemu.img') -Force

# Pacote: 2 boards (estagios internos + plugin eq), com todos os tipos de mapa MIDI
@"
lops-rig 1
name "memmidi"
sample_rate 48000
block $Block

midi cc 7 volume -60 6
midi cc 8 in_gain -12 12
midi cc 9 param com.leanos.eq freq 200 2000
midi note 36 mute
midi pc board
midi cc 20 next

board "interno: gate + 2 eq"
  gate -60 6 1 50 100 -80
  eq peak 800 3 1.0
  eq highshelf 6000 -3 0.707
end
board "plugin: eq"
  plugin com.leanos.eq kind=4 freq=800 gain=3 q=1
end
"@ | Set-Content (Join-Path $extra 'pk_rig.txt') -Encoding ASCII
Copy-Item (Join-Path $root 'out\plugins\eq.plg') (Join-Path $extra 'eq.plg')
@"
mkdir /plugins
cp /eq.plg /plugins/eq.plg
mkdir /pk
cp /pk_rig.txt /pk/rig.txt
date
rig memlaco /pk seg=$Seg block=$Block
rig sim /pk n=300
rig /pk parar=3
echo ROTEIRO-RIG-APP-SAIU
rig vivo /dados/vivo pacote=/pk secs=5 block=$Block tela=1 grava_s=1
date
echo FIM-TESTE
"@ | Set-Content (Join-Path $extra 'init.sh') -Encoding ASCII
'sh' | Set-Content (Join-Path $extra 'autostart') -Encoding ASCII
$env:LEANOS_SD_EXTRA = $extra
& powershell -NoProfile -File (Join-Path $root 'scripts\make-sd-image.ps1') -Out (Join-Path $work 'sd.img') | Select-Object -Last 1
Copy-Item (Join-Path $root 'out\qemu-raspi4b.dtb') (Join-Path $work 'qemu-raspi4b.dtb') -Force -ErrorAction SilentlyContinue
if (-not (Test-Path (Join-Path $work 'qemu-raspi4b.dtb'))) { & powershell -NoProfile -File (Join-Path $root 'scripts\make-qemu-dtb.ps1') | Out-Null; Copy-Item (Join-Path $root 'out\qemu-raspi4b.dtb') (Join-Path $work 'qemu-raspi4b.dtb') -Force }

$serial = Join-Path $work 'serial.txt'
Remove-Item $serial -Force -ErrorAction SilentlyContinue
$short = (New-Object -ComObject Scripting.FileSystemObject).GetFolder($work).ShortPath.Replace('\', '/')
$qemu = (Get-Command qemu-system-aarch64 -ErrorAction SilentlyContinue).Source
if (-not $qemu) { $qemu = 'C:\Program Files\qemu\qemu-system-aarch64.exe' }
$qargs = @('-M', 'raspi4b', '-kernel', "`"$short/leanos-qemu.img`"", '-dtb', "`"$short/qemu-raspi4b.dtb`"",
           '-serial', "file:$short/serial.txt", '-display', 'none', '-monitor', 'none',
           '-drive', "`"file=$short/sd.img,if=sd,format=raw`"")
$p = Start-Process $qemu -ArgumentList $qargs -PassThru -NoNewWindow
$t0 = Get-Date
while (((Get-Date) - $t0).TotalSeconds -lt $Seconds) {
    Start-Sleep -Seconds 3
    $s = Get-Content $serial -ErrorAction SilentlyContinue -Raw
    if ($s -and $s -match 'FIM-TESTE') { break }
}
if (-not $p.HasExited) { Stop-Process $p -Force; $p.WaitForExit(5000) | Out-Null }
Start-Sleep -Seconds 1
$text = Get-Content $serial -ErrorAction SilentlyContinue -Raw
Set-Content (Join-Path $work "serial-$Rotulo.txt") $text
$linhas = @($text -split "`r?`n" | Where-Object { $_ -match '^(MEM |INFO midi_ignorado|rig: |ROTEIRO-RIG-APP-SAIU|INFO vivo |RESULTADO|OK |FALHA )' })
Set-Content (Join-Path $work "resultado-$Rotulo.txt") $linhas
$linhas | ForEach-Object { Write-Host $_ }
if ($text -match 'FIM-TESTE' -and $linhas.Count -gt 0) { exit 0 } else { Write-Host 'FALHOU: nao chegou ao FIM-TESTE (veja serial-' + $Rotulo + '.txt)'; exit 1 }
