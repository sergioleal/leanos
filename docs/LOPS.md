# LOPS: especificação do formato (ABI versão 1)

Este documento é o contrato entre o LeanOS (o *host*) e os plugins. A visão geral, as decisões e as fases
estão em `docs/PLUGINS.md`. Os tipos ficam em `lops/src/lib.rs` (Rust) e `lops/include/lops.h` (C); os dois
devem coincidir, e um teste (`lops/tests/abi.rs`) confere tamanhos e deslocamentos.

## 1. O módulo

- Um plugin é um **módulo ELF aarch64** (hardfloat; NEON e ponto flutuante liberados) guardado em
  `/plugins/<nome>.plg` (nome em minúsculas). O ponto de entrada do ELF (`e_entry`, símbolo `lops_entry`) é uma
  função `const LopsPlugin *lops_entry(void)` que devolve a tabela de funções do plugin. Isso segue o
  padrão das bibliotecas `/lib` do LeanOS.
- O módulo não depende de libc, nem de syscalls: tudo que precisa do mundo vem de `LopsHost`.
- Um módulo exporta **um** plugin. Várias **instâncias** do mesmo módulo convivem (8 NAM = 8 instâncias).
- O endereço de carga é decidido pelo host (módulo independente de posição, ver `docs/PLUGINS.md` §2.3).

### 1.1 Carregamento (o que o kernel faz)

- Syscall `plugin(path, len, base)` (45; `ulib::plugin_load`): lê `/plugins/<nome>.plg`, mapeia os segmentos
  `PT_LOAD` com **páginas próprias do processo** a partir de `base`, aplica as relocações e devolve o
  endereço do ponto de entrada (`base + e_entry`). Só aceita caminhos em `/plugins/`.
- Janela de módulos: `0x4030000000` até 1 MiB antes do fim do espaço de usuário. `ulib::plugin_load`
  entrega fatias de 8 MiB, uma por módulo carregado no processo. A faixa pedida tem que estar livre.
- O ELF precisa ser `ET_DYN` (PIE) para AArch64. A única relocação aceita é `R_AARCH64_RELATIVE`
  (tabela `DT_RELA`); qualquer outra recusa o módulo. O kernel escreve as relocações direto nas páginas
  físicas, então o linker pode deixar relocações em segmentos somente leitura (`-z notext`).
- Compilação (veja `plugins/.cargo/config.toml` e `scripts/build-plugins.ps1`): alvo `aarch64-unknown-none`
  (hardfloat), `-C relocation-model=pic`, `-pie`, `--entry=lops_entry`, segmentos alinhados a 4 KiB
  (`-z max-page-size=4096 -z separate-code`). O crate do plugin define `#[global_allocator] lops::HostAlloc`
  e um `#[panic_handler]` que gera uma exceção (derruba o processo de áudio, nunca o kernel).

## 2. A tabela de funções (`LopsPlugin`, 80 bytes)

| Campo | Tipo | Significado |
|---|---|---|
| `abi` | `u32` | Deve ser `1`. O host recusa outra versão |
| `desc` | `*LopsDesc` | Descritor estático (seção 3) |
| `create(host, sample_rate, max_block)` | `void*` | Cria uma instância; `NULL` = falhou. `max_block` é o maior bloco que o host passará a `process` (se o plugin exige bloco fixo, é esse bloco). Pode alocar |
| `destroy(inst)` | | Libera a instância |
| `set_param(inst, i, v)` | | `v` em unidades reais, **já dentro de `min..max`** |
| `get_param(inst, i)` | `float` | Valor atual |
| `load_asset(inst, i, data, len)` | `i32` | Recebe o conteúdo do asset `i` (o host já leu o arquivo). 0 = ok; senão um código da seção 5. O plugin copia o que precisa: `data` só vale durante a chamada |
| `reset(inst)` | | Zera estado interno (caudas, filtros) e **mantém** parâmetros e assets |
| `process(inst, in, out, n)` | | Mono, `n` amostras `float` (1 a 256). **`in` e `out` nunca se sobrepõem** |
| `memory(inst)` | `size_t` | Memória usada pela instância, em bytes |

## 3. O descritor (`LopsDesc`, 88 bytes)

| Campo | Significado |
|---|---|
| `abi`, `version` | ABI (`1`) e versão do plugin (inteiro crescente) |
| `id` | `com.autor.nome`: único e estável (os presets guardam este texto) |
| `name`, `vendor`, `license` | Para a interface; a **licença** é obrigatória (ex.: `MIT`, `GPL-3.0`) |
| `params[n_params]` | Parâmetros (seção 4), até 256 |
| `assets[n_assets]` | Arquivos de dados que o plugin recebe (`name`, `ext` sem ponto), até 256 |
| `block` | Bloco exigido em amostras (0 = qualquer até 256) |
| `flags` | Bit 0 `BLOCK_IS_ARG`: o bloco é o `max_block` entregue a `create`; o plugin aceita só os tamanhos que declara em `supports_block` (senão `create` devolve `NULL`) e `process` é **sempre** chamado com `n == max_block`. NAM e IR (v2) usam isto e aceitam 16, 32, 64 e 128 |
| `latency` | Atraso introduzido, em amostras (0 se nenhum) |

Todas as strings são UTF-8 terminadas em NUL e estáticas (vivem tanto quanto o módulo). O host **valida**
o descritor ao carregar: ABI, ponteiros nulos, UTF-8, `min ≤ default ≤ max`, valores finitos, `block ≤ 256`,
id não vazio.

### Parâmetros (`LopsParam`, 32 bytes)

`name`, `unit` (texto), `min`, `max`, `default` (`float`), `flags` (bit 0 = `STEPPED`: só valores inteiros,
para liga/desliga e escolha em lista). O host aplica `clamp` a `min..max` e converte NaN em `default`
antes de chamar `set_param`. Depois de `create`, o host chama `set_param` com o padrão de cada parâmetro.

## 4. A API do host (`LopsHost`, 40 bytes)

| Campo | Significado |
|---|---|
| `abi` | Versão da ABI do host |
| `alloc(size, align)` / `free(ptr, size, align)` | Memória do plugin. Plugins `no_std` em Rust usam o alocador global `lops::HostAlloc` (feature `global-alloc`), que repassa a estas duas funções |
| `log(msg, len)` | Texto para o log do host |
| `uptime_us()` | Relógio monotônico, microssegundos |

O ponteiro do host vale enquanto existir alguma instância (o plugin pode guardá-lo).

## 4.1 Regras de tempo real e de uso

- `process` **não aloca, não bloqueia e não faz E/S**; só usa memória obtida em `create`/`load_asset`.
- Mudança de parâmetro não pode gerar clique: suavize por dentro.
- O host chama tudo de uma única thread de áudio, na ordem `create` → (`set_param`/`load_asset`)* →
  (`process`/`reset`)* → `destroy`. Instâncias diferentes podem rodar em threads diferentes.
- Erro em `create` ou `load_asset` não derruba o host: ele descarta a instância e segue.
- O plugin roda no mesmo espaço de endereçamento do host (sem isolamento); um plugin defeituoso pode
  derrubar o processo de áudio, não o kernel.

## 5. Códigos de erro de `load_asset`

| Código | Nome | Quando |
|---|---|---|
| 0 | ok | |
| 1 | `UNSUPPORTED` | O plugin não recebe esse asset |
| 2 | `BAD_DATA` | Os dados não são válidos (formato, limites) |
| 3 | `NO_MEMORY` | Faltou memória |
| 4 | `BAD_INDEX` | Índice de asset inexistente |

## 6. Versionamento

`abi` só muda quando um campo existente muda de lugar ou de significado. Acrescentar campos ao fim das
estruturas ou novos bits de `flags` não muda a versão: o host lê só o que a versão 1 define. O host recusa
módulo com `abi` diferente de 1 e avisa no log; não tenta adivinhar.

## 7. Escrever um plugin

**Em Rust** (crate `lops`): implementar o trait `lops::Plugin` e chamar `lops::export_plugin!`. O SDK
gera a tabela e o ponto de entrada. O crate do plugin define o alocador global (feature `global-alloc`) e o
`panic_handler`.

**Em C/C++:** incluir `lops/include/lops.h`, preencher as estruturas e implementar `lops_entry`.

**Host em Rust:** `lops::host::Module::from_table` valida e decodifica o descritor;
`Module::instance` cria uma instância (`Instance`) com os parâmetros no padrão;
`Instance::{set_param, param, load_asset, reset, process, memory}` é a superfície usada pelo processo de áudio
(os índices, o tamanho de bloco e o intervalo dos parâmetros são verificados no lado do host).

## 8. Testes

`lops/tests/abi.rs` (11 testes, rodam no PC): descritor decodificado, processamento pela tabela C,
`clamp`/NaN, instâncias independentes, bloco fixo, assets e erros, `reset`, destruição única, módulos
inválidos (ABI diferente, descritor incoerente) e o layout binário da ABI.

```powershell
cd lops
cargo test --release --target x86_64-pc-windows-msvc
```

## ABI v2 (2026-12-06): latência dinâmica e lista de blocos

A v2 só **acrescenta campos ao fim** das estruturas; a v1 continua carregando (o host lê só o prefixo da v1 quando `abi == 1` e recusa `abi` fora de 1..=2):

| Onde | Campo novo (v2) | Efeito |
|---|---|---|
| `PluginTable` (80 → 88 bytes) | `get_latency(inst) -> u32` (pode ser nulo) | latência **atual da instância**, em amostras da taxa do plugin (depende de bloco, parâmetros, assets); nulo = vale `PluginDesc::latency` |
| `PluginDesc` (88 → 96 bytes) | `n_blocks`, `blocks` | lista de tamanhos de bloco aceitos na criação; o host recusa os outros com `BadBlock` antes de chamar `create`; `n_blocks = 0` = não declara (regra da v1) |

No host: `Module::abi`, `Descriptor::blocks`, `Instance::latency()` (v2: `get_latency`; v1: campo do descritor). No plugin Rust: `Plugin::latency(&self)` (padrão = latência do descritor),
`PluginDesc::with_blocks(&[..])` e o `lops::AdaptadorBloco<B>` (buffer interno para plugins de bloco fixo: junta `B` amostras e devolve a saída atrasada de `B`, que é a latência declarada).
O `rig` soma a latência declarada de cada plugin do board (`rigpkg::chain_latency`) e a imprime na linha `INFO latencia <board>: declarada N amostras ...` do `rig sim`. Exemplos: `plugins/resamp` (latência por `ratio`/`quality`/`bypass`) e `plugins/irbuf` (IR com buffer interno: 16 amostras nos blocos 6/12/24, 0 nos múltiplos de 16).
