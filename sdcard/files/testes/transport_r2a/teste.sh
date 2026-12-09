# transport_r2a (docs/transport/RELATORIO_JANELA_IN_OUT.md, R2a): MENOR ANTECEDENCIA CONFORME de submissao do OUT. Este arquivo e so documentacao e roteiro comum;
# as sessoes sao transport_r2a_192, transport_r2a_96 e transport_r2a_48 (uma taxa cada, para caber no limite de 7200 s com folga >= 4x).
# Pergunta: com cada TD OUT entregue ao xHC JA COM OS DADOS (nada escrito depois da entrega: `rig soak conforme=<lead_us>`, modo atual do kernel), qual a menor
# antecedencia (lead, em pacotes de 125 us) sem perda, erro ou underrun? Isto e o IST EFETIVO conforme: o piso abaixo do qual so o modo tardio (escrita em TD entregue)
# consegue ir. Historico (AUDIO.md 12): o modo atual falhava em 16-19 pacotes (2,0-2,4 ms) e o piso trocava de lado entre rodadas; aqui, medido por taxa e abertura.
# Variavel: lead 3000/2500/2250/2125/2000/1750/1500/1000 us (24/20/18/17/16/14/12/8 pacotes), 1 min cada, 2 aberturas por taxa.
# Constantes: Quantum usb0 porta 2 (xHCI0), cabo Main 1 -> entrada 1, cadeia vazia (clique do kernel), 3 spins de carga do soak, escrita do clique alinhada (padrao do soak).
# Instrumentacao: a do soak (medida dentro da thread de audio, core 3): n, perdidos, p50/p99/p99,9/max (us), erros, underruns, gap max, fb; RESUMO GLOBAL por ponto.
# Sustenta H-piso-conforme: ponto com perdidos 0, erros 0, underruns 0 e p50 estavel abaixo de 2000 us; o menor lead assim = piso conforme. Refuta: nenhum lead abaixo de 3000 us
# passa (piso >= 3 ms) ou o piso troca de lado entre aberturas (instavel: declarar). Beneficio: define a janela minima entre decisao e transmissao sem violar a posse.
# Encerra: tabela lead x (perdidos, erros, underruns, p50, p99) por abertura e taxa; piso por abertura.
# Funil: afeta IO->cadeia->IO? sim (latencia minima conforme); controlavel por projeto? sim (driver); beneficio medido: o piso; custo: ~0 (so parametro do soak, desligado por padrao).
