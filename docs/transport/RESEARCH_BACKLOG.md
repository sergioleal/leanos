# Transport: backlog de pesquisa (só proposta; nada executado, nada aprovado)

**Regra desta etapa:** todo item abaixo é **proposta**. Intervenção (código, experimento, pacote, leitura nova do xHC) depende de **aprovação explícita do
usuário, pedida pela sessão gestora**. Nenhum item pede nada ao Player agora: a bateria de linha de base (lb1/lb2/lb3) segue sem interrupção. O plano
atual (`docs/PLANO_ATUAL.md`) e os critérios operacionais ficam como estão; o escalonador não muda; sem modelos NAM/IR em repo.
Escopo (CLAUDE.md): só o caminho IO → cadeia LOPS → IO. Itens que não servem a esse caminho não entram.
Hipóteses nos formatos: sustenta / refutaria / teste. Dono sugerido: **Core** = kernel/drivers; **Player** = executa o autorizado; **Lab** = analisa; **Transport** = desenho.

## 1. Ordem proposta (menor custo e maior informação primeiro)

| Prio | Item | Tipo | Dono | Custo | O que decide |
|---|---|---|---|---|---|
| P0 | **R0** reanálise dos traços existentes | análise de dados já colhidos | Lab | horas, 0 código | se a fase IN/OUT dos eventos explica os patamares (H1/H2) |
| P0 | **R8a** leitura primária do xHCI e do USB 2.0 (seções da §3 do `XHCI_CONTROL_MAP.md`) | leitura | Transport | horas, 0 código | semântica de Frame ID em HS; IST; ordem de serviço |
| P0 | **R4** log único no init: HCSPARAMS1/2/3, HCCPARAMS1/2, IST bruto, PAGESIZE, extended caps | código de **leitura** (≈ 10 linhas) | Core | trivial; sem efeito no fluxo | existência de CFC, IST real, extensões do fabricante |
| P1 | **R1** fase absoluta dos eventos IN/OUT/feedback no mf (rastreio do MFINDEX no laço da `audio_thread`) | instrumento (só medida) | Core + Player | pequeno | ordem física inferida (Ho1/Ho2/Ho3) e a fase da partida |
| P1 | **R2** varredura da fase de escrita do OUT (último instante seguro) | experimento pequeno | Core + Player | minutos por ponto | janela de DSP real (H8), margem da guarda 0 (H6) |
| P2 | **R3** ordem IN/OUT e fase de partida controladas (campainhas em fase; Frame ID; Average TRB) | experimento por variante | Core + Player | médio | H2/H3, H7; o patamar (≤ 250–500 µs) |
| P3 | **R5** profundidade mínima de descritores no tardio | experimento | Player | pequeno | só se R2/R3 pedirem |
| P3 | **R6** reordenar `on_cap` e fila PCM sem trava | código de produção | Core | pequeno, benefício ≤ ~7 µs | só se R2 mostrar que µs importam |
| — | **R9** analisador USB / medida elétrica | — | — | — | **não perseguir** (o usuário não mede eletrônica): substituído por R1+R2 |

## 2. Funil de cada item (as 8 perguntas)

Perguntas: (1) benefício real para IO → cadeia → IO? (2) quantos µs se podem economizar? (3) amplia a janela de DSP? (4) é controlável pelo nosso driver?
(5) pode mudar uma decisão arquitetural? (6) existe solução mais simples? (7) custo computacional/arquitetural? (8) critério de encerramento?

### R0: reanálise dos traços existentes (`out/testes/…/traco_*.txt`, #0181 a #0192, 22 319 arquivos)
- Pergunta: a relação de fase IN→OUT (T10−T1 em µs e em mf, T8−T1, `s−done`) muda entre aberturas de patamares diferentes? **Primeira passada feita nesta sessão (21 passos de #0192): não muda** (+2,4 µs; +4,3 µs; 127 µs).
- (1) sim, barato: **elimina ou sustenta H1/H2/H-fase-1** sem rodar nada. (2) 0 µs diretos; decide se vale gastar em R3. (3) não. (4) n/a. (5) pode dispensar R3. (6) é a mais simples. (7) horas do Lab. 
- Sustenta H-fase-1: relação de fase idêntica em todas as aberturas/rodadas, inclusive nas de patamar baixo e alto, nas 3 taxas.
- Refutaria: uma abertura com T10−T1 fora de 127 ± 3 µs *e* patamar diferente.
- (8) encerra com a tabela "abertura × patamar × (T10−T1, T8−T1, `s−done`, `mf_T10−mf_T1`)" para #0181–#0192 e a conclusão: a fase de eventos explica ou não explica os patamares.
- Indicadores: razão de abertura com relação ≠ padrão; correlação (Spearman) patamar × fase.

### R4: dump de capacidades no init (leitura)
- (1) sim: informa se o xHC do RP1 tem CFC e qual o IST real (hoje só há "IST 1 mf" de um log). (2) 0. (3) não diretamente. (4) leitura. (5) pode decidir M2/M4. (6) é a mais simples. (7) ≈ 10 linhas, 1 linha de log, ~µs no boot. (8) uma linha de log por controlador no `usb::log`; encerra quando a gestora arquivar os valores.
- Condição: mudança em código do Core (`xhci.rs`); pedir autorização.

### R1: fase absoluta dos eventos dentro do mf
- Pergunta: a que µs depois do início do mf (`MFINDEX` muda) chegam o evento IN, o evento OUT e o de feedback, e o evento do primeiro pacote depois da partida?
- Método (só medida): o laço da `audio_thread` já é ocupado; ler `MFINDEX` a cada volta e guardar o `cntpct` da última mudança (a leitura do registrador é MMIO por PCIe, ~µs, por isso a resolução é ≈ 1–2 µs, **a medir**). Fase do evento = `cntpct` do tratamento − `cntpct` da última mudança.
- Por abertura: registrar também a fase da 1ª campainha de cada fluxo e do 1º evento (hoje só o mf inteiro). Usar o mesmo desenho do `P3` (30 aberturas por taxa).
- (1) sim: separa Ho1/Ho2/Ho3 e testa Hp3 (a partida decide a ordem). (2) 0 µs diretos. (3) indireto. (4) é medida. (5) pode apontar para M2/M3. (6) não há outra forma sem analisador. (7) pequeno; **não** é infraestrutura genérica: 2 contadores no laço e 1 campo no traço. (8) encerra com a distribuição da fase (µs) de IN, OUT, feedback por taxa e por abertura, e a correlação com o patamar.
- Sustenta Ho1: fase de T10 ≤ fase de T1 + ε e prazo de escrita do OUT independente da taxa; fase do IN crescendo com o tamanho do IN (≈ +7 µs de 48 → 192 kHz) se o evento sai ao fim da transação.
- Refutaria Ho2: fase do evento que varie com o tamanho do pacote.
- Indicadores: fase (µs) p1/p50/p99 por evento; dispersão; N por ponto ≥ 10⁴; correlação com patamar.

### R2: varredura da fase de escrita do OUT (último instante seguro) — **experimento mínimo recomendado**
- Pergunta: até que instante dentro do mf o dado escrito ainda sai no pacote seguinte? Ou seja, qual é o **prazo absoluto φ\*** de busca dos dados do OUT (µs depois do início do mf)?
- Método: o soak alinhado (kernel, thread de áudio) escreve o clique logo depois da mudança do `MFINDEX`; acrescentar **um parâmetro de atraso φ** (espera ocupada de φ µs depois da mudança) com φ ∈ {0, 20, 40, 60, 80, 100, 110, 118, 122, 124} µs, a 48 / 96 / 192 kHz, guarda 0, cadeia vazia, 3 aberturas, N ≥ 200 cliques por ponto (≈ 40 s por ponto a ~5 cliques/s).
- Leitura: o round trip p50 por φ é **quantizado em 125 µs**; o degrau (+125 µs) marca φ\*. A distância entre φ\* e a fase do IN (R1) separa Ho1 e Ho3 e dá a janela de DSP real e quanto ela pode **aumentar** (H8).
- (1) sim: é a medida que falta para o "último instante seguro". (2) 0 µs por si; **define** o que H7/H8 podem render: Δ = φ\* − 123 µs (hoje a janela é 123 µs). (3) **sim: diretamente**. (4) é só leitura e tempo; o parâmetro vive no motor de medida. (5) pode mudar a arquitetura da fila PCM (por ex. publicar o bloco **depois** de φ\* sem custo). (6) não há. (7) pequeno: ≈ 10 linhas no motor de medida (Core/Player); minutos de execução por ponto. (8) encerra com φ\* (µs) por taxa, abertura e boot, com dispersão ≤ 5 µs ou declarado instável.
- Sustenta H8: φ\* > 123 µs (em relação ao IN) em ≥ 1 taxa; φ\* estável entre aberturas e boots.
- Refutaria H8: φ\* ≈ fase de T1 − 2 µs, igual à janela atual (o prazo do OUT já é o limite físico).
- Indicadores (os da missão): round trip p50/p99/p99,9/máx por φ, mf consumidos (T10−T1), janela de DSP (µs), margem antes do OUT (µs), tardios (`late_done`, `jumps`), perdas, underruns, estabilidade entre boots, complexidade (linhas).
- Mede só por software; não exige analisador.

### R3: ordem IN/OUT e fase de partida controladas (H2, H3, H7)
- Pergunta: algo que o driver faz muda a ordem física dentro do mf ou a fase de partida? Variantes isoladas, **uma por vez**:
  - R3a: **fase da campainha** controlada (esperar o `MFINDEX` e tocar OUT e IN em fases definidas, p. ex. OUT em φ=0 e IN em φ=60 µs; e o inverso) e **offset em mf** entre as campainhas (0, 1, 2, 3 mf);
  - R3b: *Average TRB Length* / *Max ESIT Payload* com o **tamanho real** do pacote (hoje = mps);
  - R3c: **SIA=0 com Frame ID** no OUT e/ou no IN (só depois de R8a esclarecer o Frame ID em HS);
  - R3d: ordem de **início** (IN antes do OUT, OUT antes do IN) com atrasos de mf distintos.
- Indicadores: `T10−T1` (µs e mf), T8−T1, fase R1, round trip e **distribuição de patamar** em ≥ 30 aberturas por variante (como o P3).
- (1) **sim, o de maior retorno potencial**: o espalhamento entre aberturas é 375–500 µs; se a partida controlada o reduzir, a economia é de 125–375 µs (mediana → menor patamar). (2) 0 a 125 µs (ordem) e 0 a 375 µs (patamar); a parte "ordem" só se Ho1 for refutada. (3) indireto. (4) sim, tudo é código do driver. (5) **pode mudar** o modelo de partida e o uso de SIA/Frame ID. (6) se R0/R1 mostrarem que a fase de eventos é rígida e idêntica entre patamares, **R3 perde prioridade** e o patamar passa a ser tratado como propriedade do aparelho. (7) médio: um parâmetro de partida por variante; reaberturas rápidas (≈ 5 s). (8) encerra quando cada variante tiver distribuição de patamar e `T10−T1`; sem efeito em nenhuma = alavanca descartada com o limite declarado.
- Sustenta H3: a fase/ordem dos eventos muda com a variante.
- Refutaria H2/H3: T10−T1 = 127 ± 3 µs e o patamar idêntico em todas as variantes.
- Cuidado: B e C (anel de eventos e endpoints) **já foram negativos** para o patamar (`AUDIO.md` §26.5); R3 testa alavancas **diferentes** (fase sub-mf, offset em mf, Frame ID, tamanho médio).

### R5: profundidade mínima de descritores no modo tardio (H5)
- Variar a profundidade-alvo (`LATE_DEPTH_RT`: 32 → 24 → 16 → 8 → 4 → 2) e medir underrun (cc 14), missed (cc 23), `late_done`, round trip.
- (1) **baixo**: no tardio, profundidade não muda a latência (os dados entram tarde). (2) 0. (3) não. (4) sim, parâmetro já existente (`LATE_DEPTH_RT`). (5) só se a profundidade mínima for pequena (simplifica a fila). (6) manter 32. (7) pequeno. (8) a profundidade mínima sem perda por taxa. **Só se R2/R3 pedirem.**

### R6: reordenar `on_cap` e tornar a fila PCM sem trava
- (1) pequeno. (2) ≲ 7 µs (T1→T8 hoje ≈ 4,3 µs; E4 ≈ 2,4 µs). (3) sim, em até ≈ 7 µs (≈ 5 % do mf). (4) sim. (5) não. (6) nenhuma mais simples; é código de produção (risco de regressão de `audio_hold`/travas). (7) pequeno, **mas é código operacional**: exige aprovação. (8) encerra quando R2 mostrar se µs de janela importam (por exemplo, quando a carga de DSP chegar a ≈ 120 µs/mf).

### R8: leitura primária e Frame ID/SIA=0
- R8a (leitura): conferir no xHCI 1.2b o que significa Frame ID para ESIT de 125 µs em HS, o uso de IST e se o agendamento periódico define ordem. Custo: horas; só texto.
- R8b (implementar): só se R3 indicar que o ID de quadro pode ordenar IN/OUT e se R8a confirmar viabilidade.

## 3. Metodologia futura (sequência proposta)

| Passo | Conteúdo | Itens |
|---|---|---|
| 1 | caracterizar o agendamento atual (fase absoluta, ordem, constância entre mf/aberturas/boots) | R0, R4, R1 |
| 2 | medir a janela (último instante seguro) e a antecedência exigida (descritor × dado) | R2, R5 |
| 3 | mecanismos, uma alteração isolada por vez | R3a → R3b → R3c → R3d |
| 4 | round trip com cadeia vazia | os mesmos instrumentos |
| 5 | carga artificial (a mesma C2 do LCPC: µs por mf) e **quanto de DSP cabe** na janela ampliada | `ORCAMENTO_TEMPORAL_DSP.md` |
| 6 | entre boots (≥ 3 boots, 3 aberturas, como `CRITERIO_FOLGA`) | todos |
| 7 | **só depois** a cadeia real LOPS/NAM/IR | `PLANO_ATUAL` passos 3, 5 e 7 |

Sempre: cadeia vazia no começo; instrumentação específica e simples; nada de infraestrutura genérica.

## 4. Critérios de sucesso e de parada

- **Sucesso** de qualquer mudança de transporte: round trip p50/p99/p99,9 **não pior**, 0 perdas, 0 underruns, 0 missed, determinismo entre ≥ 3 boots (dispersão ≤ 125 µs no round trip), integridade bit a bit da cadeia vazia, complexidade de código declarada. Ganho só conta se medido com N e configuração registrados.
- **Parada:** (a) R0/R1 mostram fase rígida e idêntica → R3 cai; (b) R2 mostra φ\* = janela atual → H8 refutada, o transporte já está no limite físico e a pesquisa encerra com o limite declarado; (c) qualquer variante com perda ou instabilidade é descartada.
- **Sem concessão:** nada de bufferização para caber em 125 µs (OK do usuário, 2026-12-08); só modificações que **melhorem a latência**.
- **Abandono com limite declarado** (OK do usuário, 2026-12-08): se o custo superar o benefício medido, o item é abandonado e o limite (µs) é registrado.

## 5. O que fica sem prova mesmo depois de tudo isso

A ordem **física** das transações e o instante **real** de busca dos dados continuam inferidos: sem analisador USB, só se prova por consistência de várias medidas de software (R1+R2). O que está dentro do aparelho (ADC/DAC/FIFO, patamar) só se mede pelo round trip inteiro.

## 5. Roteiro ordenado de testes (etapa 2, preparado em 2026-12-09; NADA roda antes do fim da bateria do Player)

Regras: só 48/96/192 kHz; cadeia vazia → carga artificial → cadeia real; cartão e `sd-stage` só da gestora; cada teste abaixo traz pergunta, hipótese, critério de encerramento, tempo, QEMU e commit. Estado honesto: **só T1 e T2 estão prontos**; R1, R3 e R5 ainda não têm código (dependem do resultado de T1/T2).

| # | Teste | Pergunta | Hipótese (sustenta / refutaria) | Encerra quando | Tempo | QEMU | Mudança de código |
|---|---|---|---|---|---|---|---|
| T1 | **R4** log das capacidades do xHC (rodar junto com qualquer boot, não é plano) | O xHC do RP1 tem CFC? IST real? | H-cap: lê-se IST=1 mf e HCCPARAMS1 sem CFC / valores diferentes | valores arquivados na colheita (`usb::log`, linha `xHCI caps:`) | 0 (1 linha no boot) | build ok + teste de testes ok (a linha só aparece com xHC; QEMU não tem) | `src/drivers/xhci.rs`: 1 linha de log, só leitura. **Precisa de OK do usuário (via gestora) antes do cartão** |
| T2 | **R2** plano `transport_r2` (`sdcard/files/testes/transport_r2/`): varredura de fase de escrita φ ∈ {0,20,40,60,80,100,110,118,122,124,0} µs × 192/96/48 kHz × 2 aberturas, 1 min por ponto, cadeia vazia, guarda 0 | Até que µs depois do MFINDEX o clique ainda sai no OUT seguinte? | H8: φ\* > fase do IN / refutaria: φ\* = janela atual (~123 µs) | tabela φ × p50 por abertura e taxa; φ\* com resolução 2–10 µs e repetível entre aberturas; ponto φ=0 do fim igual ao do início | ≈ 85 min (72 passos; limite do plano 21600 s) | build ok; roteiro não roda no QEMU (sem Quantum); sintaxe usa só helpers já existentes | `audio_soak.rs` + `syscall.rs` (op 23) + `rig.rs`: parâmetro `fase=` desligado por padrão (0 = comportamento antigo). Variante isolada por parâmetro; pedir OK do usuário se for permanecer no pacote final |
| T3 | **R1** fase absoluta dos eventos IN/OUT/feedback | A que µs do início do mf chega cada evento? | Ho1 vs Ho3 | distribuição da fase por taxa | a definir | **não preparado** | depende de T2 |
| T4 | R3a–d e R5 (partida, ordem, Average TRB Length, SIA/Frame ID) | ver §2 | ver §2 | ver §2 | a definir | **não preparado** | só após T2/T3 (parada (b): se φ\* = janela atual, R3 cai) |
| T5 | carga artificial (C2 do LCPC) na janela ampliada, depois cadeia real | quanto de DSP cabe | ver `ORCAMENTO_TEMPORAL_DSP.md` | só se T2 mostrar Δ > 0 | a definir | **não preparado** | — |

O plano `transport_r2` NÃO está em `sdcard/files/testes/lista.txt`; a gestora o inclui ao liberar. O que o usuário observa no Pi: tela só `n/72 descrição` e `RESULTADO` final; detalhes em `<pasta>/t<Hz>/<abertura>_f<φ>/soak.txt` (linha `fase_us= fase_real_min/med/max`, para conferir a fase efetivamente obtida) e a linha `# FASE (R2)` no resumo.

## 6. Atualização da etapa 3 (2026-12-09): T2 suspenso, novos R1b e R2a

Por `RELATORIO_JANELA_IN_OUT.md`: o T2/R2 (`fase=`) escreve em TD já entregue ao xHC e **fica suspenso** (não rodar). Substituídos por **R1b** (sentinela do IN, só leitura), **R2a** (antecedência mínima efetiva com TDs completos) e **R2b** (identificação de versão). Ordem recomendada: R4 → R1b → R2a → R2b → R3. Nada executa sem autorização do usuário; nenhum código novo foi escrito nesta etapa.

## 7. Testes autorizados (usuário, 2026-12-09 12:20): R4 → R1b → R2a → R2b (R3 só com analisador, fora)

Branch `claude/transport-exp` (base: `pacote-nam` b90984e, do Player; nada do Player foi alterado). Regras cumpridas: escalonador e afinidade intocados; todo código novo é **opt-in** (parâmetro `conforme=`, sentinela ligada só por `rig sentinela`); comportamento padrão intacto; sem bufferização; **nada escrito em TD já entregue** (R2a/R2b usam o modo "atual" conforme: dados no TD antes de `push`); só 48/96/192 kHz; o antigo T2 (`fase=`) **foi removido** desta branch (escrevia em TD entregue). Nada rodou no Pi; sd-stage e cartão são da gestora, depois da bateria do Player.

| # | Sessão(ões) | Pergunta | Variável | Constantes | Instrumentação | Sustenta / refuta | Benefício | Encerra | Duração esperada / limite | Mudança de código |
|---|---|---|---|---|---|---|---|---|---|---|
| T1 | `transport_r4` | IST bruto e CFC do xHC do RP1? | nenhuma | boot | linha `xHCI caps:` no klog (`xhci.rs` `Xhci::new`) | sustenta: 2 linhas (xhci0/xhci1); refuta: ausente | decide se SIA=0 + Frame ID (R3b) é possível | valores arquivados | ~10 s / 60 s | 1 `log` de leitura no init |
| T2 | `transport_r1b` | fase do dado IN na RAM e antecedência sobre o evento? | taxa (192/96/48), abertura (2) | Quantum usb0 p2, sem carga, sem clique, sem escrita | `drivers/transport_exp.rs` + `rig sentinela` (padrão no buffer **antes** da entrega do TD de captura; leitura em laço no core 3) | sustenta: `evento_menos_dado` p50 > 5 µs estável; refuta: p99 ≤ 1 µs | até Δ µs por bloco sem mexer no xHC | 6 linhas RESUMO (3 taxas × 2 aberturas) | ~5 min / 1200 s | `transport_exp.rs` (novo), 3 hooks em `xhci.rs`, ops 23–25 em `syscall.rs`, `rig sentinela`, `ulib::audio_sent_bytes` |
| T3 | `transport_r2a_192`, `_96`, `_48` | menor antecedência **conforme** do OUT (IST efetivo) | lead 3000/2500/2250/2125/2000/1750/1500/1000 µs (24…8 pacotes), 2 aberturas | TDs entregues já com dados; cadeia vazia; 3 spins; escrita alinhada | soak do kernel (n, perdidos, p50/p99/p99,9/max, erros, underruns, gap, fb) | sustenta: ponto com perdidos 0, erros 0, underruns 0, p50 estável < 2000 µs; refuta: nenhum lead < 3000 µs passa, ou piso troca de lado entre aberturas | define o piso sem violar posse | tabela lead × métricas × abertura × taxa | 19 min por taxa (57 min) / 4600 s por sessão | `rig soak conforme=<µs>` (sem o parâmetro: soak idêntico ao de hoje) |
| T4 | `transport_r2b_192`, `_96`, `_48` | o dado que sai é o entregue (sem perda/troca) perto do piso? | lead conforme 3000/2250/2000/1500/1000 µs | idem T3, 1 abertura, modo contínuo (PRBS conhecido; correlação por janelas de 100 ms) | soak contínuo | sustenta: perdidos 0 e p99−p50 ≤ 125 µs onde T3 passou; refuta: janelas sem correlação ou saltos de 125 µs onde T3 passou | confirma o piso conforme antes de qualquer proposta | 5 linhas por taxa | 7 min por taxa (21 min) / 1800 s | o mesmo `conforme=` |

### Funil de 4 perguntas (por teste)
1. **Afeta o caminho IO → cadeia → IO?** T1/T2: o instante em que o DSP pode começar e o que o xHC declara; T3/T4: a menor latência de submissão **conforme**. 2. **É controlável por projeto?** sim (driver; Frame ID/SIA/ordem de campainhas só entram depois de T1). 3. **Benefício medido?** T2: Δ evento−dado; T3: piso (µs); T4: integridade. 4. **Custo?** código opt-in; laço do core 3 mais lento só durante T2; nenhum no padrão.

### Checagem célula a célula (o plano produz cada métrica prevista?) — estado: **por leitura de código e build; QEMU não tem Quantum**
| Métrica prevista | Onde sai | Conferido |
|---|---|---|
| T1: HCSPARAMS1/2/3, HCCPARAMS1/2, PAGESIZE × 2 controladores | `tinfo caps` + `ckeq caps_linhas 2` (grep -c HCSPARAMS1=) | código ok; requer o Pi |
| T2: pacotes, dado visto, dmf, fase_dado/meio/evento, evento−dado, evento−meio (min/p1/p50/p99/max) × 3 taxas × 2 aberturas | linha `RESUMO sentinela:` (`sentinela.txt`) via `tinfo sent_<hz>_a1/a2`; CSV por pacote (até ~300 KB) | código ok; requer o Pi |
| T3: n, perdidos, p50, p99, p99,9, max, erros, underruns, gap, fb × 8 leads × 2 aberturas × 3 taxas | `# RESUMO GLOBAL:` de cada `soak.txt` via `tinfo r2a_<hz>_<ab>_<lead>`; `ck` exige a linha | código ok; requer o Pi |
| T4: janelas (n), sem correlação (perdidos), p50/p99/max do atraso × 5 leads × 3 taxas | idem em modo contínuo, `tinfo r2b_<hz>_<lead>` | código ok; requer o Pi |
| contagem de passos (`#passos`) | T1 1; T2 12; T3 18 por taxa; T4 6 por taxa | conferida na escrita dos planos |

Limites: o soak imprime também as próprias verificações (`soak_mediana_menor_2ms`, `soak_jitter_baixo`…) pensadas para o modo tardio de 125 µs; em leads conformes de 1–3 ms o veredito `RESULTADO` do soak pode ficar PARCIAL **sem que isso seja falha do experimento**; o que vale é a linha `RESUMO GLOBAL`. QEMU: build ok e `qemu-testes-test.ps1` ok (1 rodada com a flutuação conhecida "2ª execução do sh", na repetição passou); os planos não executam no QEMU (sem Quantum), só no Pi.

### 7.1 Divisão em PACOTES CURTOS e independentes (usuário, via gestora 12:35): substitui os nomes de sessão da tabela acima

Cada pacote = 1 pergunta, ≤ ~12 min no Pi, plano próprio, limite ≥ 4× o esperado, `resultado.txt` próprio; liberados um a um, sem depender dos outros. Ordem sugerida: R4 → R1b (3) → R2a (6) → R2b (3).

| Pacote (sessão) | Pergunta (1) | Passos | Duração esperada | Limite da linha do plano |
|---|---|---|---|---|
| `transport_r4` | IST bruto e CFC | 1 | ~10 s | 60 s |
| `transport_r1b_192`, `_96`, `_48` | fase do dado IN na RAM e antecedência sobre o evento, nesta taxa (2 aberturas) | 4 | ~2,5 min cada | 600 s |
| `transport_r2a_192_a`, `_192_b`, `_96_a`, `_96_b`, `_48_a`, `_48_b` | menor lead conforme (8 leads, 1 min cada) nesta taxa e nesta abertura (a/b = aberturas independentes) | 9 | ~11,5 min cada | 2800 s |
| `transport_r2b_192`, `_96`, `_48` | o dado transmitido é o entregue (PRBS, 5 leads) nesta taxa | 6 | ~7 min cada | 1800 s |

Total ≈ 1 h 40 min em 13 pacotes. Cada pacote tem a checagem de métrica da tabela do §7 (célula a célula, por leitura de código e build; QEMU sem Quantum). Se ainda ficar longo, o R2a divide em mais um corte por leads (3000/2500/2250/2125 e 2000/1750/1500/1000) trocando a lista em `transport_r2a/taxa.sh`.

### 7.2 Lotes no cartão e checagem de empacotamento (gestora 14:40)
- Cada pasta `sdcard/files/testes/transport_*` tem `apps.txt` (`rig`, `klog`); sem ele o sd-stage não compila o `rig` e o R1b/R2 não teriam o app no cartão.
- Planos: `sdcard/planos/transport_a.txt` (semente + R4 + R1b 192/96/48, ~10 min), `transport_b.txt` (R2b 192/96/48, ~21 min), `transport_c1/c2/c3.txt` (R2a, uma taxa por lote, aberturas a e b, ~23 min cada).
- Checagem acrescentada: **a pasta do teste declara os apps que ele usa (`apps.txt`) e o sd-stage lista esses apps no cartão.** Conferido com `Get-TestApps` (scripts/programs.ps1): `transport_a|b|c1|c2|c3` → autoconf, klog, rig, testes, update (rig e klog presentes).

### 7.3 Colheita #0235 (lote A, 2026-12-09) e correção do R1b
- **R4 (dado):** nos dois xHCI HCSPARAMS1=0x3000440, 2=0x140000f1, 3=0x7ff000a, HCCPARAMS1=0x240fe6d, 2=0x2f, PAGESIZE=0x1; log do kernel "IST 1 microquadros".
- **R1b_192/96/48 (dado):** 163840 pacotes por abertura, dado visto em ~1,2%, dmf 0/1 = ~1970/~49, fase_dado 0,0, evento−dado p50 3,0 µs; `gap_audio` do rig lista gaps de ~10000 µs a cada 10 ms durante a medida.
- **Causa provável do R1b (H-A, forte):** o `rig sentinela` não ligou o modo de baixa latência; a thread de audio acorda a cada ~10 ms (`ksleep(5)`) e trata ~80 eventos de uma vez, então o laço de leitura quase nunca roda entre dado e evento (intervalo 80 mf entre registros). **Correção:** `rig sentinela` chama `audio_latency(3000)` (conforme, sem modo tardio) antes das janelas e `audio_latency(0)` depois. Rótulos com `$2_a1` do sh liam variável vazia: trocados por `r1b:$2:a1` (e `r2a:`).

### 7.4 Correção do detector do modo contínuo e cortes (gestora 15:33)
- **src (opt-in, só modo contínuo do soak):** `audio_soak.rs` — a correlação passa a testar `LAGS=768` atrasos a partir de `off`=1,5 ms (antes: 256 quadros desde 0 = 5,3/2,7/1,3 ms a 48/96/192 kHz). Alcance novo: até 17,5 ms (48 kHz), 9,5 ms (96) e 5,5 ms (192); anel `sg` 2048. Custo: 768 multiplicações por quadro recebido (≈147 M/s a 192 kHz) só nesse modo; o modo clique e o fluxo normal não mudam.
- **Detector por clique (R2a):** espera até 0,5 s pelo retorno (`!det && now − t0 > f/2` em `audio_soak.rs`), muito acima do atraso esperado (lead + ~1,6 ms ≤ 4,6 ms): alcança em 48/96/192 kHz. Por isso o R2a continua por clique.
- **Checagem célula a célula acrescentada:** "o detector alcança o atraso esperado" = no ponto de lead 3000 µs, `n>0` (`ckeq r2a:det…` / `r2b:det…`; falha se `GLOBAL: n=0`).
- **Cortes:** R2a e R2b usam leads 3000/2500/2250/2125/2000 µs (abaixo de 2000 µs o kernel informa os mesmos 16 pacotes). R2a: 6 passos, ~7 min por abertura. Planos: `transport_b2` (R2b 96 e 192, ~14 min), `transport_c1/c2/c3` (R2a por taxa, aberturas a e b, ~14 min cada).
- **QEMU:** build ok (qemu e pi500). `qemu-testes-test.ps1` falhou nas verificações do `sh` (limite de 40 s, "CORTADO POR TEMPO") também SEM a mudança de `audio_soak.rs` (reproduzido na árvore sem ela): é carga do PC, não regressão desta mudança; o QEMU não tem Quantum e não exercita o soak.

### 7.5 transport_d: o travamento da fila OUT é H1 ou H2? (gestora 16:12)
- **Pergunta:** com o fluxo reaberto (`rig taxa`) antes de cada lead, o lead conforme de 2000 µs (16 pacotes) toca? **H1** (transição ao vivo 18→16 deixa o OUT parado) é sustentada se tocar; **H2** (profundidade ≤16 para o endpoint e `done` não volta: deadlock de crédito) se travar também reaberto; H3 (exigência do xHC) só se H1 e H2 forem refutadas.
- **Plano `transport_d`:** 48 kHz, leads 3000 e 2250 µs (controles, funcionaram no #0237) e 2000 µs, cada um precedido de reabertura; ~6 min; 6 passos; limite 1800 s (≥4×).
- **Checagem nova (rig, só com `conforme=`, `rig.rs` ao fim do soak):** `saida_tocados_cresceu` (quadros tocados + de silêncio cresceu) e `saida_eventos_out` (eventos − entrada − feedback > 0). Conferido nos dados do #0237: lead 2250 → eventos de OUT +249 203, tocados +2 883 660; lead 2000 → eventos de OUT +0 (510 297 − 502 447 − 7 850), tocados +0. Falha = `FALHA saida_…` com o motivo, e `INFO saida_fluxo` com os números.
- **Controles:** se 3000 ou 2250 falharem reabertos, a reabertura muda o que funcionava e o resultado não vale para H1.
- **Plano de leads novo (pronto, não liberado):** b2 e c1–c3 passam a 3000/2250/2125/2000/1750/1500 µs, cada lead reabrindo o fluxo (12 passos, ~11 min por sessão, limite 2800 s). Só liberar depois do resultado do transport_d.
- **Candidatas de simplificação do driver (HIPÓTESES, não implementadas):** IOC em todo TD de OUT e `done` derivado do MFINDEX removeriam os ramos `every=32/2/1` (`xhci.rs:544–551`); só propor código depois do transport_d.

## 7.6 transport_e: correcao do transport_d e H1' (deadlock da queda ao vivo)

**Correcao (20:18):** no transport_d o `rig taxa` reabria em modo NORMAL (fila 464, IOC a cada 32) e o `soak conforme=L` fazia depois a
queda ao vivo 464->L (`owner_gone` volta ao modo normal quando o processo do `taxa` termina). Logo o #0240 so refutou "estado preso herdado";
H1 (transicao ao vivo) nao foi refutada. Dados #0240 (N=1, 48 kHz): 3000 us/24 pacotes toca (+249242 eventos OUT), 2250/18 toca (+252465),
2000/16 trava (tocados +0, eventos OUT +0; entrada e feedback seguem).

**H1' (do codigo, `xhci.rs` `queue_out`/`feed`):** em modo normal a fila estavel termina com pushed = 16 (mod 32) e o ultimo IOC no indice
31 (mod 32): sobram 16 TDs sem IOC. Com target 16, `pushed - done` = 16 nao e < 16: nada e empurrado, nao ha IOC em voo, `done` nunca anda.
Com target 18 ou 24 recomeca. Sustenta: aberto direto em 2000 us toca, 2125 us (17) toca ao vivo, 2000 ao vivo trava. Refuta (sustenta H2):
aberto direto em 2000 us trava com eventos OUT = 0.

**Pacote `transport_e`** (`rig soak ... reabrir=1`, opt-in so no rig; sem mudar driver): d3000, d2000, d1500, d1000 (abertos direto), v2125 e v2000 (queda ao vivo).
Conserto candidato (so hipotese, depois do resultado): IOC no ultimo TD enfileirado quando o target e menor que o IOC antigo, ou IOC por TD.

## 7.7 Decisao do usuario (20:25): a pergunta pratica e QUANTOS pacotes bastam

Os 16 pacotes da queda ao vivo (7.6) ficam no backlog, sem mais teste agora (planos `transport_e` e `transport_f` commitados, NAO a montar). A faixa
pratica e o `transport_g`: aberto DIRETO no lead (`rig soak ... reabrir=1`, contorna a queda ao vivo) com 18 (controle), 14, 12, 10, 9 e 8 pacotes
(2250..1000 us), 48 kHz, cadeia vazia. Criterio: menor lead com perdidos=0, erros=0, underruns=0 e as checagens `saida_` OK; repetir em outro boot.
Leitura de codigo do travamento (so hipotese): `queue_out` IOC 32/2/1 (xhci.rs:546-553), `feed` empurra so com pushed-done < target (591-595), `done` so anda
em evento OUT (689-700), erros/underruns so contam dentro de `on_event` (678-687). Dados #0240: 3000 us toca, 2250 us toca, 2000 us trava (eventos OUT +0).

## 7.8 Patamar do round trip tardio x fase de abertura (analise de dados existentes, 20:35, sem Pi)

Fonte: linhas `inicio k: clique p50 ... MFINDEX captura(db)/saida(db) ... 1o evento ...` de `out\testes\*\rig_inicios*`, `rig_soak_inicios*`, `rig_boot_primeiro`
(4890 linhas em 504 pastas; **contagem inflada por repeticao entre pacotes, so serve para ver quais combinacoes existem**). Patamar em passos de 125 us
(12 = ~1500, 13 = ~1640, 14 = ~1760..1890, 15 = ~2000).
| saida-captura (campainha, mf) | saida-captura (1o evento, mf) | patamares vistos (passos de 125 us: linhas) |
| 0 | 0 | 12:56, 13:3134, 14:591 |
| 0 | 4 | 12:113, 14:55 |
| 1 | 0 | 13:109, 14:54 |
| 0 | 1/2/5 | 13 (165/55/54) |
| 1 | 1/2/5 | 13 (167/220/58) |
Leitura (hipotese): com a MESMA diferenca de microquadros entre campainhas/primeiros eventos aparecem patamares diferentes (0,0 -> 12, 13 e 14; 0,4 -> 12 e 14; 1,0 -> 13 e 14).
Isso REFUTA, na resolucao de 1 microquadro, que esse delta decida o patamar (H1 fase OUT x IN); nao refuta uma fase DENTRO do microquadro nem H2 (ocupacao interna da Quantum).
Teste que decidiria: registrar o MFINDEX com sub-microquadro (contador de tempo) das campainhas e do 1o dado/evento de cada fluxo em cada inicio e correlacionar com o patamar.

## 7.9 transport_h: fase fina (sub-microquadro) do inicio x patamar do round trip tardio

**Funil (4 perguntas).** (1) Afeta IO->cadeia->IO? Sim: o patamar (1513..1888 us, passos de 125 us) e a maior parcela variavel do round trip tardio (0..375 us, 15-23%).
(2) Controlavel por projeto? So se H1 (a fase fina das campainhas/1os eventos decide o patamar): a alavanca do host seria a fase de INICIO (instante relativo das campainhas OUT/IN),
sem mexer em IOC/driver de regime. Se for H2 (ocupacao interna da Quantum decide) nao ha alavanca no host e o ganho nao e utilizavel; ainda se poderia controlar so o
re-inicio ate cair no patamar baixo (settle, ja existente, custo 7 a 14 s por tentativa). (3) Beneficio medido esperado: 0 a 375 us; o dado de 7.8 so refutou o delta em
microquadros inteiros. (4) Custo: dois carimbos por inicio (contador arquitetural + MFINDEX) em `usb_audio::st_t*` chamados em `start()`/primeiro evento (so leitura, 1x por
inicio, nenhuma mudanca de fluxo, IOC, agendador ou afinidade); plano ~9 min.
**Pacote `transport_h`**: por taxa (48/96/192 kHz) `rig taxa` + `rig inicios inicios=14 seg=8 settle=0 cont=off carga=off` (modo tardio, cadeia vazia). Cada inicio grava
`INFO fase_fina: inicio K: patamar_clique_us=P freq=F fb_db cap_db out_db fb_ev1 cap_ev1 out_ev1` (carimbo = contador | MFINDEX<<48).
**Analise pronta:** `python scripts/transport_fase_fina.py <pasta datada>\transport_h` (intervalos exatos em us; fase dentro do microquadro por ajuste de grade com deriva; resumo por patamar).
Testada so com dados sinteticos (recupera a deriva e separa patamares).
- H1 sustenta: faixas [min..max] de out_db-cap_db (ou da fase de out_db) disjuntas entre patamares. Refuta: sobrepostas em todas as variaveis.
- H2 sustenta: nenhuma variavel de fase separa os patamares, e a repeticao no mesmo boot mantem o patamar com fases diferentes.
Mudar a ordem das campainhas (ou qualquer coisa no driver) so com decisao do usuario.

## 7.10 transport_i (T1 enxuto, autorizado 14:40 pela gestora)

`transport_i`: por taxa (48/96/192 kHz) `rig taxa` + `rig inicios inicios=20 seg=10 settle=0 cont=off carga=off`; no fim, soak de 10 min a 192 kHz (3 spins) no degrau do ultimo inicio.
Todos os inicios registrados (nenhum descartado, sem reiniciar para escolher). `INFO fase_fina` agora leva p99, max, perdidos e cliques por inicio.
Analise: `python scripts/transport_fase_fina.py <pasta datada>\transport_i --t1`. T2 (flag no start()) e H4 (instrumento por inicio) NAO autorizados.
Dados de T4 (14:45): degrau independente de MFINDEX mod 2/4/8 e do mf dos 1os eventos (13 reinicios por taxa + 90 do historico a 48 kHz).

## 7.11 T1 (#0242) colhido e transport_j (2026-12-10)
- Fatos T1: N=20/taxa, 1 boot, 0 perdas. 48k 1640x19/1766x1; 96k 1272x9/1397x10/1522x1; 192k 1161x6/1286x12/1411x2. Soak 10 min 192k: p50 1036 us, 0 perdas/underruns.
- Correcao: o soak (1036) esta 125 us abaixo do menor inicio (1161), mas `rig inicios` e `rig soak` usam o MESMO adiantamento (125 | LATE): o confundidor "adiantamento" nao existe. Diferencas reais: 3 spins (inicios do T1 com carga=off), entrada em processo novo sem reiniciar o fluxo, duracao.
- transport_j: A 20 inicios carga=off (controle), 3 soaks de 1 min, C 20 inicios carga=on, 2 soaks de 1 min; 192 kHz, 1 boot. H1 carga, H2 sorteio com degrau raro, H3 entrada do soak.
