# Colhe os resultados dos testes automaticos do Pi (docs\TESTES.md): copia \testes do volume exFAT DADOS do cartao
# para out\testes\AAAAMMDD-HHMMSS\ e replica em out\testes\ultimo\. SOMENTE LEITURA no cartao: nunca escreve nele
# (so le e copia para o PC). A analise usa SEMPRE a pasta datada; 'ultimo' e so uma copia de conveniencia.
#
#   .\scripts\testes-colher.ps1                  acha o volume DADOS (cartao no leitor) e colhe SO o pacote atual (rapido)
#   .\scripts\testes-colher.ps1 -Pacote 217      colhe so as sessoes do pacote #0217 (por padrao: o pacote da ultima linha de colheita.txt)
#   .\scripts\testes-colher.ps1 -Tudo            traz tambem as sessoes de pacotes antigos (a colheita completa de antes)
#   .\scripts\testes-colher.ps1 -Drive E:        usa essa letra (se houver mais de um volume DADOS)
#   .\scripts\testes-colher.ps1 -Origem <pasta>  colhe de uma pasta qualquer (teste do script, imagem extraida do QEMU)
#   -Sempre a,b      sessoes sempre colhidas alem do pacote (padrao: semente, cartao)
#   -SemUltimo       nao replica em 'ultimo'
#   -Provar          prova SHA-256 datada x origem tambem com -Tudo (o padrao com -Tudo confere so nomes e tamanhos)
#   -Threads N       processos do robocopy (padrao 16)
#
# O pacote atual = sessoes cujo quando.txt tem 'pacote #N' (mais as citadas em 'sessoes:' de colheita.txt, as da linha 'plano:' do resumo.txt
# do mesmo pacote, mais -Sempre), com as pastas <sessao>_hist e <sessao>_b<N> (por boot) de cada uma, e todos os arquivos soltos de \testes (colheita.txt, resumo.txt, boots.txt...). Sem pacote identificavel
# (colheita.txt sem 'pacote #'), colhe tudo, com aviso. Ao final mostra os segundos de cada fase.
# Sai com codigo 1 (e uma mensagem clara) se o volume DADOS ou a pasta \testes nao existirem.
param(
    [string]$Drive,
    [string]$Origem,
    [string]$Destino,
    [int]$Pacote = 0,
    [switch]$Tudo,
    [string[]]$Sempre = @('semente', 'cartao'),
    [switch]$SemUltimo,
    [switch]$Provar,
    [int]$Threads = 16
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if (-not $Destino) { $Destino = Join-Path $root 'out\testes' }
# Acentos do resultado na tela: UTF-8 (o PowerShell 5.1 usa a pagina OEM por padrao).
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false) } catch { }
$utf8 = New-Object System.Text.UTF8Encoding($false)
$tempos = [ordered]@{}
function Fase($nome, [scriptblock]$bloco) { $sw = [Diagnostics.Stopwatch]::StartNew(); & $bloco; $sw.Stop(); $tempos[$nome] = $sw.Elapsed.TotalSeconds }

function Falha($msg) { Write-Host "[ERRO] $msg" -ForegroundColor Red; exit 1 }

# SHA-256 por .NET (sem o custo por chamada do Get-FileHash); so le.
function Sha($caminho) {
    $h = [Security.Cryptography.SHA256]::Create()
    $fs = [IO.File]::OpenRead($caminho)
    try { return [BitConverter]::ToString($h.ComputeHash($fs)) } finally { $fs.Dispose(); $h.Dispose() }
}

# ---------------------------------------------------------------- onde estao os resultados
if ($Origem) {
    if (-not (Test-Path -LiteralPath $Origem)) { Falha "pasta de origem nao existe: $Origem" }
    $fonte = (Resolve-Path -LiteralPath $Origem).Path
    $rotulo = "pasta $fonte"
} else {
    if ($Drive) {
        $letra = $Drive.Trim().TrimEnd('\', ':').ToUpper()
        $vol = Get-Volume -DriveLetter $letra -ErrorAction SilentlyContinue
        if (-not $vol) { Falha "${letra}: nao existe" }
        if ($vol.FileSystemLabel -ne 'DADOS') { Falha "${letra}: nao tem o rotulo DADOS (rotulo '$($vol.FileSystemLabel)'); recuso, para nao colher do volume errado" }
    } else {
        $achados = @(Get-Volume | Where-Object { $_.FileSystemLabel -eq 'DADOS' -and $_.DriveLetter })
        if ($achados.Count -eq 0) { Falha "volume DADOS (exFAT do cartao) nao encontrado: ponha o cartao no leitor do PC (ejete antes no Pi com poweroff)" }
        if ($achados.Count -gt 1) { Falha "mais de um volume DADOS ($(($achados | ForEach-Object { $_.DriveLetter }) -join ', ')): use -Drive X:" }
        $letra = [string]$achados[0].DriveLetter
    }
    $fonte = "${letra}:\testes"
    $rotulo = "volume DADOS (${letra}:)"
    if (-not (Test-Path -LiteralPath $fonte)) {
        Falha "a pasta \testes nao existe no volume DADOS (${letra}:): rode 'source /testes.sh' no Pi e desligue com poweroff antes de tirar o cartao"
    }
}

# ---------------------------------------------------------------- o que colher (so le do cartao)
$cole = [IO.Path]::Combine($fonte, 'colheita.txt')
$pk = $Pacote
if (-not $Tudo -and $pk -eq 0 -and (Test-Path -LiteralPath $cole)) {
    # a ULTIMA linha 'pacote #N' de colheita.txt (cada rodada acrescenta uma linha)
    $m = @([regex]::Matches([IO.File]::ReadAllText($cole, $utf8), 'pacote #(\d+)'))
    if ($m.Count -gt 0) { $pk = [int]$m[$m.Count - 1].Groups[1].Value }
}
$todas = @(Get-ChildItem -LiteralPath $fonte -Directory)
$excluir = @()
$modo = 'tudo'
if (-not $Tudo) {
    if ($pk -le 0) {
        Write-Host "[aviso] sem pacote identificavel (colheita.txt sem 'pacote #N' e sem -Pacote): colhendo tudo" -ForegroundColor Yellow
    } else {
        $modo = 'pacote #{0:D4}' -f $pk
        $re = 'pacote #0*{0}\b' -f $pk
        $nomes = New-Object 'System.Collections.Generic.HashSet[string]' ([StringComparer]::OrdinalIgnoreCase)
        foreach ($s in $Sempre) { [void]$nomes.Add($s) }
        if (Test-Path -LiteralPath $cole) {
            foreach ($l in [IO.File]::ReadAllLines($cole, $utf8)) {
                if ($l -match $re -and $l -match 'sessoes:\s*(.*)$') { foreach ($n in ($Matches[1] -split '\s+' | Where-Object { $_ })) { [void]$nomes.Add($n) } }
            }
        }
        foreach ($d in $todas) {
            $q = Join-Path $d.FullName 'quando.txt'
            if ((Test-Path -LiteralPath $q) -and ([IO.File]::ReadAllText($q, $utf8) -match $re)) { [void]$nomes.Add($d.Name) }
        }
        # as sessoes da linha 'plano:' do resumo.txt do mesmo pacote (ex.: 'plano: semente limite=60 rtl_decomp limite=6000' -> semente, rtl_decomp),
        # mesmo sem quando.txt proprio (sessao que falhou cedo)
        $rs = [IO.Path]::Combine($fonte, 'resumo.txt')
        if (Test-Path -LiteralPath $rs) {
            $linhasRs = [IO.File]::ReadAllLines($rs, $utf8)
            if (@($linhasRs | Where-Object { $_ -match $re }).Count -gt 0) {
                $lp = $linhasRs | Where-Object { $_ -like 'plano:*' } | Select-Object -First 1
                if ($lp) { foreach ($n in (($lp -replace '^plano:\s*', '') -split '\s+' | Where-Object { $_ -and $_ -notlike '*=*' })) { [void]$nomes.Add($n) } }
            }
        }
        # <sessao>_hist e <sessao>_b<N> (pastas por boot, ex.: rtl_decomp_b1, rtl_decomp_b2) acompanham a sessao do plano
        # (ex.: fronteira_hist\p0216\degraus.csv); '.ant' e pasta de rodada antiga: so com -Tudo
        foreach ($d in $todas) {
            $base = $d.Name -replace '_hist$', '' -replace '_b\d+$', ''
            if (-not ($nomes.Contains($d.Name) -or (($d.Name -like '*_hist' -or $d.Name -match '_b\d+$') -and $nomes.Contains($base)))) { $excluir += $d.FullName }
        }
    }
}

# ---------------------------------------------------------------- copia (so le do cartao)
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$pasta = Join-Path $Destino $stamp
if (Test-Path -LiteralPath $pasta) { Falha "ja existe $pasta (rode de novo em um segundo)" }
New-Item -ItemType Directory -Force $pasta | Out-Null
Fase 'copia da origem (robocopy /E /MT)' {
    $a2 = @($fonte, $pasta, '/E', "/MT:$Threads", '/NFL', '/NDL', '/NJH', '/NJS', '/NP', '/R:2', '/W:1')
    if ($excluir.Count -gt 0) { $a2 += '/XD'; $a2 += $excluir }
    & robocopy @a2 | Out-Null
    if ($LASTEXITCODE -ge 8) { Falha "robocopy da origem falhou (codigo $LASTEXITCODE)" }
    $global:LASTEXITCODE = 0
}
# Diario do update (so no cartao real): /dados/update fica FORA de \testes; traz o diario acumulado, os .log dos testes, os estados
# real-*.txt e ultimo.txt para <colheita>\update_dados\ (arquivos pequenos, so leitura).
if (-not $Origem) {
    $du = "${letra}:\update"
    if (Test-Path -LiteralPath $du) {
        $dd = Join-Path $pasta 'update_dados'
        New-Item -ItemType Directory -Force $dd | Out-Null
        foreach ($f in @(Get-ChildItem -LiteralPath $du -File | Where-Object { $_.Name -in @('progresso-acum.txt', 'ultimo.txt') -or $_.Extension -eq '.log' -or $_.Name -like 'real-*.txt' })) {
            if ($f.Length -le 1MB) { Copy-Item -LiteralPath $f.FullName -Destination $dd -Force }
        }
    }
}
$arquivos = @(Get-ChildItem -LiteralPath $pasta -Recurse -File)
if ($arquivos.Count -eq 0) { Falha "a pasta \testes de $rotulo esta vazia: nada a colher" }

# Prova da pasta DATADA contra a origem (o script antigo nao conferia a datada com o cartao): mesmos arquivos e tamanhos; SHA-256 dos dois lados
# no modo de pacote (poucos arquivos) ou com -Provar. So le a origem. Diferenca e erro, nunca aviso.
Fase 'prova datada x origem' {
    $sub = $excluir.Count -gt 0
    $pn = $pasta.TrimEnd('\')
    $fn = $fonte.TrimEnd('\')
    # Uma enumeracao .NET por lado (nome relativo -> tamanho): o Get-Item/Test-Path por arquivo custava ~170 s em 4100 arquivos.
    # O prefixo vem do FullName do proprio DirectoryInfo (nao do caminho dado: 8.3 curto x longo muda o tamanho do prefixo).
    function Mapa($raiz) {
        $di = New-Object IO.DirectoryInfo $raiz
        $pre = $di.FullName.TrimEnd('\').Length + 1
        $m = @{}
        foreach ($fi in $di.EnumerateFiles('*', [IO.SearchOption]::AllDirectories)) { $m[$fi.FullName.Substring($pre)] = $fi.FullName }
        return $m
    }
    $mD = Mapa $pn
    $mO = Mapa $fn
    $rD = @($mD.Keys | Where-Object { $Origem -or ($_ -notlike 'update_dados\*') } | Sort-Object)
    $dif = @()
    $comHash = ($sub -or $Provar)
    foreach ($rel in $rD) {
        if (-not $mO.ContainsKey($rel)) { $dif += "falta na origem: $rel"; continue }
        if ((New-Object IO.FileInfo $mO[$rel]).Length -ne (New-Object IO.FileInfo $mD[$rel]).Length) { $dif += "tamanho diferente: $rel"; continue }
        if ($comHash -and ((Sha $mD[$rel]) -ne (Sha $mO[$rel]))) { $dif += "conteudo diferente: $rel" }
    }
    if (-not $sub) {
        if ($mO.Count -ne $rD.Count) { $dif += "numero de arquivos: origem $($mO.Count), datada $($rD.Count)" }
    }
    if ($dif.Count -gt 0) { Falha ("a pasta datada $pasta nao confere com a origem ({0} diferencas): {1}" -f $dif.Count, (($dif | Select-Object -First 5) -join '; ')) }
    $script:prova = if ($comHash) { 'SHA-256 + tamanho' } else { 'nomes + tamanhos (use -Provar para SHA-256)' }
    $script:nProva = $rD.Count
}

# 'ultimo' = copia da pasta datada (conveniencia; a analise usa a datada). Esvazia e copia: o espelho incremental do robocopy PULA arquivo de
# mesmo tamanho e mesma data, e a data dos arquivos do cartao e fixa (o LeanOS nao tem relogio): 'ultimo' ficava com arquivo ANTIGO (#0200).
# Conferencia barata (numero de arquivos e bytes), sem o SHA-256 duplo do script antigo. So mexe dentro de out\testes.
$ultimo = Join-Path $Destino 'ultimo'
if (-not $SemUltimo) {
    if (((Split-Path -Leaf $ultimo) -ne 'ultimo') -or ((Split-Path -Parent $ultimo) -ne $Destino)) { Falha "caminho inesperado para 'ultimo': $ultimo" }
    New-Item -ItemType Directory -Force $ultimo | Out-Null
    Fase "'ultimo' (esvaziar + robocopy /E /MT)" {
        $vazia = Join-Path ([IO.Path]::GetTempPath()) ('colher_vazia_' + [guid]::NewGuid().ToString('N'))
        New-Item -ItemType Directory -Force $vazia | Out-Null
        try {
            & robocopy $vazia $ultimo /MIR /NFL /NDL /NJH /NJS /NP /R:2 /W:1 | Out-Null
            if ($LASTEXITCODE -ge 8) { Falha "nao consegui esvaziar $ultimo (robocopy codigo $LASTEXITCODE)" }
            if (@(Get-ChildItem -LiteralPath $ultimo -Force).Count -ne 0) { Falha "$ultimo nao ficou vazio; nada foi copiado para ele" }
            & robocopy $pasta $ultimo /E "/MT:$Threads" /NFL /NDL /NJH /NJS /NP /R:2 /W:1 | Out-Null
            if ($LASTEXITCODE -ge 8) { Falha "nao consegui copiar para $ultimo (robocopy codigo $LASTEXITCODE)" }
        } finally { Remove-Item -LiteralPath $vazia -Recurse -Force -ErrorAction SilentlyContinue }
        $global:LASTEXITCODE = 0
        $a = @(Get-ChildItem -LiteralPath $pasta -Recurse -File)
        $b = @(Get-ChildItem -LiteralPath $ultimo -Recurse -File)
        $sa = ($a | Measure-Object Length -Sum).Sum
        $sb = ($b | Measure-Object Length -Sum).Sum
        if ($a.Count -ne $b.Count -or $sa -ne $sb) { Falha "'ultimo' nao e copia da pasta datada ($($b.Count) arquivos/$sb bytes contra $($a.Count)/$sa); use sempre a pasta datada" }
    }
}

# ---------------------------------------------------------------- resumo curto
Write-Host ("Colhido de {0} [{1}]: {2} arquivos -> {3}" -f $rotulo, $modo, $arquivos.Count, $pasta)
if ($excluir.Count -gt 0) { Write-Host ("  ({0} pastas de pacotes antigos nao colhidas; -Tudo traz)" -f $excluir.Count) }
Write-Host ("  prova da datada: {0} ({1} arquivos)" -f $prova, $nProva)
Write-Host ('  tempos: ' + (($tempos.GetEnumerator() | ForEach-Object { '{0} {1:N1} s' -f $_.Key, $_.Value }) -join '; '))
$resumo = Join-Path $pasta 'resumo.txt'
if (Test-Path -LiteralPath $resumo) {
    $linhas = [IO.File]::ReadAllLines($resumo, $utf8)
    foreach ($l in ($linhas | Select-Object -First 6)) { Write-Host "  $l" }
}
$sessoes = @(Get-ChildItem -LiteralPath $pasta -Directory | Sort-Object Name)
if ($sessoes.Count -eq 0) { Write-Host '  (nenhuma pasta de sessao em \testes)' }
# Mostra so as sessoes do PLANO desta rodada (linha 'plano:' do resumo.txt); as pastas de rodadas antigas (com -Tudo) saem do resumo na tela.
$plano = @()
if (Test-Path -LiteralPath $resumo) {
    $lp = [IO.File]::ReadAllLines($resumo, $utf8) | Where-Object { $_ -like 'plano:*' } | Select-Object -First 1
    if ($lp) { $plano = @(($lp -replace '^plano:\s*', '') -split '\s+' | Where-Object { $_ }) }
}
if ($plano.Count -gt 0) {
    # pasta por boot (<sessao>_b<N>) pertence a sessao do plano e e mostrada com ela
    $noPlano = { param($n) ($plano -contains $n) -or (($n -match '_b\d+$') -and ($plano -contains ($n -replace '_b\d+$', ''))) }
    $antigas = @($sessoes | Where-Object { -not (& $noPlano $_.Name) })
    $sessoes = @($sessoes | Where-Object { & $noPlano $_.Name })
    if ($antigas.Count -gt 0) { Write-Host ("  ({0} pastas fora do plano ocultas)" -f $antigas.Count) }
}
foreach ($d in $sessoes) {
    $res = Join-Path $d.FullName 'resultado.txt'
    if (Test-Path -LiteralPath $res) {
        $primeira = [IO.File]::ReadAllLines($res, $utf8) | Select-Object -First 1
        $falhas = @([IO.File]::ReadAllLines($res, $utf8) | Where-Object { $_ -like 'FALHA *' }).Count
        Write-Host ("  {0,-8} {1}{2}" -f $d.Name, $primeira, $(if ($falhas -gt 0) { "   ($falhas linhas FALHA)" } else { '' }))
    } else {
        Write-Host ("  {0,-8} SEM resultado.txt" -f $d.Name) -ForegroundColor Yellow
    }
}
Write-Host "Cada sessao le: $pasta\<sessao>\resultado.txt (a pasta datada; 'ultimo' e so copia de conveniencia)"
