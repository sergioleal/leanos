# Site leanos.dev: fontes, ambientes e publicação

## Regra: sempre em dev
Todo trabalho do site acontece no **ambiente dev**. A produção (`leanos.dev`) só muda com **ok explícito do usuário**,
num comando separado. Nada de publicar em produção por conta própria.

## Onde está cada coisa
- `sitesrc/`: CSS e favicon (fonte do v2).
- `scripts/site-i18n/pt.mjs` e `en.mjs`: todos os textos (PT na raiz, EN em `/en/`), mesma estrutura.
- `scripts/site-build.mjs`: gerador. `SITE_ENV=dev|prod`; saída em `out/site-dev/` ou `out/site-prod/`.
- `site/`: **produção antiga congelada** (visual A, herói "Feito do zero"). Só é substituída quando o usuário aprovar o v2.

## Ambientes
| | dev | prod |
|---|---|---|
| URL | https://dev.leanos-2ce.pages.dev (preview do Pages, branch `dev`) | https://leanos.dev e www |
| indexação | `noindex` (meta + `X-Robots-Tag` + `robots.txt` Disallow) | sitemap PT+EN, hreflang |
| faixa | "ESBOÇO · NÃO PUBLICADO" / "DRAFT · NOT PUBLISHED" | nenhuma |

## Comandos (o `wrangler` só funciona numa aba do Terminal do app, já logada)
```powershell
# gerar e prévia local (porta 8782)
$env:SITE_ENV='dev'; node scripts/site-build.mjs; cd out/site-dev; python -m http.server 8782

# publicar no DEV (seguro)
npx --yes wrangler@4 pages deploy out/site-dev --project-name leanos --branch dev --commit-dirty=true

# publicar em PRODUCAO (só com ok explícito do usuário)
$env:SITE_ENV='prod'; node scripts/site-build.mjs
npx --yes wrangler@4 pages deploy out/site-prod --project-name leanos --branch main --commit-dirty=true
```

## Idiomas
PT na raiz, EN em `/en/`, mesmo gerador. Seletor PT|EN na mesma página, com a escolha em `localStorage` (try/catch).
O site só **sugere** o idioma (faixa), nunca redireciona. `<html lang>`, hreflang pt-BR/en/x-default. As páginas EN que
apontam para `docs/` avisam que a documentação está em português.

## Regras de conteúdo
Só o medido, com o escopo ao lado de cada número (PreSonus Quantum ES 2, USB, loopback) e selos medido/estimado/meta.
Nada de texto que fale do próprio site. Sem a palavra "pequeno". O LeanOS não distribui modelos NAM/IR.

## Tom sobre outros sistemas
Nunca soar como crítica ou desprezo a Linux ou BSD. Diga o fato, não o contraste: "kernel próprio, escrito do zero, não derivado de
Linux nem de BSD" (EN: "own kernel, written from scratch, not derived from Linux or BSD"); quando faltar espaço, "kernel próprio em
Rust". Onde a ideia é "nada entre você e o hardware", "direto no hardware", sem comparar. Evitar "sem Linux", "sem Linux no meio".

## Minitítulos (eyebrows)
Cada porta, cada herói de trilha e cada cartão da seção "O que há dentro" leva um minitítulo curto com o nome do **assunto** (Guitarra,
Plugins, Aparelhos, Tempo real, Kernel, Privacidade, Rust; EN: Guitar, Plugins, Devices, Real time, Kernel, Privacy, Rust). Nunca
rótulos de público ("para músicos", "grupo", "perfil").

## Selo "medido" e número só se medido
Não há selo verde "medido" em nenhuma página: todo número exibido é, por padrão, medição de verdade, com o escopo em texto curto onde
muda o significado (ex.: "1,5 a 2 ms, ida e volta, Quantum ES 2, USB, loopback"). **Nunca** mostrar como número algo não medido; metas e
estimativas ficam fora da home e das portas e, em `/latencia/`, levam o rótulo em texto ("meta", "estimado"), nunca um selo verde.
A fonte dos números fica nos docs (`docs/AUDIO.md`).

## Sem "fases" de construção
As páginas de apresentação falam de **capacidades** (o que roda hoje: boot, 4 núcleos, cartão SD, USB, áudio e shell), não de fases,
etapas de construção nem "Release 1". As fases ficam só nos docs técnicos (`PLAN.md`).

## Estudo de caso
`/estudo-de-caso/quantum/` (EN `/en/case-study/quantum/`): narrativa de engenharia com a PreSonus Quantum ES 2, gráficos de barras e
contexto de terceiros. Textos em `scripts/site-i18n/caso-pt.mjs` e `caso-en.mjs`. Só números verificados na fonte: RMmedia
(rmmedia.ru/threads/72423, página 22) e PiPedal (github.com/rerdavies/pipedal/discussions/329) foram conferidos; o macOS (Gearspace) não foi confirmado na fonte (403); DAWbench **conferido** (PDF https://dawbench.com/images/DAWbench%20LLP%20Database-January-2025.pdf, p. 15: 32=4,444; 64=5,147; 128=7,574; 256=12,494; 512=22,313, RTL calculado pelo utilitário; o PDF não informa taxa nem tem 16/48). macOS/Gearspace: só 32=6,583 e 64=7,917 (demais omitidos até haver fonte acessível). Sem medição própria no Windows. O comparativo tem 5 camadas (tabela por buffer, gráfico de linhas, conta 2N/48, o que mudaria, xrun).
Fica sem ranking de sistemas nem manchete percentual.
O caso é texto corrido em seções expansíveis (`<details>`, sem JS): só "Visão geral" e "Resultado por taxa" abrem por padrão; o resto (problema, setup, método, caminho, significado, limites/próximos passos, contexto de terceiros, como reproduzir) começa recolhido. Hipótese só rotulada e documentada; nada de "parte fixa" (o build falha). Os números da decomposição (guarda 0) vêm do bloco `decomposicao` do JSON (tokens `@DEC_*@`).

## Numeros da Quantum: vem do JSON, nunca escritos a mao
O numero de destaque da Quantum (home, portas, trilhas, /latencia/, titulo e descricao do caso, graficos) e o **menor `direto.p50` valido**
de `docs/resultados_quantum.json` (gerado pelo Player a cada analise de pacote; schema 1: `medidas[]` com taxa_hz, n, guarda_us, cliques,
direto/cadeia/acrescimo {p50,p99}, erros/underruns/perdas, estavel, status confirmado|indicio|invalido, pacote, commit, xhci, porta).
`scripts/site-quantum.mjs` le o JSON, valida o schema e calcula o melhor valor, o melhor a 48 kHz e a tabela por taxa (guarda 125 e 0);
os textos usam tokens `@BEST_MS@`, `@BEST_RATE@`, `@BEST_GUARD@`, `@BEST_IND@`, `@BEST_NOTE@`, `@RATES125@`, `@G0_LIST@`... (nunca o numero).
A ressalva "indicio, N cliques por passo, rodada longa por fazer" aparece sozinha enquanto o item de destaque for `indicio` e some quando for `confirmado`.
`site-build.mjs` **falha o build** se: o JSON nao bate com o schema; algum numero de destaque do HTML diverge do JSON; sobra um numero antigo de
destaque (1,5 a 2 ms, 1,514...); sobra token sem resolver; ou o destaque nao e o menor valido.
Gatilho: quando `docs/resultados_quantum.json` mudar num commit, rebuilda e publica em prod (`SITE_ENV=prod node scripts/site-build.mjs` + deploy `--branch main`) e avisa a gestora.
