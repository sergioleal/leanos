# Política editorial

**Base:** [plano v0.2](PLANO_INSCENITY_ACADEMY_v0.2.md). **Estado:** piloto validado pelo retorno do usuário; Temporada 0 completamente redigida em 2026-12-08. Versões locais em revisão; publicação anterior de BTS-A01 v0.2 informada pelo usuário.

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

| Nível | Função no artigo |
| --- | --- |
| L1 — Conceitual | Explicar o fenômeno e sua importância prática ao músico. Deve permitir uma leitura autossuficiente. |
| L2 — Técnico | Explicar funcionamento, arquitetura e especificações. |
| L3 — Engenharia | Aprofundar matemática, metodologia, protocolos e medições quando pertinentes. |

Começar com uma situação familiar e introduzir teoria conforme ela resolve a pergunta. Não exigir matemática avançada, desmontagem ou novos ensaios na Temporada 0. Traduzir termos técnicos na primeira ocorrência. Os três níveis coexistem no mesmo texto; seções opcionais não precisam ser preenchidas.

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

- [ ] A pergunta central está respondida com uma entrada acessível.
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
