# Mede no QEMU (raspi4b) o custo por bloco dos plugins LOPS gate, eq, octave e delay com `rig sim`, ao lado dos estagios internos
# equivalentes (mesmo codigo). Nao precisa de modelo nem IR. Nao grava no cartao nem toca em out\sdroot: usa out\qemu-plgsim\.
# ATENCAO: no QEMU os tempos NAO representam o Pi 500 (so servem para comparar plugin x estagio interno e para ver que carrega).
#   .\scripts\qemu-plg-sim-test.ps1 [-Seconds 240] [-N 2000] [-Block 64]
param([int]$Seconds = 240, [int]$N = 2000, [int]$Block = 64)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root 'out\qemu-plgsim'
New-Item -ItemType Directory -Force $work | Out-Null
$extra = Join-Path $work 'extra'
Remove-Item $extra -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $extra | Out-Null

& powershell -NoProfile -File (Join-Path $root 'scripts\build.ps1') -Board qemu | Select-Object -Last 2
& cargo build --release --manifest-path user/Cargo.toml --target-dir target/user-fp --target aarch64-unknown-none --features fp --bin rig 2>&1 | Select-Object -Last 1
Copy-Item 'target\user-fp\aarch64-unknown-none\release\rig' 'target\user\aarch64-unknown-none-softfloat\release\rig' -Force
& powershell -NoProfile -File (Join-Path $root 'scripts\build-plugins.ps1') | Out-Null
Copy-Item (Join-Path $root 'out\leanos-qemu.img') (Join-Path $work 'leanos-qemu.img') -Force

# Pacote de teste: cinco boards (interno x plugin) para isolar o custo de cada plugin
@"
lops-rig 1
name "plg-sim gate+eq"
sample_rate 48000
block $Block

board "plugin: gate (so)"
  plugin com.leanos.gate
end
board "interno: 1 eq"
  eq peak 800 3 1.0
end
board "plugin: 1 eq"
  plugin com.leanos.eq kind=4 freq=800 gain=3 q=1
end
board "interno: gate + 3 eq"
  gate -60 6 1 50 100 -80
  eq hp 80 0 0.707
  eq peak 800 3 1.0
  eq highshelf 6000 -3 0.707
end
board "plugin: gate + 3 eq"
  plugin com.leanos.gate
  plugin com.leanos.eq kind=0 freq=80 gain=0 q=0.707
  plugin com.leanos.eq kind=4 freq=800 gain=3 q=1
  plugin com.leanos.eq kind=3 freq=6000 gain=-3 q=0.707
end
board "plugin: octave -12 st"
  plugin com.leanos.octave shift=-12 dry=0 wet=0
end
board "plugin: octave +12 st"
  plugin com.leanos.octave shift=12 dry=0 wet=0
end
board "plugin: octave +7 st"
  plugin com.leanos.octave shift=7 dry=-6 wet=-3
end
board "plugin: delay padrao"
  plugin com.leanos.delay
end
board "plugin: delay 0-100 detune 50"
  plugin com.leanos.delay min=0 max=100 detune=50 dynamics=12 tone=1
end
board "plugin: tuner ligado"
  plugin com.leanos.tuner on=1
end
board "plugin: metronome 120 bpm"
  plugin com.leanos.metronome on=1 bpm=120 beats=4
end
board "plugin: meter"
  plugin com.leanos.meter
end
board "plugin: mute ligado"
  plugin com.leanos.mute mute=1
end
"@ | Set-Content (Join-Path $extra 'pk_rig.txt') -Encoding ASCII
Copy-Item (Join-Path $root 'out\plugins\gate.plg') (Join-Path $extra 'gate.plg')
Copy-Item (Join-Path $root 'out\plugins\eq.plg') (Join-Path $extra 'eq.plg')
Copy-Item (Join-Path $root 'out\plugins\octave.plg') (Join-Path $extra 'octave.plg')
Copy-Item (Join-Path $root 'out\plugins\delay.plg') (Join-Path $extra 'delay.plg')
Copy-Item (Join-Path $root 'out\plugins\tuner.plg') (Join-Path $extra 'tuner.plg')
Copy-Item (Join-Path $root 'out\plugins\metronome.plg') (Join-Path $extra 'metronome.plg')
Copy-Item (Join-Path $root 'out\plugins\meter.plg') (Join-Path $extra 'meter.plg')
Copy-Item (Join-Path $root 'out\plugins\mute.plg') (Join-Path $extra 'mute.plg')
@"
mkdir /plugins
cp /gate.plg /plugins/gate.plg
cp /eq.plg /plugins/eq.plg
cp /octave.plg /plugins/octave.plg
cp /delay.plg /plugins/delay.plg
cp /tuner.plg /plugins/tuner.plg
cp /metronome.plg /plugins/metronome.plg
cp /meter.plg /plugins/meter.plg
cp /mute.plg /plugins/mute.plg
mkdir /pk
cp /pk_rig.txt /pk/rig.txt
date
rig sim /pk n=$N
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
Set-Content (Join-Path $work 'resultado.txt') $text
$i = $text.IndexOf('rig sim')
if ($i -ge 0) { Write-Host $text.Substring($i) } else { Write-Host ($text -split "`n" | Select-Object -Last 40) }
if ($text -match 'FIM-TESTE') { exit 0 } else { Write-Host 'FALHOU: nao chegou ao FIM-TESTE'; exit 1 }
