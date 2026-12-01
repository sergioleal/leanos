# Teste 2 da Quantum: o rig de carga, sem guitarra. Rode: source /carga.sh
# TIRE O CABO Main 1 -> entrada 1 ANTES (senao a saida entra nela mesma e apita).
# Deixe uns 5-10 min; "perdas: entrada" e "perdas: saida" devem ficar em 0. Troque de board no meio. q = sai.
echo carga.sh: tire o cabo Main 1 - entrada 1 AGORA. O rig abre em 10 s com lat=2.5 block=32.
sleep 10
rig lat=2.5 block=32
