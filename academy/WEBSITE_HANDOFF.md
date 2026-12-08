# Entrega de conteúdo para o site

**Destino:** [inscenity.dev](https://inscenity.dev/).  
**Atualização:** 2026-12-08. **Manutenção:** Academy.  
**Entrega atual:** revisão didática dos 12 artigos; BTS-A01 v0.4 e BTS-A02–A12 v0.2. Fontes em branch de revisão; versões publicadas anteriores preservadas no [manifesto](behind-the-sound/season-00/PUBLICATION.md).

**Publicação direta autorizada:** Regra permanente do usuário, atualizada em 2026-12-08: publicar diretamente em produção todo conteúdo novo ou revisado da Academy, após as verificações técnicas, sem prévia, sem etapa de aprovação e sem nova confirmação. A regra inclui a revisão atual dos 12 artigos e substitui restrições anteriores de aprovação prévia. Registrar URL, versão e data depois de publicar; nunca declarar deploy concluído antes de verificá-lo.

Este documento orienta a transferência e a manutenção do conteúdo. A equipe do site define a apresentação e a implementação usando sua identidade existente. As fontes editoriais permanecem em Markdown nesta pasta.

## Arquivos e metadados

| Material | Fonte e função |
| --- | --- |
| Índice da temporada | [season-00/README.md](behind-the-sound/season-00/README.md): sequência e links dos 12 artigos e fichas. |
| Manifesto da entrega | [season-00/PUBLICATION.md](behind-the-sound/season-00/PUBLICATION.md): caminhos completos, versões e alcance. |
| Texto público | `behind-the-sound/season-00/BTS-Axx/article.md`: artigo, diagramas, legendas e referências. |
| Ficha individual | `behind-the-sound/season-00/BTS-Axx/publication.md`: metadados, resumo e histórico, fora da página pública. |
| Catálogo | [CATALOG.md](CATALOG.md): IDs estáveis, títulos e estados. |
| Autorizações | [ROADMAP.md](ROADMAP.md): decisões e alcance das aprovações. |
| Vocabulário | [GLOSSARY.md](GLOSSARY.md): definições cumulativas e textos de origem. |

A iniciativa é **Inscenity Academy**, a série é **Behind the Sound** e a temporada é **0 — Antes do digital: o mundo do músico analógico**. O idioma é português brasileiro. A equipe do site pode adaptar os metadados ao formato já utilizado; não atribuir autoria pessoal ou data de publicação sem registro.

Cada ficha contém a versão entregue e o resumo da página. Comentários internos do Markdown e fichas operacionais não integram o texto público. A data de atualização não substitui a data efetiva de publicação.

## Integridade do conteúdo

Preservar pergunta central, explicações, ressalvas técnicas, fórmulas, exemplos, legendas e fontes. Os diagramas são conceituais e os números calculados são identificados como exemplos; não há medições próprias nesta temporada.

Os diagramas estão em Mermaid no próprio artigo. O piloto contém três, A03 contém dois e os outros dez contêm um cada, totalizando 15. A forma de renderizá-los pertence à equipe do site. Alterações de topologia, direção do sinal, equações ou rótulos técnicos precisam de conferência editorial.

Na passagem de A11 para A12, preservar a distinção entre som, sinal elétrico analógico e representação digital. ADC e DAC são fronteiras de conversão. Não apresentar o tempo nominal de um bloco como toda a latência do sistema.

Não há imagens raster ou vídeos no pacote. Não acrescentar benchmarks, resultados ou promessas de produto ausentes dos textos aprovados.

## Links e navegação

Converter links relativos de arquivos Markdown para as rotas reais. As rotas são definidas pela equipe do site; os IDs BTS-A01 a BTS-A12 são estáveis. Preservar ou remapear todas as âncoras de referências, como `r1`, `r2` e seguintes, mantendo as citações funcionais.

Os artigos têm navegação anterior/próximo. A revisão preserva os links da versão publicada e as âncoras existentes, acrescentando apenas navegação de leitura interna quando pertinente. BTS-001, da Temporada 1, continua planejado e não possui artigo nesta entrega; não criar uma página vazia ou anunciar sua disponibilidade.

Os links para catálogo e temporada devem apontar para índices públicos adequados, e não para documentos operacionais brutos. Não expor caminhos absolutos locais na página publicada. Referências externas devem permanecer acessíveis ao leitor.

## Estado e autorizações

Os 12 artigos possuem publicação anterior registrada em 2026-12-08: A01 v0.3 e A02–A12 v0.1. O BTS-A03 anterior foi conferido diretamente no navegador. As fichas agora separam esse registro da revisão atual, corrigindo os campos antigos que diziam ao mesmo tempo “publicado” e “não registrado”.

A revisão atual está liberada para publicação direta: A01 v0.4 e A02–A12 v0.2. A equipe do site deve integrar, verificar e publicar, sem solicitar prévia ou nova aprovação. A autorização não deve ser confundida com deploy já realizado. Não alterar URLs, slugs, data da publicação anterior ou SEO por causa da revisão textual.

O parser atual permite aprofundamento em seção Markdown comum, não seções expansíveis nativas. Não converter a seção opcional em conteúdo omitido por falta de suporte. A03 oferece analogia e modelo elétrico, ambos com legendas e limitações. A10 usa uma volta aberta da realimentação para preservar o significado num renderer acíclico.

**Limitação observada na prévia:** o gerador usa a versão entregue da ficha e acrescenta a data histórica da lista RELEASED mesmo em dev. A faixa de esboço deixa claro que a página é prévia, mas esse rótulo não comprova publicação da revisão. A equipe do site deve manter a distinção na liberação; nenhum arquivo do gerador foi alterado nesta tarefa.

## Publicação e manutenção

1. Aplicar a autorização permanente de publicação direta: executar as verificações e publicar em produção, sem prévia ou confirmação adicional.
2. Integrar os arquivos ao fluxo de trabalho existente do site.
3. Conferir a correspondência da página com a fonte: texto, equações, diagramas, legendas, referências, navegação e metadados.
4. Publicar os conteúdos liberados e registrar URL, data efetiva e versão nas fichas, catálogo e roadmap.
5. Para correções, atualizar primeiro a fonte Markdown e seu histórico; sincronizar depois a versão publicada com a revisão necessária.

A integração não exige mudanças de texto para acomodar a implementação. Quando uma limitação técnica impedir preservar o significado, registrar o ponto concreto para resolução editorial.

## Histórico

| Data | Alteração |
| --- | --- |
| 2026-12-08 | Entrega inicial do piloto, com escopo limitado à transferência de conteúdo. |
| 2026-12-08 | Generalização para os 12 artigos da Temporada 0, com manifesto e fichas individuais. |

## Material de revisão

[Relatório e verificações](REVIEW.md) · [Auditoria antes/depois](AUDIT.md) · [Inventário visual](VISUAL_INVENTORY.md) · [Revisão científica](SCIENTIFIC_REVIEW.md). Esses documentos são operacionais e não entram no corpo público dos artigos.
