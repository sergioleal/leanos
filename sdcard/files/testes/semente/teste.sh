# Roteiro da sessao semente (pacote com o updater, sessao Cloudflare/update 2026-12-05 15:29): confere, SEM rede, que o cartao
# saiu pronto para a atualizacao pelo Worker. $1 = pasta de resultados (/dados/testes/semente). Dura ~1 s.
# - /bin/update e /lib/net (o update usa net; a lib vem sozinha pelo sd-stage);
# - /config.txt com "include slot.txt" (A/B do tryboot; slot.txt ausente = slot A);
# - /update.cfg com a url do Worker de pacotes.
# A atualizacao de verdade (update apply) NAO roda aqui: so depois de a semente provar o boot.
#passos 5
tstart
ck bin_update "test -f /bin/update"
ck lib_net "test -f /lib/net"
ck config_include_slot "grep -q 'include slot.txt' /config.txt"
ck update_cfg "test -f /update.cfg"
tinfo update_cfg_url "$(grep url= /update.cfg)"
tend semente $1/resultado.txt
