# Política editorial

**Base:** [plano v0.2](PLANO_INSCENITY_ACADEMY_v0.2.md). **Estado:** diretrizes atualizadas pela missão de revisão didática de 2026-12-08. Temporada 0 revisada localmente; publicações anteriores preservadas como histórico. A revisão atual não autoriza deploy de produção.

## Identidade e público

A Inscenity Academy constrói conhecimento técnico acessível e cumulativo. Behind the Sound explica a tecnologia do áudio de ponta a ponta. A entrada é o músico analógico: instrumento, cabos, pedais, amplificação, caixa e captura; a computação entra depois dessa base.

O foco é engenharia, sem exigir que o leitor seja engenheiro. Produção musical, análises comerciais e divulgação indiscriminada de equipamentos ficam fora do escopo.

## Princípios

- **Site First:** o artigo versionado é a referência técnica principal.
- **Video Ready:** pesquisa, exemplos e diagramas devem permitir adaptação posterior.
- **Simplicity First:** criar apenas a estrutura necessária ao conteúdo atual.
- **Evidence First:** tornar verificáveis as afirmações relevantes e explicitar incertezas.
- **Education First / Vendor Neutral:** explicar conceitos antes de produtos, com condições explícitas em comparações.
- **Cumulative Knowledge:** reutilizar termos, diagramas e referências; aprofundar sem repetir integralmente artigos anteriores.
- **Relevance First:** recorrer primeiro às evidências existentes; novos experimentos precisam de justificativa concreta.

## Profundidade e linguagem

Explicar primeiro como em uma conversa com um músico; aprofundar depois para quem deseja engenharia. O público inclui guitarristas, baixistas, tecladistas, cantores, bateristas, produtores e técnicos. Não se pressupõem eletrônica, física avançada, programação, redes ou matemática avançada. Ausência dessa formação não significa menor capacidade de compreensão.

| Nível | Função | Critério de autonomia |
| --- | --- | --- |
| L1 — Entenda o fenômeno | Experiência musical, pergunta, modelo mental e consequência prática. | O leitor consegue explicar a mensagem principal sem ler equações. |
| L2 — Entenda a tecnologia | Mecanismos e nomes técnicos apresentados no contexto do modelo. | Os termos chegam depois do fenômeno que ajudam a explicar. |
| L3 — Vá mais fundo | Física, matemática, arquitetura, condições e metodologia. | Fica em seção opcional, intitulada “Para quem quer ir mais fundo”. |

Os níveis coexistem no mesmo artigo. Não criar três versões independentes nem repetir mecanicamente a mesma sequência de títulos em todos os textos.

## Princípios didáticos permanentes

1. Experiência musical antes da teoria.
2. Intuição antes da formalização.
3. Analogia antes da equação, quando realmente útil.
4. Explicação visual antes da complexidade abstrata, quando possível.
5. Aplicação prática antes do aprofundamento especializado.
6. Rigor científico em todos os níveis.
7. Evidências antes de afirmações.
8. Nenhuma exigência implícita de formação em engenharia.
9. Nenhuma simplificação que crie novos equívocos.
10. Independência editorial em relação ao marketing.
11. Acessibilidade sem infantilização.
12. Aprofundamento técnico disponível, mas não obrigatório.

A complexidade fica na investigação; a comunicação oferece uma entrada compreensível. Linguagem simples não dispensa mecanismos, limites ou fontes.

## Da experiência à explicação

Começar por algo que o músico reconheça e uma pergunta sobre isso. Construir um modelo mental; quando uma analogia ajudar, usar a [biblioteca central](ANALOGIES.md) e explicar a correspondência entre seus elementos e o sistema real. Explicitar os limites perto da analogia, antes que o leitor transforme a comparação em lei física.

Mostrar uma consequência para timbre, dinâmica, resposta ao toque, monitoração, gravação ou performance. Só então introduzir nomenclatura e relações técnicas. Uma sequência de definições ou um fluxograma de siglas não substitui o modelo mental.

Fórmulas, derivadas, circuitos equivalentes e detalhes de implementação ficam no aprofundamento opcional. Números simples com aplicação direta, como tempo aproximado do som por metro, podem permanecer na explicação principal se forem compreensíveis e tiverem condições claras.

Não inserir uma analogia em todo texto por obrigação. Um percurso físico bem explicado pode ser mais preciso. Não usar água para explicar integralmente corrente alternada, fotografias para afirmar que o som reconstruído é uma escada, nem ônibus para equiparar intervalo entre pacotes à latência total.

A imagem deve explicar movimento, fluxo, transformação, interação ou causa e consequência. Sempre que ajudar, oferecer representação cotidiana e correspondência técnica. As limitações do renderizador atual são registradas no [inventário visual](VISUAL_INVENTORY.md); a forma de apresentação continua com Website.

## Produção futura e auditoria

Usar o [planejamento didático](DIDACTIC_PLAN.md) para cada pauta: pergunta, motivação musical, pré-requisitos, modelo, analogia opcional, consequência, recursos, oportunidade interativa, aprofundamento, fontes e dependências. Não fundir ou excluir pautas sem decisão registrada.

Auditar artigos existentes com os 11 critérios de [AUDIT.md](AUDIT.md), antes e depois de uma revisão. As notas são julgamentos editoriais fundamentados em trechos, não medições de aprendizagem. Para pautas sem texto, registrar “não aplicável”, em vez de atribuir notas fictícias.

Uma simulação precisa de pergunta, modelo, controles, unidades, condições e limites, além de uma alternativa textual. Separar analogia, simulação conceitual, limite teórico, hipótese, resultado experimental e conclusão sustentada. Não apresentar uma simulação como medição do Lab.

Usar resultados do Lab apenas com configuração, método, amostra e limitações rastreáveis. Um resultado de uma interface ou boot não representa todas as arquiteturas. Nenhum novo experimento é exigido para dar aparência científica à explicação.

## Evidências e recursos visuais

Afirmações técnicas relevantes devem apontar para fontes rastreáveis conforme [REFERENCES.md](REFERENCES.md). Identificar cálculos ilustrativos e suas hipóteses. Resultados medidos precisam de origem, método, condições, amostra e limitações quando disponíveis. Uma lacuna de evidência deve permanecer explícita até ser resolvida.

Diagramas funcionais devem indicar direção do sinal, blocos, caminhos opcionais e limites do modelo. Reutilizar o mapa mestre, destacando a etapa do artigo. Preferir Mermaid e outros recursos editáveis quando suficientes. Formas de onda, curvas e números ilustrativos não podem ser apresentados como medições.

Aplicar o [conceito visual de Behind the Sound](VISUAL_GUIDE.md): infográfico técnico premium, semi-3D limpo ou flat técnico sofisticado, fundo grafite, estruturas neutras e cor semântica. Âmbar/laranja identifica sinal analógico; azul/ciano identifica sinal digital, processamento digital e sincronização; vermelho fica reservado a erro, clipping ou gargalo. Códigos exatos de cor, tipografia e integração serão alinhados com Website, preservando essa direção visual.

O mapa analógico inicial representa um rig conceitual de guitarra, com alternativas de captura. Baixo, voz e teclados exigem explicações de seus caminhos. Não presumir loop de efeitos ou capturar toda fonte com a mesma arquitetura.

## Fluxo e estados

| Estado | Condição |
| --- | --- |
| Planejado | Existe no catálogo; não autoriza redação. |
| Em pesquisa | Escopo autorizado; fontes e dependências em levantamento. |
| Em redação | Artigo em elaboração, ainda sem validação. |
| Em revisão | Texto e recursos disponíveis para revisão técnica e editorial. |
| Aprovado | Aprovação editorial registrada, após validação técnica. |
| Publicado | Versão aprovada disponível no site, com URL e data registradas. |

Fluxo: delimitar pergunta e dependências → pesquisar → estruturar → redigir → validar → obter aprovação editorial → publicar mediante autorização → adaptar para vídeo em fase posterior.

Cada artigo terá ID estável, versão, estado, pergunta central, pré-requisitos e referências. Registrar metadados no próprio Markdown, sem presumir integração específica com o site. No piloto, iniciar em `0.1`; registrar mudanças técnicas e a versão efetivamente aprovada no histórico do artigo.

O [catálogo](CATALOG.md) é o índice de estados; o [roadmap](ROADMAP.md) registra decisões e aprovações. Mudanças de estado devem ser coerentes com o artigo. A disponibilidade local de um texto não equivale à publicação.

## Responsabilidades

| Papel | Responsabilidade |
| --- | --- |
| Academy | Planejamento, pesquisa, redação e consistência editorial nesta pasta. |
| Core | Revisão pontual de arquitetura, drivers, sistemas operacionais e processamento, quando necessária. |
| Lab | Revisão de cálculos, metodologia e evidências experimentais, quando necessária. |
| Website | Apresentação, navegação e publicação dos artigos aprovados. |
| Direção editorial — usuário | Aprovação do planejamento, do piloto, do conteúdo e da expansão. |

Esses papéis não atribuem pessoas, criam sessões ou autorizam demandas a outras equipes. Solicitar participação apenas diante de necessidade concreta.

## Critérios de publicação

- [ ] A pergunta nasce de uma experiência musical e é respondida por um modelo compreensível sem formação técnica.
- [ ] A camada L1 comunica a mensagem principal sem exigir o aprofundamento.
- [ ] Analogias têm correspondências e limites explícitos, ou sua ausência foi uma escolha didática justificada.
- [ ] Aplicação musical precede equações e detalhes especializados.
- [ ] A avaliação antes/depois e as pendências reais estão registradas.
- [ ] O artigo está posicionado no mapa mestre e respeita seus pré-requisitos.
- [ ] Conceitos, cálculos, unidades e diagramas foram revisados.
- [ ] Afirmações técnicas relevantes possuem fontes rastreáveis.
- [ ] Hipóteses, estimativas, ilustrações e medições estão distinguidas.
- [ ] Comparações experimentais informam método, condições, amostra e limitações quando disponíveis.
- [ ] Não há promessas de produto ou benchmarks sem evidências.
- [ ] Recursos visuais são legíveis e reutilizáveis quando pertinente.
- [ ] Imagens e diagramas seguem o VISUAL_GUIDE.md, com cor semântica e rótulos conferidos.
- [ ] Links, metadados, glossário e catálogo estão consistentes.
- [ ] Aprovação editorial e autorização de publicação foram registradas.

Em latência digital, distinguir tempo nominal de bloco, valor reportado por driver/DAW e round-trip medido. Uma diferença residual não prova a contribuição de um componente específico.
