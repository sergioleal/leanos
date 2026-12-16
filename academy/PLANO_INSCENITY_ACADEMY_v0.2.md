# Inscenity Academy — Behind the Sound

> The Science Behind the Sound.

**Documento:** Plano editorial e de implantação  
**Versão:** 0.2 — proposta para aprovação (inclusão da Temporada 0)  
**Estratégia:** Site First, Video Ready  
**Escopo:** conteúdo técnico educacional sobre engenharia de áudio

## 1. Visão e posicionamento

A Inscenity Academy é a iniciativa educacional do ecossistema Inscenity. Sua primeira série, **Behind the Sound**, explica a tecnologia que existe por trás da captura, do transporte, do processamento e da reprodução do áudio.

A proposta não é ensinar produção musical, divulgar produtos indiscriminadamente ou realizar análises comerciais de equipamentos. É construir uma base de conhecimento técnico, acessível aos músicos e suficientemente rigorosa para produtores, engenheiros e desenvolvedores.

A porta de entrada da série é o universo do músico analógico: compreender o próprio instrumento, os pedais, o amplificador e o caminho do sinal antes de introduzir a tecnologia digital. Não se pressupõe conhecimento de informática ou de áudio digital.

O conteúdo nasce no site como conhecimento versionado e cumulativo. Posteriormente, os artigos dão origem a episódios no YouTube, reutilizando a pesquisa, os diagramas, as evidências e os exemplos.

## 2. Objetivos

- Explicar o funcionamento da cadeia de áudio de ponta a ponta, começando pelo universo analógico conhecido pelo músico.
- Permitir que músicos compreendam especificações, limitações e escolhas tecnológicas.
- Diferenciar qualidade sonora, desempenho computacional, latência e determinismo.
- Desmistificar afirmações comuns por meio de conceitos, cálculos e evidências.
- Consolidar o Inscenity como referência em engenharia de áudio.
- Reaproveitar conhecimento entre site, vídeos, diagramas e glossário, sem duplicar trabalho.

## 3. Princípios editoriais

- **Site First:** o artigo é a referência técnica principal.
- **Video Ready:** a pesquisa e os recursos visuais devem ser reaproveitáveis em vídeo.
- **Simplicity First:** utilizar a estrutura e o nível de detalhe necessários, sem criar burocracia editorial.
- **Evidence First:** separar fatos estabelecidos, hipóteses, estimativas e resultados medidos.
- **Education First:** explicar a tecnologia antes de promover produtos.
- **Vendor Neutral:** explicar conceitos independentemente de marcas e fabricantes; comparações devem ter condições explícitas.
- **Cumulative Knowledge:** cada artigo reutiliza conceitos, terminologia e diagramas dos anteriores.
- **Relevance First:** novos experimentos só se justificam quando respondem a perguntas relevantes e têm benefício demonstrável.

A Academy não deve interferir no plano congelado de desenvolvimento do Inscenity OS nem criar demandas de laboratório desnecessárias. Priorizar evidências já disponíveis e fontes externas confiáveis.

## 4. Público e níveis de profundidade

| Nível | Público | Abordagem |
| --- | --- | --- |
| L1 — Conceitual | Músicos e curiosos | O que é, como se relaciona com a prática musical e por que importa. |
| L2 — Técnico | Produtores, técnicos e entusiastas | Arquitetura, funcionamento interno, especificações e exemplos. |
| L3 — Engenharia | Engenheiros e desenvolvedores | Matemática, protocolos, algoritmos, metodologia e medições. |

Os níveis coexistem no mesmo artigo, sem exigir três versões independentes. O leitor pode interromper a leitura após a explicação conceitual ou aprofundar-se nas seções técnicas.

## 5. Mapa mestre da série

A Temporada 0 introduz o caminho analógico, sem depender de computadores ou de conceitos digitais. O artigo BTS-A01 apresenta o mapa inicial de referência.

```mermaid
flowchart LR
    I[Instrumento] --> P[Pedais analógicos opcionais]
    P --> A[Pré-amplificador]
    A --> E[Loop de efeitos opcional]
    E --> F[Amplificador de potência]
    F --> C[Alto-falante e caixa]
    C --> S[Som no ambiente]
    S --> M[Microfone opcional]
    M --> X[Mesa ou sistema de gravação]
```

O esquema é ilustrativo de um rig de guitarra; baixo, voz e teclados podem seguir caminhos diferentes. A posição dos efeitos, a existência de um loop e os estágios de amplificação dependem do equipamento. O último conteúdo da Temporada 0 faz a ponte para captura, processamento e reprodução digital.

O primeiro artigo da Temporada 1 (BTS-001) introduz o fluxo completo de uma gravação e de uma monitoração via software. O diagrama mestre deve ser reutilizado nos artigos e vídeos, destacando a etapa estudada em cada episódio.

```mermaid
flowchart TD
    S[Instrumento ou microfone] --> P[Entrada analógica e pré-amplificador]
    P --> A[ADC]
    A --> T[Transporte digital de entrada]
    T --> D[Driver de áudio]
    D --> E[Motor de áudio ou DAW]
    E --> F[Cadeia de plugins]
    E --> R[Gravação em arquivo]
    F --> O[Driver e transporte de saída]
    O --> C[DAC]
    C --> M[Amplificação, monitores ou fones]
```

O desenho é conceitual: buffers, relógios, DMA e escalonamento serão detalhados nos artigos específicos. A gravação pode ocorrer antes ou depois dos efeitos, conforme o roteamento. A monitoração direta na interface pode seguir outro caminho e deve ser explicada no primeiro artigo. A interface de áudio abrange vários blocos do fluxo; o driver e o sistema operacional pertencem ao lado computacional, quando presentes.

## 6. Catálogo editorial proposto

O catálogo é um mapa de conhecimento, não um compromisso de produzir todos os conteúdos imediatamente. Os títulos, a divisão em temporadas e os limites de cada artigo podem ser refinados após o piloto, mediante aprovação editorial.

### Temporada 0 — Antes do digital: o mundo do músico analógico

**Objetivo:** construir a base conceitual a partir de experiências familiares ao músico, sem exigir conhecimento de computação, protocolos ou conversão digital. Mostrar o que acontece com o sinal, por que os equipamentos existem e como a cadeia analógica se relaciona com o áudio digital. Não é uma série sobre como tocar ou montar um pedalboard ideal; o foco continua sendo a engenharia por trás do som.

| ID | Conteúdo | Abordagem |
| --- | --- | --- |
| BTS-A01 | O caminho do som: do instrumento ao alto-falante | Mapa do rig analógico; guitarra, baixo, voz e teclados; sinal, efeitos, amplificação e reprodução. |
| BTS-A02 | O que é o som e como ele vira um sinal elétrico? | Vibração, frequência, amplitude, fase, harmônicos, captadores e microfones. |
| BTS-A03 | O que realmente viaja pelo cabo do instrumento? | Tensão, corrente, impedância, capacitância, cabos e perda de agudos. |
| BTS-A04 | Ganho, volume e níveis de sinal | Níveis de instrumento, microfone, linha e alto-falante; gain staging, headroom e clipping. |
| BTS-A05 | O que acontece dentro de um pedal analógico? | Circuitos, buffers analógicos, true bypass, filtros, ganho, saturação e alimentação. |
| BTS-A06 | Por que a ordem dos pedais muda o som? | Distorção, dinâmica, filtros, modulação, delay e reverb; efeitos em série, paralelo e loop. |
| BTS-A07 | Como funciona um amplificador de guitarra ou baixo? | Pré-amplificador, estágio de potência, válvulas, transistores, saturação e controles. |
| BTS-A08 | O que a caixa e o alto-falante fazem com o timbre? | Transdução, resposta em frequência, ressonâncias, gabinete, impedância de carga e ambiente. |
| BTS-A09 | Microfones, DI e conexões balanceadas | Captura de fontes acústicas, direct box, sinais balanceados e não balanceados, conexão com mesa e PA. |
| BTS-A10 | De onde vêm o ruído, o hum e a microfonia? | Relação sinal-ruído, blindagem, aterramento, loops de terra, interferências e realimentação acústica. |
| BTS-A11 | O áudio analógico tem latência? | Propagação do som, distância, resposta de filtros e atraso intencional de efeitos; distinção entre atraso e latência digital. |
| BTS-A12 | Do pedalboard analógico ao rig digital | Quais etapas permanecem, quais viram algoritmos, onde entram ADC, DAC, interfaces e processamento; introdução a pedaleiras, modeladores e plugins. |

Os artigos devem começar com situações práticas familiares e introduzir a teoria na medida em que ela explica o fenômeno. Usar exemplos e diagramas de rigs reais ou conceituais; não exigir desmontagem de equipamentos, novos experimentos ou matemática avançada. Os conteúdos sobre pré-amplificadores, conversores e plugins nas temporadas seguintes aprofundam os conceitos aqui introduzidos, evitando repetir integralmente o mesmo material.

Os IDs BTS-A01 a BTS-A12 são novos e preservam os IDs BTS-001 a BTS-064 do catálogo digital existente.

### Temporada 1 — Do analógico ao digital

| ID | Conteúdo | Abordagem |
| --- | --- | --- |
| BTS-001 | O fluxo completo de uma gravação | Captura, gravação, processamento e monitoração. |
| BTS-002 | O que é um driver de áudio? | Hardware, software, ASIO, Core Audio, ALSA e APIs de áudio. |
| BTS-003 | Como funciona uma interface de áudio? | Arquitetura interna, entradas, saídas e componentes. |
| BTS-004 | Como funciona um pré-amplificador? | Ganho, impedância, Hi-Z, ruído e headroom. |
| BTS-005 | Como funcionam os conversores ADC e DAC? | Conversão, filtros e latência. |
| BTS-006 | Entendendo a amostragem digital | Nyquist, aliasing e reconstrução. |
| BTS-007 | 44,1, 48, 96 ou 192 kHz? | Benefícios, limitações e custos. |
| BTS-008 | 16, 24 ou 32 bits? | Quantização, faixa dinâmica e ponto flutuante. |
| BTS-009 | O relógio do áudio digital | Clock, sincronização, jitter e word clock. |
| BTS-010 | Como medir a qualidade de uma interface? | SNR, THD+N, SINAD, EIN e resposta de frequência. |

### Temporada 2 — Como o áudio viaja

| ID | Conteúdo | Abordagem |
| --- | --- | --- |
| BTS-011 | Como funciona o áudio USB? | Endpoints, pacotes, frames e microframes. |
| BTS-012 | USB Audio Class | UAC 1.0, 2.0 e 3.0. |
| BTS-013 | Como funciona o Thunderbolt? | Transporte PCIe, DMA e arquitetura. |
| BTS-014 | Como funciona o PCI Express? | Lanes, memória, interrupções e transferências. |
| BTS-015 | O que é I²S? | Comunicação digital entre componentes de áudio. |
| BTS-016 | ADAT, S/PDIF, AES3 e MADI | Transportes digitais dedicados ao áudio. |
| BTS-017 | Áudio sobre Ethernet | Dante, AVB, AES67 e sincronização. |
| BTS-018 | USB × Thunderbolt × PCIe × I²S | Diferenças arquiteturais, usos e limitações. |
| BTS-019 | Largura de banda não é latência | Vazão, intervalos de transferência e tempo de resposta. |

### Temporada 3 — A ciência da latência

| ID | Conteúdo | Abordagem |
| --- | --- | --- |
| BTS-020 | O que realmente é latência? | Entrada, saída e round-trip. |
| BTS-021 | Como funciona um buffer de áudio? | Amostras, blocos e tempo nominal. |
| BTS-022 | Os ônibus do áudio digital | Metáfora didática dos microframes USB High-Speed. |
| BTS-023 | O que existe ao redor do buffer? | Safety buffers, transporte, conversores e drivers. |
| BTS-024 | Por que o mesmo buffer gera latências diferentes? | USB, Thunderbolt e diferenças de implementação. |
| BTS-025 | Frequências maiores reduzem a latência? | Amostragem, transporte e carga computacional. |
| BTS-026 | Latência reportada × latência real | Estimativas da DAW versus medição física. |
| BTS-027 | Como medir latência corretamente? | Loopback, impulsos e correlação. |
| BTS-028 | O que é jitter temporal? | Distribuição, percentis, pior caso; distinção de jitter do clock. |
| BTS-029 | O que causa estalos e dropouts? | Underruns, overruns e prazos perdidos. |
| BTS-030 | O limite físico da latência | Conversão, transporte, processamento e propagação sonora. |
| BTS-031 | Quanto de latência um músico consegue perceber? | Percepção, instrumentos, monitoração e contexto. |

### Temporada 4 — O computador como processador de áudio

| ID | Conteúdo | Abordagem |
| --- | --- | --- |
| BTS-032 | Como um computador processa áudio? | CPU, memória e operações matemáticas. |
| BTS-033 | O papel do sistema operacional | Drivers, tarefas, interrupções e escalonamento. |
| BTS-034 | O que é processamento em tempo real? | Prazos, prioridades e determinismo. |
| BTS-035 | CPU mais rápida significa menor latência? | Desempenho médio versus cumprimento de prazos. |
| BTS-036 | Como utilizar múltiplos núcleos? | Paralelismo e dependências. |
| BTS-037 | DSP dedicado × CPU × GPU × FPGA | Arquiteturas de processamento. |
| BTS-038 | ARM × x86 no áudio profissional | Arquiteturas, SIMD, NEON e AVX. |
| BTS-039 | Por que a memória importa? | Cache, RAM, DMA e recursos compartilhados. |
| BTS-040 | Sistemas operacionais dedicados ao áudio | Especialização versus propósito geral. |

### Temporada 5 — O mundo dos plugins

| ID | Conteúdo | Abordagem |
| --- | --- | --- |
| BTS-041 | Como funciona um plugin de áudio? | Entrada, processamento, estado e saída. |
| BTS-042 | VST3, AU, AAX, LV2 e CLAP | Arquiteturas e padrões de plugins. |
| BTS-043 | Como funciona um Noise Gate? | Limiar, envelope, ataque e release. |
| BTS-044 | Como funciona um equalizador? | Filtros digitais, IIR e FIR. |
| BTS-045 | Como funciona um compressor? | Dinâmica e detecção de sinal. |
| BTS-046 | Como funciona um delay digital? | Memória, realimentação e interpolação. |
| BTS-047 | Como funciona uma reverberação? | Algoritmos, reflexões e espaços acústicos. |
| BTS-048 | O que é uma resposta ao impulso (IR)? | Convolução e captura de sistemas. |
| BTS-049 | Como funciona a modelagem de amplificadores? | Modelagem física e comportamental. |
| BTS-050 | Como funciona o Neural Amp Modeler? | Redes neurais e inferência. |
| BTS-051 | O que é oversampling? | Aliasing, qualidade e custo. |
| BTS-052 | Processamento multitaxa | Frequências diferentes dentro de uma cadeia. |
| BTS-053 | Cadeias seriais e paralelas | Roteamento e dependências. |
| BTS-054 | Por que alguns plugins adicionam latência? | Lookahead, FFT, filtros e compensação. |

### Temporada 6 — Laboratório de áudio

| ID | Conteúdo | Abordagem |
| --- | --- | --- |
| BTS-055 | Como testar uma interface de áudio? | Metodologia e condições reproduzíveis. |
| BTS-056 | USB realmente tem mais latência que Thunderbolt? | Comparações controladas, próprias ou publicadas. |
| BTS-057 | 192 kHz é sempre pior para o processamento? | Medições em diferentes frequências. |
| BTS-058 | Quanto custa executar um plugin? | Medições em microssegundos. |
| BTS-059 | Quanto processamento cabe em 125 µs? | Rampa de carga. |
| BTS-060 | Quanto custa uma cadeia completa? | Adição incremental de plugins. |
| BTS-061 | Oito amplificadores virtuais simultâneos | Escalabilidade multicadeia. |
| BTS-062 | Como medir estabilidade em áudio digital? | Testes prolongados e violações de prazo. |
| BTS-063 | Quanto custa o sistema operacional? | DSP versus sobrecusto estrutural. |
| BTS-064 | Construindo um sistema de áudio de latência mínima | Consolidação dos experimentos. |

Os artigos experimentais só devem publicar resultados que estejam disponíveis e validados. Os títulos são perguntas editoriais, não antecipações dos resultados.

## 7. Primeiro ciclo: piloto editorial

O piloto passa a começar na Temporada 0. Validar a linguagem a partir do universo analógico antes de avançar para a série digital.

| ID | Pergunta central | Entrega visual prioritária |
| --- | --- | --- |
| BTS-A01 | O que acontece entre tocar uma nota e ouvir o amplificador? | Mapa mestre do rig analógico, com caminhos alternativos de captura. |
| BTS-A02 | Como uma vibração se transforma em um sinal elétrico? | Formas de onda, captador e microfone. |
| BTS-A03 | O que acontece com o sinal dentro de um cabo? | Diagrama de fonte, cabo, carga e efeito da capacitância. |

Produzir primeiro o BTS-A01, revisar seu formato e obter aprovação editorial. Produzir BTS-A02 e BTS-A03 após essa aprovação. Em seguida, completar a Temporada 0 em ordem antes de iniciar a Temporada 1. Não iniciar simultaneamente as demais temporadas.

O primeiro ciclo da Temporada 1 permanece composto pelos cinco artigos originalmente definidos:

| ID | Pergunta central | Entrega visual prioritária |
| --- | --- | --- |
| BTS-001 | O que acontece entre tocar uma nota, gravá-la e ouvi-la? | Diagrama mestre, incluindo gravação e monitoração. |
| BTS-002 | Por que precisamos de drivers e como eles interferem na latência? | Diagrama em camadas, distinguindo APIs de áudio, drivers e transporte. |
| BTS-003 | O que existe dentro de uma interface de áudio? | Diagrama funcional de uma interface típica. |
| BTS-004 | O que acontece com o sinal antes da digitalização? | Diagrama do caminho analógico, níveis e impedâncias. |
| BTS-005 | Como o som se transforma em números e volta a ser som? | Diagramas de conversão, amostragem e reconstrução. |

## 8. Fluxo de produção por artigo

1. **Definir a pergunta central:** delimitar escopo, público e relação com o mapa mestre.
2. **Pesquisar:** coletar documentação primária, especificações, literatura técnica e evidências existentes.
3. **Estruturar:** ordenar conceitos, exemplos, dependências e diagramas.
4. **Redigir:** produzir o artigo em Markdown, com níveis de profundidade e referências.
5. **Validar:** conferir cálculos, conceitos, fontes, condições de medição e representações visuais.
6. **Publicar no site:** disponibilizar o artigo aprovado, com identificação e links relacionados.
7. **Adaptar para vídeo (fase posterior):** roteiro, storyboard, demonstrações e publicação no YouTube.

O artigo permanece como fonte de referência. O vídeo adapta a narrativa ao meio audiovisual, em vez de simplesmente ler o texto.

## 9. Modelo de artigo

A estrutura abaixo é um guia flexível, não uma obrigação de preencher seções irrelevantes.

```markdown
# [Título]

> [Pergunta central ou resumo]

## Onde estamos no fluxo de áudio
## O que é e por que importa
## Como funciona
## A engenharia por trás
## Exemplo prático
## Mitos e equívocos comuns
## Evidências e medições (quando aplicável)
## O que aprendemos
## Próximos conteúdos
## Referências
```

O artigo deve ter um ID estável, versão, status editorial e referências rastreáveis. Registrar essas informações de modo compatível com a implementação do site, sem exigir uma nova plataforma de gestão editorial.

## 10. Identidade visual

- Reutilizar o mapa mestre, destacando o componente estudado.
- Utilizar diagramas funcionais, formas de onda, diagramas temporais e representações matemáticas com convenções consistentes.
- Preferir gráficos e diagramas próprios, legíveis e tecnicamente validados.
- Identificar claramente esquemas conceituais, ilustrações e resultados medidos.
- Quando possível, preservar versões editáveis dos recursos visuais para reutilização nos vídeos.
- Definir a paleta, tipografia e convenções visuais junto ao Website, respeitando a identidade Inscenity.

## 11. Organização dos arquivos

Proposta de estrutura lógica em Markdown, a ser adaptada ao repositório existente. Não exige a criação de um novo repositório independente.

```text
inscenity-academy/
├── EDITORIAL.md
├── ROADMAP.md
├── GLOSSARY.md
├── REFERENCES.md
└── behind-the-sound/
    └── season-00/
        └── BTS-A01/
            ├── article.md
            ├── research.md
            ├── references.md
            ├── assets/
            ├── script.md       # somente na fase de vídeo
            └── storyboard.md   # somente na fase de vídeo
```

Criar arquivos adicionais apenas quando houver conteúdo ou necessidade real. A pesquisa e as referências podem permanecer no próprio artigo durante o piloto, se isso for suficiente. Evitar duplicar informações entre arquivos.

## 12. Responsabilidades

| Responsável | Responsabilidade |
| --- | --- |
| Academy | Planejamento, pesquisa, redação e consistência editorial. |
| Core | Revisão pontual de arquitetura, drivers, sistemas operacionais e processamento. |
| Lab | Revisão de metodologia, cálculos e evidências experimentais, quando necessária. |
| Website | Apresentação visual, navegação e publicação dos artigos aprovados. |
| Direção editorial | Aprovação do escopo, conteúdo piloto e expansão da série. |

A proposta de uma sessão Academy é uma opção organizacional, sujeita à aprovação. Aproveitar as sessões existentes quando suficiente, evitando multiplicação de responsabilidades.

## 13. Qualidade e critério de publicação

Antes de publicar, verificar:

- [ ] A pergunta central está respondida de maneira acessível.
- [ ] O conteúdo está corretamente posicionado no mapa mestre.
- [ ] Conceitos, cálculos, unidades e diagramas foram revisados.
- [ ] Afirmações técnicas relevantes possuem fontes rastreáveis.
- [ ] Hipóteses e estimativas não foram apresentadas como medições.
- [ ] Comparações experimentais informam condições, metodologia, tamanho da amostra e limitações quando disponíveis.
- [ ] Não há promessas de produto ou benchmarks sem evidências.
- [ ] Os recursos visuais podem ser reutilizados, quando pertinente.
- [ ] O artigo recebeu aprovação editorial.

Para latência, distinguir sempre o tempo nominal de bloco, a latência reportada pelo driver ou DAW e a latência round-trip medida. Uma diferença residual não deve ser atribuída exclusivamente a determinado componente sem evidência de sua origem.

## 14. Adaptação audiovisual (fase posterior)

| Material | Formato proposto |
| --- | --- |
| Artigo principal | Site da Academy. |
| Episódio completo | YouTube, duração indicativa de 10–20 minutos. |
| Perguntas específicas | Shorts, duração indicativa de 30–90 segundos. |
| Infográficos | Redes sociais e site. |
| Diagramas interativos | Site, quando houver benefício didático. |
| Glossário | Base de conhecimento compartilhada. |

Cada episódio deve partir da versão aprovada do artigo. O roteiro prioriza uma pergunta, uma narrativa visual, exemplos e uma conclusão prática. Os vídeos devem referenciar o artigo original, permitindo aprofundamento e correções futuras. Não iniciar a produção audiovisual em escala antes de validar o piloto no site.

## 15. Plano de implantação

| Ordem | Atividade | Critério de conclusão | Situação |
| --- | --- | --- | --- |
| 1 | Definir a identidade Academy / Behind the Sound | Nomes e escopo aprovados. | Nomes definidos na conversa |
| 2 | Consolidar regras e catálogo editorial | Plano revisado e aprovado. | Proposta documentada |
| 3 | Definir responsável e organização dos arquivos | Responsabilidade clara e local de trabalho estabelecido. | A iniciar |
| 4 | Definir identidade visual didática | Convenções suficientes para o piloto. | A iniciar |
| 5 | Construir mapa mestre analógico | Fluxo do rig analógico revisado tecnicamente. | A iniciar |
| 6 | Produzir BTS-A01 | Artigo, referências e diagramas prontos para revisão. | A iniciar |
| 7 | Validar o formato editorial | Aprovação técnica e editorial do piloto. | A iniciar |
| 8 | Produzir BTS-A02 e BTS-A03 | Dois artigos revisados e coerentes com o piloto. | A iniciar |
| 9 | Publicar primeira sequência | Três artigos analógicos acessíveis e interligados no site. | A iniciar |
| 10 | Completar Temporada 0 | BTS-A04 a BTS-A12 revisados e publicados; ponte para o digital estabelecida. | Fase posterior |
| 11 | Iniciar Temporada 1 | Mapa mestre digital e BTS-001 a BTS-005 revisados e publicados. | Fase posterior |
| 12 | Adaptar BTS-A01 para vídeo | Roteiro e narrativa visual aprovados; episódio piloto produzido após validação do formato no site. | Fase posterior |
| 13 | Avaliar expansão | Aprovação da próxima sequência e ajustes do formato. | Fase posterior |

## 16. Controle de escopo e expansão

O catálogo de 76 artigos (12 analógicos e 64 do catálogo original) representa possibilidades de desenvolvimento. A prioridade imediata é o BTS-A01 e, após sua validação, BTS-A02 e BTS-A03. A Temporada 0 antecede a Temporada 1 na ordem editorial.

A criação de novas sessões, ferramentas, automações, experimentos ou recursos visuais complexos deve responder a uma necessidade editorial concreta. O formato do piloto deve ser simples o suficiente para produzir conteúdo com regularidade e qualidade.

Não foram definidos calendário, orçamento, cadência de publicação ou idioma adicional. Essas decisões ficam para aprovação posterior, após conhecer o esforço real do piloto.

**Próxima entrega proposta:** BTS-A01 — O caminho do som: do instrumento ao alto-falante, com mapa mestre analógico, artigo em Markdown e referências.

---

**Pesquisar uma vez. Construir conhecimento. Publicar em múltiplos formatos.**
