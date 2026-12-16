# Inventário e revisão de recursos didáticos

**Data:** 2026-12-08. Estado atual após a revisão de escrita: 14 Mermaid nos 12 artigos. A revisão didática anterior tinha 15; o desenho da analogia hidráulica de A03 foi retirado. Não há imagens raster, animações, roteiros de vídeo ou simulações executáveis na Academy. O renderer existente gera SVG estático com título, descrição e papel de imagem.

## Figuras existentes e revisadas

| ID | Recurso | Objetivo pedagógico | Revisão efetiva | Limite a manter |
| --- | --- | --- | --- | --- |
| A01-1 | Mapa do rig | Localizar funções e fronteira acústica. | Preservado; o próprio rig conduz a explicação. | Não mostra alimentação nem circuito completo. |
| A01-2 | Loop em série | Separar posição dos efeitos. | Preservado, com contexto da cadeia. | Não representa todo tipo de loop. |
| A01-3 | Captura por microfone | Mostrar retorno ao domínio elétrico e destinos. | Preservado. | Destinos opcionais, não equipamentos obrigatórios. |
| A02-1 | Corda/voz e transdutores | Comparar origem mecânica e acústica. | Mantido no contexto de corda, voz e transdução. | Movimento das partículas não é uma seta de transporte pelo cabo. |
| A03-1 (retirado) | Bolsa em derivação | Comparação hidráulica da versão anterior. | Retirado, junto à tabela: exigia aprender outro sistema. | Registro histórico; não integrar esse desenho. |
| A03-2 | Equivalente elétrico | Mostrar o equivalente elétrico. | Preservado no aprofundamento, sem analogia hidráulica. | Não é esquema de montagem; retorno compartilhado explicado em texto. |
| A04-1 | Ganho, limite e controle posterior | Explicar o ponto de clipping. | Preservado junto ao exemplo de gain e master. | Próxima oportunidade é comparar formas de onda, não acrescentar decoração. |
| A05-1 | Blocos e alimentação | Separar caminho de sinal e energia. | Preservado junto aos controles do pedal. | Nem todos os pedais têm essa ordem. |
| A06-1 | Duas ordens de efeitos | Mostrar material recebido por etapa. | Preservado junto à comparação entre drive e delay. | Não sugere ligação simultânea ou uma preferência universal. |
| A07-1 | Pré, potência e fonte | Relacionar comando e energia. | Preservado na explicação do próprio amplificador. | Alimentação de outros estágios foi omitida, como explicado. |
| A08-1 | Eletricidade, movimento e escuta | Distinguir transformação e ambiente. | Preservado com contexto de posição de escuta. | Gabinete não é circuito posterior ao cone. |
| A09-1 | Microfone, DI e linha | Comparar pontos de entrada. | Preservado depois da escolha de captura. | Conector não determina sozinho função ou balanceamento. |
| A10-1 | Uma volta da realimentação | Mostrar reforço sem confundir com ruído eletrônico. | Ciclo reescrito como percurso aberto até nova passagem pelo mesmo microfone. | O renderer original pressupõe DAG; o último nó não é outro microfone. |
| A11-1 | Percurso até ouvinte | Mostrar pontos de referência temporal. | Preservado no contexto da distância até o ouvinte. | Resposta de filtro não é necessariamente uma espera pura. |
| A12-1 | Fronteiras ADC e DAC | Separar representação e reprodução. | Preservado depois da explicação de medições. | Transporte/clock/software seguem agrupados, sem prometer latência. |

## Recursos fora das fontes da Academy

O site possui duas imagens WebP equivalentes de caminhos físicos de áudio, PT/EN, em website/src/img/. Foram inventariadas por função e idioma; não são figuras destes artigos e não foram redesenhadas. Não se declara uma auditoria de conteúdo visual pixel a pixel dessas imagens. O placeholder website/academy/index.html não é a fonte do hub publicado. CSS, fontes e identidade foram preservados.

## Oportunidades interativas com objetivo definido

As propostas abaixo são especificações editoriais, não recursos implementados. Não há razão para instalar uma plataforma de simulação nesta revisão de Markdown.

| Prioridade / pauta | Pergunta e controles | Modelo e saída | Correspondência e limite | Alternativa sem interação |
| --- | --- | --- | --- | --- |
| Alta — A03 | Como R e C alteram um passa-baixas ideal? Variar R e C com unidades. | H(f) = 1/(1+j2πfRC); mostrar corte e amplitude calculados. | Demonstra RC, não simula captador real nem mede cabo; RLC exige outro modelo. | Conta RC e dois exemplos já preservados. |
| Alta — A11 | Quanto tempo o som leva nessa distância? Variar distância. | d/343, ar aproximado a 20 °C; saída em ms. | Apenas propagação direta; não somar de novo a um trecho acústico já medido. | Contas de distância na prosa do artigo. |
| Alta — BTS-022 | O que muda ao perder uma oportunidade de partida? Variar intervalo, fase de chegada e capacidade separadamente. | Fila e partidas discretas com ocupação/espera explícitas. | High-Speed e endpoint definidos; perder partida não implica perda de dado se a fila comporta. | Linha temporal e exemplo de passageiros. |
| Média — BTS-021 | O que o bloco informa? Variar N e taxa. | Tempo nominal N/fs, com unidade e limites. | Não chamar o resultado de round-trip; capacidade e ocupação da fila são parâmetros distintos. | Duas contas e diagrama de fila. |
| Média — A02 / BTS-006 | Frequência, amplitude e observação mudam a mesma coisa? Variar uma grandeza de cada vez. | Sinal matemático identificado e seus instantes de observação. | Reconstrução exige condições; evitar a imagem de escada como saída final. | Corda e voz, forma ideal e tabela. |
| Futura — BTS-036/061 | Mais núcleos reduzem todo o trabalho? Variar tarefas e dependências. | Grafo com caminho crítico e custos sintéticos explícitos. | Não é benchmark de ARM/x86/OS; custos inventados devem ser rotulados como hipóteses. | Grafo serial e paralelo com mesma carga definida. |

## Animações e comparações

A02 pode animar ritmo, excursão e fase separadamente; A04 pode comparar sinal antes do limite e depois da atenuação; A03 pode mostrar a interação entre fonte, cabo e entrada, sem reconstruir a analogia retirada. Só produzir se a animação esclarecer uma relação que a leitura estática ainda não comunica. Oferecer legenda e descrição textual; a implementação deve respeitar preferências de movimento reduzido quando houver animação. Não há animação existente cuja integridade pudesse ser testada nesta entrega.

## Verificação visual anterior e acessibilidade

Na revisão didática anterior, A03 v0.2 foi aberto em prévia local gerada em memória pelo site existente, em 1280 px e 390 px. Não houve excesso horizontal de parágrafos/títulos nem da página; os SVGs couberam no contêiner. Os dois SVGs têm role=img, title e desc, e o aprofundamento possui âncora. Rótulos foram encurtados para reduzir a largura dos diagramas; os detalhes ficam nas legendas.

Isso não equivale a teste completo de teclado/leitor de tela ou de todos os artigos em todos os aparelhos. O renderizador limita o layout a grafos acíclicos. <details>, código interativo e mudanças em componentes do site não foram introduzidos. As decisões de apresentação pertencem à equipe do site; aqui se registram requisitos pedagógicos e problemas observados.

## Revisão de escrita

Os 14 diagramas atuais foram mantidos em Markdown e conferidos no parser e no gerador existentes, em memória. Não foi feita nova inspeção visual em navegador nesta etapa; a conferência de 1280/390 px acima se refere à versão anterior. A figura técnica de A03 conserva sua âncora publicada, mesmo com a retirada da figura da analogia.

## Nova revisão de compreensão

A01 v0.6 e A02–A12 v0.4 preservam integralmente os 14 blocos Mermaid da base `c48b75a`, com as mesmas âncoras de figuras. A prosa e as legendas foram desenvolvidas para não exigir que o leitor deduza o mecanismo do desenho sozinho. Os blocos foram analisados no parser real e o site gerado em memória, sem nova inspeção em navegador nem alteração de componentes. Nenhuma imagem foi acrescentada para disfarçar uma explicação incompleta.

## Recursos da Temporada 1

Onze diagramas Mermaid novos: o mapa mestre digital e as alternativas de monitoração local em BTS-001; um diagrama em cada artigo de BTS-002 a BTS-010. Total da Academy: 25 diagramas em 22 artigos. O mapa mestre e suas legendas distinguem gravação, escuta via software e caminhos locais; setas de sincronização não representam áudio. As relações de taxa e dados em BTS-007 são uma tabela calculada, não medição de desempenho.

As representações foram conferidas com o parser e o conversor existentes em memória. Não houve imagem raster, animação, simulação executável ou nova inspeção de tela. A fonte e as limitações da integração estão no [registro da temporada](behind-the-sound/season-01/REVIEW.md).

## Diagramas da Temporada 2 — 2026-12-08

Nove diagramas Mermaid editáveis, um por artigo; 34 nas três temporadas. São esquemas conceituais, sem imagem raster, animação ou simulação executável. Aplicam rótulos curtos e ciano com função de transporte digital, conforme o conceito já registrado em VISUAL_GUIDE.md. A implementação no site pertence à sua equipe.

| Artigo | Função do diagrama | Recorte da representação |
| --- | --- | --- |
| [BTS-011](behind-the-sound/season-02/BTS-011/article.md) | Separar IN e OUT pelo host. | Mesmo computador e ligação, desenhados nos dois sentidos. |
| [BTS-012](behind-the-sound/season-02/BTS-012/article.md) | Ligar capacidades declaradas à preparação do fluxo. | Suporte precisa existir no dispositivo e no driver. |
| [BTS-013](behind-the-sound/season-02/BTS-013/article.md) | Acompanhar PCIe através de Thunderbolt até os buffers. | Não representa periférico USB num dock. |
| [BTS-014](behind-the-sound/season-02/BTS-014/article.md) | Distinguir dados, configuração e notificação. | Mostra uma passagem de trabalho, sem desenhar a repetição do fluxo como ciclo. |
| [BTS-015](behind-the-sound/season-02/BTS-015/article.md) | Separar dados e referências I²S. | O gerador das referências pode estar num participante. |
| [BTS-016](behind-the-sound/season-02/BTS-016/article.md) | Relacionar formato, receptor e clock. | Referência lógica, não terceiro aparelho obrigatório. |
| [BTS-017](behind-the-sound/season-02/BTS-017/article.md) | Separar trânsito de pacotes e reprodução sincronizada. | Buffer dá margem limitada à chegada. |
| [BTS-018](behind-the-sound/season-02/BTS-018/article.md) | Comparar posições de quatro tecnologias. | Ramos alternativos, com destinos diferentes. |
| [BTS-019](behind-the-sound/season-02/BTS-019/article.md) | Distinguir espera e transmissão. | Grupo pronto no início; não representa toda a ida e volta. |

O parser real aceitou os nove diagramas; a conferência conjunta gerou 34 SVG em memória. Não houve inspeção visual em navegador ou publicação nesta etapa editorial. O [relatório](behind-the-sound/season-02/REVIEW.md) registra a verificação e seus limites.

## Diagramas da Temporada 3 — 2026-12-08

Doze esquemas Mermaid, um por artigo; 46 nas quatro temporadas. A reescrita de BTS-012 substitui seu diagrama sem aumentar a contagem. Não há imagem raster, animação ou simulação executável.

| Conteúdo | Pergunta visual |
| --- | --- |
| [BTS-020](behind-the-sound/season-03/BTS-020/article.md) | Onde ficam as fronteiras dos caminhos de latência? |
| [BTS-021](behind-the-sound/season-03/BTS-021/article.md) | Como capacidade e ocupação participam do armazenamento? |
| [BTS-022](behind-the-sound/season-03/BTS-022/article.md) | Onde ficam espera, transferência e reprodução? |
| [BTS-023](behind-the-sound/season-03/BTS-023/article.md) | Que funções estão antes e depois do grupo do programa? |
| [BTS-024](behind-the-sound/season-03/BTS-024/article.md) | Por que uma opção igual não iguala caminhos diferentes? |
| [BTS-025](behind-the-sound/season-03/BTS-025/article.md) | O que muda junto com uma taxa maior sob N fixo? |
| [BTS-026](behind-the-sound/season-03/BTS-026/article.md) | De onde vêm informação reportada e medida? |
| [BTS-027](behind-the-sound/season-03/BTS-027/article.md) | Qual caminho o loopback fecha? |
| [BTS-028](behind-the-sound/season-03/BTS-028/article.md) | Quais partes da distribuição um resumo mostra? |
| [BTS-029](behind-the-sound/season-03/BTS-029/article.md) | Os dados estavam disponíveis no prazo? |
| [BTS-030](behind-the-sound/season-03/BTS-030/article.md) | Que funções permanecem no percurso físico? |
| [BTS-031](behind-the-sound/season-03/BTS-031/article.md) | Que pistas participam da avaliação musical? |

Ciano identifica transporte e processamento digital; vermelho marca o ramo de falha em BTS-029; os trechos analógicos de BTS-030 recebem âmbar. A propagação acústica está nomeada como som no ar. Os diagramas são conceituais, sem dados experimentais apresentados como desenho. O parser existente aceitou os 46 diagramas, que geraram SVG em memória; os grafos foram conferidos como acíclicos. Não houve inspeção visual em navegador.

## Revisão autoral dos 43 artigos — 2026-12-08

A humanização preservou os 46 diagramas e suas funções. As novas versões usam os mesmos IDs, títulos e âncoras das figuras; a reescrita de BTS-012 mantém o diagrama já preparado na entrega inicial da Temporada 3. O texto e os diagramas passam pela conferência final conjunta, sem geração de raster ou mudança de identidade do site.

## Diagramas da Temporada 4 — 2026-12-09

Nove diagramas Mermaid editáveis, um por artigo; 55 nas cinco temporadas. Ciano identifica processamento digital e coordenação; vermelho marca o ramo de prazo perdido em BTS-034. As legendas distinguem caminhos alternativos, modelos numéricos e funções. Nenhum diagrama é resultado medido.

| Artigo | Função visual |
| --- | --- |
| [BTS-032](behind-the-sound/season-04/BTS-032/article.md) | Valores, parâmetros, estado e saída. |
| [BTS-033](behind-the-sound/season-04/BTS-033/article.md) | Trabalho pronto, eventos e execução. |
| [BTS-034](behind-the-sound/season-04/BTS-034/article.md) | Espera, processamento e entrega antes ou depois do prazo. |
| [BTS-035](behind-the-sound/season-04/BTS-035/article.md) | Margem adicional e escolha de configuração. |
| [BTS-036](behind-the-sound/season-04/BTS-036/article.md) | Ramos independentes e soma dependente. |
| [BTS-037](behind-the-sound/season-04/BTS-037/article.md) | Alternativas de realização da tarefa. |
| [BTS-038](behind-the-sound/season-04/BTS-038/article.md) | Código, recursos e compatibilidade no host. |
| [BTS-039](behind-the-sound/season-04/BTS-039/article.md) | Acesso a dados e coordenação dos buffers. |
| [BTS-040](behind-the-sound/season-04/BTS-040/article.md) | Uso definido, preparação e verificação. |

A compatibilidade com o parser existente é registrada na [revisão da temporada](behind-the-sound/season-04/REVIEW.md). Não houve geração de raster ou inspeção visual em navegador.

## Temporada 5 — 2026-12-09

Catorze diagramas Mermaid novos, um por artigo; biblioteca com 69 diagramas. Aplicação da paleta semântica a sinal e processamento digitais. São representações conceituais, sem resultados medidos, imagens raster ou interações implementadas. O retorno do delay é aberto numa passagem futura para preservar o grafo acíclico do parser.

| Artigo | Pergunta do diagrama |
| --- | --- |
| [BTS-041](behind-the-sound/season-05/BTS-041/article.md) | O que continua trabalhando quando você fecha a janela do efeito? |
| [BTS-042](behind-the-sound/season-05/BTS-042/article.md) | Por que o mesmo efeito aparece em formatos diferentes no instalador? |
| [BTS-043](behind-the-sound/season-05/BTS-043/article.md) | Por que o chiado some entre as frases, mas pode continuar debaixo da guitarra? |
| [BTS-044](behind-the-sound/season-05/BTS-044/article.md) | Como um cálculo consegue mudar o corpo ou o brilho de uma nota? |
| [BTS-045](behind-the-sound/season-05/BTS-045/article.md) | Por que a mesma frase pode parecer mais firme depois de comprimida? |
| [BTS-046](behind-the-sound/season-05/BTS-046/article.md) | Onde fica uma nota enquanto esperamos sua repetição? |
| [BTS-047](behind-the-sound/season-05/BTS-047/article.md) | Como uma voz gravada de perto passa a sugerir uma sala? |
| [BTS-048](behind-the-sound/season-05/BTS-048/article.md) | Como um pequeno arquivo muda tanto o som de uma guitarra? |
| [BTS-049](behind-the-sound/season-05/BTS-049/article.md) | Como um programa pode responder à palhetada de maneiras diferentes? |
| [BTS-050](behind-the-sound/season-05/BTS-050/article.md) | Como gravações ajudam um modelo a responder a uma frase que ele nunca ouviu? |
| [BTS-051](behind-the-sound/season-05/BTS-051/article.md) | Por que uma distorção pode calcular o áudio numa taxa maior que a da sessão? |
| [BTS-052](behind-the-sound/season-05/BTS-052/article.md) | Como uma cadeia pode trabalhar em mais de uma taxa sem mudar a sessão? |
| [BTS-053](behind-the-sound/season-05/BTS-053/article.md) | Por que misturar uma cópia tratada pode mudar mais do que a quantidade de efeito? |
| [BTS-054](behind-the-sound/season-05/BTS-054/article.md) | O que um efeito está esperando quando a CPU ainda parece ter folga? |

## Temporada 6 — 2026-12-09

Dez diagramas conceituais Mermaid, um por texto; acervo com 79 diagramas. Usam o subconjunto TD acíclico e a paleta semântica existente. As setas de método e de distribuição de trabalho são identificadas nas legendas: não representam todas o mesmo tipo de fluxo de áudio. Não há gráfico de resultado medido, recurso interativo ou raster novo.

| Artigo | Pergunta do diagrama |
| --- | --- |
| [BTS-055](behind-the-sound/season-06/BTS-055/article.md) | Que teste responde à dificuldade que você está sentindo ao tocar? |
| [BTS-056](behind-the-sound/season-06/BTS-056/article.md) | O que uma comparação de duas interfaces revela sobre o conector? |
| [BTS-057](behind-the-sound/season-06/BTS-057/article.md) | O que precisa ficar igual quando comparamos taxas de amostragem? |
| [BTS-058](behind-the-sound/season-06/BTS-058/article.md) | O que um tempo em microssegundos conta sobre o efeito que você quer usar? |
| [BTS-059](behind-the-sound/season-06/BTS-059/article.md) | Esse intervalo pertence ao cabo USB ou é realmente o prazo do seu efeito? |
| [BTS-060](behind-the-sound/season-06/BTS-060/article.md) | Por que somar tempos de plugins isolados pode errar o custo do rig? |
| [BTS-061](behind-the-sound/season-06/BTS-061/article.md) | Por que oito caminhos independentes não viram automaticamente oito vezes a capacidade? |
| [BTS-062](behind-the-sound/season-06/BTS-062/article.md) | O que uma sessão sem estalos permite afirmar sobre a próxima apresentação? |
| [BTS-063](behind-the-sound/season-06/BTS-063/article.md) | O que existe entre o tempo do efeito isolado e o tempo do caminho real? |
| [BTS-064](behind-the-sound/season-06/BTS-064/article.md) | Qual é a menor espera que ainda permite tocar a música inteira? |
