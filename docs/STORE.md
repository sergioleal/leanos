# LeanOS: armazenamento de dados (pacote + log)

Estado: **especificação + protótipo** no crate [`store/`](../store). Integração ao kernel em andamento:
feitos o adaptador de bloco, a trava do barramento SD, a busca da partição 0xDA e a carga do pacote
(`src/storage.rs`, chamado no boot depois do FAT32); faltam a thread dona, as syscalls e a gravação no PC (seção 8).
Testes: `cd store; cargo test` (host; o crate também compila `no_std` para `aarch64-unknown-none-softfloat`).

O LeanOS é monousuário e monoaplicação. Não há sistema de arquivos geral para os dados da pedaleira.
Há **duas** estruturas, cada uma feita para um uso, mais um superbloco que diz onde elas ficam:

| Parte | Quem escreve | Quem lê | Onde vive |
|---|---|---|---|
| **Pacote** (amps `.nbn`, IRs, ícones, boards, setlist, MIDI/backing, SoundFonts) | só o PC (`storepack`) | todos os núcleos, sem trava | RAM, carregado no boot |
| **Log** (presets editados, estado, "último board") | só a thread dona do cartão | a thread dona (cópia em RAM se quiser) | região crua, 2 metades A/B |
| **Superbloco** | o PC, uma vez | boot | 1.º setor da região |

A FAT32 continua só para o firmware ler `config.txt`/`leanos.img`; nada disso passa por ela.

## 1. Cartões de até 2 TB

* Todo endereço é `u64` (LBA, tamanhos, offsets de região). 2 TB = ~3,9 bilhões de setores > 2^31;
  o teste `regiao_pacote_no_cartao_de_2tb` coloca a região acima de 2^31 setores.
* O tamanho do cartão **não** entra no custo do boot: o log tem tamanho fixo (`2 × half`) e o pacote
  tem uma área fixa (`pkg_setores`). Nada varre o cartão inteiro.
* Limites de hardware do SDXC/MBR: o endereço de bloco do SDXC (CMD17/CMD24) tem 32 bits (até 2 TiB)
  e a entrada de partição MBR tem início e tamanho de 32 bits. Um cartão de 2 TB (1,82 TiB) cabe;
  por isso a região fica **logo depois da partição FAT** (início perto de 0), e não no fim do cartão.
  Cartão > 2 TiB não existe como SD; se um dia houver, o MBR teria de dar lugar a GPT.
* O que sobra do cartão fica sem partição (ou para a FAT, se for grande). A FAT32 do `sd-wipe` já é de
  16 GB fixos, independente do cartão.

## 2. Região crua no cartão

```
setor 0 da região : superbloco (magic "LSTR", versão, tamanhos, CRC-32)         1 setor
1 .. 1+P          : área do pacote                                                P setores
1+P .. 1+P+H      : log, metade A                                                 H setores
1+P+H .. 1+P+2H   : log, metade B                                                 H setores
```

Padrões sugeridos: `P` = 4 GiB (8 388 608 setores; só o que o pacote ocupa é lido), `H` = 32 768 setores
(16 MiB por metade). Superbloco: `magic[4]="LSTR"`, `versão u32=1`, `regiao_setores u64`, `pkg_setores u64`,
`log_half u64`, `crc u32` (CRC-32 dos primeiros 32 bytes).

**Onde fica no cartão:** uma partição MBR de tipo `0xDA` (dados não-FS), logo depois da FAT32. O
`sd-wipe.ps1` agora cria as duas: FAT32 LEANOS de `-SizeGB` (padrão **2**) e a crua de `-DataGB`
(padrão **8**, `0` = não criar), sem letra de unidade; ele confere no MBR se o tipo ficou 0xDA e avisa se
o Windows não aceitou. O kernel lê o MBR (setor 0), acha a partição `0xDA` e usa o LBA inicial dela como
`inicio` da região (`region::acha_particao`). A FAT32 continua obrigatória (o firmware do Pi só lê FAT).
A partição nasce vazia: o superbloco/pacote/log entram na gravação (seção 8). Para teste em QEMU/host o
`storepack region` gera uma imagem de região (arquivo).

Nenhum desses passos grava no cartão por conta própria: `storepack` só produz arquivos; gravar é do
`sd-install.ps1` (regra do CLAUDE.md).

## 3. Pacote somente leitura (`LPKG`)

Tudo little-endian. O pacote é um bloco contíguo de bytes (serve igual como arquivo, na área crua ou na RAM).

```
0     cabeçalho (4096 B): magic "LPKG", versão u32=1, count u32, (res u32),
      index_off u64, str_off u64, str_len u64, data_off u64, total_len u64,
      index_crc u32 (CRC-32 de index_off .. str_off+str_len), header_crc u32 (CRC-32 dos bytes 0..60)
4096  índice: count × 32 B, ORDENADO por nome (bytes): name_off u32, name_len u16, kind u16,
      data_off u64, data_len u64, crc u32 (CRC-32 do blob), res u32
      tabela de nomes (UTF-8, sem separador; nomes = caminhos com '/')
      preenchimento até múltiplo de 4096
data  blobs, cada um alinhado a 4096 (DMA/NEON, leitura do cartão em setores inteiros)
```

* `get(nome)`: busca binária no índice, devolve `&[u8]` dentro do buffer (zero cópia, sem alocar).
* `parse` valida magic/versão, CRC do cabeçalho, CRC de índice+nomes e os limites de **todas** as
  entradas (nada fora do arquivo, nomes UTF-8). CRC dos blobs: `Entrada::crc_ok()` ou `verify()`.
* Determinístico: mesma pasta, mesmos bytes.
* `kind`: 0 blob, 1 NAM, 2 IR, 3 ícone, 4 preset. Informativo.
* Carga: o kernel lê o cabeçalho (8 setores), pega `total_len`, aloca (alinhado a 4096) e lê o resto.
  Depois do carregamento o buffer é imutável: qualquer núcleo lê sem trava e sem `Arc`.
* Atualizar o pacote (PC): invalida o setor 0, grava o resto, grava o cabeçalho por último. Queda no meio
  deixa "sem pacote" (CRC do cabeçalho falha), nunca um pacote pela metade (teste
  `gravacao_do_pacote_interrompida_...`). Um único pacote: se isso incomodar, dá para ter dois slots.

### O que vem do VSTBoard (`storepack import`)

O vstboard **não é alterado**. A ferramenta lê a pasta de dados dele (`dados\` ou um show exportado e
descompactado) e gera só o que o LeanOS usa:

| Do VSTBoard | No pacote | Observação |
|---|---|---|
| `boards/*.board.toml` | `boards/<arquivo>` (`LBRD`) | grafo: nós (plugin, mute, mixer, delay, octave, GM), ligações, dB, mutes. Na ordem alfabética (a "board pela posição" do VSTBoard) |
| `[setlist]` do `config.toml` ou `--setlist` | `setlist` (`LSET`) | músicas, board por música, faixa de controle, mudas, ganho/offset do backing |
| MIDI e backing da setlist | `media/<arquivo>` | copiados como estão (WAV/MID) |
| SoundFonts dos blocos GM | `soundfonts/<arquivo>` | |
| `state` base64 de cada plugin | só com `--com-estado`: `state/<board>/n<id>` | blob `VSTB` opaco (JUCE/XML do plugin); **inútil sem o VST3**, por isso fora por padrão |

Fora de propósito: posição no canvas, parâmetros de painel (ids de parâmetro do VST), caminho do `.vst3`,
skins, mapas MIDI (o LeanOS tem os próprios: D6/EC4), catálogo `presets/`, capas, desktops, gravações.
Dos plugins ficam só o **nome**, o **class id** (16 bytes) e o rótulo do preset: o LeanOS mapeia para uma
cadeia NAM/IR própria. Nos dados atuais, os 9 boards (1,7 MB com o estado) viram ~1,6 KB.

Os `.vstb` (estado de preset: cabeçalho `VSTB` + versão + tamanho + `VC2!` + XML do plugin) são opacos
para o armazenamento. Quando o LeanOS tiver o próprio formato de preset (parâmetros da cadeia NAM),
ele será o valor (opaco) de uma chave do log; o store não interpreta valores.

Formatos compactos (`store/src/show.rs`): `LBRD` = magic, versão u16, nome, in/out dB, n nós, n ligações; nó =
id, flags (midi/bypass/mudo), dB, tipo + carga; ligação = ponta (tipo u8 + u32) ×2 + portas. `LSET` = flags,
atraso, itens. Strings: u16 de tamanho + UTF-8. Decodificadores recusam entrada truncada.

## 4. Log append-only (`LHED` / `LREC`)

Duas metades de `H` setores. Cada metade: 1 setor de **cabeçalho** + registros sequenciais alinhados a setor.

```
cabeçalho: "LHED" | crc u32 | época u64 | base_seq u64 | exige_até u64
registro : "LREC" | crc u32 | seq u64 | época u32 | vlen u32 | klen u16 | flags u16 | pad u32 | chave | valor | pad
           (crc = CRC-32 de tudo menos o campo crc; flags bit0 = lápide/apagar; chave 1..1024 B)
```

Invariantes que dão a garantia de "puxar da tomada":

1. **Nunca se sobrescreve dado válido.** Um registro novo vai sempre no setor seguinte ao último.
2. Um registro só vale se: magic ok, **CRC ok**, `seq` = esperado (consecutivo desde `base_seq`), época igual à
   do cabeçalho da metade e cabe na metade. Registro rasgado, parcial, com lixo de uso anterior ou de
   outra época simplesmente "não existe" e encerra a leitura.
3. Depois de gravar o registro faz-se `flush()` (barreira); só então a operação é confirmada.
4. **Recuperação no boot**: lê os cabeçalhos das duas metades; ordena por época decrescente; para cada
   candidata, varre a cadeia (1 leitura de setor por registro + o resto do registro para o CRC) e aceita a
   primeira cuja cadeia chega ao `exige_até` do cabeçalho; senão cai na outra. O índice (chave → LBA/tamanho)
   fica em RAM (`BTreeMap`). Cauda inválida é ignorada e sobrescrita pelo próximo registro
   (`Recuperacao.descartou_cauda` avisa).
5. **Compactação** (metade cheia ou `compacta()`): (a) zera o cabeçalho da metade de destino (a antiga continua
   valendo); (b) copia só os registros vivos, em ordem de chave, com `seq` contínuo e época+1;
   (c) `flush`; (d) **por último** grava o cabeçalho novo com `exige_até` = último seq copiado; (e) `flush`.
   Se o cartão reordenar e o cabeçalho chegar antes dos registros, a cadeia não alcança `exige_até` e o boot
   usa a metade antiga (teste `compactacao_com_reordenacao_...`). Falta de espaço mesmo após compactar:
   `Error::Cheio`, sem perder o estado anterior.
6. Limitação conhecida: corrupção no MEIO do log (bit-rot) corta tudo que vem depois dela; o `get` depois da
   recuperação recusa (`Error::Crc`) em vez de devolver dado ruim. Para o volume de presets, a compactação
   mantém o log curto. Se importar, dá para gravar dois logs espelhados.

Chaves sugeridas: `preset/<plugin>/<caminho>`, `board/<nome>/<campo>`, `estado/ultimo-board`. Leitura de
preset: primeiro o log (edição do usuário), depois o pacote (de fábrica).

### Testes de queda de energia (host)

`queda_de_energia_em_cada_setor_e_byte`: grava 60 operações (várias compactações) registrando cada **setor**
escrito; para cada ponto de corte reabre o log e confere que o estado é **exatamente** o estado após *k* operações
completas ou *k+1* (a que estava em andamento), nunca misturado. Para o setor em andamento testa também
escrita parcial (0, 1, 4, 8, 100, 255 e 511 bytes). Outros: `quedas_em_sequencia` (corta, recupera, escreve,
corta de novo, 120 rodadas), `queda_durante_a_compactacao`, `log_detecta_corrupcao_de_crc`.

## 5. Concorrência

* **Pacote**: imutável na RAM, leitura livre de qualquer núcleo (sem trava, sem contador).
* **Log/cartão**: uma **thread dona** do cartão serializa tudo; as demais enviam pedidos por fila
  (SPSC/MPSC) e, se precisarem de resposta, esperam num evento. Um SD tem uma fila só: paralelismo não
  ajudaria, e a serialização garante o `seq` consecutivo. `Log` não é `Sync` de propósito.
* A thread de áudio **nunca** toca o cartão nem espera por ele: pede "salvar" e segue.
* Para ler preset sem esperar a dona, ela pode manter uma cópia em RAM do índice+valores (poucos MB).

## 6. Orçamento de RAM e tempo de boot

(Estimativas; o SDHCI atual faz polling de 1 setor por vez, então medir no Pi antes de prometer.)

| Item | RAM | Boot |
|---|---|---|
| Pacote | tamanho do pacote (hoje, uma demo com GeneralUser GS: 47 MB; só amps/IRs: poucos MB) | ~tamanho / vazão do SD (≈ 1 s para 50 MB a ~50 MB/s) |
| Índice do log | ~100 B por chave viva | varre ≤ H setores; típico: dezenas de setores. Pior caso H = 16 MiB ≈ 0,3–0,5 s |
| Superbloco + cabeçalhos | 1,5 KiB | 3 leituras |
| Buffer de compactação | um registro por vez | só quando enche |

Boot rápido: ler o pacote em blocos grandes (multi-bloco CMD18/DMA, hoje o driver tem `read_block` de 1 setor)
e adiar o `verify()` (CRC de todos os blobs) para segundo plano. Os CRCs de índice e cabeçalho, que são
baratos, rodam sempre.

## 7. Ferramenta do PC (`storepack`)

```
storepack pack   <pasta> <saida.pkg>                  # monta o pacote a partir de uma pasta
storepack import <dados-vstboard> <saida.pkg> [--setlist f.setlist.toml] [--com-estado]
storepack info|verify <arq.pkg>
storepack region <saida.img> <arq.pkg> [pkg_mib=512] [log_metade_setores=32768]  # imagem da região, para teste
```

`cd store; cargo build` (o `store/.cargo/config.toml` troca o alvo aarch64 da raiz pelo do host; de fora da
pasta `store`, passe `--target x86_64-pc-windows-msvc`, como faz o `sd-store.ps1`). Dependência: só `toml` (ferramenta do PC, atrás da feature `vstboard`); o leitor/log `no_std`
não depende de nada.

## 8. Falta para integrar ao kernel

1. ~~**Adaptador de bloco**~~ FEITO: `storage::SdRaw` (LBA absoluto, `SD_BUS` como trava do barramento,
   compartilhada com o FAT32; `Sdhci` ganhou `Clone`; o `flush` já é implícito, o driver só volta com o cartão livre).
2. **Thread dona do cartão** + fila de pedidos (put/delete/compacta/flush) e syscalls: `store_get(chave)`,
   `store_put`, `store_delete`, `pkg_get(nome) -> (ptr, len)` (ponteiro somente leitura para o pacote em RAM).
3. **Pacote no boot**: FEITO o básico (`storage::init`: páginas físicas alinhadas a 4096, fora do heap de
   32 MiB; `storage::pacote()` devolve `Package<'static>`; a mensagem de boot mostra o tempo de leitura).
   **Medido no Pi 500 (2026-11-29):** pacote de 45 985 KiB lido em **16 671 ms** (~2,7 MB/s) com CMD17, um setor por
   vez: lento demais. Trocado por CMD18 + auto-CMD12 (`Sdhci::read_blocks`, `BlockDev::read_many`, pedaços de 64 KiB);
   falta medir de novo. Se ainda for lento: clock de 50 MHz (CMD6 high speed), DMA/ADMA e ler só o que a primeira
   tela precisa (o resto do pacote sob demanda). Falta também `verify` em segundo plano. Sem a partição 0xDA o boot
   só imprime "Armazen.: sem particao 0xDA".
4. ~~**sd-wipe.ps1**: partição `0xDA`~~ FEITO no script (não executado: precisa do seu clique/UAC; o tipo 0xDA
   via `Set-Partition` não foi testado num cartão e é conferido no fim). **Ferramenta de gravação no PC**: `storepack` gerar o pacote e um `scripts\sd-store.ps1`
   (a combinar com o usuário, segue a regra do `sd-install`) gravar a região na partição `0xDA`
   (`region` já produz a imagem). Hoje nada disso grava no cartão.
5. **Formato de preset do LeanOS** (valor do log) e o mapeamento plugin do VSTBoard (nome/class id) → cadeia
   NAM/IR; escolher se `--com-estado` terá algum uso.
6. Decidir: vários `.nbn` grandes cabem na RAM? (o `nam/` tem o orçamento); `H` e `P` finais; se o pacote
   precisa de dois slots; leitura de `media/` (backing WAV) em *streaming* do cartão em vez de RAM.
