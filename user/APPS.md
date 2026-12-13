# Como criar um aplicativo do LeanOS

Um aplicativo é um arquivo em `user/src/bin/<nome>.rs`; o Cargo o transforma em `/bin/<nome>`
no cartão e embutido no kernel. Tudo que é comum a todos os apps mora na biblioteca `ulib`:

| Módulo | O que centraliza |
|---|---|
| `ulib` (`lib.rs`) | syscalls, `print!`, `entry!`, args |
| `ulib::app` (`app.rs`) | trait `App` + `run`: laço, D6, tecla Menu, `q` do teclado, sleep, saída |
| `ulib::registry` (`registry.rs`) | lista dos apps do menu (`APPS`), teclas de reiniciar/desligar |
| `ulib::text` (`text.rs`) | `Text<N>`: texto de tamanho fixo (sem heap) |
| `ulib::util` (`util.rs`) | `starts_with_ci`, `fmt_u32`, `ticks`/`tick_freq` |
| `app::header`, `app::key_label` | cabeçalho padrão da tela e rótulo hexa da tecla |
| `ulib::fs` (`fs.rs`) | criar pasta, apagar, mover, copiar, espaço livre, lista com tamanhos (syscall `fs`) |
| `ulib::net` (`net.rs`) | cliente da pilha TCP/IP `/lib/net` (`Net`, `Tcp`, `Udp`; só com `//@ usa: net`) |
| `ulib::state` (`state.rs`) | estado do app: `StateWriter`/`StateReader`, versão e checksum (syscall `state`) |
| `user/ui_assets/` | todos os ícones (`calc/` para os da calculadora) |

## Esqueleto

```rust
#![no_std]
#![no_main]

use ulib::app::{self, App};
use ulib::println;

ulib::entry!(main);

const POS_FAZ: usize = 0;                       // tecla do D6 (0 = canto superior esquerdo)
const ICONS: [(usize, &[u8]); 1] = [(POS_FAZ, ulib::icon!("meu_icone"))]; // ui_assets/meu_icone.jpg

struct Meu;

impl App for Meu {
    fn icons(&self) -> &[(usize, &'static [u8])] { &ICONS }   // o Menu (tecla 15) é automático
    fn on_start(&mut self) { println!("ola"); }               // desenhe a tela inicial
    fn on_press(&mut self, pos: usize) { if pos == POS_FAZ { /* ... */ } }
    // opcionais: on_char (teclado), on_tick (trabalho periódico, devolva true se fez algo),
    // on_deck (D6 ligou/desligou), on_exit, idle_ms, menu_pos/menu_icon (só se o layout exigir),
    // text_input (true enquanto lê texto digitado: o `q` deixa de voltar ao menu),
    // wants_exit (o app pede para sair, ex.: F10)
}

fn main() { app::run(&mut Meu); }
```

O `run` cuida de: descartar toques que sobraram do menu, enviar os ícones quando o D6 liga (e
reenviar se ele for religado), voltar ao menu na tecla **Menu** (padrão: posição 14 = tecla `F`),
`q` no teclado (volta ao menu, com ou sem D6), dormir quando ocioso e apagar as teclas ao sair.

## Regras do sistema

- Navegação entre apps é pelo D6; toda tela tem uma tecla **Menu** que volta ao `home`.
  O teclado vale sempre, com ou sem D6 (`q` volta ao menu).
- **Todo app funciona com e sem o D6, e a tecla n do D6 = a tecla Fn do teclado**: F1..F12 são as teclas
  1-12 e F13..F15 (ou Shift+F1..F3, já que quase nenhum teclado tem F13-F15) são as teclas 13-15; a 15
  é o Menu (S-F3). O framework já converte F-tecla em `on_press(pos)` (`app::fkey_pos`/`fkey_name`),
  então o app só trata `on_press` e nunca fica sem as funções quando não há D6. `on_char` recebe o resto do
  teclado (letras, setas, Enter...) e serve para atalhos extras. Apps com laço próprio (home, sh, deck)
  usam `app::fkey_pos` do mesmo jeito. Qualquer função do D6 deve existir também no teclado.
- Teclas do D6 no teclado (plano B) e nas telas são sempre em **hexadecimal**, um caractere por
  tecla: posição+1 = 1-9, A-F (tecla 15 = F). Nunca exija dois dígitos.
- Não apague a tela ao sair (o screenshot depende dela). `print!("\x0c")` limpa ao entrar.
- Ícones: JPEG 100x100 já girado 180°, em `user/ui_assets/` (gerados por `scripts/make-ui-icons.py`).
  Os de layout fixo de um app ficam numa subpasta (`ui_assets/calc/k0.jpg` → `icon!("calc/k0")`).
  `deck_assets/` é gerado pelo estúdio do D6 (veja o README dela) e não deve ser movida.
- Apps com ponto flutuante/NEON precisam de feature `fp` e build à parte (ver `user/Cargo.toml`, nambench).
- Apps com laço próprio (como o `home`) podem usar só as peças: `app::Deck` e `app::show_icons`.

## Registrar no menu

> Dois caminhos: **sem** layout do estúdio D6 o menu vem de `APPS` em `user/src/registry.rs` (passos abaixo); **com**
> layout (`-Deck`, o caminho normal no Pi) o menu vem de `ulib::layout::PAGES` e o app só precisa estar numa tecla do
> estúdio (veja "Menu e apps vindos do estúdio D6" e "Pôr um app numa tecla" mais abaixo).

1. Acrescente uma linha em `APPS` em `user/src/registry.rs` (nome, caminho, posição, ícone `launch_*`).
2. `python scripts/make-ui-icons.py` gera o ícone que faltar (bloco colorido com o nome; para um
   desenho próprio, acrescente `draw_<nome>` em `DRAWERS`). `--check` só confere o registro:
   binário existe, ícone existe, posições sem repetição.
3. Teste: `scripts/qemu-apps-test.ps1` (confere o registro e percorre menu → calc → shot → midimon
   → shell com o D6 simulado). Para incluir o app novo, acrescente teclas em `DEMO_SCRIPT`
   (`src/drivers/deck_d6.rs`; o comentário lista a ordem das telas) e uma marca em `$checks`.
4. Depois, no Pi 500.

## Convenção de teclas (D6 = F-teclas)

Todo app deve funcionar com e sem o D6, e a tecla n do D6 é a tecla Fn (veja acima). Para o usuário não ter
de reaprender a cada app, siga a convenção:

| Tecla do D6 / F | Função padrão |
|---|---|
| 15 (S-F3) | **Menu** (sai do app): o framework já trata |
| 13 (S-F1) | **Voltar / cancelar** (fecha diálogo, sobe uma pasta); no teclado também Esc e Backspace |
| 1 (F1) | **Ajuda**, quando o app tem |
| Enter / "confirmar" | Enter no teclado; no D6, a tecla que o app rotula como Enter/OK |

Teclas de ação (Copia, Ver...) ficam nas posições 1-12 como o app preferir, mas a **tecla de ajuda e as de
Voltar/Menu não mudam de lugar**. Todo diálogo precisa de Voltar (cancela) e de uma tecla de confirmar.

## Estado do app (trocar de app sem perder nada)

O framework guarda e restaura o estado sozinho: ao sair (Menu) chama `save_state`, ao abrir chama
`load_state` antes de `on_start`. Implemente três métodos do trait `App`:

```rust
fn state_version(&self) -> u32 { 1 }                       // 0 = sem estado; mude se o formato mudar
fn save_state(&self, w: &mut StateWriter) { w.put_u32(self.cursor); w.put_str(self.path.as_str()); }
fn load_state(&mut self, r: &mut StateReader) { self.cursor = r.get_u32(); self.path = Text::from_str(r.get_str()); }
```

- O bloco (até 4 KiB, versionado e com CRC) fica na RAM do kernel, chaveado pelo nome do programa, e
  sobrevive às trocas de app. Estado de outra versão, truncado ou corrompido é ignorado (começa do zero).
- Ao reiniciar ou desligar, o menu chama `ulib::state::persist_all()`, que grava `/state/<nome>.bin`
  no cartão; no primeiro uso depois do boot o kernel lê de lá.
- `load_state`: leia na mesma ordem de `save_state`, valide o que ler e só aplique se `!r.failed()`.
- Não guarde ponteiros nem `&'static str`; guarde índices e textos. Estado transitório (diálogos, o que
  está na tela) não entra: o app redesenha a partir do estado em `on_start`.
- Apps com laço próprio usam `ulib::state::save`/`load` direto (veja o `sh`). `ulib::state::clear()` esquece.
- Hoje guardam estado: calc (memória, Ans, fita, o que estava sendo digitado), fc (pastas, seleção, painel ativo e o visualizador aberto),
  shell (pasta e histórico) e midimon (pausado).

## Bibliotecas compartilhadas e o modo gráfico (`ulib::gfx`)

Uma **biblioteca compartilhada** é um ELF em `/lib/<nome>` (fonte em `user/lib/<nome>.rs`, linker
script `user/<nome>.ld`) que o kernel carrega UMA vez e mapeia em cada app que a pede (`lib` syscall,
`src/shlib.rs`): código e constantes são as mesmas páginas na RAM para todos; `.data`/`.bss` são
privados do processo. Ela exporta só o ponto de entrada, que devolve uma tabela de funções
`extern "C"`; o app usa um cliente fino em `ulib` que chama essa tabela.

**Só vai para o kernel e para o cartão se algum app escolhido a usar.** O app declara a dependência
numa linha de comentário no começo do arquivo:

```rust
//@ usa: gfx
```

`build.rs` (kernel) e `scripts/sd-stage.ps1` leem essa linha só dos apps que estão em teclas do estúdio D6
(`APPS.TXT`); se nenhum a declarar, `/lib/gfx` não é embutida nem gravada (e o `sd-install.ps1` remove a
que sobrou no cartão). Sem layout do estúdio (desenvolvimento/QEMU) entram todos os apps e, portanto, as bibliotecas.

**Biblioteca gráfica (`gfx`)**: um app que quer a tela inteira abre o modo gráfico:

```rust
let mut g = ulib::gfx::Gfx::open()?;          // assume a tela: o console para de desenhar
g.clear(0x101828);
g.fill_circle(200, 200, 80, 0xFFA040);        // cores 0xRRGGBB
g.text(20, 20, 3, "ola", 0xFFFFFF, ulib::gfx::TRANSPARENT);
g.present();                                  // manda só as linhas alteradas para a tela
// Drop (ou o app morrer) devolve a tela ao console
```

Primitivas: `clear`, `pixel`, `fill_rect`, `rect`, `line`, `circle`/`fill_circle`, `text` (fonte 8x8 ampliada,
acentos do português), `blit` (pixels 0xRRGGBB, bit 24 = transparente), `bmp` (BMP 24/32 bits sem compressão).
O desenho vai para um back buffer (até 1920x1080) dentro da biblioteca; `present` usa a syscall `gfx`
(41). O exemplo completo é `user/src/bin/gfxdemo.rs` (gradiente, formas, texto, relógio, bolinha quicando).

**Efeitos por software (`buffer`)**: para desenhar pixel a pixel (plasma, fractal, partículas...) sem a cópia
extra de `blit`, escreva direto no back buffer da biblioteca: `let px = g.buffer();` (`width * height` pixels
0x00RRGGBB, `width` por linha), depois `g.mark_all()` (ou `mark_rect`) e `g.present()`. O app
`user/src/bin/showcase.rs` faz isso com três demos em inteiros (os programas são softfloat): **F1 plasma**,
**F2 Mandelbrot** com zoom contínuo (resolução adaptativa, mostra 1:N) e **F3 partículas** (centenas de milhares
atraídas por 3 corpos, com rastro); F4/F5 mais/menos, F6 pausa. O topo mostra fps, o custo do render (a conta)
e do present (a escrita na tela). Teste sem D6 e com 3 capturas: `scripts/qemu-showcase-test.ps1`.

**Painel do sistema (`sysmon`)**: monitor ao vivo em modo gráfico (carga dos 4 núcleos agora e nos últimos 30 s,
temperatura, clock medido, estrangulamento, RAM e heap). Usa a syscall `stats` (42) pelo módulo `ulib::stats`
(contadores de ociosidade por núcleo + números do firmware, guardados por 0,5 s no kernel). **F1** liga um
"queimador" de carga (outra cópia do app, `/bin/sysmon burn`) até 4, **F2** para, **F3** pausa; é um bom jeito de
ver a temperatura subir e o clock cair. Teste sem D6: `scripts/qemu-sysmon-test.ps1`.

Para criar outra biblioteca: `user/lib/<nome>.rs` (`gfx_entry`-style: um `extern "C"` com
`#[link_section = ".text.<nome>_entry"]` que devolve a tabela), `user/<nome>.ld` com outra base dentro da
janela `0x4020000000..0x4030000000` e um `[[bin]]` em `user/Cargo.toml`, mais o cliente em `ulib`.

## Threads no mesmo processo (`ulib::thread`) e captura de áudio (`ulib::capture`)

- `ulib::thread::spawn(&STACK, f, arg)` cria uma thread que roda `f(arg)` **no mesmo espaço de endereçamento** (variáveis
  globais compartilhadas: use átomos), em qualquer um dos 4 núcleos. `STACK` é um `static ulib::thread::Stack<N>` (a pilha é
  do programa). Até 8 threads por processo; a thread termina quando `f` retorna; o processo acaba quando a principal sai.
  Exemplo: `user/src/bin/raytrace.rs` (linhas da imagem intercaladas entre 1..4 threads; F1–F4 escolhem quantas).
- `ulib::capture::read(&mut [i32])` lê as amostras mais recentes da entrada de áudio da Quantum ES 2 (esquerdo/direito
  intercalados, 24 bits); `None` se não há interface de captura. Exemplo: `user/src/bin/espectro.rs` (osciloscópio + espectro
  FFT 4096 pontos + afinador de guitarra; sem captura ele gera cordas de violão de demonstração).
- Testes sem D6/sem placa: `scripts/qemu-raytrace-test.ps1` e `scripts/qemu-espectro-test.ps1`.
- **Escalonador com threads (4 núcleos).** As threads de um processo compartilham o `AddressSpace` (`Arc`); `thread_spawn` é a
  syscall 44 e `thread_exit` a 46. Cada núcleo tem *afinidade suave*: prefere a thread pronta que já rodou nele (menos
  migração, cache quente) e, se não há nenhuma, pega qualquer pronta (núcleo ocioso nunca deixa thread esperando). Uma thread
  que um núcleo acabou de largar só pode ser retomada por outro depois que aquele núcleo sair da pilha de kernel dela
  (`leaving`), o que evitou corrupção de pilha em SMP. Para dividir trabalho entre threads use uma fila dinâmica (contador
  atômico de linhas/blocos, como no raytrace), não uma divisão fixa: as partes custam diferente.

## Autoteste dos apps (`<app> teste <arquivo>`) e o roteiro gfx (`<app> suite <pasta>`)

Todo app que usa `ulib::app::run` aceita `<app> teste <arquivo> [gfx]`: roda sozinho ~4 s, mede (voltas por segundo, tela, RAM),
confere que rodou (e, com `gfx`, que entrou em modo gráfico), grava `<arquivo>` no formato de `docs/TESTES.md` (`OK` / `FALHA` /
`INFO`), imprime o mesmo na tela e sai com o número de falhas. Não lê nem grava o estado do app. O app acrescenta as suas
verificações com `ulib::app::selftest_check(nome, ok, format_args!(..))` e `selftest_info` (veja o raytrace: ganho de 4 threads e
núcleos distintos). `ulib::app::selftest_active()` diz se está em autoteste.

`<app gráfico> suite <pasta>` roda o roteiro da sessão gfx (`ulib::gfxsuite`): confere `/lib/gfx` (abre, tela, buffer, velocidade
de `present`), roda cada app gráfico presente com `teste`, confere que a memória voltou e grava `<pasta>/resultado.txt`
(`RESULTADO gfx OK|FALHA|PARCIAL p/t`). É o que `sdcard/files/testes/gfx/teste.sh` chama (o primeiro app gráfico do pacote hospeda).
Para testar no QEMU: `scripts/qemu-gfx-suite-test.ps1` (a placa virt não tem cartão, então o roteiro também imprime o resultado
na UART). Apps que não estão numa tecla do D6 não entram no pacote: viram `INFO`, não `FALHA`.

## Desempenho do ray tracer (medido)

Custo por pixel com 1 thread, no QEMU com `-icount` (tempo virtual: não oscila com a carga do PC; `scripts/qemu-raytrace-bench.ps1`):

| versão | ns/pixel (virtual) | no Pi 1080p, 4 threads |
|---|---|---|
| antes (Newton 5 passos, 3 divisões por normal, funções sem inline) | 1876 | 18 fps medido (1:1) |
| depois (isqrt com estimativa por Newton, rejeição de esfera atrás do raio, `a=dot(d,d)` uma vez por raio, 1 divisão por vetor normalizado, `#[inline(always)]` nos ajudantes) | 1299 (−31%) | ~26 fps esperado (estimativa: 18 × 1876/1299; confirme no Pi) |

A qualidade não muda: o quadro de autoteste (tecla `k`, `scripts/qemu-raytrace-hash.ps1`) tem soma de pixels 0,012% menor que a original
(a normalização por inverso arredonda diferente); `isqrt`, a rejeição de esfera e o `inline` dão exatamente os mesmos pixels.
Threads fora do quadro (F1 a F3) agora dormem em vez de girar, então o painel mostra só o que o app usa de fato. Para medir o seu
app no QEMU use `-icount shift=1` (via `-ExtraArgs` do `qemu-test.ps1`): sem isso o tempo medido depende do PC. Com `-icount` os
núcleos que giram esperando entram na conta do tempo virtual: faça as threads ociosas dormirem.

## Painel do sistema no canto (`ulib::hud`)

Os exemplos gráficos (showcase, raytrace, espectro) mostram no canto um mini painel com a carga de cada núcleo, temperatura,
clock e RAM, para ver o quanto o app pede da máquina; a tecla `h` liga/desliga. Num app seu: `let mut hud = ulib::hud::Hud::new();`
e `hud.draw(&mut g)` (canto superior direito) ou `hud.draw_strip(&mut g)` (uma linha, canto inferior direito) no fim do quadro,
antes de `g.present()`. Ele amostra `ulib::stats` sozinho a cada 0,5 s.

## Versão do build na tela

O `user/build.rs` gera `LEANOS_VERSION` = `<commit curto> <hora do build>` (hora de Brasília). `ulib::hud::VERSION` a expõe e ela
aparece no painel do sistema dos apps gráficos (junto do tamanho real da tela), no cabeçalho do sysmon e no rodapé do gfxdemo.
Num app gráfico novo, mostre-a em algum canto: é o jeito de saber se o cartão tem a imagem que você montou.

## Rede TCP/IP (`//@ usa: net`)

A pilha de rede é a biblioteca compartilhada **/lib/net** (`user/lib/net.rs`, smoltcp sem heap): ARP,
IPv4, ICMP, UDP, TCP, DHCP e DNS. Mesmo mecanismo da `/lib/gfx`: o app declara no começo do arquivo

```rust
//@ usa: net            // (ou `//@ usa: gfx, net` num app gráfico com rede)
```

e só então a biblioteca entra no kernel e no cartão; sem nenhum app escolhido que a declare, ela nem é
gravada. O kernel só entrega a **placa crua** (syscall `nic`, quadros Ethernet, um processo por vez); o
estado da pilha (IP, sockets) é do processo que a abriu, e o DHCP roda de novo a cada abertura.

```rust
use ulib::net::{Dns, Net};
let mut net = Net::open()?;                       // abre a placa e inicia o DHCP
while !net.configured() { ulib::sleep(10); }      // `configured` já faz o poll
let q = net.dns_start("example.com").unwrap();    // ... net.dns_result(q): Pending / Failed / Ip(..)
let tcp = net.tcp_connect([93, 184, 216, 34], 80).unwrap();
// tcp.state().is_established(), tcp.write(b"GET / HTTP/1.0\r\n\r\n"), tcp.read(&mut buf)
```

- Tudo sem bloquear; chame `net.poll()` no `on_tick`. Limites: 4 sockets TCP (8 KiB por direção), 2 UDP,
  1 consulta DNS e 1 ping por vez. `Tcp`/`Udp` fecham sozinhos no `Drop`.
- Exemplo completo: `user/src/bin/netdemo.rs` (DHCP, DNS, ping no gateway e GET HTTP com a resposta).
- Placas: **virtio-net** (QEMU virt) pronta e testada. **Ethernet do RP1 (Pi 500): driver escrito, nunca rodou
  no aparelho** (`src/net/rp1_gem.rs`: GEM Cadence + PHY BCM54213PE, só gigabit). O boot não toca nela: só abrir
  a placa (o `netdemo`) a liga, e o `netdemo` mostra na tela o diagnóstico (`eth=...`: MID da GEM, PHY, BMSR,
  contadores). O kernel reseta o RP1 no boot, então o relógio da Ethernet pode estar desligado: se travar em
  "lendo a GEM" ou aparecer "a GEM nao responde", é isso. O app `rp1dbg` (fora do menu) lê/escreve
  registradores do RP1 para investigar. Adaptadores USB ainda não têm driver (`src/net/nic.rs`: trait `Nic`).
- Teste: `scripts/qemu-net-test.ps1` (servidor HTTP no PC, netdemo no QEMU virt, e confere que a
  biblioteca só entra quando um app selecionado a usa).

## File Commander (`fc`)

Gerenciador de arquivos no estilo Norton Commander: dois painéis, ver (texto/hex), copiar, mover,
renomear, criar pasta e apagar (pastas inteiras, recursivo). Tudo pelo D6 ou pelo teclado, com o mesmo mapa
(tecla n do D6 = Fn): as oito primeiras são as do Norton (F1 Ajuda, F2 Renomear, F3 Ver, F4 Hex, F5 Copia,
F6 Move, F7 Pasta, F8 Apaga) e as outras seis são a navegação (F9 Cima, F10 Baixo, F11 Enter, F12 Tab,
S-F1 Voltar, S-F2 Pág, S-F3 Menu). **Ir até um nome**: digite o começo dele (letras em sequência, até 1,5 s entre elas; `q` e `r` não começam busca) e a seleção vai para o primeiro nome que casa (a caixa conta); o roteiro de teste do QEMU usa isso em vez de posições. `/dados` (o ponto de montagem do exFAT) não se move, renomeia nem apaga. **Marcar vários** (só no teclado): Insert ou Espaço marca/desmarca,
`*` marca todos os arquivos; copiar, mover e apagar valem para todos os marcados, com contador e barra de progresso.
Nomes longos e com a caixa preservada (até 255 caracteres; o fc opera nomes de até 95). Serve de exemplo de app grande:
usa `text_input`/`wants_exit`, vídeo reverso (SO liga, SI desliga), a syscall `fs` e as
teclas F1-F10/Home/End/PgUp/PgDn/Del do `ulib` (`KEY_F1`...). Verifique o cartão simulado com
`python scripts/fat-check.py out/sd.img` (o `qemu-apps-test.ps1` já faz isso).

A lista de programas vem de `user/src/bin/*.rs`: um programa novo entra sozinho no `/bin` embutido
(`build.rs`), na imagem do cartão simulado e no `sd-install.ps1` (`scripts/programs.ps1`).

## Apps do repositório fora desta tabela

`audiotest` (gerador de senoide: `audiotest [s] [hz]`; não confundir com o crate de testes `audiotest/`), `cartao`
(benchmark e identificação do cartão, `docs/STORE.md`), `dtest` e `rdbench` (diagnóstico), `rig` (`docs/RIG.md`),
`cadeia` (editor gráfico da cadeia LOPS: lê e grava o `rig.txt` com o `rigpkg`, o mesmo código do `rig`; hardfloat, só entra se estiver numa tecla), `update` (`docs/UPDATE.md`), `deck` (ver abaixo) e `midimon` (monitor MIDI; driver em `src/drivers/usb_midi.rs`).
Todos têm linha em `user/app_icons.txt`.

## Fora do framework (de propósito)

- `deck`: usa as 15 teclas para o layout do estúdio; não há tecla livre para o Menu.
- `nambench`: mantém o alocador e o contador próprios (já usava `ulib::app` só na espera do Menu).
- Apps sem D6 (`ls`, `cat`, `eco`, `hello`, `crash`, `spin`, `tela2`).

## Menu e apps vindos do estúdio D6 (layout embutido)

O usuário arrasta os apps para as teclas do D6 no estúdio (perfil LeanOS, em `C:\tmp\d6`). O passo
Montar imagem exporta para `sdcard/files/DECK/` (fora do git): `LAYOUT.TXT` (páginas e teclas),
`APPS.TXT` (os programas que estão em alguma tecla) e os ícones. `scripts/sd-stage.ps1 -Build`
chama `build.ps1 -Deck sdcard/files/DECK`, que define `LEANOS_DECK_DIR` e então:

- o `build.rs` do kernel embute no `/bin` só os programas de `APPS.TXT` (mais o `home`), e o
  `sd-stage` copia só esses para `out/sdroot/bin`: **app fora de tecla não é gravado em lugar nenhum**;
- o `user/build.rs` gera `ulib::layout::PAGES` (layout + ícones dentro do `leanos.img`) e o `home`
  monta o menu daí, com várias páginas (tecla `page`), `reboot`/`off` com confirmação e `planejado`
  só avisando. Nada de `DECK` no cartão.

Sem `-Deck` (desenvolvimento e `scripts/qemu-apps-test.ps1`) vale tudo como antes: todos os apps e o
menu de `registry.rs`. `scripts/qemu-deck-test.ps1` testa o caminho com layout, usando
`scripts/testdata/deck`. App novo que deva aparecer no estúdio só precisa de um `user/src/bin/<nome>.rs`.

## Todo app tem ícone

Ao criar `user/src/bin/<nome>.rs`, acrescente já a linha `nome|emoji|rótulo|cor` em `user/app_icons.txt`. É de lá que o
estúdio D6 tira o ícone da tecla (e o menu do Pi, ao montar a imagem). O `scripts/build.ps1` recusa compilar enquanto
houver app sem linha, e o estúdio mostra o app como "sem ícone" e não o deixa numa tecla. O `home` (o menu) é do sistema.

## Pôr um app numa tecla sem abrir o estúdio (`scripts/d6-leanos-app.ps1`)

> **Testes não usam mais isto:** as páginas `Testes` do perfil LeanOS foram esvaziadas (o pacote leva só os apps das teclas do Menu). Apps de teste entram por `apps.txt` das sessões (`docs/TESTES.md` regra 6).

Só entram no pacote (no kernel e no cartão) os apps que estão numa tecla do perfil **LeanOS** do estúdio D6. Uma sessão que
precisa de um app no pacote (por exemplo, para um teste automático) não abre o estúdio: roda o script.

```powershell
.\scripts\d6-leanos-app.ps1 -App rdbench                    # primeira tecla livre das páginas 'Testes'
.\scripts\d6-leanos-app.ps1 -App rdbench -Rotulo "Leitura"   # rótulo opcional (padrão: o de user\app_icons.txt)
.\scripts\d6-leanos-app.ps1 -Todos                           # todos os apps de user\src\bin (menos o home)
.\scripts\d6-leanos-app.ps1 -App rdbench -DryRun             # só mostra o que faria
```

- **Páginas:** `Testes`, `Testes 2`, ... (13 apps por página: teclas 2 a 14; a tecla 1 é o Menu e a 15 leva à próxima página).
  A página `Menu` tem a tecla `Testes` que leva a elas. O script cria página nova quando a última enche, e já existem as
  páginas com todos os apps atuais: um app novo só precisa de `-App <nome>`.
- **Ícone:** vem de `user/app_icons.txt`. App sem linha lá dá erro (nenhum app existe sem ícone).
- **Idempotente:** app que já está numa página `Testes` não muda nada (e não faz backup). Repetir é seguro.
- **Segurança:** só mexe no perfil chamado exatamente `LeanOS`. Os outros perfis (por exemplo `Sérgio`, que controla o D6 no
  Windows) nunca são alterados: o script confere antes de gravar e falha, sem alterar nada, se o perfil `LeanOS` não existir.
  Usa o mutex `Global\LeanOSD6Layout` (uma sessão por vez) e guarda `d6-layout.bak-AAAAMMDD-HHMMSS.json` em `C:\tmp\d6` antes de
  mudar (ficam os 20 mais recentes).
- **Com o estúdio aberto** o script passa por ele (com a revisão do layout): a página do estúdio acompanha sozinha e nenhuma aba
  antiga sobrescreve a mudança. Com o estúdio fechado, edita `d6-layout.json` direto.
- **Não grava no cartão.** Depois de acrescentar o app, o próximo `sd-stage.ps1 -Build` (Montar imagem) já o inclui no pacote.

## Logs na tela levam hora

Regra do usuário (2026-12-11): **toda linha de log que vai à tela começa com `hh:mm:ss`** (uptime), o mesmo formato do `testes`.
Use `ulib::logln!(...)` no lugar de `println!` nas linhas de STATUS (progresso, `OK`/`FALHA`/`INFO`, `RESULTADO`, ab-boot, retorno).
Não levam prefixo: a saída interativa de comandos (`ls`, `cat`, o eco do que se digita), texto de uso/ajuda e blocos de texto que o
usuário vai copiar (ex.: o relatório do `update report-problema`). Passos do plano (`ulib::passo` e `tstep`) já saem `hh:mm:ss n/N descrição` (o console do kernel põe a hora, 5b687a1). Linhas do kernel (`[kernel]`, `[teclado]`, `[state]`) ainda não têm hora (mexer nelas é no kernel).
