# `rig`: o player de boards do LeanOS e o pacote LeanOS do PluginBoard (contrato v0)

O `rig` é o player do PluginBoard (antigo VSTBoard, `C:\tmp\apps\vstboard`) no LeanOS. A edição é no PluginBoard
(Windows, **modo LeanOS**); ele gera um **pacote**; o `rig` toca o pacote no Pi 500. Este documento é o contrato
entre os dois lados. Veja `docs/PLUGINS.md` §7 (plano) e `docs/LOSP.md` (formato dos plugins).

Escopo da v0: **só o que existe hoje**: plugins LOSP `com.leanos.nam` e `com.leanos.ir` e os estágios
internos (ganho de entrada, gate, EQ, volume). Nenhum plugin novo é parte desta fase.

## 1. O pacote

Uma pasta (nome livre, minúsculas, sem espaços) copiada para o cartão, em `/dados/<pacote>` (partição exFAT)
ou, enquanto não houver `/dados`, em `/rig/<pacote>` (FAT):

```
<pacote>/
  rig.txt            manifesto + boards (texto, seção 2)
  models/*.nbn       modelos NAM convertidos (scripts/nam2nbn.py ou o conversor do PluginBoard)
  ir/*.nbi           IRs convertidas (48 kHz)
  plugins/*.plg      (opcional) módulos LOSP nas versões usadas; sem isto vale /plugins do sistema
```

Todos os caminhos do `rig.txt` são **relativos à pasta do pacote**, com `/` e em minúsculas. Nada fora da pasta
(`..` é recusado).

## 2. `rig.txt` (v0)

Texto UTF-8, uma instrução por linha, `#` começa comentário, espaços separam campos, texto com espaços entre
aspas duplas. Linhas em branco são ignoradas. Primeira instrução útil: `losp-rig 1`.

```
losp-rig 1
name "Show de sexta"
sample_rate 48000            # so 48000 na v0
input 1                      # canal de entrada da interface (1 a 6); padrao 1

module com.leanos.nam  plugins/nam.plg     # opcional: de onde vem cada modulo
module com.leanos.ir   plugins/ir.plg

board "Limpo Marshall"
  in_gain  -3                # dB, antes de tudo (padrao 0)
  gate     -60 6 1 50 100 -80    # abre_dB histerese_dB ataque_ms hold_ms soltura_ms piso_dB (opcional)
  plugin com.leanos.nam  model=models/mesa.nbn  size=1.0
  eq     hp   80   0    0.707    # tipo freq_Hz ganho_dB Q (varias linhas; tipos: hp lp lowshelf highshelf peak)
  eq     peak 800  3    1.0
  plugin com.leanos.ir   ir=ir/cab.nbi   mode=0  level=0
  plugin com.leanos.ir   ir=ir/sala.nbi  mode=1  level=-12
  volume -3                  # dB, depois de tudo (padrao 0)
end

board "Distorcido"
  ...
end
```

Regras:

- **Ordem do sinal**: `in_gain` → `gate` → as linhas `plugin` e `eq` **na ordem em que aparecem** → `volume`.
  Mono do começo ao fim (a saída vai para os dois lados do par principal).
- `plugin <id> [chave=valor ...]`: a chave é o nome de um **asset** do descritor (o valor é um caminho do pacote;
  o arquivo é lido e entregue a `load_asset`) ou o nome de um **parâmetro** (o valor é um número, limitado ao
  intervalo do descritor). Chave desconhecida é erro. Ex.: NAM: `model`, `size`; IR: `ir`, `mode`, `level`.
- `module <id> <caminho>`: se faltar, o `rig` procura `/plugins/<último trecho do id>.plg` (ex.: `nam.plg`).
- A **setlist** da v0 é a ordem dos `board` no arquivo; o `rig` mostra e troca de um em um.
- Limites: até 64 boards, 16 estágios por board, nomes até 31 caracteres. Excedeu: o pacote é recusado.

Erros (arquivo desconhecido, plugin ausente ou recusado, asset inválido ou de taxa diferente, board vazio...) vão
para a tela do `rig` com o número da linha; o board com erro fica **marcado e pulado**, os outros tocam.

## 3. Comportamento do `rig` (v0)

- Abre o pacote, carrega os módulos de que algum board precisa e **monta todas as cadeias antes de tocar**
  (os modelos e IRs ficam na RAM; trocar de board não lê o cartão).
- Entrada: um canal da interface USB (Quantum ES 2, 48 kHz, 24 bits); saída: par principal, mesmo sinal nos
  dois lados. Bloco de 64 amostras.
- Troca de board com **fade curto** (cerca de 20 ms) para não estalar; o board que sai continua rodando até o
  fade acabar.
- Controles: tecla seguinte/anterior (D6 e teclado: `n`/`p`, setas), **mudo** (tecla `m`), Menu volta ao menu.
  Mapa MIDI/CC fica para depois.
- Tela: nome do pacote, board atual (n de N), **uso de CPU** (média e pior caso do bloco, em % do orçamento),
  nível de entrada e de saída, contagem de falhas do áudio (fila vazia).
- Modo `sim` (`rig sim [pacote]`): sem interface de áudio, processa um sinal sintético e mostra o custo de cada
  board (serve para conferir um pacote no QEMU ou sem a Quantum).

## 4. O que o PluginBoard (modo LeanOS) precisa respeitar

Estas são as regras de **validação** do modo LeanOS, também verificadas pelo `rig` ao abrir o pacote:

1. Só plugins LOSP com id conhecido (`com.leanos.nam`, `com.leanos.ir`); nada de VST3/VST2/CLAP.
2. Só os estágios internos da seção 2 (`in_gain`, `gate`, `eq`, `volume`); nós do PluginBoard sem equivalente
   (Delay, Octave, Gm/SoundFont, Mixer com várias portas...) são **recusados** por enquanto, com mensagem clara.
3. Cadeia **linear e mono** por board (nada de ramos paralelos na v0).
4. 48 kHz; modelos `.nbn` e IRs `.nbi` já convertidos e dentro do pacote; nomes de arquivo em minúsculas.
5. **Orçamento de CPU**: soma dos custos estimados da cadeia abaixo do limite (o `rig` toca até 4 cadeias de
   NAM Full + caixa + sala a 54,6% de pior caso em um core; para um board só, o alvo é ficar abaixo de 50% do
   orçamento de 1333 µs por bloco). Custos de partida (Pi 500, 2,4 GHz, bloco de 64, medidos no `nambench`):
   NAM Full ≈ 75 µs, IR de caixa de 4 mil taps ≈ 10 µs, IR de sala de 2 s ≈ 9 µs, estágios internos ≈ 1 µs cada.
   São estimativas: ajustar com medidas.
6. Limites da seção 2 (boards, estágios, nomes).

Ao **Gerar pacote LeanOS**, o PluginBoard grava a pasta da seção 1: `rig.txt` conforme a seção 2, os arquivos
convertidos e (opcional) os `.plg`. Um **verificador** do lado do PC (o mesmo código do `rig`, compilado para o PC)
relê o pacote gerado e confere as regras acima; só então o PluginBoard avisa "pronto".

## 5. Versões e compatibilidade

`losp-rig 1` é a v0 deste documento. Instruções desconhecidas em `rig.txt` são **erro** (não ignoradas): é
melhor recusar do que tocar algo diferente do que se editou. Uma versão nova (`losp-rig 2`) pode acrescentar
instruções; o `rig` recusa versão que não conhece.

## 6. Estado da implementação (2026-11-30)

**Feito:** `rigpkg` (leitor, escritor, verificador; 10 testes) e o app `user/src/bin/rig.rs`:
- abre `/dados/rig` (se tiver `rig.txt`) ou `/rig`, ou a pasta dada: `rig [sim] [pasta] [n=<blocos>]`;
- valida com `rigpkg::check`, monta **todos** os boards antes de tocar (plugins pelo `losp::host`, EQ e gate
  de `nam::fx`); board com erro (arquivo ausente, plugin recusado, regra do modo LeanOS) é **pulado** com a
  mensagem e o número da linha, os outros tocam;
- `rig sim`: mede o custo de cada board com um sinal sintético e mostra ao lado do custo estimado do `rigpkg`
  (confere a tabela de custos);
- ao vivo: entrada da Quantum (`ulib::capture`, canal 1 = L, 2 = R), cadeia do board atual, saída (`audio_write`,
  mesmo sinal nos dois lados); troca de board com fade de 20 ms; mudo; tela com CPU (média e pior caso por
  bloco), picos e perdas; usa `rt(true)` (cores 2 e 3 do áudio);
- kernel: a captura USB agora gera evento em **todo** pacote (antes, 1 em 8) e o anel de eventos do xHCI foi
  de 128 para 1024 entradas, para o `rig` receber as amostras sem buracos (o `espectro` ganha o mesmo).

**Pacote de demonstração:** `sdcard/files/rig/rig.txt` (3 boards: NAM + caixa + sala, "seco" e Lite). O
`sd-stage.ps1` copia para `rig/models` e `rig/ir` os arquivos de `models\` que ele cita.

**Para o app entrar no cartão:** o `rig` precisa estar numa tecla do estúdio D6 (painel "Apps do LeanOS"); só
os apps de teclas são compilados e gravados.

**Limites conhecidos da v0:**
- **Latência:** a captura e a saída passam pela thread USB (volta a cada 5 a 10 ms) e a fila de saída é
  adiantada em ~58 ms: o caminho todo fica na casa de **70 ms**, bom para testar, ruim para tocar. O próximo
  passo é uma thread de áudio própria no kernel (cores reservados), com adiantamento de poucos ms.
- Entrada só dos canais 1 e 2 da interface (o kernel entrega L e R).
- Setlist = ordem dos boards; sem mapa MIDI, sem presets de parâmetros ao vivo.
- Teclas do D6: 1 anterior, 2 seguinte, 3 mudo; ainda sem ícones próprios.
