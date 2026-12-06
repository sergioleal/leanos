#!/usr/bin/env python3
"""Exporta SO METADADOS do indice de IRs para a versao hospedada (cloud/irsite): out/irsite/data.json (fora do git).
Campos: id, pkg, rel ('pacote/arquivo', sem caminho do usuario nem de dentro do zip), sr, bits, fmt, ch, ms, size, dup_of, fam.
Nunca leva audio, hash, nem o caminho da biblioteca (lib). Uso: python tools/ir-browser/export_meta.py [out/ir_index.json]"""
import json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import families

root = os.path.dirname(os.path.dirname(HERE))
src = sys.argv[1] if len(sys.argv) > 1 else os.path.join(root, 'out', 'ir_index.json')
d = json.load(open(src, encoding='utf-8'))
items = d['items']
families.assign(items)  # a familia usa o caminho completo; depois o caminho some
out = []
for r in items:
    name = r['rel'].replace('!/', '/').split('/')[-1]
    out.append(dict(id=r['id'], pkg=r['pkg'], rel=r['pkg'] + '/' + name, sr=r['sr'], bits=r['bits'], fmt=r['fmt'], ch=r['ch'],
                    ms=round(r['ms'], 1), size=r['size'], dup_of=r['dup_of'], fam=r['fam']))
dst = os.path.join(root, 'out', 'irsite')
os.makedirs(dst, exist_ok=True)
txt = json.dumps(dict(built=d.get('built'), items=out), ensure_ascii=False, separators=(',', ':'))
open(os.path.join(dst, 'data.json'), 'w', encoding='utf-8').write(txt)
print('%d itens, %d bytes -> out/irsite/data.json' % (len(out), len(txt.encode('utf-8'))))
