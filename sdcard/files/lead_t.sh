# Varredura do ADIANTAMENTO no modo TARDIO (fila de 32 pacotes sempre cheia de silencio; o audio e escrito por cima
# dos pacotes ainda nao enviados, "lead" pacotes depois do ultimo concluido). Rode: source /lead_t.sh
# CABO: Main 1 (saida de cima, atras) -> entrada 1 (combo de tras). Ganho no minimo, volume baixo, 48V/Inst desligados.
# Cole as linhas RESUMO. Aceite do passo: perdas 0/20, erros +0, underruns +0, jitter baixo.
echo lead_t.sh: varredura TARDIA de 2.5 ate 0.25 ms em passos de 0.125 (2 rodadas por passo)
for v in 2.5 2.375 2.25 2.125 2.0 1.875 1.75 1.625 1.5 1.375 1.25 1.125 1.0 0.875 0.75 0.625 0.5 0.375 0.25 do audio lat $v t q ; audio lat $v t q
echo lead_t.sh: fim
