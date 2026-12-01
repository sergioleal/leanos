# LeanOS: armazenamento de dados (/dados, exFAT)

## Divisão do cartão

| Partição | Tipo MBR | Tamanho | Conteúdo | No Windows | No Pi |
|---|---|---|---|---|---|
| 1 | 0x0C FAT32 `LEANOS` | 1 GB (`-SizeGB`) | firmware do Pi, `config.txt`, `leanos.img`, `BIN\`, modelos | letra (ex. `D:`) | `/` |
| 2 | 0x07 exFAT `DADOS` (rótulo) | **todo o resto do cartão**, até 2 TB (`-DataGB` limita) | amps, IRs, presets, backing, MIDI... | outra letra (ex. `E:`) | `/dados` |

* A FAT32 é obrigatória: o firmware do Pi só lê FAT. O `sd-install.ps1` (e o painel do estúdio D6) só mexem nela.
* O exFAT é o que o Windows formata e monta em qualquer tamanho (FAT32 só até 32 GB). Você arrasta os arquivos
  para a letra `DADOS` como numa pasta qualquer; o Pi lê e grava os mesmos arquivos em `/dados/...`.
* **2 TB:** a partição 2 começa logo depois da 1 e vai até o fim do cartão. O MBR (início e tamanho em 32 bits) e o
  endereço de bloco do SDXC (32 bits) chegam a 2 TiB: um cartão de 2 TB (1,82 TiB) cabe inteiro. O driver usa LBA
  `u64` em tudo (testado com um volume começando acima de 2^32 setores e cluster de 128 KiB, como o Windows formata
  um cartão grande).
* Criada pelo `scripts\sd-wipe.ps1` (botão "Zerar cartão…" do estúdio: apaga TUDO; exige APAGAR e o UAC).

## No kernel

* `fs::init_dados()` (chamado no boot depois do FAT32) acha a primeira partição de tipo 0x07, monta como exFAT e
  imprime `Dados      : /DADOS exFAT "DADOS", N GiB (M GiB livres), clusters de K KiB`.
* As funções de arquivo de `src/fs/mod.rs` (`read_file`, `list_dir`, `stat`, `mkdir`, `remove`, `rename`,
  `copy_file`, `write_file`) desviam pelo prefixo `/dados` (minúsculo, comparação exata); a raiz `/` ganha a pasta
  `DADOS` na listagem. Os apps não mudam (`fc` já vê a pasta). Mover entre `/` e `/dados` pede copiar e apagar.
* Não está em `/dados` (continua só na FAT): gravação em etapas (`create_begin/step/finish`, usada pelos
  screenshots) e `usage_kib`.
* Trava: FAT32 e exFAT usam a mesma trava do barramento SD (`SD_BUS`); nunca se segura `FS` e `DADOS` juntos.

## Driver exFAT (`store/src/exfat.rs`)

`no_std` + `alloc`, sobre o trait `BlockDev` (setores de 512 B, `read_many` para leitura em bloco CMD18).

* Monta (VBR, FAT, bitmap de alocação, tabela up-case), lista, lê (inteiro ou por faixa), cria/substitui arquivo,
  cria pasta, apaga (arquivo ou pasta vazia), renomeia/move, espaço livre.
* Nomes longos UTF-16; comparação **exata, case sensitive** (regra do LeanOS: `Leia.txt` e `leia.txt` são arquivos
  diferentes; a up-case do volume só entra no hash do nome). O Windows trata nomes que só diferem na caixa como o
  mesmo nome: no cartão use minúsculas para os dois lados concordarem; arquivos contíguos
  (`NoFatChain`) e fragmentados (cadeia na FAT); pastas crescem (e passam a usar a FAT se precisar).
* Bitmap lido e gravado por setor (nada de carregar o bitmap de 64 MB de um cartão de 2 TB com cluster pequeno).
* **Queda de energia:** escreve dados e FAT/bitmap primeiro e as entradas do diretório por último; todo conjunto de
  entradas tem checksum validado na leitura (conjunto rasgado = inexistente); cluster de pasta nova é zerado e
  recebe fim de cadeia antes de ser ligado. O teste corta a escrita em CADA setor de uma sequência de operações
  (criar, substituir, pasta, renomear, apagar, 40 arquivos) e confere que o volume monta, que todo arquivo lido é
  uma das versões gravadas, que todo cluster em uso está marcado no bitmap e que o volume continua gravável.
  Pior caso: clusters marcados sem dono (vazamento, só desperdício até um `chkdsk`).
* **Limitações:** sem rename atômico (uma queda entre gravar o nome novo e apagar o velho deixa os dois nomes no
  mesmo dado; rode `chkdsk` no Windows se a energia cair durante uma renomeação), sem journal (TexFAT), 1 FAT,
  setor de 512 B, sem flag de volume sujo, sem timestamps reais (data fixa: o Pi não tem relógio), só atributos de
  pasta. Não foi validado contra um volume formatado pelo Windows (os testes usam um `mkfs` próprio): o primeiro
  teste real é ler o cartão no Pi / com `chkdsk` no PC depois de escrever.

## Gravação segura (presets) e corte de energia

Arquivos parados no disco não correm risco: o risco só existe DURANTE uma gravação. Dois níveis:

* **Gravação comum** (`write_file`, comando `write`, `cp`): aloca e grava os dados, publica o arquivo novo e só então
  apaga o antigo. Um corte no meio nunca deixa um arquivo pela metade, mas, ao SUBSTITUIR um arquivo, pode deixar
  por um instante dois nomes iguais (o antigo e o novo, ambos inteiros). Serve para o que se pode refazer.
* **Gravação segura** (`gravar_seguro`; kernel `fs::write_file_seguro`; syscall `fs` op 12; app `ulib::fs::write_safe`):
  para presets e estado. Escreve `nome.tmp`, **lê de volta e confere** (conteúdo), guarda o anterior como `nome.bak`
  (o `.bak` velho é descartado) e renomeia `nome.tmp` para `nome`. `recuperar` (op 13, `ulib::fs::recover`; também
  chamada no início de cada gravação segura) conserta as sobras. Em `/dados`; no FAT32 de boot vira a gravação comum.

**O que acontece num corte durante `gravar_seguro`** (testado em CADA setor gravado, 4 versões seguidas, com outros
presets já no disco; depois de `recuperar`):

| Corte em... | Resultado |
|---|---|
| gravando `.tmp` (antes de a entrada existir) | o preset fica como estava; o `.tmp` não existe |
| `.tmp` inteiro, ainda não promovido | o preset fica como estava; `recuperar` apaga o `.tmp` |
| renomeando `nome` -> `nome.bak` | o preset fica como estava (`recuperar` desfaz o nome duplicado) |
| `nome` já virou `.bak`, `.tmp` ainda não promovido | `recuperar` promove o `.tmp`: a versão NOVA vale |
| renomeando `.tmp` -> `nome` | a versão nova vale (`recuperar` tira o nome duplicado) |

Pior caso: perde-se **só a gravação em andamento** (volta a versão anterior). O preset nunca fica vazio, pela metade
ou ausente depois da primeira gravação concluída, o `.bak` (se existe) é sempre uma versão inteira, e **nenhum
outro arquivo é tocado**. Pode sobrar espaço marcado sem dono (vazamento de clusters de uma gravação cortada, só
desperdício; o `chkdsk` do Windows recupera).

**Flag "volume sujo": o driver NÃO marca nem limpa** (`VolumeFlags`, bit 1, no setor de boot). Consequência: depois de
um corte o Windows não sabe que o volume pode ter sobras e não oferece o `chkdsk` sozinho; rode `chkdsk X:` se a
energia caiu durante uma gravação. Marcar/limpar custaria dois setores de boot por operação (e a cópia do backup);
se virar requisito, é uma mudança pequena em `bitmap_marca`/`insere_conjunto`.

## Testes

`cd store; cargo test` (host): `tests/exfat.rs` (16 testes: volume inválido, listar/ler/criar tamanhos de 0 a 100 KB,
nomes longos, pastas aninhadas, substituir/apagar/espaço devolvido, renomear/mover, 450 arquivos com crescimento de
pasta, fragmentação, volume acima de 2 TiB com cluster de 128 KiB, queda de energia em cada setor, com um `fsck`
independente). Também compila para `aarch64-unknown-none-softfloat` (`--no-default-features --features alloc`).

## O que sobrou do desenho anterior (região crua)

O crate `store` ainda tem `pkg` (pacote somente leitura `LPKG`), `log` (log append-only A/B com CRC, sobrevive a
queda de energia em cada setor), `region`/`storepack` (superbloco + ferramenta do PC) e `vstboard` (importador dos
boards/setlist do VSTBoard para formato compacto). **Nada disso é usado no boot**: não há mais partição 0xDA, nem
`sd-store.ps1`. Ficam como biblioteca testada. Se um dia os presets precisarem de escrita à prova de queda de
energia, o log pode ir para um arquivo dentro do `/dados`.

## Próximos passos

1. **Teste no cartão real**: Zerar cartão… (cria FAT 1 GB + exFAT), Montar imagem, Gravar; copiar arquivos para a letra
   `DADOS` no Windows; ligar o Pi e conferir a linha `Dados      :` e `ls /dados` no `fc`/`sh`.
2. **Medido no Pi 500 (rdbench, `/dados/clt.zip` de 149 983 KiB):** sequencial com pedidos de 4 KiB 1,10 MiB/s (7253 ms para
   8 MiB), 64 KiB 5,21 MiB/s, 1 MiB 5,24 MiB/s; aleatório de 4 KiB: média 3712 us. **Causa:** cada pedido refazia a busca
   do caminho, que relia o diretório raiz inteiro (um cluster de 32 KiB, ~3 ms) e a FAT; com pedaços de 32 KiB o
   kernel gastava metade do tempo no diretório. **Correção:** o driver guarda a última busca (`busca`), o último setor
   da FAT e a posição na cadeia de arquivos fragmentados; toda escrita invalida. Teste de regressão no host
   (`leitura_por_faixa_nao_rele_o_diretorio`: só os 8 setores do dado por pedido). Esperado: ~2x no sequencial e
   pedidos de 4 KiB próximos do custo do dado; falta medir de novo no Pi. **Se ainda for lento:** clock de 50 MHz
   (CMD6 high speed; hoje 25 MHz 4 bits, PIO), DMA/ADMA, e pedaços maiores que 32 KiB no kernel.
   lê por cluster).
3. ~~Leitura por faixa~~ FEITA: `fs::read_at`/`fs::stat64` no kernel, `SYS_FS` ops 10 (lê por faixa, em pedaços de 32 KiB) e 11
   (tamanho em 64 bits), e `ulib::fs::{read_at, stat64, Reader}` (`Reader::open`, `seek`, `read`, `read_exact_at`). No `/dados`
   lê só o necessário e o arquivo pode passar de 4 GiB; no FAT32 de boot lê o prefixo até `offset + len` (limite de 16 MiB).
4. Escrever em `/dados` pelo Pi (presets) e abrir no Windows com `chkdsk` para validar a conformidade.
5. `usage_kib` e gravação em etapas para `/dados`.
