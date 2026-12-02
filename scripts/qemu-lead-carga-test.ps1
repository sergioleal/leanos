# Teste de regressao (QEMU raspi4b) da FOME DE THREAD sob carga (duas variantes de medida: laco de usuario e dentro da thread de audio): o `rig lead carga` com um aparelho de audio FALSO
# (feature rigk_fake: laco saida -> entrada, thread rt como a de audio real) tem de manter TODOS os passos do modo tardio
# estaveis com 2 processos `rig spin` ocupando a CPU. Com o escalonador antigo (afinidade que deixava a thread atual
# ganhar sempre) os passos tardios depois da transicao ficavam NADA VOLTOU (docs/AUDIO.md §13).
#   .\scripts\qemu-lead-carga-test.ps1            ->  imprime PASSOU ou FALHOU (codigo de saida 0 / 1)
# Nao grava no cartao nem toca em out\sdroot: usa out\qemu-lead\.
param([int]$Seconds = 240)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$work = Join-Path $root 'out\qemu-lead'
New-Item -ItemType Directory -Force $work | Out-Null
$extra = Join-Path $work 'extra'
Remove-Item $extra -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $extra | Out-Null

# programas de usuario (o rig e hardfloat) e o kernel com o aparelho falso
& cargo build --release --manifest-path user/Cargo.toml --target-dir target/user 2>&1 | Select-Object -Last 1
& cargo build --release --manifest-path user/Cargo.toml --target-dir target/user-fp --target aarch64-unknown-none --features fp --bin rig 2>&1 | Select-Object -Last 1
Copy-Item 'target\user-fp\aarch64-unknown-none\release\rig' 'target\user\aarch64-unknown-none-softfloat\release\rig' -Force
& powershell -NoProfile -File (Join-Path $root 'scripts\build-plugins.ps1') | Out-Null
& cargo build --release --features board_qemu,rigk_fake --target-dir target/fake-qemu 2>&1 | Select-Object -Last 1
$objcopy = Join-Path ((& rustc --print sysroot).Trim()) 'lib\rustlib\x86_64-pc-windows-msvc\bin\llvm-objcopy.exe'
& $objcopy -O binary 'target\fake-qemu\aarch64-unknown-none-softfloat\release\leanos' (Join-Path $work 'leanos-qemu.img')

Copy-Item (Join-Path $root 'sdcard\files\testes\rig\teste.sh') (Join-Path $extra 'rteste.sh')
@'
mkdir /rt
source /rteste.sh /rt lead carga
mkdir /rt2
source /rteste.sh /rt2 lead carga3 kernel
cat /rt/lead.txt
cat /rt2/lead.txt
echo FIM-TESTE
'@ | Set-Content (Join-Path $extra 'init.sh') -Encoding ASCII
'sh' | Set-Content (Join-Path $extra 'autostart') -Encoding ASCII
$env:LEANOS_SD_EXTRA = $extra
& powershell -NoProfile -File (Join-Path $root 'scripts\make-sd-image.ps1') -Out (Join-Path $work 'sd.img') | Select-Object -Last 1
Copy-Item (Join-Path $root 'out\qemu-raspi4b.dtb') (Join-Path $work 'qemu-raspi4b.dtb') -Force

# QEMU
$serial = Join-Path $work 'serial.txt'
Remove-Item $serial -Force -ErrorAction SilentlyContinue
$short = (New-Object -ComObject Scripting.FileSystemObject).GetFolder($work).ShortPath -replace '\\', '/'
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
$lines = @($text -split "`n" | Where-Object { $_ -match '^RESUMO lead .* tardio' } | Select-Object -First 8)
$lines | ForEach-Object { Write-Host $_ }
$bad = @($lines | Where-Object { $_ -match 'NADA VOLTOU' -or $_ -notmatch 'perdas 0/' })
if ($lines.Count -ge 8 -and $bad.Count -eq 0) { Write-Host 'PASSOU: os passos tardios sob carga ficaram estaveis nas DUAS variantes de medida (laco de usuario e dentro da thread de audio)'; exit 0 }
Write-Host ("FALHOU: {0} passos tardios lidos, {1} instaveis (fome da thread de audio sob carga?)" -f $lines.Count, $bad.Count)
exit 1
