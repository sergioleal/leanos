#!/usr/bin/env python3
"""Worker de retorno FALSO, so para teste no PC (scripts/qemu-update-test.ps1 e scripts/coletar-remoto.ps1 -Teste).

Fala o mesmo protocolo do cloud/retorno/src/index.js (PUT /r/<pacote>/<rodada>/<nome> com x-sig HMAC-SHA256, GET .../tam,
GET /r/<pacote> e GET /r/<pacote>/<rodada>/<nome> com Bearer), mas guarda em memoria e e HTTP puro em 127.0.0.1.
Dois comportamentos de rede para provar a correcao do retorno do Pi (hipotese H1 do "nao enviado (15 s)"):
  - o 1o PUT de `colheita-01.txt` responde 200 com Content-Length e MANTEM a conexao aberta (keep-alive): o Pi antigo esperava 15 s
    pelo fechamento e dava "nao enviado" mesmo com o arquivo gravado; o novo para ao ler o corpo completo.
  - o 1o PUT de `colheita-02.txt` e GRAVADO mas a conexao e fechada SEM resposta: o Pi reenvia o mesmo arquivo (idempotente) e fecha OK.
Uso: python retorno_fake.py PORTA CHAVE_ESCRITA CHAVE_LEITURA
"""
import hashlib, hmac, re, sys, threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

PORTA, WKEY, RKEY = int(sys.argv[1]), sys.argv[2].encode(), sys.argv[3]
ARQ = {}          # (pacote, rodada, nome) -> bytes
VISTO = set()     # comportamentos de rede ja aplicados
LOCK = threading.Lock()
RE = re.compile(r"^/r/(\d{4})(?:/(\d{1,2})/([a-z0-9_.-]{1,48}\.(?:txt|log))(/tam)?)?$")


class H(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, fmt, *a):
        sys.stdout.write("%s %s\n" % (self.command, self.path) if not a else fmt % a + "\n")
        sys.stdout.flush()

    def _r(self, status, corpo=b""):
        self.send_response(status)
        self.send_header("Content-Type", "text/plain; charset=utf-8")
        self.send_header("Content-Length", str(len(corpo)))
        self.end_headers()
        self.wfile.write(corpo)
        self.wfile.flush()

    def do_GET(self):
        m = RE.match(self.path)
        if not m:
            return self._r(404, b"nao existe\n")
        pac, rod, nome, tam = m.groups()
        if not tam:
            if self.headers.get("authorization", "") != "Bearer " + RKEY:
                return self._r(401, b"sem permissao\n")
            with LOCK:
                if not nome:
                    linhas = "".join("%s/%s %d\n" % (r, n, len(v)) for (p, r, n), v in sorted(ARQ.items()) if p == pac)
                    return self._r(200, linhas.encode())
                v = ARQ.get((pac, rod, nome))
            return self._r(404, b"nao existe\n") if v is None else self._r(200, v)
        caminho = "%s/%s/%s" % (pac, rod, nome)
        esperado = hmac.new(WKEY, (caminho + "/tam\n").encode(), hashlib.sha256).hexdigest()
        if not hmac.compare_digest(self.headers.get("x-sig", ""), esperado):
            return self._r(401, b"assinatura invalida\n")
        with LOCK:
            n = len(ARQ.get((pac, rod, nome), b""))
        self._r(200, ("%d\n" % n).encode())

    def do_PUT(self):
        m = RE.match(self.path)
        corpo = self.rfile.read(int(self.headers.get("Content-Length", "0")))
        if not m or not m.group(3):
            return self._r(404, b"nao existe\n")
        pac, rod, nome, _ = m.groups()
        caminho = "%s/%s/%s" % (pac, rod, nome)
        esperado = hmac.new(WKEY, ("%s\n%s" % (caminho, hashlib.sha256(corpo).hexdigest())).encode(), hashlib.sha256).hexdigest()
        if not hmac.compare_digest(self.headers.get("x-sig", ""), esperado):
            return self._r(401, b"assinatura invalida\n")
        try:
            corpo.decode("utf-8")
        except UnicodeDecodeError:
            return self._r(415, b"nao e texto\n")
        if re.search(rb"[\x00-\x08\x0b\x0c\x0e-\x1f]", corpo):
            return self._r(415, b"nao e texto\n")
        with LOCK:
            ARQ[(pac, rod, nome)] = corpo
            primeiro = nome not in VISTO
            VISTO.add(nome)
        if nome in ("colheita-02.txt", "p0002.txt") and primeiro:
            sys.stdout.write("  (teste) gravado e conexao fechada SEM resposta\n")
            self.close_connection = True
            self.connection.shutdown(2)
            return
        self._r(200, b"ok\n")
        if nome == "colheita-01.txt" and primeiro:
            sys.stdout.write("  (teste) 200 enviado e conexao mantida aberta (keep-alive)\n")
            self.close_connection = False
            return
        self.close_connection = True


if __name__ == "__main__":
    ThreadingHTTPServer(("127.0.0.1", PORTA), H).serve_forever()
