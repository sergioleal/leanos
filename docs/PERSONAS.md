# Personas do site leanos.dev (proposta para aprovação)

Status: **proposta**. Nada disto foi publicado no site. Regra de conteúdo: só afirmar o que foi **medido**;
vídeo e robótica **não têm nenhuma medição**. Modelos NAM e IRs: o LeanOS não distribui nenhum (`docs/RIG.md` §9).

Ordem de prioridade (decidida pelo usuário), em três grupos:

1. **Músicos** (principal).
2. **Devs de plugins e "coisas de música"** (LOPS, DSP; quem faz equipamentos, instrumentos e efeitos).
3. **Outras trilhas**, nesta ordem: maker de Raspberry Pi, roboticista/integrador, estudante/educador de SO e, por último de todos, dev de sistemas embarcados em Rust.

## O que existe e foi medido (a base de todas as provas)

| Fato | Valor | Fonte |
|---|---|---|
| Ida e volta de áudio (loopback, cabo Main 1 → entrada 1) com a PreSonus Quantum ES 2, USB, num Pi 500 | entre 1,5 e 2 ms; patamares entre partidas 1,51 / 1,64 / 1,76 ms | `AUDIO.md` §19, §22, §25 |
| Teste de resistência | 2 execuções de 30 min, 0 perdas, 0 erros, 0 underruns; P99,9 em 2000 µs ("no limite, não abaixo") | `AUDIO.md` §22.2 |
| Custo do NAM por bloco de 64 amostras | NAM Full ≈ 68 µs, NAM Lite ≈ 24 µs (`nambench`, Pi 500, 2,4 GHz); outro modelo de teste ≈ 91 µs; orçamento de 125 µs por pacote USB | `RIG.md` §5, `AUDIO.md` §9 |
| IR no mesmo bloco | caixa de 4 mil taps ≈ 10 µs; sala de 2 s ≈ 9 µs | `RIG.md` §5 |
| NAM e IR como plugins LOPS | saída igual bit a bit ao código nativo em 600 blocos; sobrecusto ≈ +0,9% (1 cadeia) | `PLUGINS.md` P3 |
| Fases 1 a 8 do kernel | rodam no Pi 500 real | `PLAN.md` |

**O que NÃO está medido (não pode virar promessa):** latência de ponta a ponta **com NAM e IR na cadeia** (o DSP
entra em etapas: P1 com ganho está em andamento, `AUDIO.md` §26); latência analógica externa (adiada); outras
interfaces além da Quantum ES 2; qualquer coisa de vídeo ou robótica.

## As personas

## Grupo 1: músicos

### 1. Músico / guitarrista com NAM e IR (principal)

- **Quem é:** toca guitarra (ou baixo), usa Neural Amp Modeler e respostas de impulso, hoje no computador ou em pedaleira.
- **O que procura:** um rig que ligue e toque, sem computador no meio, com latência baixa e previsível.
- **Gancho (uma frase):** "Seu rig de guitarra numa caixa: liga e toca, sem computador no meio, com latência medida, não prometida."
- **Primeira página:** `/musico/` (nova; hoje o mais próximo é `/latencia/`). Deve abrir com o que ele precisa saber em 10 segundos: o que é, o que mede, o que ele traz (os próprios modelos e IRs).
- **Prova que temos (só medido):** 1,5 a 2 ms de ida e volta com a Quantum ES 2; 30 min sem perda, duas vezes; NAM Full ≈ 68 µs por bloco de 64 (orçamento 125 µs); IR ≈ 10 µs; o `rig` toca o pacote que o PluginBoard monta; o Pi pode iniciar direto no `rig` (`/autostart`, `RIG.md` §8).
- **O que falta:** a latência de ponta a ponta **com NAM e IR** (a medida de hoje não tem DSP); mais de uma interface de áudio; um vídeo ou áudio de exemplo (com modelo do próprio usuário); instruções passo a passo (converter `.nam` e `.wav`, montar o pacote, copiar para o cartão).

## Grupo 2: plugins e coisas de música

### 2. Dev de plugins, DSP e fabricante de equipamentos de música (padrão LOPS)

- **Quem é:** escreve plugins de áudio (Rust ou C), ou faz equipamentos, instrumentos e efeitos, e quer rodá-los em hardware dedicado.
- **O que procura:** um formato de plugin pequeno e estável, ABI documentada, orçamento de tempo explícito.
- **Gancho:** "LOPS: um formato de plugin feito para latência, com orçamento de microssegundos por bloco."
- **Primeira página:** `/plugins/` (nova, resume o LOPS) e depois `docs/LOPS.md` e `docs/PLUGINS.md`.
- **Prova:** ABI versão 1 especificada (`LOPS.md`, `lops.h`); plugins de ganho, IR e NAM existem; saída bit a bit igual ao nativo em 600 blocos; custos por bloco medidos (acima).
- **O que falta:** um "primeiro plugin em 15 minutos" (tutorial), publicar o crate/cabeçalho, medidas dos plugins de ganho no ciclo completo (P1 em andamento).

## Grupo 3: outras trilhas

### 3. Maker de Raspberry Pi (equipamento dedicado)

- **Quem é:** monta aparelhos com Pi (pedaleira, sintetizador, caixa de efeitos) e quer boot rápido e hardware simples.
- **O que procura:** imagem de cartão pronta, boot direto no aplicativo, sem manutenção de Linux.
- **Gancho:** "O Pi 500 vira um equipamento: o cartão liga direto no seu aplicativo, sem Linux no meio."
- **Primeira página:** `/zero/` e `/aberto/contribuir/`.
- **Prova:** as 8 fases rodam no Pi 500 real; cartão SD com FAT32 e `/dados` em exFAT; boot direto no `rig`; imagem montada por script.
- **O que falta:** tempo de boot medido e publicado; suporte a outros modelos de Pi (hoje o alvo é o Pi 500); guia de montagem; fotos/vídeo do aparelho.

### 4. Roboticista / integrador (tempo real)

- **Quem é:** quem controla motores e sensores e precisa de tempo previsível.
- **O que procura:** jitter baixo e conhecido, núcleo reservado, acesso direto a barramentos.
- **Gancho (cuidado):** "Núcleo reservado e jitter medido, hoje em áudio; robótica é a próxima fronteira." **Não afirmar** latência de robótica.
- **Primeira página:** `/latencia/como-funciona/`.
- **Prova:** a thread de áudio roda sozinha no core 3; sob carga de 3 núcleos o áudio não perdeu pacote (30 min); jitter dentro de um minuto de 116 µs (1 microquadro); `rig jitter` mede o piso do sistema.
- **O que falta:** **toda a medição de robótica** (GPIO, I2C, SPI, PWM não têm driver nem teste); um caso real. Até lá, a persona fica como direção, sem número.

### 5. Estudante / educador de SO

- **Quem é:** aprende ou ensina sistemas operacionais e quer um kernel pequeno, legível e que roda em hardware real.
- **O que procura:** código curto, fases em ordem, documentação em português.
- **Gancho:** "Um kernel em Rust que você consegue ler inteiro, do boot ao shell, e que roda em hardware de verdade."
- **Primeira página:** `/zero/como-funciona/` (as 8 fases).
- **Prova:** 8 fases com status por placa (QEMU e Pi 500); cache muda uma leitura de 183.834 µs para 438 µs (cerca de 420x); documentos por tema (`MEMORIA.md`, `SHELL.md`, `STORE.md`).
- **O que falta:** um roteiro de estudo (ordem de leitura do código), exercícios, e um número de linhas de código para "cabe na cabeça" (hoje é uma frase, não um dado).

### 6. Dev de sistemas embarcados em Rust (última de todas)

- **Quem é:** programa firmware ou kernels em Rust `no_std`.
- **O que procura:** exemplos reais de driver (PCIe, xHCI, SDHCI, GIC), organização do projeto, licença permissiva.
- **Gancho:** "Drivers do Pi 500 em Rust `no_std`: PCIe, RP1, xHCI, SDHCI, sem herdar nada."
- **Primeira página:** `/aberto/` e depois o repositório.
- **Prova:** código público em Apache License 2.0; o kernel configura sozinho o PCIe do BCM2712 e o RP1 e fala xHCI com teclado e interface de áudio; `NOTICE` com as licenças das dependências.
- **O que falta:** índice dos drivers com links para os arquivos; guia de contribuição formal (`CONTRIBUTING`); testes automatizados descritos no site.

## Proposta de reorganização do site (músicos primeiro)

**Hoje:** home com herói "Feito do zero. Para baixa latência.", três portas (Do zero, Baixa latência, Aberto), trilhas por perfil (áudio, vídeo, robótica, kernel, contribuir).

**Proposta, em três grupos que a home mostra nesta ordem:**

1. **Herói para o músico**, em uma frase e sem número solto: por exemplo "Seu rig de guitarra numa caixa. Liga e toca." com subtítulo "Latência medida, não prometida: de 1,5 a 2 ms de ida e volta com a PreSonus Quantum ES 2, USB, em loopback. Você traz os seus modelos NAM e IRs." (o selo *medido* e o escopo ficam junto do número).
2. **Grupo 1, músicos:** porta grande "Seu rig" (nova, `/musico/`): o que é, o que mede, o que você traz, como montar o pacote, como tocar. A prova está na porta **Baixa latência** (`/latencia/`, a de hoje), apresentada como a segunda etapa do mesmo caminho.
3. **Grupo 2, plugins e música:** porta "Plugins e equipamentos" (nova, `/plugins/`): LOPS, DSP, orçamento por bloco, como fazer um equipamento ou efeito. Leva a `docs/LOPS.md` e `docs/PLUGINS.md`.
4. **Grupo 3, "Outras trilhas"** (bloco menor, mais abaixo): Maker de Pi, Robótica e tempo real (com a ressalva de que não há medição), Estudante de SO (`/zero/`), e por último Dev embarcado em Rust (`/aberto/` e o repositório). A porta **Do zero, direto no hardware** e a porta **Aberto e gratuito** passam a viver aqui, sem perder as quatro camadas.
5. **Navegação do topo** na mesma ordem: Músicos, Plugins, Baixa latência, Outras trilhas, Docs, GitHub.
6. **A trilha "Vídeo"** sai enquanto não existir medição, ou fica como linha "ainda sem medição" dentro de Outras trilhas.
7. **Regras mantidas:** selos medido/estimado/meta, escopo da Quantum ES 2 em todo número, aviso de que o LeanOS não distribui modelos nem IRs, licença Apache-2.0 só para o código.

## Decisões que dependem do usuário

1. Confirmar a ordem dentro do grupo 3 (maker, roboticista, estudante, dev embarcado em Rust por último).
2. Aprovar o novo herói centrado no músico (o texto acima é uma sugestão).
3. Aprovar as duas páginas novas (`/musico/`, `/plugins/`), o bloco "Outras trilhas" e a saída da trilha "Vídeo".
4. Dizer se este documento fica público no repositório ou só local (hoje está só em um commit local, sem push).
