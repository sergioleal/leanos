# rig_lcpc1b = rig_lcpc1 (#0184) com a grade COMPLETA. No #0184 o sh cortou a lista de cargas (argumento de script em 48 bytes, linha
# expandida em 256, sem aviso): rodaram 11 cargas C2 x 1 passo por abertura. Agora a lista vem de arquivo (atrasos=@arquivo: quadro.txt e
# chamada.txt) e o ck passos_ confere cargas lidas e passos executados (FALHA se a lista ou a rodada encolher).
# Reexecucao do #0184 (lab/experimentos/LCPC_reexecucao_0184.md): mesmas condicoes (Quantum, 192 kHz, cadeia vazia, guarda 0, tela 0,
# mesma topologia, S1/S2 alternados na mesma abertura, mesma instrumentacao); a grade ganha 123 e 125 us/mf (15 cargas x 3 sentidos = 45).
# MATRIZ PLANEJADA: troca de taxa (1) + 3 aberturas C2 x (1 aquecimento + 45 cargas x 2 modos = 91) + 1 abertura C1 x (1 + 6 x 2 = 13)
# = 287 passos de tela; 276 passos de dados (270 C2 + 12 C1). ~10,7 s por passo => ~51 min; limite 3600 s.
# Criterios pre-registrados: os do rig_lcpc1 (abaixo, sem mudanca), com a grade de 15 cargas; limites L0..L4 = 1250/1375/1500/1625/1750
# us na leitura (o rig_lcpc1 pre-registrou 1250/1375/1500/1750/2000; os dois conjuntos sao informados).
# LCPC fase 1 (docs/LCPC_ANALISE_EXISTENTES.md; texto do usuario em lab/experimentos/LCPC_S1_S2_orcamento_absoluto.md): S1 x S2 sob o
# MESMO orcamento absoluto de latencia, 192 kHz (N=24), guarda 0, cadeia vazia, crit=mf. Carga C2 (atraso_por=quadro: us de espera por
# microquadro de audio, cada chamada espera atraso x n/N) em 0 20 40 60 80 100 110 115 118 120 122 124 126 us, subindo, descendo e
# subindo (3 repeticoes por ponto); 3 ABERTURAS do fluxo (uma chamada do rig cada). Depois 1 abertura com carga C1 (fixa por chamada) em
# 0 20 40 60 120 124 us, para ligar ao #0182. Cada passo: 8 s (~36 cliques), integridade, traco. Instavel e resultado. ~45 min.
# Tela: 1 (troca) + 3 x (1 + 45 x 2) + (1 + 6 x 2) = 287
# CRITERIOS PRE-REGISTRADOS (2026-12-04, antes de rodar; nao mudar depois de ver os dados; detalhe em docs/LCPC_ANALISE_EXISTENTES.md):
# - carga: us de espera por microquadro de audio (C2: cada chamada espera carga x n/N; C1: espera fixa por chamada, carga = atraso x
#   chamadas / microquadros).
# - PASSO VALIDO: 0 quadros perdidos na entrada, erros +0, underruns +0, sequencia OK, saida = entrada bit a bit, e todos os cliques com
#   retorno pela cadeia. Qualquer um disso falhando = PERDA (passo invalido).
# - VIOLACAO (so informativa, as duas lado a lado na linha varre): "chamada" = custo > n/taxa (o antigo, com as de chamada curta n < N
#   separadas); "microquadro" = custo > max(n, N)/taxa. O ESTAVEL/INSTAVEL do rig usa o do microquadro (crit=mf); a decisao abaixo usa
#   PASSO VALIDO, nao o estado do rig.
# - PATAMAR: cadeia p50 arredondada ao multiplo de 125 us; tolerancia de limite +5 us (jitter dentro do patamar observado <= 5 us).
#   DEGRAU = cadeia p50 >= p50 da carga 0 do mesmo cenario e abertura + 62 us.
# - PONTO VALIDO NO LIMITE L (por cenario, abertura e carga): os 3 passos (subindo, descendo, subindo) validos e com p50 <= L + 5 us.
#   Limite em p99: cliques dos 3 passos juntos (>= 100) com p99 <= L + 5 us; p99,9 so informado (N < 1000).
# - CAPACIDADE em L (por abertura): maior carga tal que todos os pontos de carga menor ou igual sejam validos em L. Limites: 1250, 1375,
#   1500, 1750, 2000 us.
# - S2 DOMINANTE em L: capacidade S2 >= S1 nas 3 aberturas. S1 SUPERIOR: capacidade S1 > S2 nas 3, por mais de 1 ponto da grade.
#   Fora disso: INDECISO (registrado).
# - H5 (teto comum): sustentada se o ultimo ponto valido de cada cenario fica em 120-124 us nas 3 aberturas; refutada se um deles fica
#   valido em 126, ou invalido em <= 118.
# - H6 (patamar sorteado por passo): sustentada se, na mesma carga e abertura, as 3 repeticoes caem em patamares diferentes em >= 20%
#   dos pontos com carga <= 100 us; refutada se em < 5%.
#passos 287
tstart
lsusb > $1/lsusb.txt
tinfo taxas "$(grep 'taxas aceitas' $1/lsusb.txt)"
mkdir $1/t192000
tstep "192000 Hz: troca de taxa"
rig taxa $1/t192000 hz=192000
ckeq taxa_192000 0 "$(grep -c FALHA $1/t192000/resultado.txt)"
tinfo taxa_192000 "$(grep 'taxa_ativa:' $1/t192000/resultado.txt)"
tinfo matriz "C2 quadro.txt 45 cargas (0-126 subindo, descendo, subindo) x S1/S2 x 3 aberturas = 273 passos; C1 chamada.txt 6 x 2 + 1 = 13; previstos 287"
source /testes/rig_lcpc1b/um.sh $1 c2a quadro 91 45
source /testes/rig_lcpc1b/um.sh $1 c2b quadro 91 45
source /testes/rig_lcpc1b/um.sh $1 c2c quadro 91 45
source /testes/rig_lcpc1b/um.sh $1 c1 chamada 13 6
mkdir $1/d192000
rig diag $1/d192000 secs=1
ckeq diag_192000 1 "$(grep -c 'diag:' $1/d192000/resultado.txt)"
lsusb > $1/lsusb_fim.txt
tend rig_lcpc1b $1/resultado.txt
exit 0
