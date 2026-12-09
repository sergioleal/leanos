# Entrega de conteúdo para o site

**Destino:** [inscenity.dev](https://inscenity.dev/). **Atualização:** 2026-12-09. **Manutenção:** Academy.

**Pacote atual:** Temporada 6 completa, dez artigos BTS-055 a BTS-064 v0.1. O catálogo textual chega a 76 artigos nas sete temporadas. Deploy da Temporada 6 sem registro.

**Publicar diretamente em produção depois das verificações, sem prévia, etapa de aprovação ou nova confirmação.** Autorização permanente do usuário. Registrar versões, URLs e data somente após verificar a publicação real.

Apresentação e implementação pertencem à equipe do site. Este documento trata de conteúdo, metadados, navegação e integração, sem dicas visuais.

## Arquivos de entrada

- Instruções de integração: `C:\tmp\apps\Raspberry Pi 500\os\academy\WEBSITE_HANDOFF.md`.
- Caminhos dos dez artigos e fichas: `C:\tmp\apps\Raspberry Pi 500\os\academy\behind-the-sound\season-06\PUBLICATION.md`.
- Introdução, ordem e perguntas: `C:\tmp\apps\Raspberry Pi 500\os\academy\behind-the-sound\season-06\README.md`.
- Pesquisa, limites e verificações: `C:\tmp\apps\Raspberry Pi 500\os\academy\behind-the-sound\season-06\REVIEW.md`.
- Inventário dos 76 artigos e fichas: `C:\tmp\apps\Raspberry Pi 500\os\academy\PUBLICATION.md`.
- Estados editoriais: `C:\tmp\apps\Raspberry Pi 500\os\academy\CATALOG.md`.
- Autorizações e histórico: `C:\tmp\apps\Raspberry Pi 500\os\academy\ROADMAP.md`.

Iniciativa: Inscenity Academy. Série: Behind the Sound. Temporada: 6 — Laboratório de áudio. Idioma: pt-BR. Versão nova: 0.1 em cada ID. As fichas contêm título, pergunta, resumo, dependências e estado de evidências. Não atribuir autoria pessoal, revisão independente ou aprovação individual não registrada.

## Integração de season-06

O gerador inspecionado já enumera season-00 a season-05. Acrescentar season-06 à descoberta, índices, navegação e registro existentes. Resolver os links por arquivo nas sete temporadas, incluindo âncoras e títulos de destino, preservando URLs anteriores.

Rotas propostas:

- `/academy/behind-the-sound/temporada-6/`.
- `/academy/behind-the-sound/temporada-6/bts-055/` até `/academy/behind-the-sound/temporada-6/bts-064/`.

Atualizar BTS-054 e o índice da Temporada 5 junto das novas páginas, ligando “Como testar uma interface de áudio?” e retirando eventual anúncio sem destino. Registrar a mudança nas fichas e históricos sem reescrever outros trechos. BTS-055 volta a BTS-054; BTS-064 fecha a temporada e permite voltar ao início do caminho do som. Não criar Temporada 7 ou novas pautas sem escopo.

Preservar fragmentos já usados, como #referências, #r1 e #figura-1--mapa-mestre-digital. Fichas, comentários, relatórios e caminhos locais não entram no conteúdo público. Usar o índice para a introdução e a ordem, excluindo seus avisos operacionais.

## O que os textos demonstram

Publicar os dez textos integralmente, sem resumir, regenerar ou substituir as explicações por listas de termos. Preservar situações musicais, aprofundamentos, diagramas, tabelas, contas, unidades, hipóteses e bibliografia.

São métodos e interpretação, com cálculos didáticos identificados. Não houve campanha experimental própria, teste prolongado, comparação física de interfaces ou execução de oito modelos nesta entrega. BTS-056 analisa um relato externo histórico e suas lacunas; ele não comprova um ranking por conector. Os cenários de 4 e 5 ms em BTS-064 não são resultados de produto.

Não transformar a tabela de rampa, a distribuição de mil tempos ou a conta de oito caminhos em gráficos de benchmark medido. Preservar a distinção entre microframe e callback, média e perda de prazo, custo incremental e causa, tempo de execução e latência, rastreamento e ida e volta física. A conclusão dos 76 artigos não significa validação experimental de um sistema de latência mínima.

Há dez diagramas Mermaid novos e 28 entradas bibliográficas, com documentos reutilizados. No acervo: 79 diagramas e 259 entradas em 76 artigos. As fontes usam H1–H3, tabelas, parágrafos e fluxogramas TD acíclicos. Não acrescentar detalhes interativos ou formatos não implementados.

## Publicações anteriores e trabalho em paralelo

As Temporadas 0–5 têm publicação registrada nas fichas. A publicação da Temporada 5 chegou durante a redação em a2ee7fd; 6326e4f atualizou seu registro de catálogo. Preservar as continuidades integradas e versões publicadas. d6d0fc4 integrou ajustes de navegação em BTS-A12 e BTS-054 e o tratamento de títulos e citações no conversor. Os 66 artigos e fichas anteriores foram preservados em relação a essa base. Manter essa integração e evitar sobrepor mudanças de outras equipes.

A etapa editorial da Temporada 6 altera apenas Markdown em academy/. Não realiza deploy nem atribui a si publicações de outras etapas. Os históricos continuam nos manifestos e fichas de cada temporada.

## Verificação e publicação direta

1. Sincronizar a branch preservando alterações em curso.
2. Incluir season-06 no gerador, índices e registro; resolver links e atualizar a continuidade de BTS-054 junto das novas rotas.
3. Executar as verificações do site. Conferir texto integral, tabelas, SVG, referências, âncoras, navegação, idioma e canonical. Preservar o tratamento de títulos e citações existente, sem criar traduções.
4. Publicar diretamente em produção, sem prévia, aprovação intermediária ou confirmação adicional.
5. Conferir índice e dez páginas no endereço público, inclusive navegação entre temporadas. Só então registrar versões, URLs efetivas e data nas fichas, manifestos, catálogo, roadmap e registro do site.
6. Fazer commit e push das alterações pertinentes, mantendo arquivos e branch locais sincronizados, sem merge automático.

A verificação editorial usa os módulos reais de conversão e Mermaid em memória com mapa para sete temporadas. Não escreve em website/ ou out/ e não equivale a deploy ou inspeção visual em navegador. As verificações de integridade também não provam compreensão por leitores.
