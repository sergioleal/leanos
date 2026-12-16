# Planejamento didático revisado — 76 conteúdos

**Data:** 2026-12-08. As Temporadas 1, 2, 3, 4, 5 e 6 foram autorizadas pelo usuário e produzidas; os briefings abaixo preservam o planejamento e apontam para as fontes efetivas. Inventário atualizado: 76 artigos produzidos nas Temporadas 0–6; catálogo textual completo. Os artigos da Temporada 6 explicam método e interpretação; não constituem uma campanha experimental executada. Este documento revisa a abordagem de todas as pautas; não autoriza produção além do escopo registrado no ROADMAP.md nem altera IDs, títulos, URLs ou divisão da série.

## Como usar

A revisão autoral dos 43 textos existentes está em [WRITING_REVIEW.md](WRITING_REVIEW.md); não confundir os briefings com prosa pronta. As versões correntes constam do [pacote consolidado](PUBLICATION.md).

Cada briefing registra pergunta, situação musical, conhecimentos/dependências, modelo, analogia opcional, consequência prática, recurso visual, oportunidade interativa, aprofundamento e fontes. As dependências são editoriais: introduzir conceitos na leitura, sem exigir formação técnica. Códigos Axx e 001–064 remetem ao catálogo; AN remete à [biblioteca](ANALOGIES.md). As famílias de fontes estão ao final e precisam ser verificadas na pesquisa concreta; não representam bibliografias já validadas para textos inexistentes.

As sugestões de modelo, analogia e interação são possibilidades de pesquisa, não uma sequência obrigatória de escrita. A regra de naturalidade de EDITORIAL.md prevalece: explicar diretamente quando isso for mais simples; não ensinar uma metáfora antes do áudio. As dez pautas da Temporada 6 agora têm prosa completa, fontes e limites no registro da temporada. As oportunidades de interação e ensaio dos briefings não são implementações ou resultados já existentes.

Os briefings não são resumos prontos para publicação. Na redação, desenvolver as relações entre os conceitos, sem transformar cada item numa definição curta. A revisão rejeitada mostrou que uma cena musical seguida de siglas e termos ainda exige do leitor conhecimento que ele pode não ter. Conferir os critérios de compreensão de EDITORIAL.md antes de concluir qualquer pauta.

## Temporada 0 — Antes do digital

### BTS-A01 — O caminho do som: do instrumento ao alto-falante

- **Pergunta / experiência:** Que etapas existem entre tocar e ouvir? Situação: Ligar instrumento ao combo.
- **Pré-requisitos e dependências:** nenhuma.
- **Modelo / analogia:** seguir as funções do próprio rig, sem analogia adicional.
- **Aplicação musical:** localizar onde o timbre muda.
- **Visual / interação possível:** fluxo real do instrumento à escuta. Interação: não necessária.
- **Aprofundamento / fontes:** níveis e fronteiras dos blocos. Família [F-ELE](#f-ele); verificar documentação e evidências específicas antes de redigir.

### BTS-A02 — O que é o som e como ele vira um sinal elétrico?

- **Pergunta / experiência:** Como vibração vira sinal? Situação: Cantar a mesma nota da guitarra.
- **Pré-requisitos e dependências:** A01.
- **Modelo / analogia:** comparar corda e voz na mesma nota; desenvolver 110/220/330 Hz antes de nomear harmônicos e fundamental, e explicar a passagem do movimento ao sinal.
- **Aplicação musical:** separar altura, intensidade e timbre.
- **Visual / interação possível:** corda, voz e formas de onda. Interação: variar uma grandeza de cada vez.
- **Aprofundamento / fontes:** fase, período e transdutores. Família [F-ACU](#f-acu); verificar documentação e evidências específicas antes de redigir.

### BTS-A03 — O que realmente viaja pelo cabo do instrumento?

- **Pergunta / experiência:** Por que o cabo altera o brilho? Situação: Trocar cabo mantendo os ajustes.
- **Pré-requisitos e dependências:** A02.
- **Modelo / analogia:** interação entre captador, capacitância do cabo e entrada, sem modelo hidráulico.
- **Aplicação musical:** interpretar cabo e posição do buffer.
- **Visual / interação possível:** circuito equivalente, no aprofundamento. Interação: comparar RC ideal, sem simular captador real.
- **Aprofundamento / fontes:** modelo RLC, RC e entrada. Família [F-ELE](#f-ele); verificar documentação e evidências específicas antes de redigir.

### BTS-A04 — Ganho, volume e níveis de sinal

- **Pergunta / experiência:** Por que volume baixo pode continuar distorcido? Situação: Baixar master depois do drive.
- **Pré-requisitos e dependências:** A03.
- **Modelo / analogia:** baixar o master não desfaz clipping anterior.
- **Aplicação musical:** localizar clipping e margem.
- **Visual / interação possível:** ganho e forma limitada. Interação: variar ganho antes/depois do limite.
- **Aprofundamento / fontes:** dBu, dBV, RMS e headroom. Família [F-NIV](#f-niv); verificar documentação e evidências específicas antes de redigir.

### BTS-A05 — O que acontece dentro de um pedal analógico?

- **Pergunta / experiência:** Que trabalhos o circuito do pedal realiza? Situação: Comparar drive e saída em mesmo volume.
- **Pré-requisitos e dependências:** A03,A04.
- **Modelo / analogia:** acompanhar controles e etapas do próprio pedal.
- **Aplicação musical:** interpretar controles e alimentação.
- **Visual / interação possível:** blocos do pedal e alimentação. Interação: não necessária no primeiro contato.
- **Aprofundamento / fontes:** filtros, não linearidade e bypass. Família [F-ELE](#f-ele); verificar documentação e evidências específicas antes de redigir.

### BTS-A06 — Por que a ordem dos pedais muda o som?

- **Pergunta / experiência:** Por que trocar os pedais muda a resposta? Situação: Delay antes ou depois do drive.
- **Pré-requisitos e dependências:** A05.
- **Modelo / analogia:** comparar drive e delay nas duas ordens, ouvindo as repetições.
- **Aplicação musical:** entender série, paralelo e loop.
- **Visual / interação possível:** duas ordens com mesma entrada. Interação: trocar ordem de dois operadores ideais.
- **Aprofundamento / fontes:** não comutatividade e soma. Família [F-FX](#f-fx); verificar documentação e evidências específicas antes de redigir.

### BTS-A07 — Como funciona um amplificador de guitarra ou baixo?

- **Pergunta / experiência:** Como o sinal controla a potência? Situação: Mudar gain e master ao tocar.
- **Pré-requisitos e dependências:** A04,A06.
- **Modelo / analogia:** pré e potência durante a execução, com alimentação separada do sinal.
- **Aplicação musical:** ler estágios e requisitos de carga.
- **Visual / interação possível:** sinal separado da alimentação. Interação: não necessária.
- **Aprofundamento / fontes:** potência, classes e carga. Família [F-AMP](#f-amp); verificar documentação e evidências específicas antes de redigir.

### BTS-A08 — O que a caixa e o alto-falante fazem com o timbre?

- **Pergunta / experiência:** Por que a caixa muda o que você ouve? Situação: Sair da frente do amplificador.
- **Pré-requisitos e dependências:** A02,A07.
- **Modelo / analogia:** reprodução física e posição. Biblioteca: sem analogia adicional.
- **Aplicação musical:** comparar timbre nas mesmas condições.
- **Visual / interação possível:** som direto e reflexões. Interação: comparação angular conceitual, sem dados inventados.
- **Aprofundamento / fontes:** impedância, sensibilidade e associação. Família [F-ACU](#f-acu); verificar documentação e evidências específicas antes de redigir.

### BTS-A09 — Microfones, DI e conexões balanceadas

- **Pergunta / experiência:** Microfone e DI capturam a mesma coisa? Situação: Levar baixo e voz à mesa.
- **Pré-requisitos e dependências:** A03,A04,A08.
- **Modelo / analogia:** comparar captura da caixa com sinal elétrico recebido pela DI.
- **Aplicação musical:** escolher entrada e interpretar captura.
- **Visual / interação possível:** captação versus adaptação. Interação: modo comum ideal opcional.
- **Aprofundamento / fontes:** simetria de impedâncias e CMRR. Família [F-BAL](#f-bal); verificar documentação e evidências específicas antes de redigir.

### BTS-A10 — De onde vêm o ruído, o hum e a microfonia?

- **Pergunta / experiência:** Por que sopro, zumbido e apito são diferentes? Situação: Parar de tocar e ouvir o sistema.
- **Pré-requisitos e dependências:** A04,A09.
- **Modelo / analogia:** ouvir sopro, zumbido e apito; seguir o retorno acústico real.
- **Aplicação musical:** investigar sem remover proteção.
- **Visual / interação possível:** uma volta da realimentação. Interação: não necessária.
- **Aprofundamento / fontes:** ruído, banda e SNR. Família [F-RUI](#f-rui); verificar documentação e evidências específicas antes de redigir.

### BTS-A11 — O áudio analógico tem latência?

- **Pergunta / experiência:** O caminho analógico é instantâneo? Situação: Afastar-se da caixa.
- **Pré-requisitos e dependências:** A02,A08,A10.
- **Modelo / analogia:** distância entre caixa e ouvido; pontos de início e fim da medição.
- **Aplicação musical:** comparar latências equivalentes.
- **Visual / interação possível:** trechos e distância. Interação: distância para tempo, condição do ar explícita.
- **Aprofundamento / fontes:** resposta transitória e atraso de grupo. Família [F-TEM](#f-tem); verificar documentação e evidências específicas antes de redigir.

### BTS-A12 — Do pedalboard analógico ao rig digital

- **Pergunta / experiência:** O que muda quando o rig usa números? Situação: Trocar pedalboard por modelador.
- **Pré-requisitos e dependências:** A01–A11.
- **Modelo / analogia:** seguir o sinal entre entrada, representação numérica e reprodução.
- **Aplicação musical:** entender entradas, saídas e blocos.
- **Visual / interação possível:** fronteiras ADC e DAC. Interação: somente após explicar modelo de conversão.
- **Aprofundamento / fontes:** amostragem, quantização, IR e execução. Família [F-CON](#f-con); verificar documentação e evidências específicas antes de redigir.

## Temporada 1 — Do analógico ao digital

### BTS-001 — O fluxo completo de uma gravação

- **Pergunta / experiência:** Que caminhos separam tocar, gravar e monitorar? Situação: Ouvir efeitos durante a gravação.
- **Pré-requisitos e dependências:** A12.
- **Modelo / analogia:** percurso com ramificações. Biblioteca: 27/13.
- **Aplicação musical:** separar gravação de monitoração direta.
- **Visual / interação possível:** fluxo com caminho direto e software. Interação: selecionar ponto inicial/final.
- **Aprofundamento / fontes:** roteamento, conversores e arquivo. Família [F-CON](#f-con); fontes efetivamente usadas e seus limites em [BTS-001](behind-the-sound/season-01/BTS-001/article.md#referências), v0.1.

### BTS-002 — O que é um driver de áudio?

- **Pergunta / experiência:** Por que o programa precisa conversar com um driver? Situação: Interface funciona num programa e falha noutro.
- **Pré-requisitos e dependências:** 001.
- **Modelo / analogia:** camadas de comunicação. Biblioteca: 27 opcional.
- **Aplicação musical:** entender configuração sem culpar só o hardware.
- **Visual / interação possível:** programa, API, driver e dispositivo. Interação: não necessária.
- **Aprofundamento / fontes:** APIs distintas de drivers e implementação. Família [F-DRV](#f-drv); fontes efetivamente usadas e seus limites em [BTS-002](behind-the-sound/season-01/BTS-002/article.md#referências), v0.1.

### BTS-003 — Como funciona uma interface de áudio?

- **Pergunta / experiência:** O que existe além do conector da interface? Situação: Usar entrada de guitarra e microfone.
- **Pré-requisitos e dependências:** 001.
- **Modelo / analogia:** funções integradas. Biblioteca: 33.
- **Aplicação musical:** ler entradas e saídas.
- **Visual / interação possível:** arquitetura com fronteiras. Interação: não necessária.
- **Aprofundamento / fontes:** pré, conversores, relógios e transporte. Família [F-CON](#f-con); fontes efetivamente usadas e seus limites em [BTS-003](behind-the-sound/season-01/BTS-003/article.md#referências), v0.1.

### BTS-004 — Como funciona um pré-amplificador?

- **Pergunta / experiência:** O que acontece antes de digitalizar? Situação: Alternar entrada Hi-Z e microfone.
- **Pré-requisitos e dependências:** 003,A03,A04.
- **Modelo / analogia:** preparação com margem. Biblioteca: 07/22.
- **Aplicação musical:** interpretar ruído e sobrecarga.
- **Visual / interação possível:** entrada, ganho e limite. Interação: ganho com limite ideal.
- **Aprofundamento / fontes:** EIN, impedância e alimentação. Família [F-NIV](#f-niv); fontes efetivamente usadas e seus limites em [BTS-004](behind-the-sound/season-01/BTS-004/article.md#referências), v0.1.

### BTS-005 — Como funcionam os conversores ADC e DAC?

- **Pergunta / experiência:** Como o sinal vira números e volta? Situação: Gravar e reproduzir uma nota.
- **Pré-requisitos e dependências:** 003,A12.
- **Modelo / analogia:** medir, representar e reconstruir. Biblioteca: 24/25.
- **Aplicação musical:** localizar limites da conversão.
- **Visual / interação possível:** dois lados da fronteira. Interação: medição conceitual com faixa finita.
- **Aprofundamento / fontes:** filtros, arquitetura e atraso. Família [F-CON](#f-con); fontes efetivamente usadas e seus limites em [BTS-005](behind-the-sound/season-01/BTS-005/article.md#referências), v0.1.

### BTS-006 — Entendendo a amostragem digital

- **Pergunta / experiência:** Como amostrar permite reconstruir um sinal? Situação: Ver uma forma de onda na gravação.
- **Pré-requisitos e dependências:** 005.
- **Modelo / analogia:** observações regulares e banda limitada. Biblioteca: 08/23.
- **Aplicação musical:** entender aliasing e reconstrução.
- **Visual / interação possível:** instantes, senoides e saída. Interação: variar frequência do sinal e observação.
- **Aprofundamento / fontes:** Nyquist, banda e anti-alias. Família [F-DSP](#f-dsp); fontes efetivamente usadas e seus limites em [BTS-006](behind-the-sound/season-01/BTS-006/article.md#referências), v0.1.

### BTS-007 — 44,1, 48, 96 ou 192 kHz?

- **Pergunta / experiência:** O que uma taxa maior muda e custa? Situação: Escolher taxa no projeto.
- **Pré-requisitos e dependências:** 006.
- **Modelo / analogia:** mais observações por tempo, mais trabalho. Biblioteca: 08.
- **Aplicação musical:** avaliar carga e implementação sem regra universal.
- **Visual / interação possível:** comparar dados, banda e tempo. Interação: taxa com capacidade e condições fixas.
- **Aprofundamento / fontes:** filtros, transporte e custo. Família [F-CON](#f-con); fontes efetivamente usadas e seus limites em [BTS-007](behind-the-sound/season-01/BTS-007/article.md#referências), v0.1.

### BTS-008 — 16, 24 ou 32 bits?

- **Pergunta / experiência:** O que os bits dizem e o que não dizem? Situação: Escolher formato para gravar.
- **Pré-requisitos e dependências:** 005,006,A04.
- **Modelo / analogia:** régua de representação. Biblioteca: 09.
- **Aplicação musical:** distinguir arquivo, conversor e clipping.
- **Visual / interação possível:** régua e faixa de entrada. Interação: quantização ideal com aviso de dither.
- **Aprofundamento / fontes:** inteiro, flutuante, dither e ruído. Família [F-DSP](#f-dsp); fontes efetivamente usadas e seus limites em [BTS-008](behind-the-sound/season-01/BTS-008/article.md#referências), v0.1.

### BTS-009 — O relógio do áudio digital

- **Pergunta / experiência:** Quem marca o tempo das amostras? Situação: Conectar dispositivos digitais.
- **Pré-requisitos e dependências:** 005,006.
- **Modelo / analogia:** referência temporal e sincronização. Biblioteca: 18.
- **Aplicação musical:** distinguir sincronismo e qualidade.
- **Visual / interação possível:** clocks e instantes definidos. Interação: duas referências com deriva.
- **Aprofundamento / fontes:** jitter de amostragem, word clock e PLL. Família [F-CLK](#f-clk); fontes efetivamente usadas e seus limites em [BTS-009](behind-the-sound/season-01/BTS-009/article.md#referências), v0.1.

### BTS-010 — Como medir a qualidade de uma interface?

- **Pergunta / experiência:** Como interpretar a qualidade medida? Situação: Comparar fichas de interfaces.
- **Pré-requisitos e dependências:** 003,004,005,A10.
- **Modelo / analogia:** pergunta de teste e condições. Biblioteca: sem analogia obrigatória.
- **Aplicação musical:** comparar métricas equivalentes.
- **Visual / interação possível:** mesma referência e banda. Interação: explorar condições de uma tabela real.
- **Aprofundamento / fontes:** THD+N, EIN, SNR e limitações. Família [F-NIV](#f-niv); fontes efetivamente usadas e seus limites em [BTS-010](behind-the-sound/season-01/BTS-010/article.md#referências), v0.1.

## Temporada 2 — Como o áudio viaja

### BTS-011 — Como funciona o áudio USB?

- **Pergunta / experiência:** Como os dados entram e saem por USB? Situação: Interface USB durante a monitoração.
- **Pré-requisitos e dependências:** 001,006.
- **Modelo / analogia:** serviço periódico de fluxos. Biblioteca: 11.
- **Aplicação musical:** separar pacote, intervalo e latência.
- **Visual / interação possível:** chegadas e oportunidades de serviço. Interação: intervalo e capacidade independentes.
- **Aprofundamento / fontes:** endpoints, transferências e microquadros. Família [F-USB](#f-usb); fontes efetivamente consultadas e limites em [BTS-011 v0.2](behind-the-sound/season-02/BTS-011/article.md#referências).

### BTS-012 — USB Audio Class

- **Pergunta / experiência:** O que a classe de áudio padroniza? Situação: Interface reconhecida sem driver específico.
- **Pré-requisitos e dependências:** 002,011.
- **Modelo / analogia:** regras comuns, implementações distintas. Biblioteca: 26.
- **Aplicação musical:** entender compatibilidade e limites.
- **Visual / interação possível:** classe, descritores e fluxo. Interação: não necessária.
- **Aprofundamento / fontes:** versões UAC e operação do dispositivo. Família [F-USB](#f-usb); fontes efetivamente consultadas e limites em [BTS-012 v0.2](behind-the-sound/season-02/BTS-012/article.md#referências).

### BTS-013 — Como funciona o Thunderbolt?

- **Pergunta / experiência:** Como o Thunderbolt integra o dispositivo ao computador? Situação: Comparar interfaces com conexões distintas.
- **Pré-requisitos e dependências:** 011,002.
- **Modelo / analogia:** transporte e integração de memória. Biblioteca: 17.
- **Aplicação musical:** avaliar implementação e caminho real.
- **Visual / interação possível:** controladores e dados em memória. Interação: não simular desempenho sem implementação.
- **Aprofundamento / fontes:** PCIe transportado, DMA e restrições. Família [F-TB](#f-tb); fontes efetivamente consultadas e limites em [BTS-013 v0.2](behind-the-sound/season-02/BTS-013/article.md#referências).

### BTS-014 — Como funciona o PCI Express?

- **Pergunta / experiência:** Como uma interface PCIe alcança a memória? Situação: Comparar placa interna e interface externa.
- **Pré-requisitos e dependências:** 002,013.
- **Modelo / analogia:** controlador, transações e movimentação. Biblioteca: 17.
- **Aplicação musical:** entender por que a ligação não decide tudo.
- **Visual / interação possível:** dispositivo, memória e interrupção. Interação: fila conceitual opcional.
- **Aprofundamento / fontes:** lanes, transações, interrupções e DMA. Família [F-PCI](#f-pci); fontes efetivamente consultadas e limites em [BTS-014 v0.2](behind-the-sound/season-02/BTS-014/article.md#referências).

### BTS-015 — O que é I²S?

- **Pergunta / experiência:** O que I²S conecta dentro do equipamento? Situação: Entender a placa que liga conversor ao processador.
- **Pré-requisitos e dependências:** 005,009.
- **Modelo / analogia:** linha local com dados e referências. Biblioteca: 18.
- **Aplicação musical:** distinguir barramento de placa e interface externa.
- **Visual / interação possível:** dados, relógio de bits e seleção de canal. Interação: não necessária.
- **Aprofundamento / fontes:** temporização e limites elétricos. Família [F-I2S](#f-i2s); fontes efetivamente consultadas e limites em [BTS-015 v0.2](behind-the-sound/season-02/BTS-015/article.md#referências).

### BTS-016 — ADAT, S/PDIF, AES3 e MADI

- **Pergunta / experiência:** Como ADAT, S/PDIF, AES3 e MADI transportam canais? Situação: Ligar pré digital a outro equipamento.
- **Pré-requisitos e dependências:** 006,009.
- **Modelo / analogia:** canais e sincronismo em formatos definidos. Biblioteca: 26.
- **Aplicação musical:** interpretar canais, taxa e conexão.
- **Visual / interação possível:** matriz de papéis e limites. Interação: não comparar apenas velocidade nominal.
- **Aprofundamento / fontes:** codificação, canais, sincronismo e versões. Família [F-DED](#f-ded); fontes efetivamente consultadas e limites em [BTS-016 v0.2](behind-the-sound/season-02/BTS-016/article.md#referências).

### BTS-017 — Áudio sobre Ethernet

- **Pergunta / experiência:** Como áudio compartilha uma rede? Situação: Enviar canais entre palco e mesa.
- **Pré-requisitos e dependências:** 009,011.
- **Modelo / analogia:** transporte compartilhado com sincronização. Biblioteca: 19/26.
- **Aplicação musical:** entender rede, clock e playout.
- **Visual / interação possível:** pacotes, relógios e destino. Interação: fila conceitual sem prometer latência real.
- **Aprofundamento / fontes:** Dante, AVB, AES67 e requisitos. Família [F-NET](#f-net); fontes efetivamente consultadas e limites em [BTS-017 v0.2](behind-the-sound/season-02/BTS-017/article.md#referências).

### BTS-018 — USB × Thunderbolt × PCIe × I²S

- **Pergunta / experiência:** Como comparar transportes sem um ranking vazio? Situação: Escolher a arquitetura de um rig.
- **Pré-requisitos e dependências:** 011–017.
- **Modelo / analogia:** comparar o mesmo caminho e objetivo. Biblioteca: 15/16.
- **Aplicação musical:** separar topologia, driver, banda e prazo.
- **Visual / interação possível:** mapas equivalentes por tecnologia. Interação: não produzir benchmark com sliders arbitrários.
- **Aprofundamento / fontes:** escopo, overhead, controle e implementação. Família [F-COMP](#f-comp); fontes efetivamente consultadas e limites em [BTS-018 v0.2](behind-the-sound/season-02/BTS-018/article.md#referências).

### BTS-019 — Largura de banda não é latência

- **Pergunta / experiência:** Por que maior vazão não garante resposta mais rápida? Situação: Comparar portas de velocidades diferentes.
- **Pré-requisitos e dependências:** 011,018.
- **Modelo / analogia:** capacidade versus tempo de serviço. Biblioteca: 11/15/16.
- **Aplicação musical:** entender especificações sem confundir grandezas.
- **Visual / interação possível:** dois transportes com partidas diferentes. Interação: alterar capacidade sem mudar intervalo.
- **Aprofundamento / fontes:** vazão, fila e tempo ponta a ponta. Família [F-USB](#f-usb); fontes efetivamente consultadas e limites em [BTS-019 v0.2](behind-the-sound/season-02/BTS-019/article.md#referências).

## Temporada 3 — A ciência da latência

### BTS-020 — O que realmente é latência?

- **Pergunta / experiência:** Qual latência interessa ao músico? Situação: Ouvir a própria execução com atraso.
- **Pré-requisitos e dependências:** 001,A11.
- **Modelo / analogia:** começo e fim explícitos. Biblioteca: 13.
- **Aplicação musical:** distinguir entrada, saída e ida e volta.
- **Visual / interação possível:** percursos de medição. Interação: selecionar os pontos de referência.
- **Aprofundamento / fontes:** definição e composição do percurso. Família [F-TEM](#f-tem); fontes efetivas e limites em [BTS-020 v0.1](behind-the-sound/season-03/BTS-020/article.md#referências).

### BTS-021 — Como funciona um buffer de áudio?

- **Pergunta / experiência:** O que o tamanho do buffer realmente informa? Situação: Mudar a configuração da DAW.
- **Pré-requisitos e dependências:** 006,020.
- **Modelo / analogia:** sala de espera e blocos de trabalho. Biblioteca: 12.
- **Aplicação musical:** entender bloco nominal sem prometer total.
- **Visual / interação possível:** capacidade, ocupação e consumo. Interação: variar bloco e ocupação separadamente.
- **Aprofundamento / fontes:** N/fs, filas e política de execução. Família [F-DRV](#f-drv); fontes efetivas e limites em [BTS-021 v0.1](behind-the-sound/season-03/BTS-021/article.md#referências).

### BTS-022 — Os ônibus do áudio digital

- **Pergunta / experiência:** O que os ônibus ajudam a entender no USB? Situação: Ouvir números em múltiplos de um intervalo.
- **Pré-requisitos e dependências:** 011,019,021.
- **Modelo / analogia:** chegada, espera e oportunidade de saída. Biblioteca: 11.
- **Aplicação musical:** entender que perder partida não prova perder dados.
- **Visual / interação possível:** analogia seguida de linha temporal real. Interação: intervalo, fase e capacidade independentes.
- **Aprofundamento / fontes:** High-Speed, bInterval e limites da metáfora. Família [F-USB](#f-usb); fontes efetivas e limites em [BTS-022 v0.1](behind-the-sound/season-03/BTS-022/article.md#referências).

### BTS-023 — O que existe ao redor do buffer?

- **Pergunta / experiência:** Que esperas ficam fora do bloco visível? Situação: Mesmo buffer mas resposta diferente.
- **Pré-requisitos e dependências:** 020,021,022.
- **Modelo / analogia:** viagem com etapas ocultas. Biblioteca: 12/13.
- **Aplicação musical:** interpretar safety buffers e conversores.
- **Visual / interação possível:** camadas sem dupla contagem. Interação: ativar parcelas conceituais sem medir produto.
- **Aprofundamento / fontes:** implementação, transporte e margens. Família [F-DRV](#f-drv); fontes efetivas e limites em [BTS-023 v0.1](behind-the-sound/season-03/BTS-023/article.md#referências).

### BTS-024 — Por que o mesmo buffer gera latências diferentes?

- **Pergunta / experiência:** Por que duas interfaces têm latências diferentes? Situação: Mesmo tamanho de bloco em dois rigs.
- **Pré-requisitos e dependências:** 018,020,021,023.
- **Modelo / analogia:** mesmo trecho nominal, caminhos diferentes. Biblioteca: 13.
- **Aplicação musical:** comparar implementação e condições.
- **Visual / interação possível:** orçamentos por trecho. Interação: somente com dados rastreáveis.
- **Aprofundamento / fontes:** valores reais versus nominal. Família [F-COMP](#f-comp); fontes efetivas e limites em [BTS-024 v0.1](behind-the-sound/season-03/BTS-024/article.md#referências).

### BTS-025 — Frequências maiores reduzem a latência?

- **Pergunta / experiência:** Taxa maior reduz que parte do atraso? Situação: Aumentar taxa e observar a CPU.
- **Pré-requisitos e dependências:** 006,007,021,023.
- **Modelo / analogia:** tempo por bloco e trabalho por segundo. Biblioteca: 08/21.
- **Aplicação musical:** avaliar custo e parcela variável.
- **Visual / interação possível:** bloco fixo em amostras e intervalos fixos. Interação: variar fs, N e orçamento separadamente.
- **Aprofundamento / fontes:** filtros, transporte e deadlines. Família [F-CON](#f-con); fontes efetivas e limites em [BTS-025 v0.1](behind-the-sound/season-03/BTS-025/article.md#referências).

### BTS-026 — Latência reportada × latência real

- **Pergunta / experiência:** O número mostrado pelo programa foi medido? Situação: Comparar painel da DAW e loopback.
- **Pré-requisitos e dependências:** 020,023.
- **Modelo / analogia:** estimativa versus percurso observado. Biblioteca: 13.
- **Aplicação musical:** interpretar compensação e informação reportada.
- **Visual / interação possível:** três valores com origem. Interação: não necessária.
- **Aprofundamento / fontes:** API, estimativa e método físico. Família [F-MED](#f-med); fontes efetivas e limites em [BTS-026 v0.1](behind-the-sound/season-03/BTS-026/article.md#referências).

### BTS-027 — Como medir latência corretamente?

- **Pergunta / experiência:** Como medir ida e volta sem contar outra coisa? Situação: Gravar a saída de volta na entrada.
- **Pré-requisitos e dependências:** 020,026.
- **Modelo / analogia:** eventos conhecidos e correlação. Biblioteca: 13.
- **Aplicação musical:** entender método e limites.
- **Visual / interação possível:** loopback e marcação temporal. Interação: correlação de sinais sintéticos identificados.
- **Aprofundamento / fontes:** resolução, calibração e estatística. Família [F-MED](#f-med); fontes efetivas e limites em [BTS-027 v0.1](behind-the-sound/season-03/BTS-027/article.md#referências).

### BTS-028 — O que é jitter temporal?

- **Pergunta / experiência:** Por que o atraso varia entre tentativas? Situação: Resposta irregular apesar da mesma configuração.
- **Pré-requisitos e dependências:** 009,020,027.
- **Modelo / analogia:** distribuição de tempos. Biblioteca: 14.
- **Aplicação musical:** separar jitter de entrega e de clock.
- **Visual / interação possível:** histograma com referência. Interação: distribuições sintéticas rotuladas.
- **Aprofundamento / fontes:** percentis, pior observado e amostragem. Família [F-MED](#f-med); fontes efetivas e limites em [BTS-028 v0.1](behind-the-sound/season-03/BTS-028/article.md#referências).

### BTS-029 — O que causa estalos e dropouts?

- **Pergunta / experiência:** Por que acontecem estalos e dropouts? Situação: Aumentar carga e ouvir interrupções.
- **Pré-requisitos e dependências:** 021,023.
- **Modelo / analogia:** consumo encontra dados ausentes ou atrasados. Biblioteca: 12/21.
- **Aplicação musical:** distinguir prazo perdido de causa do artefato.
- **Visual / interação possível:** fila antes/depois da falha. Interação: produtor e consumidor com prazos.
- **Aprofundamento / fontes:** underrun, overrun e instrumentação. Família [F-RT](#f-rt); fontes efetivas e limites em [BTS-029 v0.1](behind-the-sound/season-03/BTS-029/article.md#referências).

### BTS-030 — O limite físico da latência

- **Pergunta / experiência:** Qual limite o percurso físico impõe? Situação: Buscar resposta cada vez menor.
- **Pré-requisitos e dependências:** A11,005,020,023.
- **Modelo / analogia:** parcelas físicas e arquitetura. Biblioteca: 13.
- **Aplicação musical:** evitar promessa universal de mínimo.
- **Visual / interação possível:** trechos e hipóteses de limite. Interação: modelo calculado explicitamente.
- **Aprofundamento / fontes:** conversão, propagação e causalidade. Família [F-TEM](#f-tem); fontes efetivas e limites em [BTS-030 v0.1](behind-the-sound/season-03/BTS-030/article.md#referências).

### BTS-031 — Quanto de latência um músico consegue perceber?

- **Pergunta / experiência:** Quanto atraso faz diferença na execução? Situação: Cantar, tocar bateria ou guitarra monitorada.
- **Pré-requisitos e dependências:** 020,A11.
- **Modelo / analogia:** percepção depende da tarefa. Biblioteca: sem limiar universal.
- **Aplicação musical:** interpretar estudos e contexto.
- **Visual / interação possível:** protocolos e variação individual. Interação: não transformar slider em diagnóstico.
- **Aprofundamento / fontes:** psicoacústica, tarefa e desenho experimental. Família [F-PER](#f-per); fontes efetivas e limites em [BTS-031 v0.1](behind-the-sound/season-03/BTS-031/article.md#referências).

## Temporada 4 — O computador como processador de áudio

### BTS-032 — Como um computador processa áudio?

- **Pergunta / experiência:** O que significa processar áudio no computador? Situação: Ligar um efeito e ouvir a mudança.
- **Pré-requisitos e dependências:** A12,006.
- **Modelo / analogia:** operações sobre dados no tempo disponível. Biblioteca: 29 opcional.
- **Aplicação musical:** entender custo sem programação.
- **Visual / interação possível:** entrada, trabalho e saída. Interação: uma operação simples rotulada.
- **Aprofundamento / fontes:** CPU, memória e representação. Família [F-DSP](#f-dsp); fontes efetivas e limites em [BTS-032 v0.1](behind-the-sound/season-04/BTS-032/article.md#referências).

### BTS-033 — O papel do sistema operacional

- **Pergunta / experiência:** O que o sistema operacional coordena? Situação: Áudio convive com outras tarefas.
- **Pré-requisitos e dependências:** 002,032.
- **Modelo / analogia:** recursos compartilhados e agendamento. Biblioteca: 20.
- **Aplicação musical:** distinguir arquitetura de qualidade sonora.
- **Visual / interação possível:** tarefas, interrupções e prioridades. Interação: agenda conceitual.
- **Aprofundamento / fontes:** drivers, memória e escalonamento. Família [F-OS](#f-os); fontes efetivas e limites em [BTS-033 v0.1](behind-the-sound/season-04/BTS-033/article.md#referências).

### BTS-034 — O que é processamento em tempo real?

- **Pergunta / experiência:** O que torna o processamento tempo real? Situação: Média rápida mas ocorrência de estalos.
- **Pré-requisitos e dependências:** 021,029,033.
- **Modelo / analogia:** trabalho precisa chegar antes do prazo. Biblioteca: 21.
- **Aplicação musical:** avaliar previsibilidade.
- **Visual / interação possível:** linha temporal com prazo. Interação: variar custo e prazo.
- **Aprofundamento / fontes:** prioridades, bloqueios e determinismo. Família [F-RT](#f-rt); fontes efetivas e limites em [BTS-034 v0.1](behind-the-sound/season-04/BTS-034/article.md#referências).

### BTS-035 — CPU mais rápida significa menor latência?

- **Pergunta / experiência:** Por que CPU rápida pode falhar no áudio? Situação: Benchmark bom e rig instável.
- **Pré-requisitos e dependências:** 032,034.
- **Modelo / analogia:** vazão média versus cumprimento de prazo. Biblioteca: 15/21.
- **Aplicação musical:** ler piores casos e contexto.
- **Visual / interação possível:** mesma média, caudas diferentes. Interação: distribuições sintéticas com mesmo valor médio.
- **Aprofundamento / fontes:** latência de execução e contenção. Família [F-RT](#f-rt); fontes efetivas e limites em [BTS-035 v0.1](behind-the-sound/season-04/BTS-035/article.md#referências).

### BTS-036 — Como utilizar múltiplos núcleos?

- **Pergunta / experiência:** Como dividir áudio entre núcleos? Situação: Várias pistas e uma cadeia pesada.
- **Pré-requisitos e dependências:** 032,034.
- **Modelo / analogia:** trabalho independente e dependências. Biblioteca: 20.
- **Aplicação musical:** entender limite de paralelismo.
- **Visual / interação possível:** grafo serial e ramos. Interação: distribuir tarefas mantendo dependências.
- **Aprofundamento / fontes:** sincronização, escalabilidade e caminho crítico. Família [F-CPU](#f-cpu); fontes efetivas e limites em [BTS-036 v0.1](behind-the-sound/season-04/BTS-036/article.md#referências).

### BTS-037 — DSP dedicado × CPU × GPU × FPGA

- **Pergunta / experiência:** Que arquitetura executa cada trabalho? Situação: Comparar processadores de rigs.
- **Pré-requisitos e dependências:** 032,034.
- **Modelo / analogia:** realizações distintas da mesma função. Biblioteca: 29 opcional.
- **Aplicação musical:** comparar escopo e custo.
- **Visual / interação possível:** CPU, DSP, GPU e FPGA por função. Interação: não gerar ranking por nome.
- **Aprofundamento / fontes:** paralelismo, transferência e determinismo. Família [F-CPU](#f-cpu); fontes efetivas e limites em [BTS-037 v0.1](behind-the-sound/season-04/BTS-037/article.md#referências).

### BTS-038 — ARM × x86 no áudio profissional

- **Pergunta / experiência:** O que ARM e x86 mudam no áudio? Situação: Trocar a plataforma do computador.
- **Pré-requisitos e dependências:** 032,037.
- **Modelo / analogia:** instruções e implementação do trabalho. Biblioteca: sem analogia obrigatória.
- **Aplicação musical:** evitar ranking por família.
- **Visual / interação possível:** mesma tarefa, condições explícitas. Interação: não simular benchmark de arquitetura.
- **Aprofundamento / fontes:** SIMD, NEON, AVX e portabilidade. Família [F-CPU](#f-cpu); fontes efetivas e limites em [BTS-038 v0.1](behind-the-sound/season-04/BTS-038/article.md#referências).

### BTS-039 — Por que a memória importa?

- **Pergunta / experiência:** Por que memória importa no prazo? Situação: Custo de efeito varia sob carga.
- **Pré-requisitos e dependências:** 032,033.
- **Modelo / analogia:** distância e disputa por dados. Biblioteca: 17.
- **Aplicação musical:** entender cache e recursos compartilhados.
- **Visual / interação possível:** CPU, cache, RAM e DMA. Interação: modelo de contenção sem tempos inventados.
- **Aprofundamento / fontes:** coerência, cache e acesso. Família [F-CPU](#f-cpu); fontes efetivas e limites em [BTS-039 v0.1](behind-the-sound/season-04/BTS-039/article.md#referências).

### BTS-040 — Sistemas operacionais dedicados ao áudio

- **Pergunta / experiência:** O que um sistema dedicado pode mudar? Situação: Rig voltado a uma tarefa.
- **Pré-requisitos e dependências:** 033,034,039.
- **Modelo / analogia:** especialização e compromissos. Biblioteca: sem promoção de produto.
- **Aplicação musical:** avaliar benefícios demonstrados e limitações.
- **Visual / interação possível:** escopo e recursos controlados. Interação: não necessária.
- **Aprofundamento / fontes:** arquitetura, políticas e evidências. Família [F-OS](#f-os); fontes efetivas e limites em [BTS-040 v0.1](behind-the-sound/season-04/BTS-040/article.md#referências).

## Temporada 5 — O mundo dos plugins

### BTS-041 — Como funciona um plugin de áudio?

- **Pergunta / experiência:** Que função um plugin recebe e devolve? Situação: Inserir um efeito na DAW.
- **Pré-requisitos e dependências:** 032,A05.
- **Modelo / analogia:** bloco funcional com estado. Biblioteca: 29.
- **Aplicação musical:** entender execução sem programar.
- **Visual / interação possível:** entrada, estado, parâmetros e saída. Interação: efeito ideal com estado visível.
- **Aprofundamento / fontes:** callback, formatos e ciclo de vida. Família [F-PLG](#f-plg); fontes efetivas e limites em [BTS-041 v0.1](behind-the-sound/season-05/BTS-041/article.md#referências).

### BTS-042 — VST3, AU, AAX, LV2 e CLAP

- **Pergunta / experiência:** Por que há formatos diferentes de plugins? Situação: Plugin não abre num programa.
- **Pré-requisitos e dependências:** 002,041.
- **Modelo / analogia:** contratos de integração. Biblioteca: sem analogia obrigatória.
- **Aplicação musical:** avaliar compatibilidade.
- **Visual / interação possível:** host, formato, sistema e versão. Interação: não necessária.
- **Aprofundamento / fontes:** VST3, AU, AAX, LV2 e CLAP. Família [F-PLG](#f-plg); fontes efetivas e limites em [BTS-042 v0.1](behind-the-sound/season-05/BTS-042/article.md#referências).

### BTS-043 — Como funciona um Noise Gate?

- **Pergunta / experiência:** Como um gate decide quando deixar passar? Situação: Ruído entre frases e notas cortadas.
- **Pré-requisitos e dependências:** A10,041.
- **Modelo / analogia:** porta comandada por detecção. Biblioteca: 21 só como limite.
- **Aplicação musical:** ajustar expectativas sobre caudas.
- **Visual / interação possível:** envelope, limiar e tempos. Interação: variar limiar com sinal sintético.
- **Aprofundamento / fontes:** histerese, detector, attack e release. Família [F-FX](#f-fx); fontes efetivas e limites em [BTS-043 v0.1](behind-the-sound/season-05/BTS-043/article.md#referências).

### BTS-044 — Como funciona um equalizador?

- **Pergunta / experiência:** Como um equalizador altera o timbre? Situação: Retirar graves antes do drive.
- **Pré-requisitos e dependências:** A05,A06,041.
- **Modelo / analogia:** equilíbrio entre componentes. Biblioteca: sem metáfora obrigatória.
- **Aplicação musical:** distinguir resposta e operação.
- **Visual / interação possível:** curvas e exemplos de fase. Interação: filtros ideais identificados.
- **Aprofundamento / fontes:** IIR, FIR, Q e topologia. Família [F-DSP](#f-dsp); fontes efetivas e limites em [BTS-044 v0.1](behind-the-sound/season-05/BTS-044/article.md#referências).

### BTS-045 — Como funciona um compressor?

- **Pergunta / experiência:** Como o compressor reage à dinâmica? Situação: Controlar ataques e sustentação.
- **Pré-requisitos e dependências:** A04,041.
- **Modelo / analogia:** ganho comandado pelo nível ao longo do tempo. Biblioteca: sem regra de volume.
- **Aplicação musical:** interpretar threshold, ratio e tempos.
- **Visual / interação possível:** envelope e ação de ganho. Interação: variar ataque com sinal sintético.
- **Aprofundamento / fontes:** detecção, knee e sidechain. Família [F-FX](#f-fx); fontes efetivas e limites em [BTS-045 v0.1](behind-the-sound/season-05/BTS-045/article.md#referências).

### BTS-046 — Como funciona um delay digital?

- **Pergunta / experiência:** Como um delay digital guarda o passado? Situação: Ajustar repetições ao tocar.
- **Pré-requisitos e dependências:** A11,041.
- **Modelo / analogia:** leitura de dados em outro instante. Biblioteca: 12.
- **Aplicação musical:** entender tempo, feedback e mistura.
- **Visual / interação possível:** memória circular e retorno. Interação: alterar atraso com condições explícitas.
- **Aprofundamento / fontes:** interpolação, buffer e realimentação. Família [F-DSP](#f-dsp); fontes efetivas e limites em [BTS-046 v0.1](behind-the-sound/season-05/BTS-046/article.md#referências).

### BTS-047 — Como funciona uma reverberação?

- **Pergunta / experiência:** Como a reverberação representa um espaço? Situação: Ouvir caudas em sala e plugin.
- **Pré-requisitos e dependências:** A08,041.
- **Modelo / analogia:** reflexões distribuídas no tempo. Biblioteca: 13 opcional.
- **Aplicação musical:** separar sala real e modelo.
- **Visual / interação possível:** reflexões, decaimento e difusão. Interação: reflexões sintéticas, não sala medida.
- **Aprofundamento / fontes:** algoritmos, convolução e parâmetros. Família [F-ACU](#f-acu); fontes efetivas e limites em [BTS-047 v0.1](behind-the-sound/season-05/BTS-047/article.md#referências).

### BTS-048 — O que é uma resposta ao impulso (IR)?

- **Pergunta / experiência:** O que uma IR pode representar? Situação: Carregar uma caixa no modelador.
- **Pré-requisitos e dependências:** A12,041,047.
- **Modelo / analogia:** resposta de um sistema sob condições. Biblioteca: 28.
- **Aplicação musical:** entender o que fica fora de uma IR.
- **Visual / interação possível:** impulso e soma de respostas. Interação: convolução curta com explicação.
- **Aprofundamento / fontes:** LTI, convolução, captura e limites. Família [F-DSP](#f-dsp); fontes efetivas e limites em [BTS-048 v0.1](behind-the-sound/season-05/BTS-048/article.md#referências).

### BTS-049 — Como funciona a modelagem de amplificadores?

- **Pergunta / experiência:** Como modelar um amplificador? Situação: Trocar modelos e comparar resposta ao toque.
- **Pré-requisitos e dependências:** A07,041,048.
- **Modelo / analogia:** modelo representa um escopo do comportamento. Biblioteca: sem promessa de cópia total.
- **Aplicação musical:** avaliar condições e regiões do modelo.
- **Visual / interação possível:** entrada/saída e estados internos. Interação: não treinar modelo sem necessidade.
- **Aprofundamento / fontes:** modelagem física e comportamental. Família [F-MOD](#f-mod); fontes efetivas e limites em [BTS-049 v0.1](behind-the-sound/season-05/BTS-049/article.md#referências).

### BTS-050 — Como funciona o Neural Amp Modeler?

- **Pergunta / experiência:** O que o NAM aprende e executa? Situação: Carregar um modelo e tocar.
- **Pré-requisitos e dependências:** 049,032.
- **Modelo / analogia:** inferência de relação aprendida. Biblioteca: sem cérebro humano.
- **Aplicação musical:** entender treino, inferência e validade.
- **Visual / interação possível:** dados, treino e execução. Interação: não apresentar interação como captura real.
- **Aprofundamento / fontes:** rede, estado, custo e validação. Família [F-NAM](#f-nam); fontes efetivas e limites em [BTS-050 v0.1](behind-the-sound/season-05/BTS-050/article.md#referências).

### BTS-051 — O que é oversampling?

- **Pergunta / experiência:** Por que usar oversampling num efeito? Situação: Drive digital produz componentes indesejadas.
- **Pré-requisitos e dependências:** 006,041,044.
- **Modelo / analogia:** processar temporariamente em outra taxa. Biblioteca: 23.
- **Aplicação musical:** avaliar qualidade e custo.
- **Visual / interação possível:** subida de taxa, efeito e filtragem. Interação: comparar sinais sintéticos.
- **Aprofundamento / fontes:** aliasing, filtros e latência. Família [F-DSP](#f-dsp); fontes efetivas e limites em [BTS-051 v0.1](behind-the-sound/season-05/BTS-051/article.md#referências).

### BTS-052 — Processamento multitaxa

- **Pergunta / experiência:** Como taxas diferentes coexistem na cadeia? Situação: Alguns efeitos usam outra taxa interna.
- **Pré-requisitos e dependências:** 007,051.
- **Modelo / analogia:** conversões locais com interfaces definidas. Biblioteca: 08 opcional.
- **Aplicação musical:** entender custo por trecho.
- **Visual / interação possível:** cadeia com fronteiras de taxa. Interação: modelo de taxas sem benchmarks.
- **Aprofundamento / fontes:** multitaxa e conversão. Família [F-DSP](#f-dsp); fontes efetivas e limites em [BTS-052 v0.1](behind-the-sound/season-05/BTS-052/article.md#referências).

### BTS-053 — Cadeias seriais e paralelas

- **Pergunta / experiência:** Como cadeias seriais e paralelas mudam o processamento? Situação: Somar efeitos e enviar auxiliares.
- **Pré-requisitos e dependências:** A06,036,041.
- **Modelo / analogia:** roteamento, dependências e soma. Biblioteca: 27.
- **Aplicação musical:** entender fase, nível e custo.
- **Visual / interação possível:** grafo com soma. Interação: alterar roteamento com limites explícitos.
- **Aprofundamento / fontes:** caminho crítico e sincronização. Família [F-PLG](#f-plg); fontes efetivas e limites em [BTS-053 v0.1](behind-the-sound/season-05/BTS-053/article.md#referências).

### BTS-054 — Por que alguns plugins adicionam latência?

- **Pergunta / experiência:** Por que um plugin acrescenta atraso? Situação: Inserir limiter ou EQ e mudar resposta.
- **Pré-requisitos e dependências:** 020,041,044.
- **Modelo / analogia:** algoritmo pode precisar de informação futura ou blocos. Biblioteca: 13/12.
- **Aplicação musical:** interpretar compensação e monitoração.
- **Visual / interação possível:** lookahead e alinhamento. Interação: alinhamento calculado de duas trilhas.
- **Aprofundamento / fontes:** FFT, FIR, lookahead e compensação. Família [F-PLG](#f-plg); fontes efetivas e limites em [BTS-054 v0.1](behind-the-sound/season-05/BTS-054/article.md#referências).

## Temporada 6 — Laboratório de áudio

### BTS-055 — Como testar uma interface de áudio?

- **Pergunta / experiência:** Como testar uma interface de modo útil? Situação: Comparar especificações com experiência.
- **Pré-requisitos e dependências:** 010,027,028.
- **Modelo / analogia:** pergunta, controle e repetição. Biblioteca: sem analogia substituindo método.
- **Aplicação musical:** avaliar validade e reprodução.
- **Visual / interação possível:** setup e condições. Interação: não criar bancada por padrão.
- **Aprofundamento / fontes:** incerteza, amostra e protocolo. Família [F-MED](#f-med); fontes efetivas e limites em [BTS-055 v0.1](behind-the-sound/season-06/BTS-055/article.md#referências).

### BTS-056 — USB realmente tem mais latência que Thunderbolt?

- **Pergunta / experiência:** USB é sempre mais lento que Thunderbolt? Situação: Comparar rigs de conexão distinta.
- **Pré-requisitos e dependências:** 018,024,055.
- **Modelo / analogia:** mesmo objetivo com implementações e condições. Biblioteca: 13.
- **Aplicação musical:** evitar causalidade por conector.
- **Visual / interação possível:** comparação controlada por percurso. Interação: explorar só dados reais ou hipóteses rotuladas.
- **Aprofundamento / fontes:** controles, confundidores e amostra. Família [F-COMP](#f-comp); fontes efetivas e limites em [BTS-056 v0.1](behind-the-sound/season-06/BTS-056/article.md#referências).

### BTS-057 — 192 kHz é sempre pior para o processamento?

- **Pergunta / experiência:** 192 kHz é sempre pior para processar? Situação: Aumentar taxa e comparar carga.
- **Pré-requisitos e dependências:** 007,025,055.
- **Modelo / analogia:** mais dados e custos dependentes da implementação. Biblioteca: 08/21.
- **Aplicação musical:** distinguir custo por bloco e por segundo.
- **Visual / interação possível:** mesma tarefa em condições explícitas. Interação: modelo calculado não benchmark.
- **Aprofundamento / fontes:** carga, conversores, taxa e prazo. Família [F-MED](#f-med); fontes efetivas e limites em [BTS-057 v0.1](behind-the-sound/season-06/BTS-057/article.md#referências).

### BTS-058 — Quanto custa executar um plugin?

- **Pergunta / experiência:** Quanto tempo custa um plugin? Situação: Planejar uma cadeia.
- **Pré-requisitos e dependências:** 041,034,055.
- **Modelo / analogia:** tempo de execução com condições. Biblioteca: 21.
- **Aplicação musical:** avaliar orçamento sem só olhar porcentagem.
- **Visual / interação possível:** distribuição por bloco. Interação: dados documentados, sem medição fictícia.
- **Aprofundamento / fontes:** temporização, aquecimento e estatística. Família [F-MED](#f-med); fontes efetivas e limites em [BTS-058 v0.1](behind-the-sound/season-06/BTS-058/article.md#referências).

### BTS-059 — Quanto processamento cabe em 125 µs?

- **Pergunta / experiência:** O que cabe no intervalo de 125 µs? Situação: Processar blocos ligados a USB High-Speed.
- **Pré-requisitos e dependências:** 022,034,058.
- **Modelo / analogia:** prazo depende do caminho, não só da unidade temporal. Biblioteca: 11/21.
- **Aplicação musical:** entender margem e outras parcelas.
- **Visual / interação possível:** linha temporal e custo acumulado. Interação: orçamento sintético rotulado.
- **Aprofundamento / fontes:** janela efetiva, tamanho e escalonamento. Família [F-USB](#f-usb); fontes efetivas e limites em [BTS-059 v0.1](behind-the-sound/season-06/BTS-059/article.md#referências).

### BTS-060 — Quanto custa uma cadeia completa?

- **Pergunta / experiência:** Como os custos se combinam numa cadeia? Situação: Adicionar efeitos ao rig.
- **Pré-requisitos e dependências:** 048,053,058.
- **Modelo / analogia:** dependência, soma e sobrecusto. Biblioteca: 20.
- **Aplicação musical:** avaliar limite medido e interação.
- **Visual / interação possível:** adição incremental com condições. Interação: somente com dados rastreáveis.
- **Aprofundamento / fontes:** cache, coordenação e custo marginal. Família [F-MED](#f-med); fontes efetivas e limites em [BTS-060 v0.1](behind-the-sound/season-06/BTS-060/article.md#referências).

### BTS-061 — Oito amplificadores virtuais simultâneos

- **Pergunta / experiência:** Oito amplificadores virtuais escalam como? Situação: Várias cadeias simultâneas.
- **Pré-requisitos e dependências:** 036,049,050,060.
- **Modelo / analogia:** ramos independentes com recursos compartilhados. Biblioteca: 20.
- **Aplicação musical:** comparar escalabilidade sem multiplicação ingênua.
- **Visual / interação possível:** grafo multicadeia. Interação: carga sintética claramente distinta de teste real.
- **Aprofundamento / fontes:** caminho crítico e contenção. Família [F-CPU](#f-cpu); fontes efetivas e limites em [BTS-061 v0.1](behind-the-sound/season-06/BTS-061/article.md#referências).

### BTS-062 — Como medir estabilidade em áudio digital?

- **Pergunta / experiência:** Como saber se o áudio permanece estável? Situação: Ensaio longo sem interrupções.
- **Pré-requisitos e dependências:** 028,029,034,055.
- **Modelo / analogia:** repetição e prazos observados. Biblioteca: 14/21.
- **Aplicação musical:** distinguir ausência observada e garantia.
- **Visual / interação possível:** tempo, falhas e distribuição. Interação: dados sintéticos ou reais identificados.
- **Aprofundamento / fontes:** duração, boots, amostra e percentis. Família [F-MED](#f-med); fontes efetivas e limites em [BTS-062 v0.1](behind-the-sound/season-06/BTS-062/article.md#referências).

### BTS-063 — Quanto custa o sistema operacional?

- **Pergunta / experiência:** Quanto custo vem do sistema operacional? Situação: Comparar DSP isolado e cadeia real.
- **Pré-requisitos e dependências:** 033,034,058,060.
- **Modelo / analogia:** decomposição com fronteiras mensuráveis. Biblioteca: sem parcela residual causal.
- **Aplicação musical:** evitar atribuir todo resíduo ao SO.
- **Visual / interação possível:** trechos instrumentados e resíduo não localizado. Interação: não necessária.
- **Aprofundamento / fontes:** instrumentação, controles e sobrecusto. Família [F-MED](#f-med); fontes efetivas e limites em [BTS-063 v0.1](behind-the-sound/season-06/BTS-063/article.md#referências).

### BTS-064 — Construindo um sistema de áudio de latência mínima

- **Pergunta / experiência:** Como reduzir latência mantendo função e estabilidade? Situação: Consolidar um rig completo.
- **Pré-requisitos e dependências:** 030,055–063.
- **Modelo / analogia:** otimização de um percurso sob restrições. Biblioteca: 13/21.
- **Aplicação musical:** avaliar compromisso com qualidade e prazo.
- **Visual / interação possível:** mapa completo com evidências. Interação: explorar somente hipóteses e dados separados.
- **Aprofundamento / fontes:** limites, estabilidade e reprodução. Família [F-MED](#f-med); fontes efetivas e limites em [BTS-064 v0.1](behind-the-sound/season-06/BTS-064/article.md#referências).

## Redundâncias, lacunas e sequência

- A03 e BTS-004: a entrada e a impedância reaparecem, mas A03 explica o rig passivo e BTS-004 aprofunda pré, ruído e margem antes do ADC. Retomar com link, sem repetir todo o texto.
- A04 e BTS-008/BTS-010: separar nível elétrico, representação numérica e métricas de desempenho. dBu, dBV, dBFS e SNR não são intercambiáveis.
- A11 e BTS-020–BTS-031: manter A11 no percurso analógico; os posteriores separam definição, blocos, transporte, medição, variabilidade e percepção. BTS-022 não deve ser o único lugar que introduz fila: antecipar o modelo em BTS-011/021.
- BTS-018/BTS-019/BTS-024/BTS-056: arquitetura, grandeza, implementação e teste comparativo têm perguntas distintas. Nenhum conector recebe um ranking universal de latência.
- BTS-015 e BTS-017: I²S local e Ethernet com rede/clock não são substitutos avaliados apenas pela banda. ADAT/AES3/MADI também exigem canais, taxa, sincronismo, distância e contexto.
- BTS-028 e BTS-009: jitter de entrega e jitter do clock devem ter referências separadas; a biblioteca proíbe fundir os dois na metáfora de ônibus.
- A06 e BTS-053: uma pergunta trata o material musical recebido pelos efeitos; a outra acrescenta execução e dependências computacionais.
- BTS-048/049/050: IR linear, modelo físico/comportamental e inferência neural têm escopos distintos. Não apresentar uma IR fixa como amplificador completo nem NAM como garantia de fidelidade em toda condição.
- Processamento distribuído: ainda não tem pauta própria. É uma lacuna a avaliar dentro de BTS-017/036/053/061, separando distribuição por rede e paralelismo local. Proposta registrada, sem criar ou fundir episódio automaticamente.
- Latência de plugins: preparar noções de janela e informação futura antes de apresentar FFT/lookahead em BTS-054. O nível inicial pode explicar o motivo sem exigir algoritmo.
- O catálogo mantém títulos que parecem antecipar conclusão, como BTS-057. A pergunta editorial precisa permanecer aberta e os resultados dependem de evidência. Não alterar o título sem decisão.

## Famílias de fontes — roteiro de pesquisa

As bibliografias verificadas dos artigos existentes ficam em [REFERENCES.md](REFERENCES.md). Para as pautas futuras, as famílias abaixo indicam fontes primárias a coletar e estudos a avaliar; não se atribui a elas validação de uma conclusão ainda não investigada.

### F-ELE

Fontes de A03/A05: circuito equivalente, filtros, bypass e documentação real de alimentação.

### F-ACU

OpenStax e publicações Shure/Celestion já citadas: transdução, ondas, irradiação e ambiente; acrescentar metodologia quando houver comparação.

### F-NIV

RaneNotes de níveis/especificações e documentação dos dispositivos; separar condições e referências.

### F-FX

Documentação de efeitos, literatura de dinâmica/filtros e modelos explícitos; recomendações de fabricantes não viram leis universais.

### F-AMP

Arquitetura de amplificação e manuais de carga do produto concreto; não generalizar números de um manual.

### F-BAL

RaneNote 110, Institute of Professional Sound e documentação de DI e microfone, conforme A09.

### F-RUI

AN-940, publicações de ruído e realimentação e condições de medição citadas em A10.

### F-TEM

OpenStax, literatura de filtros/atraso e definições de percurso; cálculos separados de medidas.

### F-CON

Capítulo de áudio embarcado da Analog Devices e documentação dos conversores/interface do caso.

### F-DSP

Literatura de processamento de sinais, reconstrução, dither e sistemas LTI; CMU e bibliografias acadêmicas rastreáveis.

### F-DRV

Documentação primária das APIs e drivers relevantes: ASIO/Steinberg, Core Audio/Apple e ALSA; registrar versão e implementação.

### F-CLK

Documentação de clock, PLL e sincronização e literatura de jitter; separar relógios e pontos de referência.

### F-USB

Especificações USB e USB Audio Class do USB-IF, descritores e manual do dispositivo; confirmar velocidade, modo e bInterval.

### F-TB

Documentação técnica Thunderbolt/Intel e da interface concreta; distinguir transporte e driver.

### F-PCI

Especificações PCI-SIG e documentação do controlador, DMA e interrupções; indicar disponibilidade e versão da fonte.

### F-I2S

Especificação I²S e folhas de dados NXP/conversores; distinguir temporização e limites de placa.

### F-DED

Especificações AES3, S/PDIF, ADAT e MADI e manuais pertinentes; confirmar escopo/licenciamento e versões.

### F-NET

AES67, IEEE 802.1/AVB/TSN, PTP e documentação de Dante; explicar o que é padrão e o que depende de implementação.

### F-COMP

Documentação das arquiteturas e medições comparáveis; explicitar controladores, computador, driver, taxa, carga e método.

### F-MED

Protocolos reproduzíveis, dados do Lab quando pertinentes e estudos de terceiros com condições, amostra e incerteza.

### F-RT

Literatura de sistemas de tempo real e documentação do ambiente; evidência de prazo, não só média.

### F-PER

Estudos revisados de percepção/execução musical, com instrumento, tarefa, participantes e método; não inventar um limiar único.

### F-OS

Documentação primária do sistema e literatura de escalonamento; nenhuma promessa sobre Inscenity sem evidência do Lab.

### F-CPU

Manuais de arquitetura e literatura de paralelismo/cache; benchmarks somente com condições rastreáveis.

### F-PLG

Especificações oficiais VST3, AU, AAX, LV2 e CLAP e documentação do host; APIs não são sinônimo de resultados de desempenho.

### F-MOD

Literatura de modelagem física/comportamental e validação de sistemas; declarar escopo e dependência do nível.

### F-NAM

Código e documentação oficiais do Neural Amp Modeler, arquitetura/modelos e estudos de validação; treino separado de inferência.
