"""Testes do filtro de licencas do pkg_publish (python -I scripts/test_pkg_publish.py)."""
import os, sys, tempfile, unittest, hashlib
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import pkg_publish as P


class Filtro(unittest.TestCase):
    def test_proibidos(self):
        for rel in ["jcm800.nbn", "cab.nbi", "x/y.NAM", "a/b.wav", "models/nam/x.zip", "pb/rig.txt", "pb/models/mesa.nbn",
                    "rig/ir/cab.nbi", "rig/models/mesa.nbn", "Models/algo.txt", "x/IR/y.bin", "origem.ZIP"]:
            self.assertTrue(P.proibido(rel), rel)

    def test_permitidos(self):
        for rel in ["leanos.img", "bin/rig", "plugins/gain.plg", "rig/rig.txt", "testes/rig/teste.sh", "config.txt", "lib/net", "irmao/x.txt"]:
            self.assertFalse(P.proibido(rel), rel)

    def test_verificacao_do_manifesto_falha(self):
        h = "0" * 64
        P.checar_sem_modelos(f"leanos-pkg 1\narquivo {h} 1 bin/rig\n")  # nao levanta
        for ruim in ["jcm800.nbn", "pb/rig.txt", "rig/ir/cab.nbi"]:
            with self.assertRaises(SystemExit):
                P.checar_sem_modelos(f"leanos-pkg 1\narquivo {h} 1 bin/rig\narquivo {h} 1 {ruim}\n")

    def test_build_exclui_modelos_de_um_cartao_de_mentira(self):
        with tempfile.TemporaryDirectory() as t:
            sd = Path(t) / "sd"
            for rel in ["leanos.img", "bin/rig", "jcm800.nbn", "pb/rig.txt", "rig/ir/cab.nbi", "rig/rig.txt", "x.wav", "carga.sh", "dados/x.txt", "state/a.bin", "start4.elf", "plugins/gain.plg"]:
                (sd / rel).parent.mkdir(parents=True, exist_ok=True)
                (sd / rel).write_bytes(b"x")
            (sd / "pacote.txt").write_text("pacote #0001\ncommit: t\n")
            P.SDROOT = sd
            P.HOME = Path(t) / "home"
            P.KEY_FILE = P.HOME / "pkg-sign.key"
            P.PUB_FILE = Path(t) / "pub"
            P.keygen(None)
            P.build(Path(t) / "out")
            m = (Path(t) / "out" / "manifest.txt").read_text()
            caminhos = [l.split(" ", 3)[3] for l in m.splitlines() if l.startswith("arquivo ")]
            self.assertEqual(sorted(caminhos), ["bin/rig", "leanos.img", "pacote.txt", "plugins/gain.plg"])

    def test_lista_de_permissao_do_sistema(self):
        for rel in ["dados/testes/rig/resultado.txt", "state/rig.bin", "rig/rig.txt", "carga.sh", "autostart", "update.cfg", "start4.elf",
                    "config-linux.txt", "overlays/x.dtbo", "bin/sub/x", "plugins/x.txt", "plugins/.plg", "Leanos.img", "bin", "testes", "bin/x.nbn"]:
            self.assertFalse(P.sistema(rel), rel)
        for rel in ["leanos.img", "leanos-rig.img", "config.txt", "pacote.txt", "leiame.txt", "testes.sh", "bin/rig", "lib/net",
                    "plugins/gain.plg", "testes/lista.txt", "testes/rig/teste.sh"]:
            self.assertTrue(P.sistema(rel), rel)

    def test_manifesto_fora_da_lista_falha_a_publicacao(self):
        h = "0" * 64
        nl = chr(10)
        P.checar_so_sistema("leanos-pkg 1" + nl + f"arquivo {h} 1 bin/rig" + nl)
        for ruim in ["dados/x", "state/y", "rig/rig.txt", "start4.elf"]:
            with self.assertRaises(SystemExit):
                P.checar_so_sistema("leanos-pkg 1" + nl + f"arquivo {h} 1 bin/rig" + nl + f"arquivo {h} 1 {ruim}" + nl)


if __name__ == "__main__":
    unittest.main()
