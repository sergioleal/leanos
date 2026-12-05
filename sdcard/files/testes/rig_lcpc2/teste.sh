# rig_lcpc2 (#0191) = validacao prolongada da LCPC fase 1 (#0189), liberada pelo usuario ("monte 0 191", 2026-12-05).
# Mesmas condicoes do #0189: Quantum ES 2 em usb0 xhci0 porta 2 (posicao 3, posicao 1 vazia), 192 kHz (N=24), cadeia vazia, guarda 0,
# modo tardio, prime=0, fila=1, tela=0, S1/S2 alternados na mesma abertura (bloco=ab ordem=alt), aquecimento S1 descartado, traco T0-T10
# (1,2 s por passo, com o n de cada chamada na coluna "p n") e integridade em todos os passos. SEM mudanca no rig, no Core, no caminho
# de audio, no S1/S2, no agendamento nem no xHCI: so roteiro e listas.
# Texto de origem: docs/ORCAMENTO_TEMPORAL_DSP.md, questao 10 (validacao prolongada).
# PARTE A (abertura "a"): p99/p99,9 com >= 1000 cliques por ponto. Cargas C2 0 60 100 118 122 us/mf x 8 repeticoes (subindo,
#   descendo, ...) x S1/S2 = 80 passos de 30 s (o maximo do rig, seg<=30; ~132 cliques por passo, ~1056 por ponto e modo) + aquecimento.
# PARTE B (aberturas "b1", "b2", "b3"): fronteira fina 120 121 122 122,5 123 123,5 us/mf x 5 repeticoes x S1/S2 = 60 passos de 8 s
#   por abertura + aquecimento (H11: fusao de blocos do S2 perto do teto; H5: ultimo ponto valido).
# MATRIZ PLANEJADA: troca de taxa (1) + A (1 + 40 x 2 = 81) + B 3 x (1 + 30 x 2 = 61) = 265 passos de tela; 260 de dados.
# Duracao estimada: A 81 x ~32,7 s = ~44 min; B 183 x ~10,7 s = ~33 min; total ~78 min; limite 5700 s.
# CRITERIOS PRE-REGISTRADOS (2026-12-05, antes de rodar; nao mudar depois de ver os dados):
# - PASSO VALIDO: igual ao rig_lcpc1b (0 perdas, 0 perdidos na entrada, erros +0, underruns +0, sequencia OK, bit a bit OK, todos os
#   cliques com retorno pela cadeia, 0 recusados).
# - PARTE A, p99 e p99,9 AGRUPADOS por ponto (carga x modo, 8 passos): o rig so da o resumo por passo (p99 de ~132 cliques ~ 2o maior;
#   p99,9 = max). Informa-se o intervalo: p99 agrupado (~11o maior de ~1056) entre o 11o maior dos 16 valores conhecidos (8 max + 8 p99)
#   e o maior p99 de passo; p99,9 agrupado (~2o maior) entre o 2o maior conhecido e o maior max. Ponto decidido quando os dois extremos
#   caem no mesmo patamar de 125 us (tolerancia +5 us).
# - PARTE A, comparacao: S2 melhor no ponto se o intervalo do S2 fica inteiro abaixo do do S1; S1 melhor no inverso; senao empate/indeciso.
# - H5 (teto comum): sustentada se o ultimo ponto valido da parte B fica no mesmo valor nos dois modos nas 3 aberturas; refutada se
#   difere em >= 1 ponto da grade fina nas 3 aberturas no mesmo sentido.
# - H11 (fusao do S2 a 123): sustentada se, a 123 us/mf, a fracao de blocos do S2 com n > 24 fica >= 20% em todos os passos validos E os
#   blocos com n > 24 no traco tem [T10-T1] maior que os com n <= 24 do mesmo passo; refutada se algum passo valido a 123 tem n > 24 < 5%
#   com host 502 us (regra da Lab).
#passos 265
tstart
lsusb > $1/lsusb.txt
tinfo taxas "$(grep 'taxas aceitas' $1/lsusb.txt)"
mkdir $1/t192000
tstep "192000 Hz: troca de taxa"
rig taxa $1/t192000 hz=192000
ckeq taxa_192000 0 "$(grep -c FALHA $1/t192000/resultado.txt)"
tinfo taxa_192000 "$(grep 'taxa_ativa:' $1/t192000/resultado.txt)"
tinfo matriz "A a.txt 40 cargas (0 60 100 118 122 x 8) x S1/S2 de 30 s = 81 passos; B b.txt 30 cargas (120-123,5 x 5) x S1/S2 de 8 s x 3 aberturas = 183; previstos 265"
source /testes/rig_lcpc2/um.sh $1 a a 81 40 30
source /testes/rig_lcpc2/um.sh $1 b1 b 61 30 8
source /testes/rig_lcpc2/um.sh $1 b2 b 61 30 8
source /testes/rig_lcpc2/um.sh $1 b3 b 61 30 8
mkdir $1/d192000
rig diag $1/d192000 secs=1
ckeq diag_192000 1 "$(grep -c 'diag:' $1/d192000/resultado.txt)"
lsusb > $1/lsusb_fim.txt
tend rig_lcpc2 $1/resultado.txt
exit 0
