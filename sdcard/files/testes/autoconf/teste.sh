# autoconf (docs/AUTOCONFIG_PROPOSTA.md): o LeanOS descobre a propria configuracao de audio. Este roteiro testa o PROCEDIMENTO:
# 1) simula=1: o modelo do #0189 (teto 123 us/mf nos dois modos, S2 125 us abaixo) no lugar do rig: a busca e a decisao precisam achar
#    S2, guarda 0, envelope 122,5 us/mf e carga de operacao 116,25 us/mf (o mesmo que a campanha; so exercita o codigo);
# 2) a busca real com o rig (Quantum, cadeia vazia, taxa ativa, tempo= minutos). Nada e aplicado: a sugestao fica em sugestao.cfg.
# Matriz: 1 passo de tela por chamada do rig (o autoconf publica "autoconf n/N: ..."), numero variavel (busca adaptativa): o #passos
# abaixo e o maximo (3 + 4 x 3 + 9 = 24 medidas, mais o resultado de cada execucao).
#passos 26
tstart
autoconf $1/simula simula=1
ck simula_decidiu "grep sugerido: $1/simula/relatorio.txt"
ck simula_s2 "grep 'modo=s2' $1/simula/sugestao.cfg"
ck simula_guarda0 "grep 'guarda=0' $1/simula/sugestao.cfg"
ck simula_envelope "grep 'envelope_us_mf=122.50' $1/simula/sugestao.cfg"
ckeq simula_matriz 0 "$(grep -c DIVERGE $1/simula/matriz.txt)"
tinfo simula "$(grep sugerido: $1/simula/relatorio.txt)"
autoconf $1/real tempo=100
ck real_relatorio "grep '## resultado' $1/real/relatorio.txt"
ckeq real_matriz 0 "$(grep -c DIVERGE $1/real/matriz.txt)"
tinfo real_confianca "$(grep confianca: $1/real/relatorio.txt)"
tinfo real_veredito "$(grep decidi $1/real/relatorio.txt)"
tinfo real_sugerido "$(grep sugerido: $1/real/relatorio.txt)"
tend autoconf $1/resultado.txt
exit 0
