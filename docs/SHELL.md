# Shell do LeanOS (`sh`)

O shell abre pela tecla 4 do menu. Tudo que o D6 faz vale pelo teclado (veja `user/APPS.md`); no shell o
D6 só tem a tecla Menu (15 = Shift+F3).

## Teclas

| Tecla | O que faz |
|---|---|
| Tab | completa a palavra no fim da linha: comandos, arquivos/pastas e `$variáveis`. Um candidato: completa inteiro; vários: completa o prefixo comum; **Tab de novo lista as opções** (em ordem de bytes, como o `ls` do Unix). Nomes longos (VFAT) completam inteiros, **espaços são escapados** (`arquivo\ com\ espaco.txt`) e pastas ganham a `/`. `/bin` e `/lib` listam também os programas embutidos no kernel, mesmo que a pasta do cartão tenha outro nome. `/bin` **sempre** entra nos candidatos de comando (um `PATH` guardado vazio ou com caixa antiga, ex. `/BIN`, não deixa o Tab sem os programas), e o mesmo nome listado duas vezes conta uma só |
| Setas cima/baixo | percorrem o histórico persistente (veja abaixo) |
| Setas esquerda/direita (ou Ctrl+B/Ctrl+F), Home/End (ou Ctrl+A/Ctrl+E), Del (ou Ctrl+D) | editam **no meio da linha**: o cursor anda e as letras entram onde ele está |
| Ctrl+U / Ctrl+K / Ctrl+W | apaga do início até o cursor / do cursor até o fim / a palavra antes do cursor (como no bash) |
| Backspace | apaga |
| Ctrl+C | **interrompe o programa em primeiro plano** (o kernel o mata no caminho do teclado, sem depender do shell; o shell avisa `[prog interrompido]`, `$?` = 130) e **aborta o script/`for`/`eachline` em curso** (a rodada do `/testes.sh` inteira); no prompt cancela a linha |
| Ctrl+\ | mata só o programa em primeiro plano (o script continua) |
| Ctrl+L | limpa a tela |

## Variáveis

```
NOME=valor            cria ou troca (sem espaços em volta do =)
echo $NOME ${NOME}    usa
set                   lista     unset NOME   remove     env   = set
read NOME [prompt]    lê uma linha do teclado para a variável
```

Especiais: `$?` (código do último comando), `$#` (nº de argumentos do script), `$0..$9` (o script e os
argumentos), `$PWD`. Já existem `PATH=/bin` (pastas separadas por `:`, onde o shell procura programas e
`nome.sh`) e `HOME=/` (`cd` sem argumento). Nomes: letras, números e `_`, até 12; até 28 variáveis;
valor até 64 caracteres. As variáveis ficam no estado do app: sobrevivem a sair do shell e a reiniciar.

## Histórico persistente e `!`

O histórico dos comandos digitados sobrevive ao fim do shell e ao reboot. Fica no arquivo `/dados/historico_sh.txt` (texto puro, um comando
por linha). Até 500 linhas; passou disso, as mais antigas saem. Comando igual ao anterior não é repetido. **Sem `/dados` montado o shell
funciona igual, só que sem persistir (sem erro).** O shell lê o arquivo ao abrir e regrava a cada comando digitado, na hora do Enter
(antes de executar; `history -T` mede o custo: no QEMU 500 linhas = 66 ms, e menos que isso com o histórico mais curto).
**Linhas com segredo não vão para o arquivo** (contêm `retorno.key`, `.key`, `senha`, `password`, `token`, `secret`, `chave`...): ficam só nas setas até fechar o shell.

- **Só o que você digita é guardado.** Scripts, `/init.sh` (autorun), o `testes` e o modo `sh script` não leem nem gravam o histórico.
- Setas cima/baixo percorrem o histórico.
- Expansão com `!` (o shell imprime a linha expandida antes de rodá-la, como o bash):
  `!!` último comando; `!n` comando de número n; `!-n` o n-ésimo contando de trás; `!texto` o último que começa com texto;
  `!?texto` o último que contém texto. Vale no meio da linha (`sudo !!`). `!` solto ou seguido de espaço é literal. Não achou:
  `!zzz: event not found` e nada roda.
- `history` lista com número; `history N` só os N últimos; `history -c` apaga (memória e arquivo); `history -r` relê o arquivo;
  `history -w` regrava; `history -T` grava e mostra o tempo; `history -s CMD` acrescenta sem executar (sem gravar); `history -p LINHA` imprime a expansão (usado nos testes).

## Interromper um programa

O shell avisa o kernel qual programa está em primeiro plano (syscall `state` op 6, `ulib::state::set_foreground`) e o driver do
teclado trata Ctrl+C / Ctrl+\ ali mesmo (`src/input.rs`): mata o processo e seus threads por `task::kill`, que alcança um laço apertado em
outro núcleo. O que o programa tiver reservado (núcleo com tick desligado, endpoints do xHCI, buffers DMA) **não é devolvido pelo
kernel**: o programa (ex.: `rig`) precisa se recuperar na próxima abertura. Programas em segundo plano (`&`) não são afetados.
Se a thread do teclado (poll_thread) ficar sem CPU, o Ctrl+C também espera: a detecção está no caminho do driver, não no shell.

## Redirecionamento e jobs

```
ls > lista.txt        grava a saída do comando (só comandos INTERNOS: ls, cat, echo, ps, set, date...)
echo mais >> lista.txt   acrescenta (até 24 KiB no arquivo)
hello &               roda em segundo plano
jobs                  lista os que ainda rodam (e avisa os que terminaram)
wait [PID]  fg [PID]  espera um (ou todos) terminar
```

Os programas de `/bin` escrevem direto na tela: `programa > arq` é recusado com um aviso (e `$(programa)` fica vazio). Ao voltar ao prompt,
o shell avisa dos jobs que terminaram (`[pid] nome terminou (codigo N)`). Pipe (`|`) ainda não existe.

## Substituição, contas e tempo limite

```
X=$(cat /pacote.txt)       $(comando) = o que o comando INTERNO imprime (quebras de linha viram espaços)
N=$((N+1))  $((2+3*4))     contas com inteiros: + - * / % e parênteses; nomes de variável valem o número que guardam
head [N] ARQ               as N primeiras linhas (padrão 1)
grep [-c|-q|-v] TEXTO ARQ  linhas que têm o texto (-c conta, -q silencioso, -v as que NÃO têm); sucesso se achou
                           (head e grep leem até 256 KB do arquivo; acima disso avisam e usam só o começo. Era 16 KB até 2026-12-07)
tplano VAR_LIMITE VAR_RESTO palavras...   separa `limite=SEGUNDOS` (1..7200) das outras palavras (usado pelo um.sh)
eachline VAR ARQ cmd       roda cmd para cada linha útil de ARQ (sem vazias nem #): VAR = 1a palavra, VAR_ARGS = o resto
timeout S cmd              corta o programa, o script ou o `for` depois de S segundos (aceita 0.5); código 124
drain                      descarta o que estiver na fila do teclado
tpass                      condição (`if tpass ...`): verdadeira se nenhum `ck`/`ckeq` falhou até agora
```

`$(...)` só captura comandos internos (programas de `/bin` escrevem direto na tela) e vale em `for V in $(cat lista) do ...`.
Scripts podem ter até 12 KiB e aninhar até 8 níveis (script chamando script, `for`...).

## Roteiros de teste (`docs/TESTES.md`)

Comandos feitos para o `teste.sh` de cada sessão (guardam as linhas na RAM; `tend` grava o arquivo, com a linha
`RESULTADO` primeiro):

```
tstart                          zera as contagens
ck NOME comando                 roda o comando (entre aspas se tiver && ou ||); OK se deu certo, senão FALHA com a saída dele
ckeq NOME esperado obtido       OK se iguais (o ÚLTIMO argumento pode ter espaços: "$(cat arq)")
tinfo NOME valor                linha INFO     tmanual NOME texto   linha MANUAL (não conta)
tend SESSAO ARQ                 grava RESULTADO SESSAO OK|FALHA passou/total + as linhas (FALHA se alguma falhou)
tedit VAR teclas                digita na edição de linha e guarda o resultado em VAR (Tab, setas...)
```

`tedit` aceita `{T}` Tab, `{L}` `{R}` setas, `{H}` Home, `{E}` End, `{D}` Del, `{B}` Backspace, `{U}` `{N}` cima/baixo; minúsculas são Ctrl: `{a}` `{e}` `{u}` `{k}` `{w}` `{b}` `{f}` `{d}`; por exemplo
`tedit L "cat /testes/sh/tmp/al{T}"` deixa em `$L` o que o Tab escreveu.

## Hora e data

`date` mostra a hora; `date AAAA-MM-DD HH:MM[:SS]` a acerta. É um relógio por software: começa na hora em que
o kernel foi compilado, avança com o uptime e é guardado em `/state/clock.bin` ao reiniciar/desligar pelo menu
(sem ficar para trás). Os arquivos criados levam essa data. O Pi 500 tem RTC, mas ainda não o usamos.

## Curingas (globbing)

Nos **argumentos** de um comando (não no nome do comando, nem em `NOME=valor`): `*` (qualquer trecho), `?` (um caractere), `[abc]`,
`[a-z]` e `[!abc]` (ou `[^abc]`). Exemplos: `ls *.txt`, `cat /dados/testes/*.log`, `rm a?.txt`, `cp /dados/*.nbn /backup`, `for F in *.txt do ...`.

- Só o **último componente** do caminho tem curinga (`pasta/*.txt` vale, `*/x.txt` não); sem recursão e sem `**`.
- A expansão olha o diretório do trecho antes do último `/` (ou o diretório atual) e devolve os nomes em **ordem de bytes**, como o `ls`.
  A caixa conta (`z*` não casa com `Z.txt`). Nomes que começam com `.` só casam com um padrão que também começa com `.`.
- Se nada casar, o texto fica **literal** (como o sh do Unix): `echo *.xyz` escreve `*.xyz`.
- Aspas (`'*.txt'`, `"*.txt"`) e contrabarra (`\*`) desligam a expansão; o valor de uma variável entre aspas (`"$X"`) também não expande.
- `ls`, `cat`, `rm`, `cp` e `mv` aceitam vários argumentos (é o que o curinga produz): `ls` mostra cada arquivo e lista cada pasta com um
  título; `cat`/`rm` repetem por argumento; `cp`/`mv` com várias origens exigem que o último seja uma pasta.
- Passou do limite da linha (512 bytes) ou de 128 nomes: **ERRO e o comando não roda** (nunca corta calado).
- Vale também em scripts e roteiros (`/testes/sh/glob.sh` testa tudo isso).

## Aspas

`'texto'` é literal; `"texto $VAR"` expande variáveis; `\` escapa o caractere seguinte. As aspas somem
da linha final. `#` no começo de uma linha é comentário.

Nomes com espaço: `cat "arquivo com espaco.txt"` ou `cat arquivo\ com\ espaco.txt` (o Tab já escreve assim).

## Ligando comandos

```
cmd1 ; cmd2     em sequência
cmd1 && cmd2    cmd2 só se cmd1 deu certo ($? = 0)
cmd1 || cmd2    cmd2 só se cmd1 falhou
cmd &           em segundo plano
for V in a b c do cmd $V    repete cmd (tudo numa linha; o corpo pode ter ; && ||)
```

`test` (para usar com `&&`/`||`): `-e ARQ` existe, `-f` arquivo, `-d` pasta, `-n TEXTO` não vazio,
`-z TEXTO` vazio, `A = B`, `A != B`, `A -eq|-ne|-lt|-gt|-le|-ge B` (números). Também `true`, `false`,
`sleep S` (aceita `0.5`) e `exit [N]`.

## Scripts

Um script é um arquivo de texto com um comando por linha (até 12 KiB), por exemplo `setup.sh`:

```
# monta o ambiente de áudio
echo preparando $1
test -d /bin && echo bin ok || exit 1
for f in audio midimon do echo achei $f
```

- `source ARQ args` (ou `. ARQ args`) roda o script; `arq.sh` ou apenas `arq` (se achar `arq.sh` em
  `$PATH`) também. `exit [N]` termina só o script e deixa `N` em `$?`.
- Scripts podem chamar scripts (até 8 níveis).
- Na **primeira abertura do shell depois do boot** (quando ainda não há estado guardado) o shell roda
  `/init.sh`, se existir. Para rodar de novo: `source /init.sh`.

### Arquivos

`mkdir PASTA`, `touch ARQ`, `rm ARQ`, `rm -r PASTA`, `mv ORIG DEST`, `cp ORIG DEST` e `write ARQ texto`
(cria o arquivo ou troca o conteúdo). `mv`/`cp` para uma pasta existente colocam o arquivo dentro dela.

**A caixa conta, como no Unix**: `Leia.txt`, `leia.txt` e `LEIA.TXT` são três arquivos. Os nomes podem ter
até 255 caracteres (VFAT) e espaços. Os comandos, os caminhos do sistema e o Tab também comparam iguais.

## Testes

`scripts/qemu-apps-test.ps1` põe `tests/sd/init.sh` e `tests/sd/teste.sh` no cartão **simulado** do QEMU
(variável `LEANOS_SD_EXTRA`, lida pelo `make-sd-image.ps1`; o cartão real nunca recebe esses arquivos) e
confere variáveis, aspas, `test`, `&&`, `||`, `for`, `source` com argumentos, `exit` em script, a caixa (`Caixa.txt` x `caixa.txt`), nome longo, `mv`, `cp`, `rm` e `rm -r`. Na placa
`virt` (teclado USB, sem D6) confere o Tab: completar comando, listar opções e completar caminho.

`scripts/qemu-testes-test.ps1` roda o **`/testes.sh` de verdade** num cartão simulado com FAT32 + exFAT (`/dados`):
confere o `resultado.txt` do roteiro do shell (`sdcard/files/testes/sh/teste.sh`: variáveis, contas, `$(...)`, `for`,
`test`, pastas aninhadas e redirecionamento no `/dados`, caixa e nomes longos no FAT, Tab e edição de linha por `tedit`,
jobs, `timeout`), o `resumo.txt` e a proteção contra roteiro ausente ou travado.
