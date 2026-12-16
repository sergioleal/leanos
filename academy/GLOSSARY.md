# Glossário compartilhado

Vocabulário cumulativo de Behind the Sound, com o artigo de origem de cada explicação. **Atualização:** 2026-12-08. A base analógica acompanha A01 v0.6 e A02–A12 v0.4; a base digital acompanha BTS-001–BTS-010 v0.1. As ressalvas, demonstrações e referências completas ficam nos artigos.

## Convenções editoriais

| Termo | Uso |
| --- | --- |
| Inscenity Academy | Iniciativa educacional do ecossistema Inscenity. |
| Behind the Sound | Série sobre a engenharia da cadeia de áudio. |
| L1 — Conceitual | Fenômeno, relação com a prática musical e importância. |
| L2 — Técnico | Funcionamento, arquitetura, especificações e exemplos. |
| L3 — Engenharia | Matemática, protocolos, algoritmos, metodologia e evidências quando pertinentes. |
| Mapa mestre | Diagrama funcional de referência, retomado pelos artigos. |

Origem dessas convenções: [plano v0.2](PLANO_INSCENITY_ACADEMY_v0.2.md), §§1, 4 e 5.

## Entrada pelo músico

| Se você percebe… | Pense primeiro em… | Termo e aprofundamento |
| --- | --- | --- |
| A nota ficou mais alta em altura | Mais ciclos no mesmo tempo, não necessariamente maior amplitude. | Frequência, A02. |
| O cabo mudou o brilho | Interação entre captador, capacitância do cabo e entrada. | Capacitância e impedância, A03. |
| Volume menor mas drive permanece | A redução posterior não desfaz o recorte anterior. | Ganho, headroom e clipping, A04. |
| A resposta muda ao trocar pedais | Cada efeito passou a receber um sinal já modificado pelo anterior. | Ordem e não linearidade, A06. |
| A gravação direta não soa como a caixa | O ponto de retirada deixou etapas fora da captura. | DI e microfone, A09. |
| O som chega depois ao se afastar | O som leva tempo para percorrer a distância no ar. | Propagação e latência, A11. |

As definições abaixo são consulta, não pré-requisito de leitura. Os artigos explicam os fenômenos a partir da prática com instrumentos; [ANALOGIES.md](ANALOGIES.md) preserva candidatas e decisões anteriores.

## Termos técnicos

| Termo | Definição de consulta | Aprofundamento e fontes |
| --- | --- | --- |
| Som | Variação mecânica que se propaga num meio. No ar, pequenas compressões e expansões chegam ao ouvido como variações de pressão. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Sinal elétrico de áudio | Variação elétrica que representa o som ou a execução. É o que segue pelo cabo entre os equipamentos. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Transdutor | Dispositivo que transforma uma forma de energia em outra: o microfone transforma som em sinal elétrico; o alto-falante faz a passagem para movimento e som. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Forma de onda | Desenho de como uma grandeza varia no tempo, por exemplo a tensão na saída de um captador. Os eixos dizem o que foi desenhado e em quais unidades. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Frequência | Quantas vezes uma oscilação se repete por segundo. Uma vibração de 440 Hz completa 440 ciclos em um segundo. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Período | Tempo de um ciclo. Em 440 Hz, cada ciclo dura cerca de 2,27 ms; a relação é T = 1/f. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Amplitude | Tamanho da variação. Uma corda pode vibrar com mais amplitude sem mudar de nota; volume percebido depende também de outros fatores. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Fase | Relação entre posições de oscilações: se sobem juntas ou se uma está descendo enquanto a outra sobe. Importa para entender sua soma. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Fundamental | Frequência que serve de base a uma sequência harmônica. No exemplo de 110, 220 e 330 Hz, a base é 110 Hz. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Senoide | Sinal simples de uma única frequência, com oscilação regular e suave. É útil para estudar separadamente o que uma nota real mistura. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Harmônico | Vibração cuja frequência acompanha uma base em proporção inteira: numa base de 110 Hz, a sequência inclui 110, 220, 330 e 440 Hz. A mistura ajuda a dar caráter à nota. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Captador magnético | Usa ímãs e uma bobina para produzir tensão a partir do movimento de uma corda apropriada. Não depende de ouvir o instrumento pelo ar. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Tensão | Diferença elétrica entre dois pontos, medida em volts. Na saída do captador, varia com a vibração da corda. | [BTS-A03](behind-the-sound/season-00/BTS-A03/article.md) |
| Corrente | Movimento de carga elétrica, medido em amperes. A ligação pode exigir corrente para acompanhar as variações de tensão. | [BTS-A03](behind-the-sound/season-00/BTS-A03/article.md) |
| Impedância | Relação entre tensão e corrente num sinal alternado. Ajuda a entender quanto uma ligação exige da fonte; varia com a frequência e é expressa em ohms. | [BTS-A03](behind-the-sound/season-00/BTS-A03/article.md) |
| Capacitância | Propriedade que permite acumular cargas opostas entre condutores separados. No cabo, sua carga muda com a tensão e exige corrente; é medida em farads. | [BTS-A03](behind-the-sound/season-00/BTS-A03/article.md) |
| Carga | Circuito ou dispositivo conectado à saída de uma fonte; pode ser uma entrada de sinal ou um alto-falante, com requisitos distintos. | [BTS-A03](behind-the-sound/season-00/BTS-A03/article.md) |
| Ganho | Relação entre o que saiu e o que entrou. Passar de 0,1 V para 1 V significa ganho de tensão de dez vezes, não volume percebido dez vezes maior. | [BTS-A04](behind-the-sound/season-00/BTS-A04/article.md) |
| Nível de sinal | Medida da intensidade elétrica do sinal, com referência e método definidos. Pico e RMS, por exemplo, não descrevem o mesmo valor. | [BTS-A04](behind-the-sound/season-00/BTS-A04/article.md) |
| RMS | Valor eficaz de um sinal variável. Numa resistência ideal, corresponde à tensão contínua de igual valor que produziria a mesma potência média. | [BTS-A04](behind-the-sound/season-00/BTS-A04/article.md) |
| dBu / dBV | Níveis de tensão referidos respectivamente a aproximadamente 0,775 V RMS e 1 V RMS. | [BTS-A04](behind-the-sound/season-00/BTS-A04/article.md) |
| Headroom | Folga entre o nível usado como referência e um limite definido. Picos mais fortes podem consumir essa margem e chegar à distorção. | [BTS-A04](behind-the-sound/season-00/BTS-A04/article.md) |
| Clipping | Recorte dos picos quando um estágio não consegue entregar a variação solicitada. Baixar o sinal depois não desfaz o recorte. | [BTS-A04](behind-the-sound/season-00/BTS-A04/article.md) |
| Gain staging | Ajuste dos níveis ao longo dos aparelhos: criar distorção onde ela é desejada e evitar sobrecarga nas entradas que devem continuar limpas. | [BTS-A04](behind-the-sound/season-00/BTS-A04/article.md) |
| Buffer analógico | Circuito que recebe o sinal exigindo pouco da fonte e entrega o sinal ao trecho seguinte com outras condições de saída. Pode fazer isso sem aumentar a tensão. | [BTS-A05](behind-the-sound/season-00/BTS-A05/article.md) |
| True bypass | Ligação que desvia do circuito de efeito quando o pedal está desligado, conforme o projeto. Os cabos continuam conectados. | [BTS-A05](behind-the-sound/season-00/BTS-A05/article.md) |
| Filtro | Altera a proporção entre frequências e pode mudar suas relações de fase. Um passa-baixas, por exemplo, reduz os agudos em relação à parte mais grave. | [BTS-A05](behind-the-sound/season-00/BTS-A05/article.md) |
| Saturação | Região de funcionamento em que aumentar a entrada deixa de aumentar a saída proporcionalmente. A forma do sinal pode mudar. | [BTS-A05](behind-the-sound/season-00/BTS-A05/article.md) |
| BBD | Linha de atraso analógica que transfere carga por estágios comandados por um relógio. Ter esse clock não exige transformar o áudio em números. | [BTS-A05](behind-the-sound/season-00/BTS-A05/article.md) |
| Série / paralelo | Em série, uma saída alimenta o próximo bloco; em paralelo, ramos derivados de uma fonte são combinados conforme o roteamento. | [BTS-A06](behind-the-sound/season-00/BTS-A06/article.md) |
| Loop de efeitos | Ponto de inserção externo em um equipamento; posição, nível e operação dependem do projeto. | [BTS-A06](behind-the-sound/season-00/BTS-A06/article.md) |
| Pré-amplificador | Recebe o sinal para as etapas seguintes. Num amplificador de instrumento, pode aumentar o sinal, ajustar tonalidade e produzir distorção. | [BTS-A07](behind-the-sound/season-00/BTS-A07/article.md) |
| Amplificador de potência | Usa energia da alimentação para acionar o alto-falante conforme o sinal musical. Precisa fornecer a tensão e a corrente exigidas pela carga. | [BTS-A07](behind-the-sound/season-00/BTS-A07/article.md) |
| Classe D | Operação com estágio de saída chaveado; a letra D não implica, por si só, áudio digital. | [BTS-A07](behind-the-sound/season-00/BTS-A07/article.md) |
| Impedância nominal | Valor de referência de uma carga que não substitui sua variação real de impedância com a frequência. | [BTS-A08](behind-the-sound/season-00/BTS-A08/article.md) |
| Sensibilidade de alto-falante | Quanto som ele produz com uma entrada e uma distância de referência. É diferente de quantos watts pode suportar. | [BTS-A08](behind-the-sound/season-00/BTS-A08/article.md) |
| Resposta em frequência | Mostra quanto cada faixa aparece na saída para uma entrada e condição de teste definidas. Não descreve qualquer sala ou direção de escuta. | [BTS-A08](behind-the-sound/season-00/BTS-A08/article.md) |
| Ressonância | Resposta que favorece certas vibrações, podendo destacá-las ou fazê-las durar mais. Captador, alto-falante, gabinete e sala têm comportamentos próprios. | [BTS-A08](behind-the-sound/season-00/BTS-A08/article.md) |
| DI | Recebe uma saída elétrica e a adapta para outra entrada, frequentemente de microfone balanceada. Uma DI comum não capta a caixa pelo ar. | [BTS-A09](behind-the-sound/season-00/BTS-A09/article.md) |
| Conexão balanceada | Usa caminhos de sinal com impedâncias equivalentes em relação à referência e uma entrada que responde à diferença. Pode rejeitar interferências comuns aos dois caminhos. | [BTS-A09](behind-the-sound/season-00/BTS-A09/article.md) |
| Modo comum / CMRR | Modo comum é a parcela semelhante nas duas entradas; CMRR expressa a capacidade de rejeitá-la sob condições especificadas. | [BTS-A09](behind-the-sound/season-00/BTS-A09/article.md) |
| Phantom power | Alimentação elétrica por uma interligação de áudio apropriada, usada por equipamentos compatíveis; não equivale à fonte de pedal. | [BTS-A09](behind-the-sound/season-00/BTS-A09/article.md) |
| SNR | Compara sinal e ruído em condições definidas. Aumentar os dois juntos não melhora essa relação. | [BTS-A10](behind-the-sound/season-00/BTS-A10/article.md) |
| Loop de terra | Trajeto fechado de referências e interconexões que pode permitir correntes perturbadoras; não é a causa obrigatória de todo hum. | [BTS-A10](behind-the-sound/season-00/BTS-A10/article.md) |
| Realimentação acústica | O som reproduzido volta à captação e é amplificado novamente. Se o ciclo reforçar certas frequências suficientemente, elas podem crescer até o apito. | [BTS-A10](behind-the-sound/season-00/BTS-A10/article.md) |
| Atraso de grupo | Medida relacionada à inclinação da fase com a frequência angular em um modelo linear; não equivale sempre a um atraso fixo de toda a forma de onda. | [BTS-A11](behind-the-sound/season-00/BTS-A11/article.md) |
| Latência | Tempo entre eventos ou pontos de referência explicitados no percurso de áudio; precisa de método e condições. | [BTS-A11](behind-the-sound/season-00/BTS-A11/article.md) |
| ADC / DAC | ADC transforma o sinal analógico numa representação numérica; DAC transforma os dados numa saída analógica. | [BTS-A12](behind-the-sound/season-00/BTS-A12/article.md) |
| Taxa de amostragem | Quantidade de amostras por segundo: 48 kHz significa 48 mil observações por segundo, não uma nota de 48 mil vibrações por segundo. | [BTS-A12](behind-the-sound/season-00/BTS-A12/article.md) |
| Quantização | Representação da amplitude usando valores disponíveis com precisão limitada, em vez de detalhes infinitos. | [BTS-A12](behind-the-sound/season-00/BTS-A12/article.md) |
| IR | Resposta ao impulso: descreve como um sistema responde a uma excitação breve ideal. O processamento pode aplicá-la a outros sinais; uma IR fixa não inclui toda saturação ou mudança com o nível. | [BTS-A12](behind-the-sound/season-00/BTS-A12/article.md) |
| Plugin | Componente de software executado em um programa compatível para realizar uma função, como processamento de áudio. | [BTS-A12](behind-the-sound/season-00/BTS-A12/article.md) |

Atualizar uma definição quando a revisão do artigo de origem exigir correção. Evitar explicações concorrentes: o glossário resume; o artigo desenvolve e documenta.

## Conceitos desenvolvidos na Temporada 1

Consulta rápida depois da leitura. As explicações completas e as condições estão nos artigos; esta tabela não é pré-requisito para entendê-los.

| Termo | Uso e significado | Artigo de origem |
| --- | --- | --- |
| DAW | Programa de gravação, edição, processamento e reprodução de áudio. | [BTS-001](behind-the-sound/season-01/BTS-001/article.md) |
| Monitoração por software | Escuta da entrada depois do percurso pelo programa e seus efeitos. | [BTS-001](behind-the-sound/season-01/BTS-001/article.md) |
| Monitoração direta | Escuta por um caminho local que evita a volta pelo computador. Pode ser analógico ou digital e tem tempos próprios. | [BTS-001](behind-the-sound/season-01/BTS-001/article.md) |
| API de áudio | Conjunto de operações que permite ao programa solicitar dispositivos, canais, formatos e troca de amostras. | [BTS-002](behind-the-sound/season-01/BTS-002/article.md) |
| Driver | Software que participa do controle e da transferência de dados do dispositivo para o sistema. Não é o mesmo que uma API ou o cabo de transporte. | [BTS-002](behind-the-sound/season-01/BTS-002/article.md) |
| ASIO / Core Audio / ALSA | Nomes de padrão ou infraestrutura em arquiteturas diferentes; não são três placas físicas nem garantias universais de desempenho. | [BTS-002](behind-the-sound/season-01/BTS-002/article.md) |
| WASAPI | API de áudio do Windows; os modos e a implementação mudam o caminho usado pelo aplicativo. | [BTS-002](behind-the-sound/season-01/BTS-002/article.md) |
| Buffer digital | Memória para amostras enquanto as etapas de áudio recebem, processam e entregam grupos de dados. N/fs informa o tempo nominal de um grupo, não todo o percurso. | [BTS-002](behind-the-sound/season-01/BTS-002/article.md) |
| Firmware | Software que roda no próprio equipamento para controlar suas operações; tem outro lugar que o driver do computador. | [BTS-003](behind-the-sound/season-01/BTS-003/article.md) |
| Hi-Z | Entrada de impedância alta, útil para receber fontes como guitarra passiva exigindo pouca corrente do captador. | [BTS-004](behind-the-sound/season-01/BTS-004/article.md) |
| EIN | Ruído equivalente de entrada: refere o ruído à entrada considerando o ganho. Exige condições de fonte, ganho, banda e ponderação. | [BTS-004](behind-the-sound/season-01/BTS-004/article.md) |
| Pad | Atenuação prevista no circuito para reduzir o sinal antes de certas etapas; não corrige sobrecarga que ocorreu antes dele. | [BTS-004](behind-the-sound/season-01/BTS-004/article.md) |
| Amostragem | Escolha dos instantes em que o sinal é representado; a precisão dos valores é outra questão, a quantização. | [BTS-005](behind-the-sound/season-01/BTS-005/article.md) |
| Decimação / interpolação | Redução ou aumento de taxa, com a filtragem adequada, em conversão ou processamento multitaxa. | [BTS-005](behind-the-sound/season-01/BTS-005/article.md) |
| Frequência de Nyquist | Metade da taxa de amostragem. Na faixa de áudio considerada, o sinal precisa estar limitado abaixo dela, com condições de filtragem. | [BTS-006](behind-the-sound/season-01/BTS-006/article.md) |
| Aliasing | Ambiguidade em que frequências diferentes produzem amostras equivalentes; pode fazer conteúdo fora da faixa aparecer dentro dela. | [BTS-006](behind-the-sound/season-01/BTS-006/article.md) |
| Oversampling | Trabalho temporário numa taxa maior, com filtros e retorno à taxa necessária. Pode ocorrer no conversor ou num plugin, sem alterar toda a taxa do projeto. | [BTS-007](behind-the-sound/season-01/BTS-007/article.md) |
| PCM | Representação de áudio por valores de amplitude das amostras; a organização do arquivo e o transporte precisam ser especificados separadamente. | [BTS-007](behind-the-sound/season-01/BTS-007/article.md) |
| Dither | Ruído controlado usado antes de uma quantização para tratar o erro dependente do sinal. Não remove ruído analógico ou clipping anterior. | [BTS-008](behind-the-sound/season-01/BTS-008/article.md) |
| Ponto flutuante | Representação por valor significativo e escala. Faixa de magnitude maior não equivale a precisão infinita nem a entrada analógica sem limites. | [BTS-008](behind-the-sound/season-01/BTS-008/article.md) |
| dBFS | Nível referido à escala digital convencional; 0 dBFS não é silêncio. Valores float podem exceder essa referência sem tornar o hardware ilimitado. | [BTS-008](behind-the-sound/season-01/BTS-008/article.md) |
| Clock de amostragem | Referência que organiza os instantes de conversão; não é o andamento musical em BPM. | [BTS-009](behind-the-sound/season-01/BTS-009/article.md) |
| Word clock | Referência de sincronização por uma conexão dedicada; não transporta as amostras de áudio. | [BTS-009](behind-the-sound/season-01/BTS-009/article.md) |
| Deriva / jitter | Deriva é o afastamento acumulado de contagens; jitter é a variação dos instantes em relação ao ritmo esperado. Distinguir clock de conversão de chegada de dados. | [BTS-009](behind-the-sound/season-01/BTS-009/article.md) |
| Conversão assíncrona de taxa | Recalcula amostras para passar entre domínios de tempo independentes; exige essa função na arquitetura. | [BTS-009](behind-the-sound/season-01/BTS-009/article.md) |
| THD / THD+N | THD reúne distorção harmônica segundo uma referência; THD+N inclui também ruído na banda medida. | [BTS-010](behind-the-sound/season-01/BTS-010/article.md) |
| SINAD | Relação entre sinal e ruído mais distorção, conforme a definição usada. Conferir banda, referência e convenção antes de comparar. | [BTS-010](behind-the-sound/season-01/BTS-010/article.md) |
| Loopback | Caminho de saída que retorna à entrada para um teste ou roteamento. Uma medida por esse caminho combina as limitações dos trechos envolvidos. | [BTS-010](behind-the-sound/season-01/BTS-010/article.md) |

## Transportes e conexões — Temporada 2

Consulta cumulativa; as explicações completas estão nos artigos.

| Termo | Significado no contexto | Origem |
| --- | --- | --- |
| Host / endpoint / IN e OUT | O host organiza as transferências USB. Endpoints são pontos lógicos de comunicação do dispositivo; IN entra no host e OUT sai dele. | [BTS-011](behind-the-sound/season-02/BTS-011/article.md) |
| Serviço isócrono USB | Transferência periódica destinada a dados com exigência temporal. Reserva recursos, mas não garante recuperar um erro antes do prazo de reprodução. | [BTS-011](behind-the-sound/season-02/BTS-011/article.md) |
| Quadro USB / microquadro / quadro de áudio | Full-Speed usa quadros de 1 ms; High-Speed, microquadros de 125 µs. Um quadro de áudio reúne uma amostra de cada canal; não é a mesma unidade. | [BTS-011](behind-the-sound/season-02/BTS-011/article.md) |
| UAC / descritores | USB Audio Class define regras comuns de funções de áudio. Descritores informam as capacidades do dispositivo ao driver; classe, barramento e conector são informações distintas. | [BTS-012](behind-the-sound/season-02/BTS-012/article.md) |
| Tunelamento | Transporte de um protocolo dentro de outra ligação. Thunderbolt pode levar PCIe entre controladores; um periférico USB num dock é outro caminho. | [BTS-013](behind-the-sound/season-02/BTS-013/article.md) |
| DMA | Movimentação de dados entre dispositivo e memória sem exigir cópia de cada valor pela CPU. O driver prepara os recursos e coordena o acesso; DMA também existe em outras arquiteturas. | [BTS-014](behind-the-sound/season-02/BTS-014/article.md) |
| Lane / MSI | Lane é uma via da ligação PCIe, não um canal musical. MSI sinaliza uma interrupção por mensagem; a organização não exige um aviso por amostra. | [BTS-014](behind-the-sound/season-02/BTS-014/article.md) |
| I²S / SD / SCK ou BCLK / WS | Ligação serial entre circuitos. SD leva bits; SCK organiza seu ritmo; WS distingue posições dos canais no fluxo estéreo básico. MCLK, quando exigido pelo componente, não é um quarto sinal obrigatório do I²S básico. | [BTS-015](behind-the-sound/season-02/BTS-015/article.md) |
| ADAT óptico / S/MUX | Uma ligação ADAT pode levar oito canais a 44,1/48 kHz. S/MUX usa posições para taxas maiores, reduzindo canais por ligação; os modos precisam ser suportados nas duas pontas. | [BTS-016](behind-the-sound/season-02/BTS-016/article.md) |
| S/PDIF / AES3 / MADI | Formatos de transporte digital entre equipamentos. S/PDIF e AES3 levam dois canais no uso PCM convencional; MADI reúne muitos canais. Meio físico, taxa, modos e clock precisam combinar. | [BTS-016](behind-the-sound/season-02/BTS-016/article.md) |
| Dante / AES67 / AVB | Dante é tecnologia da Audinate; AES67 define condições de interoperabilidade de áudio sobre IP; AVB reúne padrões de sincronização e tráfego. Os três nomes têm papéis diferentes. | [BTS-017](behind-the-sound/season-02/BTS-017/article.md) |
| PTP / buffer de recepção | PTP sincroniza referências de tempo, com versões e parâmetros compatíveis. O buffer dá margem à variação de chegada dos dados; não substitui sincronização nem recupera áudio que perdeu seu prazo. | [BTS-017](behind-the-sound/season-02/BTS-017/article.md) |
| Serialização / capacidade / vazão / latência | Serialização é o envio dos bits em sequência. Capacidade limita quanto pode passar; vazão descreve quanto passa num intervalo; latência acompanha o tempo entre pontos definidos. Uma taxa maior pode ajudar quando havia congestionamento. | [BTS-019](behind-the-sound/season-02/BTS-019/article.md) |
| Capacidade e ocupação do buffer | Espaço reservado não é necessariamente espaço ocupado. A espera depende dos dados mantidos e da forma de serviço, não apenas do máximo que cabe. | [BTS-019](behind-the-sound/season-02/BTS-019/article.md) |

## Latência e regularidade — Temporada 3

| Termo | Significado no contexto | Origem |
| --- | --- | --- |
| Latência de entrada / saída / ida e volta | Tempos entre fronteiras definidas de captura, reprodução ou percurso combinado. Informar os pontos e o roteamento; um teclado virtual pode não passar pela captura analógica. | [BTS-020](behind-the-sound/season-03/BTS-020/article.md) |
| Tempo nominal do grupo | N/fs: duração de N quadros à taxa fs. Não é automaticamente o prazo de cada tarefa ou a latência completa. | [BTS-021](behind-the-sound/season-03/BTS-021/article.md) |
| Lookahead | Retenção do sinal para que o algoritmo observe um trecho posterior antes de liberar a saída. Em áudio ao vivo, informação futura precisa primeiro existir. | [BTS-023](behind-the-sound/season-03/BTS-023/article.md) |
| Margem adicional / safety buffer | Reserva organizada pela implementação para acomodar condições de entrega. Não tem tamanho universal nem pode ser deduzida de um residual sem isolar o caminho. | [BTS-023](behind-the-sound/season-03/BTS-023/article.md) |
| Latência reportada / medida | Informação fornecida ao programa e observação por um método de teste. As fronteiras precisam corresponder; reportada não significa necessariamente errada, medida não significa necessariamente bem medida. | [BTS-026](behind-the-sound/season-03/BTS-026/article.md) |
| Compensação de latência | Organização temporal de material e rotas com base nos atrasos conhecidos. Alinhar uma gravação não reduz retroativamente a espera ouvida ao tocar. | [BTS-026](behind-the-sound/season-03/BTS-026/article.md) |
| Correlação cruzada | Comparação de sequências em diferentes deslocamentos para localizar semelhança. Sinal periódico, ruído e transformações podem tornar a interpretação ambígua. | [BTS-027](behind-the-sound/season-03/BTS-027/article.md) |
| Jitter de entrega / de conversão | Variação de tempos observados na entrega ou execução e variação dos instantes de conversão são medidas distintas. Buffers podem absorver variação de chegada dentro de limites. | [BTS-028](behind-the-sound/season-03/BTS-028/article.md) |
| Percentil / maior valor observado | Resumo de uma posição na distribuição e extremo da coleção medida. Declarar método, amostra e condições; nenhum deles garante sozinho o pior caso futuro. | [BTS-028](behind-the-sound/season-03/BTS-028/article.md) |
| Underrun / overrun / XRUN | Falta de dados a tempo na reprodução ou esgotamento do espaço de captura ainda não retirado. XRUN nomeia essas condições no contexto ALSA; o evento não identifica sozinho a causa. | [BTS-029](behind-the-sound/season-03/BTS-029/article.md) |
| Propagação acústica | Tempo do som entre pontos no ar, aproximadamente distância/velocidade nas condições do modelo. | [BTS-030](behind-the-sound/season-03/BTS-030/article.md) |
| Detecção / preferência / desempenho | Distinguir configurações, avaliar qualidade e executar uma tarefa são observações diferentes. Um estudo não estabelece automaticamente um limiar universal de latência. | [BTS-031](behind-the-sound/season-03/BTS-031/article.md) |

## Computador e processamento — Temporada 4

| Termo | Significado no contexto | Origem |
| --- | --- | --- |
| Estado e parâmetros do efeito | Parâmetros são escolhas de controle; estado é informação conservada entre cálculos, como material já guardado num delay. | [BTS-032](behind-the-sound/season-04/BTS-032/article.md) |
| Tarefa / escalonamento | Trabalho que pode executar ou esperar; escalonamento organiza sua execução nos recursos disponíveis. | [BTS-033](behind-the-sound/season-04/BTS-033/article.md) |
| Interrupção | Aviso de um evento a tratar. A notificação não substitui transferência, processamento e entrega da aplicação. | [BTS-033](behind-the-sound/season-04/BTS-033/article.md) |
| Prazo / tempo de resposta | Quando o resultado é necessário e quanto decorre da solicitação até a entrega. Tempo de resposta pode incluir espera e execução. | [BTS-034](behind-the-sound/season-04/BTS-034/article.md) |
| Bloqueio / herança de prioridade | Uma tarefa pode aguardar um recurso ocupado; herança pode elevar temporariamente a prioridade de quem o retém, sem eliminar a dependência. | [BTS-034](behind-the-sound/season-04/BTS-034/article.md) |
| Determinismo temporal | Previsibilidade de limites sob condições definidas; não é sinônimo de média pequena ou máximo observado num ensaio. | [BTS-034](behind-the-sound/season-04/BTS-034/article.md) |
| Grafo e caminho crítico | Conexões expressam dependências. A sequência que limita a entrega não é encurtada apenas pela existência de núcleos livres em outras partes. | [BTS-036](behind-the-sound/season-04/BTS-036/article.md) |
| DSP dedicado / GPU / FPGA | Processador especializado em sinais, recursos de cálculo paralelo e lógica configurável são formas diferentes de organizar uma implementação. CPU também pode realizar DSP. | [BTS-037](behind-the-sound/season-04/BTS-037/article.md) |
| ISA / compilação nativa | Instruções entendidas pelo processador e código preparado para esse destino. Sistema, bibliotecas e formato do efeito também condicionam compatibilidade. | [BTS-038](behind-the-sound/season-04/BTS-038/article.md) |
| SIMD / Neon / AVX | Uma instrução pode operar sobre vários dados; Neon e AVX são recursos de famílias compatíveis. Algoritmo e software precisam aproveitá-los; não é ganho proporcional garantido. | [BTS-038](behind-the-sound/season-04/BTS-038/article.md) |
| Cache de CPU / cache de arquivos | Cópias rápidas de instruções ou dados e mecanismo do sistema para acesso a arquivos são estruturas diferentes. Capacidade de RAM não resume o tempo de acesso. | [BTS-039](behind-the-sound/season-04/BTS-039/article.md) |
| Sistema dedicado ao áudio | Projeto voltado a um uso musical definido, com escolhas de recursos e políticas. Inicialização, continuidade, latência e recuperação precisam de observações próprias. | [BTS-040](behind-the-sound/season-04/BTS-040/article.md) |

## Conceitos consolidados na Temporada 5 — 2026-12-09

| Termo | Explicação e condição | Origem |
| --- | --- | --- |
| Host e plugin | Programa que organiza o áudio e módulo que recebe dados e devolve processamento; o formato organiza a integração. | [BTS-041](behind-the-sound/season-05/BTS-041/article.md) |
| Estado de execução / preset | Histórico usado durante o áudio e dados persistidos para recuperar uma configuração não são necessariamente o mesmo conjunto. | [BTS-041](behind-the-sound/season-05/BTS-041/article.md) |
| Gate / histerese | Atenuação comandada pelo nível; limiares distintos de abertura e fechamento podem evitar alternância perto do ponto de decisão. | [BTS-043](behind-the-sound/season-05/BTS-043/article.md) |
| Envoltória de nível / sidechain | Medida que acompanha a força do sinal e caminho usado para orientar o controle; esse caminho não precisa ser somado à saída. | [BTS-043](behind-the-sound/season-05/BTS-043/article.md) |
| FIR / IIR | Filtros que usam combinação finita da entrada ou também reutilizam saídas anteriores. A sigla não determina sozinha fase linear ou latência do plugin. | [BTS-044](behind-the-sound/season-05/BTS-044/article.md) |
| Ratio / makeup gain | Relação entre variações de nível na região de compressão e ganho aplicado para compensar redução; não são a mesma ação. | [BTS-045](behind-the-sound/season-05/BTS-045/article.md) |
| Atraso fracionário | Leitura entre posições de amostras, obtida por interpolação; o método influencia a resposta. | [BTS-046](behind-the-sound/season-05/BTS-046/article.md) |
| RT60 | Tempo associado a um decaimento de 60 dB, com condições e frequência relevantes; não marca desaparecimento absoluto. | [BTS-047](behind-the-sound/season-05/BTS-047/article.md) |
| Convolução / IR | Soma de respostas deslocadas e proporcionais às amostras recebidas. Uma IR fixa descreve uma resposta linear invariante no tempo. | [BTS-048](behind-the-sound/season-05/BTS-048/article.md) |
| Modelagem física / comportamental | Abordagens que partem das relações do circuito ou ajustam a relação entre entradas e saídas, com possibilidades intermediárias. | [BTS-049](behind-the-sound/season-05/BTS-049/article.md) |
| Treino / inferência | Ajustar parâmetros por dados e aplicar os parâmetros prontos a uma nova entrada são etapas distintas. | [BTS-050](behind-the-sound/season-05/BTS-050/article.md) |
| Oversampling local | Conversão temporária para uma taxa maior dentro do processamento, com interpolação e filtragem de retorno. | [BTS-051](behind-the-sound/season-05/BTS-051/article.md) |
| Multitaxa / taxas aninhadas | Partes usam taxas distintas; fatores se multiplicam quando conversões estão aninhadas, não por contar seletores em plugins independentes. | [BTS-052](behind-the-sound/season-05/BTS-052/article.md) |
| Soma coerente / filtro pente | Cópias idênticas alinhadas se reforçam; atraso relativo pode distribuir reforços e cancelamentos pela frequência. | [BTS-053](behind-the-sound/season-05/BTS-053/article.md) |
| Lookahead e compensação | Guardar áudio dá antecedência ao detector; atrasar outros caminhos pode alinhar chegadas, mas não antecipar uma nota ao vivo. | [BTS-054](behind-the-sound/season-05/BTS-054/article.md) |

## Conceitos consolidados na Temporada 6 — 2026-12-09

| Termo | Explicação e condição | Origem |
| --- | --- | --- |
| Loopback físico e fronteiras | O retorno por saída e entrada físicas inclui as etapas atravessadas. Uma medida composta não atribui cada parcela a um componente. | [BTS-055](behind-the-sound/season-06/BTS-055/article.md) |
| Comparação de configurações / de transportes | Observar rigs inteiros e investigar uma mudança de transporte respondem a perguntas diferentes; controles e limites acompanham o resultado. | [BTS-056](behind-the-sound/season-06/BTS-056/article.md) |
| Custo por bloco / por segundo | Tempo de uma chamada e trabalho acumulado em um segundo precisam da taxa e do tamanho do bloco; não são intercambiáveis. | [BTS-057](behind-the-sound/season-06/BTS-057/article.md) |
| Tempo decorrido / tempo de CPU | Espera pode aparecer no primeiro sem representar execução da tarefa. O relógio escolhido deve corresponder à pergunta. | [BTS-058](behind-the-sound/season-06/BTS-058/article.md) |
| Janela efetiva / rampa de carga | Intervalo realmente disponível para a tarefa e aumento documentado de trabalho. Microframe USB não determina sozinho o callback. | [BTS-059](behind-the-sound/season-06/BTS-059/article.md) |
| Custo incremental | Diferença entre configurações sucessivas, incluindo efeitos de contexto; não isola automaticamente o custo puro da etapa inserida. | [BTS-060](behind-the-sound/season-06/BTS-060/article.md) |
| Caminho pronto para a mistura | O conjunto depende dos ramos necessários terminarem; trabalho total de CPU e duração até o conjunto pronto são distintos. | [BTS-061](behind-the-sound/season-06/BTS-061/article.md) |
| Percentil / máximo observado | Posição na coleção ordenada e maior valor coletado; nenhum dos dois é garantia de todas as execuções futuras. | [BTS-062](behind-the-sound/season-06/BTS-062/article.md) |
| Ruído temporal do sistema | Interferência na execução observada por ferramentas como osnoise; não significa chiado no áudio. | [BTS-063](behind-the-sound/season-06/BTS-063/article.md) |
| Mínimo sob função definida | Menor espera que conserva a função e as condições de entrega exigidas; não é apenas o menor número no painel. | [BTS-064](behind-the-sound/season-06/BTS-064/article.md) |
