# Revisão editorial e técnica — Temporada 5

**Data:** 2026-12-09. **Escopo:** catorze textos BTS-041 a BTS-054 v0.1, diagramas e fichas. Pesquisa documental e revisão autoral e técnica; sem parecer independente, aprovação individual ou teste com leitores.

## Construção das explicações

A escrita parte do comportamento do áudio e desenvolve as relações antes dos nomes. Não se reutilizou um roteiro fixo de abertura, analogia e conclusão: há exemplos de execução, contas curtas, leitura de caminhos e comparação de respostas. A seção de aprofundamento também recebe contexto; as ressalvas ficam perto da afirmação que qualificam.

| Artigo | Ponte de compreensão | Condição técnica preservada |
| --- | --- | --- |
| [BTS-041](BTS-041/article.md) | Janela fechada e repetição continuando distinguem tela e processamento. | Histórico de execução não é necessariamente restaurado pelo preset; esforço de CPU não é espera futura. |
| [BTS-042](BTS-042/article.md) | O plugin instalado que não aparece introduz a conversa entre programas. | Recursos precisam dos dois lados; formato não determina timbre nem resolve sistema e arquitetura. |
| [BTS-043](BTS-043/article.md) | Nota que decai e chiado nas pausas dão motivo à detecção e aos tempos. | Gate atenua o caminho inteiro, sem separar ruído sob a nota; histerese é explicada por abertura e fechamento distintos. |
| [BTS-044](BTS-044/article.md) | A média de dois valores mostra como variações rápidas se compensam. | O termo filtro aparece depois do mecanismo; simetria e condições qualificam fase linear e atraso de grupo. |
| [BTS-045](BTS-045/article.md) | A nota que salta no baixo liga a dinâmica à execução. | Ratio incide sobre o excesso do exemplo estático; ataque não é um cronômetro que só age ao terminar. |
| [BTS-046](BTS-046/article.md) | Guardar a nota até a repetição dá contexto à memória e à leitura. | Feedback usa passagem futura; interpolação e troca de tempo têm comportamento dependente da implementação. |
| [BTS-047](BTS-047/article.md) | A palma em espaços diferentes constrói reflexões e cauda. | RT60 não é desaparecimento absoluto; IR fixa não acompanha mudança de posições na sala. |
| [BTS-048](BTS-048/article.md) | Entradas 1 e 2 deixam respostas que se encontram e somam 2,5. | Convolução é nomeada depois da soma; linearidade e invariância são desenvolvidas, não pressupostas. |
| [BTS-049](BTS-049/article.md) | Palhetada leve, forte e volume da guitarra revelam dependência do nível. | Clipping instantâneo não é modelo completo; circuito, comportamento, memória e fronteira da captura são distinguidos. |
| [BTS-050](BTS-050/article.md) | A mesma entrada permite comparar previsão e resposta registrada. | Treino ajusta, inferência aplica; generalização, alinhamento, nível e arquiteturas qualificam a explicação. |
| [BTS-051](BTS-051/article.md) | Frequências criadas pela distorção dão motivo à taxa maior. | Exemplo cúbico 18→54→6 kHz é calculado; subida requer interpolação e descida requer filtragem. |
| [BTS-052](BTS-052/article.md) | Duas etapas internas mantêm a sessão na taxa do host. | Fatores só se multiplicam quando aninhados; duração musical e coeficientes precisam acompanhar a taxa. |
| [BTS-053](BTS-053/article.md) | Bateria limpa e comprimida situa os caminhos; cópias explicam o encontro. | +6,02 dB exige cópias iguais; cancelamento de 500 Hz exige 1 ms e amplitudes iguais no modelo. |
| [BTS-054](BTS-054/article.md) | Detector observa adiante porque o áudio fica guardado. | CPU, espera, declaração ao host e medição são diferentes; compensação não elimina a espera do ramo lento. |

Na segunda leitura, foi corrigida a referência inadequada a um capítulo geral de processamento para o exemplo de clipping. O trecho passou a usar a seção específica de não linearidades sem memória, com a modelagem em blocos sustentada pelo artigo de Eichas, Möller e Zölzer. A ponte de roteamento para a Temporada 0 passou a usar o tema real de BTS-A06, sem inventar um título sobre fase. A bibliografia do delay ganhou uma fonte específica para realimentação.

A contribuição didática não é o número de palavras: no equalizador, o leitor acompanha dois valores que se reforçam ou compensam; na IR, acompanha a parcela que sobra da entrada anterior; no oversampling, acompanha uma frequência antes e depois da sobreposição. O mecanismo continua presente depois da abertura musical. Não houve validação com leitores nem gravação de leitura em voz alta.

## Fontes e acesso

Foram consultados documentos dos responsáveis por VST3, AU, AAX, LV2 e CLAP; referências de JUCE; manuais Pro-G e Pro-C 2 como exemplos de implementação; capítulos de Steven W. Smith e seções de Julius O. Smith III; o estudo de varredura de Angelo Farina; artigos de modelagem de Eichas e colaboradores e Wright e colaboradores; e documentação oficial de treino e formato do NAM. As 39 entradas bibliográficas dos textos incluem fontes reutilizadas e estão citadas no corpo.

A documentação Apple exigiu JavaScript; foi consultada a versão Markdown oficial que a página oferece. Páginas específicas de LV2 não ficaram acessíveis, mas a apresentação oficial do padrão ficou. Algumas páginas de Stanford não abriram; as seções identificadas do livro foram consultadas no espelho DSPRelated. O PDF de compressão de Giannoulis e colaboradores encontrado na busca redirecionou para a universidade: não foi usado como fonte lida nem entrou na bibliografia. Um resultado de busca não foi tratado como leitura integral.

A documentação NAM é versionada e descreve arquiteturas distintas. Não se atribuiu a todo arquivo um único tipo de rede, a mesma taxa ou suporte universal de host. Exemplos dos manuais não são recomendações de produto; resultados publicados de estudos não foram apresentados como medições da Academy.

## Modelos e cálculos

- Equalizador: FIR simétrico de 63 coeficientes, atraso de grupo 31 amostras, aproximadamente 0,646 ms a 48 kHz, nas regiões em que a resposta está definida e não nula.
- Compressor: limiar −18 dB, entrada −10 dB, razão 4:1, saída estática ideal −16 dB e redução de 6 dB, sem makeup.
- Delay: 250 ms a 48 kHz são 12.000 amostras por canal; dois canais de quatro bytes requerem 96.000 bytes para essa coleção. Retorno de metade gera 1/2, 1/4 e 1/8 para nota isolada no modelo.
- Convolução: entrada [1, 2] com resposta [1, 0,5] resulta em [1, 2,5, 1]. Valores sem unidade, não uma IR medida.
- Não linearidade: limitar a ±1 preserva entrada 0,5 e limita entrada 2 a 1; exemplo sem memória, não um amplificador completo.
- Oversampling: num tom puro de 18 kHz, a transformação cúbica gera terceira harmônica em 54 kHz; sua representação a 48 kHz coincide com 6 kHz. A 192 kHz, 54 kHz fica abaixo de Nyquist, 96 kHz, antes da filtragem de retorno. Não é garantia para harmônicos de toda ordem.
- Multitaxa: 1 ms corresponde a 48 ou 192 amostras; 10 ms a 48 kHz ou 192 kHz requerem 480 ou 1.920 amostras. 480 a 192 kHz são 2,5 ms. Conversão aninhada 48→96→384 kHz resulta em 8×; dois plugins independentes de 4× não resultam automaticamente em 16×.
- Soma: cópias iguais alinhadas dobram amplitude, 20 log10(2) ≈ 6,02 dB. Com 1 ms entre cópias de igual amplitude, 500 Hz é o primeiro cancelamento ideal.
- Latência: 256/48.000 ≈ 5,33 ms e 128/48.000 ≈ 2,67 ms. Não são valores medidos nem a ida e volta do caminho inteiro.

## Integração e preservação

A base inicial foi d40d59d. Durante a redação, 7c39914 publicou a Temporada 4 e atualizou registros e a continuidade de BTS-031. Os 52 corpos e as 52 fichas anteriores são comparados com essa integração e preservados. O plano original e as 76 pautas mantêm IDs, títulos e abordagens.

O gerador existente enumera season-00 a season-04. A integração deve acrescentar season-05 e atualizar BTS-040 e o índice da Temporada 4 junto das novas rotas. A verificação editorial usa os módulos reais de conversão e Mermaid em memória com mapa para seis temporadas, sem alterar o site ou gerar arquivos em out/.

## Resultado das verificações

- 168 documentos Markdown e 1.735 links e âncoras locais válidos, excluindo exemplos literais de código e campos do modelo. Nenhum controle indevido ou caractere de substituição.
- Catorze pares de artigo e ficha com IDs, títulos, perguntas e versão 0.1 consistentes; 39 entradas bibliográficas novas citadas, com numeração contínua.
- Os 66 artigos foram convertidos em memória pelo conversor real do site: 69 SVG, 231 referências e 328 links com âncoras HTML válidas. Todos os grafos foram aceitos pelo parser real e conferidos como acíclicos.
- Nenhum comentário interno, ficha ou link .md vazou para o HTML. O mapa de seis temporadas pertence apenas à verificação; nenhum arquivo de website/ ou out/ foi escrito.
- Cálculos de ganho, memória, convolução, taxas, aliasing, soma e atraso conferidos sob as hipóteses registradas. São contas ilustrativas, sem medição ou benchmark.
- Os 52 corpos e as 52 fichas anteriores foram comparados byte a byte com 7c39914 e permanecem idênticos. O plano original também permanece idêntico; os 76 IDs, títulos e abordagens do catálogo foram preservados.
- Inventário consolidado com os 66 artigos e suas fichas em caminhos absolutos conferido. Alterações restritas a Markdown em academy/; verificação de whitespace sem erros.

Esses resultados verificam integridade e compatibilidade. Não demonstram compreensão por leitores, inspeção em navegador ou deploy.

## Entrega

[Manifesto com caminhos completos](PUBLICATION.md) · [Handoff](../../WEBSITE_HANDOFF.md). Publicação direta autorizada, sem prévia ou nova confirmação. Registrar URL, versão e data depois de conferir o endereço público. Manter arquivos locais e sincronizar a branch por commit e push.
