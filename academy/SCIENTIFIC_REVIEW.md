# Revisão científica e limites dos modelos

**Data:** 2026-12-08. **Escopo:** 12 fontes da Temporada 0 e regras das 64 pautas futuras. Revisão documental/editorial e recálculo de exemplos; não é parecer independente, ensaio de laboratório ou teste de aprendizagem.

## Afirmações e decisões por artigo

| Artigo | Ponto sensível | Tratamento na revisão | Evidência / limite |
| --- | --- | --- | --- |
| A01 | Função versus aparelho físico; transição elétrica/acústica. | Funções explicadas pelo percurso real; metáfora da equipe retirada. Fronteira do alto-falante preservada. | Fontes R2/R3 do artigo; mapa conceitual, não circuito completo. |
| A02 | Frequência, amplitude, fase e sensação de volume. | Corda e voz contextualizam as grandezas, sem balanços. Tocar forte não equivale a tocar agudo. | Fontes OpenStax e Shure; senoide e tabela continuam no aprofundamento. |
| A03 | Cabo como filtro universal; energia consumida; capacitância em série. | Analogia hidráulica retirada. Capacitância, fonte/carga e ressonância explicadas diretamente; equivalente mantém ramos ao retorno. | Elliott, circuitos equivalentes e Project 214; Rane para impedâncias. O exemplo RC não calcula sozinho a resposta da guitarra. |
| A04 | Ganho, pico/RMS, dBu/dBV e clipping. | Gain e master mostram clipping anterior à atenuação; moldura retirada. Referências e conversões preservadas. | Níveis nominais não são máximos; cálculos recalculados. |
| A05 | Buffer analógico versus digital; clock em caminho analógico. | BBD explicado por extenso no aprofundamento; controle digital não implica ADC. | Documentação BOSS e filtros; alimentação não é apresentada como sinal obrigatório de áudio. |
| A06 | Ordem universal de efeitos e comutatividade. | Drive e delay mostram o sinal recebido; prova com operador ideal permanece opcional. | Não extrapola o exemplo para todos os filtros; carregamento e não linearidade explícitos. |
| A07 | Potência vem do captador; classe D significa digital; carga real resistiva. | O próprio amplificador separa sinal e energia da alimentação. Cálculo ideal mantém condições. | Fontes de amplificação e manual do produto concreto; não extrapolar suas cargas. |
| A08 | Impedância nominal constante; watts como volume; caixa sempre com mesma resposta. | Experiência de posição vem primeiro; impedância e associação ficam opcionais. | Documentação Celestion e Shure; condições acústicas preservadas. |
| A09 | Balanceamento significa necessariamente tensões opostas. | Simetria de impedâncias e recepção diferencial continuam explícitas; demonstração ideal não define todo circuito. | IPS e Rane; conexão física não garante função. Phantom continua separado de bias e fonte de pedal. |
| A10 | Todo zumbido é loop de terra; gate resolve causa. | Mantidas hipóteses distintas; aterramento de proteção preservado. Ciclo visual aberto representa nova passagem no mesmo microfone. | Rane, AN-940 e Shure; adaptação gráfica não altera o mecanismo realimentado. |
| A11 | Analógico instantâneo; fase como atraso fixo; cabo com velocidade universal. | Distância real entre caixa e ouvido; atraso de grupo opcional; velocidade elétrica segue hipótese identificada. | OpenStax para ar a aproximadamente 20 °C; filtros e derivada com referência. |
| A12 | Digital elimina etapas físicas; reconstrução em escada; IR modela tudo. | Representação numérica não é partitura; filtros e limites físicos preservados. LTI explicado no aprofundamento. | Fontes de conversão, IR e controle BBD; nenhuma promessa de equivalência universal. |

## Rechecagem externa da revisão didática anterior

Consultas de 2026-12-08:

- Rod Elliott, [Magnetic Pickups for Guitar and Bass](https://sound-au.com/articles/pickups.htm), §2: relação entre fonte, resistência, indutância e capacitância. Não adotadas afirmações opinativas da fonte sobre preferências de timbre.
- Rod Elliott, [Project 214](https://sound-au.com/project214.htm), introdução e circuito equivalente: cabo e captador interagem, com capacitância e ressonância. O projeto eletrônico não é atividade proposta ao leitor.
- Paul White / Roland, [True bypass and buffered guitar pedals](https://www.roland.com/uk/blog/the-truth-about-true-bypass-and-buffered-guitar-pedals/): baixa impedância posterior ao buffer e importância do trecho anterior. Não generalizada compatibilidade de nível.
- OpenStax, [Sound Waves](https://openstax.org/books/university-physics-volume-1/pages/17-1-sound-waves): pressão e periodicidade. A analogia mecânica não substitui a propagação no ar.
- MathWorks, [Group Delay and Phase Delay](https://www.mathworks.com/help/signal/ug/delay.html): derivada negativa da fase. Em A11 a frequência angular precisa ter unidade coerente com a derivada.
- USB 2.0 Specification, [cópia pública no ALSA Project](https://www.alsa-project.org/files/pub/datasheets/usb/usb_20.pdf), seções de serviço isócrono e temporização; [documentação Microsoft de endpoints isócronos](https://learn.microsoft.com/en-us/windows-hardware/drivers/usbcon/transfer-data-to-isochronous-endpoints). O microquadro High-Speed é de 125 µs; o período de serviço depende das condições do endpoint. Esses documentos fundamentam a restrição da analogia de ônibus, não uma medição do Inscenity.

As demais referências válidas dos artigos foram preservadas. Não se afirma que todos os endereços foram reabertos com sucesso nesta revisão; fontes bloqueadas a robôs continuam identificadas como necessidade de verificação humana no registro anterior. O fato de uma referência existir não prova sozinho que toda frase de um artigo decorra dela.

## Cálculos preservados e condições

- A02: período de 440 Hz ≈ 2,2727 ms; pico 0,1 V, pico a pico 0,2 V. Tabela é observação de uma função, não digitalização medida.
- A03: RC de 20 kΩ e 500 pF → 15,915 kHz; 1.000 pF → 7,958 kHz. Omissão de indutância e entrada finita explicitada.
- A04: razão de tensão 2 → aproximadamente 6,02 dB; +4 dBu → aproximadamente 1,23 V RMS; −10 dBV → aproximadamente 0,316 V RMS. São referências, não máximos de qualquer aparelho.
- A06: C(G(0,75)) = 1 e G(C(0,75)) = 1,5 nos operadores definidos. Não é simulação de pedal específico.
- A07/A08: 20 V RMS em resistência ideal de 8 Ω → 50 W; duas resistências ideais de 8 Ω em paralelo → 4 Ω. Não instruem ligação de cargas reais.
- A10: sinal 1 V e ruído 1 mV na mesma banda → SNR 60 dB, se o modelo não acrescentar ruído ou limitação.
- A11: ar aproximado a 343 m/s → 2,92 ms/m; 3 m → 8,75 ms. Não atribuir a circuitos a soma que inclui distância acústica.

## Uso do Lab e lacunas

As fontes de resultados do Lab foram localizadas no repositório, incluindo docs/resultados_quantum.json, docs/TAXAS_CONSOLIDADO.md e docs/ORCAMENTO_TEMPORAL_DSP.md. A hipótese “perder o ônibus” está registrada no contexto de pacotes e microquadros, com configuração e limites próprios. Não foi convertida em lei geral de USB nem transportada para o cabo analógico.

Não foram importados números do Lab aos artigos analógicos. Não houve experimento novo. O planejamento futuro exige referência de configuração, taxa, bloco, driver, carga, abertura/boot, amostra e método antes de comparar arquiteturas. Resíduo entre medição e parcelas conhecidas não será atribuído automaticamente ao SO ou a um componente.

## Pendências reais

Teste de compreensão com músicos; revisão científica independente; abertura humana de fontes bloqueadas quando indispensáveis; conferência de condições dos futuros artigos digitais. Ausência dessas etapas não deve ser escondida por notas altas, analogias atraentes ou aparência de gráfico medido.

## Conferência na revisão de escrita

As novas versões são A01 v0.5 e A02–A12 v0.3. Foram comparadas à base `c94c4ff`: títulos, perguntas e as 55 entradas bibliográficas permanecem; todas continuam citadas no corpo. Os exemplos matemáticos e suas condições foram conferidos novamente. A linguagem mudou sem transformar hipóteses em medições ou retirar limites de arquitetura.

Não houve nova pesquisa externa nem novo experimento nesta etapa; as consultas documentadas acima pertencem à revisão anterior. Não houve teste com leitores nem parecer independente. A releitura editorial não comprova aprendizagem.

## Conferência da nova revisão de compreensão

A01 v0.6 e A02–A12 v0.4, comparadas à base `c48b75a`. Foram mantidas as 55 entradas bibliográficas, os 14 diagramas, as hipóteses numéricas e as ressalvas de arquitetura. A explicação foi desenvolvida; precisão não foi substituída por frases de efeito.

Rechecagem externa dirigida nesta etapa: [OpenStax — Sound Interference and Resonance](https://openstax.org/books/physics/pages/14-4-sound-interference-and-resonance), fundamental e sequência harmônica; [Analog Devices — Types of Audio Amplifiers](https://www.analog.com/en/resources/technical-articles/types-of-audio-amplifiers.html), classes A, AB e D; [Rane — Sound System Interconnection](https://www.ranecommercial.com/legacy/note110.html), caminhos de referência, interferência e aterramento. Consultado também [OpenStax — Sound Intensity](https://openstax.org/books/university-physics-volume-1/pages/17-3-sound-intensity), para distinguir grandezas físicas e sensação. São consultas dirigidas, não reabertura de toda a bibliografia.

O exemplo harmônico 110/220/330/440 Hz é didático, não medição de corda: a sequência exata não é atribuída a todo som real. Fundamental e harmônicos não devem ser transformados em promessa de que a altura percebida sempre depende de uma única componente audível. A construção do texto mantém outros sons, ruídos e evolução temporal no timbre.

Os 16 valores dos exemplos de período, RC, ganho, dBu/dBV, potência, corrente, associação, SNR, distância e propagação foram recalculados. Verificada também a troca dos operadores de ganho/limite. Valores e hipóteses foram preservados. O exemplo RC agora explicita fonte, resistência em série, capacitância ao retorno e observação da tensão na capacitância.

A definição de balanceamento continua incluindo a simetria de impedâncias; o exemplo de sinais opostos permanece apenas uma implementação possível. Classes de potência não recebem nota de qualidade. As orientações de carga e proteção elétrica continuam presentes. Não houve novo experimento, medição ou parecer independente.

## Temporada 1

As fontes e os limites dos dez artigos novos estão nas bibliografias e no [registro de revisão da Temporada 1](behind-the-sound/season-01/REVIEW.md). A conferência distingue teoria de amostragem, condições reais de conversão, representação inteira e float, clock e chegada dos dados, métricas de áudio e desempenho temporal. Todos os números próprios são exemplos calculados; não houve novo experimento do Lab.

## Transportes e conexões — Temporada 2, 2026-12-08

A [revisão da Temporada 2](behind-the-sound/season-02/REVIEW.md) documenta fontes e cálculos dos nove novos artigos. Pontos sensíveis conferidos: quadro USB versus quadro de áudio; microquadro versus período de serviço e latência; classe versus velocidade; DMA versus ausência de CPU; lanes versus canais; bits úteis versus posições I²S; suporte a S/MUX; modos de formatos dedicados; sincronização versus chegada de pacotes; interoperabilidade versus controle comum.

As especificações antigas de Thunderbolt e PCIe sustentam arquitetura, sem converter taxas históricas em especificações atuais. UAC 1.0/2.0/3.0 é o recorte da pauta, não uma lista completa ou indicação de versão mais recente. A prévia pública IEC das funções básicas UAC 3.0 e a apresentação pública AES de AES67 não foram declaradas normas lidas integralmente. Os manuais exemplificam implementações; não fundamentam garantias universais de canais, compatibilidade ou desempenho.

O modelo numérico de BTS-019 começa com o grupo pronto e soma apenas etapas consecutivas declaradas. A conta não representa um barramento real, não inclui formação do grupo e não mede ida e volta. As demais contas distinguem bytes, bits, quadros, posições de transmissão e dados úteis. Não houve novo experimento, benchmark, medição de hardware ou resultado atribuído ao Inscenity Lab.

## Ciência da latência — Temporada 3, 2026-12-08

A [revisão da temporada](behind-the-sound/season-03/REVIEW.md) registra fontes, cálculos e condições dos doze novos artigos. Fronteiras de entrada, saída e ida e volta; capacidade e ocupação; grupos e microquadros; tempo de execução e espera por dados futuros; compensação e viagem física são mantidos distintos.

Modelos numéricos são hipotéticos. O teste de correlação não isola conversores, e uma grade de uma amostra não garante exatidão do instrumento. Percentil, média e máximo observado não estabelecem pior caso futuro. XRUN confirma uma condição de fluxo numa camada, sem diagnosticar toda a causa.

As condições do estudo perceptivo e a distinção entre avaliação subjetiva e desempenho estão no artigo BTS-031. A revisão mantém essa delimitação e não transforma a síntese em limiar universal. A consulta do trabalho AES de 2007 é limitada ao resumo público.

A humanização de BTS-012 v0.2 preserva o mecanismo de descritores e driver de classe. A comparação da ficha organiza a ideia, sem confundir função UAC, barramento, conector e recursos efetivamente suportados.

## Rigor na revisão autoral integral — 2026-12-08

A revisão dos 43 artigos preservou números, unidades, modelos e fontes; as comparações novas acompanham as explicações, sem assumir o lugar do mecanismo. Na medição com tom de BTS-010, foram explicitadas linearidade, comportamento constante e término da resposta inicial. A [revisão autoral](WRITING_REVIEW.md) e o [pacote](PUBLICATION.md) registram os textos e versões correntes.

## Computador como processador de áudio — 2026-12-09

A [revisão da Temporada 4](behind-the-sound/season-04/REVIEW.md) distingue execução, espera, prazo, latência física e continuidade. N/fs não é imposto como prazo universal. O grafo separa dependência de possibilidade de execução paralela; não atribui multicore automático ao JUCE. FPGA e DSP usam exemplos históricos sem transportar taxas para equipamentos atuais. SIMD depende de algoritmo, suporte e implementação; famílias de CPU não definem qualidade sonora por si só.

A pesquisa usa documentação aberta e contas hipotéticas, sem benchmark, configuração de OS ou resultado importado de trabalhos paralelos. DMA não significa acesso irrestrito; capacidade de RAM não resume cache ou disponibilidade de páginas. Sistemas dedicados e mecanismos de prioridade não recebem garantias universais. As bibliografias e os limites de acesso estão nos artigos e no relatório.

## Temporada 5 — revisão técnica de 2026-12-09

A revisão dos catorze textos abrange formatos, dinâmica, filtros, memória, convolução, modelagem, NAM, multitaxa, soma e espera de algoritmos. O [registro da temporada](behind-the-sound/season-05/REVIEW.md) reúne condições e verificações.

Separações preservadas: estado de execução e preset; FIR e fase linear; curva estática de compressão e resposta temporal; repetição do delay e latência do caminho inteiro; IR linear fixa e comportamento não linear com memória; treino e inferência; taxa interna e taxa do host; paralelo de áudio e execução em vários núcleos; tempo de cálculo, espera, relato e medição.

Cálculos ilustrativos incluem média de amostras, razão 4:1, memória do delay, convolução curta, alias de 54 kHz em 6 kHz, taxas aninhadas, soma coerente e cancelamento, atraso de grupo e compensação. Nenhuma captura, treino, medição ou comparação perceptiva foi executada. Não há resultado novo do Lab nem comparação de marcas.

## Temporada 6 — revisão de método e precisão, 2026-12-09

Dez artigos de método e interpretação, com pesquisa e cálculos registrados em [season-06/REVIEW.md](behind-the-sound/season-06/REVIEW.md). Nenhuma campanha experimental própria foi executada. O relato de Liadov em BTS-056 é externo e histórico; lacunas de método impedem tratar a diferença publicada como propriedade universal dos transportes.

Distinguir: loopback físico, valor reportado e compensação; taxa, bloco e prazo; execução e tempo decorrido; microframe e callback; custo incremental e causa isolada; trabalho total e espera do ramo mais lento; percentil, máximo observado e limite garantido; rastreamento de sistema e ida e volta física. Não atribuir diferença residual ao OS.

Contas de blocos, modelo de custo, rampa, cadeia, oito caminhos e percentis foram verificadas sob hipóteses explícitas. Os cenários de 4 e 5 ms no encerramento são inventados para interpretar uma escolha, sem medir ou promover hardware. A conclusão do catálogo textual não significa consolidação de experimentos próprios inexistentes.
