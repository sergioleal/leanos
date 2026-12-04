# Atualiza o cartao SD do Raspberry Pi OS com o LeanOS, sem apagar o Linux, a partir da
# imagem local out\sdroot (monte-a com .\scripts\sd-stage.ps1). So copia o que mudou.
#   config.txt (do Linux) -> config-linux.txt
#   + config.txt do LeanOS, leanos.img, /BIN e modelos .NBN, conforme out\sdroot.
#
#   .\scripts\sd-install.ps1 -Drive D: -DryRun    so mostra o que seria copiado/removido
#   .\scripts\sd-install.ps1 -Drive D:            instala / atualiza o LeanOS
#   .\scripts\sd-install.ps1 -Drive D: -Restore   volta a dar boot no Linux
#   .\scripts\sd-install.ps1 -Drive D: -Stage     monta a imagem local (com build) antes
param(
    [Parameter(Mandatory)] [string]$Drive,
    [switch]$Restore,
    [switch]$DryRun,
    [switch]$Stage
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
. (Join-Path $PSScriptRoot 'historico.ps1')   # registra no historico o que foi gravado
$d = $Drive.TrimEnd('\') + '\'

if (-not (Test-Path (Join-Path $d 'start4.elf')) -and -not (Test-Path (Join-Path $d 'bcm2712-rpi-500.dtb'))) {
    throw "$d nao parece a particao de boot de um Raspberry Pi"
}

$cfg = Join-Path $d 'config.txt'
$cfgLinux = Join-Path $d 'config-linux.txt'
$cfgRust = Join-Path $d 'config-leanos.txt'

if ($Restore) {
    if (-not (Test-Path $cfgLinux)) { throw "config-linux.txt nao existe; nada a restaurar" }
    if ($DryRun) { Write-Host '[dry-run] config.txt do LeanOS -> config-leanos.txt; config-linux.txt -> config.txt'; return }
    if (Test-Path $cfg) { Move-Item $cfg $cfgRust -Force }
    Move-Item $cfgLinux $cfg
    Write-Host "Pronto: o cartao volta a iniciar o Raspberry Pi OS. (config do LeanOS guardado em config-leanos.txt)"
    return
}

# Nao grava enquanto outra sessao remonta a imagem local (nem duas gravacoes ao mesmo tempo).
$lock = New-Object System.Threading.Mutex($false, 'Global\LeanOSSdroot')
if (-not $lock.WaitOne(120000)) { throw 'outra sessao esta mexendo em out\sdroot ou gravando o cartao' }
try {
if ($Stage) { & (Join-Path $PSScriptRoot 'sd-stage.ps1') -Build }
$src = Join-Path $root 'out\sdroot'
if (-not (Test-Path (Join-Path $src 'MANIFEST.txt'))) { throw 'imagem local nao existe: rode .\scripts\sd-stage.ps1 -Build (ou use -Stage)' }
Write-Host (Get-Content (Join-Path $src 'MANIFEST.txt') -TotalCount 1)

# Valida a imagem local ANTES de mexer no cartao: sem isso o boot poderia apontar para um arquivo ausente.
foreach ($req in 'config.txt', 'leanos.img', 'bin\home') {
    if (-not (Test-Path (Join-Path $src $req))) { throw "imagem local incompleta: falta $req (rode sd-stage.ps1 -Build)" }
}
if ((Get-Item (Join-Path $src 'leanos.img')).Length -eq 0) { throw 'leanos.img da imagem local esta vazio' }
# A/B do update (docs/UPDATE.md, fase 3): com /pendente.txt o Pi esta no meio de uma troca de kernel (tryboot). Gravar agora
# poderia sobrescrever o slot em teste ou apagar o tryboot.txt; avisa e NAO grava. Ligue o Pi, deixe o update terminar e tente de novo.
if (Test-Path (Join-Path $d 'pendente.txt')) {
    throw "ha uma atualizacao A/B pendente no cartao ($d" + "pendente.txt): ligue o Pi, deixe o update confirmar ou voltar, e rode de novo. Nada foi gravado."
}
$free = (Get-PSDrive $Drive.Substring(0, 1)).Free
$need = (Get-ChildItem $src -Recurse -File | Measure-Object Length -Sum).Sum
if ($null -ne $free -and $free -lt $need) { throw "espaco insuficiente no cartao ($free livres, ate $need necessarios)" }

# Guarda o config.txt do Linux (so se ainda nao foi guardado e se nao for o nosso).
if ((Test-Path $cfg) -and -not (Test-Path $cfgLinux)) {
    if ((Get-Content $cfg -Raw) -notmatch 'kernel=leanos(-rig)?\.img') {
        if ($DryRun) { Write-Host '[dry-run] config.txt do Linux -> config-linux.txt' } else { Move-Item $cfg $cfgLinux }
    }
}

# O sistema de arquivos do LeanOS distingue a caixa (bin != BIN), mas o Windows nao: copiar "bin\calc"
# por cima de um "BIN\CALC" antigo MANTERIA o nome em maiusculas. Antes de copiar, renomeia no cartao
# os nomes que so diferem na caixa (e os screenshots antigos SCRnnnnn.BMP, para nao colidirem com os novos).
$script:renamed = 0
function Fix-Case([string]$srcDir, [string]$dstDir) {
    if (-not (Test-Path $dstDir)) { return }
    foreach ($s in Get-ChildItem $srcDir -Force) {
        if ($s.Name -eq 'MANIFEST.txt') { continue }
        $dst = Get-ChildItem $dstDir -Force | Where-Object { $_.Name -ieq $s.Name -and $_.Name -cne $s.Name } | Select-Object -First 1
        if ($dst) {
            Write-Host ("  caixa    {0} -> {1}" -f $dst.Name, $s.Name)
            $script:renamed++
            if (-not $DryRun) { $tmp = $dst.Name + '.tmp-case'; Rename-Item $dst.FullName $tmp; Rename-Item (Join-Path $dstDir $tmp) $s.Name }
        }
        if ($s.PSIsContainer) { Fix-Case $s.FullName (Join-Path $dstDir $s.Name) }
    }
}
Fix-Case $src $d
foreach ($shot in Get-ChildItem $d -File -ErrorAction SilentlyContinue | Where-Object { $_.Name -cmatch '^SCR\d{5}\.BMP$' }) {
    Write-Host ("  caixa    {0} -> {1}" -f $shot.Name, $shot.Name.ToLower())
    $script:renamed++
    if (-not $DryRun) { $tmp = $shot.Name + '.tmp-case'; Rename-Item $shot.FullName $tmp; Rename-Item (Join-Path $d $tmp) $shot.Name.ToLower() }
}

# Sincroniza: copia so o que e novo ou mudou (tamanho, depois SHA-256). MANIFEST.txt fica so no PC.
$changed = 0; $same = 0
# config.txt por ultimo: o boot so passa a apontar para o LeanOS depois que tudo o mais foi copiado.
$files = Get-ChildItem $src -Recurse -File | Where-Object { $_.Name -ne 'MANIFEST.txt' } |
         Sort-Object { if ($_.FullName.Substring($src.Length + 1) -eq 'config.txt') { 1 } else { 0 } }
foreach ($f in $files) {
    $rel = $f.FullName.Substring($src.Length + 1)
    $dest = Join-Path $d $rel
    $igual = (Test-Path $dest) -and ((Get-Item $dest).Length -eq $f.Length) -and
             ((Get-FileHash $dest -Algorithm SHA256).Hash -eq (Get-FileHash $f.FullName -Algorithm SHA256).Hash)
    if ($igual) { $same++; continue }
    $changed++
    $acao = if (Test-Path $dest) { 'atualiza' } else { 'novo' }
    Write-Host ("  {0,-8} {1}" -f $acao, $rel)
    if (-not $DryRun) {
        $dir = Split-Path $dest
        if (-not (Test-Path $dir)) { New-Item -ItemType Directory -Force $dir | Out-Null }
        Copy-Item $f.FullName $dest -Force
        if ((Get-FileHash $dest -Algorithm SHA256).Hash -ne (Get-FileHash $f.FullName -Algorithm SHA256).Hash) {
            throw "copia corrompida em $rel (o config.txt anterior de boot nao foi trocado se o erro veio antes dele)"
        }
    }
}

# Remove do cartao o que o LeanOS nao tem mais: programas antigos em /BIN e a imagem do nome antigo.
$removed = 0
$binSrc = Join-Path $src 'bin'
foreach ($old in Get-ChildItem (Join-Path $d 'bin') -File -ErrorAction SilentlyContinue) {
    if (-not (Test-Path (Join-Path $binSrc $old.Name))) {
        $removed++
        Write-Host ("  remove   bin\{0}" -f $old.Name)
        if (-not $DryRun) { Remove-Item $old.FullName -Force }
    }
}
$libSrc = Join-Path $src 'lib'
foreach ($old in Get-ChildItem (Join-Path $d 'lib') -File -ErrorAction SilentlyContinue) {
    if (-not (Test-Path (Join-Path $libSrc $old.Name))) {
        $removed++
        Write-Host ("  remove   lib\{0}" -f $old.Name)
        if (-not $DryRun) { Remove-Item $old.FullName -Force }
    }
}
if (-not $DryRun -and (Test-Path (Join-Path $d 'lib')) -and -not (Get-ChildItem (Join-Path $d 'lib') -ErrorAction SilentlyContinue)) {
    Remove-Item (Join-Path $d 'lib') -Force   # nenhuma biblioteca em uso: some a pasta
}
# Estado do A/B do update e restos de testes na RAIZ do cartao que NAO estao na imagem local: slot.txt (um slot B ativo esconderia o
# leanos.img que acabamos de gravar), slot-a/b.txt, tryboot.txt, o kernel do slot B e o /autostart que um teste deixou. So chega aqui
# se NAO ha pendente.txt (verificado antes de copiar). slot.txt sai DEPOIS do leanos.img e do config.txt novos.
foreach ($est in 'slot.txt', 'slot-a.txt', 'slot-b.txt', 'tryboot.txt', 'leanos-b.img', 'autostart') {
    $p = Join-Path $d $est
    if ((Test-Path $p) -and -not (Test-Path (Join-Path $src $est))) { $removed++; Write-Host "  remove   $est (estado do A/B / resto de teste)"; if (-not $DryRun) { Remove-Item $p -Force } }
}
# STATE (maiusculas) e o estado antigo, de antes de o sistema distinguir a caixa: o kernel agora usa /state.
foreach ($legacy in 'rustos.img', 'DECK', 'STATE') {
    $p = Join-Path $d $legacy
    if ((Get-ChildItem $d -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -ceq $legacy }) -and (Test-Path $p)) { $removed++; Write-Host "  remove   $legacy"; if (-not $DryRun) { Remove-Item $p -Recurse -Force } }
}

$prefix = if ($DryRun) { '[dry-run] ' } else { '' }
Write-Host ("{0}{1} copiado(s), {2} igual(is), {3} removido(s)." -f $prefix, $changed, $same, $removed)
if (-not $DryRun) {
    Write-Host "Pronto: LeanOS atualizado em $d. Use Ejetar antes de tirar o cartao."
    Write-InstallHistory $root (Join-Path $root 'out\sdroot') $d $changed $same $removed
}
} finally { $lock.ReleaseMutex() }
