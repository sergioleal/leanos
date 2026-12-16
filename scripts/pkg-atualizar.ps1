# ATUALIZAR o Pi sem cartao, num script so (docs/UPDATE.md, "Atualizar e coletar sem cartao"): monta o pacote (o que hoje vai ao cartao),
# confere, publica no site de pacotes (Worker leanos-pkg) e confere o que ficou publicado. O Pi baixa e aplica com UM comando,
# `update auto` (apply + install: grava o kernel no slot B, reinicia em tryboot, confirma ou volta sozinho). Nao toca o cartao.
#
#   .\scripts\pkg-atualizar.ps1 -Build                 compila, monta out\sdroot (sd-stage -Build), confere e publica
#   .\scripts\pkg-atualizar.ps1 -Build -Plano mt48x96   idem com o plano de testes da rodada (sdcard\planos\mt48x96.txt)
#   .\scripts\pkg-atualizar.ps1 -SemStage              usa o out\sdroot que ja esta montado (nao remonta)
#   .\scripts\pkg-atualizar.ps1 -DryRun                monta (ou usa) e confere tudo, mas NAO publica
#
# Publicar precisa de `wrangler login` feito uma vez (e a chave de assinatura em ~\.leanos). Recusa pacote com numero <= ao ja publicado
# (o site serve sempre o mais novo; o Pi so instala numero maior que o do cartao). Nada de modelo NAM/IR, chave ou /state vai ao pacote
# (a lista de permissao do pkg_publish.py e o conferido aqui de novo no manifesto). A chave de retorno (retorno.key) fica so no cartao.
param(
    [switch]$Build,
    [string]$Plano = '',
    [switch]$SemStage,
    [switch]$DryRun,
    [switch]$Forcar,
    [string]$Raiz = '',
    [ValidateSet('teste', 'publico')][string]$Canal = 'teste',
    [string]$Site = ''
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
# -Raiz <worktree>: empurra o pacote JA montado em <worktree>\out\sdroot (ex.: os-pkgteste, montado pela gestora com sd-stage); nao remonta.
# -Canal teste (padrao): site PRIVADO leanos-pkgteste, sob um prefixo secreto (~\.leanos\pkgteste.token, fora do git); o pacote de teste NAO vai ao site
#   publico. O manifesto e assinado (a integridade nao depende do segredo); sem TLS o prefixo e so obscuridade, nao confidencialidade. -Canal publico = site leanos-pkg.
$sd = if ($Raiz) { Join-Path $Raiz 'out\sdroot' } else { Join-Path $root 'out\sdroot' }
if ($Raiz) { $SemStage = $true }
$py = Join-Path $PSScriptRoot 'pkg_publish.py'
$token = ''
if ($Canal -eq 'teste') {
    $tf = Join-Path $env:USERPROFILE '.leanos\pkgteste.token'
    if (-not (Test-Path $tf)) { $b = New-Object byte[] 12; [Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($b); Set-Content -Path $tf -Value (([BitConverter]::ToString($b) -replace '-', '').ToLower()) -Encoding ascii }
    $token = (Get-Content $tf -TotalCount 1).Trim()
    if (-not $Site) { $Site = "http://leanos-pkgteste.sergio-leal.workers.dev/$token" }
} elseif (-not $Site) { $Site = 'http://leanos-pkg.sergio-leal.workers.dev' }
function Hhmm { Get-Date -Format 'HH:mm' }
function Passo($t) { Write-Host "[$(Hhmm)] $t" -ForegroundColor Cyan }
function Texto($url) {
    try { return (Invoke-WebRequest -UseBasicParsing -Uri $url -TimeoutSec 30 -Headers @{ 'Cache-Control' = 'no-cache' }).Content } catch { return $null }
}
function Pacote-Do-Manifesto($txt) { $m = [regex]::Match($txt, '(?m)^pacote (\d+)'); if ($m.Success) { [int]$m.Groups[1].Value } else { -1 } }
function Arquivos-Do-Manifesto($txt) { @($txt -split "`n" | Where-Object { $_ -match '^arquivo ' } | ForEach-Object { $_.Trim() } | Sort-Object) }

# 1. montar (o mesmo que ia ao cartao)
if (-not $SemStage) {
    Passo 'montando o pacote (sd-stage)'
    $a = @(); if ($Build) { $a += '-Build' }; if ($Plano) { $a += @('-Plano', $Plano) }
    & powershell -NoProfile -File (Join-Path $PSScriptRoot 'sd-stage.ps1') @a
    if ($LASTEXITCODE -ne 0) { throw 'sd-stage falhou: nada foi publicado' }
}
$ptxt = Join-Path $sd 'pacote.txt'
if (-not (Test-Path $ptxt)) { throw "$ptxt nao existe: rode com -Build (ou sd-stage.ps1 -Build)" }
$linha = (Get-Content $ptxt -TotalCount 1)
$m = [regex]::Match($linha, '#(\d+)'); if (-not $m.Success) { throw "pacote.txt sem numero: $linha" }
$N = [int]$m.Groups[1].Value
Passo "pacote #$('{0:D4}' -f $N) montado ($linha)"

# 2. o que o site ja serve
$pub = Texto "$Site/latest/manifest.txt"
$M = if ($pub) { Pacote-Do-Manifesto $pub } else { 0 }
if ($pub) { Write-Host "  no site agora: pacote #$('{0:D4}' -f $M)" } else { Write-Host '  site sem pacote publicado (ou inacessivel)' }
if ($N -le $M -and -not $Forcar) { throw "o pacote #$N nao e mais novo que o publicado (#$M): o Pi nao o instalaria. Monte um pacote novo (sd-stage numera em sequencia) ou use -Forcar." }

# 3. assinar e conferir localmente (nada enviado)
Passo 'assinando e conferindo (dry-run + verify)'
& python $py --sdroot $sd publish --dry-run; if ($LASTEXITCODE -ne 0) { throw 'pkg_publish dry-run falhou' }
& python $py --sdroot $sd verify (Join-Path $root 'out\pkg'); if ($LASTEXITCODE -ne 0) { throw 'pkg_publish verify falhou' }
$man = Join-Path $root 'out\pkg\manifest.txt'
$ruins = @(Select-String -Path $man -Pattern '\.nbn|\.nbi|\.nam|\.wav|\.key|/state|retorno' -CaseSensitive:$false)
if ($ruins.Count -gt 0) { throw "o manifesto tem arquivo proibido (modelo/IR/chave/state): $($ruins[0].Line)" }
$meu = Arquivos-Do-Manifesto ([IO.File]::ReadAllText($man))
Write-Host "  manifesto: $($meu.Count) arquivos, sem modelo/IR/chave/state"
if ($DryRun) { Write-Host "[$(Hhmm)] -DryRun: nada foi publicado. Para publicar: .\scripts\pkg-atualizar.ps1 -SemStage"; return }

# 4. publicar
Passo "publicando no canal $Canal (wrangler deploy)"
if ($Canal -eq 'teste') {
    $www = Join-Path $root "cloud\pkgteste\public\$token"
    & python $py --sdroot $sd export --www $www
    if ($LASTEXITCODE -eq 0) { Push-Location (Join-Path $root 'cloud\pkgteste'); try { & npx --yes wrangler@4 deploy } finally { Pop-Location } }
} elseif ($Raiz) { throw '-Raiz so com o canal teste (o site publico sai do repo desta sessao)' }
else { & powershell -NoProfile -File (Join-Path $PSScriptRoot 'pkg-publish.ps1') -Site }
if ($LASTEXITCODE -ne 0) { throw 'publicacao falhou (wrangler login feito? veja a mensagem acima); o site continua com o pacote anterior' }

# 5. conferir o que ficou publicado (a propagacao leva alguns segundos)
Passo 'conferindo o publicado'
$ok = $false
for ($i = 1; $i -le 12 -and -not $ok; $i++) {
    $pub = Texto "$Site/latest/manifest.txt"
    if ($pub -and (Pacote-Do-Manifesto $pub) -eq $N) {
        $no = Arquivos-Do-Manifesto $pub
        if ((Compare-Object $meu $no).Count -eq 0) { $ok = $true; break }
    }
    Start-Sleep -Seconds 5
}
if (-not $ok) { throw "o site nao serve o pacote #$N com a mesma lista de arquivos depois de 60 s: NAO mande o Pi atualizar ainda (confira $Site/latest/manifest.txt)" }
$kernel = $meu | Where-Object { $_ -match ' leanos\.img$' } | Select-Object -First 1
if ($kernel) {
    $c = $kernel -split ' '
    try {
        $r = Invoke-WebRequest -UseBasicParsing -Uri "$Site/blobs/$($c[1])" -TimeoutSec 120
        $b = $r.Content; if ($b -isnot [byte[]]) { $ms = New-Object IO.MemoryStream; $r.RawContentStream.Position = 0; $r.RawContentStream.CopyTo($ms); $b = $ms.ToArray() }
        $h = [BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash([byte[]]$b)).Replace('-', '').ToLower()
        if ($h -ne $c[1]) { throw "SHA-256 do kernel publicado difere do manifesto" }
    } catch { throw "kernel do pacote nao baixavel/conferivel no site: $($_.Exception.Message)" }
}
$hist = Join-Path $root 'historico\HISTORICO.md'
if (Test-Path $hist) { Add-Content -Path $hist -Value ("`n### publicado #{0:D4} em {1} - {2}`n" -f $N, $Site, (Get-Date -Format 'yyyy-MM-dd HH:mm')) -Encoding utf8 }
Write-Host ''
Write-Host "[$(Hhmm)] PUBLICADO e conferido: pacote #$('{0:D4}' -f $N) em $Site ($($meu.Count) arquivos)." -ForegroundColor Green
Write-Host 'No Pi (cabo de rede ligado, cartao de testes com /retorno.key), UMA linha:'
if ($Canal -eq 'teste') { Write-Host "    update auto url=leanos-pkgteste.sergio-leal.workers.dev/$token" } else { Write-Host '    update auto' }
Write-Host '  (baixa, confere a assinatura, grava o kernel no slot B e reinicia em tryboot; no boot novo o autorun roda o plano e, ao fim, manda a coleta)'
Write-Host 'No PC, para trazer os resultados sem cartao:'
Write-Host "    .\scripts\coletar-remoto.ps1 -Pacote $N -Esperar 3600"
