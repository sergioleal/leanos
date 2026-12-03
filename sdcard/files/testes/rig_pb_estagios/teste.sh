# Estagios do /pb (pedido do PluginBoard): mesmo sinal de teste e 20 s para (1) so NAM, (2) NAM + caixa, (3) completo (NAM + caixa + sala),
# para localizar em qual estagio o pico do Pi diverge do calculado no PC. Os rig_eN.txt vao para /pb (usam os modelos/IRs de la). limite=150.
tstart
cp /testes/rig_pb_estagios/rig_e1.txt /pb/rig_e1.txt
cp /testes/rig_pb_estagios/rig_e2.txt /pb/rig_e2.txt
for e in 1 2 3 do source /testes/rig_pb_estagios/um.sh $1 $e
tend rig_pb_estagios $1/resultado.txt
exit 0
