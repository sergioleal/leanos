# Entrega de conteúdo para o site

**Destino:** [inscenity.dev](https://inscenity.dev/). **Atualização:** 2026-12-08. **Manutenção:** Academy.

**Entrega atual:** Temporada 2 completa, BTS-011 a BTS-019 em v0.1, pronta para integração e publicação. Temporadas 0 e 1 já têm publicação registrada. A Temporada 2 foi integrada e publicada em produção em 2026-12-08; BTS-010 e o índice da Temporada 1 passaram a apontar para ela.

**Publicar diretamente em produção após as verificações técnicas, sem prévia, sem etapa de aprovação e sem nova confirmação.** Autorização permanente do usuário, abrangendo conteúdos novos e revisados da Academy. Registrar versão, URL e data somente após verificar a publicação real.

A apresentação e a implementação pertencem à equipe do site. Este documento especifica conteúdo, navegação e integração, sem dicas de identidade visual. As fontes continuam em Markdown na Academy.

## Fontes da entrega atual

| Material | Arquivo |
| --- | --- |
| Sequência dos nove artigos | [season-02/README.md](behind-the-sound/season-02/README.md) |
| Manifesto com todos os caminhos completos | [season-02/PUBLICATION.md](behind-the-sound/season-02/PUBLICATION.md) |
| Pesquisa, revisão e verificações | [season-02/REVIEW.md](behind-the-sound/season-02/REVIEW.md) |
| Textos integrais | article.md nas pastas BTS-011 a BTS-019 de season-02 |
| Metadados, resumo e histórico | publication.md em cada pasta de artigo |
| Catálogo, autorização e vocabulário | [CATALOG.md](CATALOG.md), [ROADMAP.md](ROADMAP.md) e [GLOSSARY.md](GLOSSARY.md) |

Sede local: `C:\tmp\apps\Raspberry Pi 500\os\academy`.

Manifesto: `C:\tmp\apps\Raspberry Pi 500\os\academy\behind-the-sound\season-02\PUBLICATION.md`.

Iniciativa / série: Inscenity Academy / Behind the Sound. Idioma: português brasileiro. Não atribuir autoria pessoal, revisão independente ou aprovação individual não registrada. Data de atualização da fonte não substitui data de publicação.

## Integração da terceira temporada

A inspeção atual de website/scripts/site-build.mjs confirma as Temporadas 0 e 1 na lista de geração, conforme integração e33b67d. Ainda falta acrescentar season-02. A Academy não alterou o código do site, por seu limite de trabalho em academy/.

Incluir a nova temporada na descoberta, nos índices, rotas e mecanismos de navegação e registro já usados pelo site. Preservar as 22 páginas existentes, suas URLs e versões. A lista resultante terá 31 artigos; não criar páginas vazias para Temporadas 3–6.

Rotas propostas:

- `/academy/behind-the-sound/temporada-2/`
- `/academy/behind-the-sound/temporada-2/bts-011/` até `/academy/behind-the-sound/temporada-2/bts-019/`.

Resolver links relativos pelo arquivo de destino, cobrindo as três temporadas e seus índices. BTS-011 aponta para BTS-010 e para a figura do mapa mestre de BTS-001; os demais textos retomam conceitos da Temporada 1. Preservar fragmentos como `#referências`, `#r1` e `#figura-1--mapa-mestre-digital`. Nenhum link público deve conter .md, caminho local ou destino operacional.

O verificador da Academy fornece um mapa de destinos da terceira temporada em memória. Isso testa o conversor e o parser existentes; não acrescenta season-02 ao gerador nem equivale a deploy. A integração real precisa ser verificada no fluxo do site.

## Continuidade entre temporadas

BTS-011 já tem BTS-010 como leitura anterior. Junto com a entrada das páginas novas, atualizar a fonte de continuidade de BTS-010 e o índice da Temporada 1: retirar o aviso de que os transportes ainda estão planejados e ligar “Como funciona o áudio USB?” à página nova. Registrar a mudança de navegação no histórico da ficha, preservando a redação e os registros publicados. A Academy manteve essas fontes anteriores nesta entrega para evitar uma troca incompleta antes da integração.

A continuidade A12 → BTS-001 já foi integrada na publicação da Temporada 1 e deve ser preservada. No fim de BTS-019, a Temporada 3 permanece anunciada como futura, sem link para BTS-020 inexistente.

## Integridade dos textos

Publicar os nove artigos integralmente. Não resumir, regenerar ou comprimir explicações. As relações e os exemplos são parte do conteúdo, não preenchimento que possa ser substituído por definições curtas. Preservar títulos, perguntas, ressalvas, equações, unidades, legendas, referências e aprofundamentos. Não impor uma estrutura narrativa uniforme aos textos.

Não publicar comentários internos, fichas, manifesto, auditorias ou este handoff no corpo dos artigos. Usar o índice como fonte da ordem e da introdução, excluindo seus avisos operacionais.

A temporada tem nove diagramas Mermaid, um por artigo. Com os 25 anteriores, são 34 diagramas. Os ramos de BTS-018 representam alternativas e posições distintas, não um aparelho com todas as tecnologias em paralelo. As legendas explicam o recorte de cada figura, inclusive o significado das setas de clock e de controle.

O conversor existente aceita H1–H3, parágrafos, tabelas, listas simples e fluxogramas TD acíclicos. As fontes usam esse subconjunto. Não omitir os aprofundamentos por ausência de seções expansíveis.

Há 33 entradas bibliográficas novas, com documentos reutilizados; 129 nas três temporadas. Não são 129 estudos independentes. Os exemplos de contagem, bytes, relógios e tempo de transmissão são cálculos, sem medições próprias ou simulação de protocolo. Não transformar valores hipotéticos de BTS-019 em resultados de USB, Ethernet ou de uma interface real. A comparação de BTS-018 é arquitetural, sem ranking de produtos.

## Conferência e publicação

1. Sincronizar a branch preservando alterações locais existentes.
2. Incluir season-02 no gerador e nos índices; resolver links e atualizar a continuidade de BTS-010 junto com as novas rotas.
3. Executar as verificações do site e conferir texto integral, contas, SVG, referências, âncoras e navegação dos 31 artigos. Preservar idioma, canonical e registros anteriores; não criar traduções inexistentes.
4. Publicar diretamente em produção, sem prévia ou confirmação adicional.
5. Verificar as nove páginas e o índice no endereço público; registrar versão 0.1, URL e data efetiva nas fichas, no manifesto, catálogo, roadmap e registro do site.
6. Fazer commit e push das alterações pertinentes, mantendo arquivos e branch locais sincronizados com o remoto.

Preservar a estrutura das tabelas ao atualizar registros. Uma integração anterior introduziu U+0001; conferir que os documentos não contenham controles além de tabulação e quebras de linha. Não declarar publicação apenas porque o build ou o commit terminou.

## Entregas anteriores e histórico

[Temporada 0: manifesto](behind-the-sound/season-00/PUBLICATION.md) · [Temporada 1: manifesto](behind-the-sound/season-01/PUBLICATION.md).

A01 v0.6, A02–A12 v0.4 e BTS-001–BTS-010 v0.1 têm publicação registrada em 2026-12-08. Não rebaixar essas versões. Os históricos das fichas preservam as publicações anteriores.

| Data | Alteração |
| --- | --- |
| 2026-12-08 | Entrega inicial do piloto e expansão para a Temporada 0. |
| 2026-12-08 | Entrega da Temporada 1; integração e publicação registradas posteriormente em e33b67d. |
| 2026-12-08 | Entrega da Temporada 2, nove artigos e requisitos para a terceira temporada, preservando o site já integrado. |
