# Entrega de conteúdo para o site

**Destino:** [inscenity.dev](https://inscenity.dev/).  
**Atualização:** 2026-12-08. **Manutenção:** Academy.  
**Entrega atual:** Temporada 1 completa, BTS-001 a BTS-010 em v0.1, com fontes, fichas e manifesto. A Temporada 0 já tem publicação registrada em BTS-A01 v0.6 e BTS-A02–A12 v0.4. A Temporada 1 (BTS-001 a BTS-010 v0.1) foi integrada e publicada em produção em 2026-12-08, com a continuidade de BTS-A12 apontando para BTS-001.

**Publicação direta autorizada:** publicar os conteúdos novos e revisados da Academy após as verificações técnicas, sem prévia, sem etapa de aprovação e sem nova confirmação. A autorização é permanente e abrange a Temporada 1 solicitada pelo usuário. Registrar URL, versão e data somente depois de publicar e verificar.

A apresentação e a implementação pertencem à equipe do site. Este documento especifica conteúdo, navegação e requisitos de integração; não oferece orientação de identidade visual. As fontes editoriais permanecem em Markdown na Academy.

## Fontes da entrega atual

| Material | Arquivo |
| --- | --- |
| Sequência dos dez artigos | [season-01/README.md](behind-the-sound/season-01/README.md) |
| Manifesto com caminhos completos | [season-01/PUBLICATION.md](behind-the-sound/season-01/PUBLICATION.md) |
| Pesquisa, revisão e verificações | [season-01/REVIEW.md](behind-the-sound/season-01/REVIEW.md) |
| Texto público | `behind-the-sound/season-01/BTS-001/article.md` até `BTS-010/article.md` |
| Fichas operacionais | `publication.md` na pasta de cada artigo |
| Catálogo e autorizações | [CATALOG.md](CATALOG.md) e [ROADMAP.md](ROADMAP.md) |
| Vocabulário cumulativo | [GLOSSARY.md](GLOSSARY.md) |

Sede local: `C:\tmp\apps\Raspberry Pi 500\os\academy`.

Manifesto atual: `C:\tmp\apps\Raspberry Pi 500\os\academy\behind-the-sound\season-01\PUBLICATION.md`.

Os nomes permanecem Inscenity Academy / Behind the Sound. Idioma: português brasileiro. Não atribuir autoria pessoal, aprovação individual ou data de publicação sem registro. Datas de atualização das fontes não substituem datas de publicação.

## Extensão necessária do gerador

A inspeção de `website/scripts/site-build.mjs` encontrou a descoberta limitada a `season-00`, ao padrão de IDs `BTS-Axx` e à rota `temporada-0`. Apenas criar a pasta da Temporada 1 não a publica. A Academy não alterou esse código por seu limite de trabalho em academy/.

Na integração, incluir as duas temporadas e resolver links relativos por seus arquivos de destino. A nova temporada usa IDs `BTS-001` a `BTS-010` e contém links para a base analógica, inclusive âncoras de figuras. Preservar as URLs e o histórico da Temporada 0.

Rotas propostas para a nova entrega:

- `/academy/behind-the-sound/temporada-1/`
- `/academy/behind-the-sound/temporada-1/bts-001/` até `/academy/behind-the-sound/temporada-1/bts-010/`

Mapear `../BTS-xxx/article.md`, `../../season-00/BTS-Axx/article.md` e os índices Markdown para suas páginas públicas. Preservar fragmentos de âncora, como `#referências`, `#r1` e `#figura-1--mapa-mestre-digital`. Não deixar URLs terminadas em `.md` nem caminhos locais no conteúdo publicado.

A geração da Temporada 1 precisa aparecer nos índices e na navegação pública. Incluir seus artigos no registro de publicação e nos mecanismos de descoberta já usados pelo site, mantendo português, canonical e a ausência de traduções que não foram produzidas. Não criar páginas vazias para Temporadas 2–6.

## Continuidade entre temporadas

BTS-001 já aponta para BTS-A12 como leitura anterior. Na entrada efetiva da Temporada 1, atualizar também a fonte de continuidade de BTS-A12: retirar a afirmação de que BTS-001 ainda não está disponível e ligar **O fluxo completo de uma gravação** à nova página. Registrar a mudança de navegação e sua versão na ficha de A12, sem reescrever seu corpo.

A Academy preservou o artigo publicado de A12 nesta entrega para que o gerador atual continue processando a Temporada 0 até a extensão dos links. Fazer essa atualização junto com as novas rotas evita publicar um destino ainda ausente. Atualizar os índices da Temporada 0 quando necessário, mantendo os registros históricos.

## Integridade dos textos

Publicar os dez artigos integralmente. A redação segue a correção solicitada pelo usuário: desenvolver as relações e os exemplos antes de depender de termos técnicos. Não resumir, regenerar com IA ou comprimir as explicações. Não reorganizá-las num molde narrativo comum. Não reinserir a redação anterior rejeitada da Temporada 0.

Preservar perguntas, títulos, ressalvas, fórmulas, unidades, exemplos, legendas e referências. O corpo não deve conter fichas operacionais, comentários internos, auditorias ou este handoff. O índice da temporada é fonte de sequência e descrição; não publicar seus avisos operacionais como parte da introdução pública.

Há onze diagramas na Temporada 1: dois em BTS-001 e um em cada outro artigo. Junto dos catorze da Temporada 0, são 25 diagramas. A primeira figura de BTS-001 é o mapa mestre digital. A segunda compara alternativas de monitoração local; não é uma ligação simultânea obrigatória. Em BTS-003, setas tracejadas representam referência de clock. Cada legenda determina o significado do desenho.

Todos os diagramas são Mermaid editável. O conversor existente aceita H1–H3, parágrafos, tabelas, listas simples e fluxogramas TD acíclicos; as fontes foram mantidas nesse subconjunto. Não omitir o aprofundamento por falta de seções expansíveis.

As 41 entradas bibliográficas da nova temporada incluem fontes reutilizadas. Não são 41 medições ou descobertas independentes. As contas de bloco, dados, aliasing, quantização, ganho e deriva são exemplos calculados. Não acrescentar benchmarks, recomendações de produtos ou promessas sobre latência e qualidade.

## Conferência e publicação

1. Sincronizar a branch com a entrega editorial preservando alterações locais existentes.
2. Integrar a nova temporada, resolver links e atualizar a continuidade de A12 junto com as rotas.
3. Executar as verificações do site e conferir texto integral, fórmulas, diagramas, referências, índices, navegação e âncoras dos 22 artigos.
4. Publicar diretamente em produção, sem prévia ou confirmação adicional.
5. Verificar as novas páginas no endereço público e registrar versão, URL e data efetiva no registro do site, nas fichas, catálogo e roadmap.
6. Fazer commit e push das alterações pertinentes, mantendo os arquivos locais e a branch sincronizada.

Na atualização das fichas, manter a estrutura das tabelas. Integrações anteriores introduziram U+0001 ao substituir campos; conferir que nenhum documento contém caracteres de controle além de tabulação e quebras de linha. Não substituir um histórico de publicação por uma promessa de deploy.

## Fontes e histórico da Temporada 0

[Índice](behind-the-sound/season-00/README.md) · [Manifesto e publicações](behind-the-sound/season-00/PUBLICATION.md) · [Revisões anteriores](REVIEW.md).

As versões publicadas e suas datas permanecem nas fichas e no registro do site. A publicação da Temporada 1 não deve rebaixar ou republicar redações antigas da base analógica.

## Histórico

| Data | Alteração |
| --- | --- |
| 2026-12-08 | Entrega inicial do piloto, com escopo limitado à transferência de conteúdo. |
| 2026-12-08 | Generalização para os 12 artigos da Temporada 0, com manifesto e fichas individuais. |
| 2026-12-08 | Generalização do handoff para as Temporadas 0 e 1, com dez novos artigos, links entre temporadas e requisitos concretos do gerador. |
