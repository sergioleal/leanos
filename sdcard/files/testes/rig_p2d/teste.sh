# P2d (decide H1-H4 do #0182, docs/TAXAS_CONSOLIDADO.md secao P2c): guarda 0, cadeia vazia, S1 x S2, criterio do MICROQUADRO (crit=mf:
# instavel so se custo > max(n, N) / taxa; a violacao antiga, custo > n / taxa, segue contada e separada por chamada curta n < N).
# Por taxa, chamada 1 (atraso FIXO por chamada, mesma abertura): aquecimento; atrasos finos 0 2,5 5 7,5 10 15 20 us (H2: a "janela" do S2
# vem do criterio?); depois 60 75 90 100 110 115 118 120 122 124 us subindo e descendo (H1: quebra do S1 entre 120 e 125; H4: degrau de
# +125 us antes da quebra; 2 passos por atraso e cenario). Chamada 2 (atraso PROPORCIONAL aos quadros, atraso_por=quadro, por microquadro):
# 40 80 110 120 125 150 us (H3/H5: o S2 aguenta mais custo REAL por microquadro que o S1?). Cada passo: 6 s, cliques, integridade, traco.
# Rig de ESPACO DE USUARIO, kernel NORMAL, 1 boot. Ordem 96000/N=12, 192000/N=24, 48000/N=6. Instavel e resultado. ~30 min.
# Tela: por taxa 1 (troca) + 1 + 27 x 2 (chamada 1) + 1 + 6 x 2 (chamada 2) = 69; 3 taxas = 207
#passos 207
tstart
lsusb > $1/lsusb.txt
tinfo taxas "$(grep 'taxas aceitas' $1/lsusb.txt)"
source /testes/rig_p2d/um.sh $1 96000 12
source /testes/rig_p2d/um.sh $1 192000 24
source /testes/rig_p2d/um.sh $1 48000 6
lsusb > $1/lsusb_fim.txt
tend rig_p2d $1/resultado.txt
exit 0
