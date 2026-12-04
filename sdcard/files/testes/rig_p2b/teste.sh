# P2b (docs/DSP_BLOCO_VARIAVEL.md, etapas 4 e 5): S1 (bloco FIXO de N = 1 microquadro) x S2 (bloco VARIAVEL), cadeia vazia, SO guarda 0,
# na mesma abertura do fluxo, com a ORDEM DOS PARES ALTERNADA (S1 S2, S2 S1, ...) e 1 passo de AQUECIMENTO descartado (no #0178 o 1o passo,
# sempre S1, herdava a fila do inicio). Cada passo traz a INTEGRIDADE da sequencia (contagens e hash por posicao: perda, duplicacao, inversao,
# insercao; saida da cadeia = entrada bit a bit) e, no A/B com traco, 1,2 s de TRACO T0-T10 (kernel + rig, pelo indice do quadro).
# Por taxa: A/B com traco (8 pares de 10 s) e A/B de CONTROLE sem traco (4 pares de 10 s), para ver o custo do instrumento.
# Rig de ESPACO DE USUARIO, kernel NORMAL, 1 boot, tela=0, sem folgas. Ordem 96000/N=12, 192000/N=24, 48000/N=6. Instavel e resultado. ~16 min.
# Tela: por taxa 1 (troca) + 17 (A/B com traco: aquecimento + 16) + 9 (controle: aquecimento + 8) = 27; 3 taxas = 81
#passos 81
tstart
lsusb > $1/lsusb.txt
tinfo taxas "$(grep 'taxas aceitas' $1/lsusb.txt)"
source /testes/rig_p2b/um.sh $1 96000 12
source /testes/rig_p2b/um.sh $1 192000 24
source /testes/rig_p2b/um.sh $1 48000 6
lsusb > $1/lsusb_fim.txt
tend rig_p2b $1/resultado.txt
exit 0
