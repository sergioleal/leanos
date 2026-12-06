#!/usr/bin/env python3
"""Gera src/ui.js (strings da interface hospedada) a partir de ../../tools/ir-browser/index.html e grouping.js:
tira o player/forma de onda/reindexar (a versao hospedada so tem metadados), troca a fonte de dados e poe o botao 'sair'."""
import json, os, re
H = os.path.dirname(os.path.abspath(__file__))
IB = os.path.join(H, '..', '..', 'tools', 'ir-browser')
html = open(os.path.join(IB, 'index.html'), encoding='utf-8').read()
grp = open(os.path.join(IB, 'grouping.js'), encoding='utf-8').read()

def sub(s, old, new, regex=False):
    n = len(re.findall(old, s, re.S)) if regex else s.count(old)
    assert n == 1, 'trecho nao achado exatamente 1 vez (%d): %s' % (n, old[:60])
    return re.sub(old, new, s, flags=re.S) if regex else s.replace(old, new)

style = re.search(r'<style>(.*?)</style>', html, re.S).group(1)
body = re.search(r'<body>(.*?)<script src', html, re.S).group(1)
js = re.search(r'<script>\n(.*?)</script>', html, re.S).group(1)
# sem player, sem forma de onda, sem reindexar
body = sub(body, r'<div style="margin-top:6px"><button id="play">.*?</div>\n', '', True)
body = sub(body, '<button id="reidx">Reindexar</button> ', '<button id="out" style="opacity:.35;font-size:11px">sair</button> ')
js = sub(js, r"let ctx=null,srcN=null,buf=null;.*?\$\('play'\)\.onclick=play;\n", '', True)
js = sub(js, r"\$\('reidx'\)\.onclick=.*?\n", "$('out').onclick=()=>{localStorage.removeItem('irtk');location.reload()};\n", True)
js = sub(js, "const d=await (await fetch('/api/index')).json();\n  if(d.busy||!d.items.length){$('info').textContent=' indexando… aguarde';setTimeout(load,3000);return}\n",
         "const d=window.__D;\n")
js = sub(js, " · índice de '+d.built+' · não lidos: '+d.unread.length;", " · índice de '+d.built;")
js = sub(js, "sel=r;render();$('cur').textContent=r.name;wave(r);", "sel=r;render();")
js = sub(js, r"'Fonts\\ir\\'+r.rel.replace(/\//g,'\\')", r"r.rel.replace(/\//g,'\\')")
js = sub(js, "$('tb').ondblclick=e=>{if(sel)play()};\n", '')
# a chave da favorita precisa distinguir o mesmo nome em taxas/formatos diferentes (o caminho completo nao existe aqui)
js = sub(js, "const key=r=>r.rel;", "const key=r=>r.rel+'|'+r.sr+'|'+r.bits+r.fmt+'|'+r.ms;")
js = sub(js, "load();\n", "")
assert 'audio' not in js.lower() and 'fetch(' not in js and 'AudioContext' not in js
ui = dict(style=style, body=body, js=grp + '\n' + js + '\nload();\n')
open(os.path.join(H, 'src', 'ui.js'), 'w', encoding='utf-8').write('// GERADO por build.py (nao editar)\nexport const UI = ' + json.dumps(ui, ensure_ascii=False) + ';\n')
print('src/ui.js ok')
