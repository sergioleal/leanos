# Revisão editorial e didática — registro incremental

**Revisão didática inicial:** 2026-12-08. **Branch:** `codex/academy-revisao-didatica`.  
**Base inicial:** `24d0cdaedfebc650f2b8dcc4b7d07e3e0a055125`; Git inicialmente limpo.  
**Limites:** alterações apenas em `academy/`, documentos em Markdown. Fontes e arquitetura do site inspecionadas em leitura. As restrições de publicação da missão inicial foram substituídas pela autorização permanente de publicação direta. As seções iniciais preservam o histórico; a revisão de escrita atual está registrada ao final.

## Inventário inicial

Inventário estrutural do repositório: 714 arquivos listados por `rg --files`, incluindo 37 documentos da Academy e 41 arquivos em website/. O código do SO e seus dados não são alvo da revisão. A Academy contém 76 pautas únicas em 7 temporadas, 12 artigos e 12 fichas. Não foram encontrados artigos digitais produzidos, roteiros, storyboards, traduções de artigos, imagens raster, animações ou simulações executáveis dentro de academy/.

A publicação dos 12 artigos está registrada no catálogo, manifesto e fichas, nas rotas `/academy/behind-the-sound/temporada-0/bts-aXX/`. Esses registros foram preservados como histórico; não se presume que a nova revisão já esteja publicada. O BTS-A03 v0.1 foi conferido diretamente no navegador: a página corresponde à fonte e apresenta definições elétricas antes de um modelo intuitivo.

| Artigo | SHA-256 inicial | Diagramas | Entradas de referência |
| --- | --- | --- | --- |
| BTS-A01 | `328ab261eb0c0d533263c082d3cedbd2f4debd7a3bc50e728a657142257052d2` | 3 | 8 |
| BTS-A02 | `b830466987ec628e4e5a59b72f992bf55c0b129a6dd15412c20c4dafd07fdac9` | 1 | 5 |
| BTS-A03 | `1372e5bb3135ae946548bfaa5018775938f1e24844ba9aee6ebb06e7132958e0` | 1 | 4 |
| BTS-A04 | `fa0b45ccea0635f78770b817e85352b2ea4d76f46831f0732ffbe961b41e8005` | 1 | 4 |
| BTS-A05 | `6fd3d28588e94d87670c3cca0d60ca354348f0608cebb730ac5be48d61815473` | 1 | 6 |
| BTS-A06 | `e5c4b701ed7a8453087ba70c786a0eece1b472cda53c16b4ea8ba69d562baaa5` | 1 | 4 |
| BTS-A07 | `70f107cd5e5333f6d9a3cccba42917ead29ebb1cae0ca1416290b8d47cb9eb76` | 1 | 4 |
| BTS-A08 | `2e3ab4814a3c326d2f704f4f3c4e9efad010d8e5ced6e17ef0b5e5cf0e8095b8` | 1 | 4 |
| BTS-A09 | `6fee301b6af92cc4225dfd114358c757a66969b24d06e65720e90e75da33a67f` | 1 | 5 |
| BTS-A10 | `26db86d868200abb896ba3cffee58067a70d64e7889ee86e835312e96e55b0c4` | 1 | 4 |
| BTS-A11 | `f256a32e210df2c9a8e26a78ab7b75617b1f602ad5c6bf6eb8e9542a96c9ce24` | 1 | 3 |
| BTS-A12 | `94cf278e9e05b6c47af21e0f7784c0d9d7de3eb51bef57d76edf2d7f6e73c3c6` | 1 | 4 |

## Arquitetura e compatibilidade

O site é gerado por `website/scripts/site-build.mjs`; `academy.mjs` lê `article.md` e a versão em `publication.md`. O parser aceita parágrafos, listas simples, tabelas, links, H1–H3 e Mermaid; não processa `<details>` como aprofundamento nativo. `mermaid-lite.mjs` suporta apenas `flowchart TD`, nós simples, setas, classes e cores; o layout presume grafos acíclicos. Por isso a revisão usa seções Markdown comuns, aprofundamento opcional explícito e diagramas acíclicos. Não exige alteração de componentes do site.

O site geral possui PT e EN, mas a geração dos artigos da Academy é PT-only, com canonical e sem alternates de artigo EN. Não existe tradução editorial a sincronizar. Os arquivos `website/i18n/pt.mjs` e `en.mjs` contêm outros produtos e páginas técnicas; não foram reescritos. As imagens de caminhos físicos de áudio PT/EN pertencem a essas páginas, não aos 12 artigos. A página `website/academy/index.html` é um placeholder legado e não a fonte dos artigos publicados.

Build completo do site grava em `out/`, fora de academy/, e limpa recursivamente esse destino. Para preservar o limite de arquivos e não interferir em outras sessões, a verificação utilizará o mesmo conversor e renderizador em memória. A eventual saída de revisão ficará em academy/ quando for documentação Markdown. Produção não será acionada.

## Registro de atividades

| Etapa | Evidência / resultado |
| --- | --- |
| Inventário | Contagem real de arquivos, 76 pautas e 12 artigos; versões publicadas e inconsistências identificadas. |
| Investigação | Releitura de governança, parser, gerador, renderizador, idiomas e fontes do BTS-A03. |
| Primeiro caso | Reestruturação do BTS-A03 iniciada antes da revisão transversal. |

## Entregáveis desta revisão

- EDITORIAL.md e AGENTS.md: regras permanentes; template atualizado.
- ANALOGIES.md: biblioteca com correspondências, limites e propostas visuais.
- AUDIT.md: notas antes/depois e exemplos concretos dos 12 artigos.
- DIDACTIC_PLAN.md: briefing didático das 76 pautas, incluindo dependências e fontes a verificar.
- VISUAL_INVENTORY.md: avaliação dos recursos e oportunidades de interação.
- SCIENTIFIC_REVIEW.md: afirmações sensíveis, evidências, correções e limites.
- Artigos e fichas revisados; manifesto e handoff coerentes com as versões locais.

## Limites de avaliação

Notas editoriais serão julgamentos documentados de 0 a 5, não medições de aprendizagem. Não houve teste com leitores músicos. Conteúdos apenas planejados não recebem notas fictícias de texto inexistente. Propostas interativas não serão apresentadas como recursos implementados. Compatibilidade de parser não equivale a validação visual de toda a página em celular.

## Resultado final da revisão

- Revisão efetiva dos 12 artigos: A01 v0.4 e A02–A12 v0.2. A03 foi o primeiro caso integral; os demais receberam modelo inicial e reorganização dos aprofundamentos.
- 12 princípios didáticos permanentes, 34 registros de analogias/modelos, 76 briefings individuais e matriz antes/depois de 12 episódios por 11 critérios.
- 15 diagramas editáveis: 14 na base; A03 passou de um para dois e A10 teve o ciclo adaptado ao renderer existente.
- 55 entradas bibliográficas preservadas; títulos e IDs dos 76 conteúdos e rotas existentes mantidos. O plano v0.2 de origem não foi alterado.
- Fichas passaram a separar versão local e publicação anterior, corrigindo contradições entre campos sem apagar o histórico.

## Verificação do build

O código do gerador existente foi avaliado em memória, com seus imports e fontes reais, interrompendo apenas a fase final de gravação em out/. Resultado: **43 páginas geradas, 13 da Academy**, com as verificações do próprio site aprovadas. Não houve escrita em out/ ou alteração de website/. A operação não foi um deploy.

## Verificação dos diagramas

Os 15 blocos foram analisados pelo parser Mermaid-lite real e verificados como acíclicos. A contagem foi afirmada explicitamente. A primeira sondagem do verificador encontrou zero por não normalizar CRLF; o verificador foi corrigido, sem mudar o significado dos diagramas. Não se atribuiu aprovação a essa sondagem inicial.

## Verificação de links e metadados

Links e âncoras locais resolvidos; 76 IDs/títulos/abordagens comparados ao catálogo de origem; 76 briefings e 34 registros conferidos; comentários de versão e fichas coerentes nos 12 artigos; citações R1 e seguintes com destino e sem referência órfã. Os textos das 55 entradas bibliográficas foram comparados à base, ignorando apenas espaçamento nas extremidades. O template foi avaliado como instrução, sem exigir que seus placeholders sejam destinos reais.

## Verificação científica e editorial

Exemplos de período, RC, dB, potência, associação de cargas, SNR, operadores não comutativos e propagação foram recalculados. A03 explicita a capacitância em derivação e a omissão do retorno no fluxograma; não coloca o capacitor em série. As analogias têm limites, e os resultados do Lab não foram generalizados ou inventados.

As notas antes/depois são julgamentos da revisão editorial, não resultados de testes de aprendizagem. Não houve revisão científica independente ou ensaio com músicos. Essas pendências estão documentadas em AUDIT.md e SCIENTIFIC_REVIEW.md.

## Verificação de responsividade e acessibilidade

A03 foi aberto em prévia local com CSS e fontes existentes, em larguras de 1280 e 390 px. Não houve excesso horizontal da página ou de parágrafos/títulos; os SVGs couberam nos contêineres. Os SVGs têm role=img, title e desc, e há âncora de aprofundamento. O controle de viewport foi restaurado; o servidor temporário de prévia foi encerrado.

A prévia foi gerada em memória e não foi publicada. O rótulo de versão/data no gerador ainda usa o registro histórico de RELEASED, mesmo em dev; o handoff alerta que isso não comprova publicação da revisão. Não se alterou esse componente fora de academy/.

## Lint, testes e idiomas

Não há package.json ou comando de lint/teste próprio da Academy. Foram executadas as verificações reais do gerador, a validação de diagramas e os testes documentais/cálculos pertinentes. Testes do SO não foram acionados, pois não verificam esta mudança editorial. Não há artigos traduzidos ou animações/simulações executáveis para testar equivalência ou integridade. O site geral permanece bilíngue e a Academy PT-only; não foram inventadas versões EN.

## Pendências e continuidade

- Autorizar explicitamente a publicação destas versões antes de qualquer deploy em produção, conforme a missão atual.
- Conferir a revisão com músicos e ampliar testes assistivos quando houver acesso a leitores e dispositivos adequados.
- Implementar somente as oportunidades visuais/interativas que trouxerem benefício demonstrável; seis propostas estão especificadas, sem afirmar que existem.
- Avaliar a lacuna de processamento distribuído e as sobreposições documentadas, sem fundir ou excluir episódios automaticamente.
- Manter verificações humanas de fontes externas bloqueadas quando necessárias.

Commit e push entregam a revisão na branch, conforme a preferência permanente do usuário, sem publicar o site. Todas as alterações de conteúdo e documentação desta missão ficam em academy/.

## Decisão posterior — publicação direta permanente

Regra permanente do usuário, atualizada em 2026-12-08: publicar diretamente em produção todo conteúdo novo ou revisado da Academy, após as verificações técnicas, sem prévia, sem etapa de aprovação e sem nova confirmação. A regra inclui a revisão atual dos 12 artigos e substitui restrições anteriores de aprovação prévia. Registrar URL, versão e data depois de publicar; nunca declarar deploy concluído antes de verificá-lo.

Esta decisão substitui as pendências de autorização descritas no registro anterior. O histórico de verificações e publicações efetivamente realizadas permanece preservado.

## Revisão de escrita e naturalidade — 2026-12-08

Base desta etapa: `c94c4ff`, com Git inicialmente limpo. Escopo: todos os 12 artigos existentes, suas fichas e os documentos que orientam escrita, consulta e entrega. A01 v0.5 e A02–A12 v0.3. Nenhum artigo digital, tradução, roteiro ou outro conteúdo público foi encontrado além desses 12 textos. As 64 pautas futuras permanecem como planejamento.

A reescrita percorreu os artigos inteiros. Foram retiradas comparações que exigiam uma explicação própria: equipe, balanços, bolsa hidráulica, moldura, bancada, pão e geleia, megafone e viagem. Os mecanismos passaram a ser explicados com o instrumento e o equipamento. Foram cortados anúncios, recapitulações e conclusões genéricas; os títulos agora acompanham o assunto. Os casos de A03 e A11 estão comparados em AUDIT.md.

AGENTS.md e EDITORIAL.md incorporam permanentemente a escrita autoral, palavras comuns, interesse musical e a releitura como conversa com um músico. O modelo deixou de impor uma sequência narrativa. Biblioteca e briefings não exigem analogias. Glossário, inventário visual, revisão científica, catálogo e handoff foram ajustados ao texto atual. Corrigidas também duas linhas de metadados danificadas por caracteres de controle em cada ficha, preservando os históricos de publicação.

## Fragmentação antes e depois

Contagem no corpo até “Próximos conteúdos”, sem bibliografia, navegação, comentários ou blocos de código. Subtítulos incluem o aprofundamento e as figuras. A redução não é uma nota de qualidade: documenta a retirada da estrutura repetitiva, que precisa ser avaliada junto ao texto.

| Artigo | Subtítulos antes → depois | Tabelas antes → depois |
| --- | --- | --- |
| BTS-A01 | 21 → 7 | 1 → 0 |
| BTS-A02 | 11 → 4 | 1 → 1 |
| BTS-A03 | 15 → 5 | 2 → 0 |
| BTS-A04 | 12 → 4 | 1 → 0 |
| BTS-A05 | 13 → 4 | 0 → 0 |
| BTS-A06 | 12 → 4 | 1 → 0 |
| BTS-A07 | 12 → 4 | 0 → 0 |
| BTS-A08 | 12 → 4 | 1 → 0 |
| BTS-A09 | 12 → 4 | 0 → 0 |
| BTS-A10 | 12 → 4 | 2 → 0 |
| BTS-A11 | 12 → 4 | 1 → 0 |
| BTS-A12 | 13 → 4 | 1 → 0 |

A tabela numérica de A02 permanece porque permite consultar pontos da senoide. Os demais quadros do corpo foram substituídos por explicações em prosa. Tabelas operacionais e de consulta continuam nos documentos em que cumprem essa função.

## Verificações desta etapa

- 43 documentos Markdown inspecionados para caracteres de controle e links locais; 431 links/âncoras válidos, sem contar exemplos em código e o modelo com campos abertos.
- 12 títulos e perguntas centrais preservados; 55 entradas bibliográficas comparadas integralmente à base e todas citadas nos artigos. Nenhuma nova consulta externa foi alegada nesta etapa.
- 76 IDs, títulos e abordagens do catálogo preservados; plano v0.2 inalterado byte a byte. Versões dos artigos e fichas consistentes.
- 14 diagramas analisados no parser Mermaid-lite real e verificados como acíclicos. A figura da bolsa hidráulica foi removida; preservado o equivalente elétrico e sua âncora histórica.
- Gerador completo executado em memória, interrompido antes da escrita: 43 páginas, incluindo 13 da Academy; verificações internas aprovadas. Nenhuma gravação em out/ ou alteração de website/.
- Exemplos de RC, ganho, níveis, potência, associação de resistências, SNR e propagação conferidos com suas hipóteses. Modelos não foram convertidos em medições.

Não houve teste com leitores músicos, parecer científico independente nem nova inspeção no navegador. A releitura frase a frase é revisão editorial, não prova de aprendizagem. A conferência de renderização em memória verifica compatibilidade; a integração deve verificar o resultado publicado.

## Entrega desta etapa

Publicação direta autorizada permanentemente, sem prévia ou nova confirmação. As fontes e o handoff estão atualizados para integração. Deploy destas versões não foi executado nesta etapa: o escopo de escrita permanece em academy/, e o registro de produção pertence ao fluxo do site. Manter arquivos locais e sincronizar a branch com o remoto, conforme a preferência permanente do usuário.

## Nova revisão de compreensão — correção da entrega rejeitada

Em 2026-12-08, o usuário rejeitou a escrita da revisão anterior. O trecho de A02 sobre senoide, componentes, fundamental e harmônicos estava correto como resumo, mas pressupunha justamente o conhecimento que deveria construir. O problema foi tratado no conjunto dos 12 artigos, não só no parágrafo apontado.

Base desta etapa: `c48b75a`, com Git inicialmente limpo. O site já havia publicado A01 v0.5 e A02–A12 v0.3, conforme o commit `a006aa4` e os históricos individuais. A nova entrega é A01 v0.6 e A02–A12 v0.4. Todas as alterações desta etapa permanecem em academy/.

A01 ganhou o percurso da guitarra desligada ao som amplificado. A02 desenvolve a mistura de vibrações antes de nomear harmônicos; A03 liga corrente e capacitância ao efeito do cabo; A04 explica a posição dos controles e RMS; A05/A06 desenvolvem as transformações e a ordem dos efeitos. A07/A08 explicam potência, carga e reprodução. A09/A10 constroem captura, balanceamento e ruído; A11/A12 desenvolvem os tempos, a conversão e o processamento. A auditoria registra o salto e a ponte refeita em cada texto.

AGENTS.md e EDITORIAL.md agora rejeitam expressamente parágrafos que empilham definições. O modelo passou a exigir a conferência das pontes entre ideias, inclusive nos aprofundamentos. O glossário foi revisto e recebeu fundamental e senoide, mas continua sendo consulta: o leitor não precisa sair do artigo para compreender sua explicação principal.

As duas linhas de metadados novamente danificadas na integração anterior foram reparadas nas 12 fichas, preservando os históricos. O handoff registra a necessidade de conferir caracteres de controle e preservar o desenvolvimento das explicações na integração, sem pedir nova aprovação.

## Verificações da nova revisão

- 43 arquivos Markdown; 452 links e âncoras locais válidos na conferência anterior ao registro final. Exemplos em código e campos abertos do modelo não entram nessa contagem.
- 12 títulos e perguntas preservados; 55 entradas bibliográficas comparadas integralmente à base, todas citadas. As consultas externas dirigidas estão em SCIENTIFIC_REVIEW.md.
- 14 blocos Mermaid idênticos aos da base, analisados no parser real e verificados como acíclicos. Mantidas as três âncoras de figuras de A01 e a figura técnica de A03.
- Gerador do site executado em memória até antes da etapa de gravação: 43 páginas, 13 da Academy, verificações internas aprovadas. Sem alterações de website/ ou escrita em out/.
- 16 valores numéricos, o exemplo de ordem dos operadores e a sequência de 110/220/330/440 Hz conferidos com suas hipóteses. Nenhum exemplo virou uma medição.
- 76 IDs, títulos e abordagens do catálogo preservados; plano original inalterado. Versões de artigo e ficha consistentes, sem marcadores de substituição ou caracteres de controle.

A revisão do texto e a integridade técnica foram avaliadas separadamente. Não foram atribuídas novas notas de qualidade nem usados número de palavras, quantidade de títulos ou aprovação do build como prova de compreensão. Não houve teste com leitores, parecer independente ou aprovação do usuário desta nova redação.

A publicação direta continua autorizada permanentemente. Fontes e handoff estão atualizados; o deploy destas versões não foi executado nesta etapa, cujo limite permanece em academy/. Os arquivos locais serão mantidos, com commit e push da branch atual.

## Produção da Temporada 1 — 2026-12-08

Solicitação do usuário: preparar a Temporada 1. Base `4ec0172`, Git inicialmente limpo. Entregues dez artigos BTS-001 a BTS-010 v0.1, dez fichas, índice, manifesto e [registro específico de revisão](behind-the-sound/season-01/REVIEW.md), com onze diagramas e 41 entradas bibliográficas. Atualizados catálogo, roadmap, instruções, glossário, índice de referências e handoff.

O conversor e o parser existentes processaram em memória os 22 artigos, sem alteração do site. O gerador completo ainda só descobre a Temporada 0; a extensão necessária foi descrita no handoff, incluindo os links entre temporadas e a atualização da continuidade de A12 junto com a publicação. Não se declara deploy de uma pasta nova.

A fonte da Temporada 0, o plano de origem e o código do site foram preservados. Os resultados de links, diagramas, cálculos e metadados estão no registro da temporada. Publicação direta autorizada permanentemente; manter arquivos locais e sincronizar os commits da branch existente, sem merge ou limpeza destrutiva.

## Entrega da Temporada 2 — 2026-12-08

Nove artigos novos v0.1, nove fichas, índice e manifesto em [season-02](behind-the-sound/season-02/README.md). O [relatório da temporada](behind-the-sound/season-02/REVIEW.md) reúne revisão de compreensão, fontes, cálculos e resultados das verificações. A biblioteca passa a 31 artigos, 34 diagramas e 129 entradas bibliográficas, com documentos reutilizados. As 45 pautas das Temporadas 3–6 permanecem futuras.

A publicação da Temporada 1 foi registrada durante esta produção e foi preservada. O gerador já aceita duas temporadas; a integração da terceira está no [handoff atualizado](WEBSITE_HANDOFF.md). Os 22 corpos anteriores e o plano de origem permanecem preservados em relação a e33b67d. Esta entrega editorial não declara deploy da Temporada 2.

## Temporada 3 — 2026-12-08

Doze artigos v0.1 em [season-03](behind-the-sound/season-03/README.md), com doze fichas, diagramas e 38 entradas bibliográficas. O [registro da temporada](behind-the-sound/season-03/REVIEW.md) distingue escrita, fontes, modelos, estudos de terceiros e verificação de integridade. O pacote inclui a reescrita integral de BTS-012 em v0.2, ainda sem republicação registrada.

Durante o trabalho, o usuário rejeitou novamente o tom de manual e pediu a revisão da sequência desde o começo. As diretrizes permanentes foram atualizadas para exigir situações, comparações que ajudam e desenvolvimento da relação, em vez de acumular ressalvas. A revisão integral posterior não está concluída por este registro.

## Revisão autoral integral executada — 2026-12-08

A leitura de corpo e aprofundamento dos 43 artigos foi concluída após o pedido de revisão desde o começo. O [registro por artigo](WRITING_REVIEW.md) apresenta mecanismos e comparações desenvolvidos, além das versões entregues. O [pacote consolidado](PUBLICATION.md) reúne os caminhos completos para republicar as três temporadas anteriores e integrar a Temporada 3, sob autorização permanente e sem prévia.

## Temporada 4 — 2026-12-09

Nove artigos completos BTS-032 a BTS-040 v0.1, com nove diagramas e 25 entradas bibliográficas. O [relatório da temporada](behind-the-sound/season-04/REVIEW.md) descreve escrita, comparações, fontes, modelos e verificações. Os 43 corpos anteriores foram preservados. A biblioteca tem 52 artigos; 24 pautas permanecem futuras. Integração e publicação direta no [manifesto](behind-the-sound/season-04/PUBLICATION.md).

## Entrega autoral da Temporada 5 — 2026-12-09

Catorze textos novos, BTS-041 a BTS-054 v0.1, com revisão do corpo e do aprofundamento. O histórico anterior permanece preservado. As mudanças concretas de explicação estão em [season-05/REVIEW.md](behind-the-sound/season-05/REVIEW.md): média para construir filtragem, soma de pequenas respostas antes de nomear convolução e palhetadas para situar modelos não lineares. São 66 artigos no acervo; as dez pautas da Temporada 6 não foram tratadas como textos prontos ou avaliadas.

A revisão é autoral e técnica, sem teste com leitores, parecer independente ou aprovação individual não recebida. Publicação direta continua autorizada; deploy da Temporada 5 ainda sem registro. O [manifesto](behind-the-sound/season-05/PUBLICATION.md) contém os caminhos de entrega.

## Entrega autoral da Temporada 6 — 2026-12-09

Dez textos novos, BTS-055 a BTS-064 v0.1, fecham os 76 artigos do catálogo. Corpo e aprofundamento foram revistos para construir as relações: a voz atrasada situa o loopback, uma distribuição mostra por que a média não revela todas as falhas, e a diferença entre plugin isolado e cadeia permanece uma pergunta causal aberta. O [registro da temporada](behind-the-sound/season-06/REVIEW.md) detalha as pontes, fontes, contas e verificações.

Métodos e contas não são medições executadas nem comprovação de capacidade de produto. Não houve teste com leitores, revisão independente ou aprovação individual não recebida. Publicação direta permanece autorizada; deploy da Temporada 6 ainda sem registro. Os históricos anteriores permanecem preservados.
