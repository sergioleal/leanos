# Áudio USB do LeanOS: o que é genérico, o que é da Quantum, e como suportar outras interfaces

Análise do código real (2026-12-01): `src/drivers/usb_audio.rs` (descritores + filas), `src/drivers/xhci.rs`
(`setup_audio`, `AudioStream`, `CapStream`), `src/drivers/usb.rs` (`audio_thread`), `src/syscall.rs`
(`audio_write/read/info/lat`), `user/src/audio.rs` e `user/src/capture.rs`.

## Resposta curta

**Não há nenhum código específico da Quantum.** Nenhum lugar compara VID/PID (`0x194f:0x0609`) nem tem "quirk". O que
existe é um driver **USB Audio Class 2 (UAC2) genérico, mas estreito**: ele só aceita uma combinação de formato, taxa,
velocidade e tipo de endpoint, que por acaso é a da Quantum. Qualquer interface que caia nessa combinação
funciona sem mudar uma linha; as demais exigem ampliar o driver (não reescrevê-lo). O ponto fraco é de **organização**:
a parte que fala com o hardware está dentro de `xhci.rs` (1582 linhas) e só existe um dispositivo de áudio global.

## 1. O que é genérico e o que é específico

| Peça | Onde | Genérico? |
|---|---|---|
| Descobrir o áudio: varrer o descritor de configuração, achar interface de streaming UAC2, canais, tamanho da amostra, endpoints | `usb_audio::find_playback/find_capture/describe` | **Sim** (UAC2 puro) |
| Ajustar a taxa: `SET_CUR`/`GET_CUR` na fonte de clock | `xhci::setup_audio` | Sim (UAC2), mas **só 48 kHz** fixo |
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
3. **48 kHz** fixo (`rate = 48000`); não lê a lista de taxas do aparelho (`GET_RANGE`).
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
