# P2c (docs/DSP_BLOCO_VARIAVEL.md, itens 6 e 7): ORCAMENTO de tempo e ATRASO SINTETICO na cadeia vazia, so guarda 0.
# Atraso = espera ocupada no contador dentro da cadeia (sem syscall, sem desligar interrupcoes, so no nucleo do audio), custo fixo por chamada.
# Por taxa, na MESMA abertura do fluxo: 1 passo de aquecimento descartado; para cada atraso 0 5 10 20 30 40 50 60 75 90 100 110 120 125 150 250 us
# um passo S1 (bloco fixo) e um S2 (bloco variavel), ordem alternada; depois 3 passos de refino por modo na 1a transicao (bisseccao).
# Cada passo: 6 s, cliques pela malha, integridade da sequencia e 1,2 s de traco T0-T10 (folga ate o FILL que levou o bloco = orcamento medido).
# Rig de ESPACO DE USUARIO, kernel NORMAL, 1 boot. Ordem 96000/N=12, 192000/N=24, 48000/N=6. Instavel e resultado. ~17 min.
# Tela: por taxa 1 (troca) + 1 (aquecimento) + 16 x 2 (atrasos) + 3 x 2 (refino) = 40; 3 taxas = 120
#passos 120
tstart
lsusb > $1/lsusb.txt
tinfo taxas "$(grep 'taxas aceitas' $1/lsusb.txt)"
source /testes/rig_p2c/um.sh $1 96000 12
source /testes/rig_p2c/um.sh $1 192000 24
source /testes/rig_p2c/um.sh $1 48000 6
lsusb > $1/lsusb_fim.txt
tend rig_p2c $1/resultado.txt
exit 0
