# Roda um passo do fluxo do cartao achando o cartao sozinho (usado pelas teclas do estudio D6,
# mas serve na mao). So age em disco REMOVIVEL com cara de Raspberry Pi (start4.elf ou o dtb do Pi 500).
#
#   .\scripts\sd-run.ps1 -Step stage      monta a imagem local (compila antes)
#   .\scripts\sd-run.ps1 -Step dryrun     mostra o que o install mudaria (nao grava)
#   .\scripts\sd-run.ps1 -Step install    grava no cartao (pede confirmacao)
#   .\scripts\sd-run.ps1 -Step eject      ejeta o cartao
#   .\scripts\sd-run.ps1 -Step all        stage + dryrun + (confirma) install + eject
#   -Drive D: forca a unidade (se houver mais de um removivel)
param(
    [Parameter(Mandatory)] [ValidateSet('stage', 'dryrun', 'install', 'eject', 'all')] [string]$Step,
    [string]$Drive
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

function Confirm-Write($d) {
    $label = (Get-Volume -DriveLetter $d.TrimEnd(':')).FileSystemLabel
    $a = Read-Host "Gravar o LeanOS no cartao $d ($label)? [s/N]"
    if ($a -notmatch '^[sSyY]') { throw 'cancelado: nada foi gravado' }
}

try {
    switch ($Step) {
        'stage'   { & .\scripts\sd-stage.ps1 -Build }
        'dryrun'  { & .\scripts\sd-install.ps1 -Drive (Find-Card) -DryRun }
        'install' { $d = Find-Card; & .\scripts\sd-install.ps1 -Drive $d -DryRun; Confirm-Write $d; & .\scripts\sd-install.ps1 -Drive $d }
        'eject'   { & .\scripts\sd-eject.ps1 -Drive (Find-Card) }
        'all' {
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
}
