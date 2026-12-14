# pedal-render: pedais para plugins LOPS de terceiros

Gera o corpo de um pedal no estilo da **vista 3** (pedaleira realista) do app `cadeia`, a partir de uma descrição
em JSON. É o mesmo processo dos pedais do próprio app: o `scripts/blender-palco.py` modela e renderiza no Blender,
o `scripts/verifica-serigrafia.py` confere que nada que o app desenha por cima (botões com o arco de posição, LED,
etiqueta "desligado", placa pisável) cobre a serigrafia, e o resultado sai no formato do app (sprites nos tamanhos
`x` e `p` e um pacote `PDL1`, o formato do `pedaleira.pak`).

Os botões, o ponteiro, o LED e os cabos **não** fazem parte do corpo: o app os desenha em tempo real, na mesma
grade de todos os pedais (até 3 botões por fileira, 2 fileiras, colunas a 70 px, fileiras em y 116 e 188).

## Do que precisa

- Python 3 com Pillow e numpy.
- O **seu** Blender portátil (testado com o 4.2 LTS). O script recebe o caminho em `--blender` e nunca baixa nada.
- Uma fonte TTF para a serigrafia (`--fonte`), por exemplo a Inter SemiBold (licença OFL).

## Uso

```
python tools/pedal-render/pedal_render.py --blender C:/blender/blender.exe --fonte C:/fontes/Inter-SemiBold.ttf \
    --desc tools/pedal-render/exemplo/pedais.json --saida C:/tmp/meus_pedais --modo previa
```

| Modo | Motor | Para quê | Tempo medido (2 pedais, PC de desenvolvimento) |
|---|---|---|---|
| `previa` | EEVEE, 16 amostras, sem sombra de contato | ajustar cor, nome e rótulos | 16 a 38 s |
| `final` | Cycles, 128 amostras, 2 px por pixel de projeto | o sprite que vai para o app | 2 min 15 s |

Passos (o script mostra `n/4`):

1. render do corpo (`render/pedal<id>_boss.png`);
2. máscara da serigrafia (`mascara/`): cada texto numa cor de ID, sem luz;
3. teste de pixels (`teste_pixels.txt` e as imagens em `teste_pixels/`) e o **contraste medido no render** de cada
   texto contra o esmalte em volta (a luz muda a cor do esmalte e da tinta; a cor nominal não basta);
4. sprites no formato do app: `pedal_<id>x.png` (1080 linhas), `pedal_<id>p.png` (miniatura) e `pedais.pak`.

O exemplo mostra por que o passo 3 existe: com o esmalte `#2F7F86` e a tinta escolhida pela cor nominal, o
NEVOA mediu 2,9:1 no render final; com `#123E42` e tinta creme, 4,3:1; com `#0A2629` e tinta creme, 5,5:1 (pior
texto 4,3:1), e passou.

Código de saída: 0 tudo certo; 1 o teste de pixels falhou (um texto encosta num botão, no LED, na placa ou em
outro texto); 2 o contraste medido ficou abaixo de 4,5:1 na mediana ou de 3:1 no pior texto (troque `cor` ou `tinta`).

## A descrição (JSON)

```json
{
  "pedais": [
    { "id": "nevoa", "nome": "NEVOA", "categoria": "MODULAÇÃO", "cor": "#0A2629", "tinta": "creme", "estilo": "arredondado",
      "botoes": ["RATE", "DEPTH", "MIX"] },
    { "id": "cronos", "nome": "CRONOS", "categoria": "TEMPO", "cor": "#3A3550", "estilo": "chanfrado",
      "botoes": ["TIME", "FDBK", "MIX", "TONE", "MOD", "LEVEL"], "display": true }
  ]
}
```

| Campo | Obrigatório | Valores |
|---|---|---|
| `id` | sim | letras, números, `-` e `_`, até 20; vira o nome dos arquivos |
| `nome` | não | até 10 letras, serigrafado na placa pisável |
| `categoria` | não | texto pequeno no topo, abaixo do LED |
| `cor` | não | esmalte `#RRGGBB` (padrão `#7C8496`) |
| `estilo` | não | `classico`, `arredondado` ou `chanfrado` |
| `botoes` | não | até 6 rótulos de até 8 letras, na ordem dos parâmetros |
| `display` | não | `true` põe uma janela de display (vidro fumê) acima dos botões |
| `tinta` | não | `creme`, `escura` ou `#RRGGBB`; sem ela, a de maior contraste com a cor nominal |
| `acabamento` | não | `esmalte` (padrão), `flocos` ou `escovado` |
| `serigrafia` | não | `false` = arte neutra: nada impresso, as faixas ficam reservadas para o app escrever |

## Limites (o que este pacote ainda não faz)

- O app `cadeia` **ainda não carrega pedais de terceiros por id**: o `pedais.pak` sai pronto e verificado, mas
  para aparecer na vista 3 precisa ser embutido no `pedaleira.pak` do app (não implementado). Até lá, um plugin
  sem pedal próprio aparece num dos **pedais genéricos** do app, com o nome e os rótulos escritos em tempo real
  (ver `docs/PEDAIS.md`).
- A prévia em EEVEE não tem sombra de contato e o cromo sai mais escuro; o contraste que vale é o do modo `final`.
- Testado só no Windows com o Blender 4.2.23 portátil.

---

## English (short)

`pedal_render.py` renders pedal bodies for third-party LOPS plugins in the style of the `cadeia` app (view 3),
from a JSON description (see the table above: `id`, `nome` = name, `categoria` = category, `cor` = enamel colour,
`estilo` = shape, `botoes` = knob labels, `display`, `tinta` = ink). It uses **your own** portable Blender (path
given with `--blender`; nothing is downloaded) and a TTF font of your choice (`--fonte`).

- `--modo previa`: fast EEVEE preview, no contact shadow. `--modo final`: Cycles, the sprite that ships.
- It runs the pixel test (no printed text may touch what the app draws on top: knobs and their position arcs,
  LED, "off" label, footswitch plate) and measures the ink contrast on the actual render.
- Output: sprites in the app format (`x` = 1080p size, `p` = thumbnail) and a `PDL1` pack (same format as
  `pedaleira.pak`). Exit code 0 = ok, 1 = pixel test failed, 2 = contrast below 4.5:1 (median) or 3:1 (worst).
- Not done yet: the app does not load third-party pedals by plugin id; until then a plugin without its own pedal
  is shown on one of the app's generic pedals, with name and labels drawn at runtime.
