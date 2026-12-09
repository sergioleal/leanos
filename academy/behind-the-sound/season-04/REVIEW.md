# Revisão da Temporada 4

**Data:** 2026-12-09. **Base:** cc3133f; branch codex/academy-revisao-didatica, inicialmente limpa. **Escopo autorizado:** nove artigos BTS-032 a BTS-040. Durante a redação, 21660d8 registrou a publicação da Temporada 3 e 26dfdd9 atualizou seu manifesto. Esses commits e suas mudanças de navegação foram preservados; a comparação final das fontes anteriores usa 26dfdd9. Alterações limitadas a documentos Markdown em academy/.

## Entrega e escrita

Nove artigos v0.1, fichas, índice, manifesto, nove diagramas e 25 entradas bibliográficas. A biblioteca passa a 52 artigos, 55 diagramas e 192 entradas, com documentos reutilizados. Permanecem 24 pautas planejadas nas Temporadas 5–6.

A revisão incorpora a exigência de humanização desde a redação: relações e experiências vêm antes das siglas; aprofundamentos também recebem prosa. Não houve teste com leitores, parecer independente ou aprovação individual do usuário. A autorização permanente dispensa nova prévia.

| Artigo | Ponte de compreensão revista | Condição preservada |
| --- | --- | --- |
| BTS-032 | Ganho e delay seguem valores e memória; fotografia ajuda a pensar na transformação repetida. | Áudio ao vivo exige prazo; estado e parâmetro não são a mesma função. |
| BTS-033 | Pedidos da passagem de som dão contexto a tarefas e prioridade. | Notificação, DMA e execução têm trabalhos distintos; não se isola custo de OS por subtração. |
| BTS-034 | Partitura que chega tarde e chave compartilhada explicam prazo e bloqueio. | Prioridade não cria dados nem elimina dependência; máximo observado não é limite garantido. |
| BTS-035 | Exportação e palco fazem perguntas diferentes; chegar cedo ao ponto explica ganho de margem. | Médias iguais podem esconder perda de prazo; frequência não resume trabalho útil. |
| BTS-036 | Pistas independentes e cadeia de pedais mostram o que pode acontecer junto. | Grafo não garante multicore do host; coordenação e caminho crítico entram no modelo. |
| BTS-037 | Cozinha flexível e estação preparada aproximam especialização. | CPU também faz DSP; GPU e FPGA têm dados, recursos e dependências a considerar. |
| BTS-038 | Efeito que não abre e receita em outro idioma introduzem instruções e compilação. | Sistema, formato e bibliotecas também condicionam compatibilidade; SIMD não garante ganho proporcional. |
| BTS-039 | Partitura à mão e arquivo no armário explicam proximidade e reutilização. | Capacidade não é tempo de acesso; cache de CPU, cache de arquivos e DMA são distintos. |
| BTS-040 | Palco preparado situa o sistema dedicado pelo trabalho musical. | Especialização, inicialização, continuidade e latência precisam de evidências próprias. |

Na segunda leitura, foram retiradas ressalvas mecânicas e referências a decisões internas do projeto do corpo público. A explicação de travas passou do aviso sobre a analogia para o efeito da espera; a de cache acompanha substituições e disponibilidade. O uso de comparações não virou uma cota por artigo.

## Fontes e limites

Foram consultadas fontes primárias de JUCE, PortAudio, Linux Kernel, Linux man-pages, Microsoft, Arm, Intel, Apple, NVIDIA e AMD/Xilinx, além de capítulos de Smith. As referências completas estão nos artigos. Os PDFs dos capítulos 6 e 28 foram usados porque o texto do corpo das páginas HTML do livro não aparecia na extração. O capítulo de DSP e a família FPGA são exemplos históricos, sem transportar seus números para produtos atuais.

A página introdutória de Neon, uma página de DSP da Analog Devices, a introdução HLS da AMD e o Programming Guide CUDA não ficaram acessíveis. Não foram tratados como fontes lidas. Em seu lugar foram usados ACLE Neon oficial, capítulo 28, PDF DS180 efetivamente aberto e CUDA Best Practices. A página Apple com exigência de JavaScript foi lida na versão Markdown oficial indicada por ela. Não se declarou leitura integral dos manuais de toda arquitetura.

As fontes documentam mecanismos, não uma comparação de marcas. O grafo JUCE não foi apresentado como prova de paralelização automática. PREEMPT_RT e MMCSS não foram usados como garantia de resposta de qualquer interface. Nenhum resultado de trabalhos paralelos do OS foi importado como benchmark.

## Cálculos e modelos

Ganho ideal, armazenamento de delay, soma de espera e execução, médias de dez entregas, caminho serial e paralelo e tamanho de vetor têm hipóteses próximas aos números. São contas, não medições ou simulação executável. N/fs é distinguido do prazo de uma tarefa e da latência completa. Faltas de dados e sobreposição não são escondidas numa soma de parcelas.

## Integração

O gerador inspecionado enumera season-00 a season-03 e ainda precisa incluir season-04. O handoff pede atualizar a continuidade de BTS-031 junto das páginas novas. Os 43 corpos anteriores permanecem preservados em relação a 26dfdd9. O registro da publicação da Temporada 3 chegou durante esta produção; a mudança de continuidade em BTS-019 pertence a essa integração e foi preservada.

A compatibilidade é verificada com os módulos existentes em memória e um mapa de destinos para cinco temporadas, sem escrever no site. Não há configuração de sistema, ensaio de hardware, novo experimento, raster ou produção audiovisual.

## Resultado das verificações

- 137 documentos Markdown e 1425 links e âncoras locais válidos. Nenhum controle indevido ou caractere de substituição.
- Nove artigos e fichas novos com título, pergunta, ID e versão 0.1 consistentes. As 25 entradas bibliográficas novas são citadas, com numeração contínua.
- 52 artigos convertidos em memória pelo conversor real: 55 SVG, 192 referências e 279 âncoras HTML válidas. Os grafos foram aceitos pelo parser existente e verificados como acíclicos.
- Nenhum comentário interno, ficha ou link .md vazou para o HTML. As rotas da Temporada 4 foram fornecidas apenas ao verificador; a conferência não inclui deploy ou escrita em website/ e out/.
- Contas de ganho, delay, espera e execução, médias, caminho crítico e vetor conferidas. São modelos ilustrativos, sem ensaio ou benchmark.
- Os 43 corpos e suas 43 fichas anteriores permanecem idênticos byte a byte a 26dfdd9, preservando a integração da Temporada 3 ocorrida durante a redação. O plano original e os 76 IDs, títulos e abordagens do catálogo também foram preservados.
- Inventário consolidado com os 52 textos e fichas em caminhos absolutos conferido. Todos os documentos novos são Markdown dentro de academy/.

## Entrega

Publicação direta autorizada, sem prévia ou nova confirmação. URL, versão e data efetiva serão registradas depois do deploy verificado. Manter arquivos locais e concluir com commit e push.
