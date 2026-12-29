"""Tests of packaging/write-archive.py and packaging/test-archive.py: `python3 -m unittest discover
-s packaging/tests`. No network, no cargo, no program: a small folder in an archive's shape."""

import hashlib
import importlib.util
import os
import re
import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

PACKAGING = Path(__file__).resolve().parent.parent

spec = importlib.util.spec_from_file_location("test_archive_script", PACKAGING / "test-archive.py")
script = importlib.util.module_from_spec(spec)
spec.loader.exec_module(script)

LINUX = "x86_64-unknown-linux-musl"
WINDOWS = "x86_64-pc-windows-gnu"
CONFIG = b'[server]\nbind = "127.0.0.1:1"\n[content]\npacks = "packs"\n'
# The least static ELF and PE headers.
ELF = b"\x7fELF\x02\x01" + bytes(12) + struct.pack("<H", 62) + bytes(44)
PE = b"MZ" + bytes(58) + struct.pack("<I", 64) + b"PE\0\0\x64\x86" + bytes(8)

# What the archive's texts say of the licence, and the licences' own.
UNDER = f"It is {script.UNDER[0]} Its {script.UNDER[1]}\n".encode()
LICENCES = {
    "LICENSE-GPL-3.txt": (PACKAGING / "licences/gpl-3.0.txt").read_bytes(),
    "LICENSE-GPL-2.txt": (PACKAGING.parent / "LICENSE").read_bytes(),
}


def good(target):
    """The files of an archive with nothing wrong."""
    source = f"HoMMage server 1.2.3 for {target}\n\n    {'a' * 40}\n".encode() + UNDER
    program = {"hommage-server": ELF, "hommage-server.service": b"[Unit]\n"} if target == LINUX else {"hommage-server.exe": PE}
    return {name: b"a text\n" for name in script.REQUIRED} | program | LICENCES | {
        "SOURCE.txt": source, "NOTICES.txt": UNDER + b"n" * 10_000, "README.md": UNDER,
        "server.toml": CONFIG, "example.toml": CONFIG}  # fmt: skip


def pack(work, files, target=LINUX, names=sorted):
    """The archive write-archive.py makes of `files`, put on the disk in the order `names` gives."""
    folder = work / f"hommage-server-1.2.3-{target}"
    for name in names(files):
        (folder / name).parent.mkdir(parents=True, exist_ok=True)
        (folder / name).write_bytes(files[name])
    archive = work / (folder.name + (".zip" if target == WINDOWS else ".tar.gz"))
    program = "hommage-server.exe" if target == WINDOWS else "hommage-server"
    subprocess.run((sys.executable, PACKAGING / "write-archive.py", folder, archive, "--mtime", "1700000000",
                    "--program", program), check=True)  # fmt: skip
    return archive


class Operator(unittest.TestCase):
    def test_what_an_operator_reads_names_nothing_internal(self):
        """The archive's page and files are read by people who never saw the repository: no epic, no
        decision, no question or quirk of it by its number."""
        crate = PACKAGING.parent / "crates/h3-server"
        server = PACKAGING / "server"
        files = [crate / "README.md", crate / "server.example.toml", *server.glob("**/*.*")]
        self.assertGreater(len(files), 5)
        internal = re.compile(r"\b(?:E\d\d|ADR-?\d+|M\d T\d\w*|[A-Z]{2,4}-(?:Q|QUIRK-|STUB-)\d+)\b")
        for file in files:
            self.assertEqual(internal.findall(file.read_text(encoding="utf-8")), [], file)

    def test_the_operator_is_asked_for_what_a_server_needs(self):
        """The lines of server.toml that a stranger must change are marked, and nothing else is."""
        lines = (PACKAGING / "server/server.toml").read_text(encoding="utf-8").splitlines()
        asked = []
        for at, line in enumerate(lines):
            if line.startswith("#") and "TO DO" in line and at > 5:
                setting = next(line for line in lines[at:] if re.match(r"(# )?\w+ = ", line))
                asked.append(setting.removeprefix("# ").split(" = ")[0])
        self.assertEqual(asked, ["bind", "public_url", "data", "name"])


class Archives(unittest.TestCase):
    def setUp(self):
        held = tempfile.TemporaryDirectory()
        self.addCleanup(held.cleanup)
        self.work = Path(held.name)

    def test_a_good_archive_passes_and_its_bytes_depend_on_its_content_alone(self):
        for target in (LINUX, WINDOWS):
            made = []
            for i, names in enumerate((sorted, lambda files: sorted(files, reverse=True))):
                work = self.work / f"{target}-{i}"
                archive = pack(work, good(target), target, names)
                self.assertEqual(script.check(archive), [])
                made.append(archive.read_bytes())
                # Other times and modes on the disk, the same archive.
                for path in work.rglob("*"):
                    os.utime(path, (i, i))
                    path.chmod(0o700)
                self.assertEqual(pack(work, {}, target).read_bytes(), made[-1])
            self.assertEqual(made[0], made[1])

    def test_one_thing_wrong_is_named(self):
        cases = {
            "original-data/install/Maps/x.txt: not expected": {"original-data/install/Maps/x.txt": b"x"},
            "packs/sod/x.h3m: not expected": {"packs/sod/x.h3m": b"x"},
            "Sprites.lod: not expected": {"Sprites.lod": b"x"},
            "web/menu.pcx: not expected": {"web/menu.pcx": b"x"},
            "data/server.key: not expected": {"data/server.key": b"x"},
            "scenarios/field.toml: missing": {"scenarios/field.toml": None},
            "hommage-server: a path of the machine": {"hommage-server": ELF + b"/home/somebody/homm3/src"},
            "hommage-server: holds '/build/here'": {"hommage-server": ELF + b"/build/here"},
            "README.md: a text with NUL or carriage returns": {"README.md": UNDER + b"\r\n"},
            "hommage-server: not a Linux program": {"hommage-server": PE},
            "server.toml: it does not listen on this machine alone": {
                "server.toml": CONFIG.replace(b"127.0.0.1", b"0.0.0.0")},
            "server.toml: its scenario scenarios/no.toml is not in the archive": {
                "server.toml": CONFIG + b'[[offer]]\nid = "a"\nscenario = "scenarios/no.toml"\n'},
            "SOURCE.txt: built from a changed checkout": {
                "SOURCE.txt": good(LINUX)["SOURCE.txt"] + b"LOCAL CHANGES\n"},
            "SOURCE.txt: does not name this version": {"SOURCE.txt": b"somewhere\n" + UNDER},
            "NOTICES.txt: too short": {"NOTICES.txt": UNDER},
            "LICENSE-GPL-3.txt: not the licence's text": {"LICENSE-GPL-3.txt": LICENCES["LICENSE-GPL-2.txt"]},
            "LICENSE-GPL-2.txt: not the licence's text": {"LICENSE-GPL-2.txt": LICENCES["LICENSE-GPL-2.txt"] + b"\n"},
            "LICENSE: not expected": {"LICENSE": LICENCES["LICENSE-GPL-2.txt"]},
            "README.md: does not say 'free software under": {
                "README.md": UNDER.replace(b"version 3", b"version 2")},
            "SOURCE.txt: does not say 'own source is under": {
                "SOURCE.txt": good(LINUX)["SOURCE.txt"].replace(b"any later", b"no later")},
            "NOTICES.txt: says 'version 2 or later' of a program": {
                "NOTICES.txt": good(LINUX)["NOTICES.txt"] + b"\nunder the GPL, version 2\nor later"},
        }  # fmt: skip
        for i, (wrong, change) in enumerate(cases.items()):
            files = {name: data for name, data in (good(LINUX) | change).items() if data is not None}
            found = script.check(pack(self.work / str(i), files), forbidden=["/build/here"])
            self.assertEqual(len(found), 1, found)
            self.assertTrue(found[0].startswith(wrong), found)

    def test_a_dynamic_program_is_refused(self):
        # One program header, PT_INTERP, right behind the ELF header.
        header = bytearray(ELF)
        struct.pack_into("<Q", header, 32, 64)
        struct.pack_into("<HH", header, 54, 56, 1)
        archive = pack(self.work, good(LINUX) | {"hommage-server": bytes(header) + struct.pack("<I", 3) + bytes(52)})
        self.assertEqual(len(script.check(archive)), 1)

    def test_a_release_names_itself(self):
        archive = pack(self.work, good(LINUX))
        self.assertEqual(script.check(archive, release=True), ["SOURCE.txt: names no release"])

    def test_a_changed_archive_is_not_what_its_sum_says(self):
        archive = pack(self.work, good(LINUX))
        sums = archive.with_name(archive.name + ".sha256")
        self.assertEqual(sums.read_text(), f"{hashlib.sha256(archive.read_bytes()).hexdigest()}  {archive.name}\n")
        sums.write_text(f"{'0' * 64}  {archive.name}\n")
        self.assertEqual(script.check(archive), [f"{sums.name}: missing, or another file's"])


if __name__ == "__main__":
    unittest.main()
