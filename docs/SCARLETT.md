# Focusrite Scarlett Solo 3ª geração no LeanOS: plano e diagnóstico

Objetivo do usuário: comparar a **Scarlett Solo Gen3** com a **PreSonus Quantum ES 2** (que já funciona: ~3,9 ms
escrita→leitura com `lat=2.5`, 0 perdas). Contexto geral em `docs/AUDIO.md` (o que é genérico e o que a Quantum
assume). **Este documento não afirma que a Scarlett funciona.** Marca o que é lembrança minha (não verificada) e o
que só os descritores reais dizem.

## 1. O que se sabe (e o quanto confio)

| Fato | Confiança |
|---|---|
| 2 entradas (mic XLR e instrumento/linha) e 2 saídas, USB-C no aparelho, alimentada pelo barramento USB (sem fonte extra) | Alta (modelo conhecido) |
| Áudio **class-compliant UAC2** no modo normal (funciona sem driver no Mac/iPad/Linux; o Windows usa o driver da Focusrite) | **Média**: é o que se espera de toda a linha Gen3; confirmar nos descritores |
| VID `0x1235` (Focusrite). PID da Solo Gen3 `0x8211` | **Média/baixa, de memória: não presumir.** O `dmesg` mostra o valor real |
| Ao ligar pela primeira vez, a Gen3 pode aparecer como **pen drive** ("Easy Start", armazenamento em massa) e **sem áudio** até o Easy Start ser desligado (no manual: segurar o botão **48V** ao ligar o cabo USB) | **Baixa/média, de memória**: conferir no manual da Focusrite |
| 48V, "Air" e o monitor direto (`Direct`) são **botões físicos** da Solo; o ganho é um knob analógico | Alta (a Solo não tem mixer interno de software como as maiores) |
| O Focusrite Control (software) fala um **protocolo proprietário** por USB para o mixer/roteamento das Scarlett maiores | Alta; na Solo, em princípio, **não é necessário**: o áudio passa sem ele |
| Formatos: 24 bits em 3 ou 4 bytes? Feedback explícito ou **implícito**? 44,1 a 192 kHz? Número de alternativas? | **Desconhecido**: só os descritores respondem (por isso o diagnóstico abaixo) |

### O que provavelmente NÃO precisamos do protocolo proprietário
Tocar e gravar. Ganho (knob), 48V, Air e Direct são botões do aparelho. Não vamos ter controle por software desses
itens, e tudo bem para o teste de latência.

## 2. Desenho: backend "UAC genérico" + quirks por VID:PID

Já feito (sem hardware):
- `usb_audio::known_device(vid, pid)`: tabela de aparelhos conhecidos (Quantum e Scarlett Solo, esta marcada como
  *suposta*). Hoje só rotula o log; é o gancho onde cada quirk entra.
- `usb_audio::diagnose(cfg)`: para cada alternativa de streaming diz **SERVE** ou **recusada: motivo**, e o veredito
  final de saída e de entrada. As linhas `audio-diag:` saem no `dmesg` e no `lsusb`.
- Teste no PC (`audiotest/`, `cargo test --release --target x86_64-pc-windows-msvc`): 24 testes no total (`desc` 6, `uac` 6, `late` 3, `pct` 4, `rates` 5) com descritores
  **sintéticos** (a Quantum como o `lsusb` dela mostrou, mais hipóteses de aparelhos que seriam recusados).

Quirks previstos (só se os descritores mostrarem a necessidade; **nenhum implementado**):

| Possível diferença | Efeito hoje | Mudança necessária |
|---|---|---|
| **Feedback implícito** na saída (a saída não tem endpoint de feedback; o ritmo vem do pacote de entrada) | `find_playback` recusa (diagnóstico: "sem endpoint de FEEDBACK explicito") | Usar o tamanho de cada pacote IN recebido para dimensionar o próximo OUT. 1 a 2 sessões, **só validável com o aparelho** |
| 24 bits em **3 bytes** | recusa ("so aceito 4 B") | Conversão 3 B ↔ i32 em `queue_out`/`on_cap`. 0,5 a 1 sessão |
| Só 44,1/96 kHz ou taxa 48 kHz com SET_CUR recusado | `setup_audio` falha no SET_CUR/GET_CUR da taxa | Ler `GET_RANGE`; escolher a taxa; tornar `RATE`/`nominal` variáveis. 1 a 2 sessões |
| Mais de uma alternativa servindo | usa a primeira | Tabela por VID:PID escolhe a certa |
| Modo Easy Start (armazenamento) | não há interface de áudio: log `audio-diag: ... SEM interface de audio` | Passo manual do usuário (seção 3); não é código |
| Corrente do barramento (Solo é bus-powered) | possível `SOBRECORRENTE`/reset na porta | Usar a porta USB 3 azul; se cair, hub alimentado |

Refatoração da camada de backends (trait `AudioBackend`, `Caps`, mover `AudioStream`/`CapStream` para fora do `xhci.rs`):
**não feita agora**. Mover sem poder testar com um segundo aparelho só arrisca a Quantum, que é a referência. O
desenho está em `docs/AUDIO.md` §3; entra quando a Scarlett exigir o segundo caminho de código (feedback implícito é
o primeiro candidato).

## 3. O que o usuário faz com a Scarlett

1. Grave o pacote novo no cartão (você grava: `sd-install`).
2. **Só a Scarlett** no teste: tire a Quantum da USB (o driver ativa **um** áudio por vez).
3. Ligue a Scarlett **direto numa porta USB do Pi 500** (de preferência a azul USB 3), com o cabo USB-C que veio nela.
   Sem hub no primeiro teste. O LED deve acender; ela se alimenta pela USB.
4. Se ela aparecer só como **pen drive** (Easy Start) e sem áudio, desligue o Easy Start (pelo manual da Focusrite; de
   memória: segurar **48V** ao ligar o cabo) e ligue de novo. *Isto precisa ser conferido no manual.*
5. No shell do LeanOS rode, e **fotografe/cole** os resultados:
   - `dmesg 80`: as linhas `xHCI`, `porta ...` e todas as `audio-diag:`;
   - `lsusb`: a lista de descritores de áudio (o mesmo que o dmesg, completo);
   - `audio info`.
6. Me mande essas três saídas **antes** de qualquer teste de latência: dizem se o driver atual serve ou qual
   quirk entra (a primeira coisa a procurar é a linha `audio-diag: ... SAIDA usara ...` ou `NENHUMA alternativa de SAIDA`).
7. Se a saída/entrada **serviu** (linha `audio: saida ativa ...`): cabo **Line Out/saída 1 → entrada de linha** (a
   Solo tem as saídas L/R em RCA e as entradas na frente: confira qual jack é linha e use cabo/adaptador; ganho no
   mínimo, **48V e Air desligados**), e rode `audio lat 2.5 a`, `audio lat 3 a`, `audio lat 4 a` (modo antigo, para comparar com a coluna da Quantum abaixo; sem o sufixo `a`, ou com `t`, liga o modo tardio), 3 vezes cada
   (`source /lat.sh` repete a Quantum; o mesmo roteiro serve).

## 4. O que vamos medir e comparar com a Quantum

| Métrica | Quantum (hoje) | Scarlett |
|---|---|---|
| Menor adiantamento (`audio lat X a`, modo antigo) que devolve o clique sem perdas | 2,3 ms (2,2 falha) | a medir |
| Escrita → leitura no mínimo estável | ~3,9 ms (modo antigo); **~1,64 ms** no modo tardio de produção (`AUDIO.md` §26.6) | a medir nos dois modos |
| Jitter (máx − mín das 20 medidas) | 0,2 a 0,3 ms | a medir |
| Perdas e underruns (`audio info`) | 0 / 0 | a medir |
| Taxas e formatos oferecidos | 48 kHz, 24 em 32 | ler dos descritores |
| Canais (entrada/saída) | 6 / 4 | 2 / 2 esperado |
| Dá para ligar a guitarra direto (Hi-Z) sem DI? | sim (jack frontal) | a medir/ver o botão `Inst` |

## 5. O que ainda não dá para saber

- Se a Scarlett declara UAC2 puro, a alternativa que usaríamos, o formato (3 ou 4 bytes), o tipo de feedback e as taxas.
- O PID real (o `0x8211` é só uma expectativa).
- O piso de latência dela: depende do firmware/conversores, e só se mede.
- Se a porta USB do Pi 500 alimenta a Solo sem reset.
- Se o Easy Start precisa mesmo ser desligado e como.
