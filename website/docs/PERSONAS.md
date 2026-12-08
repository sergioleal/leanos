# Personas do site leanos.dev

Status: **v2 em dev** (https://dev.leanos-2ce.pages.dev), não publicado em produção. Ambientes e comandos: `website/docs/SITE.md`
(regra: sempre em dev; produção só com ok explícito). Regra de conteúdo: só afirmar o **medido**; vídeo e robótica não têm
medição; o LeanOS não distribui modelos NAM nem IRs (`docs/RIG.md` §9).

Os nomes abaixo são **internos**: o site não rotula pessoas. O herói é a grade de portas, cada uma com uma frase-gancho e um
botão de verbo.

## Ordem final das portas
1. **Músico** (painel grande, primeiro) → `/musico/` · "Monte seu rig"
2. **Plugins e música** → `/plugins/` · "Escreva um plugin"
3. **Maker** → `/maker/` · "Monte um aparelho"
4. **Integrador** → `/integrador/` · "Veja o que foi medido" (robótica sem número)
5. **Estudante** → `/estudante/` · "Leia o kernel"
6. **Privacidade** → `/privacidade/` · "Veja o que fica onde" (gancho: "Seus dados ficam no seu cartão")
7. **Dev Rust** (por último) → `/rust/` · "Leia os drivers"

`/trilhas/` é o índice. Apoio: `/latencia/` (tabelas completas), `/zero/`, `/aberto/`, `/docs/`. Cada trilha: promessa em
uma linha, prova só medida, passos em verbos (ver, entender, fazer, aprofundar), o que ainda falta, ação final e "veja também".

## O que existe e foi medido (a base de todas as provas)

| Fato | Valor | Fonte |
|---|---|---|
| Ida e volta de áudio (loopback, cabo Main 1 → entrada 1) com a PreSonus Quantum ES 2, USB, num Pi 500 | entre 1,5 e 2 ms; patamares entre partidas 1,51 / 1,64 / 1,76 ms | `AUDIO.md` §19, §22, §25 |
| Teste de resistência | 2 execuções de 30 min, 0 perdas, 0 erros, 0 underruns; P99,9 em 2000 µs ("no limite, não abaixo") | `AUDIO.md` §22.2 |
| Custo do NAM por bloco de 64 amostras | NAM Full ≈ 68 µs, NAM Lite ≈ 24 µs; orçamento de 125 µs por pacote USB | `RIG.md` §4 (item 5), `AUDIO.md` §9 |
| IR no mesmo bloco | caixa de 4 mil taps ≈ 10 µs; sala de 2 s ≈ 9 µs | `RIG.md` §4 (item 5) |
| NAM e IR como plugins LOPS | saída igual bit a bit em 600 blocos; sobrecusto ≈ +0,9% | `PLUGINS.md` P3 |
| Fases 1 a 8 do kernel | rodam no Pi 500 real | `PLAN.md` |

**Não medido (não pode virar promessa):** latência de ponta a ponta com NAM e IR na cadeia; latência analógica externa;
outras interfaces; vídeo e robótica.

## Persona de privacidade (texto fixo, PT e EN)
- O Pi 500 tem driver de rede validado (`src/net/rp1_gem.rs`, pacote #0042, plano `rede` 14/14; `update selftest` contra o Worker real no #0165: `UPDATE.md`), usado pelo app `update`; sem serviços em segundo plano nem telemetria.
- Atualização pela nuvem só em staging/QEMU e não pronta no Pi; o relatório é opt-in e desligado por padrão; nada vai para a nuvem sem a pessoa ligar.
- Firmware do Pi fechado e não distribuído: não prometer "100% auditável"; o código é aberto (Apache-2.0).
- Dados (modelos, IRs, gravações) em `/dados` no cartão; a atualização (ainda não pronta) não os toca.
- PluginBoard roda no Windows: no computador ficam os projetos de edição, no cartão o que executa.
- "Reportar um problema" é planejado (opt-in, texto exato à vista); hoje o caminho é uma issue no GitHub.

## Idiomas
PT na raiz, EN em `/en/`, mesmo gerador, strings em `website/i18n/`. Seletor PT|EN com lembrança em `localStorage`; o site
só sugere o idioma. hreflang pt-BR/en/x-default e sitemap com os dois (produção).

## Como medimos que fisgou
Site estático: a medida é pelo **caminho**, sem rastrear pessoas. Ferramenta proposta: Cloudflare Web Analytics (sem cookies),
a ser **ligada pelo usuário**. Funil por persona: home → trilha → ação final (ex.: músico = visitas ao passo "Monte seu rig";
plugins = "primeiro plugin"; integrador = cliques em "Abrir uma issue"). Metas de taxa só com os primeiros números reais.
Não rastreamos indivíduos nem usamos cookies.
