# Revisão da Temporada 1

**Atualização:** 2026-12-08. **Base:** `4ec0172`; branch `codex/academy-revisao-didatica`, inicialmente limpa. **Escopo autorizado:** preparar os dez artigos BTS-001 a BTS-010 do plano v0.2. Todos os arquivos desta entrega são Markdown em academy/.

## O que foi produzido

Dez artigos completos v0.1, dez fichas, índice de leitura e manifesto. São onze diagramas Mermaid editáveis e 41 entradas bibliográficas, com reutilização de documentos. A temporada parte do rig analógico e acompanha captura, computador, conversão, representação e escuta. Não foi iniciado artigo das Temporadas 2–6, produção audiovisual ou experimento de laboratório.

## Revisão de compreensão

A revisão aplica a correção permanente solicitada pelo usuário após a rejeição da escrita anterior. Dar nome a um conceito não basta: a relação precisa ser construída em palavras comuns e ligada ao que muda na gravação ou na escuta. Não se usou um molde narrativo comum ou uma analogia obrigatória. Os aprofundamentos mantêm explicação, hipóteses e significado das variáveis.

| Artigo | Ponte de compreensão revisada | Limite técnico preservado |
| --- | --- | --- |
| BTS-001 | Guitarra ouvida com efeito pode ser gravada limpa; mapa separa arquivo e escuta. | Roteamento de gravação varia; monitoração local pode ser analógica ou digital e não tem tempo fisicamente zero. |
| BTS-002 | Programa pede áudio por operações conhecidas; driver participa da ligação com o dispositivo. | API, driver, transporte e sistema não são sinônimos; N/fs não é latência total. |
| BTS-003 | Entradas, conversão e saídas são funções reunidas, não simples adaptação de plugues. | Conector não garante função; controle por software não prova que o áudio passou pela DAW. |
| BTS-004 | Ganho antes da conversão muda o sinal entregue ao ADC e a relação com ruídos posteriores. | Não elimina ruído de origem nem corrige clipping anterior; EIN exige condições. |
| BTS-005 | Instantes e valores são perguntas distintas; filtros participam da entrada e da reconstrução. | Taxa final não descreve cada operação interna; formato aceito não garante precisão útil. |
| BTS-006 | Banda limitada resolve a ambiguidade entre curvas; 30/48/18 kHz mostra aliasing. | Teorema ideal e implementação real separados; fase e caso limite de duas amostras por ciclo considerados. |
| BTS-007 | Taxa muda banda, dados, trabalho e tempo nominal, com condições mantidas na tabela. | Custo por amostra é hipótese, não benchmark; oversampling de plugin não exige igual taxa de projeto. |
| BTS-008 | Precisão dos valores, formato de arquivo e faixa física de captura são separados. | Dither não remove ruído analógico; float não recupera saturação anterior nem cria conversores adicionais. |
| BTS-009 | Contagens quase iguais acumulam diferença; uma referência compartilhada organiza o percurso síncrono. | Deriva, jitter, latência e chegada de dados distintos; conversão assíncrona precisa existir na arquitetura. |
| BTS-010 | Sinal conhecido permite distinguir tom, harmônicos e ruído residual. | Banda, referência, ganho e carga fazem parte das métricas; loopback não isola ADC e DAC. |

Na segunda leitura foram retirados termos prematuros, explicadas unidades e corrigida a expressão “banda baixa”, que poderia sugerir apenas graves. PCM foi desenvolvido na comparação de formatos; PLL foi apresentada pelo controle que realiza. ASIO, Core Audio, ALSA e WASAPI aparecem com seus lugares na arquitetura, sem um ranking de qualidade.

Foram considerados os 11 critérios da auditoria permanente: acesso, clareza, motivação musical, modelo do mecanismo, analogias quando pertinentes, função dos visuais, progressão, rigor, consequência prática, fontes e independência editorial. Não foi necessário criar analogias adicionais para estes artigos; os mecanismos são desenvolvidos diretamente. Esta é a primeira versão dos textos; não se inventaram notas “antes” ou resultados de aprendizagem. Não houve teste com leitores nem aprovação individual do usuário.

## Fontes e pesquisa

Bibliografias completas e citações estão em cada artigo. Foram consultados documentos técnicos de fabricantes, documentação de sistemas e literatura de processamento de sinais. O uso de um componente ou interface é um exemplo de arquitetura, não recomendação de compra, comparação de marcas ou resultado do Lab.

A consulta do manual REAPER em PDF não ficou acessível pela ferramenta; foi usada a versão HTML oficial v7.86, verificando gravação de saída e Input FX. As páginas de biblioteca PCM do ALSA também falharam na abertura; a fonte usada em BTS-002 é a documentação do kernel, aberta com sucesso. Não se declarou leitura completa de páginas inacessíveis.

A documentação de oversampling do JUCE foi consultada para processamento não linear dentro de plugins, em vez de usar um tutorial de ADC como se documentasse esse software. A conversão assíncrona de taxa em BTS-009 aponta para a descrição do AD1896; não atribui toda recuperação de clock a uma única técnica.

## Cálculos e modelos

Os exemplos são hipóteses calculadas, não medições. A conferência inclui ganho de tensão e dB, tempo N/fs, intervalo entre amostras, frequência equivalente de aliasing, quantidade de códigos, aproximação de SNR ideal, dados PCM sem compressão, diferença de contagens e relação residual/sinal.

As condições merecem permanecer junto aos números: 128 amostras por bloco; taxa em amostras por segundo; PCM estéreo com três bytes por amostra de 24 bits; MB decimal; faixa fixa no modelo de inteiro; senoide em escala máxima no modelo de SNR; ausência de recorte antes do armazenamento float. A tabela de custos não é tráfego medido de USB nem taxa de execução de uma CPU.

## Integração e publicação

O gerador atual enumera apenas a Temporada 0 e seu padrão de IDs. A nova temporada precisa entrar na descoberta, no índice, nas rotas e na resolução de links entre temporadas. A Academy preservou o código do site e o artigo publicado de A12. O handoff especifica a atualização da continuidade de A12 junto com a entrada das novas páginas.

A compatibilidade das fontes é conferida com o mesmo conversor Markdown e o mesmo parser de diagramas, em memória, usando um mapa de destinos para as duas temporadas. Essa conferência não altera o gerador nem equivale a produzir um deploy. Não houve nova inspeção visual em navegador.

## Resultado das verificações

- 66 documentos Markdown conferidos; 683 links e âncoras locais válidos na conferência final. Exemplos em código e campos abertos do modelo são excluídos da contagem.
- Dez artigos e dez fichas com ID, título, pergunta e versão 0.1 consistentes. Todas as 41 entradas bibliográficas são citadas, em sequência e com destino local válido.
- Onze novos diagramas analisados pelo parser Mermaid-lite real e verificados como acíclicos. A conferência conjunta incluiu os 25 diagramas dos 22 artigos.
- Os dez artigos novos foram convertidos em memória pelo `articleToHtml` existente, junto dos doze anteriores. Os onze diagramas novos geraram SVG e as referências e âncoras entre artigos foram resolvidas. Nenhum comentário interno, ficha ou link `.md` vazou para esse HTML.
- A resolução das novas rotas foi fornecida apenas ao verificador em memória. Não é uma alteração do site-build nem um build de produção com suporte à Temporada 1. Não houve escrita em out/ ou alteração de website/.
- Cálculos de blocos e dados nas quatro taxas, quantização ideal, ganho, EIN ilustrativo, deriva e relação residual/sinal conferidos. A igualdade das sequências de cossenos de 30 e 18 kHz a 48 kHz foi verificada numericamente em mil posições, sem gerar áudio ou alegar ensaio de conversor.
- Os 76 IDs, títulos e abordagens do catálogo correspondem à base; o plano original foi preservado byte a byte. Os doze corpos públicos da Temporada 0 também permanecem idênticos à base publicada.
- Nenhum documento contém caracteres de controle indevidos, marcadores de substituição ou links locais sem destino. A revisão não introduziu executáveis, imagens raster ou arquivos fora de academy/.

## Entrega

Publicação direta já autorizada, sem prévia ou nova confirmação. A entrega editorial permanece em academy/. Registrar versões, URLs e datas de publicação somente após a integração e a verificação no site. Manter os arquivos locais e sincronizar a branch com seu remoto, conforme preferência permanente do usuário.
