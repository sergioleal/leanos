# transport_r2b (docs/transport/RELATORIO_JANELA_IN_OUT.md, R2b): IDENTIFICACAO DO DADO transmitido, conforme a posse. Sessoes transport_r2b_192/96/48.
# Pergunta: perto do piso conforme (R2a), o dado que sai e o que foi entregue (sem perda, repeticao ou troca de bloco)? Em vez de clique, `rig soak modo=continuo`
# escreve um ruido binario conhecido (PRBS) a cada quadro e identifica, por correlacao em janelas de 100 ms, QUAL trecho voltou e com que atraso (cada janela = 1 amostra).
# Variavel: lead conforme 3000/2250/2125/2000/1750/1500 us (nada escrito depois da entrega). Constantes: as do R2a, 1 abertura por taxa, 1 min por ponto.
# Instrumentacao: a do soak continuo (janelas, perdidos = janelas sem correlacao, p50/p99/max do atraso, erros, underruns).
# Sustenta H-id: perdidos 0 e atraso estavel (p99 - p50 <= 125 us) nos leads acima do piso de R2a. Refuta: janelas sem correlacao ou saltos de 125 us em lead onde o R2a passou
# (o dado que sai nao e o entregue: condicao de corrida mesmo conforme). Beneficio: garante que o piso conforme e confiavel antes de qualquer proposta. Encerra: 5 linhas por taxa.
# Funil: afeta IO->cadeia->IO? sim (integridade do que sai); controlavel? sim; custo: ~0.
