#!/usr/bin/env python3
"""Verificador independente de FAT32 (para conferir o que o File Commander gravou).

    python scripts/fat-check.py out/sd.img [--dates]   (--dates mostra a data de cada arquivo)

Confere: BPB, cópias da FAT iguais, todas as correntes terminam e ficam dentro do volume,
nenhum cluster em dois arquivos, tamanhos coerentes com as correntes, '.' e '..' das pastas,
nenhum cluster alocado "perdido" (sem dono) e contagem de livres igual ao FSInfo.
Nomes: entradas VFAT completas e com checksum certo, apelidos 8.3 unicos por pasta e nomes unicos
(IGUAIS: a caixa conta, como no LeanOS). O nome de um arquivo e o nome longo ou o curto com a caixa
dos flags NT.
Sai com código 1 se achar problema.
"""
import struct
import sys


SHOW_DATES = "--dates" in sys.argv


def u16(b, o): return struct.unpack_from("<H", b, o)[0]
def u32(b, o): return struct.unpack_from("<I", b, o)[0]


def lfn_checksum(short):
    s = 0
    for b in short:
        s = (((s & 1) << 7) + (s >> 1) + b) & 0xFF
    return s


def entry_name(e, lfn, problems, where):
    """Nome do arquivo: o longo (se o grupo VFAT esta completo e bate o checksum) ou o curto com flags NT."""
    short = bytes(e[:11])
    base = e[0:8].decode("latin1").rstrip()
    ext = e[8:11].decode("latin1").rstrip()
    if e[12] & 0x08:
        base = base.lower()
    if e[12] & 0x10:
        ext = ext.lower()
    short_name = base + ("." + ext if ext else "")
    if not lfn:
        return short_name
    # lfn: lista de entradas VFAT na ordem fisica (a de ordem mais alta primeiro)
    ords = [x[0] & 0x1F for x in lfn]
    count = len(lfn)
    if not (lfn[0][0] & 0x40) or ords != list(range(count, 0, -1)):
        problems.append(f"{where}: grupo VFAT fora de ordem ({ords})")
        return short_name
    if any(x[13] != lfn_checksum(short) for x in lfn):
        problems.append(f"{where}: checksum VFAT nao bate com o apelido {short_name}")
        return short_name
    units = []
    for x in reversed(lfn):
        for off in (1, 3, 5, 7, 9, 14, 16, 18, 20, 22, 24, 28, 30):
            units.append(u16(x, off))
    if 0 in units:
        units = units[:units.index(0)]
    return b"".join(struct.pack("<H", u) for u in units).decode("utf-16-le", errors="replace")


def main(path):
    img = open(path, "rb").read()
    part = 0
    if img[82:87] != b"FAT32":
        for i in range(4):
            e = 446 + i * 16
            if img[e + 4] in (0x0B, 0x0C):
                part = u32(img, e + 8) * 512
                break
        else:
            print("FALHA: nenhuma particao FAT32")
            return 1
    bpb = img[part:part + 512]
    spc, reserved, nfats = bpb[13], u16(bpb, 14), bpb[16]
    fat_size, root = u32(bpb, 36), u32(bpb, 44)
    total_sectors = u32(bpb, 32) or u16(bpb, 19)
    fsinfo = u16(bpb, 48)
    fat_off = part + reserved * 512
    data_off = fat_off + nfats * fat_size * 512
    cb = spc * 512
    total_clusters = (total_sectors - reserved - nfats * fat_size) // spc
    problems = []

    fats = [img[fat_off + i * fat_size * 512: fat_off + (i + 1) * fat_size * 512] for i in range(nfats)]
    for i in range(1, nfats):
        if fats[i] != fats[0]:
            problems.append(f"FAT {i} diferente da FAT 0")
    fat = fats[0]

    def entry(c): return u32(fat, c * 4) & 0x0FFFFFFF

    def chain(first, what):
        out, c = [], first
        while True:
            if not 2 <= c < total_clusters + 2:
                problems.append(f"{what}: cluster {c} fora do volume")
                return out
            out.append(c)
            if len(out) > total_clusters:
                problems.append(f"{what}: corrente em laco")
                return out
            n = entry(c)
            if n >= 0x0FFFFFF8:
                return out
            if n == 0:
                problems.append(f"{what}: corrente cai em cluster livre ({c} -> 0)")
                return out
            c = n

    def cluster_data(c): return img[data_off + (c - 2) * cb: data_off + (c - 1) * cb]

    owner = {}

    def claim(cl, what):
        for c in cl:
            if c in owner:
                problems.append(f"cluster {c} usado por '{owner[c]}' e '{what}'")
            owner[c] = what

    claim(chain(root, "/"), "/")
    files = dirs = 0

    def walk(dir_cluster, path, parent_cluster):
        nonlocal files, dirs
        raw = b"".join(cluster_data(c) for c in chain(dir_cluster, path))
        seen = set()
        aliases = set()
        lfn = []
        for i in range(0, len(raw), 32):
            e = raw[i:i + 32]
            if e[0] == 0x00:
                break
            if e[0] == 0xE5:
                lfn = []
                continue
            if e[11] & 0x3F == 0x0F:
                lfn.append(e)
                continue
            group, lfn = lfn, []
            if e[11] & 0x08:
                continue
            raw_short = e[0:8].decode("latin1").rstrip() + ("." + e[8:11].decode("latin1").rstrip() if e[8:11].strip() else "")
            name = entry_name(e, group, problems, f"{path}/{raw_short}")
            alias = bytes(e[:11])
            if alias in aliases and raw_short not in (".", ".."):
                problems.append(f"{path}: apelido 8.3 repetido {raw_short}")
            aliases.add(alias)
            first = (u16(e, 20) << 16) | u16(e, 26)
            size = u32(e, 28)
            full = path.rstrip("/") + "/" + name
            if SHOW_DATES:
                d, t = u16(e, 24), u16(e, 22)
                print(f"DATA {full} {1980 + (d >> 9):04d}-{(d >> 5) & 15:02d}-{d & 31:02d} {t >> 11:02d}:{(t >> 5) & 63:02d}")
            if name in (".", ".."):
                want = dir_cluster if name == "." else (0 if parent_cluster == root else parent_cluster)
                if first != want:
                    problems.append(f"{path}: '{name}' aponta para {first}, esperado {want}")
                continue
            if name in seen:
                problems.append(f"{path}: nome repetido {name}")
            seen.add(name)
            if e[11] & 0x10:
                dirs += 1
                if first < 2:
                    problems.append(f"{full}: pasta sem cluster")
                    continue
                claim(chain(first, full), full)
                walk(first, full, dir_cluster)
            else:
                files += 1
                if size == 0:
                    if first != 0:
                        problems.append(f"{full}: tamanho 0 mas tem cluster {first}")
                    continue
                if first < 2:
                    problems.append(f"{full}: tamanho {size} mas sem cluster")
                    continue
                cl = chain(first, full)
                claim(cl, full)
                need = -(-size // cb)
                if len(cl) != need:
                    problems.append(f"{full}: tamanho {size} pede {need} clusters, corrente tem {len(cl)}")

    walk(root, "/", root)

    used = {c for c in range(2, total_clusters + 2) if entry(c) != 0}
    lost = used - set(owner)
    if lost:
        problems.append(f"{len(lost)} cluster(s) alocados sem dono (perdidos), ex.: {sorted(lost)[:5]}")
    free = total_clusters - len(used)
    if fsinfo:
        fi = img[part + fsinfo * 512: part + fsinfo * 512 + 512]
        if u32(fi, 0) == 0x41615252:
            fi_free = u32(fi, 488)
            if fi_free != 0xFFFFFFFF and fi_free != free:
                problems.append(f"FSInfo diz {fi_free} clusters livres, a FAT tem {free}")
    print(f"{files} arquivo(s), {dirs} pasta(s), {len(used)} clusters usados, {free} livres")
    for p in problems:
        print("PROBLEMA:", p)
    print("FAT32 ok" if not problems else f"{len(problems)} problema(s)")
    return 1 if problems else 0


if __name__ == "__main__":
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    sys.exit(main(args[0] if args else "out/sd.img"))
