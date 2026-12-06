#!/usr/bin/env python3
"""Navegador local de IRs (somente leitura). Só biblioteca padrão, só 127.0.0.1.

Uso: python -I server.py --lib <pasta das IRs> [--port 8770] [--index out/ir_index.json]
Lê WAV/AIFF/FLAC (inclusive dentro de .zip, em memória). Nunca grava na biblioteca.
O índice (com caminhos locais) fica em out/ e não vai para o git.
"""
import argparse, hashlib, io, json, os, struct, sys, threading, time, zipfile
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import families
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import urlparse, parse_qs

AUD = ('.wav', '.wave', '.aif', '.aiff', '.aifc', '.flac', '.bwf')
HERE = os.path.dirname(os.path.abspath(__file__))


def ext80(b):
    e = struct.unpack('>H', b[:2])[0]
    m = struct.unpack('>Q', b[2:10])[0]
    return m * (2.0 ** ((e & 0x7fff) - 16383 - 63))


def parse(data, size):
    """Devolve (dict, erro). Só cabeçalho."""
    try:
        if data[:4] in (b'RIFF', b'RF64') and data[8:12] == b'WAVE':
            p = 12; fmt = None; ds64 = None
            while p + 8 <= len(data):
                cid = data[p:p + 4]; sz = struct.unpack('<I', data[p + 4:p + 8])[0]
                if cid == b'ds64': ds64 = struct.unpack('<Q', data[p + 16:p + 24])[0]
                if cid == b'fmt ':
                    tag, ch, sr, _, ba, bits = struct.unpack('<HHIIHH', data[p + 8:p + 24])
                    if tag == 0xFFFE and sz >= 40: tag = struct.unpack('<H', data[p + 32:p + 34])[0]
                    fmt = (tag, ch, sr, bits, ba)
                if cid == b'data':
                    dsz = ds64 if (sz == 0xFFFFFFFF and ds64) else sz
                    dsz = min(dsz, max(0, size - (p + 8)))
                    if not fmt: return None, 'sem fmt'
                    tag, ch, sr, bits, ba = fmt
                    f = {1: 'int', 3: 'float'}.get(tag, 'tag%d' % tag)
                    return dict(sr=sr, bits=bits, fmt=f, ch=ch, frames=dsz // ba if ba else 0, _off=p + 8, _len=dsz), None
                p += 8 + sz + (sz & 1)
            return None, 'sem chunk data'
        if data[:4] == b'FORM' and data[8:12] in (b'AIFF', b'AIFC'):
            p = 12
            while p + 8 <= len(data):
                cid = data[p:p + 4]; sz = struct.unpack('>I', data[p + 4:p + 8])[0]
                if cid == b'COMM':
                    ch, fr, bits = struct.unpack('>HIH', data[p + 8:p + 16])
                    return dict(sr=int(round(ext80(data[p + 16:p + 26]))), bits=bits, fmt='int', ch=ch, frames=fr, _off=0, _len=len(data)), None
                p += 8 + sz + (sz & 1)
            return None, 'AIFF sem COMM'
        if data[:4] == b'fLaC' and len(data) >= 26:
            v = struct.unpack('>Q', data[18:26])[0]
            return dict(sr=(v >> 44) & 0xfffff, bits=((v >> 36) & 31) + 1, fmt='int', ch=((v >> 41) & 7) + 1,
                        frames=v & ((1 << 36) - 1), _off=0, _len=len(data)), None
        return None, 'cabeçalho não reconhecido'
    except Exception as e:
        return None, 'erro: %s' % e


class Indexer:
    def __init__(self, lib, index_path):
        self.lib = lib; self.index_path = index_path
        self.items = []; self.unread = []; self.busy = False; self.built = None
        self.lock = threading.Lock()

    def load(self):
        try:
            d = json.load(open(self.index_path, encoding='utf-8'))
            if d.get('lib') == self.lib and d['items'] and 'dup_of' in d['items'][0]:
                self.items = d['items']; self.unread = d['unread']; self.built = d['built']; families.assign(self.items); return True
        except Exception:
            pass
        return False

    def build(self):
        with self.lock:
            if self.busy: return
            self.busy = True
        items = []; unread = []

        def add(pkg, src, rel, data, size):
            r, err = parse(data, len(data))
            if r is None: unread.append(dict(pkg=pkg, rel=rel, err=err)); return
            # hash do áudio PCM (chunk data), ignorando cabeçalho/metadados; AIFF/FLAC: arquivo inteiro
            r['hash'] = hashlib.sha256(data[r['_off']:r['_off'] + r['_len']]).hexdigest()
            del r['_off'], r['_len']
            r.update(pkg=pkg, rel=rel, size=size, src=src, ms=round(r['frames'] * 1000.0 / r['sr'], 3) if r['sr'] else 0)
            items.append(r)

        def scanzip(pkg, src, prefix, zf, depth):
            for zi in zf.infolist():
                if zi.is_dir(): continue
                n = zi.filename; l = n.lower(); rel = prefix + n
                if l.endswith(AUD):
                    try:
                        add(pkg, src + [n], rel, zf.read(zi), zi.file_size)
                    except Exception as e:
                        unread.append(dict(pkg=pkg, rel=rel, err='zip: %s' % e))
                elif l.endswith('.zip') and depth < 3:
                    try: scanzip(pkg, src + [n], rel + '!/', zipfile.ZipFile(io.BytesIO(zf.read(zi))), depth + 1)
                    except Exception as e: unread.append(dict(pkg=pkg, rel=rel, err='zip aninhado: %s' % e))
                elif l.endswith(('.mp3', '.ogg')):
                    unread.append(dict(pkg=pkg, rel=rel, err='formato não PCM'))

        try:
            for dp, _, fn in os.walk(self.lib):
                for f in fn:
                    full = os.path.join(dp, f); rp = os.path.relpath(full, self.lib).replace('\\', '/')
                    top = rp.split('/')[0]
                    pkg = top[:-4] if (top.lower().endswith('.zip') and '/' not in rp) else top
                    l = f.lower()
                    if l.endswith(AUD):
                        try:
                            with open(full, 'rb') as fh: data = fh.read()
                            add(pkg, [rp], rp, data, len(data))
                        except Exception as e: unread.append(dict(pkg=pkg, rel=rp, err=str(e)))
                    elif l.endswith('.zip'):
                        try: scanzip(pkg, [rp], rp + '!/', zipfile.ZipFile(full), 0)
                        except Exception as e: unread.append(dict(pkg=pkg, rel=rp, err='zip: %s' % e))
            # ordem estável; coletânea grande por último, para que a "original" seja o pacote específico
            items.sort(key=lambda r: (r['pkg'] == 'Complete Impulse Response Pack', r['pkg'], r['rel']))
            first = {}
            for i, r in enumerate(items):
                r['id'] = i
                h = r['hash']
                if h in first: r['dup_of'] = first[h]
                else: first[h] = i; r['dup_of'] = -1
            families.assign(items)
            built = time.strftime('%Y-%m-%d %H:%M:%S')
            os.makedirs(os.path.dirname(self.index_path), exist_ok=True)
            json.dump(dict(lib=self.lib, built=built, items=items, unread=unread), open(self.index_path, 'w', encoding='utf-8'))
            self.items, self.unread, self.built = items, unread, built
        finally:
            self.busy = False

    def read_bytes(self, it):
        """Lê o arquivo de áudio inteiro (de disco ou de dentro do zip), em memória."""
        src = it['src']
        top = os.path.realpath(os.path.join(self.lib, src[0]))
        if not top.startswith(os.path.realpath(self.lib)): raise PermissionError('fora da biblioteca')
        if len(src) == 1:
            with open(top, 'rb') as f: return f.read()
        zf = zipfile.ZipFile(top)
        for n in src[1:-1]:
            zf = zipfile.ZipFile(io.BytesIO(zf.read(n)))
        return zf.read(src[-1])


IX = None


class H(BaseHTTPRequestHandler):
    def log_message(self, *a): pass

    def send(self, code, body, ctype='application/json'):
        if isinstance(body, str): body = body.encode('utf-8')
        self.send_response(code)
        self.send_header('Content-Type', ctype)
        self.send_header('Content-Length', str(len(body)))
        self.send_header('Cache-Control', 'no-store')
        self.end_headers(); self.wfile.write(body)

    def do_GET(self):
        u = urlparse(self.path); q = parse_qs(u.query)
        if u.path == '/':
            self.send(200, open(os.path.join(HERE, 'index.html'), 'rb').read(), 'text/html; charset=utf-8')
        elif u.path == '/grouping.js':
            self.send(200, open(os.path.join(HERE, 'grouping.js'), 'rb').read(), 'application/javascript; charset=utf-8')
        elif u.path == '/api/index':
            slim = [{k: v for k, v in r.items() if k not in ('src', 'hash')} for r in IX.items]
            self.send(200, json.dumps(dict(built=IX.built, busy=IX.busy, items=slim, unread=IX.unread)))
        elif u.path == '/api/status':
            self.send(200, json.dumps(dict(busy=IX.busy, built=IX.built, n=len(IX.items))))
        elif u.path == '/audio':
            try:
                it = IX.items[int(q['id'][0])]
                data = IX.read_bytes(it)
                self.send(200, data, 'audio/wav' if data[:4] in (b'RIFF', b'RF64') else 'application/octet-stream')
            except Exception as e:
                self.send(404, json.dumps(dict(erro=str(e))))
        else:
            self.send(404, '{}')

    def do_POST(self):
        if urlparse(self.path).path == '/api/reindex':
            if not IX.busy: threading.Thread(target=IX.build, daemon=True).start()
            self.send(200, json.dumps(dict(ok=True)))
        else:
            self.send(404, '{}')


def main():
    global IX
    ap = argparse.ArgumentParser()
    ap.add_argument('--lib', required=True)
    ap.add_argument('--port', type=int, default=8770)
    ap.add_argument('--index', default=os.path.join(HERE, '..', '..', 'out', 'ir_index.json'))
    a = ap.parse_args()
    lib = os.path.abspath(a.lib)
    if not os.path.isdir(lib): sys.exit('pasta inexistente: ' + lib)
    IX = Indexer(lib, os.path.abspath(a.index))
    if not IX.load():
        print('Indexando (primeira vez, leva alguns minutos)...', flush=True)
        threading.Thread(target=IX.build, daemon=True).start()
    srv = ThreadingHTTPServer(('127.0.0.1', a.port), H)
    print('IR browser em http://127.0.0.1:%d/ (Ctrl+C encerra)' % a.port, flush=True)
    try: srv.serve_forever()
    except KeyboardInterrupt: pass


if __name__ == '__main__':
    main()
