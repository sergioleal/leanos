# LOPS: Low-latency Optimized Plugin Standard

Status: **plano e arquitetura** (atualizado em 2026-11-30 com as decisões do usuário). As fases P1 a P3 estão
prontas (veja a tabela de fases): `lops/`, `plugins/gain`, `plugins/ir` e `plugins/nam` existem no repositório, e o
contrato vigente é o de `docs/LOPS.md`. As partes de PluginBoard, `manifest.toml`, `boards/*` e `setlist` (seção 7) são
plano: o que existe é o `rig` com `rig.txt` (`docs/RIG.md`).

## 1. Objetivo e decisões

Ter no rig de guitarra do LeanOS uma cadeia de **plugins de som** (amps, caixas, efeitos) escolhida por
preset, onde o próprio NAM e a convolução de IR também são plugins. O formato se chama **LOPS**.

Decisões do usuário (2026-11-30):

1. **Crate separado** para o formato (`lops`), não módulos soltos dentro do `nam`.
2. **Mono** na v1 (estéreo e grafo ficam para depois).
3. **Os plugins não fazem parte do LeanOS.** Eles são artefatos à parte (binários próprios, de fontes
   próprias), então **qualquer licença** serve (MIT, GPL...): o código do sistema e o de cada plugin nunca
   são ligados num mesmo binário. O LeanOS só define o formato LOPS, carrega e roda os plugins.
4. **Primeiro migrar o NAM e a IR para o LOPS**, antes de portar qualquer efeito.

Não é objetivo: carregar binários VST3/CLAP/LV2 de terceiros (exigiria um Linux por baixo: glibc, C++,
X11); interface gráfica por plugin (a interface é do sistema: D6, tela, MIDI); sidechain e instrumentos
na v1.

## 2. Arquitetura

```
                       /plugins/nam.plg   /plugins/ir.plg    /plugins/<outros>.plg   (no cartão, fora da imagem do SO)
                              │                 │                     │
  Pi: kernel ── loader de módulos ──▶  processo de áudio ("rig": o host)  ──▶  entrada USB / saída USB
                                         │
   entrada ─ ganho ─ gate ─ [plugin] ─ [plugin NAM] ─ [plugin IR: caixa] ─ EQ ─ [plugin] ─ [IR: sala, em paralelo] ─ volume ─ saída
```

### 2.1 Quem é quem

- **Formato LOPS** (`lops`, crate `no_std` no repositório do SO): a especificação, os tipos da ABI e um SDK
  fino para autores de plugin. É a única coisa que o SO e os plugins compartilham.
- **Host** (o processo de áudio, hoje o `nambench`/futuro app de rig): lê o preset, carrega os módulos,
  cria as instâncias, liga os parâmetros ao MIDI/D6 e chama `process` a cada bloco.
- **Plugin**: um módulo ELF em `/plugins/<nome>.plg` (nomes minúsculos; o FAT do LeanOS lê e grava nomes longos VFAT, com caixa preservada).
  Fica fora da imagem do SO e do `MANIFEST` do kernel; só vai ao cartão o que o preset usa.
- **Gate, EQ e ganho** continuam como estágios internos do host por enquanto (são pequenos e fixos); podem
  virar plugins depois sem mudar a ABI.

### 2.2 A ABI (C, estável, versionada)

Um plugin exporta uma única função de entrada que devolve a tabela de funções (o mesmo padrão das
bibliotecas `/lib`, `extern "C"`). Esboço do conteúdo:

| Item | Função |
|---|---|
| `abi_version` | Versão do LOPS; o host recusa versão que não conhece |
| `descriptor()` | id (`com.autor.nome`), nome, versão, autor, **licença**, parâmetros (nome, unidade, mín., máx., padrão, passo/enum), **assets** que aceita (ex.: `model` `.nbn`, `ir` `.nbi`), tamanho de bloco exigido (0 = qualquer até 256) e latência em amostras |
| `create(host, sample_rate, max_block)` / `destroy` | Cria e destrói uma **instância** (várias por módulo: 8 NAM = 8 instâncias do mesmo código) |
| `set_param(i, v)` / `get_param(i)` | `v` em unidades reais, já limitado a `mín..=máx` pelo host |
| `load_asset(i, bytes)` | Entrega os dados (modelo NAM, IR) já lidos pelo host; devolve erro se inválidos |
| `reset(inst)` | Zera o estado (caudas), mantém parâmetros |
| `process(inst, in, out, n)` | Mono, `n` amostras; `in` e `out` **nunca se sobrepõem** (o host valida; `docs/LOPS.md` seção 2) |
| `memory_bytes(inst)` | Memória usada (o host soma e mostra) |

**API do host** (`host_api`, ponteiro de funções que o plugin recebe): `alloc`/`free` (o plugin é
`no_std` e usa o alocador do host por baixo do `alloc`), `log`, `uptime_us`. Nada de syscalls diretas: se
o plugin não precisa do SO, ele não pode quebrá-lo.

**Regras de tempo real:** `process` nunca aloca nem bloqueia e não faz E/S; mudança de parâmetro não pode
gerar clique; ponto flutuante e NEON liberados (o processo de áudio é hardfloat; o kernel não usa FP).

**SDK em Rust:** `lops` oferece um trait seguro e uma macro que gera a tabela C, de modo que o autor de
plugin escreve `impl Plugin for MeuEfeito` e `export_plugin!(MeuEfeito)`. Plugins em C/C++ usam o cabeçalho
da ABI.

### 2.3 Carregamento de módulos (trabalho no kernel)

Hoje o LeanOS já carrega **bibliotecas compartilhadas** de `/lib` (`src/shlib.rs`): ELF ligado num endereço
fixo na janela `0x4020000000..0x4030000000`, código compartilhado entre processos, `.data`/`.bss` por
processo. Plugins precisam de algo parecido, mas **sem endereço fixo**: vários autores compilam
separadamente e não podem disputar a mesma faixa. Duas opções:

- **A. Faixas fixas por plugin** (reuso total do loader atual; o formato reserva uma faixa por id). Serve
  para o protótipo, mas dois plugins de autores diferentes podem colidir.
- **B. Módulo independente de posição** (ELF PIE com relocações `R_AARCH64_RELATIVE`; o kernel escolhe a
  base livre numa janela de plugins e aplica as relocações). Um pouco mais de loader (cerca de uma centena
  de linhas), nenhum acoplamento entre plugins. **Recomendada.**

O loader também precisa aceitar **código com NEON/FP** no espaço de usuário (já vale para o `nambench`) e
dar ao módulo um heap (o do host, via `host_api`). Isolamento entre plugin e host: não há (mesmo espaço de
endereçamento); é aceitável, o plugin é código que o próprio usuário escolheu instalar.

### 2.4 NAM e IR como plugins

| Plugin | Parâmetros | Assets | Observação |
|---|---|---|---|
| **NAM** (`com.leanos.nam`) | `size` 0..1 (Lite a Full) | `model` (`.nbn`) | O núcleo NEON atual vira o módulo, sem mudar o algoritmo. Bloco escolhido pelo plugin em `create` (`block_from_create`: 16, 32, 64 ou 128) |
| **IR** (`com.leanos.ir`) | `level` dB, `mode` (0 = substitui: caixa; 1 = soma: sala em paralelo). *(`mix` e `normalize` do plano original não existem: `plugins/ir/src/lib.rs` só expõe `mode` e `level`.)* | `ir` (`.nbi`) | Contém o convolver uniforme e o não uniforme (escolhe pelo tamanho); a normalização L2 da sala passa a ser do plugin. Bloco escolhido em `create` (16 a 128) |

Critérios de aceitação da migração (iguais aos medidos hoje, para não perder nada):
- **Resultado idêntico:** a saída bate bit a bit com a do código atual nos testes do PC e a soma de
  verificação do `nambench` continua `iguais` no Pi.
- **Desempenho:** custo por bloco no máximo 2% acima do atual; 8 NAM Full com caixa e sala por processo
  (modo C, 2×4 em 2 cores) continua com **pior caso de 75% ou menos**.
- Várias instâncias do mesmo módulo e vários processos carregando o mesmo módulo funcionam (código
  compartilhado na RAM).

### 2.5 Presets e controle ao vivo

- **Preset:** versão + lista ordenada de (id do plugin, valores dos parâmetros, assets por nome) + estágios
  internos (gate, EQ, ganhos). Gravado no cartão com versão e CRC. Id desconhecido ou módulo ausente é
  ignorado com aviso, nunca derruba o sistema.
- **Mapa de controle:** (instância, parâmetro) ↔ CC MIDI ou tecla do D6. O host só chama `set_param` já
  limitado ao intervalo declarado. É o que o R2.4 ("juntar tudo") usa.

### 2.6 Orçamento de tempo real

Cada plugin é medido no Pi (`fxbench`, nos moldes do `nambench`): µs por bloco de 64 e pior caso, em % do
orçamento de 1333 µs. A soma do pior caso por núcleo de áudio fica abaixo de 100%, com meta de 75% ou
menos. O descritor do plugin traz o custo medido para o host avisar antes de estourar.

## 3. Como portar um plugin de outro projeto

Como os plugins são externos ao SO, **a licença do original não é problema** (GPL inclusive).

1. Reescrever o DSP em Rust (ou compilar em C/C++ freestanding) implementando o LOPS.
2. **Teste de referência numérica no PC:** compilar o código original no PC, gerar saída para entradas
   fixas e comparar com o porte dentro de uma tolerância (o mesmo método do NAM contra o numpy).
3. Testes de contrato comuns: silêncio gera silêncio, sem NaN em entradas extremas, parâmetros nos limites,
   mudança de parâmetro sem salto, `reset` repetível.
4. Medir no Pi e registrar o custo.

Origens: **Airwindows** e **MDA** (reescrita, um por um); **Faust → Rust** (`faust -lang rust`) com um
wrapper pequeno, que abre os amps do **Guitarix**; **x42** e **LSP** caso a caso. Cada plugin é um módulo
`.plg` que carrega a licença no descritor.

## 4. Plano em fases

| Fase | Entrega | Depende de |
|---|---|---|
| **P0** | Este plano e as decisões (feito) | |
| **P1** ✅ | Especificação LOPS (`docs/LOPS.md`, ABI v1), cabeçalho C (`lops/include/lops.h`) e crate `lops` (tipos, trait `Plugin`, macro `export_plugin!`, alocador do host, wrapper `lops::host`); 11 testes no PC com plugins de teste (ganho, bloco fixo com asset) | P0 |
| **P2** ✅ | Loader de módulos no kernel (opção B: PIE + relocações `R_AARCH64_RELATIVE`, janela de plugins, syscall `plugin` 45); módulo `gain.plg` carregado de `/plugins` e testado no QEMU | P1 |
| **P3** ✅ (medida no Pi 500) | **NAM e IR migrados para plugins** (seção 2.4): módulos `nam.plg` e `ir.plg` em `plugins/`; o `nambench` (tecla 5) é o host: carrega os módulos, confere a saída contra a cadeia nativa e mede o sobrecusto. Testes bit a bit no PC passam (inclusive com o modelo, a caixa e a sala reais). No Pi (2026-11-30): saída **igual bit a bit** em 600 blocos e sobrecusto de cerca de +0,9% (1 cadeia) e 0,0% (4 cadeias) na mediana, dentro do critério de 2% (no QEMU a comparação não vale: o NAM NEON nativo já difere de si mesmo entre instâncias) | P2 |
| **P4** | **PluginBoard em modo LOPS (antes "modo LeanOS") e o player `rig`** *(o `rig` e o `rigpkg` existem; o PluginBoard é plano)* (seção 7): o PluginBoard (Windows) edita boards e setlists só com o que roda no Pi e gera o pacote; o `rig` (LeanOS) toca o pacote. Subfases P4a a P4e | P3, R2.3 |
| **P5** | Portes de efeitos (lote 1: Airwindows; depois Faust/Guitarix), cada um com teste de referência e custo medido | P3 |
| **P6** | Estéreo e grafo configurável; gate/EQ como plugins | P4 |

O uso ao vivo depende do R2.3 (entrada e saída de áudio com latência baixa); P1 e P2 andam em paralelo.

## 5. Riscos

- **Desempenho do módulo carregado:** código PIE e chamada indireta podem custar um pouco; a meta de 2% é
  medida na P3 e é o critério de parada.
- **Loader com relocações:** é código novo no kernel; por isso a P2 só tem um plugin trivial e testes no
  QEMU antes de mexer no NAM.
- **Nomes de arquivo:** hoje o FAT aceita nomes longos (VFAT, minúsculas); no plano original, só 8.3: `nam.plg` cabia, mas ids longos não; o id real vem do descritor, o nome do arquivo é só o
  endereço. Conferir se o kernel lê nomes longos (VFAT) antes de depender deles.
- **Sem isolamento:** plugin defeituoso derruba o processo de áudio (não o kernel). Aceitável na v1.
- **Escopo:** portar sob demanda, só o que o usuário usa no rig.

## 6. Pontos confirmados (2026-11-30)

Todos confirmados pelo usuário, nas versões recomendadas:

1. **Nome:** LOPS (Low-latency Optimized Plugin Standard). Renomeado de LOSP (LeanOS Sound Plugins) em 2026-12-03 a pedido do usuario;
   a primeira linha util do `rig.txt` passou de `losp-rig 1` para `lops-rig 1` (o leitor ainda aceita `losp-rig` como alias antigo).
2. **Módulo independente de posição (opção B)** em vez de faixas fixas por plugin (opção A). Recomendo B.
3. **Onde ficam as fontes dos plugins:** numa pasta `plugins/` do mesmo repositório (fora do build do
   kernel e fora da imagem) ou já num repositório separado. Recomendo a pasta agora e separar depois.
4. **Extensão do arquivo:** `.plg` em `/plugins` (minúsculas, em `/plugins`).

## 7. PluginBoard em modo LeanOS e o player `rig` (P4)

Pedido do usuário (2026-11-30): o app de rig deve ser **o mesmo player do VSTBoard (agora PluginBoard,
`C:\tmp\apps\vstboard`) adequado ao LeanOS**: edita-se no Windows e gera-se um pacote para executar no Pi.
O PluginBoard ganha um **"modo LeanOS"** que limita a configuração ao que roda aqui (por exemplo, sem VST).
Esta seção é só plano; nenhum código do PluginBoard foi alterado (é outro repositório).

### 7.1 O que já existe e se aproveita

- **PluginBoard** (Rust, workspace): `engine` (grafo, áudio, MIDI, delay, octave, gm, player, backing...),
  `app` (interface eframe, boards, setlists, D6, MIDI maps) e `plugin-api` (abstração independente de
  formato com `PluginFormat { Vst3, Vst2, Clap }`, `PluginInstance` na thread principal e `RtProcessor` na
  thread de áudio). Essa abstração é o lugar natural de um quarto formato: **LOPS**.
- **`leanos-store`** (`store/`): modelo `show` (Board, Setlist, nós `Plugin`, `Mixer`, `Delay`, `Octave`,
  `Gm`, `Mute`), formatos compactos `LBRD`/`LSET`, pacote `LPKG` e o importador `vstboard` (lê os `.toml` do
  VSTBoard). Hoje só importa e nada disso é usado no boot.
- **`/dados` exFAT** no cartão (`docs/STORE.md`): onde o pacote mora, legível no Windows como uma letra.

### 7.2 Ideia central: um só DSP, dois hosts

Os plugins LOPS são código Rust `no_std` (o trait `lops::Plugin`). Isso permite **compilá-los também para
x86_64 e ligá-los dentro do PluginBoard**, como um formato a mais ao lado de VST3/CLAP:

```
                 ┌── PluginBoard (Windows) ── formato LOPS: o mesmo código dos plugins, compilado p/ x86_64
 plugin LOPS ────┤        (edita, ouve, valida, gera o pacote)
 (crate Rust)    └── LeanOS (Pi 500) ──────── módulo .plg (ELF aarch64) carregado pelo kernel, tocado pelo `rig`
```

Assim o que se ouve ao editar no Windows é o mesmo algoritmo que roda no Pi (no PC cai no caminho escalar do
NAM e a saída difere do NEON por algo da ordem de 1e-7: igual ao ouvido, não bit a bit). Os nós internos do
PluginBoard que o LeanOS usa hoje (Delay, Octave, Gm/SoundFont, Mixer) precisam existir dos dois lados:
viram plugins LOPS (ou nós do `rig` com a mesma implementação compartilhada).

### 7.3 O "modo LeanOS" do PluginBoard

Uma chave de configuração (`modo = "leanos"`) que muda o programa de "tocar no Windows com tudo" para "montar
algo que o Pi toca":

| Aspecto | Modo normal | Modo LeanOS |
|---|---|---|
| Formatos de plugin | VST3, VST2, CLAP | **só LOPS** (varredura e carga de VST desligadas) |
| Catálogo | plugins instalados | plugins LOPS conhecidos (descritor: id, parâmetros, assets, custo) |
| Nós do grafo | todos | só os que o `rig` implementa (Plugin LOPS, Mixer, Mute, e os nós internos portados) |
| Áudio | dispositivos do Windows, taxas livres | 48 kHz, bloco de 64, mono na v1; dispositivo de ouvir é só o do PC |
| Assets | `.nam`, `.wav`, SoundFonts em qualquer lugar | convertidos (`.nbn`, `.nbi`) e dentro do pacote; arquivos fora do formato são recusados |
| MIDI/D6 | qualquer mapa | só controles que o LeanOS lê (D6, EC4, MIDImix, KeyStep) |
| Orçamento | ilimitado | **custo estimado** (µs por bloco de 64, do `fxbench`) somado por cadeia: avisa e bloqueia acima do limite |
| Interface de plugin | GUI nativa do VST | só os parâmetros do descritor (sliders do próprio PluginBoard) |

O **verificador LeanOS** roda o tempo todo e mostra os problemas na tela (nó não suportado, plugin LOPS
desconhecido, asset ausente ou fora de 48 kHz, orçamento estourado), e **Gerar pacote LeanOS** só habilita com
zero erros.

### 7.4 O pacote

Uma pasta (copiada para `/dados` pelo Windows, como arrastar arquivos) com tudo que o `rig` precisa:

- `manifest.toml`: versão do formato, data, hash de cada arquivo, ids e versões dos plugins usados, custo
  estimado por board;
- `boards/*` e `setlist` (formatos `LBRD`/`LSET` do `leanos-store`, ou um TOML simples; decidir na P4a);
- `plugins/*.plg`: os módulos exatamente nas versões usadas (ficam também em `/plugins` da FAT? ver 7.6);
- `models/*.nbn` e `ir/*.nbi` (convertidos), `media/` (MIDI, backing) e `soundfonts/`;
- presets e estado dos parâmetros por nó.

O `rig` recusa pacote cujo hash ou formato não confere, sem derrubar o sistema.

### 7.5 O player `rig` (LeanOS)

App do LeanOS (tecla do D6) que: abre o pacote em `/dados/<pacote>`, carrega os módulos `.plg` de que a
setlist precisa (pré-carga da música seguinte, para a troca ser instantânea), monta a cadeia de cada board com
o `lops::host`, liga os parâmetros ao MIDI/D6, e roda a cadeia na thread de áudio nos cores reservados (`rt`)
com entrada e saída da Quantum (R2.3). Troca de música = trocar de board sem estalo (fade curto). Os nós
internos (mixer, mute) são nativos do `rig`.

### 7.6 Subfases

| Subfase | Entrega | Onde |
|---|---|---|
| **P4a** | Contrato: perfil LeanOS (lista de nós e limites), formato do pacote e do manifesto, descritor serializável dos plugins (para o PluginBoard conhecer o catálogo sem carregar o `.plg`) | `docs/` do LeanOS |
| **P4b** | Formato **LOPS** no `plugin-api` do PluginBoard: hospeda plugins LOPS compilados para x86_64 (NAM, IR, ...), com parâmetros, assets e presets; conversores `.nam`→`.nbn` e `.wav`→`.nbi` em Rust (hoje são scripts Python) | PluginBoard |
| **P4c** | Modo LeanOS: chave, filtros de UI, verificador e estimativa de custo | PluginBoard |
| **P4d** | **Gerar pacote LeanOS**: exporta a pasta da seção 7.4 (reaproveita o `leanos-store`) | PluginBoard + `store/` |
| **P4e** | O `rig`: carrega o pacote, monta e toca as cadeias, controles MIDI/D6, troca de música | LeanOS (depende do R2.3) |

P4a e P4b andam já. P4e depende do áudio USB com latência baixa (R2.3) e do `rig` reutilizar a reserva de
cores medida no R2.7.

### 7.7 Decisões em aberto

1. **Ouvir no Windows:** ligar os crates dos plugins LOPS dentro do PluginBoard (recomendado: mesma DSP nos
   dois lados) ou só validar e exportar sem ouvir.
2. **Conversores de assets em Rust** (substituem `nam2nbn.py` e `ir2nbi.py`, num crate reutilizável pelo
   PluginBoard e pelo `store`): confirmar.
3. **Formato do pacote:** pasta de arquivos com manifesto (recomendado: simples de arrastar e de conferir) ou
   um arquivo único `LPKG` (atômico, mas exige a ferramenta para abrir).
4. **Nós internos** do PluginBoard que você usa de verdade (Delay, Octave, Gm/SoundFont, Mixer, Mute...): só
   os usados viram plugins LOPS agora; o resto fica fora do modo LeanOS por enquanto.
5. **Onde ficam os `.plg`:** em `/plugins` na FAT (instalados com o SO, como hoje) ou dentro do pacote em
   `/dados` (a versão certa viaja com a música). Recomendo dentro do pacote, com `/plugins` só para os de teste.

## 8. Instrumentos MIDI, SoundFont e backing de áudio (plano, 2026-12-01)

O usuário usa os três: **SoundFont GM**, **VST comercial** e **backing de áudio**. O que cada um vira no LeanOS:

| Origem | Dá para trazer? | Como | Onde fica |
|---|---|---|---|
| **Backing de áudio** | **Sim, é o mais simples e o de maior valor** | Arquivos **WAV PCM 48 kHz** (16 ou 24 bits, estéreo ou mono). Tocados pelo `rig` junto com a guitarra, ligados por D6/MIDI | `/dados/<pacote>/backing/*.wav` |
| **SoundFont GM (.sf2)** | **Sim**, com trabalho (precisa de MIDI nos plugins) | Plugin LOPS "sintetizador SF2" (instrumento com entrada MIDI), em Rust, polifônico, com envelopes e filtro básico | `/dados/<pacote>/soundfonts/*.sf2` |
| **VST comercial** | **O binário não roda** (é código x86 de Windows, com interface gráfica) | Três saídas: **renderizar** a parte para WAV (vira backing); **amostrar** o instrumento nota a nota e montar um SoundFont/sampler (só para uso pessoal, conforme a licença); ou trocar por **NAM + IR** (guitarra/amp) | WAV em `backing/`, amostras em `soundfonts/` |

### 8.1 Backing de áudio (primeiro)

- **Formato:** WAV PCM 16 ou 24 bits a 48 kHz. O PluginBoard converte (e reamostra se vier 44,1 kHz) ao gerar o pacote.
- **Como toca:** a música inteira é **pré-carregada na RAM** durante a música anterior (3 min estéreo 24 bits ≈ 52 MB; 16 bits ≈ 35 MB; o Pi 500 tem 8 GB), então a velocidade do cartão só afeta o tempo de carga, não a execução.
- **Velocidade do `/dados`:** ~5 MiB/s hoje, ~10 MiB/s esperado: uma música de 52 MB carrega em ~5 a 10 s. Para tocar direto do cartão (streaming, sem pré-carga): estéreo 48 kHz 24 bits = 288 KB/s por trilha (cerca de **17 trilhas** a 5 MiB/s, 35 a 10 MiB/s); 16 bits = 192 KB/s (26 e 52 trilhas). Na prática, até **8 trilhas estéreo em streaming** com folga, ou qualquer número se pré-carregar.
- **No pacote:** instrução nova `backing <arquivo.wav> [level=<dB>] [start=<midi>]`, com início/parada por MIDI ou D6. Exige no `rig` uma **saída estéreo** (hoje o mesmo sinal mono vai aos dois lados) e uma mistura (guitarra centralizada + backing).
- Decodificadores: só WAV no começo; FLAC depois (sem perda e menor); MP3/OGG só se for preciso.

### 8.2 SoundFont GM

- **ABI nova (LOPS v2):** entrada de eventos MIDI com posição na amostra (`LopsMidiEvent { offset, status, d1, d2 }`), sinalizador "instrumento" (sem entrada de áudio) e saída estéreo.
- **Sintetizador SF2:** ler o RIFF `.sf2` (presets, instrumentos, amostras), reproduzir com interpolação, envelope ADSR, filtro passa-baixas, loops, 32 a 64 vozes. O **SF3** (amostras comprimidas) fica para depois.
- **Memória e carga:** um GM pequeno (6 a 30 MB) carrega em segundos; um grande (200 MB ou mais) leva dezenas de segundos a 5 MiB/s: carregar na pré-carga do pacote, nunca durante a música.
- **Roteamento:** `instrument com.leanos.sf2 sf=soundfonts/x.sf2 bank=0 program=0 channel=1 level=-6` no board; as notas vêm do KeyStep ou de um arquivo MIDI (SMF), e a mistura é a mesma do backing.
- **Custo de CPU:** bem menor que o NAM (reprodução de amostras); a medir.

### 8.3 VST comercial

Nada do binário vem. O PluginBoard (Windows) passa a oferecer, só para o que o usuário possui:
1. **Renderizar para WAV:** tocar uma sequência MIDI pelo VST e gravar (bounce) para usar como backing.
2. **Amostrar o instrumento:** tocar cada nota (e camadas de intensidade) pelo VST, gravar e montar um `.sf2`/sampler para o synth do item 8.2.
Instrumentos com sons muito dinâmicos (sintetizadores com modulação ao vivo) ficam como backing renderizado.

### 8.4 Ordem de implementação

1. **Backing de áudio** (menor esforço, maior valor, sem mudar a ABI): saída estéreo no `rig`, pré-carga, instrução `backing`, conversão no PluginBoard.
2. **Instrumento SoundFont** (ABI v2 com MIDI, sintetizador SF2, instrução `instrument`).
3. **Ferramentas de renderização/amostragem do VST** no PluginBoard (lado do Windows).

### 8.5 O que preciso do usuário

- **Backing:** quantas trilhas (stems) por música, duração típica, estéreo ou mono, e um ou dois arquivos de exemplo; como quer disparar (tecla do D6 ou MIDI) e se precisa de click/tempo.
- **SoundFont:** o(s) arquivo(s) `.sf2` e o tamanho, quais programas GM usa, quantas notas simultâneas, se o MIDI vem ao vivo (KeyStep) ou de arquivos `.mid`.
- **VST:** o nome de cada VST comercial e o que ele toca (pad, piano, cordas...), para decidir entre renderizar e amostrar.
- **Saída:** se quer saída **estéreo** (instrumentos e backing) em vez do mono duplicado de hoje.
