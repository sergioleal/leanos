# Shell do LeanOS (`sh`)

O shell abre pela tecla 4 do menu. Tudo que o D6 faz vale pelo teclado (veja `user/APPS.md`); no shell o
D6 só tem a tecla Menu (15 = Shift+F3).

## Teclas

| Tecla | O que faz |
|---|---|
| Tab | completa a palavra no fim da linha: comandos, arquivos/pastas e `$variáveis`. Um candidato: completa inteiro; vários: completa o prefixo comum; **Tab de novo lista as opções** |
| Setas cima/baixo | histórico (8 linhas, guardado no estado do app) |
| Backspace | apaga |
| Ctrl+C | cancela a linha (ou interrompe um script) |
| Ctrl+L | limpa a tela |

## Variáveis

```
NOME=valor            cria ou troca (sem espaços em volta do =)
echo $NOME ${NOME}    usa
set                   lista     unset NOME   remove     env   = set
read NOME [prompt]    lê uma linha do teclado para a variável
```

Especiais: `$?` (código do último comando), `$#` (nº de argumentos do script), `$0..$9` (o script e os
argumentos), `$PWD`. Já existem `PATH=/BIN` (pastas separadas por `:`, onde o shell procura programas e
`NOME.SH`) e `HOME=/` (`cd` sem argumento). Nomes: letras, números e `_`, até 12; até 24 variáveis;
valor até 64 caracteres. As variáveis ficam no estado do app: sobrevivem a sair do shell e a reiniciar.

## Aspas

`'texto'` é literal; `"texto $VAR"` expande variáveis; `\` escapa o caractere seguinte. As aspas somem
da linha final. `#` no começo de uma linha é comentário.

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

Um script é um arquivo de texto com um comando por linha (até 4 KiB), por exemplo `SETUP.SH`:

```
# monta o ambiente de áudio
echo preparando $1
test -d /BIN && echo BIN ok || exit 1
for f in audio midimon do echo achei $f
```

- `source ARQ args` (ou `. ARQ args`) roda o script; `ARQ.SH` ou apenas `ARQ` (se achar `ARQ.SH` em
  `$PATH`) também. `exit [N]` termina só o script e deixa `N` em `$?`.
- Scripts podem chamar scripts (até 4 níveis).
- Na **primeira abertura do shell depois do boot** (quando ainda não há estado guardado) o shell roda
  `/INIT.SH`, se existir. Para rodar de novo: `source /INIT.SH`.

Nomes de arquivo no cartão são 8.3 (`NOME.EXT`).

## Testes

`scripts/qemu-apps-test.ps1` põe `tests/sd/INIT.SH` e `tests/sd/TESTE.SH` no cartão **simulado** do QEMU
(variável `LEANOS_SD_EXTRA`, lida pelo `make-sd-image.ps1`; o cartão real nunca recebe esses arquivos) e
confere variáveis, aspas, `test`, `&&`, `||`, `for`, `source` com argumentos e `exit` em script. Na placa
`virt` (teclado USB, sem D6) confere o Tab: completar comando, listar opções e completar caminho.
