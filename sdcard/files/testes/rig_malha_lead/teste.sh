# Lead do rig com a cadeia na malha (pedido da gestora): menor adiantamento (lat=) estavel com a cadeia, N=32, passa e /pb, 30 s cada.
# lat=1.0 (padrao), 0.5 e 0.25 ms no modo tardio. Mesma medida do rig_malha (clique, T1 direto, T2 pela cadeia, perdas/erros/underruns). limite=400.
tstart
for l in 1.0 0.5 0.25 do source /testes/rig_malha_lead/um.sh $1 $l passa
for l in 1.0 0.5 0.25 do source /testes/rig_malha_lead/um.sh $1 $l pb
tend rig_malha_lead $1/resultado.txt
exit 0
