# Entrega de conteúdo para o site

**Destino:** [inscenity.dev](https://inscenity.dev/). **Atualização:** 2026-12-09. **Manutenção:** Academy.

**Pacote atual:** Temporada 5 completa, catorze artigos BTS-041 a BTS-054 v0.1. As 52 fontes anteriores e seus históricos foram preservados. Deploy da nova temporada sem registro.

**Publicar diretamente em produção depois das verificações, sem prévia, etapa de aprovação ou nova confirmação.** Autorização permanente do usuário. Registrar versão, URL e data somente após verificar a publicação real.

Apresentação e implementação pertencem à equipe do site. Este documento trata de conteúdo, metadados, navegação e integração, sem dicas visuais.

## Arquivos de entrada

- Instruções de integração: `C:\tmp\apps\Raspberry Pi 500\os\academy\WEBSITE_HANDOFF.md`.
- Caminhos dos catorze artigos e fichas: `C:\tmp\apps\Raspberry Pi 500\os\academy\behind-the-sound\season-05\PUBLICATION.md`.
- Ordem, perguntas e introdução: `C:\tmp\apps\Raspberry Pi 500\os\academy\behind-the-sound\season-05\README.md`.
- Pesquisa, revisão e verificações: `C:\tmp\apps\Raspberry Pi 500\os\academy\behind-the-sound\season-05\REVIEW.md`.
- Inventário dos 66 textos e fichas: `C:\tmp\apps\Raspberry Pi 500\os\academy\PUBLICATION.md`.
- Estados editoriais: `C:\tmp\apps\Raspberry Pi 500\os\academy\CATALOG.md`.
- Autorizações e histórico: `C:\tmp\apps\Raspberry Pi 500\os\academy\ROADMAP.md`.

Iniciativa: Inscenity Academy. Série: Behind the Sound. Temporada: 5 — O mundo dos plugins. Idioma: pt-BR. Versão nova: 0.1 para cada ID. As fichas contêm título, pergunta, resumo, dependências e estado de publicação; não atribuir autoria pessoal ou parecer independente inexistentes.

## Integração de season-05

O gerador inspecionado em website/scripts/site-build.mjs já enumera season-00 a season-04. Acrescentar season-05 à descoberta, índices, navegação e registro existentes. Resolver links pelo arquivo de destino nas seis temporadas, incluindo âncoras; manter URLs anteriores.

Rotas propostas:

- `/academy/behind-the-sound/temporada-5/`.
- `/academy/behind-the-sound/temporada-5/bts-041/` até `/academy/behind-the-sound/temporada-5/bts-054/`.

Atualizar a continuidade de BTS-040 e o índice da Temporada 4 junto das novas páginas, ligando “Como funciona um plugin de áudio?” e retirando o aviso de indisponibilidade. Registrar a mudança em ficha e histórico sem reescrever outros trechos. A Academy conservou essas fontes para a integração coordenada.

BTS-041 volta a BTS-040. BTS-054 fecha a temporada e anuncia BTS-055 como planejado, sem link para página inexistente. Não criar páginas vazias para as dez pautas da Temporada 6.

Preservar fragmentos usados, incluindo #referências, #r1 e #figura-1--mapa-mestre-digital. Não deixar links .md, caminhos locais ou documentos operacionais no conteúdo público.

## Preservação das publicações

As Temporadas 0–4 têm publicação registrada nas fichas. Durante esta redação, 7c39914 integrou a Temporada 4, inclusive a continuidade de BTS-031. Preservar essa atualização e as anteriores; não rebaixar versões nem substituir registros efetivos por promessas de publicação.

A base inicial desta produção foi d40d59d. Os 52 corpos e suas fichas anteriores foram conservados em relação a 7c39914. A Academy não alterou código do site nem executou deploy nesta etapa editorial.

## Texto integral e recursos

Publicar integralmente os catorze textos. As experiências musicais, comparações, contas e pontes de raciocínio fazem parte da explicação: não resumir, regenerar ou converter os parágrafos em listas de definições. Preservar aprofundamentos, condições, unidades, legendas e referências.

São catorze diagramas Mermaid conceituais e 39 entradas bibliográficas novas, com documentos reutilizados; no acervo, 69 diagramas e 231 entradas em 66 artigos. O exemplo de convolução, o aliasing calculado, as taxas e as somas não são medições. Não houve captura de equipamento, treino NAM, teste perceptivo ou benchmark.

Preservar as distinções técnicas entre IR fixa e resposta não linear, treino e inferência, taxas locais e do host, mistura paralela e execução multicore, tempo de cálculo e espera do algoritmo. FIR não implica sempre fase linear; FFT não determina uma latência única; compensação não antecipa áudio ao vivo.

As fontes usam H1–H3, parágrafos, tabelas e fluxogramas TD acíclicos aceitos pelo conversor. O retorno do delay foi representado numa passagem futura, sem ciclo. Não acrescentar details/summary ou recursos interativos não implementados. Fichas, comentários, manifestos e relatórios são operacionais e não entram no corpo público. Usar o índice para introdução e ordem, excluindo seus avisos operacionais.

## Verificação e publicação direta

1. Sincronizar a branch preservando alterações existentes.
2. Incluir season-05 no gerador e nos índices; resolver links e atualizar a continuidade de BTS-040 junto das novas páginas.
3. Executar as verificações do site. Conferir texto integral, SVG, referências, âncoras, navegação, idioma e canonical; não criar traduções inexistentes.
4. Publicar diretamente em produção, sem prévia, aprovação intermediária ou confirmação adicional.
5. Conferir as catorze páginas e o índice no endereço público, incluindo navegação entre temporadas. Só então registrar versões, URLs e data efetiva nas fichas, manifestos, catálogo, roadmap e registro do site.
6. Fazer commit e push das alterações pertinentes, mantendo arquivos e branch locais sincronizados, sem merge automático.

A conferência editorial executa o conversor e o parser existentes em memória com mapa para seis temporadas. Não altera o gerador nem escreve em out/. Não equivale a deploy ou inspeção visual em navegador.

## Histórico da entrega

A revisão autoral dos 43 artigos anteriores está em [WRITING_REVIEW.md](WRITING_REVIEW.md). As Temporadas 4 e 5 acrescentam nove e catorze textos, respectivamente. Este documento substitui o handoff anterior como instrução corrente; históricos permanecem nos manifestos e fichas das temporadas.
