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
mede 3,9 ms e serve de teste de regressão); (2) trocar as constantes (taxa, canais, formato) por `Caps`;
(3) só então ampliar formatos/taxas, aí que valem os esforços da tabela acima.

## 4. Riscos

- **Interfaces que exigem driver proprietário não são viáveis** aqui: ASIO/WDM de fabricante não existe, e dispositivos
  que só falam protocolo próprio (sem UAC) ficam de fora. Se o fabricante tem um "modo class compliant" (comum no
  Mac/iPad/Linux), ele é o caminho. Em alguns modelos esse modo é uma chave física ou um menu.
- **Sem o aparelho não há como testar**: cada interface nova é um ciclo de montar imagem, gravar, olhar o dmesg na tela.
  Um bom primeiro passo barato é o `lsusb`/`dmesg 60` de cada candidata antes de escrever código.
- **O piso de latência** (~3,9 ms escrita→leitura na Quantum, medido) depende do aparelho (conversores, tamanho de pacote
  do USB); outras interfaces podem ser melhores ou piores, e o `rig` precisa da medida (`audio lat`) de cada uma.
- **Alimentação e porta USB** (a Quantum só ligou na USB-C direto e com Aux): outras interfaces têm exigências próprias
  que o código não resolve.
- **Hotplug**: o áudio só é configurado quando o aparelho aparece no boot ou na ligação; trocar de interface com o
  `rig` rodando não foi testado.
