# LOSP: LeanOS Sound Plugins

Status: **plano e arquitetura** (atualizado em 2026-11-30 com as decisões do usuário). Nenhum código de
plugin no repositório ainda; o rascunho de um trait estático ficou fora do repositório e é só referência.

## 1. Objetivo e decisões

Ter no rig de guitarra do LeanOS uma cadeia de **plugins de som** (amps, caixas, efeitos) escolhida por
preset, onde o próprio NAM e a convolução de IR também são plugins. O formato se chama **LOSP**.

Decisões do usuário (2026-11-30):

1. **Crate separado** para o formato (`losp`), não módulos soltos dentro do `nam`.
2. **Mono** na v1 (estéreo e grafo ficam para depois).
3. **Os plugins não fazem parte do LeanOS.** Eles são artefatos à parte (binários próprios, de fontes
   próprias), então **qualquer licença** serve (MIT, GPL...): o código do sistema e o de cada plugin nunca
   são ligados num mesmo binário. O LeanOS só define o formato LOSP, carrega e roda os plugins.
4. **Primeiro migrar o NAM e a IR para o LOSP**, antes de portar qualquer efeito.

Não é objetivo: carregar binários VST3/CLAP/LV2 de terceiros (exigiria um Linux por baixo: glibc, C++,
X11); interface gráfica por plugin (a interface é do sistema: D6, tela, MIDI); sidechain e instrumentos
na v1.

## 2. Arquitetura

```
                       /PLUGINS/NAM.PLG   /PLUGINS/IR.PLG    /PLUGINS/<outros>.PLG   (no cartão, fora da imagem do SO)
                              │                 │                     │
  Pi: kernel ── loader de módulos ──▶  processo de áudio ("rig": o host)  ──▶  entrada USB / saída USB
                                         │
   entrada ─ ganho ─ gate ─ [plugin] ─ [plugin NAM] ─ [plugin IR: caixa] ─ EQ ─ [plugin] ─ [IR: sala, em paralelo] ─ volume ─ saída
```

### 2.1 Quem é quem

- **Formato LOSP** (`losp`, crate `no_std` no repositório do SO): a especificação, os tipos da ABI e um SDK
  fino para autores de plugin. É a única coisa que o SO e os plugins compartilham.
- **Host** (o processo de áudio, hoje o `nambench`/futuro app de rig): lê o preset, carrega os módulos,
  cria as instâncias, liga os parâmetros ao MIDI/D6 e chama `process` a cada bloco.
- **Plugin**: um módulo ELF em `/PLUGINS/<NOME>.PLG` (nomes 8.3 enquanto o FAT do LeanOS só tratar 8.3).
  Fica fora da imagem do SO e do `MANIFEST` do kernel; só vai ao cartão o que o preset usa.
- **Gate, EQ e ganho** continuam como estágios internos do host por enquanto (são pequenos e fixos); podem
  virar plugins depois sem mudar a ABI.

### 2.2 A ABI (C, estável, versionada)

Um plugin exporta uma única função de entrada que devolve a tabela de funções (o mesmo padrão das
bibliotecas `/LIB`, `extern "C"`). Esboço do conteúdo:

| Item | Função |
|---|---|
| `abi_version` | Versão do LOSP; o host recusa versão que não conhece |
| `descriptor()` | id (`com.autor.nome`), nome, versão, autor, **licença**, parâmetros (nome, unidade, mín., máx., padrão, passo/enum), **assets** que aceita (ex.: `model` `.nbn`, `ir` `.nbi`), tamanho de bloco exigido (0 = qualquer até 256) e latência em amostras |
| `create(host_api, fs, max_block)` / `destroy` | Cria e destrói uma **instância** (várias por módulo: 8 NAM = 8 instâncias do mesmo código) |
| `set_param(i, v)` / `get_param(i)` | `v` em unidades reais, já limitado a `mín..=máx` pelo host |
| `load_asset(i, bytes)` | Entrega os dados (modelo NAM, IR) já lidos pelo host; devolve erro se inválidos |
| `reset(inst)` | Zera o estado (caudas), mantém parâmetros |
| `process(inst, in, out, n)` | Mono, `n` amostras; `in` e `out` podem ser o mesmo buffer |
| `memory_bytes(inst)` | Memória usada (o host soma e mostra) |

**API do host** (`host_api`, ponteiro de funções que o plugin recebe): `alloc`/`free` (o plugin é
`no_std` e usa o alocador do host por baixo do `alloc`), `log`, `uptime_us`. Nada de syscalls diretas: se
o plugin não precisa do SO, ele não pode quebrá-lo.

**Regras de tempo real:** `process` nunca aloca nem bloqueia e não faz E/S; mudança de parâmetro não pode
gerar clique; ponto flutuante e NEON liberados (o processo de áudio é hardfloat; o kernel não usa FP).

**SDK em Rust:** `losp` oferece um trait seguro e uma macro que gera a tabela C, de modo que o autor de
plugin escreve `impl Plugin for MeuEfeito` e `export_plugin!(MeuEfeito)`. Plugins em C/C++ usam o cabeçalho
da ABI.

### 2.3 Carregamento de módulos (trabalho no kernel)

Hoje o LeanOS já carrega **bibliotecas compartilhadas** de `/LIB` (`src/shlib.rs`): ELF ligado num endereço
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
| **NAM** (`com.leanos.nam`) | `size` 0..1 (Lite a Full) | `model` (`.nbn`) | O núcleo NEON atual vira o módulo, sem mudar o algoritmo. Bloco fixo de 64 |
| **IR** (`com.leanos.ir`) | `mix` 0..100 %, `level` dB, `mode` (0 = substitui: caixa; 1 = soma: sala em paralelo), `normalize` | `ir` (`.nbi`) | Contém o convolver uniforme e o não uniforme (escolhe pelo tamanho); a normalização L2 da sala passa a ser do plugin. Bloco fixo de 64 |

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

1. Reescrever o DSP em Rust (ou compilar em C/C++ freestanding) implementando o LOSP.
2. **Teste de referência numérica no PC:** compilar o código original no PC, gerar saída para entradas
   fixas e comparar com o porte dentro de uma tolerância (o mesmo método do NAM contra o numpy).
3. Testes de contrato comuns: silêncio gera silêncio, sem NaN em entradas extremas, parâmetros nos limites,
   mudança de parâmetro sem salto, `reset` repetível.
4. Medir no Pi e registrar o custo.

Origens: **Airwindows** e **MDA** (reescrita, um por um); **Faust → Rust** (`faust -lang rust`) com um
wrapper pequeno, que abre os amps do **Guitarix**; **x42** e **LSP** caso a caso. Cada plugin é um módulo
`.PLG` que carrega a licença no descritor.

## 4. Plano em fases

| Fase | Entrega | Depende de |
|---|---|---|
| **P0** | Este plano e as decisões (feito) | |
| **P1** ✅ | Especificação LOSP (`docs/LOSP.md`, ABI v1), cabeçalho C (`losp/include/losp.h`) e crate `losp` (tipos, trait `Plugin`, macro `export_plugin!`, alocador do host, wrapper `losp::host`); 10 testes no PC com plugins de teste (ganho, bloco fixo com asset) | P0 |
| **P2** | Loader de módulos no kernel (opção B: PIE + relocações, janela de plugins); host de teste no QEMU carregando o plugin "passa-tudo" de `/PLUGINS` | P1 |
| **P3** | **NAM e IR migrados para plugins** (seção 2.4): módulos `NAM.PLG` e `IR.PLG`, a `Chain` passa a hospedá-los; testes de bit-exatidão no PC e `nambench` no Pi com os critérios de aceitação | P2 |
| **P4** | Preset, mapa de controle MIDI/D6 e o app de rig (escolhe e ordena plugins) | P3, R2.4 |
| **P5** | Portes de efeitos (lote 1: Airwindows; depois Faust/Guitarix), cada um com teste de referência e custo medido | P3 |
| **P6** | Estéreo e grafo configurável; gate/EQ como plugins | P4 |

O uso ao vivo depende do R2.3 (entrada e saída de áudio com latência baixa); P1 e P2 andam em paralelo.

## 5. Riscos

- **Desempenho do módulo carregado:** código PIE e chamada indireta podem custar um pouco; a meta de 2% é
  medida na P3 e é o critério de parada.
- **Loader com relocações:** é código novo no kernel; por isso a P2 só tem um plugin trivial e testes no
  QEMU antes de mexer no NAM.
- **Nomes 8.3:** `NAM.PLG` cabe, mas ids longos não; o id real vem do descritor, o nome do arquivo é só o
  endereço. Conferir se o kernel lê nomes longos (VFAT) antes de depender deles.
- **Sem isolamento:** plugin defeituoso derruba o processo de áudio (não o kernel). Aceitável na v1.
- **Escopo:** portar sob demanda, só o que o usuário usa no rig.

## 6. Pontos confirmados (2026-11-30)

Todos confirmados pelo usuário, nas versões recomendadas:

1. **Nome:** LOSP (LeanOS Sound Plugins), como no item 3; "LOPS" no item 4 foi tratado como o mesmo
   formato.
2. **Módulo independente de posição (opção B)** em vez de faixas fixas por plugin (opção A). Recomendo B.
3. **Onde ficam as fontes dos plugins:** numa pasta `plugins/` do mesmo repositório (fora do build do
   kernel e fora da imagem) ou já num repositório separado. Recomendo a pasta agora e separar depois.
4. **Extensão do arquivo:** `.PLG` em `/PLUGINS` (cabe em 8.3).
