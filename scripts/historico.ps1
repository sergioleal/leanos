# Historico dos pacotes do cartao: cada vez que o sd-stage.ps1 monta a imagem local nasce um "pacote"
# numerado, e cada gravacao no cartao (sd-install.ps1) e registrada. As sessoes leem isto para saber o que
# subiu em cada pacote e o que mudou de um para o outro.
#
#   historico\HISTORICO.md       legivel, em ordem (o mais recente embaixo): pacotes montados e gravacoes
#   historico\pacotes\pNNNN.txt  o MANIFEST de cada pacote (tamanho, hash, caminho de cada arquivo)
#   out\sdroot\pacote.txt        vai junto para o cartao: o proprio cartao diz que pacote ele tem (/pacote.txt)
#
# A pasta historico\ fica fora do git (cada maquina tem o seu). Uso: . (Join-Path $PSScriptRoot 'historico.ps1')

$script:Utf8 = New-Object System.Text.UTF8Encoding($false)

function Get-HistoricoDir([string]$Root) {
    $h = Join-Path $Root 'historico'
    New-Item -ItemType Directory -Force (Join-Path $h 'pacotes') | Out-Null
    $h
}

# Proximo numero de pacote (o sd-stage chama com a trava da imagem local, entao nao ha corrida).
function Get-NextPackageId([string]$Root) {
    $pk = Join-Path (Get-HistoricoDir $Root) 'pacotes'
    $n = 0
    foreach ($f in Get-ChildItem $pk -Filter 'p*.txt') { if ($f.BaseName -match '^p(\d+)$') { $n = [math]::Max($n, [int]$Matches[1]) } }
    'p{0:D4}' -f ($n + 1)
}

# caminho -> "tamanho hash" a partir de um MANIFEST.txt
function Read-Manifest([string]$File) {
    $m = @{}
    if (Test-Path $File) {
        foreach ($l in Get-Content $File) {
            if ($l -match '^\s*(\d+)\s+([0-9a-f]{16})\s+(.+)$') { $m[$Matches[3]] = "$($Matches[1]) $($Matches[2])" }
        }
    }
    $m
}

function Add-Historico([string]$Root, [string]$Text) {
    $file = Join-Path (Get-HistoricoDir $Root) 'HISTORICO.md'
    if (-not (Test-Path $file)) {
        $head = "# Historico dos pacotes do cartao LeanOS`r`n`r`nGerado por scripts\sd-stage.ps1 (pacote montado) e scripts\sd-install.ps1 (gravacao no cartao). Nao edite.`r`nO mais recente fica embaixo. O que esta no cartao agora: a ultima linha 'gravado' (e /pacote.txt no proprio cartao).`r`n"
        [IO.File]::WriteAllText($file, $head, $script:Utf8)
    }
    [IO.File]::AppendAllText($file, $Text, $script:Utf8)
}

# Chamado pelo sd-stage depois de escrever o MANIFEST: guarda o manifesto do pacote e escreve a entrada.
function Write-PackageHistory([string]$Root, [string]$Stage, [string]$Id, [string[]]$Apps, [bool]$UseDeck) {
    $pk = Join-Path (Get-HistoricoDir $Root) 'pacotes'
    $prevFile = Get-ChildItem $pk -Filter 'p*.txt' | Sort-Object Name | Select-Object -Last 1
    $prevId = if ($prevFile) { $prevFile.BaseName } else { $null }
    $prev = if ($prevFile) { Read-Manifest $prevFile.FullName } else { @{} }
    $manifest = Join-Path $Stage 'MANIFEST.txt'
    $cur = Read-Manifest $manifest
    Copy-Item $manifest (Join-Path $pk ($Id + '.txt')) -Force

    # O que mudou em relacao ao pacote anterior (pacote.txt muda sempre; nao conta).
    $skip = @('pacote.txt', 'MANIFEST.txt')
    $new = @($cur.Keys | Where-Object { $skip -notcontains $_ -and -not $prev.ContainsKey($_) } | Sort-Object)
    $chg = @($cur.Keys | Where-Object { $skip -notcontains $_ -and $prev.ContainsKey($_) -and $prev[$_] -ne $cur[$_] } | Sort-Object)
    $gone = @($prev.Keys | Where-Object { $skip -notcontains $_ -and -not $cur.ContainsKey($_) } | Sort-Object)

    $head = (Get-Content $manifest -TotalCount 1)
    $commit = if ($head -match 'commit ([0-9a-f]+)') { $Matches[1] } else { '?' }
    $dirty = if ($head -match 'nao commitadas') { 'com alteracoes nao commitadas' } else { 'arvore limpa' }
    $prevCommit = $null
    if ($prevFile -and ((Get-Content $prevFile.FullName -TotalCount 1) -match 'commit ([0-9a-f]+)')) { $prevCommit = $Matches[1] }

    $total = 0; foreach ($v in $cur.Values) { $total += [int64]($v.Split(' ')[0]) }
    $img = if ($cur.ContainsKey('leanos.img')) { $cur['leanos.img'].Split(' ') } else { @('0', '?') }
    $nid = '#' + $Id.Substring(1)
    $t = New-Object System.Text.StringBuilder
    [void]$t.AppendLine('')
    [void]$t.AppendLine("## $nid - montado $(Get-Date -Format 'yyyy-MM-dd HH:mm')")
    [void]$t.AppendLine("- commit: $commit ($dirty)")
    [void]$t.AppendLine("- apps ($($Apps.Count)): " + ($Apps -join ', '))
    [void]$t.AppendLine('- layout do estudio D6: ' + $(if ($UseDeck) { 'sim (so os apps das teclas foram embutidos)' } else { 'NAO - pacote GENERICO (todos os apps, menu padrao)' }))
    [void]$t.AppendLine(("- leanos.img: {0:N0} bytes (hash {1}); pacote: {2} arquivos, {3:N0} bytes" -f [int64]$img[0], $img[1], $cur.Count, $total))
    if ($prevId) {
        $pn = '#' + $prevId.Substring(1)
        [void]$t.AppendLine("- desde o ${pn}: " + $new.Count + ' novo(s), ' + $chg.Count + ' alterado(s), ' + $gone.Count + ' removido(s)')
        foreach ($pair in @(@('novos', $new), @('alterados', $chg), @('removidos', $gone))) {
            if ($pair[1].Count -gt 0) {
                $shown = @($pair[1] | Select-Object -First 30)
                $more = if ($pair[1].Count -gt 30) { " ... (+$($pair[1].Count - 30))" } else { '' }
                [void]$t.AppendLine('  - ' + $pair[0] + ': ' + ($shown -join ', ') + $more)
            }
        }
    } else {
        [void]$t.AppendLine('- primeiro pacote registrado')
    }
    # Trabalho que entrou: commits desde o pacote anterior e arquivos modificados ainda sem commit.
    if ($prevCommit -and $prevCommit -ne $commit) {
        $log = @(& git -C $Root log --oneline "$prevCommit..HEAD" 2>$null | Select-Object -First 25)
        if ($log.Count -gt 0) {
            [void]$t.AppendLine("- commits desde o ${pn}:")
            foreach ($l in $log) { [void]$t.AppendLine("  - $l") }
        }
    }
    $mod = @(& git -C $Root status --porcelain 2>$null | Where-Object { $_ -and -not $_.StartsWith('??') } | ForEach-Object { $_.Substring(3) } | Select-Object -First 25)
    if ($mod.Count -gt 0) {
        [void]$t.AppendLine('- alteracoes ainda sem commit incluidas no build: ' + ($mod -join ', '))
    }
    Add-Historico $Root $t.ToString()
    $global:LASTEXITCODE = 0   # um git interno (log/status) nao pode virar o codigo de saida do script
}

# Chamado pelo sd-install depois de gravar no cartao: registra em que cartao e o que mudou.
function Write-InstallHistory([string]$Root, [string]$Stage, [string]$Drive, [int]$Changed, [int]$Same, [int]$Removed) {
    $id = '?'
    $pf = Join-Path $Stage 'pacote.txt'
    if ((Test-Path $pf) -and ((Get-Content $pf -TotalCount 1) -match '#(\d+)')) { $id = '#' + $Matches[1] }
    $letter = $Drive.Trim().TrimEnd('\', ':')
    $label = ''
    try { $label = (Get-Volume -DriveLetter $letter -ErrorAction Stop).FileSystemLabel } catch {}
    Add-Historico $Root ("`r`n### gravado $id em ${letter}: ($label) - $(Get-Date -Format 'yyyy-MM-dd HH:mm') - $Changed copiado(s), $Same igual(is), $Removed removido(s)`r`n")
    $global:LASTEXITCODE = 0
}
