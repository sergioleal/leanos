# Coleta tudo que o diagnostico precisa num unico arquivo: out\diag-AAAAMMDD-HHMMSS.txt
# SOMENTE LEITURA no cartao SD (nunca grava nem ejeta). Roda testes de host e um boot no QEMU.
#
#   .\scripts\diag.ps1                         tudo (leva ~1-2 min)
#   .\scripts\diag.ps1 -Drive D:               informa o cartao (senao procura o removivel com leanos.img)
#   .\scripts\diag.ps1 -Notes "D6 nao responde; tela mostra ..."   anota o que voce viu no Pi
#   .\scripts\diag.ps1 -SkipQemu -SkipTests    so estado do repositorio e do cartao
param(
    [string]$Drive = '',
    [string]$Notes = '',
    [switch]$SkipQemu,
    [switch]$SkipTests
)
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$out = Join-Path $root 'out'
New-Item -ItemType Directory -Force $out | Out-Null
$file = Join-Path $out ('diag-' + (Get-Date -Format 'yyyyMMdd-HHmmss') + '.txt')
New-Item -ItemType File -Force $file | Out-Null

function Say([string]$t) { Add-Content -Path $file -Value $t -Encoding UTF8; Write-Host $t }
function Section([string]$t) { Say ''; Say ('=== ' + $t + ' ===') }
function Run([string]$title, [scriptblock]$b) {
    Section $title
    try { & $b 2>&1 | ForEach-Object { "$_" } | ForEach-Object { Add-Content -Path $file -Value $_ -Encoding UTF8 } }
    catch { Say "ERRO: $_" }
}

Say "LeanOS diag - $(Get-Date -Format 's') - $env:COMPUTERNAME"
if ($Notes) { Section 'Anotacoes do usuario'; Say $Notes }

# ---------------------------------------------------------------- repositorio
Run 'Git: commit e arvore' {
    git log --oneline -8
    '--- status ---'
    git status --short
}
Run 'Ferramentas' { rustc --version; cargo --version }
Run 'Sessoes mexendo em arquivos de driver/USB (alteracoes nao commitadas)' {
    git diff --stat -- src/drivers src/main.rs src/syscall.rs src/fs user/src/bin/home.rs user/src/lib.rs
}
Run 'Commits recentes que tocam D6/USB/menu' {
    git log --oneline -8 -- src/drivers/deck_d6.rs src/drivers/usb_hid.rs src/drivers/usb user/src/bin/home.rs user/deck_assets
}

# ---------------------------------------------------------------- imagem local
Run 'Imagem local out\sdroot (MANIFEST)' {
    $m = Join-Path $out 'sdroot\MANIFEST.txt'
    if (Test-Path $m) { Get-Content $m } else { 'out\sdroot nao existe (rode sd-stage.ps1 -Build)' }
}

# ---------------------------------------------------------------- cartao (leitura)
Section 'Cartao SD (somente leitura)'
$d = $Drive
if (-not $d) {
    foreach ($v in Get-Volume | Where-Object { $_.DriveType -eq 'Removable' -and $_.DriveLetter }) {
        $l = $v.DriveLetter + ':'
        if ((Test-Path "$l\leanos.img") -or (Test-Path "$l\start4.elf")) { $d = $l; break }
    }
}
if (-not $d) {
    Say 'Nenhum cartao com leanos.img/start4.elf encontrado (cartao nao conectado?).'
} else {
    $d = $d.TrimEnd('\')
    Say "Cartao: $d"
    Run 'Volume' { Get-Volume -DriveLetter $d.Substring(0, 1) | Format-List DriveLetter, FileSystemLabel, FileSystem, Size, SizeRemaining, HealthStatus }
    Run 'Particao' { Get-Partition -DriveLetter $d.Substring(0, 1) | Format-List PartitionNumber, Type, Size, Offset }
    Run 'config.txt do cartao' { Get-Content "$d\config.txt" }
    Run 'Arquivos na raiz' { Get-ChildItem "$d\" -File | Select-Object Name, Length, LastWriteTime | Format-Table -AutoSize }
    Run 'BIN no cartao' { Get-ChildItem "$d\BIN" -File -ErrorAction SilentlyContinue | Select-Object Name, Length | Format-Table -AutoSize }
    Section 'Cartao x imagem local (hash SHA-256)'
    $src = Join-Path $out 'sdroot'
    if (Test-Path $src) {
        $diff = 0
        foreach ($f in Get-ChildItem $src -Recurse -File | Where-Object { $_.Name -ne 'MANIFEST.txt' }) {
            $rel = $f.FullName.Substring($src.Length + 1)
            $dest = Join-Path ($d + '\') $rel
            if (-not (Test-Path $dest)) { Say "FALTA NO CARTAO  $rel"; $diff++; continue }
            if ((Get-FileHash $dest -Algorithm SHA256).Hash -ne (Get-FileHash $f.FullName -Algorithm SHA256).Hash) { Say "DIFERENTE        $rel"; $diff++ }
        }
        if ($diff -eq 0) { Say 'Cartao identico a out\sdroot.' } else { Say "$diff arquivo(s) diferem: o cartao nao e a imagem local atual." }
    }
    Run 'Arquivos do estado dos apps (/STATE) e screenshots' {
        Get-ChildItem "$d\STATE" -Recurse -ErrorAction SilentlyContinue | Select-Object FullName, Length
        Get-ChildItem "$d\" -Filter 'SCR*.BMP' -ErrorAction SilentlyContinue | Select-Object Name, Length
    }
}

# ---------------------------------------------------------------- testes de host
if (-not $SkipTests) {
    $t = 'x86_64-pc-windows-msvc'
    Run 'Teste de host: ELF' { cargo test --offline --manifest-path tests/elf_host/Cargo.toml --target $t 2>&1 | Select-String 'test |test result|error|panicked' }
    Run 'Teste de host: FAT32' { cargo test --offline --manifest-path tests/fat_host/Cargo.toml --target $t 2>&1 | Select-String 'test |test result|error|panicked' }
    Run 'Teste de host: NAM (referencias obrigatorias)' {
        $env:NAM_REQUIRE_REFS = '1'
        cargo test --offline --release --manifest-path nam/Cargo.toml --target $t 2>&1 | Select-String 'test result|FAILED|panicked|error'
        Remove-Item Env:NAM_REQUIRE_REFS
    }
}

# ---------------------------------------------------------------- QEMU
if (-not $SkipQemu) {
    Run 'QEMU virt: boot de 10 s (serial)' {
        try { & (Join-Path $PSScriptRoot 'qemu-test.ps1') -Board virt -Seconds 10 | Out-Null } catch { "qemu-test: $_" }
        $s = Join-Path $out 'test-serial.txt'
        if (Test-Path $s) { "serial: $((Get-Item $s).Length) bytes"; Get-Content $s -TotalCount 80 } else { 'sem serial' }
    }
    Run 'QEMU raspi4b + apps + D6 simulado (qemu-apps-test)' {
        & (Join-Path $PSScriptRoot 'qemu-apps-test.ps1') -Seconds 32 2>&1 | Select-String 'ok |FALTA|problema|FALHOU|erro'
        $s = Join-Path $out 'test-serial.txt'
        if (Test-Path $s) { '--- linhas de erro/D6/USB/panic na serial ---'; Select-String -Path $s -Pattern 'panic|erro|falha|deck|d6|usb|invalid|exce' -SimpleMatch:$false | Select-Object -First 60 | ForEach-Object { $_.Line } }
    }
}

Section 'Fim'
Say "Relatorio: $file"
Say 'Envie este arquivo (ou cole o conteudo) na conversa. Nada foi gravado no cartao.'
