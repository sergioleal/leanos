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

## Verificação de integridade no cartão real

`chkdsk E:` do Windows na partição `DADOS`, depois de testes no Pi 500 (leitura, `mkdir`, `write`, `cp`, e o `rdbench`
com um arquivo de ~150 MB copiado pelo Windows):

* 2026-11-30, depois de criar a pasta `pasta1` pelo Pi (sem administrador): "Não há problemas no sistema de arquivos"; 160 KB
  em 5 arquivos + 96 KB em 3 índices + 160 KB do sistema = 13 clusters de 32 KiB, sem vazamento.
* Depois dos testes de comandos e do `rdbench`, como administrador: **"Não há problemas no sistema de arquivos. Nenhuma ação
  necessária."** Volume `AA48-161F`, rótulo `DADOS`; 29 921 280 KB totais, 150 208 KB em 8 arquivos, 4 índices,
  0 KB em setores defeituosos, 160 KB do sistema, 29 770 784 KB livres; unidade de alocação de 32 768 bytes
  (935 040 unidades, 930 337 livres).

Isso valida contra o verificador do Windows o que o driver grava (entradas de diretório com checksum, FAT, bitmap,
nomes longos) num volume formatado pelo próprio Windows. Não cobre corte de energia no meio de uma gravação (só nos testes
do host) nem cartões acima de 29 GB (o endereçamento de 2 TB foi testado só no host).

## Gravação em etapas e `df` por volume

* **Gravação em etapas** (`create_begin` / `create_step` / `create_finish`, usada pelo screenshot): o arquivo NÃO fica
  inteiro na RAM; o chamador fornece os bytes por pedaços (até 64 KiB) por um `fill(deslocamento, buffer)`.
  `fs::create_begin_in(dono, pasta, prefixo, ext, tamanho)` escolhe o volume pela pasta: `"/dados/capturas"` grava no exFAT
  (a pasta é criada se faltar; o nome é `<prefixo>NNNNN.<ext>`, NNNNN = maior número da pasta + 1), `""`/`"/"` a raiz da FAT
  de boot (`create_begin` continua igual). No exFAT os clusters são reservados no bitmap já no `begin` (o tamanho tem de
  ser conhecido) e devolvidos se a gravação for descartada (outro `begin` do mesmo processo, `create_abort`, erro num
  passo ou `finish` com o arquivo incompleto). O arquivo só aparece no diretório em `finish`: um corte antes disso
  deixa apenas clusters marcados sem dono, nunca um arquivo pela metade (testado cortando em cada setor).
  No driver: `comecar_numerado` / `comecar`, `escrever_pedaco`, `concluir`, `abortar`.
* **Screenshots** vão para `/dados/capturas/scrNNNNN.bmp` quando o `/dados` está montado (senão, para a raiz da FAT,
  como antes; o kernel avisa no serial se o `/dados` existe mas a reserva falhou).
* **`df` por volume:** `fs::usage_kib_at(caminho)`; `SYS_FS` ops 4 (livre) e 5 (total) aceitam um caminho em x1,x2
  (sem caminho, a FAT de boot, como antes); `ulib::fs::free_kib_at(path)` / `total_kib_at(path)`. O `fc` mostra o espaço do
  volume do painel ativo (atualiza ao trocar de painel com Tab). No exFAT usa a contagem de clusters livres em cache:
  não lê o cartão.

**Teste no QEMU** (sem cartão real): `storepack mkexfat <img> <setor-inicial> <setores>` acrescenta uma partição exFAT
mínima (formatador próprio, só para testes) a uma imagem de cartão simulado, e `storepack exfat <img> <ini> <setores>
ls|cat|uso [/caminho]` confere o resultado no PC. Imagem usada: FAT32 de 64 MiB (`make-sd-image.ps1`) + exFAT de 64 MiB em
128 MiB (o QEMU exige potência de 2), rodando `qemu-test.ps1 -Features demo_deck -SdImage <img>`.

## Gravação em etapas para apps (`ulib::fs::Writer`)

O `ulib::fs::write` grava até 60 KiB por chamada (e substitui o arquivo). Para arquivos maiores (gravações de áudio,
pacotes, capturas) em `/dados` use o `Writer`: **o tamanho total é declarado no começo**, os dados vão em blocos de
qualquer tamanho e o arquivo só aparece na pasta em `finish` (sem RAM proporcional ao arquivo: o kernel junta até 64 KiB e
grava). Uma gravação em etapas por vez em todo o sistema.

```rust
let mut w = ulib::fs::Writer::begin("/dados/gravacoes/take1.raw", total_bytes)?;   // não pode existir; a pasta tem de existir
for bloco in blocos { if !w.write(bloco) { /* erro: arquivo descartado */ } }
w.finish();   // false se faltarem bytes; w.abort() ou largar o Writer sem finish descarta e devolve o espaço
```

Kernel: `SYS_FS` ops 12 (começa: path x1,x2; tamanho x3), 13 (bytes: ptr x1, len x2), 14 (conclui), 15 (desiste);
`fs::create_begin_path` / `create_write`. Passar do tamanho declarado, ou concluir com bytes faltando, descarta o arquivo.
Um app que morre no meio deixa o espaço reservado até a próxima gravação em etapas (o kernel descarta o job de quem já saiu).

## Testes automáticos no cartão (docs/TESTES.md)

* `scripts/testes-colher.ps1` (Windows, **somente leitura** no cartão): acha o volume exFAT de rótulo `DADOS`, copia as sessões do pacote atual de `\testes` (`-Tudo`: todas)
  para `out\testes\AAAAMMDD-HHMMSS\` e replica em `out\testes\ultimo\` (conveniência; a análise usa a pasta datada); mostra quantos arquivos e a primeira linha
  `RESULTADO` de cada sessão. Avisa e sai com 1 se não achar o volume ou a pasta `\testes`. `-Drive X:` (vários volumes
  DADOS) e `-Origem <pasta>` (testar o script sem cartão).
* Roteiro do `/dados`: `sdcard/files/testes/dados/teste.sh` (parte do SHELL: `mkdir` aninhado, `>`, `>>` 20 vezes, `cp`,
  `mv`, `rm`, `write`) + o app **`dtest`** (`user/src/bin/dtest.rs`, "Teste dados": precisa estar numa tecla do estúdio
  para ir ao cartão). O `dtest` confere o que o shell fez e testa: `df` do volume, gravar/ler/comparar byte a byte (40 KiB
  pelo `write`, 300 KB em etapas com blocos de 7000 B, lidos com pedidos de 4096/65536/33333 B), leitura por faixa nas
  bordas e além do fim, desistir devolve o espaço, arquivo incompleto não aparece, não sobrescreve, dados além do tamanho,
  `cp`/`mv`/`rm`, caixa (`Caixa.txt` x `caixa.txt`), nome de 65 caracteres, pasta com 60 arquivos (a pasta cresce) e
  remoção, pasta não vazia não apaga, velocidade de escrita e de leitura com conferência (2 MiB por padrão, `dtest <pasta> <mb>`),
  e limpa o que criou. Escreve `<pasta>/resultado.txt` (`RESULTADO dados OK|PARCIAL|FALHA passou/total`, `OK`/`FALHA`/`INFO`).
  Sem o `dtest` no cartão, o `teste.sh` grava `RESULTADO dados FALHA 0/0` com o motivo.
* **Idempotente** (o roteiro roda várias vezes na mesma pasta do cartão): o `teste.sh` apaga a própria área (`sh/`,
  `rdbench.txt`) antes de começar e o `dtest` limpa as sobras de uma execução interrompida (`tmp/`) e confere que `sh/` só
  tem o que o roteiro cria (`sh_sem_sobras`). A primeira execução no Pi (pacote #0039/#0040) deu 33/33; a segunda deu
  31/33 porque o roteiro herdou `b.txt` e `cresce.txt` da primeira (falha do roteiro, não do driver); corrigido.
* **`mv` sobre um destino que já existe** (decisão: como o `mv` do Unix): arquivo sobre arquivo **substitui** o destino (e
  libera o espaço dele); arquivo sobre pasta, pasta sobre arquivo e pasta sobre pasta são **erro** (nada muda); o mesmo nome
  não faz nada. `cp` sobre um arquivo existente também substitui. Testado no host (`renomear_sobre_destino_existente`) e no
  `dtest` (`mv_sobrescreve_arquivo`, `mv_sobre_pasta_erra`).
* Não coberto por script (manual): screenshot em `/dados/capturas` (depende do D6) e corte de energia no meio da gravação.

## Desempenho por cartão (roteiro `cartao`)

O roteiro `cartao` (`sdcard/files/testes/cartao/teste.sh` + app `cartao`, "Cartão SD" no D6) identifica o cartão e mede o
desempenho; o resultado vai para `/dados/testes/cartao/resultado.txt` (`INFO cartao_modelo:` é a linha da tabela do painel) e
fica **uma tabela por cartão** aqui, com o modelo. O que ele registra:

* **Identificação** (lida pelo driver SDHCI; `identificacao.txt` tem o texto completo): CID (fabricante, produto, revisão, série,
  data), CSD (versão, capacidade, `TRAN_SPEED`), OCR (CCS, janela de tensão, S18A), SCR (versão do SD, larguras de barramento,
  CMD20/CMD23), SD Status (speed class C, UHS U, video class V, application performance class A1/A2, AU), o que o **CMD6 em
  modo consulta** (sem trocar de modo) diz que o cartão aceita, o clock real, a largura e o modo em uso (default speed, 25 MHz,
  4 bits, 3,3 V) e a versão do SDHCI.
* **Velocidade:** escrita e leitura sequencial no `/dados` com pedidos de 4 KiB, 64 KiB e 1 MiB (8 MiB por teste, conteúdo
  conferido), leitura aleatória de 4 KiB (256 leituras: média, P50, P99, pior), e no kernel: CMD17 (256 setores espalhados),
  CMD24 (128 gravações de 1 setor) e escrita aleatória de 4 KiB (numa área do `/dados` reservada e devolvida), e a **FAT de boot**
  (4 MiB escritos e lidos pelo caminho do kernel, blocos de 64 KiB).
* **CPU:** o driver é polling (a CPU fica presa durante a transferência): `% do tempo dentro do driver` e `ms de CPU por MiB`.
* **Pico de bloqueio:** a maior chamada contínua ao cartão (as chamadas rodam sob a trava do barramento, com IRQs desligadas:
  é o que pode causar pausas no áudio) e quantos comandos tiveram erro (o driver não retenta).
* **O que o cartão aceitaria** (nada disto é ligado; decisão do usuário: ficar com ~10 MiB/s): 50 MHz em modo high-speed (CMD6)
  dobraria o teto do barramento de 4 bits; SDR50/SDR104/DDR50 (UHS-I) exigem trocar o sinal para 1,8 V.

API: `ulib::fs::sdinfo(modo, buf)` / `SYS_FS` op 16 (modo 0 identificação, 1 estatísticas do driver, 2 zera, 3 microbench).

### Cartão antigo: FAT32 + exFAT de 29,5 GB (pacote #0042, roteiros `dados` e `rdbench`)

| Métrica | Valor |
|---|---|
| leitura sequencial 4 KiB / 64 KiB / 1 MiB | 8,14 / 10,74 / 10,61 MiB/s |
| escrita sequencial (64 KiB) | 7,58 MiB/s |
| leitura aleatória 4 KiB | média 577 us, pior 926 us |
| `df` livre | 29 769 888 KiB |

### Cartão novo: SanDisk Extreme GO 128 GB microSDXC UHS-I (V30, A2)

Embalagem: leitura até 240 MB/s, escrita até 120 MB/s (UHS-I SDR104, 1,8 V); no Pi 500 o driver usa 3,3 V, 25 MHz e 4 bits,
então o teto é o do barramento, não o do cartão. **Valores medidos: a preencher com a primeira colheita do roteiro `cartao`
(`out\testes\ultimo\cartao\resultado.txt`).**

| Métrica | Antigo | Novo | Ganho |
|---|---|---|---|
| leitura sequencial 4 KiB | 8,14 MiB/s | | |
| leitura sequencial 64 KiB | 10,74 MiB/s | | |
| leitura sequencial 1 MiB | 10,61 MiB/s | | |
| escrita sequencial 64 KiB | 7,58 MiB/s | | |
| leitura aleatória 4 KiB (média / pior) | 577 us / 926 us | | |
| CMD17 / CMD24 isolados (média) | | | |
| escrita aleatória 4 KiB (média / P99 / pior) | | | |
| pico de bloqueio do driver / erros | | | |

## Medidas no Pi 500 (roteiro `dados`, pacote #0042)

Cartão de 29,5 GB, exFAT com clusters de 32 KiB, mesmo cartão e mesma execução do `dtest` + `rdbench gerar`:

| Medida | Valor |
|---|---|
| escrita em etapas (`Writer`), 2 MiB, blocos de 64 KiB | **7,58 MiB/s** |
| leitura com conferência byte a byte, pedidos de 64 KiB | **10,03 MiB/s** |
| `rdbench` sequencial, pedidos de 4 KiB / 64 KiB / 1 MiB | 8,14 / 10,74 / 10,61 MiB/s |
| `rdbench` aleatório, 64 leituras de 4 KiB | média 577 us, pior 926 us |
| `df` livre no `/dados` | 29 769 888 KiB |

Leitura em ~10,7 MiB/s é o teto de 25 MHz em 4 bits com polling (veja "Próximos passos", item 2: 50 MHz e DMA ficam como opção futura); a escrita fica ~30% abaixo.

## Corte de energia durante uma gravação

Arquivos parados no disco não correm risco; só existe risco DURANTE uma gravação. **Uma queda de energia enquanto um
arquivo está sendo gravado pode perder esse arquivo (aceito; decisão do usuário)**: os outros arquivos e o volume
continuam íntegros (o arquivo novo só aparece no diretório depois de os dados estarem gravados; testado cortando a
escrita em cada setor). Um corte ao SUBSTITUIR um arquivo pode deixar por um instante dois nomes iguais, ambos
inteiros. O driver não marca nem limpa o flag "volume sujo" (`VolumeFlags`, bit 1 do setor de boot): depois de um
corte, rode `chkdsk X:` no Windows para recuperar espaço marcado sem dono. Não há gravação segura (`.tmp` + `.bak`) nem
log append-only para presets (foram implementados e retirados a pedido; o log do crate `store` continua testado).

## Testes

`cd store; cargo test` (host): `tests/exfat.rs` (18 testes: volume inválido, listar/ler/criar tamanhos de 0 a 100 KB,
nomes longos, nomes case sensitive, pastas aninhadas, substituir/apagar/espaço devolvido, renomear/mover, 450 arquivos com
crescimento de pasta, fragmentação, volume acima de 2 TiB com cluster de 128 KiB, leitura por faixa (sem reler o
diretório), cache de busca, escrita em etapas (numeração, abortar, incompleto, fragmentado) e queda de energia em CADA setor
(escrita comum e em etapas), com um `fsck` independente). Também compila para `aarch64-unknown-none-softfloat` (`--no-default-features --features alloc`).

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
   pedidos de 4 KiB próximos do custo do dado. **Medido de novo no Pi (pacote #0007), mesmo arquivo:**

   | Teste | Antes | Depois |
   |---|---|---|
   | sequencial, pedidos de 4 KiB | 1,10 MiB/s (7253 ms) | **7,78 MiB/s** (1027 ms) |
   | sequencial, pedidos de 64 KiB | 5,21 MiB/s (1533 ms) | **10,68 MiB/s** (748 ms) |
   | sequencial, pedidos de 1 MiB | 5,24 MiB/s (1526 ms) | **10,64 MiB/s** (751 ms) |
   | aleatório, 64 leituras de 4 KiB | média 3712 us, pior 3914 us | média **614 us**, pior 743 us |

   O sequencial grande chegou a ~10,7 MiB/s, o teto de 25 MHz em 4 bits com leitura por polling (12,5 MB/s teóricos);
   o aleatório ficou 6x melhor. Cada pedido de 4 KiB ainda custa ~0,5 ms de overhead de syscall + CMD18. Decisão sobre
   50 MHz/DMA: **decidido ficar com ~10 MiB/s por ora**.

   **Opção futura (não implementada, com risco e teste obrigatório no Pi):** (a) clock de 50 MHz em modo high-speed:
   CMD6 (switch function) para o cartão, bit HIGH_SPEED_EN no controlador e divisor do clock; teto sobe para ~20 MiB/s;
   o risco é um cartão que anuncia o modo e falha a 50 MHz (deve voltar a 25 MHz sozinho se o CMD6 ou a primeira leitura
   falhar); (b) DMA/ADMA no lugar de polling (libera o núcleo durante a leitura e passa do teto de PIO); mexe no
   driver `sdhci.rs`, nas travas e no alinhamento dos buffers. Antes de qualquer uma, rodar o `rdbench` para ter a linha de base
   acima. Cartões UHS-I (1,8 V) ficam de fora: exigem troca de tensão. **Se ainda for lento:** clock de 50 MHz
   (CMD6 high speed; hoje 25 MHz 4 bits, PIO), DMA/ADMA, e pedaços maiores que 32 KiB no kernel.
   lê por cluster).
3. ~~Leitura por faixa~~ FEITA: `fs::read_at`/`fs::stat64` no kernel, `SYS_FS` ops 10 (lê por faixa, em pedaços de 32 KiB) e 11
   (tamanho em 64 bits), e `ulib::fs::{read_at, stat64, Reader}` (`Reader::open`, `seek`, `read`, `read_exact_at`). No `/dados`
   lê só o necessário e o arquivo pode passar de 4 GiB; no FAT32 de boot lê o prefixo até `offset + len` (limite de 16 MiB).
4. Escrever em `/dados` pelo Pi (presets) e abrir no Windows com `chkdsk` para validar a conformidade.
5. ~~`usage_kib` e gravação em etapas para `/dados`~~ FEITO (seção acima).
