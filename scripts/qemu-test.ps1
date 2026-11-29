# Teste automático: compila, roda o QEMU sem janela por alguns segundos,
# salva a saída da UART e um screenshot da tela.
#   .\scripts\qemu-test.ps1                      -> out\test-serial.txt, out\test-screen.png
#   .\scripts\qemu-test.ps1 -Seconds 10 -Features demo_fault
#   .\scripts\qemu-test.ps1 -Board virt -Keys 'o','l','a','ret'   (digita no teclado USB virtual)
param(
    [ValidateSet('raspi4b', 'virt')]
    [string]$Board = 'raspi4b',
    [int]$Seconds = 5,
    [string[]]$Features = @(),
    [string[]]$ExtraArgs = @(),
    [switch]$NoSd,         # roda sem cartão SD (testa os programas embutidos)
    # Teclas para o comando "sendkey" do monitor (ex.: 'a', 'shift-a', 'spc', 'ret'),
    # enviadas depois de $Seconds; o screenshot é tirado 2 s depois.
    [string[]]$Keys = @(),
    # Texto para digitar (convertido em teclas); '|' vira Enter.
    # Ex.: -Type 'help|ls /BIN|'
    [string]$Type = '',
    # virt: põe o teclado atrás de um hub USB (testa o driver de hub)
    [switch]$UsbHub,
    # Comandos do monitor do QEMU em tempos fixos (segundos depois do início), para
    # simular hotplug. Ex.: @{ 5 = 'device_add usb-kbd,bus=xhci.0,port=3,id=kb2'; 9 = 'device_del kb2' }
    [hashtable]$Monitor = @{},
    # Usa este cartao simulado em vez do recem-gerado (testa o que ficou gravado, ex.: /STATE)
    [string]$SdImage = '',
    # virt: liga uma placa de rede virtio-net (testa a pilha /LIB/NET)
    [switch]$Net,
    # Pasta de layout do estudio D6 (LAYOUT.TXT/APPS.TXT/icones): so esses apps entram e o menu sai dele
    [string]$Deck = ''
)

# Converte texto em nomes de tecla do QEMU (layout US).
$special = @{ ' ' = 'spc'; '|' = 'ret'; '/' = 'slash'; '.' = 'dot'; '-' = 'minus'; '&' = 'shift-7';
              '+' = 'shift-equal'; '*' = 'shift-8'; '%' = 'shift-5';
              '_' = 'shift-minus'; ',' = 'comma'; '=' = 'equal'; ':' = 'shift-semicolon' }
foreach ($ch in $Type.ToCharArray()) {
    $s = [string]$ch
    if ($special.ContainsKey($s)) { $Keys += $special[$s] }
    elseif ($s -cmatch '[A-Z]') { $Keys += "shift-$($s.ToLower())" }
    else { $Keys += $s }
}
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$out = Join-Path $root 'out'

$deckArgs = @{}
if ($Deck) { $deckArgs.Deck = $Deck }
if ($Board -eq 'virt') {
    & (Join-Path $PSScriptRoot 'build.ps1') -Board virt -Features $Features @deckArgs | Out-Null
} else {
    & (Join-Path $PSScriptRoot 'build.ps1') -Board qemu -Features $Features @deckArgs | Out-Null
    & (Join-Path $PSScriptRoot 'make-qemu-dtb.ps1') | Out-Null
}

if ($SdImage) { Copy-Item $SdImage (Join-Path $out 'sd.img') -Force }

$qemu = (Get-Command qemu-system-aarch64 -ErrorAction SilentlyContinue).Source
if (-not $qemu) { $qemu = 'C:\Program Files\qemu\qemu-system-aarch64.exe' }
if (-not (Test-Path $qemu)) { throw "qemu-system-aarch64 nao encontrado ($qemu)" }
$falhas = @()

# O monitor do QEMU não lida bem com espaços no caminho: usa uma pasta temporária.
# Pasta exclusiva da execucao: duas execucoes simultaneas nao apagam os arquivos uma da outra.
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("lq{0}" -f (Get-Random -Minimum 100000 -Maximum 999999))
New-Item -ItemType Directory -Force $tmp | Out-Null
$tmpShort = (New-Object -ComObject Scripting.FileSystemObject).GetFolder($tmp).ShortPath -replace '\\', '/'

$port = Get-Random -Minimum 20000 -Maximum 40000
$common = @('-serial', "file:$tmpShort/serial.txt", '-display', 'none', '-monitor', "tcp:127.0.0.1:$port,server,nowait")
if ($Board -eq 'virt') {
    # virt: entra em EL2 e liga cores por PSCI/smc (como o Pi 500); highmem=off põe o
    # PCIe abaixo de 4 GiB; ramfb = tela; qemu-xhci + usb-kbd = controladora e teclado USB.
    $usb = if ($UsbHub) {
        @('-device', 'qemu-xhci,id=xhci', '-device', 'usb-hub,bus=xhci.0,port=1', '-device', 'usb-kbd,bus=xhci.0,port=1.2')
    } else {
        @('-device', 'qemu-xhci,id=xhci', '-device', 'usb-kbd,bus=xhci.0,port=1')
    }
    # -Net: placa virtio-net (virtio-mmio moderno) com rede "user" do QEMU (o PC aparece em 10.0.2.2).
    $nic = if ($Net) {
        @('-global', 'virtio-mmio.force-legacy=false', '-netdev', 'user,id=n0', '-device', 'virtio-net-device,netdev=n0')
    } else {
        @('-nic', 'none')
    }
    $args = @('-M', 'virt,gic-version=2,virtualization=on,highmem=off', '-cpu', 'cortex-a72', '-smp', '4',
              '-m', '1G') + $nic + @('-kernel', "`"$out\leanos-virt.img`"", '-device', 'ramfb') + $usb + $common
} else {
    $args = @('-M', 'raspi4b', '-kernel', "`"$out\leanos-qemu.img`"", '-dtb', "`"$out\qemu-raspi4b.dtb`"") + $common
    if (-not $NoSd) { $args += @('-drive', "`"file=$out\sd.img,if=sd,format=raw`"") }
}
$args += $ExtraArgs
$p = Start-Process $qemu -ArgumentList $args -PassThru -NoNewWindow
$elapsed = 0
foreach ($t in ($Monitor.Keys | Sort-Object { [int]$_ })) {
    Start-Sleep -Seconds ([math]::Max(0, [int]$t - $elapsed)); $elapsed = [int]$t
    try {
        $mc = New-Object Net.Sockets.TcpClient('127.0.0.1', $port)
        $mw = New-Object IO.StreamWriter($mc.GetStream()); $mw.AutoFlush = $true
        Start-Sleep -Milliseconds 300; $mw.WriteLine($Monitor[$t]); Start-Sleep -Milliseconds 300; $mc.Close()
    } catch { Write-Warning "monitor ($($Monitor[$t])): $_"; $falhas += "monitor ($($Monitor[$t])) indisponivel" }
}
Start-Sleep -Seconds ([math]::Max(0, $Seconds - $elapsed))

try {
    $c = New-Object Net.Sockets.TcpClient('127.0.0.1', $port)
    $w = New-Object IO.StreamWriter($c.GetStream()); $w.AutoFlush = $true
    Start-Sleep -Milliseconds 500
    foreach ($k in $Keys) { $w.WriteLine("sendkey $k"); Start-Sleep -Milliseconds 150 }
    if ($Keys.Count -gt 0) { Start-Sleep -Seconds 2 }
    $w.WriteLine("screendump $tmpShort/screen.ppm"); Start-Sleep -Seconds 2
    $w.WriteLine('quit'); Start-Sleep -Milliseconds 500; $c.Close()
} catch { Write-Warning "monitor do QEMU: $_"; $falhas += 'monitor do QEMU indisponivel' }
# Espera o QEMU fechar (e gravar a serial) antes de copiar; mata se travar.
if (-not $p.WaitForExit(10000)) { Stop-Process $p -Force; $p.WaitForExit(5000) | Out-Null; $falhas += 'QEMU nao encerrou sozinho (morto a forca)' }
Remove-Item "$out\test-serial.txt", "$out\test-screen.png" -ErrorAction SilentlyContinue

Copy-Item "$tmp\serial.txt" "$out\test-serial.txt" -Force -ErrorAction SilentlyContinue

# Converte o PPM (formato do screendump) para PNG.
if (Test-Path "$tmp\screen.ppm") {
    Add-Type -AssemblyName System.Drawing
    $b = [IO.File]::ReadAllBytes("$tmp\screen.ppm"); $i = 0; $f = @()
    while ($f.Count -lt 4) {
        $t = ''; while ([char]::IsWhiteSpace([char]$b[$i])) { $i++ }
        while (-not [char]::IsWhiteSpace([char]$b[$i])) { $t += [char]$b[$i]; $i++ }; $f += $t
    }
    $i++; $wd = [int]$f[1]; $ht = [int]$f[2]
    $bmp = New-Object Drawing.Bitmap($wd, $ht, [Drawing.Imaging.PixelFormat]::Format24bppRgb)
    $d = $bmp.LockBits((New-Object Drawing.Rectangle(0, 0, $wd, $ht)), 'WriteOnly', $bmp.PixelFormat)
    $row = New-Object byte[] ($wd * 3)
    for ($y = 0; $y -lt $ht; $y++) {
        [Array]::Copy($b, $i + $y * $wd * 3, $row, 0, $wd * 3)
        for ($x = 0; $x -lt $wd * 3; $x += 3) { $t = $row[$x]; $row[$x] = $row[$x + 2]; $row[$x + 2] = $t }
        [Runtime.InteropServices.Marshal]::Copy($row, 0, [IntPtr]($d.Scan0.ToInt64() + $y * $d.Stride), $wd * 3)
    }
    $bmp.UnlockBits($d); $bmp.Save("$out\test-screen.png", [Drawing.Imaging.ImageFormat]::Png); $bmp.Dispose()
}

Write-Host "--- UART ---"
if (Test-Path "$out\test-serial.txt") { Get-Content "$out\test-serial.txt" -Raw } else { Write-Host "(sem saida)" }

# Criterios minimos de aprovacao: boot com saida na serial e tela capturada.
if (-not (Test-Path "$out\test-serial.txt") -or (Get-Item "$out\test-serial.txt").Length -eq 0) { $falhas += 'serial vazia ou ausente (o kernel nao subiu?)' }
if (-not (Test-Path "$out\test-screen.png")) { $falhas += 'screenshot ausente' }
Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
if ($falhas.Count -gt 0) { throw ("qemu-test FALHOU: " + ($falhas -join '; ')) }
if (Test-Path "$out\test-screen.png") { Write-Host "--- tela: out\test-screen.png ---" }
