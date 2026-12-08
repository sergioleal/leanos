# Plano atual (CONGELADO em 2026-12-08)

**Congelado por decisão do usuário: qualquer mudança neste plano (passos, ordem, critérios, escopo) exige o OK dele.**
Só a coluna *Situação* e as notas de andamento são atualizadas pela gestora, sem pedir OK.

**DECISÃO DO USUÁRIO (2026-12-08, noite): recomeçar a medição com testes curtos, melhor planejados e registrados, para tirar uma
primeira linha de base.** "O que temos não serve pra nada": os dados #0213–#0226 ficam arquivados como exploratórios, não como
linha de base. O pacote #0227 (rampa, ~5 h) fica gravado no cartão mas **não deve ser rodado agora**. O Lab propõe o desenho
(fatores NAM/IR/taxa/cadeias, registro único, `LINHA_DE_BASE.md`); os passos 3 e 5 abaixo ficam **suspensos** até o usuário aprovar
essa proposta, que então os reescreve (com o OK dele). As regras e o funil continuam valendo.
Ordem decidida pelo usuário: **fase 1 = linha de base a 48 kHz; fase 2 = 96 e 192 kHz e a escolha dos casos em que se testa multitaxa.**
Decidido também: células de **30 s** para começar; escada da cadeia vazia até 8 NAM+IR; topologia série e paralelo; 1 e vários núcleos;
IR em comprimentos reais (de ~1,1k a ~192k amostras) e os 2 modelos NAM existentes, sem teste genérico.

Escopo (CLAUDE.md): SO de streaming IO → cadeia de plugins LOPS → IO, mínima latência e determinismo. Ciclo: adicionar
componente → medir → otimizar. Funil antes de todo teste (afeta o produto? controlável? benefício medido? custo?).

Legenda: ✅ feito · 🔶 em andamento · ⏳ pendente · ⛔ bloqueado · ❄️ congelado (fora do foco, sem trabalho novo).

| # | Passo (resumo) | Critério para passar ao próximo | Situação |
|---|---|---|---|
| 1 | **Escopo e regras**: escopo exclusivo no CLAUDE.md, funil, simplicidade, sessões de apoio com outra abordagem | Regras gravadas e repassadas a todas as sessões | ✅ feito |
| 2 | **Números da Quantum para o site**: consolidar o que já foi medido (Lab) e publicar só o "afirmável" | Tabela no ar, só medido, com N, config e pacote | ✅ feito (Lab `QUANTUM_NUMEROS_SITE.md`; site `/latencia/#numeros`) |
| 3 | **Teste da cadeia no áudio real, Quantum** (thread de áudio real, RT, 48 kHz, bloco 6): vazia; só NAM; só IR; NAM+IR; NAM+IR+n×LOPS (n=1,2,4); 1, 2 e 8 cadeias; 8 alinhadas × defasadas; 1, 2 e 3 núcleos. Ranking ≥3 boots × 120 s por célula; as que passam sobem para 4 boots × 1000 s | **Caracterização** (OK do usuário em 2026-12-08): o passo avança quando os dados são válidos (N e boots do `CRITERIO_COMPONENTE`), mesmo que a célula não caiba. **Aprovação** (cabe / não cabe: 0 tardios, 0 perdas, pior bloco ≤ prazo de 125 µs em todos os boots) é só um rótulo por célula; quem não cabe segue para o passo 7. Qualquer bloco ≥40 ms = prioridade 1 | 🔶 pacote #0226 (`eprod`, 88f7808) gravado no cartão em 2026-12-08, esperando o usuário rodar (~3 h) e colher |
| 4 | **Round trip com cadeia real** no laço de teste do produto (loopback) | Round trip por célula com N e config; loopback voltando | ⛔ loopback sem retorno no #0221 e #0223, com o cabo Main 1 → entrada 1 ligado e o mesmo ganho de todos os testes (relato do usuário, 2026-12-08); cabo e ganho deixam de ser a hipótese; Player investiga o que mudou desde o #0219 (roteiro/reenumeração); **#0226 colhido: 33 cliques voltaram, 0 perdidos, antes e depois das taxas (dado); Lab analisa** |
| 5 | **Rampa de carga: folga do microquadro** (carga calibrada de X µs na thread de áudio; maior X sem estouro) por taxa/bloco/estratégia/guarda | `CRITERIO_FOLGA`: ≥3 boots, N ≥ 10⁶ blocos por degrau, classes cabe/não cabe/sem prova | 🔶 critério pronto (Lab); rampa pronta (3805c6d, ~5 h, 48 kHz b6 S2 guarda 0 e 125); **#0227 gravado no cartão (2026-12-08 19:17), esperando o usuário rodar** |
| 6 | **Minimizar o "em volta" da cadeia**: levantar o que a thread de áudio faz por bloco além do DSP; histogramas em RAM e descarga ao disco por outra thread em núcleo diferente | Custo por item medido (µs); p99,9 com descarga × sem não piora | ⏳ levantamento pedido ao Player |
| 7 | **Otimizar a cadeia**: NAM (NEON/lote, A2 Lite × Full, f16/int8), IR, LOPS, defasagem entre cadeias, nº de núcleos, multitaxa | 8 cadeias com p99,9 ≤ prazo e 0 tardios (ou limite declarado) | ⏳ ranking de otimizações pedido ao Player |
| 8 | **Atualizar o site** a cada número melhor da Quantum | Lab altera `QUANTUM_NUMEROS_SITE.md` → Website publica | 🔶 contínuo (regra ativa) |
| 9 | **Scarlett**: `#0225` (nova tentativa de enumeração, contadores por núcleo, MIDI da Quantum), depois os passos 3 e 5 com ela, mesmas linhas da tabela | Scarlett enumera e abre fluxo; tabela com a coluna Scarlett | ⏳ `#0225` gravado no cartão, **não rodado** (espera a Quantum) |
| 10 | **Comparar Quantum × Scarlett** (mesmas linhas, N e config iguais) | Diferenças com N; hipótese: custo da cadeia igual, latência de IO diferente | ⏳ depende do 9 |

**❄️ Congelado (código fica, nenhum trabalho novo):** estudos dos blocos de ~46/68 ms e da série de ~10 ms (`nucleo46`,
`nucleo46b`, observadores, anel de trocas, escada, `rig sim`), `update`/OTA, apps fora do D6, rede, D6/MIDI/HID como produto.
Só voltam se o passo 3 mostrar bloco ≥40 ms na thread de áudio real.

**Abrir mão de objetivos (OK do usuário, 2026-12-08):** não atingir um objetivo pode ser aceitável (ex.: 8 cadeias em um microquadro).
Um objetivo que não compense perseguir (custo/complexidade > benefício medido) é **abandonado com o limite medido declarado**
(o que cabe, o que não cabe, e por quê) e o plano é **realinhado**; a proposta de realinhamento vai ao usuário, que decide.
**Sem concessão para caber em 125 µs (OK do usuário, 2026-12-08):** nenhuma bufferização nem artifício parecido para fazer algo caber
no microquadro; isso é debate futuro. Só valem modificações que **melhorem a latência**.

**Regras do plano:** um passo só avança com o critério cumprido; pacote só é montado com a liberação da gestora; a gestora
grava e ejeta o cartão (128 GB fixo); o usuário roda no Pi e colhe com `testes-colher.ps1`; hipótese ≠ conclusão.

## Andamento

- 2026-12-08: passos 1 e 2 concluídos; 3, 5, 6 e 7 pedidos ao Player; critérios do Lab prontos (`CRITERIO_COMPONENTE`, `CRITERIO_FOLGA`).
- 2026-12-08: o usuário aprovou a mudança do passo 3 (caracterização × aprovação); informou que o cabo estava ligado e com o ganho usado em todos os testes.
- 2026-12-08: o usuário permitiu abrir mão de objetivos que não compensem (ex.: 8 cadeias num microquadro), declarando o limite e realinhando.
- **Agora:** o usuário roda o #0226 (passo 3, ~3 h) e colhe; depois a gestora grava a rampa (passo 5, ~5 h).
