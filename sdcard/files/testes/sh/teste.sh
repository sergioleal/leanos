# Roteiro da sessao sh (shell, fc): docs/TESTES.md. $1 = pasta de resultados (/dados/testes/sh). Dura ~10 s.
# Usa os comandos de teste do shell: ck NOME cmd (OK se deu certo), ckeq NOME esperado obtido, tinfo, tmanual, tend.
# Area de trabalho no exFAT: $1/tmp (aninhado, redirecao, cp/mv/rm); no FAT do cartao: /testes/sh/tmp (caixa, nomes longos, Tab).
tstart
W=$1/tmp
F=/testes/sh/tmp
test -d $W && rm -r $W
test -d $F && rm -r $F

# --- variaveis, aspas, contas, $(...)
V=abc
ckeq variavel abc $V
ckeq variavel_chaves abc-x "${V}-x"
ckeq aspas_duplas "a b" "a b"
ckeq aspas_simples '$V' "$(echo '$V')"
ckeq escape_espaco "a b" a\ b
ckeq subst_cmd ok "$(echo ok)"
ckeq subst_varias_linhas "a b" "$(echo a; echo b)"
ckeq aritmetica 14 $((2+3*4))
ckeq aritmetica_parenteses 20 "$(( (2+3)*4 ))"
V2=4
ckeq aritmetica_variavel 9 $((V2*2+1))
ckeq aritmetica_resto 1 $((7%3))
ckeq status_dolar_interrogacao 1 "$(false; echo $?)"
ck e_e "true && true"
ck ou "false || true"
ck ou_curto "test 1 -eq 2 || test 2 -eq 2"
A=
for I in a b c do A=$A$I
ckeq for abc $A
A=0
for I in 1 2 3 4 do A=$((A+I))
ckeq for_soma 10 $A
ckeq for_subst "x y" "$(for I in x y do echo $I)"

# --- test
ck test_existe test -e $1
ck test_arquivo test -f /testes/sh/teste.sh
ck test_pasta test -d $1
ck test_texto test abc = abc
ck test_numero "test 3 -lt 10"
ckeq test_inexistente 1 "$(test -e /nao_existe_xyz; echo $?)"
ckeq test_numero_falso 1 "$(test 5 -lt 3; echo $?)"

# --- /dados (exFAT): pastas aninhadas, redirecao, cp, mv, rm, nomes longos
ck dados_mkdir mkdir $W
ck dados_mkdir_aninhado "mkdir $W/a && mkdir $W/a/b && mkdir $W/a/b/c"
ck dados_pasta_aninhada test -d $W/a/b/c
echo um > $W/r.txt
echo dois >> $W/r.txt
ckeq dados_redirecao "um dois" "$(cat $W/r.txt)"
ck dados_cp "cp $W/r.txt $W/a/b/c.txt"
ckeq dados_cp_conteudo "um dois" "$(cat $W/a/b/c.txt)"
ck dados_mv "mv $W/a/b/c.txt $W/a/b/d.txt"
ck dados_mv_destino test -f $W/a/b/d.txt
ckeq dados_mv_origem 1 "$(test -e $W/a/b/c.txt; echo $?)"
echo L > "$W/nome muito longo de arquivo para testar o exfat.txt"
ck dados_nome_longo "test -f '$W/nome muito longo de arquivo para testar o exfat.txt'"
ls $W > $W/ls.txt
ck dados_ls_mostra_nome "grep -q 'nome muito longo' $W/ls.txt"
ck dados_rm "rm $W/a/b/d.txt"
ckeq dados_rm_sumiu 1 "$(test -e $W/a/b/d.txt; echo $?)"
ck dados_rm_r "rm -r $W/a"
ckeq dados_rm_r_sumiu 1 "$(test -e $W/a; echo $?)"

# --- script com argumentos e exit
write $W/s1.sh 'echo $1-$2-$#'
ckeq source_argumentos x-y-2 "$(source $W/s1.sh x y)"
write $W/s2.sh 'exit 3'
source $W/s2.sh
ckeq exit_codigo 3 $?
write $W/s3.sh 'echo $0'
ckeq source_dollar0 $W/s3.sh "$(source $W/s3.sh)"

# --- FAT do cartao: a caixa conta, nomes longos, cp
ck fat_mkdir mkdir $F
echo A > $F/Caixa.txt
echo b > $F/caixa.txt
ckeq caixa_maiuscula A "$(cat $F/Caixa.txt)"
ckeq caixa_minuscula b "$(cat $F/caixa.txt)"
ckeq caixa_outra 1 "$(test -e $F/CAIXA.TXT; echo $?)"
echo L > "$F/nome de arquivo longo com espacos e Maiusculas.txt"
ck fat_nome_longo "test -f '$F/nome de arquivo longo com espacos e Maiusculas.txt'"
ck fat_cp_longo "cp '$F/nome de arquivo longo com espacos e Maiusculas.txt' $F/copia.txt"
ckeq fat_cp_conteudo L "$(cat $F/copia.txt)"

# --- Tab e edicao de linha (teclas simuladas por tedit)
touch $F/alfa_um.txt
touch $F/alfa_dois.txt
touch $F/unico_arquivo_xyz.txt
touch "$F/arquivo com espaco.txt"
TS_UNICA=1
tedit L "ech{T}"
ckeq tab_comando echo "$L"
tedit L "cat $F/unico_a{T}"
ckeq tab_arquivo "cat $F/unico_arquivo_xyz.txt" "$L"
tedit L "cat $F/al{T}"
ckeq tab_prefixo_comum "cat $F/alfa_" "$L"
tedit L "cat $F/arq{T}"
ckeq tab_nome_com_espaco 'cat '$F'/arquivo\ com\ espaco.txt' "$L"
tedit L 'echo $TS_UNI{T}'
ckeq tab_variavel 'echo $TS_UNICA' "$L"
tedit L "abc{L}{L}X"
ckeq edit_inserir_no_meio aXbc "$L"
tedit L "abc{H}Z"
ckeq edit_home Zabc "$L"
tedit L "abc{H}{E}!"
ckeq edit_end abc! "$L"
tedit L "abcd{L}{D}"
ckeq edit_delete abc "$L"
tedit L "abc{B}"
ckeq edit_backspace ab "$L"
tedit L "ab{L}{B}"
ckeq edit_backspace_no_meio b "$L"

# --- jobs, timeout
ck jobs_segundo_plano "hello &"
ck jobs_wait wait
timeout 1 spin
ckeq timeout_programa 124 $?
write $W/loop.sh 'for I in 1 2 3 4 5 6 7 8 9 10 do sleep 1'
timeout 2 source $W/loop.sh
ckeq timeout_script 124 $?
timeout 5 true
ckeq timeout_sem_estouro 0 $?

# --- informacoes
tinfo pacote "$(cat /pacote.txt)"
tinfo relogio "$(date)"
tinfo uptime "$(uptime)"
tmanual cursor_visivel no Pi, abra o shell (tecla 4): o cursor aparece em video reverso e anda com as setas
tmanual tab_teclado no Pi, digite mid e Tab (completa midimon); Tab Tab lista as opcoes
tmanual fc_teclas no Pi, abra o fc (tecla 6): setas, Enter, F5 copia, F6 move, F7 pasta, F8 apaga, Insert marca

# --- limpeza e resultado
rm -r $W
rm -r $F
unset W F V V2 A I L TS_UNICA
tend sh $1/resultado.txt
exit 0
