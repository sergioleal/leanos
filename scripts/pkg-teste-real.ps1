# Receita dos pacotes de TESTE da atualizacao real pelo Worker (docs/UPDATE_TESTE_PI.md): monta, assina e confere o pacote da
# rodada de sucesso (marca real1) ou da rodada de falha (marca ruim) a partir de um commit, numa worktree limpa so para isso.
# NAO grava no cartao e NAO publica: a publicacao e o passo seguinte, do usuario (`pkg-publish.ps1 -Site` na aba dele).
#
#   .\scripts\pkg-teste-real.ps1 -Marca real1 -Numero 202                 so confere o plano (nada e criado nem montado)
#   .\scripts\pkg-teste-real.ps1 -Marca real1 -Numero 202 -Montar         monta (SO com a liberacao da gestora: o sd-stage e serial)
#   .\scripts\pkg-teste-real.ps1 -Marca ruim  -Numero 203 -Montar         depois da rodada de sucesso publicada
#
# -Numero tem que ser MAIOR que o /pacote.txt do cartao e e conferido no HISTORICO.md do cartao ja gravado (nao assuma): o sd-stage
# numera em sequencia e o app `update` so instala pacote de numero maior que o do cartao.
# -Base: commit do pacote que ja esta no cartao (o kernel e os apps saem da MESMA arvore; so muda a marca do kernel).
# -Plano: plano de testes inofensivo (padrao `autorun`: so o sh, ~10 s) que o pacote leva; os apps vem do plano e das teclas do estudio.
param(
    [Parameter(Mandatory = $true)][ValidateSet('real1', 'ruim')][string]$Marca,
    [Parameter(Mandatory = $true)][int]$Numero,
    [string]$Base = 'pacote-0201',
    [string]$Plano = 'autorun',
    [string]$Worktree = '',
    [switch]$Montar
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
if (-not $Worktree) { $Worktree = Join-Path (Split-Path -Parent $repo) 'os-pkgteste' }
$commit = (& git -C $repo rev-parse --verify "$Base^{commit}").Trim()
Write-Host "Plano: marca=$Marca  pacote #$('{0:D4}' -f $Numero)  commit $($commit.Substring(0,7)) ($Base)  worktree $Worktree  plano de testes $Plano"
$tam = (& git -C $repo show "${commit}:sdcard/planos/$Plano.txt" | Out-String).Length
if ($LASTEXITCODE -ne 0 -or $tam -eq 0) { throw "plano de testes nao existe no commit: sdcard/planos/$Plano.txt" }
if ($tam -ge 1024) { throw "plano $Plano tem 1 KiB ou mais: o eachline do sh le ate 1023 bytes" }
if (-not $Montar) { Write-Host 'Sem -Montar: nada foi feito. Para montar (so com a liberacao da gestora) acrescente -Montar.'; return }

if (-not (Test-Path $Worktree)) { & git -C $repo worktree add --detach $Worktree $commit | Out-Null }
else {
    if ((& git -C $Worktree status --porcelain | Out-String).Trim()) { throw "worktree $Worktree tem alteracoes nao commitadas" }
    # o git escreve "Previous HEAD position..." no stderr; com ErrorActionPreference=Stop isso virava erro (PowerShell 5.1)
    $ErrorActionPreference = 'Continue'
    & git -C $Worktree checkout --detach $commit 2>$null | Out-Null
    $ErrorActionPreference = 'Stop'
    if ((& git -C $Worktree rev-parse HEAD).Trim() -ne $commit) { throw "checkout para $commit falhou" }
}
# numeracao: o sd-stage usa (maior pNNNN do historico da worktree) + 1; reserva Numero-1
$pk = Join-Path $Worktree 'historico\pacotes'
New-Item -ItemType Directory -Force $pk | Out-Null
$maior = 0
foreach ($f in Get-ChildItem $pk -Filter 'p*.txt') { if ($f.BaseName -match '^p(\d+)$') { $maior = [Math]::Max($maior, [int]$Matches[1]) } }
if ($maior -ge $Numero) { throw "o historico desta worktree ja tem o pacote #$maior (>= $Numero): escolha um numero maior (-Numero)" }
if ($maior -lt ($Numero - 1)) { Set-Content -Path (Join-Path $pk ('p{0:D4}.txt' -f ($Numero - 1))) -Value 'reservado: numero do pacote de teste da atualizacao real' -Encoding ascii }

# a chave de escrita do retorno (so no cartao; ignorada pelo git) vem da copia local ja existente
foreach ($c in @((Join-Path $repo 'sdcard\files\retorno.key'), 'C:\tmp\apps\Raspberry Pi 500\os-0201\sdcard\files\retorno.key')) {
    $dst = Join-Path $Worktree 'sdcard\files\retorno.key'
    if ((Test-Path $c) -and -not (Test-Path $dst)) { Copy-Item $c $dst }
}
Push-Location $Worktree
try {
    $env:LEANOS_MARCA = $Marca
    & powershell -NoProfile -File (Join-Path $Worktree 'scripts\sd-stage.ps1') -Build -Plano $Plano
    if ($LASTEXITCODE -ne 0) { throw 'sd-stage falhou' }
    $pt = (Get-Content (Join-Path $Worktree 'out\sdroot\pacote.txt') -TotalCount 1)
    if ($pt -ne ('pacote #{0:D4}' -f $Numero)) { throw "o sd-stage montou '$pt', esperava pacote #$('{0:D4}' -f $Numero): nada foi publicado" }
    & powershell -NoProfile -File (Join-Path $Worktree 'scripts\pkg-publish.ps1') -DryRun
    if ($LASTEXITCODE -ne 0) { throw 'pkg-publish -DryRun falhou' }
    & powershell -NoProfile -File (Join-Path $Worktree 'scripts\pkg-publish.ps1') -Verify
    if ($LASTEXITCODE -ne 0) { throw 'pkg-publish -Verify falhou' }
    $man = Join-Path $Worktree 'out\pkg\manifest.txt'
    Copy-Item $man (Join-Path $Worktree "out\pkg-$Marca-manifest.txt") -Force
    $ruins = @(Select-String -Path $man -Pattern '\.nbn|\.wav|\.key|/state' -CaseSensitive:$false)
    if ($ruins.Count -gt 0) { throw "o manifesto tem arquivo proibido (modelo/IR/chave/state): $($ruins[0].Line)" }
    Write-Host ''
    Write-Host "Pronto e NAO publicado: pacote #$('{0:D4}' -f $Numero) marca $Marca. Manifesto: $Worktree\out\pkg-$Marca-manifest.txt"
    Get-Content $man | Select-String -Pattern '^pacote |^commit |leanos.img|bin/update|lib/net' | ForEach-Object { '  ' + $_.Line }
    Write-Host 'Publicar (o usuario, na aba dele; so depois de a gestora conferir o manifesto):'
    Write-Host "  cd '$Worktree'; .\scripts\pkg-publish.ps1 -Site"
    Write-Host 'Antes da 1a publicacao, a pasta cloud\pkgsite\public da worktree deve estar vazia ou so ter pacotes mais novos que o do cartao.'
} finally { Pop-Location; Remove-Item Env:\LEANOS_MARCA -ErrorAction SilentlyContinue }
