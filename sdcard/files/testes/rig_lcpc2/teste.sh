# rig_lcpc2 (#0191) = etapa 1 da validacao longitudinal (P4 da LCPC Fase 2, lab/experimentos/LCPC_fase2.md), reconciliando o pedido de
# 2026-12-05 06:11 ("monte 0 191") com o P4: ordem 0, 100, 120, 123 us/mf; 60 s por variante; 124 so como controle negativo com
# recuperacao verificada; S1/S2 na mesma abertura com a ordem alternada; NAO roda a matriz completa (~7 h).
# Mesmas condicoes do #0189: Quantum ES 2 em usb0 xhci0 porta 2 (posicao 3, posicao 1 vazia), 192 kHz (N=24), cadeia vazia, guarda 0,
# modo tardio, prime=0, fila=1, tela=0, aquecimento S1 descartado, traco T0-T10 (1,2 s por passo, com o n de cada chamada) e
# integridade em todos os passos. SEM mudanca no rig, no Core, no caminho de audio, no S1/S2, no agendamento nem no xHCI: so roteiro e
# lista. A carga e a do #0189 (P2: espera = carga x n/24 por chamada; consumido = pedido +-0,3% nos dois modos), sem renormalizar.
# Limites do instrumento (declarados): o passo do rig vai ate 30 s, entao 60 s por variante = 2 passos de 30 s com ~2,7 s de pausa
# entre eles (a pausa descarta a captura acumulada); 5 min e 30 min continuos exigem mudar o limite do rig (decisao do usuario). O estado
# das filas ANTES de cada passo nao e registrado (o rig da a fila do anel e o acumulo DURANTE o passo).
# #0191 (2026-12-05 10:01) FALHOU no instrumento, sem dado de carga: o vigia do rig lia o prazo uma vez (20 s do vivo) e cortou o
# 1o passo de 30 s em 28 s nas 3 aberturas. Corrigido no rig (vigia rele o prazo do passo); vigia_aN confere o prazo usado. 17 ck.
# MATRIZ PLANEJADA: troca de taxa (1) + 3 aberturas x (1 aquecimento + 10 cargas x 2 modos = 21) = 64 passos de tela; 60 de dados
# (3 x 20). Duracao estimada: 63 x ~32,7 s = ~35 min + troca e diag; limite 8400 s (4x; era 3000 s, regra 2026-12-05 14:22).
# CRITERIOS PRE-REGISTRADOS (2026-12-05, antes de rodar; nao mudar depois de ver os dados):
# - PASSO VALIDO: igual ao rig_lcpc1b (0 perdas, 0 perdidos na entrada, erros +0, underruns +0, sequencia OK, bit a bit OK, todos os
#   cliques com retorno pela cadeia, 0 recusados).
# - VARIANTE INTEGRA na carga c (por abertura): os 2 passos de 30 s validos. Integra nas 3 aberturas = candidata a 5 min (proxima etapa).
# - CONTROLE 124: esperado invalido; RECUPERACAO OK = os 2 passos de carga 0 depois dele validos e com p50 da cadeia no mesmo patamar
#   (+-5 us) de algum passo de carga 0 do inicio da mesma abertura e modo.
# - p99 por variante (~264 cliques por abertura, ~790 nas 3): so intervalo (resumo por passo), rotulo EXPLORATORIO abaixo de 1000.
#passos 64
tstart
lsusb > $1/lsusb.txt
tinfo taxas "$(grep 'taxas aceitas' $1/lsusb.txt)"
mkdir $1/t192000
tstep "192000 Hz: troca de taxa"
rig taxa $1/t192000 hz=192000
ckeq taxa_192000 0 "$(grep -c FALHA $1/t192000/resultado.txt)"
tinfo taxa_192000 "$(grep 'taxa_ativa:' $1/t192000/resultado.txt)"
tinfo matriz "a.txt 10 cargas (0 0 100 100 120 120 123 123 124 0) x S1/S2 de 30 s x 3 aberturas = 63 passos + troca de taxa; previstos 64"
source /testes/rig_lcpc2/um.sh $1 a1 a 21 10 30
source /testes/rig_lcpc2/um.sh $1 a2 a 21 10 30
source /testes/rig_lcpc2/um.sh $1 a3 a 21 10 30
mkdir $1/d192000
rig diag $1/d192000 secs=1
ckeq diag_192000 1 "$(grep -c 'diag:' $1/d192000/resultado.txt)"
lsusb > $1/lsusb_fim.txt
tend rig_lcpc2 $1/resultado.txt
exit 0
