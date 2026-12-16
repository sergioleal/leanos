# Relatório #0300 (bloqueio14, A/B H0 polling × HW0 SEV+WFE, guarda 0, 3→2→3)

Fonte: `out\testes\20261216-105606\bloq_gh11` (OK 41/41, sem PARADA), analisado por `scripts/analisa-bloqueio14.py` @`6077f0f`; N = 20 rodadas × 20 s por braço, ordem alternada, 1 boot, 48 kHz, bloco 6, cadeia vazia, G1 ligado, G2/ctrl/instr zerados.
**Dado** = número medido. **H** = hipótese (sustenta / refutaria / teste que decide). Nada foi implementado nem montado; aguardando aprovação do plano.

## Conclusão primeiro

1. **O WFE como implementado não reduz o RTL nem o jitter**: HW0−H0 = −10,5 µs nas medianas dos p50 (IC95% [−53; +63,5], Mann-Whitney p=0,856, N 20×20). O efeito, se existir, está dentro de ±~60 µs, **menos de meio microquadro (125 µs)**.
2. **O WFE não dorme** (dado): 598,3 WFE por chamada (dp 0,3), 100 % dos intervalos entre acordadas < 1 µs; despertar médio **pior** que o polling (808 × 505 ns).
3. A **maior fonte de variação do RTL é entre rodadas** (início do fluxo), não o mecanismo de espera: p50 por rodada vai de 1 461 a 1 960 µs (~4 microquadros) nos dois braços.
4. A guarda 0 funcionou: **nível 124–125 µs em 40/40 rodadas**, integridade 20/20 e 20/20.

## 3. Comparação estatística H0 × HW0 (N=20 × 20, medianas por rodada)

| Métrica | H0 | HW0 | HW0−H0 | IC95% | p (MW) | Leitura de escala (1 degrau = 125 µs) |
|---|---|---|---|---|---|---|
| RTL direto p50, mediana entre rodadas (µs) | 1 710 | 1 699,5 | −10,5 | [−53; +63,5] | 0,856 | 0,08 degrau; indistinguível |
| RTL p99 (µs) | 1 825,5 | 1 814,5 | −11 | [−83,5; +72,5] | 0,815 | idem |
| RTL mínimo (µs) | 1 585 | 1 595,5 | +10,5 | [−73,5; +83] | 0,817 | idem |
| faixa dos p50 entre rodadas (µs) | 1 481–1 960 | 1 461–1 918 | — | — | — | amplitude ~480 µs ≈ 3,8 degraus |
| desvio dos p50 entre rodadas (µs) | 116,7 | 103,6 | — | — | — | |
| jitter pior dentro do patamar, mediana (µs) | 229,5 | 228,5 | −1 | [−20; +20] | 0,714 | igual; pior caso H0 313 × HW0 233 (1 rodada) |
| nível anel+pcm (µs) | 125 | 124 | −1 | — | — | 1 µs = arredondamento da média |
| maior gap da thread de áudio (µs, mediana) | 46 | 46 | 0 | [−4; +4] | 0,987 | |
| despertar médio (ns) | 505 | 808 | +303 | — | — | polling melhor (N 20×20, faixas não se sobrepõem: 482–510 × 788–837) |
| despertar máximo (µs, mediana) | 14,6 | 19,1 | +4,5 | — | — | cauda do HW maior |
| despertar < 1 µs | 99,62 % | 91,29 % | — | — | — | |

Poder do teste (hipótese de cálculo): com desvio ~110 µs e N=20 por braço, só se distingue diferença ≳ 60 µs; **não** se exclui um efeito de 20–50 µs, apenas se exclui ≥ ~65 µs.

## 4. Diagnóstico preliminar do WFE com este dado

| Dado | Valor |
|---|---|
| chamadas / com dado / por prazo (soma de 20 rodadas) | 9 599 502 / 3 199 850 / 6 399 652 |
| WFE executados | 5,743 × 10⁹ (598,3 por chamada) |
| intervalos entre acordadas < 1 µs | 5 743 197 183 de 5 743 197 186 |
| tempo por volta do laço | 50 µs ÷ 598 ≈ 84 ns |
| SEV emitidos (esperado, 1 por pacote) | ≈ 3,2 × 10⁶ (160 000/rodada) |

Cada WFE retorna na hora (84 ns é o custo do corpo do laço) e 2/3 das chamadas só terminam pelo prazo de 50 µs: o rig **gira** em WFE degenerado. Isso é consistente com H-WFE-07 (o `fetch_add` LL/SC de `ESP_W` no laço gera o próprio evento) mas **não a demonstra** (ver §5 e docs/INVESTIGACAO_WFE_CODIGO.md). O pior despertar do HW0 (808 × 505 ns) é compatível com o custo extra por chamada (syscall + laço instrumentado), hipótese H-WFE-CUSTO.

### Correção ao que eu disse com N=1 (#0299)
Com 2 rodadas o HW0 (1 605) e o H0 (1 648 µs) caíam sobre a reta histórica "RTL ≈ folga + 1,585 ms". Com N=20 a **mediana é 1,70–1,71 ms**, ~115–125 µs **acima** dessa reta: as 2 rodadas do #0299 foram sorteios baixos da distribuição de fase. A leitura do E do relatório anterior ("compatível só com a folga") fica **enfraquecida**: ver §5 (H-GUARDA0).

## Spearman 0,74 do despertar médio do H0

Valores por rodada (ns): 504, 487, 503, 482, 482, 492, 493, **505, 506, 502, 499, 507, 510, 508, 507, 505, 505, 506, 508, 508**. Não é deriva contínua: é um **degrau de ~+15 ns (3 %) depois da rodada 7**, seguido de patamar (rodadas 8–20 em 499–510). Ranks de um degrau dão rho alto. Magnitude: o contador do sistema tem passo de 18,5 ns (54 MHz), então o degrau é **~1 tick** da resolução de medida; o HW0 no mesmo intervalo é plano (rho 0,09; 788–837, sem degrau).
Hipóteses: **H-DEGRAU-1** (efeito de 1 tick por mudança de fase relativa entre o laço de polling e a publicação do lote, depois de aquecer caches/predição; sustenta: degrau único, ~1 tick; refutaria: voltar ao patamar baixo em rodadas posteriores ou aparecer também em HW0; teste: repetir a ordem invertida e/ou 3 boots). **H-DEGRAU-2** (térmica/frequência: refutaria: HW0 intercalado deveria mostrar o mesmo degrau, e não mostra). Sem relevância prática para o RTL (rho do p50 = 0,21, p ≈ n.s.).

## 5. Hipóteses: sustentadas × refutadas × inconclusivas

| Hipótese | Estado | Dado/código que sustenta ou refuta | Teste que decide |
|---|---|---|---|
| H-WFE-NAO-DORME | **sustentada** (dado) | 598 WFE/chamada, 100 % intervalos < 1 µs, 84 ns/volta | tempo dentro do WFE (instrumentação mínima §C do doc de código) |
| H-WFE-01 SEV sem lote novo | **refutada** | 1 SEV por pacote com dado (usb_audio.rs:1710, xhci.rs:795-797) = 8 000/s ≪ 14 M/s | contar SEV por rodada (≈160 000) |
| H-WFE-02 evento já armado / broadcast | inconclusiva | único `sev` do caminho é o acima; fonte "outros núcleos" não achada | contar retornos sem trabalho |
| H-WFE-03 protocolo gera retornos | parcial | ordem verifica→WFE→reverifica correta; laço tem atômico por volta | ESP_W fora do laço |
| H-WFE-04 IRQ/tick no núcleo 2 | **refutada** em ordem de grandeza | ~100/s ≪ 12 M/s (GIC não lido) | contador de IRQ por núcleo |
| H-WFE-05 não suspende | **sustentada** (dado) | idem NAO-DORME | idem |
| H-WFE-06 contador coerente | **sustentada** | 598 × 84 ns = 50 µs = prazo | — |
| **H-WFE-07 LL/SC do laço gera o evento** | **inconclusiva (principal)** | `.cargo/config.toml:11` sem `+lse`; `fetch_add` a cada volta (usb_audio.rs:1759) | **A/B só de medida: `ESP_W` fora do laço; ver se wfes/chamada cai de ~598 para ~1–3** |
| H-WFE-CUSTO (despertar HW pior) | inconclusiva | 808 × 505 ns, 20×20 sem sobreposição | mesmo teste; mede o custo da syscall isolada |
| H-9 (9 µframes = guarda 1000 µs) | **sustentada** (dado + código) | #0296 guarda 1000: nível 1 125 µs, RTL mediano 2 689; #0300 guarda 0: nível 124, RTL mediano ~1 705: ΔRTL ≈ 984 µs ≈ Δnível 1 001 µs | A/B de folga com mesmo método (abaixo) |
| H-GANHO (2º retorno fraco com saida_db=20) | sustentada (dado de #0296; #0300 manteve 20) | malha pela cadeia 0 em todas; limiar −42,9 dBFS | CHK com saida_db=38 |
| H-CORRIDA (E 1/20 a 40 ms, #0296) | inconclusiva | não exercitada no #0300 | repetir o braço E com guarda 0 |
| **H-GUARDA0** (guarda 0 explica a queda vs 1,710 ms do #0066) | **enfraquecida** | nível 124 µs mas RTL mediano 1,70 ms ≈ #0066 (lead 125 µs): se RTL = folga + 1,585 ms deveria dar ~1,585 | A/B 125 µs × 0 com o mesmo clique do kernel, N≥20 |
| **H-FASE** (variação entre rodadas = fase de início do fluxo/amostra) | **sustentada** (dado) | p50 por rodada 1 461–1 960 µs, 0 trocas de patamar dentro da rodada, ambos braços; degraus de ~21 µs (=1 amostra a 48 kHz) | repetir com o mesmo boot: distribuição da fase; instrumentar fase USB no início |

## 6. Estado da cadeia (Receive→Process→Deliver)

Dado: **a malha pela cadeia continua sem medir** — `saida_db=20` foi mantido (decisão do plano, só o retorno direto vale): `malha_sem_perda_clique` FALHA por construção (cliques perdidos 0 no direto, N pela cadeia). A hipótese H-GANHO (ganho líquido ≈ 0 dB com o volume −20 dB do v0) e a proposta `saida_db=38` + CHK + decomposição por termos estão em docs/INVESTIGACAO_WFE_CODIGO.md §D. **Não há dado de que a latência tenha se deslocado da saída para a entrada**, mas também não há dado para afirmar o contrário: só o retorno direto foi medido.

## 7. Próximos experimentos propostos (só proposta; custos estimados)

| # | Experimento | O que decide | Mudança necessária | Duração estimada |
|---|---|---|---|---|
| X1 | **CHK da cadeia** com `saida_db=38` (1 rodada de 20 s antes do pacote; parar se `malha_cliques` falhar) | estado da cadeia, H-GANHO | só parâmetro do plano | ~1 min por pacote |
| X2 | **H-WFE-07**: `ESP_W` fora do laço (1 `fetch_add` ao sair) e A/B contra o WFE atual (H0 × HW0 × HW0-novo) | o WFE passa a dormir? | mudança mínima no kernel (só medida, sem contramedida) | 3 braços × N=20 × ~30 s ≈ 30 min + build |
| X3 | **A/B de folga 125 µs × 0** (lead 0 × `lat=125us`), mesmo clique do kernel, polling nos dois, N≥20 | causalidade da guarda (H-GUARDA0/H-9) | só parâmetro (`sync=67` × bits de guarda 125 µs: 51) | 2 braços × 20 × ~30 s ≈ 21 min |
| X4 | **3 boots** do #0300 (H0 × HW0) | fase/boot (H-FASE), repetibilidade da diferença nula | nenhuma | 3 × 21 min ≈ 63 min |
| X5 | Instrumentação mínima por núcleo (§C do doc de código) | tempo dentro do WFE, retornos sem trabalho, utilização | kernel, só medida | build + 1 pacote ~21 min |

Ordem sugerida (hipótese de prioridade): X1 (grátis) → X3 → X2 → X4/X5.

## 8. Recomendação sobre o mecanismo de sincronização (rig 2 aguarda a captura do 3)

| Critério | Polling (H0) | SEV+WFE como implementado (HW0) |
|---|---|---|
| Integridade (eliminatória) | 20/20 em todos os testes | 20/20 em todos os testes (empate) |
| Determinismo (jitter, cauda, gap) | pior jitter 229,5 µs (mediana), pior caso 313 µs; gap 46 µs | 228,5 µs (mediana), pior 233 µs; gap 46 µs (empate técnico; cauda de 1 rodada menor no HW, sem teste de significância) |
| Latência (RTL p50) | 1 710 µs | 1 699,5 µs; diferença −10,5 µs [−53; +63,5], **indistinguível** |
| Despertar | **505 ns**, máx mediano 14,6 µs | 808 ns, máx mediano 19,1 µs (pior) |
| Simplicidade / consumo | espera ativa, 0 syscall extra | SEV + WFE por syscall + 1 syscall por espera; **sem economia** (o núcleo 2 gira em 100 % por H-WFE-NAO-DORME) |

**Recomendação (fundamentada, não só por mediana):** manter o **polling** como mecanismo de espera enquanto o WFE não dormir. O WFE atual não traz latência, jitter nem integridade melhor, piora o despertar e acrescenta complexidade, e o benefício potencial (energia, menos barramento) não existe se ele retorna sempre. Isto **não julga o WFE em princípio**: só o implementado. Se o usuário quiser esgotar a hipótese, o X2 decide em ~30 min se o WFE passa a suspender sem os atômicos no laço.
Quanto à **sincronização de partida 3→2→3**: manter (nível 124–125 µs em 40/40 rodadas, 0 falhas); **não há A/B com e sem a sincronia neste plano**, então a atribuição do nível determinístico à sincronia versus à guarda 0 **não é demonstrada** (hipótese: o nível vem da guarda 0; a sincronia garante a ordem de partida).
