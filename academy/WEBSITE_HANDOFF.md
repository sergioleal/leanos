# Entrega de conteúdo para o site

**Destino:** [inscenity.dev](https://inscenity.dev/). **Atualização:** 2026-12-09. **Manutenção:** Academy.

**Pacote atual:** Temporada 4 completa, nove artigos BTS-032 a BTS-040 em v0.1. Os 43 corpos anteriores foram preservados. Deploy da nova temporada ainda sem registro.

**Publicar diretamente em produção depois das verificações, sem prévia, etapa de aprovação ou nova confirmação.** Autorização permanente do usuário. Registrar versão, URL e data somente após verificar a publicação real.

A apresentação e a implementação pertencem à equipe do site. Este documento trata de conteúdo, navegação e integração, sem dicas visuais.

## Fontes de entrada

| Material | Arquivo |
| --- | --- |
| Caminhos completos dos nove artigos e fichas | [season-04/PUBLICATION.md](behind-the-sound/season-04/PUBLICATION.md) |
| Ordem, perguntas e introdução | [season-04/README.md](behind-the-sound/season-04/README.md) |
| Pesquisa, revisão e verificações | [season-04/REVIEW.md](behind-the-sound/season-04/REVIEW.md) |
| Inventário das 52 fontes existentes | [PUBLICATION.md](PUBLICATION.md) |
| Estados e autorizações | [CATALOG.md](CATALOG.md) e [ROADMAP.md](ROADMAP.md) |
| Revisão autoral anterior | [WRITING_REVIEW.md](WRITING_REVIEW.md) |

Sede local: `C:\tmp\apps\Raspberry Pi 500\os\academy`.

Manifesto da entrega: `C:\tmp\apps\Raspberry Pi 500\os\academy\behind-the-sound\season-04\PUBLICATION.md`.

Handoff: `C:\tmp\apps\Raspberry Pi 500\os\academy\WEBSITE_HANDOFF.md`.

Iniciativa e série: Inscenity Academy / Behind the Sound. Idioma: português brasileiro. Não atribuir autoria pessoal, aprovação individual ou teste com leitores não registrado.

## Integração de season-04

O gerador inspecionado em website/scripts/site-build.mjs enumera season-00 a season-03. Acrescentar season-04 à descoberta, índices, navegação e registro já usados pelo site. Manter as rotas anteriores e resolver links pelo arquivo de destino, incluindo as cinco temporadas e suas âncoras.

Rotas propostas:

- `/academy/behind-the-sound/temporada-4/`
- `/academy/behind-the-sound/temporada-4/bts-032/` até `/academy/behind-the-sound/temporada-4/bts-040/`.

BTS-032 aponta para BTS-031 e para o mapa mestre digital de BTS-001. Preservar fragmentos como #referências, #r1 e #figura-1--mapa-mestre-digital. Não deixar .md, caminhos locais ou links operacionais nas páginas públicas.

Atualizar a fonte de continuidade de BTS-031 e o índice da Temporada 3 junto das novas rotas, ligando “Como um computador processa áudio?” e retirando o aviso de indisponibilidade. Registrar a alteração na ficha e no histórico sem reescrever outros trechos. A Academy preservou essas fontes nesta entrega para manter a integração coordenada.

BTS-040 anuncia a Temporada 5 como futura, sem link para BTS-041 inexistente. Não criar páginas para as 24 pautas ainda planejadas.

## Estado anterior e preservação

Os registros locais confirmam as quatro temporadas anteriores nas versões das fichas. Durante esta produção, 21660d8 registrou a publicação da Temporada 3 em 2026-12-09, e 26dfdd9 atualizou seu manifesto. A continuidade BTS-019 → BTS-020 já foi integrada e deve permanecer. Essa publicação não é atribuída à etapa editorial da Temporada 4.

Preservar as publicações e os históricos existentes. Não rebaixar redações para versões anteriores ou substituir o registro de uma publicação por uma promessa. As 43 páginas anteriores devem permanecer nas versões publicadas; a entrega atual acrescenta as nove da Temporada 4.

## Texto integral e recursos

Publicar os nove textos integralmente. Situações, comparações e pontes de compreensão fazem parte do conteúdo: não resumir, regenerar ou converter a explicação numa lista de siglas. Preservar perguntas, aprofundamentos, equações, unidades, hipóteses, exemplos, legendas e referências.

São nove diagramas Mermaid e 25 entradas bibliográficas novas. Nas cinco temporadas, 55 diagramas e 192 entradas, com documentos reutilizados. Os diagramas são conceituais. O modelo de CPU, as duas coleções de mesma média e o grafo de execução usam números hipotéticos; não são resultados de hardware ou do Lab.

DSP, GPU, FPGA, ARM e x86 são comparados por funções e condições, sem ranking de produtos. O grafo de dependências não garante paralelização automática num host. As distinções entre tempo de execução, latência e estabilidade precisam permanecer na publicação.

As fontes usam H1–H3, parágrafos, tabelas e fluxogramas TD acíclicos, no subconjunto do conversor existente. Fichas, manifestos, relatórios e comentários internos não entram no corpo público. Usar o índice como fonte de sequência e introdução, excluindo seus avisos operacionais.

## Verificação e publicação direta

1. Sincronizar a branch preservando alterações existentes.
2. Incluir season-04 no gerador e nos índices; resolver links e atualizar a continuidade de BTS-031 junto das novas páginas.
3. Executar as verificações do site e conferir texto, SVG, referências, âncoras e navegação. Preservar idioma e canonical; não criar traduções inexistentes.
4. Publicar diretamente em produção, sem prévia ou confirmação adicional.
5. Verificar as nove páginas, o índice e a navegação entre temporadas no endereço público. Registrar versão, URL e data efetiva nas fichas, manifestos, catálogo, roadmap e registro do site.
6. Fazer commit e push das alterações pertinentes, mantendo arquivos e branch locais sincronizados.

A verificação editorial usa o conversor e o parser existentes em memória com um mapa de destinos para cinco temporadas. Não altera o gerador nem escreve em out/. Isso não equivale a deploy ou inspeção visual em navegador. Preservar tabelas e conferir codificação e controles indevidos ao atualizar registros.

## Histórico da entrega

A revisão autoral dos 43 textos anteriores foi entregue em 2cfadee, com seus registros preservados. O pacote de 2026-12-09 acrescenta a Temporada 4 e substitui o handoff anterior como instrução corrente. Históricos detalhados permanecem nos manifestos de [Temporada 0](behind-the-sound/season-00/PUBLICATION.md), [Temporada 1](behind-the-sound/season-01/PUBLICATION.md), [Temporada 2](behind-the-sound/season-02/PUBLICATION.md) e [Temporada 3](behind-the-sound/season-03/PUBLICATION.md).
