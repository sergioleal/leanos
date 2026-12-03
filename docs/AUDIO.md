# Áudio USB do LeanOS: o que é genérico, o que é da Quantum, e como suportar outras interfaces

Análise do código real (2026-12-01): `src/drivers/usb_audio.rs` (descritores + filas), `src/drivers/xhci.rs`
(`setup_audio`, `AudioStream`, `CapStream`), `src/drivers/usb.rs` (`audio_thread`), `src/syscall.rs`
(`audio_write/read/info/lat`), `user/src/audio.rs` e `user/src/capture.rs`.

## Resposta curta

**Não há nenhum código específico da Quantum.** Nenhum lugar compara VID/PID (`0x194f:0x0609`) nem tem "quirk". O que
existe é um driver **USB Audio Class 2 (UAC2) genérico, mas estreito**: ele só aceita uma combinação de formato, taxa,
velocidade e tipo de endpoint, que por acaso é a da Quantum. Qualquer interface que caia nessa combinação
funciona sem mudar uma linha; as demais exigem ampliar o driver (não reescrevê-lo). O ponto fraco é de **organização**:
a parte que fala com o hardware está dentro de `xhci.rs` (cerca de 2000 linhas; 2023 em 2026-12-03) e só existe um dispositivo de áudio global.

## 1. O que é genérico e o que é específico

| Peça | Onde | Genérico? |
|---|---|---|
| Descobrir o áudio: varrer o descritor de configuração, achar interface de streaming UAC2, canais, tamanho da amostra, endpoints | `usb_audio::find_playback/find_capture/describe` | **Sim** (UAC2 puro) |
| Ajustar a taxa: `SET_CUR`/`GET_CUR` na fonte de clock | `xhci::setup_audio` | Sim (UAC2), mas **48 kHz** no kernel normal; GET_RANGE só para diagnóstico e taxa selecionável só no kernel-rig (§10) |
| Endpoints isócronos: anel de TRBs, um pacote por microquadro (125 µs), IOC, interrupter próprio | `xhci::AudioStream/CapStream` | Sim para qualquer UAC2 **high-speed** |
| Feedback assíncrono (16.16 amostras/microquadro) | `AudioStream::on_event` | Sim (UAC2 high-speed) |
| Fila de PCM entre programas e driver (`pcm_write/pcm_take`, `cap_push/cap_read`), `audio lat`, `lat=` | `usb_audio.rs`, `syscall.rs`, `ulib` | **Sim, e já é independente de USB** (só fala "quadros estéreo de 24 bits em i32") |
| MIDI do aparelho (porta MIDI da Quantum) | `xhci.rs` (classe MIDI, bulk) | Sim, é classe padrão |
| Controles/mixer da Quantum (roteamento, ganho, monitor direto, Universal Control) | — | **Não suportado**: não existe. O aparelho usa o roteamento que ele traz de fábrica |
| Aux power, USB-C direto | hardware | Específico da Quantum, mas não é código |

### O que o driver *assume* (e que é a Quantum sem estar escrito como tal)

1. **UAC2** (`protocolo 0x20`). UAC1 (interfaces mais simples/antigas) é ignorado.
2. **Amostra de 4 bytes (24 bits em 32)** (`subslot == 4`). Interfaces que só oferecem 16 bits ou 24 bits em 3 bytes
   não são aceitas.
3. **48 kHz** no kernel normal (`rate = 48000`). *(Atualização: hoje o `setup_audio` lê o `GET_RANGE` em todos os kernels, só para diagnóstico; a taxa só é escolhida com `audio.cfg` no kernel-rig, §10.)*
4. **High-speed** (microquadros de 125 µs): `setup_audio` recusa full-speed (`so high-speed por enquanto`).
5. **Saída assíncrona com endpoint de feedback** (`find_playback` exige `fb_ep != 0`). Saída adaptativa/síncrona
   (sem feedback) é recusada.
6. Captura: IN isócrono de dados (feedback implícito, como a Quantum). Outros arranjos de captura não foram vistos.
7. **Canais:** a saída copia o par estéreo em todos os pares (`canal & 1`), então os 4 canais da Quantum recebem o
   mesmo estéreo; a captura entrega só os **2 primeiros canais** aos programas (`ulib::capture` é estéreo fixo, o
   pico de até 8 canais só aparece no `audio info`).
8. **Um único dispositivo de áudio** no sistema (`static AUDIO`), e um xHCI com pelo menos 2 interrupters (o Pi 500
   tem 4 em cada controlador).
9. Pacote máximo de 32 amostras por microquadro (`.min(32)`): 32 amostras x 8000 pacotes/s = 256 kHz, então não limita
   taxas até 192 kHz, mas é um limite escrito no código.

## 2. O que faltaria para outras interfaces

Estimativas em "sessões de trabalho" (cada uma: código + QEMU/compilação + teste com o aparelho). **Nenhuma é
verificável sem a interface na mão** (o QEMU não emula UAC): cada modelo novo exige hardware para validar, e é
aí que mora o risco real, não no volume de código.

| Alvo | O que falta | Esforço |
|---|---|---|
| **Qualquer UAC2 high-speed, 24 em 32, 48 kHz, feedback** | nada (já funciona) | 0 |
| UAC2 com **24 bits em 3 bytes** ou **16 bits** (comum em placas baratas) | aceitar `subslot` 2/3 e converter de/para i32 nos laços `queue_out`/`on_cap` | 0,5 a 1 |
| Taxas 44,1/96/192 kHz | ler `GET_RANGE` do clock, escolher, mudar `nominal`, tamanhos de fila/ring e `RATE`; o `rig` hoje assume 48 kHz | 1 a 2 |
| Saída **sem feedback** (adaptativa/síncrona) | gerar o clock do host (contar 1 pacote = N amostras fixo) e tolerar a deriva; sem feedback a fila deriva | 1 a 2 |
| **Mais de 2 canais** utilizáveis (entradas 3+/saídas 3+) | `capture`/`audio_write` com N canais e seleção de canal no pacote do `rig` | 1 a 2 |
| **UAC1** e/ou **full-speed** | outro parser (descritores UAC1), cálculo de frame de 1 ms, feedback 10.14, anel com granularidade diferente | 3 a 5 |
| **Mixer/roteamento** (Scarlett, Quantum etc.) | protocolo proprietário por modelo (no Linux há drivers de mixer específicos); sem isso vale o roteamento padrão do aparelho, que **pode** ser o que se quer ou não | por modelo, 2+ cada |
| **Dois aparelhos** (ex.: uma interface por entrada e outra por saída) | trocar `static AUDIO` por uma lista, reamostrar/compensar clocks diferentes | grande (5+): evitar |
| **I2S no Pi 500 (HAT com DAC/ADC)** | **backend novo, não USB**: o I2S fica no RP1, exige o controlador I2S (PCIe/RP1), DMA, e configurar o codec por I2C. Reaproveita a fila de PCM, o `rig` e o `lat=` | grande (uma ou duas semanas de trabalho, risco alto sem docs/hardware) |

Sobre modelos citados: **Behringer UMC** e **Focusrite Scarlett** costumam anunciar áudio class-compliant (UAC2), então
o áudio em si tem boa chance de entrar; **não verifiquei os descritores de nenhum dos dois**. O jeito de saber é ligar
no Pi e rodar `lsusb` e `dmesg`: se o `describe` mostrar UAC2 + endpoints isócronos OUT/IN (e as linhas `audio: saída ativa`
aparecerem no boot), é candidata; se o boot disser "só high-speed" ou "nenhuma alternativa serve", o texto diz qual
das premissas da seção 1 falhou.

## 3. Vale separar uma camada de "dispositivo de áudio"?

**Sim, mas pequena, e só quando entrar o segundo backend** (separar antes é especulação). O "meio" já existe: as filas
em `usb_audio.rs` (`pcm_write/pcm_take`, `cap_push/cap_read`) não sabem nada de USB. O acoplamento ruim é só este:
`AudioStream`/`CapStream`/`setup_audio` estão misturados ao resto do xHCI e usam o estado global `AUDIO`.

Desenho proposto (sem implementar):

```
src/audio/                  (novo)
  mod.rs        trait AudioBackend { fn caps(&self) -> Caps; fn service(&mut self) -> bool; fn stop(&mut self); }
                struct Caps { rate: u32, out_ch: u8, in_ch: u8, bits: u8, min_lead_us: u32 }
                static BACKEND: SpinLock<Option<Box<dyn AudioBackend>>>
                pcm.rs   fila de PCM (a de hoje), lat/lead, estatísticas, status()
  usb_uac2.rs   o que hoje está em usb_audio.rs (descritores) + AudioStream/CapStream (movidos do xhci.rs)
  i2s_rp1.rs    (futuro) backend I2S com DMA
```

- `audio_thread` chama `BACKEND.service()` (hoje chama `xhci::audio_service`). O backend consome `pcm_take` e produz
  `cap_push`; o resto (syscalls, `ulib`, `rig`, `lat=`) não muda.
- `Caps` passa a dizer ao `rig` e ao `audio info` a taxa e o número de canais reais (hoje são constantes no código).
- Para o USB, o xHCI continua dono de anéis/interrupters; `usb_uac2.rs` só pede "um TD isócrono" a ele (uma pequena
  interface em `xhci.rs`: `isoch_queue(slot, dci, ...)`), em vez de ficar dentro dele.
- O "driver específico de interface" (quirks) entraria como uma tabela VID/PID → ajustes (ex.: canal de entrada
  preferido, atraso mínimo), e não como um driver novo por aparelho.

Ordem sugerida: (1) mover o código sem mudar o comportamento (custo ~1 sessão, risco baixo porque a Quantum já
mede ~3,9 ms (lead 2,5) e serve de teste de regressão); (2) trocar as constantes (taxa, canais, formato) por `Caps`;
(3) só então ampliar formatos/taxas, aí que valem os esforços da tabela acima.

## 4. Riscos

- **Interfaces que exigem driver proprietário não são viáveis** aqui: ASIO/WDM de fabricante não existe, e dispositivos
  que só falam protocolo próprio (sem UAC) ficam de fora. Se o fabricante tem um "modo class compliant" (comum no
  Mac/iPad/Linux), ele é o caminho. Em alguns modelos esse modo é uma chave física ou um menu.
- **Sem o aparelho não há como testar**: cada interface nova é um ciclo de montar imagem, gravar, olhar o dmesg na tela.
  Um bom primeiro passo barato é o `lsusb`/`dmesg 60` de cada candidata antes de escrever código.
- **O piso de latência** (~3,9 ms escrita→leitura na Quantum com lead 2,5 ms, dos quais ~1,5 ms não são o lead; seção 5) depende do aparelho (conversores, tamanho de pacote
  do USB); outras interfaces podem ser melhores ou piores, e o `rig` precisa da medida (`audio lat`) de cada uma.
- **Alimentação e porta USB** (a Quantum só ligou na USB-C direto e com Aux): outras interfaces têm exigências próprias
  que o código não resolve.
- **Hotplug**: o áudio só é configurado quando o aparelho aparece no boot ou na ligação; trocar de interface com o
  `rig` rodando não foi testado.

## 5. Latência medida da Quantum ES 2 (saída → entrada por cabo, no Pi)

> **Histórico (§5 a §9):** números e metas da época do modo antigo (lead 2,5 ms, total 3,9 ms). Superados: o modo tardio
> chega a lead de 125 µs (§16) e o round trip de produção é ~1,64 ms (§26.6). Vale o que está nos §16 a §26.

Medida com `audio lat X` (cabo Main 1 → entrada 1, ganho no mínimo, 20 cliques de 48 quadros por rodada; o relógio corre
de antes do `audio_write` até a primeira amostra acima de -43 dBFS na leitura da captura) e `source /lat.sh`. Todas as
rodadas abaixo deram **0 perdidas, 0 erros, 0 underruns**. Medianas (mínimo–máximo), em ms:

| Adiantamento (lead) | Rodadas | Escrita → leitura | Total − lead |
|---|---|---|---|
| 6,0 ms | 1 | 7,64 (7,48–7,72) | 1,64 |
| 5,0 ms | 1 | 6,65 (6,48–6,72) | 1,65 |
| 3,0 ms | 2 | 4,44 (4,29–4,58) e 4,65 (4,48–4,72) | 1,44 a 1,65 |
| 2,5 ms | 3 | 3,90 (3,80–3,96), 3,89 e 3,93 (3,85–4,09) | ~1,4 |
| 2,4 ms | 3 | 3,95 (3,73–4,09), 3,77 (3,60–3,84), 4,02 (3,85–4,09) | 1,4 a 1,6 |
| 2,3 ms | 3 | 4,00 (3,90–4,08), 3,81 (3,73–3,95), 3,92 (3,75–3,99) | 1,5 a 1,7 |
| 2,2 ms ou menos | 3 | **nada volta** (pico ~100 de 8,4 milhões) | n/a |

Condições: UAC2 high-speed, pacotes de 125 µs (6 amostras a 48 kHz), 4 canais de saída e 6 de entrada, 24 bits em 32,
IOC a cada 2 pacotes em baixa latência. Jitter (máximo − mínimo dentro de uma rodada): 0,2 a 0,5 ms.

**(1) Ida e volta medida:** com o menor adiantamento estável (2,5 ms), **~3,9 ms** de escrita → leitura. Esse número
**inclui** os 2,5 ms de fila que nós escolhemos.

**(2) Quanto é hardware:** a conta é *total − lead*. Nos pontos de 3, 5 e 6 ms ela dá 1,44 / 1,65 / 1,64 ms, uma reta
de inclinação ~1 (cada ms de lead soma 1 ms, como deveria). Extrapolando para lead 0: **~1,5 ms (faixa 1,4 a 1,65)**.
Isso é tudo o que **não é o lead**, e não só o conversor:

| Parte do ~1,5 ms | Estimativa (não medida separadamente) |
|---|---|
| Nossa coleta da fila para o anel USB (até 2 pacotes de IOC) | 0,1 a 0,25 ms |
| 1 pacote OUT (125 µs) até o aparelho | 0,125 ms |
| Conversores DA + AD e buffers internos da Quantum | ~0,9 a 1,2 ms (o resto, por subtração) |
| 1 pacote IN (125 µs) e nossa leitura/detecção | 0,15 a 0,25 ms |

**Hardware puro (aparelho: DA + AD + buffers internos) ≈ 1 ms ± 0,3 ms**; USB e o nosso caminho de software
somam mais ~0,5 ms. A incerteza vem de três lugares: (a) o spread de 0,2 ms entre rodadas do mesmo lead, (b) a
extrapolação até 0 é de um modelo linear que só foi verificado de 2,3 ms para cima (abaixo disso a saída não volta,
por motivo que **ainda não foi explicado**), e (c) a divisão da tabela acima é estimativa, não medida.

**(3) O que falta para separar melhor:**
- Medir o conversor sem passar por USB: ligar a saída analógica ao osciloscópio (ou a outra interface) e comparar com o
  clique que o Pi pôs na fila. Não feito.
- Entender por que lead < 2,3 ms não devolve nada (hipótese de IST descartada: o xHCI declara 1 microquadro) e, se
  possível, baixá-lo: cada 0,1 ms recuperado vale direto na latência.
- Comparar com o valor oficial da PreSonus: **não achei figura publicada de ida e volta para a ES 2** (só da linha
  Thunderbolt, ~1 ms, que não é este produto); a conferência fica por conta do manual do aparelho.
- Repetir com a Scarlett Solo (`docs/SCARLETT.md`): a diferença entre os dois "total − lead" separa o hardware de cada uma
  do que é nosso.

**Para o `rig`** (guitarra → fone): bloco de coleta + bloco de folga + lead + hardware/USB + DSP. Com bloco 32 e
`lat=2.5`: 0,67 + 0,67 + 2,5 + ~1,5 + 0,1 ≈ **5,4 ms**; com bloco 16, ≈ 4,8 ms; bloco 64, ≈ 6,8 ms. É estimativa
(só a parte de 2,5 + 1,5 foi medida); a medição direta com a guitarra (ou `rig` em loop) ainda não foi feita.

## 6. Reduzir o lead abaixo de 2,5 ms: método, modo tardio e critério de aceite

**Prioridade atual do áudio.** Nada abaixo é resultado medido: é o método e o que o código passou a fazer. Os números só
entram aqui quando o usuário rodar as varreduras no Pi e colar as linhas `RESUMO`.

### 6.1 Por que a saída "não volta" com lead ≤ 2,2 ms (o que se sabe e o que não)

Sabe-se (medido): com 2,2 ms ou menos o clique é **enfileirado** (o contador de quadros tocados sobe 960 por rodada)
mas nada volta pela captura; `audio info` mostra 0 erros e 0 underruns; o IST do xHCI é 1 microquadro (não é isso).
Não se sabe a causa. Hipóteses, em ordem do que o código novo permite separar:

1. **O controlador precisa de uma fila mínima em voo** (~18 pacotes) para escalonar os isócronos; com menos, ele pula os
   TDs sem avisar. Como o "lead" é *ao mesmo tempo* a profundidade da fila e o atraso do áudio, não dá para variar um
   sem o outro. O **modo tardio** separa os dois: a fila fica sempre com 32 pacotes (silêncio), e só a *guarda* (onde o
   áudio entra, `lead` pacotes depois do último pacote concluído) é o atraso. Se a hipótese for verdade, o modo tardio
   volta com guardas bem abaixo de 2,3 ms.
2. **O controlador já buscou o buffer do pacote antes da guarda** (prefetch de TDs/dados). Então escrever "por cima" de
   um pacote que ele já leu é inútil: a guarda tem um piso físico (a janela de prefetch), e o modo tardio vai falhar
   no mesmo ponto (ou acima) do modo atual. A varredura tardia mostra o ponto exato em passos de 125 µs.
3. **O `done` (pacotes concluídos) chega atrasado** (IOC a cada 2 pacotes, volta da thread). Com IOC a cada pacote no
   modo tardio a defasagem cai de até 2 para até 1 pacote; se o piso mudar por isso, era o atraso do evento.
4. **Thread de áudio acordando tarde / ocupada:** `lead_carga.sh` mede com 2 processos ocupando CPU; se o piso subir
   com carga, é interferência (afinidade/prioridade/barramento), não a fila.

### 6.2 O que foi implementado (sem hardware)

- `audio lat MS [t] [q]`: `MS` aceita decimais (passos de 0,125 = 1 pacote); `t` = modo **tardio**; `q` = só a linha
  `RESUMO`. O `audio lat` mostra o adiantamento **efetivo** (arredondado a pacotes; mínimo 1,0 ms no modo atual e 125 µs
  no tardio), porque valores abaixo do mínimo do kernel eram silenciosamente elevados.
- `RESUMO lead X[ tardio]: mediana, min, max, jitter (máx − mín), perdas k/20, erros +N, underruns +N` por passo (erros e
  underruns são a *diferença* durante o teste, não o total desde o boot). Se nada volta: `NADA VOLTOU`.
- **Modo tardio** (`usb_audio::LateCursor`, `xhci::fill_late`): fila de 32 pacotes sempre cheia de silêncio, IOC a cada
  pacote, e o áudio é escrito nos pacotes ainda não enviados a partir de `done + guarda`, mantendo a continuidade entre
  blocos (um pacote preenchido pela metade é completado pelo bloco seguinte). Quando um bloco chega depois da janela, o
  cursor pula para a guarda (silêncio no buraco) e o evento é contado em `pulos da janela` (`audio info`, "tardio (ultima
  vez)"), junto com a **fila mínima** em pacotes. O modo atual não mudou. `rig lat=2.5t` liga o tardio no `rig`.
- Testes no PC (`audiotest/tests/late.rs`, simulam o controlador e o `rig`): o áudio sai inteiro e em ordem com guardas
  de 2 a 16 pacotes; o atraso médio acompanha a **guarda** e não os 32 pacotes da fila; um bloco atrasado gera pulo
  contado sem corromper a ordem. O que o teste **não** prova é o hardware real: se o xHCI já leu o buffer antes da
  guarda (hipótese 2) só o Pi responde.

### 6.3 Roteiro de medida (o usuário roda; cabo Main 1 → entrada 1, ganho no mínimo, 48V/Inst desligados)

1. Modo atual: `source /lead.sh` (2,5 → 1,0 ms, 2 rodadas por passo) e cole as linhas `RESUMO`.
2. Modo tardio: `source /lead_t.sh` (2,5 → 0,25 ms) e cole as linhas `RESUMO`.
3. Sob carga: `source /lead_carga.sh` (2 `spin` ocupando CPU, passos escolhidos dos dois modos) e compare.
4. `audio info` logo depois de uma rodada tardia: anote "fila minima" e "pulos da janela".

**Critério de aceite de um passo** (não basta "voltou"): perdas 0/20, erros +0, underruns +0, jitter baixo (referência
da Quantum no modo atual: 0,2 a 0,5 ms), e o mesmo resultado nas 2 rodadas e sob carga. O **piso estável** é o menor
lead que passa em todos esses critérios; é ele que vira o `lat=` padrão do `rig`. Se o tardio passar, o próximo teste é
`rig lat=<guarda>t` com `carga.sh` (perdas de saída 0 por vários minutos) e, depois, a guitarra.

### 6.4 Resultados

*Primeiros resultados reais em §12 (pacote #0057).* Preencher aqui mais, por passo, com as linhas `RESUMO` coladas pelo usuário (e a data), separando modo atual,
tardio e sob carga.

## 7. Metas e orçamento da latência (software × USB × hardware)

Direção: **o gargalo é o nosso software**, mesmo sem processamento (o `audio lat` não passa por NAM/IR). A tabela separa o
que foi **medido no Pi** do que é **estimativa**; os números de USB e hardware abaixo **não foram medidos separadamente**.

| Parte (escrita → leitura, Quantum, 48 kHz) | Hoje | Natureza | Meta |
|---|---|---|---|
| **Software: lead** (fila de pacotes que o áudio espera antes de sair) | **2,5 ms** (menor estável) | **medido** (a 2,2 ms nada volta) | **≤ 1,0 ms** |
| **Caminho USB** (1 pacote OUT, 1 pacote IN, nossa coleta/IOC e leitura) | ~0,4 ms | **estimativa** | ~0,4 ms (IOC por pacote e leitura sem espera podem tirar ~0,1) |
| **Hardware** (DA + AD + buffers da Quantum) | ~1,0 ms | **estimativa** (total − lead − USB) | ~1,0 ms (fixo) |
| **Total medido** | **3,9 ms** | medido | **≤ 2,5 ms** (1,0 + 0,4 + 1,0 = 2,4, estimado) |

Porcentagem hoje: software 2,5/3,9 = 64%, USB ~10%, hardware ~26% (as duas últimas são estimativas).

Acima do total acima, o `rig` soma: coleta de um bloco + folga inicial (`PRIME`) + DSP.

| Parte do `rig` (guitarra → fone) | Hoje (bloco 32) | Meta (bloco 32) | Meta (bloco 16) |
|---|---|---|---|
| Lead + USB + hardware (tabela acima) | 3,9 | 2,4 | 2,4 |
| Coleta de um bloco | 0,67 | 0,67 | 0,33 |
| Folga inicial (`prime`) | 0,67 | 0 (a testar: `rig ... prime=0`) | 0 |
| DSP (NAM + IR) | ~0,1 | ~0,1 | ~0,1 |
| **Total** | **~5,4** (estimado) | **~3,2** | **~2,8** |

Metas numéricas: **lead ≤ 1,0 ms; total do loopback ≤ 2,5 ms; guitarra → fone ≤ 3 ms com bloco 16 a 32**, que é a faixa
competitiva dos pedais (1 a 3 ms). Cada meta só vale com o critério de aceite da §6.3 (0 perdas, 0 underruns, jitter baixo).

### 7.1 O que do nosso software já foi atacado e o que falta

| Item | Estado |
|---|---|
| Fila de pacotes = atraso do áudio (o lead e a profundidade eram a mesma coisa) | **Modo tardio** (§6): fila de 32 pacotes de silêncio, áudio escrito por cima a partir de `lead` pacotes depois do último concluído. Implementado e testado no PC (ordem e atraso); **falta medir no Pi** |
| Aviso de conclusão (IOC) a cada 32/2 pacotes | No tardio, **a cada pacote** (a defasagem do `done` cai de até 2 para até 1 pacote). No modo atual segue a cada 2 |
| Folga inicial do `rig` (1 bloco de silêncio) | `rig prime=0..4` permite testar 0; **falta medir se estala** |
| Thread de áudio | Gira sem dormir num core reservado (jitter < 5 µs medido); não há o que ganhar aqui sem o resultado das varreduras |
| Laço de leitura da captura | Cada pacote IN gera evento; a leitura é por polling com `yield_now`. Custo estimado ≤ 0,1 ms; **não medido**, só vale mexer se a varredura mostrar jitter de leitura |
| Por que ≤ 2,2 ms não volta | **Ainda desconhecido.** Hipóteses (fila mínima do controlador, prefetch do buffer, atraso do evento) e como cada varredura as separa estão na §6.1. O hardware não permite descobrir por leitura de código |

### 7.2 Próximo passo (depende de medida do usuário)

1. `source /lead_t.sh` (tardio): se passar abaixo de 2,3 ms com 0 perdas, a hipótese da fila mínima está confirmada e o piso
   do software cai para a guarda (a meta de 1,0 ms fica ao alcance); registrar na §6.4.
2. Se o tardio falhar no mesmo ponto, o piso é o prefetch do controlador e a meta de 1,0 ms exige outra abordagem
   (reduzir a janela de prefetch pela configuração do endpoint ou usar menos pacotes por TD); aí a medida de `fila minima`
   do `audio info` decide.
3. Com um piso estável, `rig lat=<guarda>t prime=0` com `carga.sh` (perdas de saída 0 por vários minutos) e, depois, a guitarra.

## 8. Kernel-rig: tabela de resultados por etapa

O kernel-rig (`docs/RIG_KERNEL.md`) começa só com o caminho de áudio e ganha um acréscimo por vez; cada linha abaixo é a mesma
varredura do lead, feita **no Pi pelo usuário**. **Nenhuma medida ainda** (a v0 está pronta e validada só no QEMU com um
aparelho falso). Preencher com as linhas que o kernel-rig imprime na tela (`lead X atual|tardio: total ... soft ... usb/hw ...`).

| Etapa | Lead mínimo estável | Round trip (total) | Jitter | Perdas | Onde engasgou |
|---|---|---|---|---|---|
| Kernel normal (referência, `lead.sh`): 2,5 ms | 2,5 ms | 3,9 ms | 0,2–0,5 ms | 0/20 | (medido; ver §5) |
| v0: só áudio + medida | a medir | a medir | a medir | a medir | |
| 1 passa-direto | | | | | |
| 2 ganho | | | | | |
| 3 NAM | | | | | |
| 4 IR | | | | | |
| 5 MIDI de controle | | | | | |
| 6 pacote/cartão | | | | | |
| 7 tela/D6 | | | | | |

Divisão do total em cada linha: **software** (o lead escolhido) × **USB + hardware** (o resto; USB ~0,4 ms e hardware ~1,0 ms
são estimativas, não medidas).

## 9. Bloco de DSP alinhado ao pacote USB (6 / 12 / 24 / 48 amostras)

Proposta do usuário: a 48 kHz com pacotes de 125 µs são **6 amostras por pacote**; blocos de 6/12/24/48 = 1/2/4/8 pacotes
(0,125 / 0,25 / 0,5 / 1,0 ms), em vez dos 64 de hoje (1,333 ms = 10,67 pacotes).

**Avaliação (sem medida nova ainda):**
- **Faz sentido e é a mesma ideia do plano do kernel-rig** (DSP dentro da thread de áudio, por pacote USB;
  `docs/RIG_KERNEL.md`). Vira uma etapa medida logo depois do passa-direto: blocos 6, 12, 24, 48 (e 64 como controle).
- **O ganho esperado vem de encolher a coleta de bloco e a folga inicial** (no orçamento de `docs/RIG.md` §7: 1,33 ms de
  coleta + 1,33 ms de folga com bloco 64; 0,67 + 0,67 com 32), não de "alinhar" em si. Bloco 6 cairia para 0,125 + 0,125 ms.
- **O lead de 2,5 ms não depende do tamanho do bloco do rig**: é a profundidade da fila de pacotes e a regra de fila/IOC
  (§6). Só mudaria se o DSP rodar **por pacote** dentro da thread de áudio (kernel-rig); no `rig` de usuário o bloco só
  mexe na coleta e na folga.
- **Cuidados:**
  1. **Custo fixo por chamada do NAM.** Hoje ~91 µs por bloco de 64 (modelo "mesa", medido no Pi). O orçamento por pacote é
     125 µs; se houver custo fixo grande por chamada, os blocos 6/12/24 estouram e a CPU não acompanha. A medida decide
     (próximo item).
  2. **IR de convolução particionada:** os plugins `nam` e `ir` hoje exigem bloco potência de 2 entre 16 e 128
     (`supports_block`); a convolução com cabeça de 16 não serve a 6/12/48. Opções: agrupar 3 pacotes em 16 amostras (0,33 ms),
     cabeça de convolução direta pequena, ou fazer o DSP em 16/32 e o resto em anel.
  3. **Variação de 5 a 7 amostras por pacote** (feedback assíncrono): entre o USB e o DSP precisa de um **anel de
     adaptação** (o laço do USB entrega/recebe o número de amostras do pacote; o DSP consome blocos fixos). Na Quantum o
     feedback medido é 6,000 amostras/microquadro (48 001 Hz), então a variação é pequena na prática.
  4. **Estabilidade e eficiência:** blocos menores gastam mais CPU por amostra (custo fixo por chamada) e deixam menos
     margem ao jitter; só valem com o critério de aceite da §6.3.

**O que já dá para medir (sem o kernel-rig):** o `nambench` imprime agora, para cada modelo e caminho, o custo por bloco em
**6, 12, 24, 48, 64, 128 e 256** amostras (antes só 64/128/256), com `% do orçamento` do bloco: é a medida do cuidado 1.
A engine do NAM já foi validada igual bit a bit para blocos 1, 5, 7 e 13 (`nam/tests/inference.rs`), então 6 e 12 são seguros.
**Ainda não medido no Pi.**

**O que falta construir:** a etapa no kernel-rig com um bloco de DSP por pacote (passa-direto e ganho, depois NAM, depois
IR), com o anel de adaptação, e a tabela abaixo preenchida só com o que o usuário medir.

| Bloco (amostras / pacotes / ms) | NAM custo mediana (µs) e % do bloco | Lead mínimo estável | Round trip | Jitter | Perdas | Onde engasgou |
|---|---|---|---|---|---|---|
| 6 / 1 / 0,125 | a medir (`nambench`) | a medir (kernel-rig) | | | | |
| 12 / 2 / 0,25 | a medir | | | | | |
| 24 / 4 / 0,5 | a medir | | | | | |
| 48 / 8 / 1,0 | a medir | | | | | |
| 64 / 10,7 / 1,33 (controle) | ~91 µs (medido, "mesa") | 2,5 ms (kernel normal) | 3,9 ms | 0,2–0,5 ms | 0/20 | |

## 10. Taxas de amostragem acima de 48 kHz

O driver sempre usou 48 kHz fixo e não sabia quais taxas o aparelho aceita. Agora:

**Diagnóstico (todos os kernels).** No boot, antes de escolher a taxa, o driver faz **GET_RANGE** do clock source UAC2
(só leitura) e registra as taxas declaradas: linha `audio-diag: taxas aceitas pelo clock: ...` no `dmesg`/`lsusb`, linha
`taxas aceitas pelo clock: ...` no `audio info`, e `INFO taxas_aceitas: [...] Hz (em uso: N Hz)` no `resultado.txt` do roteiro
`rig`. Lista as taxas padrão (44,1 / 48 / 88,2 / 96 / 176,4 / 192 kHz etc.) que as faixas do aparelho aceitam e, entre
parênteses, as faixas brutas `mín-máx/passo`. O que a Quantum declara de verdade **só o Pi mostra** (nada aqui é suposição).

**Taxa selecionável (só no KERNEL-RIG).** O kernel-rig lê `/dados/testes/rig/audio.cfg` (`rate=96000`) no boot, confere que
o clock aceita essa taxa e que o pacote cabe no endpoint, faz o `SET_CUR`/`GET_CUR` e ajusta o nominal do feedback; se algo
não servir, **fica em 48 kHz** e registra o motivo. **O kernel normal ignora o arquivo e sempre usa 48 kHz** (a regressão do
roteiro `rig` e do `lead.sh` não muda). Amostras por pacote de 125 µs: 44,1 kHz = 5,5125 (5 ou 6, o acumulador fracionário já
trata), 48 kHz = 6, 88,2 = 11,025, 96 kHz = 12, 176,4 = 22,05, 192 kHz = 24. O limite do código é 32 por microquadro e, na
Quantum, os endpoints de 400 B (saída, 4 canais) e 600 B (entrada, 6 canais) comportam 25 amostras por pacote: servem até
192 kHz. Foi corrigido um estouro de `u32` no nominal do feedback (`rate << 16` passava de 4,29e9 acima de 65535 Hz).
O `rig` (player) recusa taxa diferente de 48 kHz com uma mensagem.

**Medida (por que não é uma troca de taxa ao vivo).** Trocar a taxa com o aparelho ligado exigiria parar os endpoints e
reenumerar; o pool de DMA do kernel não libera memória (cada nova enumeração gasta ~0,5 MB de 2 MB). Por isso a taxa é
escolhida **no boot** e o kernel-rig reinicia uma vez por taxa:

1. O roteiro `rig` (kernel normal, `source /testes.sh`) executa **`rig taxas`**: lê as taxas aceitas, grava o plano em
   `/dados/testes/rig/taxas.go` (`pendentes: ...`), a primeira taxa em `audio.cfg` e o cabeçalho de `taxas.txt`. Sem aparelho,
   escreve só `INFO` (nunca FALHA). `rig taxas limpa` cancela.
2. O usuário liga o **kernel-rig** (`config-rig.txt`) com a Quantum e o cabo Main 1 → entrada 1. Para cada taxa pendente ele mede
   4 passos (lead 2,5 ms no modo atual, e 2,5 / 1,5 / 1,0 ms no tardio, 20 cliques cada), **acrescenta** um bloco a
   `/dados/testes/rig/taxas.txt` (taxa, amostras por pacote, linhas `lead X: total ... jitter ... | soft + usb/hw | perdas erros
   underruns` e o menor lead tardio estável), grava a próxima taxa em `audio.cfg` e **reinicia sozinho**. Na última, remove
   `audio.cfg` e `taxas.go` (o boot seguinte volta a 48 kHz). Se não conseguir gravar o estado, **não reinicia** (evita laço).
3. No Windows, `testes-colher.ps1` traz `taxas.txt`. A decomposição software × USB × hardware usa as mesmas estimativas
   (USB ~0,4 ms, hardware ~1,0 ms) só para 48 kHz; **em outras taxas esses dois números não foram medidos**.

**Custo de DSP por taxa (hipótese do dobro a 96 kHz).** O custo de DSP é por pacote: a 96 kHz o pacote tem 12 amostras e a
192 kHz, 24. O `nambench` já mede o NAM por bloco de 6/12/24/48: as linhas **12** (96 kHz) e **24** (192 kHz) são o custo por
pacote nessas taxas, contra o orçamento de 125 µs (o mesmo orçamento em qualquer taxa, porque o pacote é de 125 µs). Como a taxa
de amostras dobra, o custo **por segundo** dobra; por pacote, o custo é o do bloco de 12 ou 24. Não medido.

| Taxa | Amostras/pacote | Aceita pelo clock (Pi) | Lead tardio mínimo estável | Round trip (mediana) | Jitter | Perdas/erros | NAM custo por pacote (nambench) | Onde engasgou |
|---|---|---|---|---|---|---|---|---|
| 44,1 kHz | 5,5 | a medir | a medir | | | | bloco 6 | |
| 48 kHz (padrão) | 6 | a medir | 2,5 ms (kernel normal, medido) | 3,9 ms | 0,2–0,5 ms | 0 | bloco 6 | |
| 88,2 kHz | 11 | a medir | | | | | bloco 12 | |
| 96 kHz | 12 | a medir | | | | | bloco 12 | |
| 176,4 kHz | 22 | a medir | | | | | bloco 24 | |
| 192 kHz | 24 | a medir | | | | | bloco 24 | |

## 11. Varredura do lead automática no plano da rodada (`rig lead`)

Para o usuário só rodar `source /testes.sh` (docs/TESTES.md) com a Quantum ligada e o cabo Main 1 → entrada 1 deixado montado:
o roteiro `rig` aceita uma **linha de plano com argumentos** (`rig lead ...`, que o `/testes.sh` passa ao `teste.sh` depois de `$1`).
O `rig lead` é um subcomando do próprio `rig`: faz a varredura (a mesma do `lead.sh`/`lead_t.sh`), **sem digitar nada**.

| Linha de plano | O que mede | Tempo |
|---|---|---|
| `rig lead modo=atual` | Modo atual: lead 3,0 / 2,5 / 2,375 / 2,25 / 2,125 / 2,0 ms (15 cliques cada) | ~21 s |
| `rig lead modo=tardio` | Modo tardio: 2,5 / 2,0 / 1,5 / 1,0 / 0,75 / 0,5 / 0,375 / 0,25 / 0,125 ms (`rig.rs`) | ~28 s |
| `rig lead carga` | Os dois modos com 2 processos ocupando a CPU (`rig spin`): atual 2,5 / 2,25 e tardio 2,5 / 1,5 / 1,0 / 0,5 | ~25 s |
| `rig lead` (sem modo) | atual e tardio juntos (corta em ~52 s para caber no TS_LIMITE de 60 s) | ~50 s |

Repetir a mesma linha duas vezes no plano dá as "2 rodadas". **Saída** em `/dados/testes/rig/`:
- `lead.txt`: as linhas `RESUMO lead X[ tardio]: mediana, min, max, jitter, perdas k/15, erros +N, underruns +N` (acumula entre as linhas
  do plano e entre rodadas; guarda os últimos ~14 KiB).
- `resultado.txt` (refeito a partir de tudo o que está no `lead.txt`): `RESULTADO rig OK|PARCIAL|FALHA p/t`, `OK lead_estavel_<modo>`
  e `INFO menor_lead_estavel_<modo>: X ms (mediana, jitter)` (menor lead com 0 perdas, 0 erros e 0 underruns) e
  `INFO limite_<modo>` (de onde para baixo nada volta). **Sem Quantum, ou com o clique não voltando, é INFO/MANUAL, nunca FALHA**
  (o primeiro passo sem retorno aborta o resto para não gastar tempo); só dá **FALHA** se o clique volta mas nenhum passo fica
  estável.
- A medida do **kernel-rig** não cabe num único boot do plano (exige trocar o kernel): aparece como `MANUAL kernel_rig` no
  resultado; o usuário liga o `config-rig.txt` e o resultado vem em `/dados/testes/rig/kernel-rig.txt`.

Corrigido junto: `rig selftest` lia `presets.txt` e `/pacote.txt` com um buffer vazio e nunca os via (`INFO ... ausente`); agora lê de verdade.
**Ainda sem medida no Pi** (validado no QEMU só o dispatch do plano e a leitura/veredito a partir de linhas `RESUMO` de exemplo).

## 12. Primeiros resultados reais da varredura do lead (pacote #0057, Quantum no Pi, 2026-12-02)

Medidos pelo usuário com `rig lead` (15 cliques por passo, cabo Main 1 → entrada 1), todos com **0 erros e 0 underruns**; o que está
marcado *hipótese* não foi medido. Fonte: `out\testes\ultimo\rig_atual`, `rig_tardio`, `rig_carga`, `rig_atual2`, `rig_tardio2`.

**Modo tardio, sem carga (mediana em ms; rodada 1 / rodada 2; jitter 0,12 ms, exceto 1,25 ms na rodada 1: 0,35):**

| Lead | 2,5 | 2,0 | 1,75 | 1,5 | 1,25 | 1,0 | 0,75 | **0,5** |
|---|---|---|---|---|---|---|---|---|
| Total | 4,20 / 4,19 | 3,70 / 3,82 | 3,32 / 3,57 | 3,20 / 3,31 | 2,95 / 3,07 | 2,62 / 2,69 | 2,44 / 2,44 | **2,08 / 2,31** |
| Total − lead | 1,70 / 1,69 | 1,70 / 1,82 | 1,57 / 1,82 | 1,70 / 1,81 | 1,70 / 1,82 | 1,62 / 1,69 | 1,69 / 1,69 | 1,58 / 1,81 |

Estável (0 perdas) em **todos** os leads testados, até o menor (0,5 ms). **Round trip de ~3,9 ms (modo atual) para ~2,1 a 2,3 ms (-42%).**

**Modo atual (mediana; perdidos = nada voltou):** rodada 1: 3,0 → 4,44; 2,5 → 3,98; 2,375 perdido; 2,25 → 3,65; 2,125 e 2,0 perdidos.
Rodada 2: 3,0 → 4,70; 2,5 → 4,19; 2,375 → 3,94; 2,25, 2,125 e 2,0 perdidos.

**Decomposição software × USB × hardware com estes dados** (lead 0,5 ms, total 2,08 a 2,31 ms): software = 0,5 ms (**22 a 24%**); o resto, **1,6 a 1,8 ms
(76 a 78%)**, é USB + hardware + fase. As estimativas anteriores (USB ~0,4 ms, hardware ~1,0 ms) somam 1,4 ms: os 0,2 a 0,4 ms restantes não têm
dono medido. **Comparação com os ~1,4 ms "fora o lead" antigos:** nesta mesma rodada o modo atual deu "total − lead" de 1,40 a 1,70 ms e o tardio
1,57 a 1,82 ms; a diferença entre os modos (~0,1 ms) é menor que a variação **entre rodadas** do mesmo modo (0,12 a 0,23 ms, 1 a 2 pacotes), então
**não é significativa**: o "fora o lead" é ~1,4 a 1,8 ms conforme a fase do fluxo, não um valor fixo. *(Hipótese para a fase: o alinhamento
entre os pacotes OUT/IN e o feedback de 1 ms muda a cada início de fluxo; não verificado.)*

### 12.1 A anomalia do modo atual (nada volta em valores alternados)

No modo atual o lead é **também a profundidade da fila**: com IOC a cada 2 pacotes a fila oscila entre `lead − 1` e `lead` pacotes. Os leads que
falham (2,375 = 19 pacotes na rodada 1; 2,25, 2,125 e 2,0 = 18, 17 e 16 na rodada 2) e os que passam (2,25 = 18 na rodada 1; 2,375 = 19 na
rodada 2) **trocam de lado entre rodadas**: o limite está entre 18 e 19 pacotes e depende da fase do fluxo naquele instante. É coerente com a
**hipótese 1 da §6.1** (o controlador precisa de uma fila mínima de ~18 TDs em voo), e o modo tardio a **confirma de forma forte**: com fila fixa de
32 pacotes, a guarda (o atraso do áudio) desce a 0,5 ms (4 pacotes) sem perder nada. Isso **enfraquece a hipótese 2** (prefetch do buffer de dados
antes da guarda): o dado é lido a ≤ 3 pacotes do envio. **Conclusão (não provada por medida direta da profundidade):** o piso de 2,3 a 2,5 ms do modo
atual era a profundidade mínima da fila, não o atraso do áudio.

### 12.2 Sob carga (2 processos `rig spin`)

| Passo | Atual 2,5 | Atual 2,25 | Tardio 2,5 | Tardio 1,5 | Tardio 1,0 | Tardio 0,5 |
|---|---|---|---|---|---|---|
| Resultado | 4,06 ms OK | **perdido** | **perdido** | **mediana 140,57 ms, min 3,03, perdas 13/15 (jitter 137 ms)** | 2,57 ms OK | 2,20 ms OK |

O 140,57 ms é um clique que saiu **140 ms depois** de escrito: a fila de PCM ficou parada porque a thread de áudio do kernel **não rodou** por
esse tempo (sem erros nem underruns, porque a fila de 32 pacotes esvaziou sem evento). **Hipótese (não medida):** entre os passos a reserva dos
cores 2 e 3 **oscila** (a thread de medida e a thread de áudio deixam de ser rt no fim de cada passo), os processos de carga entram nesses cores e
a thread de áudio volta a competir com eles no passo seguinte. **Correção feita (sem medida):** o `rig lead` agora fica rt **a varredura inteira** e
só cria a carga **depois** disso (os `spin` nascem fora dos cores do audio e a reserva não cai entre os passos). **Instrumento novo:** cada linha
`RESUMO` traz `gap_audio X us (>20ms: K)`, o maior intervalo entre voltas da thread de áudio do kernel durante o passo (zerado a cada passo): se o
tardio sob carga ainda falhar, o `gap_audio` diz se foi parada da thread (gap grande) ou outra causa (gap normal).

### 12.3 Mudanças desta versão (pacote seguinte)

- **Modo tardio é o padrão:** `audio lat X` e o `rig` (`lat=`, padrão 1,0 ms tardio). O **modo atual continua como fallback**: `audio lat 2.5 a` e `rig lat=2.5a`
  (os scripts `lat.sh`, `lead.sh` e `lead_carga.sh` passaram a usar `a` para seguir medindo o modo atual). **O fluxo contínuo do `rig` em modo tardio ainda não foi testado
  no Pi** (só o clique); a medida de perdas do `rig` ao vivo (`carga.sh`) precisa ser refeita.
- **Piso do tardio:** novo `rig lead modo=piso` (0,5 / 0,375 / 0,25 / 0,125 ms, 25 cliques cada); `modo=tardio` ganhou 0,375 / 0,25 / 0,125.
- **`rig lead` mantém a reserva rt e traz o `gap_audio`** (acima).

## 13. Segunda rodada real (pacote #0061): piso do tardio, paradas da thread e a fome sob carga

Só round trip. Fonte: `out\testes\ultimo\rig_piso`, `rig_piso2`, `rig_carga2`, `rig_carga3`. Todas com 0 erros e 0 underruns.

### 13.1 Piso do modo tardio: confirmado, e o lead deixou de ser o fator

| Lead (ms) | 0,5 | 0,375 | 0,25 | 0,125 (1 pacote) |
|---|---|---|---|---|
| Rodada 1: mediana (jitter) | 2,20 (0,19) | 2,06 (0,12) | 1,96 (0,12) | **1,81 (0,12)** |
| Rodada 2: mediana (jitter) | 1,93 (0,12) | 1,93 (0,12) | 1,82 (0,12) | 1,93 (0,12) |

Estável (0 perdas) até o menor lead possível (1 pacote). **Round trip de ~1,8 a 1,9 ms** (era 3,9 ms no modo atual: **-52%**), praticamente
**plano** abaixo de 0,5 ms: a guarda de software já não manda; o piso é "fora o lead".

**Decomposição em lead ≈ 0 (1,8 a 1,9 ms), TUDO ESTIMATIVA, nada medido por parte:**
- **Software (a nossa parte):** a guarda mínima de 1 pacote (0,125 ms) mais a coleta pelo laço de serviço (µs) e a detecção do clique na leitura (polling, µs):
  **~0,1 a 0,25 ms**.
- **USB:** um pacote OUT (125 µs) até o aparelho e um pacote IN (125 µs) de volta, mais o evento: **~0,25 a 0,4 ms**.
- **Hardware da Quantum** (conversores DA e AD, buffers e filtros do aparelho): o resto, **~1,2 a 1,5 ms** (por subtração; é a maior fatia, **não** é nossa).
- A variação entre rodadas (1,81 contra 1,93 no mesmo lead) é de 1 pacote: a **fase** do fluxo (alinhamento OUT/IN/feedback a cada início) muda o total em
  ±0,1 ms.

**O que ainda é nosso e dá para cortar:** **quase nada**, no máximo ~0,1 a 0,25 ms. O IOC já é a cada pacote no tardio e a guarda já está no mínimo (1 pacote);
a detecção por polling custa µs. O que sobra é o aparelho, medido contra o clock dele; para separar de verdade conversor e USB falta medir o conversor
sem USB (osciloscópio) ou outra interface.

### 13.2 As paradas de 12 a 49 ms "sem carga": artefato da troca de modo (corrigido)

Os `gap_audio` de 12 a 49 ms apareciam em passos sem carga, apesar de 0 perdas dos cliques. Eram um **artefato de medida**: o intervalo era contado entre a última volta
da thread de áudio no modo anterior e a primeira no novo, e nessa troca a thread estava **dormindo** (`ksleep(5)` do modo normal = até 10 ms, mais acordar e migrar
para um core reservado). **Corrigido:** a primeira volta depois de `set_latency` não conta (`GAP_SKIP`). **Novo contador** `acima de 5 ms` (parada real da
thread; `rig vivo` falha com `vivo_sem_gaps_5ms` se houver alguma). Antes da correção isso **não** indicava risco para o áudio contínuo; a medida real do
contínuo é o `rig vivo` (20 s).

### 13.3 A fome sob carga: causa real achada e corrigida (defeito do escalonador)

O que os dados mostram, nas duas execuções: no passo `atual 2,25` e `tardio 2,5` o `gap_audio` foi **0 us** (a thread de áudio **não rodou nenhuma volta**: nenhum clique
saiu) e no passo `tardio 1,5` o `gap_audio` foi de **30 s**. Esses 30 s são o tempo de vida dos dois `rig spin` (34 s): a thread de áudio ficou **sem CPU enquanto os `spin`
existiram** e voltou quando terminaram. Os passos 1,0 e 0,5 vieram depois, com os `spin` já encerrados, e por isso "estáveis".

**Causa:** em `src/task/mod.rs` (`switch`), a preferência de **afinidade** varria as threads de `cur+1` até `cur+n`, e o último candidato é a **própria thread atual**,
que sempre "já rodou neste core". Um processo que nunca cede a CPU (`rig spin`) ganhava sempre a preferência de afinidade e **nenhuma thread pronta que tivesse
rodado por último em OUTRO core** era escolhida nesse core: a thread de áudio, ao deixar de ser rt no fim de um passo (`audio_latency(0)`), passa a competir nos cores 0 e 1
com os `spin`, e como ela rodara por último no core 2 ou 3, **nunca** era escolhida. Fome determinística, que dura enquanto o hog existir.

**Correção:** o laço de afinidade agora vai de `cur+1` a `cur+n-1` (exclui a atual), cai no "qualquer outra pronta" e só então na atual (`src/task/mod.rs`). A thread atual
passa a ser a **última** opção; a rotação é justa.

**Reprodução e teste de regressão (QEMU, sem hardware):** o aparelho falso do QEMU (`rigk_fake`) ganhou a mesma troca de rt da thread de áudio real; com o escalonador **antigo**
o `rig lead carga` reproduziu a mesma assinatura (tardio 2,5 e 1,5 `NADA VOLTOU`/perdas, e os últimos passos estáveis) e com o **novo** todos os passos tardios ficaram estáveis.
Automatizado em **`scripts\qemu-lead-carga-test.ps1`** (imprime PASSOU ou FALHOU; **falha com o escalonador antigo e passa com o novo**; não toca no cartão).
**Falta confirmar no Pi** (rodar `rig_carga2` de novo). Como o escalonador é compartilhado, a mudança vale para todo o sistema (a rotação passa a ser justa quando há mais
threads prontas que cores); os testes de outras sessões que dependiam de afinidade devem continuar iguais, mas só o Pi mostra.

### 13.4 Modo atual não monotônico

Sem urgência (o tardio é o padrão): coerente com o limite de profundidade de fila de ~18 a 19 pacotes (§12.1).

## 13.5 As suspeitas do usuário para a "pausa de 30 s": o que os dados e o código dizem

O raciocínio do usuário está certo: falta de capacidade esperaria dificuldade com leads **menores**, e o que se viu foi o inverso, então é **implementação**. A causa (§13.3)
é o escalonador, e ela explica o "inverso": os passos que falharam não dependem do **valor** do lead, e sim da **posição** na varredura (os passos logo depois da troca de modo, com
os `rig spin` ainda vivos); os que "passaram" vieram depois de os `spin` terminarem. Ponto a ponto:

1. **Bloqueio na thread de áudio:** **sim**, mas por **não ser escalonada**, não por esperar em lock/sleep: `gap_audio` = 0 µs nos dois passos que falharam significa que o `feed()` **nunca
   rodou** nesses passos (se a thread estivesse presa em lock ou em espera, ela teria rodado antes e depois); a fila de pacotes era a de 32 e o clique ficou na fila de PCM, sem ser movido.
2. **Anel de transferência / event ring (wrap, cycle bit, ER dequeue):** **sem evidência.** Um defeito do anel geraria erros ou eventos estranhos e `gap_audio` normal; aqui
   `erros +0`, `underruns +0` e o laço nem chegou a rodar. Os valores 20 e 12 pacotes (leads 2,5 e 1,5) não são bordas do anel (511 TRBs de saída, fila de 32 no tardio, 464 no normal).
3. **Corrida submissão/conclusão:** sem evidência pelo mesmo motivo (nenhuma submissão aconteceu nos passos que falharam).
4. **Os 30,4 s do `gap_audio`:** não vêm de timeout nem de watchdog: são o tempo de vida dos dois `rig spin` (34 s, calculado pelo `rig lead carga` como `passos × 5 + 4`); o `gap_audio` do
   passo seguinte contou desde a última volta antes do estancamento até a primeira depois de os `spin` terminarem. Não há recuperador envolvido (nada falhou no anel).
5. **Disputa pelo núcleo:** **é a causa.** Sob a reserva rt (cores 2 e 3 só para rt; no código atual só o 3 é exclusivo, §16.1), a thread de áudio, quando deixa de ser rt (fim de cada passo, `audio_latency(0)`), vai para os cores 0 e 1 junto
   com os `spin`; a preferência de afinidade do escalonador favorecia sempre a thread atual (um `spin`) sobre uma pronta que rodara por último em outro core, então a de áudio **nunca** era escolhida.
   Corrigido em `src/task/mod.rs` e provado no QEMU (reproduz com o escalonador antigo, passa com o novo).

**Sobre o isolamento lógico do anel (hipótese do usuário):** o áudio **já tem** interrupter e event ring **próprios** (interrupter 1; o do teclado/D6/MIDI/hub é o 0), e o endereço do
ERDP do áudio é separado; o IRQ não é usado (polling). Um evento HID não entra no event ring do áudio. O que as duas coisas **compartilham** é o controlador (comandos, doorbell,
`CONTROLLERS.lock` na thread USB, que roda nos cores 0 e 1).

## 14. Mapa das portas USB e isolamento da Quantum

**Estado atual (do `dmesg` do dia 2026-12-01, fotografado pelo usuário; não confere o cabeamento de agora):** `xHCI em 0x1f00200000` com a **Quantum na porta 2** (high-speed) e
`xHCI em 0x1f00300000` com o **teclado do Pi 500 na porta 2** (full-speed): ou seja, naquela montagem a Quantum e o teclado estavam em controladores **diferentes**; o D6 estava ausente.
Em qualquer cabeamento novo, o `rig portas` e o `lsusb` dizem a verdade.

**Diagnóstico `rig portas`** (linha de plano `usb_portas limite=900`, resultado em `/dados/testes/usb_portas/`; sem janela de tempo: espera o usuário, termina com `q`/Esc ou no limite): registra em `portas.txt` cada evento com tempo relativo e o par
**xhci N@endereço, porta P**: conexão/desconexão (velocidade), enumeração (VID:PID, nome, classe) e cada **relatório HID do D6** (a prova de que a tecla chegou por aquela porta, até 5 por
segundo), além da tabela final do estado atual de cada porta de cada controlador e dos dispositivos enumerados. O resultado traz `INFO audio_controlador` e se o controlador do áudio
`compartilha` com outros dispositivos ou está `isolado`. Procedimento do usuário: começar pela porta **ao lado do conector de energia (power)**, plugar o D6, apertar **uma tecla**, esperar o
aviso na tela, passar para a próxima porta; depois informar o rótulo físico de cada par (xhci N porta P). **Sem plugar nada termina OK com a tabela atual** (nunca FALHA por falta de evento).

**Diagnóstico persistente (todos os kernels):** `dmesg` e `lsusb` passam a mostrar `xhciN@endereço porta P` em cada dispositivo e em cada evento (`[N ms]` do kernel); o `lsusb` traz também
uma linha por controlador com o estado atual de cada porta; o `audio info` mostra `controlador: xhciN@... porta P` da interface de áudio.

**Política de isolamento (kernel normal e kernel-rig):** o arquivo `/rig.cfg` na raiz do cartão, lido no boot, com `audio_xhci=N` **reserva o controlador xhciN ao áudio**: nele só se configura
aparelho de áudio; teclado, D6, MIDI e hubs nas portas desse controlador ficam **só endereçados, sem driver** (aparece `ISOLAMENTO: dispositivo ... ignorado`). **Não** desliga o outro controlador
(o teclado do Pi 500 precisa dele). Para ativar sem digitar: copiar `rig.cfg.exemplo` (vai na imagem) para `rig.cfg` na raiz do cartão, no Windows; sem o arquivo nada muda. **Cuidado:** reservar o controlador do
teclado do Pi 500 deixa o Pi sem teclado (o `audio_xhci` só serve com a Quantum sozinha ali).

**Mapa físico MEDIDO (2026-12-02, `usb_portas`, pacote #0098; o usuário plugou o D6 em ordem, do conector de energia até a ponta oposta):**

| Posição física | xhci N@endereço, porta P | Observação |
|---|---|---|
| 1 (ao lado do conector de energia) | **usb0 = xhci0@0x1f00200000, porta 1** | o D6 enumerou e mandou tecla (2 relatórios HID) |
| 2 (meio) | **usb1 = xhci1@0x1f00300000, porta 1** | o D6 enumerou; a tecla não chegou (ver abaixo) |
| 3 (ponta, a mais longe do power) | **usb0 = xhci0@0x1f00200000, porta 2** | **onde a Quantum fica hoje** (194f:0609, high-speed); o D6 enumerou, sem tecla |
| teclado interno do Pi 500 | **usb1 = xhci1@0x1f00300000, porta 2** (2e8a:0010, full-speed) | a Quantum está isolada dele (controladores diferentes) |

**Conclusão para o isolamento:** o usb0 serve as posições 1 e 3 e o usb1 serve a posição 2 e o teclado interno. Para a Quantum ficar **sozinha** num controlador: usar a posição 3 e deixar a
posição **1 VAZIA**, com D6/MIDI/outros na posição 2 (usb1, junto do teclado). O mapa saiu certo na ordem física; o roteiro grava `mapa.txt` e um `resultado.txt` incremental.

**Limite conhecido (decisão do usuário: não investir mais):** o D6 reenumerado numa porta nova **não é reconfigurado**: o hotplug enumera (confirmado nas 3 portas), mas depois da troca os relatórios HID não
chegam. Já existe a repetição de DIS/brilho/CONNECT por 12 s ao (re)conectar, sem efeito comprovado; para usar o D6, ligue-o antes do boot na porta desejada. A frente foi encerrada.

**Regra do usuário: sempre registrar em qual xHCI cada dispositivo está.** Todo roteiro `rig` (selftest, `lead`, `vivo`, `soak`, `portas`) grava no `resultado.txt` uma linha
`INFO topologia_usb: usb0 xhci0@0x1f00200000 porta 2 = <nome> (<VID:PID>) (<velocidade>); usb1 xhci1@0x1f00300000 porta 2 = ...` com **todos** os dispositivos enumerados naquele momento, e `MANUAL topologia_mudou`
(com antes e agora) se a topologia for diferente da última vez que um roteiro `rig` rodou (guardada em `/dados/testes/rig_topologia.txt`). A mesma linha vai no cabeçalho do `lead.txt` e do `soak.txt`.

## 15. Terceira rodada real (pacote #0066) e o core de áudio exclusivo

### 15.1 Resultados reais (só round trip)

**Sem carga (`rig_piso`): o conserto do escalonador e do artefato de gap funcionaram.** Tardio estável até 0,125 ms, 0 perdas: mediana **2,07 / 1,95 / 1,81 / 1,71 ms** (leads 0,5 / 0,375 / 0,25 / 0,125),
mínimo 1,52 ms; `gap_audio` de **88 a 222 µs** com `>5 ms: 0, >20 ms: 0` em todos os passos (antes 12 a 49 ms): as pausas sem carga sumiram. **Melhor round trip: 1,71 ms** (era 3,9 ms no modo atual).

**Sob carga (2 `rig spin`): melhorou, mas NÃO resolvido e NÃO determinístico entre execuções.**

| Passo | `rig_carga2` | `rig_carga3` (minutos depois, mesmo plano) |
|---|---|---|
| atual 2,5 | 3,77 OK | 4,02 OK |
| atual 2,25 | 3,63 OK (antes não voltava) | **NADA VOLTOU**, gap 0 |
| tardio 2,5 | 3,95 OK | **NADA VOLTOU**, gap 0 |
| tardio 1,5 | 2,95 OK | **13/15 perdidos** (mediana 143,96 ms; gap 25,8 ms) |
| tardio 1,0 | **NADA VOLTOU**, gap 0 | 2,69 OK (gap 27,8 ms) |
| tardio 0,5 | **NADA VOLTOU**, gap 0 | 2,20 OK (gap 28,7 ms) |

`gap_audio` = 0 µs significa que a thread de áudio **não completou nenhuma volta** no passo (não houve duas chamadas de `feed()` depois da troca de modo): ela **não rodou**. Os passos que falham mudam
de uma execução para outra e não seguem o lead; então a falha é de **escalonamento/contenção**, não de capacidade nem do anel.

### 15.2 Hipótese de trabalho (não provada)

Duas coisas no código batem com a assinatura:
1. **Quem acorda os dorminhocos é só o core 0.** No tick, **apenas o core 0** troca `Sleeping` por `Ready` (`on_tick`, `if core == 0`). A thread de áudio no modo normal dorme (`ksleep(5)`) e a de medida dorme (`sleep(200)`).
2. **Dois laços quentes martelavam a trava global do escalonador** (`SCHED`, um spinlock sem fila, com IRQ desligada): o laço da thread de áudio (`kyield()` a cada volta ociosa) e o laço de leitura da captura (`yield_now()`
   por iteração, 500 ms por clique). Se a trava é disputada o tempo todo pelos cores 2 e 3, o `on_tick` do core 0 pode demorar a entrar e **os sorteios de acordar atrasam**, e quando a thread de áudio não produz, o laço
   de medida gira mais: realimentação positiva que explica a falha não determinística e passos "dentro de uma janela ruim".

### 15.3 A arquitetura implementada (core 3 exclusivo; etapas 1 e 2; medidas ainda por fazer)

- **Fixação (`pin`) da thread de áudio no core 3** enquanto o modo de baixa latência estiver ligado (`task::kpin_audio`, `src/task/mod.rs`): **nada mais é escalonado no core 3** (nem threads rt comuns: o `rig`, o
  `rig lead` e o laço de medida ficam rt só no **core 2**), e os `rig spin` e o resto ficam nos cores 0 e 1 (a reserva continua valendo). *(Correção 2026-12-03: no código atual, com o core de áudio ativo, tudo que não é fixado roda nos cores 0 a 2, rt ou não; só o core 3 é exclusivo da thread de áudio. Vale o §16.1.)* Fora do modo de baixa latência o core 3 volta a ser comum.
- **Busy polling sem escalonador:** a thread de áudio gira em laço ocupado (`spin_loop`) sobre o event ring do xHCI e a fila de saída, **sem `kyield`/`ksleep`**; o laço de leitura da captura da medida
  (`audio lat`, `rig lead`, `rig vivo`) e o laço quente do `rig` também trocaram `yield_now()` por `spin_loop`. Resultado: o caminho quente **não entra mais no escalonador** (sem a trava global).
- **Fora desta etapa:** mascarar o tick/IRQ no core 3 (o tick segue a cada 10 ms e escolhe de novo a mesma thread, o único elegível), filas lock-free SPSC (a fila de PCM e a de captura continuam com `SpinLock`
  de IRQ desligada, curtos) e roteamento de IRQ do xHCI (o áudio usa polling no interrupter 1, sem IRQ). O kernel-rig herda tudo (mesma `audio_thread`).
- **Riscos:** o core 3 fica 100% ocupado **enquanto** o fluxo de baixa latência existe (calor/consumo, aceitável); aplicativos de vários núcleos (por exemplo `nambench`) com a Quantum ativa em baixa latência
  perdem o core 3; a troca de modo custa até um tick (10 ms) para a thread chegar ao core 3. **No QEMU** as latências saem infladas (10 a 15 ms) porque os vCPUs do TCG se revezam e um laço ocupado segura os demais;
  isso **não** vale para o Pi. O teste `scripts\qemu-lead-carga-test.ps1` segue passando (todos os passos estáveis).

### 15.4 Como medir (só round trip)

`rig_carga2` e `rig_carga3` de novo (o mesmo plano), mais `rig_vivo_carga`. **Se a falha sob carga sumir** (todos os passos tardios estáveis em várias execuções, `gap_audio` pequeno), confirma disputa de
núcleo/trava; **se continuar**, o problema está em outro ponto (a decisão seguinte é medir a trava do escalonador diretamente e a escrita do clique na fila de PCM). Registrar aqui o resultado.

## 16. Meta de aceite, medida dentro da thread de áudio (core 3) e o teste de resistência `rig soak`

**Meta de aceite definida pelo usuário** (substitui "reduzir mais"; não reduzir além disso agora): lead **125 µs** (1 pacote, tardio); round trip **mediano < 2 ms** com jitter baixo; carga de **três
núcleos** (`rig spin` nos núcleos 0, 1 e 2; áudio no 3 exclusivo); **zero** perdas, erros e underruns e `gap_audio` sem pausas > 5 ms; **pelo menos 30 minutos** contínuos; **repetibilidade** (mesmo resultado
em duas execuções seguidas). O objetivo da rodada é **demonstrar determinismo sob carga** (sustentar ~1,7 ms com os três outros núcleos ocupados), não um novo recorde. Nada de mudar interface, taxa ou buffers de DSP.

### 16.1 Arquitetura (variáveis isoladas uma por vez)

1. **Core 3 exclusivo (já entregue, §15.3):** a thread de áudio (transporte USB: polling do xHCI, fila tardia, feedback) fica **sozinha** no core 3, em laço ocupado, sem entrar no escalonador.
   **Política de escalonamento atualizada:** com o core de áudio ativo, **todo o resto** (rt ou não: os `rig spin`, o `rig soak`, o shell) roda nos cores **0, 1 e 2**; só o core 3 é exclusivo.
2. **A medida NÃO compete com o transporte:** em vez de um laço de medida num outro núcleo (que sob 3 spins disputaria CPU com eles), a medida é feita **dentro da própria thread de áudio**
   (`src/drivers/audio_soak.rs`): ela escreve o clique e vigia a captura **sem syscall, sem yield, sem laço separado**. O texto dos resultados é montado **fora do core 3**, no contexto da syscall de quem lê.
3. **Instrumentação do caminho crítico:** memória **pré-alocada** (anel fixo de 1024 cliques e histogramas de 320 baldes de 25 µs; *substituído pelo §23: hoje `BUCKET_US = 1` e `BUCKETS = 8192`*), só **atômicos relaxados**: **sem alocação, sem trava, sem formatar texto, sem escrever
   em console ou arquivo** na thread. **Relógio:** contador arquitetural (`CNTPCT_EL0`, via `timer::counter`; mesma frequência de 54 MHz do `CNTVCT_EL0` e sem offset de hipervisor aqui).
4. **Rastreabilidade por clique** (número sequencial; padrão fixo: 48 quadros de 6 000 000 no canal L): `t_escrita`, `t_saida_submetida` (a fila de PCM esvaziou = o clique foi movido para pacotes do xHCI),
   `t_captura` (instante do último pacote de captura tratado quando o limiar foi visto, uma **aproximação** da chegada do pacote) e `t_deteccao`; o resultado distingue **perdido** (o clique saiu e não voltou em 500 ms)
   de **ok**. O `rig soak` imprime os 8 últimos cliques (`INFO rastreio`).
5. **Mesmos pontos de medição e limiar do `audio lat`** (para comparar com 1,71 ms): clique de 48 quadros de 6 000 000, captura drenada antes de cada clique, limiar 60 000 (de 8 388 607) no canal 0, tempo = da escrita até o
   primeiro quadro acima do limiar, 1 clique a cada 200 ms. **Diferenças declaradas:** (a) relógio = contador arquitetural em vez de `ticks()`; (b) a detecção roda na thread de áudio, **sem** a travessia de syscall e o
   escalonamento do laço de usuário: pode medir **alguns µs a menos** que o `audio lat`; (c) o `t_captura` é aproximado.
6. **Duas variantes de medida, para o resultado não depender do laço de medida:** (A) dentro da thread de áudio (`rig soak`, `rig_soak_curto`); (B) no espaço de usuário, `rig lead carga3` (alias `rig_carga3n`, 3 spins; com
   o escalonador novo o laço de usuário compete com os 3 spins nos cores 0-2, então a variante B tende a medir mais ruído). Se A e B concordam no round trip mediano, a medida não depende do laço.

### 16.2 O teste de resistência `rig soak` (linhas de plano)

- `rig_soak min=30 limite=2000` e `rig_soak2 min=30 limite=2000` (a segunda execução, para a repetibilidade); `rig_soak_curto` (2 min) valida antes; `rig_carga3n` é a variante B.
- Roda o round trip **contínuo** por `min` minutos (padrão 30) com **3 `rig spin`**, lead 125 µs tardio, e grava **a cada minuto** uma linha em `/dados/testes/<alias>/soak.txt` (arquivo reescrito a cada minuto, só as
  últimas 40 linhas, pequeno): `n`, `perdidos`, `min`, `p50`, `p99`, `max`, `jitter` (= max − min), `erros`, `underruns`, `gap_max`, `gaps5`. **O soak.txt sobrevive a queda ou travamento** (o último minuto gravado fica).
- `limite=SEGUNDOS` encurta `min` para caber (margem de 40 s) e avisa em `INFO soak_limite`.
- **Veredito no `resultado.txt`** (cada critério OK/FALHA): `soak_duracao`, `soak_lead_125us`, `soak_mediana_menor_2ms` (p50 geral e o pior p50 por minuto < 2000 µs), `soak_jitter_baixo` (max − min por minuto ≤ 500 µs),
  `soak_perdas_zero`, `soak_erros_underruns_zero`, `soak_gap_audio_5ms` (maior gap < 5 ms e 0 voltas acima de 5 ms); `INFO` com **P50, P99, mínimo, máximo e o MAIOR gap_audio**; `MANUAL soak_repetibilidade`.
  Sem Quantum, só INFO.
- **Validado só no QEMU** com um aparelho falso (2 minutos, 3 spins, 601 cliques, 0 perdas): a lógica, o arquivo por minuto e o veredito funcionam; os números (p50 ~190 µs, jitter ~0,9 ms) são do aparelho falso e **não valem**.
  O critério de jitter ≤ 500 µs e o limiar são **escolhas minhas** (o usuário disse só "jitter baixo"): ajustar com os dados reais.

### 16.3 Resultados

*Resultados: §12, §13 e §22 (os números reais do Pi).* O resultado esperado, se o isolamento do core 3 resolver, é: 0 perdas, 0 erros, 0 underruns, `gap_audio` < 5 ms e p50 ~1,7 ms por 30 minutos,
nas duas execuções.

## 17. Quarta rodada real (pacote #0069) e o experimento que separa "laço de medida" de "tardio com guarda 20/12"

### 17.1 Resultados reais (só round trip)

**Sem carga (`rig_piso`):** tardio estável até 0,125 ms, 0 perdas: mediana **2,18 / 1,95 / 1,93 / 1,94 ms** (leads 0,5 / 0,375 / 0,25 / 0,125), mínimo 1,71 ms. **Mas** o `gap_audio` > 20 ms reapareceu (28,4 / 28,6 /
28,8 ms, `>20ms: 1`) nos passos 0,375, 0,25 e 0,125 (no #0066 era 88 a 222 µs).

**Sob carga com o core 3 exclusivo (`rig_carga2` e `rig_carga3`, 2 spins):** padrão **idêntico nas duas execuções** (determinístico e independente do core da thread de áudio): atual 2,5 OK (4,22 / 4,07), atual 2,25 NADA VOLTOU;
tardio 2,5 NADA VOLTOU (gap 0); tardio 1,5 => 13/15 perdidos (mediana 129,74 e 162,07 ms; gap 19,8 e 17,4 ms); tardio 1,0 OK (2,54 / 2,72) e 0,5 OK (1,94 / 2,20). **A hipótese "disputa de core da thread de ÁUDIO" fica descartada como causa única.**

### 17.2 O que isso deixa em aberto, e o experimento

Os passos que falham (3º e 4º da lista: tardio 2,5 e 1,5) **não dá para separar** de duas coisas, porque a ordem da lista é fixa: (a) a **posição/fase** do passo na varredura (o laço de **medida no espaço de usuário**
competindo com os `rig spin`, escalonado de novo só depois de alguns quanta de 10 ms: atrasos de 130 a 160 ms e "nada volta" são típicos disso) e (b) o **valor do lead** (guarda de 20 e 12 pacotes falha sob carga, 8 e 4 passam: um erro do tardio
que depende da profundidade). O experimento da próxima rodada isola as duas:

| Linha de plano | O que varia | Se os passos 2,5 e 1,5 tardio PASSAREM | Se FALHAREM |
|---|---|---|---|
| `rig_carga2` / `rig_carga3` (variante antiga) | medida no laço de usuário, 2 spins | referência (falha) | |
| **`rig_carga_k1`** (`rig lead carga3 kernel`) | **medida DENTRO da thread de áudio** (core 3), 3 spins nos cores 0-2, ordem normal | o problema era o **laço de medida** (artefato do instrumento) | o problema é do **tardio** (ou da posição); ver `rig_carga_k2` |
| **`rig_carga_k2`** (`... kernel inversa`) | idem, passos tardios em **ordem inversa** (0,5 → 1,0 → 1,5 → 2,5) | — | se as falhas **seguirem a posição** (3º e 4º passos, agora 1,5 e 1,0) => fase/escalonamento; se **seguirem o lead** (2,5 e 1,5 falham de novo) => **bug do tardio com guarda 20/12**: olhar o anel (wrap, cycle bit, ER dequeue) com esses valores |

As duas variantes ficam lado a lado no `lead.txt` (a nova traz `medida=kernel` no fim de cada linha). A variante nova mede **dentro da thread de áudio** (§16): a resolução da mediana é a do histograma (balde de 25 µs, ±12 µs); mínimo e máximo
são exatos. Um passo da variante nova leva ~4 s (clique a cada 200 ms durante ~3,3 s), então a varredura de 6 passos cabe em ~25 s.

### 17.3 O gap > 20 ms sem carga: instrumento novo

A primeira volta depois de `set_latency` já não conta (§13.2), então estes 28 ms **não** são o artefato de troca de modo (nos passos 0,375 / 0,25 / 0,125 o modo não muda: tardio → tardio). **Ainda não há causa.** Hipóteses a separar: algo que segura o
core 3 por ~3 ticks (a trava global do escalonador num `println` ou syscall de outro core, uma IRQ roteada ao core 3) ou o próprio `sleep` do laço. Instrumento: a thread de áudio guarda os **últimos 16 intervalos > 5 ms com o instante** (ms desde o boot), mostrados no
`audio info` (`gaps>5ms (ms_desde_boot:gap_us)`), e o `rig lead` escreve no `lead.txt` o marcador `# passo N ... inicio t=... ms` de cada passo e uma linha `# gap_audio gaps>5ms ...` no fim: coincidência de instante com o início de um passo
ou com a escrita de uma linha pelo programa aponta o culpado.

## 18. Os gaps de ~28 ms: gravação no SD? o que foi verificado e o que mudou

O micro SD **não** passa pela USB: é o controlador SDHCI do SoC, lido por PIO no contexto de quem chama (sob a trava do sistema de arquivos), sem passar pelo xHCI do RP1. Ponto a ponto:

- **(a) Em qual core roda a escrita no SD e quais IRQs do GIC chegam ao core 3.** A escrita roda no core **de quem chamou** (o programa de teste, nos cores 0-2); a máscara de IRQ da trava (`SpinLock`) é **local** do core que a toma. **A única IRQ habilitada no GIC, em qualquer core, é a do timer** (`gic::enable(timer::IRQ_ID)` em `main.rs` e `smp.rs`): o xHCI é por **polling** e o SDHCI também, então **nenhuma IRQ do xHCI ou do SD chega ao core 3**; só o tick.
- **(b) Locks, heap e console no caminho da thread de áudio.** O laço da thread de áudio usa: `AUDIO.lock` (só no xHCI de áudio: anel de saída/captura; outros usos são `setup`/`detach`), `PCM.lock` (fila de PCM, **compartilhada** com o `pcm_write` do usuário, seção curta) e atômicos. **Não** usa heap, console, sistema de arquivos nem a trava do SD. **O único acoplamento com uma trava global é o tick:** o tratador do timer entra em `on_tick` e toma a trava global do escalonador (`SCHED`), que outros cores seguram por tempos longos
  (por exemplo `reap()` liberando as páginas de um processo que terminou, `exit`, criação de thread). Um tick no core 3 durante isso **espera a trava com a IRQ mascarada** e para a thread de áudio, mesmo ela não fazendo nada de escalonamento.
- **(c) O `lead.txt` já só é gravado no FIM** do `rig lead` (as linhas se acumulam em memória), então **a escrita no SD não ocorre durante os passos**. Mas o `rig lead` **imprimia uma linha na tela depois de cada passo**, e rolar o console de 1080p (um `memmove` de ~8 MB no framebuffer sem cache) leva da ordem de dezenas de ms.
  **Os dados batem com isso:** a linha do passo N é impressa logo depois do fim do passo N, ou seja, **dentro da janela de estatística do passo N+1**; os gaps de 28 ms apareceram nos passos 2, 3 e 4 (0,375 / 0,25 / 0,125 ms) e **não** no 1º (0,5 ms), que não tem linha impressa antes dele (e sob carga, no 1,0 ms, depois de uma linha). **Hipótese, não provada:** a impressão (bus/framebuffer, ou a trava do console) atrasa o core 3.
  **Mudança:** o `rig lead` **não imprime nada durante a varredura** (todas as linhas saem no fim). Se os gaps de 28 ms sumirem na próxima rodada, a causa é a impressão; se ficarem, não era.
- **(d) O soak** guarda tudo em RAM no core 3 (anel e histogramas) e o programa de usuário (fora do core 3) **grava o `soak.txt` a cada minuto e imprime uma linha por minuto**: o `gap_audio` máximo do soak diz se essa gravação e essa impressão interferem (`soak_gap_audio_5ms`).
- **Mudança no kernel (a parte da arquitetura que faltava): o tick fica DESLIGADO no core 3 enquanto a thread de áudio está fixada nele** (`timer::tick_off` ao fixar, `tick_on` antes de soltar). Com isso o core 3 **nunca mais entra no tratador de IRQ nem toca a trava do escalonador**: nenhuma dessas esperas pode parar a thread de áudio, o que elimina o acoplamento do item (b) por construção, **seja qual for** o que estiver segurando a trava nos outros cores. No QEMU o teste de regressão de carga (duas variantes de medida) continua passando.
  Risco: se a thread de áudio morrer fixada com o tick desligado, o core 3 não volta a escalonar até o reinício (ela religa o tick ao sair do modo de baixa latência).

**Como verificar na próxima rodada:** `rig_piso` (4 passos, agora sem impressão entre eles), `rig_carga_k1`, `rig_carga_k2` e `rig_soak_curto`: o `gap_audio` deve ficar em dezenas a centenas de µs, sem `>5ms`. Se ainda aparecer `>5ms`, o `lead.txt` traz os instantes (`# passo N ... t=` e `gap_audio gaps>5ms ...`) para ver o que coincide.

## 19. Evolução do round trip, e o que o `rig soak` passa a registrar (próxima versão; o #0078 não muda)

### 19.1 Evolução (mediana; números dados pela gestão a partir das rodadas, exceto onde marcado)

| Marco | Round trip | Como foi medido |
|---|---|---|
| Original (modo atual, lead 2,5 ms) | **3,98 ms** | `audio lat`, laço de usuário |
| Modo tardio com o piso do lead | **2,08 ms** | `rig lead`, laço de usuário (rodada #0057) |
| Sem carga, após o conserto do escalonador (#0066) | **1,71 ms** | `rig lead`, laço de usuário |
| Sob carga (#0074) | **1,56 ms** | medida **dentro da thread de áudio** (`rig lead ... kernel`) |

**Diferença entre as duas medidas** (os pontos de instrumentação mudaram): o **laço de usuário** escreve o clique por **syscall** (`audio_write`), lê a captura por **syscall** em polling e só vê o quadro **depois** de a syscall copiar
e devolver (o kernel aloca um vetor temporário a cada leitura); o instante final é o da volta da syscall. A medida **dentro da thread de áudio** escreve direto na fila de PCM e olha o anel de captura no **mesmo laço que serve o xHCI**,
a cada volta de microssegundos, sem syscall, sem escalonamento e sem alocação. Ela, portanto, **omite** o custo de entrada e saída de syscall e o atraso do escalonamento do laço de usuário. A diferença 1,71 contra 1,56 ms (**0,15 ms ≈ 1 pacote de 125 µs**)
é maior do que a sobrecarga esperada de uma syscall (dezenas de µs), e a **fase** do fluxo (OUT/IN/feedback) já varia ±0,1 ms entre rodadas: com os dados que tenho **não dá para separar** instrumento de fase. Além disso, são **cargas e rodadas
diferentes** (sem carga contra sob carga). A comparação direta, na **mesma** execução, é o par `rig_piso`/`rig lead ... kernel`.

### 19.2 O que o `rig soak` registra a mais (versão seguinte, sem alterar a configuração do teste de 30 min)

Em RAM, sem alocação e sem travas no caminho crítico (escritor único: a thread de áudio):
- **P99,9 exato**: guarda-se os **32 maiores** latências do teste inteiro (valor, número do clique e instante); com ~9 000 cliques, o P99,9 é o 9º maior (ordem `ceil(n × 0,001)`), exato para até 32 000 cliques; acima disso, aproximado pelo
  histograma de 25 µs.
- **Latência máxima GLOBAL** com o **clique e o minuto** em que ocorreu, e os 5 maiores.
- **Cliques acima de 3 ms**: contagem e, para os últimos 16, a latência, o clique, o minuto e o **maior `gap_audio` da janela naquele instante** (o gap do instante exato é aproximado pelo máximo da janela).
- No `resultado.txt`: `INFO soak_p999`, `soak_max_global`, `soak_acima_3ms`, `soak_clique_grande`, `soak_top`; no **`soak.txt`**, uma linha **`# RESUMO GLOBAL`** ao final (n, perdidos, mín, P50, P99, P99,9, máximo global com clique e minuto, acima de 3 ms, erros,
  underruns, gap máximo) e as linhas dos cliques grandes. A topologia xHCI já vai no cabeçalho. Validado só no QEMU (aparelho falso; números sem valor).

## 20. O soak de 30 min com 3600/3600 cliques perdidos: pré-verificação e o A/B do tick

**O que os dados do #0079 dizem** (`rig_soak`, 30 min completos): **todos** os cliques perdidos (n=0 e 120 perdidos em **cada** minuto, a 2 cliques/s: é o tempo-limite de 500 ms por clique), erros 0, underruns 0, `gap_audio` máx 58 µs, rastreio
`PERDIDO: escrita->saida_submetida 2 us, ->captura 0 us`. A thread de áudio e o xHCI estavam saudáveis; o clique **saiu** (a fila de PCM esvaziou em 2 µs) e **nada voltou**. O `soak_curto` do #0074 deu 301 cliques a ~5/s.

**Hipótese A (cabo/ganho):** o cabo Main 1 → entrada 1 não estava ligado ou a entrada estava sem ganho. **Hipótese B (regressão):** a única mudança no caminho do áudio entre o #0074 e o #0079 é o **tick desligado no core 3** (`07dc402`; o resto foi
interface do programa de teste). **Comparação do código:** `git diff b15b6f2..HEAD` no kernel mexe só em `timer.rs` (`tick_off`/`tick_on`), `usb.rs` (chama os dois ao fixar/soltar) e `audio_soak.rs`/`syscall.rs` (estatísticas). Nenhum toca o anel de captura, o event ring ou o feedback. No QEMU a medida dentro
da thread **funciona com o tick desligado** (o aparelho falso devolve o clique). **Não achei regressão por leitura**, mas também **não dá para descartar B só por leitura**: o hardware real não foi testado com o tick desligado de outro jeito.

**O que foi feito, para o próximo soak decidir sozinho:**
1. **Pré-verificação do loopback (~6 s) antes dos minutos:** zera os picos da captura, liga a medida a 1 clique a cada 100 ms por 3,5 s e lê o resultado. Se **nenhum** clique voltou, o soak **aborta cedo** (nenhum minuto gasto, sem criar os 3 `spin`) e o resultado
   **distingue**: `MANUAL cabo` (a captura está **viva**, pacotes novos, mas a entrada ficou **sem sinal**: cabo, ganho ou volume), `FALHA soak_captura_parada` (nenhum pacote de captura novo: **regressão** do driver/xHCI, não o cabo) ou `FALHA soak_deteccao` (a entrada teve pico ≥ 20% e mesmo assim nenhum
   clique foi detectado: **regressão** da detecção). Registra `INFO soak_preverif` com cliques, perdidos, pacotes de captura (antes e depois) e o **pico da entrada por canal** (`c1=..% .. c6=..%`, ou "sem sinal de captura").
2. **`audio-info.txt` na pasta do soak:** o `audio info` antes e depois da pré-verificação e no fim do teste.
3. **A/B do tick:** `rig soak ... tick=on` mantém o tick ligado no core 3 (o `audio_latency` ganhou o bit 30). **`rig_soak_tick`** (2 min, tick ligado) contra **`rig_soak_curto`** (2 min, tick desligado) separa B: se o curto sem tick perde todos os cliques com o cabo bom e o curto com tick não, o
   tick desligado é a regressão (e o `tick=on` vira o padrão); se os dois perderem, a causa é cabo/ganho ou outra coisa, e a pré-verificação mostra os picos por canal.

## 21. Regressão do soak de 30 min: o que o código mostra e a instrumentação de NÍVEL (margem sobre o limiar)

**Fato novo (usuário):** no #0079 o cabo Main 1 → entrada 1 estava ligado, o **ganho da entrada estava totalmente no mínimo** (igual ao dos testes que funcionaram), mesma porta USB e nada mexido entre o #0074 e o #0079. A hipótese do cabo está descartada e o ganho no mínimo
pode deixar o clique de retorno **perto do limiar de detecção (-42,9 dBFS = 60 000 de 8 388 607)**.

**Diff do kernel entre o #0074 (`5f536ec`) e o #0079 (`8ff9440`)** (comando `git diff 5f536ec..8ff9440 -- src`): só `timer.rs` (`tick_off`/`tick_on`), `usb.rs` (as chama ao fixar/soltar o core 3) e contadores do `usb_audio.rs`/`xhci.rs` (eventos de gap, `GAP_SKIP`); **`audio_soak.rs` não mudou** nesse intervalo. Nada toca o anel de captura, o event ring ou o feedback. A medida dentro da
thread continua funcionando com o tick desligado no QEMU. **Não achei, por leitura, o que quebra o retorno do clique**, e a causa pode estar no **nível** (não no driver): o clique perdido com `escrita->saida_submetida 2 us` sai, e o retorno pode estar abaixo do limiar. Falta o dado de nível; é o que o próximo pacote mede.

### 21.1 O que passa a ser medido (no `rig soak`, `rig lead` e `audio lat`)

- **Pico do clique que voltou** (mínimo e máximo, em contagens de 24 bits e em dBFS; `dBFS = 20·log10(contagem/8 388 607)`, aproximado por log2 com erro < 0,1 dB) e o **ruído de fundo da entrada 1 sem clique** (a captura entre cliques, só 20 ms depois do clique anterior; no `audio lat`/`rig lead`, 10 ms de captura antes de cada clique).
  Para o clique **perdido**, o maior pico visto na janela de espera (`perdido_pico`): se ele estiver bem acima do ruído mas abaixo do limiar, é **sinal fraco**; se for do tamanho do ruído, é **sem sinal**.
- **Margem** = pico do clique mais fraco − limiar, em dB (e sobre o ruído). Entra na linha `RESUMO` do `rig lead` e do `audio lat` (`pico a..b dBFS (n..m) ruido X dBFS (n) margem M dB`), nas linhas por minuto do `soak.txt` (`pico_min`, `ruido`) e no `RESUMO GLOBAL` (`pico_min`, `ruido_max`, `limiar`, `margem`).
- **Pré-verificação do soak (~4 s a 7 s):** imprime o **pico por canal da entrada** e distingue: `FALHA soak_captura_parada` (nenhum pacote de captura novo: regressão do driver), `FALHA soak_deteccao` (pico ≥ 20% mas sem clique detectado), `MANUAL sinal_fraco` (o clique volta mas abaixo do limiar, mesmo adaptado: suba o ganho), `MANUAL cabo` (sem sinal: cabo). Se algum clique volta, `INFO soak_margem`; **se a margem for < 6 dB**, `MANUAL ganho` (suba o ganho da entrada 1; cada +6 dB dobra o nível).
- **Limiar adaptativo:** se na pré-verificação nenhum clique volta mas o pico visto é > 3× o ruído e < limiar (sinal fraco), o soak **baixa o limiar** para **metade do pico visto (nunca abaixo de 4× o ruído)**, repete a pré-verificação e **registra o limiar usado** (`INFO soak_nivel ... ADAPTADO`). **Diferença declarada:** a latência passa a ser o instante em que o clique cruza esse limiar, alguns µs **antes** do que cruzaria -42,9 dBFS (a subida do clique leva dezenas de µs); por isso o resultado informa o limiar. O limiar padrão continua -42,9 dBFS.
- **`rig soak ... limiar=N`** força o limiar inicial (teste); `tick=on` mantém o tick no core 3 (A/B, §20).
- **Validado só no QEMU** (aparelho falso: pico -2,9 dBFS, ruído -120 dBFS; o caminho adaptativo exercitado com `limiar=7000000`: limiar baixado para 3 000 000 e a pré-verificação passou). A função `dbfs` confere (6 000 000 → -2,9 dBFS).

### 21.2 O que a próxima rodada responde

`rig_soak_curto` e `rig_soak_tick` (2 min cada): a pré-verificação mostra o **pico do clique, o ruído e a margem** de cada um e o `soak.txt` traz os mesmos números por minuto. Casos: (1) pico bem acima do limiar nos dois e perde só um: o tick desligado é a regressão;
(2) pico perto do limiar nos dois (margem < 6 dB): o nível é o problema (suba o ganho ou use o limiar adaptativo) e nenhum kernel mudou; (3) pico baixo no soak e alto no outro: algo no soak (ordem, carga) reduz o sinal.

## 22. As medidas do soak, o veredito contra a meta e a QUANTIZAÇÃO da latência em passos de 125 µs

### 22.1 Medidas reais (só round trip; mediana em µs; fonte `out\testes\ultimo\rig_soak*`)

| Execução | Pacote | Ganho da entrada | p50 | p99 | p99,9 | máx | Perdidos / erros / underruns | gap_audio máx |
|---|---|---|---|---|---|---|---|---|
| soak curto (2 min) | #0074 | mínimo | 1562 | — | — | — | 0 / 0 / 0 | — |
| soak de 30 min, 1ª execução | #0082 | mínimo (pico do clique -39,3 dBFS, ruído -77 dBFS, margem 3,6 dB) | **1812** (constante nos 30 min) | 1887 | 1875 | 1876 | 0 / 0 / 0 (9002 cliques) | 49 µs |
| soak curto (2 min) | #0085 | subido (pico -21,4 dBFS, ruído -59,9 dBFS) | 1687 | 1762 | 1750 | 1750 | 0 / 0 / 0 | 32 µs |
| soak de 30 min, 2ª execução (`rig_soak2`) | #0085 | subido (margem 21,4 dB sobre o limiar -42,9 dBFS; 37,4 dB sobre o ruído) | **1687** global (minutos 1 e 2: **1937**) | 1987 (1762 do minuto 3 em diante) | **2000** | **2000** (clique #416, minuto 2) | 0 / 0 / 0 (9002 cliques) | 47 µs |

Topologia em todas: usb0 xhci0@0x1f00200000 = Quantum ES 2; usb1 xhci1@0x1f00300000 = teclado Pi 500. **Os níveis só mudaram o pico do clique, não a latência** (os dois soaks de 30 min com ganhos diferentes têm patamares diferentes, mas o curto de #0085 com o mesmo ganho já deu 1687, igual ao patamar final do soak2).

### 22.2 Veredito contra a meta de aceite (§16)

| Critério | Resultado | |
|---|---|---|
| Lead 125 µs (1 pacote, tardio) | 125 µs | **OK** |
| Round trip mediano < 2 ms, jitter baixo | 1,69 a 1,81 ms; jitter dentro de um minuto = **116 µs (1 microquadro)** | **OK** |
| Carga: 3 núcleos ocupados (3 `rig spin`), áudio no core 3 exclusivo | 3 spins, medida dentro da thread no core 3 | **OK** |
| Perdas zero (0 perdas, 0 erros, 0 underruns, gap_audio sem pausas > 5 ms) | 0 / 0 / 0; gap máx 49 µs | **OK** |
| 30 minutos contínuos | 30 min completos, 9002 cliques, nas 2 execuções | **OK** (x2) |
| Repetibilidade | patamares 1812 e 1687 µs: diferença de **1 microquadro (125 µs)** entre as duas execuções de 30 min (e 1562 no curto antigo: até 250 µs entre execuções) | **OK dentro de 1 microquadro** |
| P99,9 | **2000 µs no soak2** (os dois primeiros minutos no patamar 1937 + a variação de 1 microquadro): **no limite de 2,0 ms** | no limite, não abaixo |

### 22.3 O que os dados dizem sobre a quantização

1. **Dentro de um patamar a latência assume só DOIS valores vizinhos** (`min` e `max` do minuto diferem 116 a 119 µs = 1 microquadro; o P50 fica no valor de cima). Isso é a **fase da escrita do clique**: o clique é escrito num instante qualquer
   dentro de um microquadro de 125 µs e vai para o pacote do slot `done + guarda`, onde `done` tem uma defasagem de até um pacote: metade dos cliques cai num microquadro e metade no seguinte. **Isto é do nosso lado e é eliminável.**
2. **O patamar em si muda em degraus de 125 µs entre execuções** (1562, 1687, 1812, 1937 µs) **e, no soak2, mudou DENTRO da execução**: minutos 1 e 2 em 1937 (`min` 1884, depois 1634) e a partir do minuto 3 em 1687 (degrau de **250 µs = 2 microquadros**; a transição ocorreu no fim do minuto 2, como mostra o `min` já em 1634 e o `p50` ainda em 1937).
   O degrau é **descendente e único**, e no soak de 30 min #0082 não houve degrau (1812 constante). Hipótese principal (**não provada**): o patamar é a **ocupação dos buffers internos da Quantum em número inteiro de pacotes** (a fila de saída do aparelho no início do fluxo e o buffer de captura), que depende do instante
   em que o fluxo começou; o laço de **feedback assíncrono** converge devagar (o aparelho pede mais ou menos amostras por pacote para reaproximar a ocupação alvo) e a ocupação desce de um número inteiro de pacotes quando o erro acumula o suficiente. Isso explica o degrau único nos minutos iniciais, o patamar diferente a cada início e a latência
   múltipla de 125 µs. Outras hipóteses (não descartadas): alinhamento inicial entre o relógio do host (`CNTPCT`, 54 MHz) e o clock da Quantum (deriva), a posição do primeiro pacote, o início dos 3 `spin`. **A medida que falta** é o valor de feedback ao longo do tempo (o instrumento abaixo).
3. **O host não tem como "escolher" a fase mais baixa diretamente:** a ocupação do buffer do aparelho é decisão do aparelho (via feedback); forçá-la (enviar um pacote vazio ou a mais) arriscaria underrun e o feedback a desfaria.

### 22.4 O que foi implementado para separar as hipóteses (sem forçar a fase do aparelho)

- **Escrita do clique alinhada ao microquadro** (`rig soak ... alinhar=off` desliga; desde o §22.6 o alinhado é o padrão): o motor dentro da thread de áudio lê o **MFINDEX** do xHCI (registrador do índice do microquadro, +1 a cada 125 µs) e só escreve o clique logo depois de ele mudar (espera no máximo 10 ms; se o MFINDEX não andar, escreve assim
  mesmo). Isso **remove a variação de fase da escrita** (o item 1): se a hipótese estiver certa, o jitter dentro do patamar cai de ~116 µs para poucos µs e o P99,9 fica ~50 µs acima do P50 em vez de ~125. É também a medida **representativa** de um `rig` com DSP por pacote USB (a saída é escrita logo depois de o pacote de entrada chegar, ou seja, alinhada).
  **Diferença declarada:** a medida alinhada deixa de incluir a espera aleatória (0 a 125 µs) até o próximo microquadro; ela mede o caminho "alinhado".
- **Faixa do valor de feedback por minuto** (`fb=mín..máx` em amostras por microquadro, nas linhas por minuto e no `RESUMO GLOBAL`): mostra se o laço de feedback ainda se mexe nos minutos em que o patamar muda.
- **Linhas de plano para o experimento:** `rig_soak_fase_a` (6 min, alinhado) e `rig_soak_fase_n` (6 min, sem alinhar, referência): comparar (a) o jitter dentro do patamar, (b) se o patamar muda nos primeiros minutos e (c) se o `fb` varia no minuto da mudança.
- **Validado só no QEMU** (sem MFINDEX o alinhamento não se aplica e cai no modo normal; a leitura real do MFINDEX só roda no Pi).

### 22.5 Resultado real da fase USB (pacote #0102, 2026-12-02; Quantum na posição 3 = usb0 xhci0 porta 2, posição 1 vazia, teclado usb1 porta 2)

| Medida (6 min) | p50 | p99 | p99,9 | mín | máx | jitter por minuto | perdas/erros | gap máx | fb (amostras/µframe) |
|---|---|---|---|---|---|---|---|---|---|
| `rig_soak_fase_a` (ALINHADO ao microquadro) | 1635 µs | 1636 | 1640 | 1634 | 1694 (só o clique #0) | 2 a 6 µs (minuto 1: 60 µs) | 0 / 0 | 46 µs | 6,00012..6,00024 |
| `rig_soak_fase_n` (sem alinhar, referência) | 1819 µs | 1875 | 1875 | 1757 | — | 116 a 118 µs | 0 / 0 | 44 µs | 6,00012..6,00024 |

1. **O alinhamento elimina o jitter de ~116 µs** (hipótese confirmada): o jitter dentro do patamar era a fase da escrita do clique dentro do microquadro. A latência alinhada é **1635 µs**; a diferença de 184 µs para a não alinhada é a espera aleatória de 0 a 125 µs até o próximo microquadro mais ~60 µs.
2. **O feedback NÃO variou** (`fb` praticamente constante e idêntico nas duas): os degraus de 250 µs entre execuções/minutos **não** vêm da convergência do laço de feedback. Restam o instante inicial do fluxo / ocupação dos buffers da Quantum e o início dos spins.
3. **Nível:** no alinhado o pico do clique que volta varia de -35,9 a -23,5 dBFS (margem mínima 7,0 dB), contra -21,4 dBFS fixo no não alinhado: o nível depende da fase da amostragem do clique (clique curto de 48 quadros contra o filtro do conversor). A margem mínima de 7 dB basta, mas não é para reduzir o ganho da entrada.
4. **Clique #0 (1694 µs, +60 µs):** era um **defeito do motor, não da Quantum**. O motor decidia "começou um microquadro novo" comparando o MFINDEX atual com o da volta anterior; ao ligar a medida o valor guardado era velho (ou 0), então a PRIMEIRA volta sempre via "mudou" e escrevia o clique #0 SEM alinhar (fase aleatória de 0 a 125 µs; saiu +60 µs). Correção: ao desligar a medida o motor guarda um sentinela e o primeiro MFINDEX lido só é gravado, sem contar como fronteira; o clique #0 espera o próximo microquadro de verdade. Deve sumir o pico do minuto 1.

### 22.6 Decisões depois da medida

- **O modo ALINHADO é o padrão do soak** (`rig soak`, e todos os `rig_soak*`); `alinhar=off` mantém a referência não alinhada (`rig_soak_fase_n`). O `audio lat` do usuário não usa o motor do kernel e continua como antes (inclui a espera de 0 a 125 µs).
- **Repetibilidade:** o plano `rig_soak_fase_a1/a2/a3` roda o alinhado 3 vezes seguidas **no mesmo boot**: testa se o patamar (1635 µs) se repete entre rodadas com o motor rearmado e os spins reiniciados. **O fluxo isócrono da Quantum NÃO é reiniciado entre elas** (o `set_latency` não derruba o fluxo; ele roda desde o boot). Para saber se o patamar se repete entre INÍCIOS de fluxo é preciso religar o Pi e repetir (um boot por medida); reiniciar o fluxo por software (SET_INTERFACE alt 0/1 e rearmar os anéis) é invasivo e não foi feito.
- **O que fixa o patamar** (hipóteses que sobram, em ordem): ocupação inicial dos buffers da Quantum no começo do fluxo (decisão do aparelho, via feedback) > posição do primeiro pacote > início dos spins. Se a1/a2/a3 vierem iguais e a medida de outro boot vier diferente, o patamar é decidido no início do fluxo (boot), não pela carga.

## 23. Percentis incoerentes no soak (P99 > P99,9 > ... ): causa e correção

**O defeito (confirmado nos dados):** soak #0082: `p99 = 1887`, `p999 = 1875`, `max = 1876`; soak curto #0074: `p99 = 1637`, `p999 = 1630`, `max = 1630`. Em qualquer distribuição `p99 <= p99,9 <= max`; os números violavam isso.
**Causa:** P50 e P99 saíam de um **histograma de bins de 25 µs reportado pelo MEIO do bin** (`índice × 25 + 12`), enquanto P99,9 e o máximo eram **exatos** (os 32 maiores valores). O máximo 1876 cai no bin [1875, 1900), cujo meio é 1887: o P99 "passava" do máximo. (A agregação por minuto não era a causa: as linhas por minuto
já saíam do mesmo histograma da janela; o `RESUMO GLOBAL` usava o histograma de tudo.)

**Correção (`src/drivers/audio_soak.rs`, `usb_audio::hist_percentile`):**
- O histograma passa a ter **bins de 1 µs** (8192 bins, 0 a 8191 µs; acima, o último bin; memória fixa de 64 KB, sem alocação no caminho crítico). **As latências são inteiros em µs, então cada bin é uma contagem exata**: o percentil é o `ceil(n × pm / 1000)`-ésimo menor valor, **idêntico ao
  de ordenar o vetor inteiro**, sem arredondar ao meio do bin.
- **Todos os percentis saem do MESMO conjunto** (janela: `H_WIN`; total: `H_ALL`) e são limitados ao máximo exato (`min(..., max)`), então **p50 ≤ p99 ≤ p99,9 ≤ máx sempre**. O P99,9 continua exato pelos 32 maiores (equivale ao do histograma para até 32 000 cliques).
- **Rótulos:** as linhas por minuto do `soak.txt` são percentis **do minuto** (exatos); o `RESUMO GLOBAL` é o **conjunto inteiro**. O cabeçalho do `soak.txt` diz isso. Não há "pior minuto" misturado: o p99 global é calculado do total.
- **Checagem no resultado:** `FALHA soak_coerencia` se `p50 > p99` ou `p99 > p99,9` ou `p99,9 > máx` no total, ou `p50 > p99` / `p99 > máx` em qualquer minuto (a mensagem lista os minutos).
- **Teste no PC (`audiotest/tests/pct.rs`, 4 testes):** o percentil do histograma de 1 µs é **igual ao da ordenação** (n de 1 a 9002, valores parecidos com os medidos); a ordem dos percentis vale em 200 distribuições aleatórias; **reproduz o defeito antigo** (bin de 25 µs: meio 1887 > máximo 1876, e o teste o **rejeita**); e `percentiles_coherent` rejeita p99 > p99,9, p50 > p99 e p99,9 > máx.
- Os soaks já feitos **não** são reprocessados (as linhas por minuto e o máximo/mínimo/p99,9 estão corretos; só o p99 e o p50 dos arquivos antigos têm até +12 µs a mais do que o valor exato).

## 24. Dois testes pedidos pela revisão externa: áudio CONTÍNUO sem clique e SD em paralelo com o áudio

### 24.1 Modo contínuo (`rig soak ... modo=continuo`)

**Pergunta:** o alinhamento ao microquadro tira a variação do instante do CLIQUE de teste (determinismo da instrumentação), mas o pipeline contínuo tem a mesma estabilidade?
**O que o modo faz (dentro da thread de áudio, core 3, `audio_soak.rs::tick_cont`):**
- Sem clique e sem alinhamento artificial. A cada volta o motor lê os quadros de captura que chegaram e, **para cada quadro lido, escreve um quadro de saída** (como um rig com DSP por pacote: lê o que chegou, escreve o que sai).
  A saída é um **ruído binário pseudoaleatório (PRBS, xorshift32, ±4 000 000 ≈ -3,5 dBFS, o mesmo nos 2 canais)**, de sequência conhecida.
- O atraso vem da **correlação cruzada** captura × saída (255 atrasos de 1 a 255 quadros, ~1 500 somas por pacote de 125 µs, sem alocar nem travar), em **janelas de 100 ms** (4 800 quadros a 48 kHz).
  O pico é refinado por interpolação parabolica (resolução bem abaixo de 1 quadro = 20,8 µs). Se o pico não passa de 8× a média do resto, a janela conta como PERDIDA.
- Cada janela entra nas MESMAS estatísticas do clique (histograma de 1 µs, percentis exatos, `soak_coerencia`): na saída do `rig soak`, `n`/"cliques" = janelas (600 por minuto), `p50/p99/p99,9/max` = por janela e `jitter` = max - min das janelas do minuto.
- **Definição da latência (diferente da do clique):** é o atraso em quadros do sinal escrito até aparecer na captura, medido no domínio das AMOSTRAS (atraso × 20,83 µs), não o tempo até a chegada do pacote. Por isso o valor absoluto pode diferir do do clique
  por até ~1 pacote (125 µs); **compare o jitter e a repetibilidade, não o valor absoluto**. Validado no QEMU com o aparelho falso: atraso constante de 24 quadros, `jitter=0`, 0 perdidas.
- **Repetibilidade entre inícios:** as linhas `rig_soak_cont1` e `rig_soak_cont2` rodam no mesmo boot (o fluxo isócrono não é reiniciado entre elas, ver §22.6); comparar com `rig_soak_fase_a1/a2/a3`. Entre boots é preciso religar o Pi.
- **O que concluir:** se o jitter por minuto do contínuo ficar em poucos µs e o patamar igual ao do clique alinhado (± a diferença de definição), o jitter real do pipeline é de poucos µs e o alinhamento era só determinismo da instrumentação. Se o contínuo mostrar degraus de 125 µs (6 quadros)
  que o clique alinhado escondia, a instabilidade é do pipeline.

### 24.2 SD em paralelo com o áudio (`rig soak ... sd=on`)

**O que faz:** durante o soak (3 `spin` + a medida no core 3) um 4º processo, `rig sdload`, grava um arquivo de 2 MiB em `/dados` em blocos de 64 KiB, lê de volta e apaga, em laço, pelo tempo do soak. Os processos de usuário rodam nos núcleos 0 e 1 (2 e 3 são só de threads "rt"), então o SD compete com
os 3 spins por esses dois núcleos. O resultado (`INFO soak_sd_resultado`: voltas, MiB escritos/lidos, maior chamada, falhas) vem do `rig_sdload.txt`. A linha `rig_soak_sd` roda isso por 6 min com o clique alinhado; **a referência "sem SD" é `rig_soak_fase_a1/a2/a3`** (mesma medida, mesma topologia).
Comparar `gap_audio` (maior intervalo da thread de áudio e voltas acima de 5 ms), `jitter`, `perdas` e `erros/underruns`.

**Travas e recursos compartilhados entre o caminho do SD/FS e o do áudio (leitura do código, `sync.rs`, `fs/mod.rs`, `xhci.rs`, `usb_audio.rs`):**

| Recurso | Caminho do SD/FS | Caminho do áudio (core 3) | Interferência? |
|---|---|---|---|
| `SD_BUS`, `SD_HANDLE`, `FS`, `DADOS`, `WBUF`, `JOB` (fs/mod.rs) | sim | **não** | não |
| `SpinLock` desliga as IRQs só do núcleo que o segura (`sync.rs`) | o driver do SD roda com IRQs desligadas no núcleo dele (54,5 ms no CMD25) | o core 3 tem o tick desligado e a thread gira em polling; não depende de IRQ | **não afeta o core 3**; afeta só o núcleo 0/1 que fez a chamada (a thread USB `poll_thread` ali atrasa) |
| `AUDIO` (`xhci.rs`) | não | sim (`audio_service` a cada volta); `audio_detach`/`setup_audio` também o tomam, mas só em hotplug | não em regime |
| `PCM` (`usb_audio.rs`) | não | sim (`pcm_write`/`pcm_take`), tomada também por `audio_write` do usuário (curta) | só com app de áudio escrevendo; no soak quem escreve é a própria thread |
| `CONTROLLERS` (xhci/usb) | não | **não** (o áudio tem anel de eventos e interrupter próprios, `AUDIO_IR`) | não; mas a thread USB (`poll_thread`) a segura com IRQs desligadas e `wait_event` de até 1 s |
| heap do kernel | sim (Vec no FS) | **não aloca** no laço (motor e `service` sem `Vec`/`format!`/log) | não em regime |
| console/log (`log_t`, dmesg) | pode logar | não loga no laço | não |
| trava do escalonador | sim (syscalls bloqueiam/acordam) | o core 3 está fixado e sem tick: não a toma depois de `kpin_audio` | não |
| barramento/memória | PIO no SDHCI (periférico do SoC) | xHCI do RP1 por PCIe + DMA na RAM | só contenção de RAM/interconexão; **é o que a medida `sd=on` mede** |

**Conclusão por leitura:** não há trava global compartilhada em regime entre o SD/FS e a thread de áudio; a interferência possível é só de hardware (RAM/barramento) ou indireta (o núcleo 0/1 que chama o SD fica preso, e com ele a thread USB de teclado/D6).
**O que a medida `rig_soak_sd` confirma ou refuta.** Se aparecer gap ou jitter novo com SD, o suspeito é a contenção de memória/barramento, não uma trava. O DMA e o 50 MHz do cartão continuam ADIADOS e a leitura lenta da FAT de boot não foi investigada, como pedido.


## 25. Patamar entre inícios do fluxo: distribuição, o que o decide e o SETTLE

### 25.1 Dado (pacote #0105, `rig_soak_fase_a1/a2/a3`, alinhado, 6 min cada)
a1 p50 1635 us, a2 **1510 us**, a3 1635 us; dentro de cada execução o jitter é de 3 a 6 us; entre execuções o patamar muda em passos de UM microquadro (125 us); `fb` constante (6,00012..6,00024) nas três; 0 perdas.
Ou seja: há um patamar mais baixo (1,510 ms) que o fluxo às vezes pega ao começar e que seria desejável fixar.

### 25.2 O que decide o patamar (leitura do código; nada disso foi medido ainda)
O round trip alinhado é: lead da escrita (`lead_max` = 1 pacote) + o tempo do pacote até a Quantum + o atraso interno da Quantum (DAC -> ADC -> pacote de entrada) + a espera pelo pacote de captura. Só a parte INTERNA da Quantum e a fase entre os agendamentos OUT e IN do xHCI podem variar
entre inícios, em número inteiro de pacotes. Hipóteses, em ordem de plausibilidade (todas decididas no INÍCIO do fluxo, nenhuma pelo `fb`, que ficou constante):
1. **Ocupação inicial do buffer interno da Quantum** (inteiro de pacotes): o aparelho decide quantos pacotes OUT acumula antes de começar a tocar, a partir do primeiro pacote que recebe e do feedback inicial.
2. **Fase relativa OUT x IN no xHCI:** `start()` enfileira o feedback e a captura (`CAP_FILL` = 240 pacotes) e só depois a saída (`feed()` na mesma volta, `LATE_DEPTH` = 32 pacotes de silêncio): o primeiro TD OUT e o primeiro TD IN são agendados pelo xHC em microquadros que dependem do instante exato dos toques
   de campainha (doorbell). Uma diferença de 1 microquadro entre eles muda o patamar em 125 us.
3. **Pré-carga de silêncio de saída (32 pacotes, 4 ms) e o `lead`/guarda de partida:** são constantes entre inícios, então não explicam a diferença sozinhos, mas definem onde a ocupação (1) se acomoda.
4. **Ordem iniciar captura x saída:** hoje o feedback e a captura são iniciados antes da saída (mesma volta); mudar a ordem é a alavanca determinística, mas só vale tentá-la depois de medir a distribuição.

### 25.3 Instrumento novo: `rig inicios` (linhas de plano `rig_soak_inicios` e `rig_soak_inicios_cont`)
- **Reinício REAL do fluxo (novo no kernel):** `audio_soak` op 9 pede; a thread USB (`Xhci::restart_audio`) desfaz a interface (Disable Slot, como na remoção), faz o **reset real da porta raiz** da Quantum (o aparelho vê um reset de barramento e reinicia o fluxo como se tivesse sido religado) e a enumera de novo pelo mesmo caminho do boot
  (`handle_new_port` -> `attach` -> `setup_audio`). Ele leva ~1 a 3 s. Op 10 devolve `reinicios_ok/falha/ultimo_ms`. Isso também exercita o hotplug da Quantum (nunca tinha sido testado). **Risco:** se o fluxo não voltar, o áudio fica parado até religar o Pi (o roteiro avisa e para a tabela).
- **`rig_soak_inicios`:** 12 inícios de 40 s, cliques alinhados, 3 spins de carga; o 1º é o estado em que o fluxo já estava (sem reinício) e os outros 11 vêm depois de um reinício; tabela `inicio k: p50 = ... us (...)`, fração em cada patamar de 125 us (`patamar ~N us: c de T`) e o **SETTLE**.
- **(substituído pelo §25.6)** a linha `rig_soak_inicios_cont` foi removida: cada início agora mede o clique alinhado E o contínuo.
- **SETTLE (projeto, medido pelo próprio roteiro):** depois da tabela, o alvo é o MENOR p50 visto; em seguida 6 ensaios: reinicia o fluxo, espera 1,5 s, mede 5 s (cliques alinhados, aquecimento descartado) e, se o p50 > alvo + 60 us, reinicia de novo (máximo 8 tentativas); registra tentativas e tempo de cada ensaio e o resumo (`settle resumo: x/6 chegaram ao mínimo; tentativas médias ...; tempo médio ... ms`).
  Se a distribuição for ~2/3 em 1635 e 1/3 em 1510, a expectativa é ~3 tentativas e ~25 s para chegar ao mínimo: aceitável como "SETTLE de partida" opcional, não para uso normal. A alternativa determinística (item 4 acima) só se tenta depois desta medida.

### 25.4 Clique #0 do minuto 1 (1713 e 1629 us contra 1635 e 1510 no resto)
O erro de alinhamento do clique #0 (MFINDEX velho) já estava corrigido no #0105, então **não é ele**. O que sobra: a primeira medida logo depois de ligar o motor acontece com a captura recém-drenada, o cursor do modo tardio ainda no estado da pré-verificação (a pré-verificação roda cliques a cada 100 ms e é parada 500 ms antes)
e os spins recém-iniciados disputando os outros núcleos; qualquer um desses pode deslocar o primeiro clique de até 1 pacote. **Não foi isolado por medida.** Decisão: as **3 primeiras medidas depois de ligar são DESCARTADAS** das estatísticas (aquecimento, `WARMUP` = 3, op 11 muda) e mostradas à parte
(`aquecimento descartado (us, 0 = perdido): a b c` no texto dos extremos e em cada linha `inicio k`), então o max e o jitter do minuto 1 deixam de carregar o clique #0 sem esconder que ele existiu. Se nas medidas reais o aquecimento seguir 60 a 120 us acima, a causa é de partida do motor (e não do pipeline).

### 25.5 Contínuo
Cada início do contínuo também é medido (`rig_soak_inicios_cont`); registrar aqui se os patamares do contínuo coincidirem com os do clique (a definição difere em até ~125 us, ver §24.1: comparar os DEGRAUS entre inícios, não o valor absoluto).

### 25.6 Instrumentação do início do fluxo (`rig inicios`, pacote seguinte ao #0113)
Para CADA início (o primeiro é o estado atual; os demais vêm depois de um reinício real), o roteiro mede **clique alinhado e contínuo no MESMO início** (`seg` = 20 s cada) e registra, vindo do kernel (`audio_soak` op 10, gravado no `start()` do fluxo):
- (a) **MFINDEX** (microquadro, 14 bits, +1 por 125 us) no toque de campainha da CAPTURA e da REPRODUÇÃO e a diferença saída-captura (módulo 16384, em microquadros); e o MFINDEX do **primeiro evento** de cada fluxo (e a diferença entre eles).
  Como `start()` e o primeiro `feed()` rodam na mesma volta da thread de áudio, a diferença das campainhas é pequena; a dos primeiros eventos mostra o que o xHC realmente agendou.
- (b) **ocupação no instante do início:** pacotes de saída enfileirados (`pushed - done` ao tocar a campainha: 32 de silêncio no modo tardio), pacotes de captura pendentes (`CAP_FILL` = 240) e a posição do anel de eventos de áudio.
- (c) **feedback:** nominal (valor inicial), primeiro valor aceito, ~1,5 s depois e ao fim das duas medidas (em amostras por microquadro).
- (d) **patamar nos dois métodos** no mesmo início, mais `contínuo - clique`, e a tabela de **degraus inteiros de 125 us + resíduo**: cada patamar é mostrado como `mínimo do método + N degraus de 125 us (resíduo ±x us)`, com o mínimo calculado entre os inícios medidos, separado para o clique e para o contínuo.
  O deslocamento constante entre os métodos (clique 1510/1635 contra contínuo 1687/2062; ~52 us) sai na linha `deslocamento constante do método`, então a amplitude entre extremos não se confunde com o degrau real.
**Como distinguir os dois mecanismos:** (1) se o degrau (em 125 us) for o mesmo no clique e no contínuo do mesmo início, e o resíduo for pequeno e constante, é DEGRAU DISCRETO DE OCUPAÇÃO (real); se o resíduo variar entre inícios, é instrumento/sincronização. (2) A seção `saída-captura(campainha) = D microquadros -> degrau do clique N: inícios [...]`
agrupa os inícios pela diferença de MFINDEX das campainhas: se cada D der sempre o mesmo degrau, o degrau vem do INSTANTE relativo de início (determinístico, controlável pela ordem de início); se um mesmo D der degraus diferentes, a causa é interna da Quantum. (3) `ocupação` e `feedback` iguais em todos os inícios descartam essas hipóteses.
Observação do gestor registrada: no contínuo os degraus são de 375 us (3 microquadros) e no clique de 125 us.

### 25.7 Defeito do #0114: pool de DMA esgotado no 5º reinício (corrigido)
**Causa:** o pool de DMA (`src/drivers/dma.rs`, 2 MiB, alocação "bump") **nunca liberava**: cada reinício real do fluxo (reset da porta + enumeração + `setup_audio`) alocava de novo contextos de dispositivo, anéis, buffers de áudio/captura/feedback e o anel de eventos do áudio (centenas de KiB), e ao remover o dispositivo nada voltava; no 5º reinício `assert!(off + size <= POOL_SIZE)` derrubou o kernel ("pool de DMA esgotado").
**Correção:** (1) cada alocação feita durante a enumeração de um dispositivo é registrada com o **dono** `(controlador << 8 | slot)` (`dma::set_owner` logo depois do Enable Slot; `attach` salva e restaura o dono para os hubs); (2) `detach_port` devolve tudo do dono (`dma::free_owner`) depois do Disable Slot e loga
`xhciN@... slot S: N bytes de DMA devolvidos ao pool`; (3) `dma::alloc` **reaproveita** um bloco liberado do mesmo tamanho (e alinhamento compatível) antes de crescer o pool, então o re-setup do mesmo aparelho reutiliza os mesmos blocos e o uso estabiliza. Validado no QEMU: 4 conectar/remover seguidos do teclado, cada remoção devolveu 3624 bytes e nenhuma alocação nova do pool foi necessária.
**Instrumentação:** o `rig inicios` imprime a cada início `pool de DMA: usado X de Y KiB, Z KiB em reuso` (deve estabilizar), grava `resultado.txt` PARCIAL e `inicios.txt` a cada início, antes do reinício seguinte, para um defeito no meio da rodada não perder os dados. **Não validado no Pi:** o reinício real da Quantum com a devolução de DMA só roda no hardware.

### 25.8 Travamento do pacote #0118 e correcao (#0120)

Hipotese principal: depois do reinicio o `setup_audio` reaproveitava os MESMOS blocos de DMA (anel de eventos/ERST da interrupter 1); com o mesmo ERSTBA o xHC nao reinicia o anel de eventos, entao nao chegam eventos de audio e nada sai. Correcoes: (1) `dma::free_owner` agora devolve os blocos com uma geracao de atraso (PENDING -> FREE), de modo que dois `setup_audio` seguidos nunca recebem os mesmos enderecos; (2) a op 10 mostra `etapa=` (1 detach, 2 reset da porta, 3 enumeracao, 4 pronto); (3) `rig inicios` grava `etapa.txt` antes de cada reinicio, espera no maximo 12 s e, se travar, escreve "inicio N: travou em <etapa>" em inicios.txt/resultado.txt e termina limpo. Nao reproduzivel no QEMU (sem Quantum): so compilacao verificada.

### 25.9 Reinicio LEVE do fluxo (padrao do `rig inicios`) — #0123

Decisao do usuario: a Quantum fica plugada, entao reset de porta/hotplug sai da fila (continua disponivel com `reset=porta`). `restart_audio_light` (xhci.rs) reinicia na MESMA enumeracao: Stop Endpoint dos 3 endpoints de audio -> SET_INTERFACE alt 0 -> zera os 3 aneis e Set TR Dequeue Pointer (DCS=1) -> esvazia o anel de eventos 1 -> SET_CUR da taxa -> SET_INTERFACE alt N -> `started=false` (a thread de audio refaz `start()`). Nao aloca nem devolve DMA (o uso do pool deve ficar constante; registrado a cada inicio). Op 9: arg 1 = reset da porta, outro = leve. Nao testado em hardware.

### 25.10 Bisseccao do travamento no fim do inicio 1 (#0125)

#0118 (reset de porta) e #0123 (reinicio leve) congelaram no MESMO ponto: logo depois de imprimir o inicio 1, antes do 2. O #0114 passou 4 inicios sem gravar arquivos durante a tabela; a gravacao parcial de resultado.txt/inicios.txt/etapa.txt em /dados entrou junto com o #0118. Hipotese nova: a escrita em /dados no meio do teste (com audio em modo rt e 3 spins) trava o sistema. Por isso no #0125 `rig inicios` so grava arquivos no fim (padrao); `arq=on` volta a gravar a cada inicio. Cada fase imprime `[inicio k] ...` na tela (reiniciando, medindo clique, medindo continuo, gravando). Variantes: `cont=off` (sem continuo), `carga=off` (sem os 3 spins). Plano: rig_inicios_biss_a (so clique, sem carga), _b (clique+continuo, sem carga), _c (so clique, com carga), depois rig_soak_inicios.

## 26. DSP em etapas (P1: ganho x sinal puro)

`rig dsp <pasta> [etapa=pura|ganho] [secs=10] [reps=3] [nucleo=2|1] [block=64] [ganho=6]`. Opcao A aprovada: SEM cabo extra. O clique alinhado do kernel (soak, nucleo 3) mede o round trip enquanto um laco de usuario le a captura, processa blocos com a etapa (ou so copia, no sinal puro) e DESCARTA a saida (sem realimentacao). A/B no mesmo boot: puro, etapa, puro, etapa (reps vezes). Por segmento: latencia p50/p99/jitter, perdidos, erros, underruns, custo por bloco (histograma de 0,25 us: media, P99, P99,9, maximo), nucleos vistos. Resumo: acrescimo medido (etapa - puro) e calculado (coleta do bloco + custo P99/maximo), e se o custo cabe na janela do bloco. `nucleo=2` = processo rt (nucleo 2); `nucleo=1` = fora da reserva. Etapas NAM (A2 Full size=1.0 e Lite size=0.0, mesmo .nbn) e IR entram nos pacotes P2/P3. Plano: `rig_dsp_ganho`, `rig_dsp_ganho_n1`.

### 26.1 Reinicio de 217 s com carga (#0134): trava AUDIO sem fila + interrupcoes mascaradas no nucleo 0

Dado (foto do #0134, 12 inicios leves com os 3 spins): o reinicio funcionou (etapa 4) mas levou 217 s (180 s medidos pelo kernel); a barra de status e o teclado ficaram parados ate acabar; sem carga (#0127, #0129 biss_b/boot) o reinicio e rapido. Explica tambem os "congelamentos" do #0118/#0123 (nao era xHCI nem DMA).
Mecanismo (hipotese forte, a confirmar no Pi): (1) `SpinLock::lock` desliga as interrupcoes do nucleo e e um spinlock SEM FILA; (2) a thread de audio (laco ocupado no nucleo 3) pega `AUDIO` a cada volta e o reinicio, na poll_thread (que tambem acorda tudo no tick do nucleo 0: `on_tick` so acorda dormentes quando `core == 0`), precisa dessa mesma trava varias vezes (`has_audio_stream`, tirar e devolver o fluxo) com as IRQs mascaradas: pode perder a corrida por minutos; (3) com o nucleo 0 sem tick nada que dorme (barra, teclado, ate o `sleep` do rig) acorda. Correcao no #0135: `xhci::audio_hold(true)` antes do reinicio faz `audio_service` NAO pegar a trava ate o fim (`audio_hold(false)`). Instrumentado: op 10 mostra `espera_us` (tempo da poll_thread ate conseguir a trava); o rig imprime "espera da trava do audio N us". Se ainda for lento com carga, o proximo suspeito e o escalonador/IRQs do nucleo 0, e o numero `espera_us` separa as duas causas. Plano #0135: `rig_inicios_semcarga` (12 inicios leves sem spins) e depois `rig_soak_inicios` (com spins).

### 26.2 Resultado do #0136 e proximo passo (#0137): reproduzir o patamar do 1o inicio

#0136 (12 inicios leves, com e sem carga): reinicio leve 125 ms (rig) / 1 ms (kernel), espera da trava AUDIO 0-6 us (era 180-217 s): `audio_hold` resolveu, hipotese da trava confirmada. Patamar: 1o inicio 1514 us (clique) / 1708-1729 (continuo); reinicios 1638/1639 (continuo 1792), carga nao muda; settle 0/3 chegou a 1514. Diferenca continuo - clique: 153-154 us nos reinicios, 194-215 us no 1o inicio (a estimativa antiga de 52 us NAO vale; o deslocamento NAO e constante entre os instrumentos e e so reportado por inicio).
Diferencas de estado conhecidas entre o 1o inicio e o reinicio: modo (boot = normal, fila de 464 pacotes; reinicio = tardio, fila de 32), posicao do anel de eventos 1 (boot = 0; reinicio = onde parou), aneis de transferencia (zerados no reinicio com ciclo 1), fase relativa captura/saida (MFINDEX da campainha). #0137: `rig inicios ... reinicio=normal` volta ao modo normal (`audio_latency(0)` + 300 ms) antes de cada reinicio e so liga o tardio para medir; e cada inicio registra (op 10, linha "estado:") o estado dos endpoints no contexto de saida do xHC (0 desab., 1 rodando, 2 parado, 3 erro, 4 parado com TD) ANTES do reinicio, NO INICIO (antes das campainhas) e ~1,5 s e no fim, a posicao/ciclo do anel de eventos e o enqueue/ciclo dos 3 aneis. Plano: `rig_inicios_normal` e `rig_inicios_atual` no mesmo boot, sem carga.

### 26.3 Recuperacao quando o rig morre (Ctrl+C/kill)

O processo nao e dono de endpoints nem de DMA (pertencem ao fluxo do kernel); o que fica preso sao estados globais: baixa latencia/tardio/keep_tick (core 3 fixado com tick desligado), soak e modo continuo. `usb_audio::AUDIO_OWNER` guarda o grupo do processo que ligou o modo (`audio_latency` com argumento != 0 ou soak start); `task::` chama `usb_audio::owner_gone(grupo)` junto de `gfx::owner_gone` nos tres caminhos de morte e ele faz `set_latency(0)` + soak off (so atomos, com a trava do escalonador presa). A thread de audio ja destrava o core 3 e liga o tick quando `low_latency()` vira falso.

### 26.4 Primeiro inicio de 1514 us x reinicio de 1638 us: campos que diferem (dados de #0136/#0141) e experimento do anel de eventos

Comparacao dos inicios registrados (boot 12/03 09:25 = 1o inicio 1514; outros boots; reinicios leves):

- **Estado dos endpoints no inicio do fluxo** (`ep` saida,fb,cap): 1o inicio = 1,1,1 (Running, logo apos o Configure Endpoint); reinicio = 3,3,3 (Stopped: Stop Endpoint + Set TR Dequeue; a campainha os poe de volta em Running). So o #0141 registrou isso; o boot de 1514 (#0136) nao tem a linha `estado`.
- **Primeiro evento apos o inicio**: 1o inicio = ~286 microquadros depois (captura 15140, saida 15144 em 14854); reinicio = 0 a 2 microquadros depois (captura 11772 em 11770). Ou seja, no reinicio o xHC ja entrega eventos de imediato.
- **Posicao do anel de eventos 1**: 1o inicio = 0, ciclo 1; reinicio = onde parou (ex.: 651, 696 com ciclo 0).
- **Fase da campainha** (saida-captura, microquadros): 1514 teve 0; mas 1o inicio de 1638 teve 1 e reinicios com fase 0 tambem deram 1638 (inicio 2 de semcarga): a fase sozinha NAO explica.
- Iguais: fila de saida (464 no 1o inicio e no `reinicio=normal`), aneis de transferencia enq=0 ciclo=1, feedback nominal.
- **Offset do instrumento (cont-clique)** nao e constante (153/154, 173/174, 194/195, 215, 237 us; degraus de ~20,8 us = 125/6), so reportado.

Experimento 2 (`rig inicios ... reinicio=anel`, op 9 arg 2): o reinicio leve tambem zera a memoria do anel de eventos 1, poe posicao 0/ciclo 1 e reprograma ERSTSZ, ERDP e ERSTBA (o xHC reinicia o ponteiro de escrita ao gravar o ERSTBA). Plano #0142: `rig_inicios_anel` x `rig_inicios_atual`. Se o 1514 continuar sem aparecer, o proximo candidato e o estado Running x Stopped dos endpoints (reiniciar por Configure Endpoint em vez de Stop/Set TR Dequeue).

Experimento B (`reinicio=ep`, op 9 arg 3; `reinicio=anel+ep` = arg 4): depois do SET_INTERFACE do reinicio leve, toca a campainha de cada endpoint de audio com o anel vazio (Stopped -> Running, como o Configure Endpoint deixa no 1o inicio) e espera 2 ms. Pacote #0144: plano `rig_inicios_ep` x `rig_inicios_atual`; o C (`rig_inicios_anel`) continua disponivel.

Offset cont-clique em amostras de 48 kHz (20,83 us): 153/154 = 7, 173 = 8, 194/195 = 9, 215 = 10, 237 = 11 amostras; modulo 6 (amostras por microquadro) = 1..5: compativel com a fase da amostra dentro do pacote, mas NAO demonstrado (o rig ainda nao registra a fase em amostras); com a fase da campainha (saida-captura) so 153/154 aparecem sempre com 0, enquanto 173/194/215 aparecem todos com 1.

Resultado do B (#0144): `reinicio=ep` nao ajudou (9/12 em 1638/39, 3/12 em 1763/64; nenhum 1514). Pacote #0147: plano `rig_inicios_anel` (C), `rig_inicios_atual`, `rig_pb`; cada inicio passa a registrar a fase da amostra (latencia do clique e do continuo em amostras de 48 kHz, modulo 6, microsegundos dentro do microquadro e diferenca cont-clique em amostras), so aritmetica sobre as medidas existentes.

### 26.5 Resultados: B e C negativos (#0144, #0147); decisao de producao pendente

- **B** (`reinicio=ep`, #0144): 9/12 em 1638/39, 3/12 em 1763/64 (inicios 7 a 9 seguidos), nenhum 1514. Reinicio de 3 ms no kernel.
- **C** (`reinicio=anel`, #0147): 7/12 em 1639, 4/12 em 1764, 1/12 em 1888; o 1o inicio do boot foi 1888. Atual no mesmo boot: 9/12 em 1638/39 e 3/12 em 1763/64. Nenhum 1514.
- 1os inicios por boot ate agora: 1513, 1514, 1639, 1763, 1639, 1888. A taxa de reinicios em +1 degrau varia por boot (0 a 9% no #0136, 9% no #0141, 25% a 33% no #0147): nao e constante, o que reforca estado persistente fora das camadas B e C.
- Fase da amostra: o clique e sempre multiplo exato de microquadro (79 amostras no patamar 1639, 85 no 1764: +6 por degrau); cont-clique = 7 amostras (153 us) na maioria e 9 (194 us) as vezes; sem padrao com a fase da campainha.
- Camadas D (xHCI completo), E (nova enumeracao) e F (Quantum religada) exigem reset pesado ou acao fisica e ficam paradas ate o usuario decidir.
- Sugestao para o settle: aceitar 1639 como alvo (nao exigir 1514); reiniciar ate medir <= 1639 e, se apos N (por exemplo 4) tentativas ainda der 1764 ou mais, parar, manter o fluxo atual e sinalizar "patamar +1 degrau" em vez de insistir (cada tentativa custa 7 a 14 s).

### 26.6 Fechamento do round trip e settle de uso

**Decisao do usuario (2026-12-03): 1,64 ms e o patamar de producao do round trip** (48 kHz so). Resumo do que foi medido:

- 1o inicio por boot: 1513 a 1888 us (1513, 1514, 1639, 1763, 1639, 1888); reinicios leves: 1638/39 em ~89% (ate 93% nas rodadas boas), 1763/64 nos demais (taxa varia por boot de 0 a 33%); jitter de 3 a 6 us por minuto; reinicio de 125 ms sob carga (kernel 1 ms, depois do `audio_hold`, §26.1).
- Experimentos que NAO recuperam o 1514: reinicio normal (fila 464), B (endpoints Running por campainha vazia), C (anel de eventos 1 do zero). Estado persistente fora dessas camadas; D (xHCI completo), E (nova enumeracao) e F (Quantum religada) ficam na fila, nao montados sem ok do usuario.
- **Settle de uso** (`assentar_fluxo` em `rig.rs`, docs/RIG.md §11): alvo p50 <= 1700 us; ate 4 reinicios leves; se ainda acima, mantem o fluxo e avisa "patamar +1 degrau" (cada tentativa custa 7 a 14 s no teste completo; no uso, ~6,5 s de medida + 125 ms de reinicio). Testado em QEMU (fake de 423 us: 0 reinicios; o ramo de reinicio so em hardware). Pacote #0149: `rig_assentar` duas vezes no mesmo boot + `rig_pb`.
