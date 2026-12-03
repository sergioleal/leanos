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
