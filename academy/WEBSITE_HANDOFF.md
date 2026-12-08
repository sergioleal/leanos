# Entrega de conteúdo para o site

**Destino:** [inscenity.dev](https://inscenity.dev/).  
**Atualização:** 2026-12-08.  
**Manutenção deste documento:** Academy.  
**Estado da entrega:** BTS-A01 v0.2 em revisão; publicação ainda não autorizada.

Este documento orienta a transferência e a manutenção do conteúdo. A apresentação visual e a implementação pertencem à equipe do site, que utiliza a identidade existente. As fontes editoriais permanecem em Markdown nesta pasta.

## Arquivos de referência

| Material | Fonte | Função na entrega |
| --- | --- | --- |
| Artigo piloto | [BTS-A01/article.md](behind-the-sound/season-00/BTS-A01/article.md) | Texto público, diagramas, legendas e referências. |
| Ficha de entrega | [BTS-A01/publication.md](behind-the-sound/season-00/BTS-A01/publication.md) | Metadados, resumo, conferência e histórico; documento operacional. |
| Catálogo | [CATALOG.md](CATALOG.md) | IDs estáveis, títulos, ordem e estado dos conteúdos. |
| Planejamento e aprovações | [ROADMAP.md](ROADMAP.md) | Autorizações de produção, validação editorial e publicação. |
| Regras editoriais | [EDITORIAL.md](EDITORIAL.md) | Escopo e critérios de qualidade. |
| Percurso da temporada | [Temporada 0](behind-the-sound/season-00/README.md) | Relação entre os conteúdos e sequência de leitura. |

## Identificação e metadados

- Iniciativa: **Inscenity Academy**.
- Série: **Behind the Sound**.
- Temporada: **0 — Antes do digital: o mundo do músico analógico**.
- Artigo: **BTS-A01 — O caminho do som: do instrumento ao alto-falante**.
- Versão entregue: **0.2**.
- Estado editorial: **Em revisão**.
- Idioma do conteúdo: **português brasileiro**.
- Data de atualização: **2026-12-08**.
- Aprovação editorial, URL pública e data de publicação: **pendentes**.

A [ficha de entrega do BTS-A01](behind-the-sound/season-00/BTS-A01/publication.md) concentra os metadados, o resumo para a página e o histórico. O article.md contém o texto público e um comentário interno com identificação e versão; esse comentário não integra o texto público. A equipe do site pode adaptar os metadados ao formato já utilizado. Não atribuir autoria pessoal sem definição editorial. Aprovação de produção não equivale a aprovação do artigo ou autorização de publicação.

## Integridade do conteúdo

Preservar a pergunta central, a ordem das explicações, as ressalvas técnicas e as referências. Manter a distinção entre esquema conceitual e resultado medido: este piloto não apresenta medições.

Os três diagramas são entregues como blocos Mermaid no próprio Markdown. As legendas e o texto explicam seu significado. A forma de renderizá-los pertence à equipe do site; mudanças de topologia, rótulos ou sentido do sinal precisam de conferência editorial.

| Figura | Significado técnico a preservar |
| --- | --- |
| 1 — Mapa mestre analógico | Pedais opcionais, pré e potência separados e conversão elétrica/acústica no alto-falante. |
| 2 — Loop em série | Send → efeito → return entre pré e potência, sem caminho paralelo acrescentado. |
| 3 — Captura por microfone | Captação acústica, retorno ao domínio elétrico e destinos opcionais de gravação e PA. |

Não há imagem raster, vídeo ou resultado de laboratório no pacote. Não acrescentar benchmarks, promessas de produto ou exemplos não revisados ao artigo.

## Links e navegação

Converter os links relativos do Markdown para os destinos reais do site. As rotas serão definidas pela equipe do site; o ID BTS-A01 permanece estável. Preservar as âncoras `r1` a `r8` ou atualizar todas as citações correspondentes na conversão.

BTS-A02 e BTS-A03 são próximos conteúdos planejados, ainda sem artigo. Não apresentá-los como publicados nem criar links para páginas inexistentes. Preservar o acesso à temporada, ao catálogo publicado e às fontes externas citadas.

## Fluxo de publicação e atualização

1. Conferir no ROADMAP.md a aprovação editorial da versão exata e a autorização de publicação.
2. Integrar o conteúdo em uma prévia no fluxo de trabalho já utilizado pelo site.
3. Conferir a correspondência entre a prévia e o Markdown: texto, diagramas, legendas, referências, links e metadados.
4. Após a liberação, publicar e registrar URL, data e versão em artigo, catálogo e roadmap.
5. Em correções futuras, atualizar primeiro a fonte Markdown, registrar a mudança e sincronizar a versão publicada após a revisão necessária.

Enquanto a aprovação estiver pendente, o material serve para revisão e preparação da integração. A criação deste documento não altera arquivos do site nem autoriza publicação.

## Histórico

| Data | Alteração |
| --- | --- |
| 2026-12-08 | Entrega inicial do piloto; escopo limitado ao conteúdo e seu fluxo de integração, conforme orientação do usuário. |
