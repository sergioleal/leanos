#!/usr/bin/env python3
"""Empacota out/sdroot, assina o manifesto (Ed25519) e publica no bucket R2 (docs/UPDATE.md).

Formato no bucket (tudo por conteudo, para nao reenviar o que nao mudou):
  blobs/<sha256>               cada arquivo do pacote
  pkg/<NNNN>/manifest.txt      manifesto do pacote (texto, uma linha por arquivo)
  pkg/<NNNN>/manifest.sig      assinatura Ed25519 do manifest.txt (64 bytes, em hexa)
  latest/manifest.txt, latest/manifest.sig   copia do pacote mais novo (enviada POR ULTIMO)

Subcomandos:
  keygen                 cria o par de chaves (privada em ~/.leanos, publica em cloud/pkg-sign.pub)
  build [--out DIR]      so gera manifest.txt/.sig em DIR (padrao out/pkg), sem rede
  verify DIR             confere assinatura e hashes de um pacote gerado (o que o Pi fara)
  publish [--dry-run]    build + envia ao R2 (credenciais em ~/.leanos/cloud.json)
  export --www DIR       build + monta em DIR a MESMA arvore do bucket (para servir localmente, ex.: QEMU)
Opcao global --sdroot DIR usa outra pasta no lugar de out/sdroot (testes).
"""
import argparse, datetime, hashlib, hmac, json, os, re, sys, urllib.request, urllib.error, urllib.parse
from pathlib import Path

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey, Ed25519PublicKey
from cryptography.hazmat.primitives import serialization
from cryptography.exceptions import InvalidSignature

ROOT = Path(__file__).resolve().parent.parent
SDROOT = Path(os.environ.get("LEANOS_SDROOT", ROOT / "out" / "sdroot"))  # --sdroot troca (testes)
HOME = Path(os.environ.get("LEANOS_HOME", Path.home() / ".leanos"))
KEY_FILE = HOME / "pkg-sign.key"
PUB_FILE = ROOT / "cloud" / "pkg-sign.pub"
CFG_FILE = HOME / "cloud.json"
IGNORAR = {"MANIFEST.txt"}  # o MANIFEST.txt local e so para humanos

# LICENCAS (decisao do usuario): o LeanOS NAO distribui modelos NAM nem respostas ao impulso; cada pessoa traz os seus.
# O cartao local do usuario continua levando os dele (sd-stage/sd-install); so o PACOTE da nuvem os exclui.
# Lista de exclusao explicita + verificacao que FALHA a publicacao se algum aparecer no manifesto.
EXCLUIR_EXT = {".nbn", ".nbi", ".nam", ".wav", ".zip"}      # modelo NAM, IR, originais de captura
EXCLUIR_DIRS = {"models", "ir"}                              # qualquer pasta com esse nome, em qualquer nivel
EXCLUIR_RAIZ = {"pb"}                                        # pacote de demonstracao com modelos (sdcard/files/pb)


def proibido(rel):
    """True se `rel` (caminho com barras, relativo a raiz do cartao) e modelo/IR ou fica em pasta de modelos."""
    partes = rel.lower().split("/")
    if partes[0] in EXCLUIR_RAIZ or any(d in EXCLUIR_DIRS for d in partes[:-1]):
        return True
    return os.path.splitext(partes[-1])[1] in EXCLUIR_EXT


# SO O SISTEMA (decisao do usuario): a atualizacao pela nuvem mexe apenas no LeanOS e NUNCA em dados: nem /dados (exFAT),
# nem /state, nem modelos/IR/presets/pacotes do usuario, nem arquivos que ele criou, nem o Linux preservado no cartao.
# LISTA DE PERMISSAO (nao de exclusao): so o que casa aqui entra no pacote; o app `update` repete a regra (updcore::sistema).
SISTEMA_EXATOS = {"leanos.img", "leanos-rig.img", "config.txt", "pacote.txt", "leiame.txt", "testes.sh"}
SISTEMA_PASTAS_PLANAS = {"bin", "lib"}                      # bin/<nome>, lib/<nome> (um nivel)
SISTEMA_PLUGINS = ("plugins", ".plg")                      # plugins/<nome>.plg (um nivel; so o codigo dos plugins LOPS)
SISTEMA_ARVORES = {"testes"}                                # roteiros de teste do sistema (testes/**); resultados vao a /dados


def sistema(rel):
    """True se `rel` esta na lista de permissao do que a nuvem pode instalar/atualizar (e nao e modelo/IR)."""
    if proibido(rel):
        return False
    p = rel.split("/")
    if any(x in ("", ".", "..") for x in p) or "\\" in rel or " " in rel:
        return False
    if rel in SISTEMA_EXATOS:
        return True
    if len(p) == 2 and p[0] in SISTEMA_PASTAS_PLANAS:
        return True
    if len(p) == 2 and p[0] == SISTEMA_PLUGINS[0] and p[1].endswith(SISTEMA_PLUGINS[1]) and len(p[1]) > 4:
        return True
    return len(p) >= 2 and p[0] in SISTEMA_ARVORES


def checar_so_sistema(texto_manifesto):
    """Falha (SystemExit) se o manifesto lista algo fora da lista de permissao do sistema."""
    ruins = [c for c in (l.split(" ", 3)[3] for l in texto_manifesto.splitlines() if l.startswith("arquivo ")) if not sistema(c)]
    if ruins:
        sys.exit("PUBLICACAO RECUSADA: o manifesto lista arquivo fora da lista do sistema (nao mexemos em dados): " + ", ".join(ruins))


def checar_sem_modelos(texto_manifesto):
    """Falha (SystemExit) se o texto do manifesto tem algum arquivo proibido (rede de seguranca do filtro)."""
    ruins = [l.split(" ", 3)[3] for l in texto_manifesto.splitlines() if l.startswith("arquivo ") and proibido(l.split(" ", 3)[3])]
    if ruins:
        sys.exit("PUBLICACAO RECUSADA: o manifesto contem modelo/IR (licencas, nao distribuimos): " + ", ".join(ruins))


def sha256_file(p):
    h = hashlib.sha256()
    with open(p, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def keygen(_):
    if KEY_FILE.exists():
        sys.exit(f"ja existe {KEY_FILE}: apague so se quiser TROCAR a chave (todo Pi precisara receber a publica nova)")
    HOME.mkdir(parents=True, exist_ok=True)
    k = Ed25519PrivateKey.generate()
    KEY_FILE.write_bytes(k.private_bytes(serialization.Encoding.Raw, serialization.PrivateFormat.Raw, serialization.NoEncryption()).hex().encode())
    pub = k.public_key().public_bytes(serialization.Encoding.Raw, serialization.PublicFormat.Raw).hex()
    PUB_FILE.parent.mkdir(exist_ok=True)
    PUB_FILE.write_text(pub + "\n")
    print(f"privada: {KEY_FILE} (NAO vai para o git)\npublica: {PUB_FILE}\n{pub}")


def load_priv():
    if not KEY_FILE.exists():
        sys.exit(f"sem chave: rode `pkg_publish.py keygen` ({KEY_FILE})")
    return Ed25519PrivateKey.from_private_bytes(bytes.fromhex(KEY_FILE.read_text().strip()))


def load_pub():
    return Ed25519PublicKey.from_public_bytes(bytes.fromhex(PUB_FILE.read_text().strip()))


def info_pacote():
    t = (SDROOT / "pacote.txt").read_text(encoding="utf-8", errors="replace").splitlines()
    m = re.match(r"pacote #(\d+)", t[0])
    if not m:
        sys.exit("pacote.txt sem 'pacote #NNNN': rode sd-stage.ps1 -Build")
    commit = next((l.split(None, 1)[1] for l in t if l.startswith("commit:")), "?")
    return int(m.group(1)), commit.split()[0]


def build(out):
    if not SDROOT.is_dir():
        sys.exit("out/sdroot nao existe: rode .\\scripts\\sd-stage.ps1 -Build")
    num, commit = info_pacote()
    arqs = []
    excluidos = 0
    fora = []  # nao e modelo, mas tambem nao e "sistema": fica so no cartao local
    for p in sorted(SDROOT.rglob("*")):
        if p.is_file() and p.name not in IGNORAR:
            rel = p.relative_to(SDROOT).as_posix()
            if proibido(rel):
                excluidos += 1
                continue
            if not sistema(rel):
                fora.append(rel)
                continue
            arqs.append((rel, p, p.stat().st_size, sha256_file(p)))
    linhas = ["leanos-pkg 1", f"pacote {num}", f"commit {commit}",
              "data " + datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
              f"arquivos {len(arqs)}"]
    for rel, _, tam, h in arqs:
        if " " in rel or "\n" in rel:
            sys.exit(f"nome com espaco nao suportado no manifesto: {rel}")
        linhas.append(f"arquivo {h} {tam} {rel}")
    texto = ("\n".join(linhas) + "\n").encode()
    checar_sem_modelos(texto.decode())
    checar_so_sistema(texto.decode())
    sig = load_priv().sign(texto).hex()
    out.mkdir(parents=True, exist_ok=True)
    (out / "manifest.txt").write_bytes(texto)
    (out / "manifest.sig").write_text(sig + "\n")
    total = sum(a[2] for a in arqs)
    print(f"pacote #{num:04d} commit {commit}: {len(arqs)} arquivos, {total:,} bytes -> {out} ({excluidos} de modelo/IR excluidos por licenca)")
    if fora:
        print(f"  fora da lista do sistema (ficam so no cartao local, nao vao a nuvem): {len(fora)}: " + ", ".join(fora[:12]) + (" ..." if len(fora) > 12 else ""))
    return num, arqs, texto, sig


def verify(d):
    d = Path(d)
    texto = (d / "manifest.txt").read_bytes()
    checar_sem_modelos(texto.decode())
    checar_so_sistema(texto.decode())
    sig = bytes.fromhex((d / "manifest.sig").read_text().strip())
    try:
        load_pub().verify(sig, texto)
    except InvalidSignature:
        sys.exit("ASSINATURA INVALIDA")
    ruins = 0
    n = 0
    for l in texto.decode().splitlines():
        if l.startswith("arquivo "):
            _, h, tam, rel = l.split(" ", 3)
            p = SDROOT / rel
            n += 1
            if not p.is_file() or p.stat().st_size != int(tam) or sha256_file(p) != h:
                ruins += 1
                print("DIFERE:", rel)
    print(f"assinatura OK; {n - ruins}/{n} arquivos conferem com out/sdroot")
    sys.exit(1 if ruins else 0)


PARTE_TAM = int(os.environ.get("LEANOS_PARTE_TAM", 1 << 20))  # o Worker de arquivos estaticos ignora Range: arquivos grandes tambem vao em partes blobs/<sha>.pNNN (iguais ao PARTE_TAM do update.rs)


def partes(p, tam):
    """Gera (sufixo, bytes) das partes de 1 MiB de um blob maior que 1 MiB."""
    if tam <= PARTE_TAM:
        return
    with open(p, "rb") as f:
        k = 0
        while True:
            d = f.read(PARTE_TAM)
            if not d:
                break
            yield f".p{k:03d}", d
            k += 1


def export_local(a):
    import shutil
    num, arqs, texto, sig = build(Path(a.out))
    www = Path(a.www)
    (www / "blobs").mkdir(parents=True, exist_ok=True)
    for rel, p, tam, h in arqs:
        shutil.copyfile(p, www / "blobs" / h)
        for suf, d in partes(p, tam):
            (www / "blobs" / (h + suf)).write_bytes(d)
    for pref in (f"pkg/{num:04d}", "latest"):
        (www / pref).mkdir(parents=True, exist_ok=True)
        (www / pref / "manifest.txt").write_bytes(texto)
        (www / pref / "manifest.sig").write_text(sig + "\n")
    # poda: guarda so os `--keep` pacotes mais novos (por numero) e os blobs que eles referenciam
    keep = max(1, int(getattr(a, "keep", 2)))
    pkgs = sorted(d for d in (www / "pkg").iterdir() if d.is_dir()) if (www / "pkg").is_dir() else []
    for d in pkgs[:-keep]:
        shutil.rmtree(d)
    vivos = set()
    for d in pkgs[-keep:]:
        for l in (d / "manifest.txt").read_text().splitlines():
            if l.startswith("arquivo "):
                vivos.add(l.split(" ")[1])
    for b in (www / "blobs").iterdir():
        if b.name.split(".")[0] not in vivos:
            b.unlink()
    print(f"exportado em {www} (guardados os {keep} pacotes mais novos; {len(vivos)} blobs)")


# ------------------------------------------------------------------ R2 (S3 SigV4, so stdlib)
class R2:
    def __init__(self, c):
        self.host = f"{c['account_id']}.r2.cloudflarestorage.com"
        self.bucket, self.ak, self.sk = c["bucket"], c["access_key_id"], c["secret_access_key"]

    def _req(self, method, key, body=b"", ctype="application/octet-stream"):
        now = datetime.datetime.now(datetime.timezone.utc)
        amz, dia = now.strftime("%Y%m%dT%H%M%SZ"), now.strftime("%Y%m%d")
        path = "/" + self.bucket + "/" + urllib.parse.quote(key)
        ph = hashlib.sha256(body).hexdigest()
        hdr = {"host": self.host, "x-amz-content-sha256": ph, "x-amz-date": amz}
        if method == "PUT":
            hdr["content-type"] = ctype
        nomes = sorted(hdr)
        canon = f"{method}\n{path}\n\n" + "".join(f"{k}:{hdr[k]}\n" for k in nomes) + "\n" + ";".join(nomes) + "\n" + ph
        escopo = f"{dia}/auto/s3/aws4_request"
        sts = f"AWS4-HMAC-SHA256\n{amz}\n{escopo}\n{hashlib.sha256(canon.encode()).hexdigest()}"
        k = ("AWS4" + self.sk).encode()
        for parte in (dia, "auto", "s3", "aws4_request"):
            k = hmac.new(k, parte.encode(), hashlib.sha256).digest()
        sig = hmac.new(k, sts.encode(), hashlib.sha256).hexdigest()
        hdr["Authorization"] = f"AWS4-HMAC-SHA256 Credential={self.ak}/{escopo}, SignedHeaders={';'.join(nomes)}, Signature={sig}"
        r = urllib.request.Request(f"https://{self.host}{path}", data=body if method == "PUT" else None, method=method, headers=hdr)
        return urllib.request.urlopen(r, timeout=120)

    def existe(self, key):
        try:
            self._req("HEAD", key)
            return True
        except urllib.error.HTTPError as e:
            if e.code == 404:
                return False
            raise

    def put(self, key, body, ctype="application/octet-stream"):
        self._req("PUT", key, body, ctype).read()


def publish(a):
    num, arqs, texto, sig = build(Path(a.out))
    if a.dry_run:
        print("[dry-run] nada enviado")
        return
    if not CFG_FILE.exists():
        sys.exit(f"falta {CFG_FILE} com account_id, bucket, access_key_id, secret_access_key (docs/UPDATE.md)")
    r2 = R2(json.loads(CFG_FILE.read_text()))
    novos = 0
    for rel, p, tam, h in arqs:
        if not r2.existe("blobs/" + h):
            r2.put("blobs/" + h, p.read_bytes())
            for suf, d in partes(p, tam):
                r2.put("blobs/" + h + suf, d)
            novos += 1
            print("  enviado", rel)
    print(f"blobs: {novos} novos, {len(arqs) - novos} ja estavam no bucket")
    for pref in (f"pkg/{num:04d}", "latest"):  # latest por ultimo: so aponta para o pacote depois de completo
        r2.put(pref + "/manifest.txt", texto, "text/plain")
        r2.put(pref + "/manifest.sig", (sig + "\n").encode(), "text/plain")
    print(f"publicado pacote #{num:04d} (latest atualizado)")


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--sdroot", help="pasta do pacote (padrao out/sdroot)")
    sp = ap.add_subparsers(dest="cmd", required=True)
    sp.add_parser("keygen").set_defaults(f=keygen)
    b = sp.add_parser("build"); b.add_argument("--out", default=str(ROOT / "out" / "pkg")); b.set_defaults(f=lambda a: build(Path(a.out)))
    v = sp.add_parser("verify"); v.add_argument("dir"); v.set_defaults(f=lambda a: verify(a.dir))
    x = sp.add_parser("export"); x.add_argument("--out", default=str(ROOT / "out" / "pkg")); x.add_argument("--www", required=True); x.add_argument("--keep", type=int, default=2); x.set_defaults(f=export_local)
    p = sp.add_parser("publish"); p.add_argument("--out", default=str(ROOT / "out" / "pkg")); p.add_argument("--dry-run", action="store_true"); p.set_defaults(f=publish)
    a = ap.parse_args()
    if a.sdroot:
        SDROOT = Path(a.sdroot)
    a.f(a)
