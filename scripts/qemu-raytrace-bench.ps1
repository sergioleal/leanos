# Mede o custo do ray tracer no QEMU (virt, 4 nucleos) com UMA thread, em nanossegundos de relogio VIRTUAL por pixel
# (QEMU com -icount: o tempo vira funcao do numero de instrucoes, entao o resultado nao oscila com a carga do PC).
# Abre o app (F11), F6 desliga a escala automatica, F1 = 1 thread; mede com a escala em que parou.
# Compare antes/depois de uma otimizacao. Roda ~2 min por rodada.
#   .\scripts\qemu-raytrace-bench.ps1 [-Runs 1]
param([int]$Runs = 1)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$best = @()
for ($r = 0; $r -lt $Runs; $r++) {
    & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Seconds 130 -ExtraArgs @('-icount', 'shift=1') -Monitor @{ 60 = 'sendkey f11'; 70 = 'sendkey f6'; 75 = 'sendkey f1' } | Out-Null
    $serial = Get-Content (Join-Path $root 'out\test-serial.txt') -Raw
    $vals = @()
    foreach ($m in [regex]::Matches($serial, '\[raytrace\] threads 1 \| \d+ quadros/s \| render (\d+) us \| resolucao 1:(\d+) ')) {
        $us = [double]$m.Groups[1].Value; $s = [int]$m.Groups[2].Value
        $px = [math]::Ceiling(1280 / $s) * [math]::Ceiling(720 / $s)
        $vals += [math]::Round($us * 1000 / $px)
    }
    if ($vals.Count -ge 3) {
        $v = $vals | Sort-Object
        $med = $v[[int][math]::Floor($v.Count / 2)]
        $best += $med
        Write-Host ("  rodada {0}: {1} medidas, mediana {2} ns/pixel" -f ($r + 1), $vals.Count, $med)
    } else { Write-Host "  rodada $($r + 1): poucas medidas ($($vals.Count))" }
}
if ($best.Count -gt 0) {
    $s = $best | Sort-Object
    Write-Host ("CUSTO: {0} ns/pixel (1 thread, tempo virtual)" -f $s[0])
}
