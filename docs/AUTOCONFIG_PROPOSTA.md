# AutoConfig: proposta de desenho (2026-12-05, para decisão do usuário)

Pedido do usuário (via gestora, 06:16): com um setup escolhido (interface e frequência), o LeanOS roda uma série de cenários de N e de
guarda e sugere o que funciona melhor. Esta é **só a proposta**: nada foi codificado. Ela entra na fila logo depois do #0191 e à frente
da LCPC Fase 2 (P3–P9).

Classes: **[proposta]** desenho; **[existe]** já existe no código; **[Core]** exige mudar o kernel (decisão do usuário);
**[instrumento]** exige mudar o `rig` (espaço de usuário); **[hipótese]**.

## 1. Onde roda

- **[proposta]** App novo `autoconf`, com ícone em `user/app_icons.txt` e tecla no D6.
  - Ele roda o `rig` como processo filho, um processo por cenário. **[existe]** O padrão do `rig_filho` e do `p3boot` já faz isso.
  - Na tela, só `n/N descrição` por cenário e o resultado final.
  - Grava tudo em `/dados/autoconfig/<data-hora>/`.
- **Setup fixo durante a rodada:**
  - interface e porta (lidas do `lsusb`/`audio_info` e registradas: controlador xHCI e porta);
  - taxa escolhida (48, 96 ou 192 kHz) **[existe]** (`rig taxa`);
  - cadeia vazia na medição; sem DSP real, sem concorrência USB, tela fora do laço.

## 2. Matriz de cenários (por taxa)

| variável | valores | origem |
|---|---|---|
| N (bloco) | 1, 2 e 4 microquadros (192 kHz: 24, 48 e 96 quadros; 96 kHz: 12/24/48; 48 kHz: 6/12/24) | **[existe]** `block=` |
| guarda | 0, 125, 250 e 500 µs | **[existe]** `ini=`/`min=` do `varre` |
| modo | S2 (candidato); S1 só como referência | **[existe]** `bloco=` |
| carga sintética C2 | 0, 50%, 80% e 96% da janela | **[existe]** `atraso_por=quadro` |

- A carga 0 dá o **piso** (P6-A).
- As cargas maiores dão o **envelope** (P6-C): a maior carga com integridade, previsibilidade, latência dentro do limite e filas estáveis.

**Etapas e duração [proposta]:**
1. **Varredura:** 3 N × 4 guardas × 4 cargas = 48 cenários × 60 s ≈ 55 min. Cenário com falha evidente é cortado no primeiro passo inválido.
2. **Finalistas:** os 3 melhores da etapa 1, 5 min cada, em 3 aberturas independentes ≈ 50 min.
3. **(Opcional) confirmação** em outro boot, com o finalista.

Matriz validada como sempre: planejados = executados = colhidos, com FALHA se encolher.

## 3. Critério de escolha (explícito, gravado junto com a sugestão)

1. **Elimina** o cenário com qualquer um destes, em qualquer abertura:
   - falha de integridade (perdas, underruns, sequência, bit a bit, cliques sem retorno; e, com P5, pacotes IN esperados ≠ recebidos ou duplicados/inseridos);
   - fila crescendo ao longo da rodada;
   - p50 da cadeia mudando de patamar entre aberturas além de 125 µs.
2. **Entre os que sobram:** atende a meta de orçamento do usuário. Padrão: carga sustentada ≥ 50% da janela, em P6-C com margem de 1 degrau da grade.
3. **Escolhe** o de menor latência da cadeia no **p99 com N ≥ 1000 cliques**, agrupado nas aberturas, só nos finalistas. Na etapa 1, o p99 é exploratório.
4. **Desempate:** menor guarda, depois menor N, depois S2.
5. **"Nenhum atende":** é um resultado. O AutoConfig sugere o de maior envelope e diz o que faltou.

## 4. Onde grava e como o usuário aplica

- **[proposta]** `/dados/autoconfig/<data-hora>/`:
  - `cenarios.csv`: uma linha por passo, com os dados brutos;
  - `sugestao.txt`: config sugerida, critério, números com N e config, e o que não foi medido;
  - `matriz.txt`: planejado, executado e colhido.
- **[proposta]** O usuário aplica pela tecla do app ("aplicar sugestão"), que grava `/state/audio.cfg` (`rate=`, `block=`, `guarda=`, `modo=`).
  - O `rig` e os apps de áudio leem esse arquivo na partida. Isso é espaço de usuário.
- **[Core]** Para a taxa valer como padrão do sistema no kernel normal, o kernel precisa ler esse arquivo no boot. Hoje só o kernel-rig lê `/dados/testes/rig/audio.cfg`; a taxa em tempo de execução via `rig taxa` vale nos dois.

## 5. Integridade por pacote (correção 5 do usuário: obrigatória antes de o AutoConfig decidir sozinho)

- **[existe] em espaço de usuário (`rig`):**
  - quadros recebidos, processados, escritos, na fila e recusados;
  - perdidos na entrada e na saída;
  - sequência e saída = entrada bit a bit (hash por posição);
  - erros e underruns do kernel (`audio_info`).
- **[instrumento]** No `rig`: contar descontinuidades, duplicações e inserções (hoje a sequência dá OK/FALHA, sem contar o tipo), e as amostras em fila no fim do passo.
- **[Core]** No driver de áudio USB, contadores sem alocação nem log no caminho crítico, lidos por `audio_info`:
  - pacotes IN esperados (por microquadro) × recebidos × com erro;
  - pacotes OUT submetidos × concluídos;
  - quadros por pacote IN (histograma) e overruns.
  - Sem isso, o AutoConfig só vê o fluxo na saída da cadeia. Fica declarado como limitação se o usuário não liberar.

## 6. O que cabe sem mudar o Core × o que exige

| item | sem Core | exige |
|---|---|---|
| rodar a matriz, medir, gravar resultados e sugerir | sim (app + `rig`) | — |
| N, guarda e modo por cenário | sim (`block=`, `ini=`, `bloco=`) | — |
| taxa por rodada | sim (`rig taxa`) | — |
| rodadas contínuas de 5 e 30 min | — | **[instrumento]** limite do passo do `rig` (hoje 30 s) |
| estado das filas antes de cada rodada | — | **[instrumento]** `rig` |
| p99 exato agrupado | — | **[instrumento]** `rig` grava os cliques brutos |
| contagem de duplicações e inserções | — | **[instrumento]** `rig` |
| pacotes IN/OUT esperados × recebidos × submetidos | — | **[Core]** |
| config aplicada como padrão do kernel no boot | só para o `rig` e os apps | **[Core]** |

## 7. Hipóteses a testar (não conclusões)

- **H-AC1 [hipótese]:** a ordenação dos cenários por envelope (P6-C) é a mesma em 3 aberturas e em 2 boots.
  - Refutaria: o finalista muda entre aberturas ou boots.
  - Sustenta hoje: o teto de 123 µs/mf é igual nas 3 aberturas do #0189.
  - Contra: os patamares de latência mudam por abertura (H6).
- **H-AC2 [hipótese]:** com guarda 0, aumentar N não ganha envelope a 192 kHz. O teto por microquadro é o mesmo (H5), só a latência sobe.
  - Refutaria: N = 48 sustentando carga por microquadro maior que N = 24 com integridade.
- **H-AC3 [hipótese]:** o piso (carga 0) e o envelope escolhem configurações diferentes. Por isso o critério usa o envelope, não o piso.
