# Roda um passo do fluxo do cartao achando o cartao sozinho (usado pelas teclas do estudio D6,
# mas serve na mao). So age em disco REMOVIVEL com cara de Raspberry Pi (start4.elf ou o dtb do Pi 500).
#
#   .\scripts\sd-run.ps1 -Step stage      exporta o layout do estudio e monta a imagem local (compila antes)
#   .\scripts\sd-run.ps1 -Step dryrun     mostra o que o install mudaria (nao grava)
#   .\scripts\sd-run.ps1 -Step install    grava no cartao (pede confirmacao)
#   .\scripts\sd-run.ps1 -Step storedry  mostra o plano da regiao crua 0xDA (pacote + log; nao grava)
#   .\scripts\sd-run.ps1 -Step store     grava o pacote na regiao crua (pede confirmacao e o UAC); -Dados <pasta VSTBoard>
#   .\scripts\sd-run.ps1 -Step eject      ejeta o cartao
#   .\scripts\sd-run.ps1 -Step all        stage + dryrun + (confirma) install + eject
#   .\scripts\sd-run.ps1 -Step wipe       ZERA o cartao inteiro (pede para digitar APAGAR e o UAC)
#   -Drive D: forca a unidade (se houver mais de um removivel)
param(
    [Parameter(Mandatory)] [ValidateSet('status', 'stage', 'dryrun', 'install', 'eject', 'all', 'wipe', 'storedry', 'store')] [string]$Step,
    [string]$Drive,
    # Pasta de dados do VSTBoard de onde o pacote da regiao crua e importado (passos storedry/store).
    [string]$Dados = 'C:\tmp\apps\vstboard\dados',
    # Pula a pergunta s/N: quem chama (a UI do estudio, que ja confirmou no navegador) responde por ela.
    [switch]$Yes
)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)

function Find-Card {
    if ($Drive) { return $Drive.Trim().TrimEnd('\', ':').ToUpper() + ':' }
    $found = @(Get-Volume | Where-Object { $_.DriveType -eq 'Removable' -and $_.DriveLetter } | Where-Object {
        $r = "$($_.DriveLetter):\"
        (Test-Path ($r + 'start4.elf')) -or (Test-Path ($r + 'bcm2712-rpi-500.dtb'))
    })
    if ($found.Count -eq 0) { throw 'nenhum cartao do Raspberry Pi encontrado (removivel com start4.elf)' }
    if ($found.Count -gt 1) { throw 'mais de um cartao encontrado; use -Drive X:' }
    "$($found[0].DriveLetter):"
}

# Exporta o perfil LeanOS do estudio D6 (icones + LAYOUT.TXT) para sdcard\files\DECK, que o
# sd-stage copia para a imagem local. Sem o estudio no PC, so avisa e segue.
function Export-Deck {
    $exp = 'C:\tmp\d6\exportar-leanos.py'
    if (-not (Test-Path $exp)) { Write-Host '(estudio D6 nao encontrado: layout do deck nao atualizado)'; return }
    $out = Join-Path (Get-Location) 'sdcard\files\DECK'
    & python $exp --out $out
    if ($LASTEXITCODE -ne 0) { throw 'exportar-leanos.py falhou' }
}

function Confirm-Write($d) {
    if ($Yes) { return }
    $label = (Get-Volume -DriveLetter $d.TrimEnd(':')).FileSystemLabel
    $a = Read-Host "Gravar o LeanOS no cartao $d ($label)? [s/N]"
    if ($a -notmatch '^[sSyY]') { throw 'cancelado: nada foi gravado' }
}

try {
    switch ($Step) {
        'status'  { $d = Find-Card; Write-Host ("Cartao: {0} ({1})" -f $d, (Get-Volume -DriveLetter $d.TrimEnd(':')).FileSystemLabel) }
        'stage'  { Export-Deck; & .\scripts\sd-stage.ps1 -Build }
        'dryrun'  { & .\scripts\sd-install.ps1 -Drive (Find-Card) -DryRun }
        'install' { $d = Find-Card; & .\scripts\sd-install.ps1 -Drive $d -DryRun; Confirm-Write $d; & .\scripts\sd-install.ps1 -Drive $d }
        'wipe'    {
            $d = try { Find-Card } catch { $null }
            $empty = $null
            if (-not $d) {
                # Cartao ja apagado (sem particoes, p.ex. um wipe que parou no meio): acha o unico disco USB/SD vazio.
                $empty = @(Get-Disk | Where-Object {
                    $_.BusType -in 'USB', 'SD', 'MMC' -and -not $_.IsSystem -and -not $_.IsBoot -and
                    $_.Size -gt 0 -and $_.Size -lt 512GB -and
                    (@(Get-Partition -DiskNumber $_.Number -ErrorAction SilentlyContinue).Count -eq 0) })
                if ($empty.Count -ne 1) { throw 'nenhum cartao do Raspberry Pi encontrado (nem um disco USB/SD vazio)' }
            }
            $alvo = if ($d) { "O CARTAO $d INTEIRO (todas as particoes)" } else { "O DISCO $($empty[0].Number) (sem particoes)" }
            if (-not $Yes) {
                $a = Read-Host "ISTO APAGA $alvo. Digite APAGAR"
                if ($a -cne 'APAGAR') { throw 'cancelado: nada foi apagado' }
            }
            if ($d) { & .\scripts\sd-wipe.ps1 -Drive $d } else { & .\scripts\sd-wipe.ps1 -DiskNumber $empty[0].Number }
        }
        'storedry' { & .\scripts\sd-store.ps1 -Drive (Find-Card) -Dados $Dados -DryRun }
        'store'   {
            $d = Find-Card
            & .\scripts\sd-store.ps1 -Drive $d -Dados $Dados -DryRun
            if (-not $Yes) {
                $a = Read-Host "Gravar o pacote na regiao crua 0xDA do cartao ${d}? [s/N]"
                if ($a -notmatch '^[sSyY]') { throw 'cancelado: nada foi gravado' }
            }
            & .\scripts\sd-store.ps1 -Drive $d -Dados $Dados
        }
        'eject'   { & .\scripts\sd-eject.ps1 -Drive (Find-Card) }
        'all' {
            Export-Deck
            & .\scripts\sd-stage.ps1 -Build
            $d = Find-Card
            & .\scripts\sd-install.ps1 -Drive $d -DryRun
            Confirm-Write $d
            & .\scripts\sd-install.ps1 -Drive $d
            & .\scripts\sd-eject.ps1 -Drive $d
        }
    }
    Write-Host "`n[OK] passo '$Step' concluido." -ForegroundColor Green
} catch {
    Write-Host "`n[ERRO] $($_.Exception.Message)" -ForegroundColor Red
    exit 1
}
