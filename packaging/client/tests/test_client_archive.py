"""Tests of packaging/client/test-archive.py: `python3 -m unittest discover -s packaging/client/tests`
(clients/scripts/check.sh). No network, no cargo, no program: a small folder in an archive's shape."""

import hashlib
import importlib.util
import re
import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

CLIENT = Path(__file__).resolve().parent.parent

spec = importlib.util.spec_from_file_location("client_archive", CLIENT / "test-archive.py")
script = importlib.util.module_from_spec(spec)
spec.loader.exec_module(script)

LINUX, WINDOWS = script.LINUX, script.WINDOWS


def elf(*libraries, more=b""):
    """An ELF program for x86_64 that needs `libraries`: a segment of the whole file, its table."""
    strings = b"\0" + b"".join(name.encode() + b"\0" for name in libraries)
    at, tags = 1, []
    for name in libraries:
        tags.append((1, at))
        at += len(name) + 1
    table = 64 + 2 * 56 + len(strings)
    tags += [(5, 64 + 2 * 56), (0, 0)]
    head = b"\x7fELF\x02\x01" + bytes(12) + struct.pack("<H", 62) + bytes(12) + struct.pack("<Q", 64)
    head += bytes(14) + struct.pack("<HH", 56, 2) + bytes(6)
    size = table + 16 * len(tags)
    segments = struct.pack("<IIQQQQQQ", 1, 4, 0, 0, 0, size, size, 1)
    segments += struct.pack("<IIQQQQQQ", 2, 4, table, table, table, 16 * len(tags), 16 * len(tags), 1)
    return head + segments + strings + b"".join(struct.pack("<qQ", *tag) for tag in tags) + more


def pe(*libraries):
    """A Windows program for x86_64 that imports `libraries`: one section, at 0x1000."""
    start = 64 + 24 + 240 + 40
    names, rows, at = b"", b"", 0x1000 + 20 * (len(libraries) + 1)
    for name in libraries:
        rows += struct.pack("<IIIII", 0, 0, 0, at, 0)
        names += name.encode() + b"\0"
        at += len(name) + 1
    data = rows + bytes(20) + names
    head = b"MZ" + bytes(58) + struct.pack("<I", 64) + b"PE\0\0\x64\x86" + struct.pack("<H", 1) + bytes(12)
    head += struct.pack("<HH", 240, 0) + bytes(120) + struct.pack("<II", 0x1000, len(data)) + bytes(112)
    return head + b".idata\0\0" + struct.pack("<IIII", len(data), 0x1000, len(data), start) + bytes(16) + data


# What the archive's texts say of the licence, and the licences' own.
UNDER = f"It is {script.server.UNDER[0]} Its {script.server.UNDER[1]}\n".encode()
LICENCES = {
    "LICENSE-GPL-3.txt": (CLIENT.parent / "licences/gpl-3.0.txt").read_bytes(),
    "LICENSE-GPL-2.txt": (CLIENT.parents[1] / "LICENSE").read_bytes(),
}


def good(target):
    """The files of an archive with nothing wrong."""
    source = f"HoMMage client 1.2.3 for {target}\n\n    {'a' * 40}\n".encode() + UNDER
    windows, program = target == WINDOWS, script.TARGETS[target][1]
    listed = "".join(f"file {name}\n" for name in sorted([*script.FILES, program]))
    return {name: b"a text\n" for name in script.FILES} | LICENCES | {
        "FILES.txt": f"{script.FORM}\nversion 1.2.3\ntarget {target}\nprogram {program}\n{listed}".encode(),
        program: pe("KERNEL32.dll", "msvcrt.dll") if windows else elf("libc.so.6", more=b"GLIBC_2.30\0"),
        "SOURCE.txt": source, "NOTICES.txt": UNDER + b"n" * 10_000,
        "README.txt": b"YOU NEED THE GAME, not affiliated, unknown publisher\n" + UNDER}  # fmt: skip


def pack(work, files, target=LINUX):
    """The archive packaging/write-archive.py makes of `files`."""
    folder = work / f"hommage-client-1.2.3-{target}"
    for name, data in files.items():
        (folder / name).parent.mkdir(parents=True, exist_ok=True)
        (folder / name).write_bytes(data)
    kind, program = script.TARGETS[target]
    archive = work / f"{folder.name}.{kind}"
    subprocess.run((sys.executable, CLIENT.parent / "write-archive.py", folder, archive, "--mtime", "1700000000",
                    "--program", program), check=True)  # fmt: skip
    return archive


class Archives(unittest.TestCase):
    def setUp(self):
        held = tempfile.TemporaryDirectory()
        self.addCleanup(held.cleanup)
        self.work = Path(held.name)

    def test_a_good_archive_passes(self):
        for target in (LINUX, WINDOWS):
            self.assertEqual(script.check(pack(self.work / target, good(target), target)), [])

    def test_the_program_asks_for_the_same_files(self):
        """`hommage check` calls a package whole by its own list: this one's `data/`."""
        source = (CLIENT.parents[1] / "clients/crates/h3-battle-client/src/assets.rs").read_text()
        block = source.split("pub const FILES:", 1)[1].split("];", 1)[0]
        named = re.findall(r'"([^"]+)"', block)
        self.assertEqual(sorted(named), sorted(n.removeprefix("data/") for n in script.FILES if n.startswith("data/")))

    def test_the_program_reads_the_list_and_keeps_the_player_s_files(self):
        """The program knows a package by the list's first line (`package.rs`), and no package has a
        file of a name that is the player's in an install (`folder.rs`)."""
        crate = CLIENT.parents[1] / "clients/crates/h3-battle-client/src"
        self.assertIn(f'"{script.FORM}"', (crate / "package.rs").read_text())
        source = (crate / "folder.rs").read_text()
        block = source.split("pub const PLAYERS:", 1)[1].split("];", 1)[0]
        players = set(re.findall(r'"([^"]+)"', block))
        for name in re.findall(r"\b[A-Z]{4,}\b", block.split("=", 1)[1]):
            of = {"REMEMBERED": "install.rs", "INSTALLS": "package.rs", "CLOSED": "package.rs"}.get(name, "folder.rs")
            players.add(re.search(rf'const {name}: &str = "([^"]+)"', (crate / of).read_text())[1])
        self.assertLessEqual({"settings.toml", "keys.toml", "scores.toml", "install.txt"}, players)
        tops = {name.split("/")[0].lower() for name in script.FILES} | {program for _, program in script.TARGETS.values()}
        self.assertEqual(tops & {*players, "saves", "game"}, set())

    def test_the_libraries_are_read(self):
        self.assertEqual(script.elf_needs(elf("libc.so.6", "libm.so.6")), ["libc.so.6", "libm.so.6"])
        self.assertEqual(script.pe_needs(pe("KERNEL32.dll", "ole32.dll")), ["KERNEL32.dll", "ole32.dll"])

    def test_one_thing_wrong_is_named(self):
        program = good(LINUX)["hommage"]
        cases = {
            "original-data/install/x.txt: not expected": {"original-data/install/x.txt": b"x"},
            "H3sprite.lod: not expected": {"H3sprite.lod": b"x"},
            "data/packs/sod/x.h3m: not expected": {"data/packs/sod/x.h3m": b"x"},
            "data/clients/layouts/frame.565: not expected": {"data/clients/layouts/frame.565": b"x"},
            "data/clients/map/town/thieves.toml: not expected": {"data/clients/map/town/thieves.toml": b"x"},
            "accounts.txt: not expected": {"accounts.txt": b"x"},
            "h3-view: not expected": {"h3-view": b"x"},
            "data/clients/text/en.json: not a text": {"data/clients/text/en.json": b"\x89PNG\xff"},
            "data/clients/layouts/shell.toml: missing": {"data/clients/layouts/shell.toml": None},
            "hommage: a path of the machine": {"hommage": program + b"/home/somebody/homm3/src"},
            "hommage: holds '/build/here'": {"hommage": program + b"/build/here"},
            "hommage: not a Linux program": {"hommage": pe()},
            "hommage: asks for glibc 2.39": {"hommage": program + b"GLIBC_2.4\0GLIBC_2.39\0"},
            "hommage: needs libSDL3.so.0": {"hommage": elf("libc.so.6", "libSDL3.so.0")},
            "README.txt: a text with NUL or carriage returns": {"README.txt": good(LINUX)["README.txt"] + b"\r\n"},
            "README.txt: does not say 'unknown publisher'": {"README.txt": b"YOU NEED THE GAME, not affiliated\n" + UNDER},
            "SOURCE.txt: built from a changed checkout": {
                "SOURCE.txt": good(LINUX)["SOURCE.txt"] + b"LOCAL CHANGES\n"},
            "SOURCE.txt: does not name this version": {"SOURCE.txt": b"somewhere\n" + UNDER},
            "NOTICES.txt: too short": {"NOTICES.txt": UNDER},
            "FILES.txt: missing": {"FILES.txt": None},
            "FILES.txt: does not name this version": {
                "FILES.txt": good(LINUX)["FILES.txt"].replace(b"file LICENSE-GPL-2.txt\n", b"")},
            "LICENSE-GPL-3.txt: missing": {"LICENSE-GPL-3.txt": None},
            "README.txt: says 'version 2 or later' of a program": {
                "README.txt": good(LINUX)["README.txt"] + b"under the GPL, version 2 or later"},
        }  # fmt: skip
        for i, (wrong, change) in enumerate(cases.items()):
            files = {name: data for name, data in (good(LINUX) | change).items() if data is not None}
            found = script.check(pack(self.work / str(i), files), forbidden=["/build/here"])
            # A file in a folder of its own brings the folder.
            found = [why for why in found if not why.startswith("original-data")] or found[-1:]
            self.assertEqual(len(found), 1, found)
            self.assertTrue(found[0].startswith(wrong), found)

    def test_windows_program_brings_no_library_of_its_own(self):
        archive = pack(self.work, good(WINDOWS) | {"hommage.exe": pe("KERNEL32.dll", "libstdc++-6.dll")}, WINDOWS)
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
