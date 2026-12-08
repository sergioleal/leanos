# Fontes e rastreabilidade

## Base editorial

- [PLANO_INSCENITY_ACADEMY_v0.2.md](PLANO_INSCENITY_ACADEMY_v0.2.md) — plano editorial e de implantação, versão 0.2; documento de origem desta organização. Não constitui fonte técnica para afirmações sobre áudio.

A bibliografia técnica do piloto está em [BTS-A01 — Referências](behind-the-sound/season-00/BTS-A01/article.md#referências): captadores, amplificação, microfones, efeitos, caixas, DI e sonorização. As citações contextuais e os limites de uso permanecem no artigo, sem duplicação neste índice.

## Como registrar fontes

Usar preferencialmente especificações, normas, documentação técnica primária e literatura reconhecida. Fontes de fabricantes podem fundamentar comportamento de equipamentos específicos; não generalizar esse comportamento sem evidência. Distinguir explicação didática de evidência experimental.

Cada referência deve permitir localizar a afirmação: autor ou organização, título, edição/versão ou data quando disponível, URL ou identificação bibliográfica e capítulo, seção ou página relevante. Para conteúdo online, registrar a data de consulta. Não inventar campos ausentes; explicitar limitações relevantes.

No artigo, vincular a afirmação à referência por um identificador local, por exemplo `[R1](#r1)`. Uma entrada pode seguir esta forma:

```markdown
### R1

Autor/organização. *Título*. Edição/versão/data, se disponível.
[Documento](URL). Seção/página pertinente. Consulta: AAAA-MM-DD.
Fundamenta: conceito ou afirmação específica utilizada no artigo.
```

## Distribuição sem duplicação

Durante o piloto, manter as referências no próprio `article.md`. Criar `references.md` junto ao artigo apenas se houver necessidade real, substituindo a lista interna por um link. Este índice receberá links para fontes compartilhadas quando mais de um artigo efetivamente as reutilizar; a citação contextual deve continuar rastreável a partir de cada artigo.

Para medições externas, registrar também origem dos dados, método, condições, tamanho da amostra e limitações quando disponíveis. Para cálculos ilustrativos, registrar fórmula, unidades e hipóteses. Referências ainda não verificadas impedem tratar a afirmação dependente como validada.
