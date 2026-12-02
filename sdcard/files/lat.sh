# Teste 1 da Quantum: estabilidade do adiantamento da saida. Rode: source /lat.sh
# CABO: Main 1 (saida de cima, atras) -> entrada 1 (combo de tras). Ganho da entrada no minimo, volume baixo.
# Leia o resultado: "(20 medidas, 0 perdidas)" em TODAS as rodadas = o valor e confiavel.
echo lat.sh: 3 rodadas de cada adiantamento (2.5, 2.4 e 2.3 ms)
for v in 2.5 2.5 2.5 2.4 2.4 2.4 2.3 2.3 2.3 do echo === audio lat $v === ; audio lat $v a
echo lat.sh: fim
