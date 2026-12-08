# Entrega de conteúdo para o site

**Destino:** [inscenity.dev](https://inscenity.dev/). **Atualização:** 2026-12-08. **Manutenção:** Academy.

**Pacote atual:** revisão autoral concluída nos 43 artigos e Temporada 3 completa. Republicar A01 v0.7, A02–A12 v0.5 e BTS-001–BTS-019 v0.2; integrar BTS-020–BTS-031 v0.1. As publicações anteriores permanecem registradas; o deploy destas redações ainda não foi registrado.

**Publicar diretamente em produção após verificações técnicas, sem prévia, etapa de aprovação ou nova confirmação.** A autorização permanente abrange conteúdos novos e revisados. Registrar versão, URL e data somente depois de verificar a publicação real.

A apresentação e a implementação pertencem à equipe do site. Este documento trata de conteúdo e integração, sem dicas de identidade visual.

## Arquivos de entrada

| Material | Fonte |
| --- | --- |
| Ordem e introdução | [season-03/README.md](behind-the-sound/season-03/README.md) |
| Todos os caminhos completos e versões | [PUBLICATION.md](PUBLICATION.md) |
| Revisão autoral dos 43 artigos | [WRITING_REVIEW.md](WRITING_REVIEW.md) |
| Manifesto da temporada nova | [season-03/PUBLICATION.md](behind-the-sound/season-03/PUBLICATION.md) |
| Revisão e verificações | [season-03/REVIEW.md](behind-the-sound/season-03/REVIEW.md) |
| Textos novos | article.md nas pastas BTS-020 a BTS-031 de season-03 |
| Metadados e histórico | publication.md em cada pasta |
| Texto revisado de UAC | [BTS-012 v0.2](behind-the-sound/season-02/BTS-012/article.md) e [ficha](behind-the-sound/season-02/BTS-012/publication.md) |
| Estados e autorizações | [CATALOG.md](CATALOG.md) e [ROADMAP.md](ROADMAP.md) |

Sede: `C:\tmp\apps\Raspberry Pi 500\os\academy`.

Manifesto consolidado: `C:\tmp\apps\Raspberry Pi 500\os\academy\PUBLICATION.md`.

Registro autoral: `C:\tmp\apps\Raspberry Pi 500\os\academy\WRITING_REVIEW.md`.

Nomes: Inscenity Academy / Behind the Sound. Idioma: português brasileiro. Não atribuir autoria pessoal, aprovação individual ou resultados de testes não registrados.

## Integração da quarta temporada

A inspeção atual de website/scripts/site-build.mjs confirma as três temporadas publicadas, conforme base 8e39eea. Acrescentar season-03 à descoberta, índices, navegação e registro usados pelo site. Resolver links pelo arquivo de destino, incluindo as quatro temporadas e âncoras. A Academy não alterou esse código pelo limite de trabalho em academy/.

Rotas propostas:

- `/academy/behind-the-sound/temporada-3/`
- `/academy/behind-the-sound/temporada-3/bts-020/` até `/academy/behind-the-sound/temporada-3/bts-031/`.

Manter a URL de BTS-012: https://inscenity.dev/academy/behind-the-sound/temporada-2/bts-012/.

Preservar os destinos publicados. A coleção passa a 43 artigos; BTS-012 revisado não é artigo adicional. Não criar páginas para Temporadas 4–6. Preservar idioma, canonical e ausência de traduções não produzidas.

## Continuidade

BTS-020 já aponta para BTS-019. Junto com as novas páginas, atualizar a fonte de navegação de BTS-019 e o índice da Temporada 2 para ligar “O que realmente é latência?”, retirando o anúncio de indisponibilidade. Registrar a alteração nos históricos sem reescrever outros trechos. As continuidades A12 → BTS-001 e BTS-010 → BTS-011 já estão integradas e devem permanecer.

BTS-031 termina com anúncio da Temporada 4 ainda futura, sem link para artigo inexistente. Preservar fragmentos como #r1, #referências e #figura-1--mapa-mestre-digital. Nenhum link público deve conter .md, documento operacional ou caminho local.

## Publicar a redação integral

Os 43 textos passaram pela leitura de corpo e aprofundamento. Substituir as 31 redações anteriores pelas versões do manifesto consolidado, preservando suas URLs e históricos, e publicar os doze novos. Não limitar a atualização a BTS-012 ou à Temporada 3.

O usuário voltou a rejeitar textos com tom de manual. As situações, comparações e pontes entre ideias são parte essencial da explicação: não resumir, regenerar ou substituir por definições curtas. Não impor um molde comum. Publicar os aprofundamentos, perguntas, equações, unidades, condições, legendas e referências integralmente.

São doze diagramas novos, um por artigo, e 38 entradas bibliográficas, com reutilização de documentos. Nas quatro temporadas, 46 diagramas e 167 entradas. A versão nova de BTS-012 mantém um diagrama e quatro referências. Os diagramas são Mermaid TD acíclicos, no subconjunto aceito pelo conversor existente; não representam medições.

O exemplo de ônibus modela apenas espera por serviço; os modelos A/B não medem produtos; a coleção de tempos é hipotética. O artigo perceptivo distingue atraso acrescentado e base, percepção e desempenho, com amostra e tarefa identificadas. Não converter exemplos em benchmarks ou promessas de resposta.

Comentários internos, fichas, manifestos e relatórios não entram no corpo público. Usar índices como fonte de sequência e introdução, excluindo avisos operacionais. Preservar os históricos já publicados, inclusive BTS-012 v0.1.

## Conferência e publicação direta

1. Sincronizar a branch preservando alterações existentes.
2. Integrar season-03, resolver rotas e atualizar a continuidade de BTS-019 junto com as páginas novas.
3. Conferir os 43 textos, SVG, referências, âncoras e navegação; substituir integralmente os 31 textos das temporadas anteriores pelas novas versões.
4. Publicar diretamente em produção, sem prévia ou confirmação adicional.
5. Verificar os índices e as 43 páginas nas URLs públicas; só então registrar as versões do manifesto, URLs e datas nas fichas, manifestos pertinentes, catálogo, roadmap e registro do site.
6. Fazer commit e push, mantendo os arquivos locais e a branch sincronizada.

O verificador editorial usa o conversor existente em memória com destinos da quarta temporada. Isso não altera site-build nem equivale a deploy. Preservar tabelas e conferir controles indevidos ao atualizar registros; uma integração anterior introduziu U+0001. Build concluído, commit enviado e página verificada são eventos diferentes.

## Histórico

[Temporada 0](behind-the-sound/season-00/PUBLICATION.md) · [Temporada 1](behind-the-sound/season-01/PUBLICATION.md) · [Temporada 2](behind-the-sound/season-02/PUBLICATION.md).

As versões publicadas estão nesses manifestos e nas fichas. O pacote consolidado dos 43 artigos substitui o pacote parcial da Temporada 3 e de BTS-012, preservando os registros anteriores. A revisão autoral desde o começo foi executada e está documentada por artigo em WRITING_REVIEW.md.
