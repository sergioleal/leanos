# Gera um device tree (DTB) mínimo para o QEMU raspi4b, que não cria um sozinho.
# O QEMU preenche /memory com o tamanho real da RAM ao carregar (-dtb).
# Formato: https://devicetree-specification.readthedocs.io (capítulo "Flattened Devicetree")
param([string]$Out = (Join-Path (Split-Path -Parent $PSScriptRoot) 'out\qemu-raspi4b.dtb'))
$ErrorActionPreference = 'Stop'

$struct = New-Object System.Collections.Generic.List[byte]
$strings = New-Object System.Collections.Generic.List[byte]
$stringOffsets = @{}

# [long]: no PowerShell 5.1, 0xD00DFEED vira Int32 negativo; os bytes saem certos mesmo assim.
function Add-U32([System.Collections.Generic.List[byte]]$buf, [long]$v) {
    $buf.Add([byte](($v -shr 24) -band 0xFF)); $buf.Add([byte](($v -shr 16) -band 0xFF))
    $buf.Add([byte](($v -shr 8) -band 0xFF)); $buf.Add([byte]($v -band 0xFF))
}
function Add-Pad4([System.Collections.Generic.List[byte]]$buf) { while ($buf.Count % 4) { $buf.Add(0) } }
function Get-StrOff([string]$name) {
    if (-not $stringOffsets.ContainsKey($name)) {
        $stringOffsets[$name] = $strings.Count
        $strings.AddRange([Text.Encoding]::ASCII.GetBytes($name)); $strings.Add(0)
    }
    $stringOffsets[$name]
}
function Begin-Node([string]$name) {
    Add-U32 $struct 1; $struct.AddRange([Text.Encoding]::ASCII.GetBytes($name)); $struct.Add(0); Add-Pad4 $struct
}
function End-Node { Add-U32 $struct 2 }
function Add-Prop([string]$name, [byte[]]$value) {
    Add-U32 $struct 3; Add-U32 $struct $value.Length; Add-U32 $struct (Get-StrOff $name)
    $struct.AddRange($value); Add-Pad4 $struct
}
function Str([string]$s) { [byte[]]([Text.Encoding]::ASCII.GetBytes($s) + 0) }
function Cells([uint32[]]$cells) {
    $b = New-Object System.Collections.Generic.List[byte]; foreach ($c in $cells) { Add-U32 $b $c }; [byte[]]$b.ToArray()
}

Begin-Node ''
Add-Prop 'compatible' (Str 'raspberrypi,4-model-b')
Add-Prop 'model' (Str 'RustOS QEMU raspi4b')
Add-Prop '#address-cells' (Cells 2)
Add-Prop '#size-cells' (Cells 1)
Begin-Node 'chosen'; End-Node
Begin-Node 'memory@0'
Add-Prop 'device_type' (Str 'memory')
Add-Prop 'reg' (Cells @(0, 0, 0x3C000000))   # valor provisório; o QEMU sobrescreve
End-Node
End-Node
Add-U32 $struct 9   # FDT_END

$hdrSize = 40; $rsvOff = 40; $rsvSize = 16; $structOff = $rsvOff + $rsvSize
$stringsOff = $structOff + $struct.Count; $total = $stringsOff + $strings.Count
$dtb = New-Object System.Collections.Generic.List[byte]
foreach ($v in @(0xD00DFEED, $total, $structOff, $stringsOff, $rsvOff, 17, 16, 0, $strings.Count, $struct.Count)) { Add-U32 $dtb $v }
$dtb.AddRange([byte[]]::new($rsvSize))   # bloco de reservas vazio (entrada terminadora)
$dtb.AddRange($struct); $dtb.AddRange($strings)

New-Item -ItemType Directory -Force (Split-Path $Out) | Out-Null
[IO.File]::WriteAllBytes($Out, $dtb.ToArray())
Write-Host "DTB: $Out ($total bytes)"
