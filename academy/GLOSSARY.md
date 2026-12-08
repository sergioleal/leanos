# Glossário compartilhado

Vocabulário cumulativo de Behind the Sound, com o artigo de origem de cada explicação. **Atualização:** 2026-12-08. As definições refletem as versões locais da Temporada 0 em revisão; as ressalvas, demonstrações e referências completas ficam nos artigos.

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
| Som | Perturbação mecânica que se propaga em um meio; no ar, envolve variações de pressão. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Sinal elétrico de áudio | Variação elétrica que representa informação sonora, dentro dos limites do sistema. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Transdutor | Dispositivo que converte uma forma de energia em outra, como microfone ou alto-falante. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Forma de onda | Representação de uma grandeza em função do tempo; exige identificar os eixos e as unidades. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Frequência | Número de ciclos por segundo, expresso em hertz (Hz). | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Período | Duração de um ciclo; para oscilação periódica, T = 1/f, em segundos. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Amplitude | Magnitude de uma variação física; não equivale sozinha a volume percebido. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Fase | Posição de uma componente oscilatória em relação a uma referência. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Harmônico | Componente em múltiplo inteiro da frequência fundamental. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Captador magnético | Transdutor em que a interação entre corda ferromagnética, campo e bobina produz sinal elétrico. | [BTS-A02](behind-the-sound/season-00/BTS-A02/article.md) |
| Tensão | Diferença de potencial entre pontos, expressa em volts (V). | [BTS-A03](behind-the-sound/season-00/BTS-A03/article.md) |
| Corrente | Fluxo de carga elétrica, expresso em amperes (A). | [BTS-A03](behind-the-sound/season-00/BTS-A03/article.md) |
| Impedância | Relação entre tensão e corrente em regime alternado; pode variar com a frequência e é expressa em ohms (Ω). | [BTS-A03](behind-the-sound/season-00/BTS-A03/article.md) |
| Capacitância | Propriedade relacionada ao armazenamento de carga e à diferença de potencial, expressa em farads (F). No cabo, participa da carga vista pela fonte. | [BTS-A03](behind-the-sound/season-00/BTS-A03/article.md) |
| Carga | Circuito ou dispositivo conectado à saída de uma fonte; pode ser uma entrada de sinal ou um alto-falante, com requisitos distintos. | [BTS-A03](behind-the-sound/season-00/BTS-A03/article.md) |
| Ganho | Relação entre saída e entrada, com grandeza e condições especificadas. Ganho de tensão não é volume percebido. | [BTS-A04](behind-the-sound/season-00/BTS-A04/article.md) |
| Nível de sinal | Magnitude de um sinal com método e referência definidos, como tensão RMS ou dBu. | [BTS-A04](behind-the-sound/season-00/BTS-A04/article.md) |
| RMS | Valor eficaz: raiz da média do quadrado da grandeza no intervalo considerado. A relação com o pico depende da forma de onda. | [BTS-A04](behind-the-sound/season-00/BTS-A04/article.md) |
| dBu / dBV | Níveis de tensão referidos respectivamente a aproximadamente 0,775 V RMS e 1 V RMS. | [BTS-A04](behind-the-sound/season-00/BTS-A04/article.md) |
| Headroom | Margem entre um nível de referência ou operação e o limite definido, em condições comparáveis. | [BTS-A04](behind-the-sound/season-00/BTS-A04/article.md) |
| Clipping | Limitação da excursão do sinal quando o estágio não consegue reproduzir a saída solicitada. | [BTS-A04](behind-the-sound/season-00/BTS-A04/article.md) |
| Gain staging | Distribuição de níveis pela cadeia conforme as margens e os efeitos desejados. | [BTS-A04](behind-the-sound/season-00/BTS-A04/article.md) |
| Buffer analógico | Circuito que adapta a relação entre fonte e carga, frequentemente com alta impedância de entrada e baixa de saída. | [BTS-A05](behind-the-sound/season-00/BTS-A05/article.md) |
| True bypass | Conexão de bypass que retira o circuito de efeito do trajeto direto, conforme a implementação. | [BTS-A05](behind-the-sound/season-00/BTS-A05/article.md) |
| Filtro | Sistema que altera a resposta de componentes em diferentes frequências, incluindo relações de amplitude e fase. | [BTS-A05](behind-the-sound/season-00/BTS-A05/article.md) |
| Saturação | Operação não linear em que aumentar a entrada deixa de produzir crescimento proporcional da saída; pode ocorrer de formas diferentes. | [BTS-A05](behind-the-sound/season-00/BTS-A05/article.md) |
| BBD | Linha de atraso que transfere valores analógicos em estágios controlados por clock; não exige representação numérica do áudio. | [BTS-A05](behind-the-sound/season-00/BTS-A05/article.md) |
| Série / paralelo | Em série, uma saída alimenta o próximo bloco; em paralelo, ramos derivados de uma fonte são combinados conforme o roteamento. | [BTS-A06](behind-the-sound/season-00/BTS-A06/article.md) |
| Loop de efeitos | Ponto de inserção externo em um equipamento; posição, nível e operação dependem do projeto. | [BTS-A06](behind-the-sound/season-00/BTS-A06/article.md) |
| Pré-amplificador | Estágio que recebe e prepara o sinal para etapas seguintes; em amplificadores de instrumentos também pode moldar o timbre. | [BTS-A07](behind-the-sound/season-00/BTS-A07/article.md) |
| Amplificador de potência | Estágio que usa energia da alimentação para fornecer potência elétrica à carga sob controle do sinal. | [BTS-A07](behind-the-sound/season-00/BTS-A07/article.md) |
| Classe D | Operação com estágio de saída chaveado; a letra D não implica, por si só, áudio digital. | [BTS-A07](behind-the-sound/season-00/BTS-A07/article.md) |
| Impedância nominal | Valor de referência de uma carga que não substitui sua variação real de impedância com a frequência. | [BTS-A08](behind-the-sound/season-00/BTS-A08/article.md) |
| Sensibilidade de alto-falante | Relação entre nível acústico e excitação em condições de referência; distinguir de potência admissível. | [BTS-A08](behind-the-sound/season-00/BTS-A08/article.md) |
| Resposta em frequência | Relação de resposta com a frequência sob condições e pontos de observação definidos. | [BTS-A08](behind-the-sound/season-00/BTS-A08/article.md) |
| Ressonância | Comportamento de resposta associado à dinâmica de um sistema, com efeitos possíveis de magnitude, fase e decaimento. | [BTS-A08](behind-the-sound/season-00/BTS-A08/article.md) |
| DI | Dispositivo que adapta uma fonte elétrica para uma interligação apropriada, tipicamente uma entrada de microfone balanceada. | [BTS-A09](behind-the-sound/season-00/BTS-A09/article.md) |
| Conexão balanceada | Interligação com simetria de impedâncias dos condutores de sinal e recepção diferencial apropriada. | [BTS-A09](behind-the-sound/season-00/BTS-A09/article.md) |
| Modo comum / CMRR | Modo comum é a parcela semelhante nas duas entradas; CMRR expressa a capacidade de rejeitá-la sob condições especificadas. | [BTS-A09](behind-the-sound/season-00/BTS-A09/article.md) |
| Phantom power | Alimentação elétrica por uma interligação de áudio apropriada, usada por equipamentos compatíveis; não equivale à fonte de pedal. | [BTS-A09](behind-the-sound/season-00/BTS-A09/article.md) |
| SNR | Relação sinal-ruído: exige referência, banda e condições definidas. | [BTS-A10](behind-the-sound/season-00/BTS-A10/article.md) |
| Loop de terra | Trajeto fechado de referências e interconexões que pode permitir correntes perturbadoras; não é a causa obrigatória de todo hum. | [BTS-A10](behind-the-sound/season-00/BTS-A10/article.md) |
| Realimentação acústica | Retorno do som reproduzido à captação, fechando um ciclo que pode se sustentar ou crescer conforme ganho e fase. | [BTS-A10](behind-the-sound/season-00/BTS-A10/article.md) |
| Atraso de grupo | Medida relacionada à inclinação da fase com a frequência angular em um modelo linear; não equivale sempre a um atraso fixo de toda a forma de onda. | [BTS-A11](behind-the-sound/season-00/BTS-A11/article.md) |
| Latência | Tempo entre eventos ou pontos de referência explicitados no percurso de áudio; precisa de método e condições. | [BTS-A11](behind-the-sound/season-00/BTS-A11/article.md) |
| ADC / DAC | Conversores entre sinal analógico e representação digital, nos sentidos de entrada e saída. | [BTS-A12](behind-the-sound/season-00/BTS-A12/article.md) |
| Taxa de amostragem | Quantidade de amostras por segundo; não é a frequência da nota musical. | [BTS-A12](behind-the-sound/season-00/BTS-A12/article.md) |
| Quantização | Representação de valores com precisão finita na conversão ou no processamento digital. | [BTS-A12](behind-the-sound/season-00/BTS-A12/article.md) |
| IR | Resposta ao impulso, utilizada para representar a resposta de um sistema sob hipóteses apropriadas; uma IR fixa não descreve toda não linearidade. | [BTS-A12](behind-the-sound/season-00/BTS-A12/article.md) |
| Plugin | Componente de software executado em um programa compatível para realizar uma função, como processamento de áudio. | [BTS-A12](behind-the-sound/season-00/BTS-A12/article.md) |

Atualizar uma definição quando a revisão do artigo de origem exigir correção. Evitar explicações concorrentes: o glossário resume; o artigo desenvolve e documenta.
