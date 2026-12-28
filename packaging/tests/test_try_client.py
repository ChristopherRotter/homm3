"""Tests of packaging/try-client.py: a trial that would pass whatever the program does tries nothing.
The program here is a few lines of shell in an archive's shape."""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

PACKAGING = Path(__file__).resolve().parents[1]
COMMIT = "c" * 40

# What h3-client answers without a screen and without the game.
CLIENT = f"""#!/bin/sh
here=${{0%/*}}
refuse() {{ echo "h3-client $1: $2: no installation of Heroes III Complete (Heroes3.exe: not found)" >&2; exit 1; }}
case "$1" in
    version | --version) echo "h3-client 0.1.0 (commit {COMMIT}, protocol 1)" ;;
    --help) echo "usage: h3-client [<command> [options]]" ;;
    check) echo "the program's own files are whole ($here/data/clients)" ;;
    install) refuse install "${{2:-$H3_INSTALL}}" ;;
    '') refuse start "$H3_INSTALL" ;;
    *) echo "h3-client: unknown command \\`$1\\`" >&2; exit 2 ;;
esac
"""


@unittest.skipIf(sys.platform == "win32", "the stand-in is a shell's script")
class TryClient(unittest.TestCase):
    def setUp(self):
        held = tempfile.TemporaryDirectory()
        self.addCleanup(held.cleanup)
        self.work = Path(held.name)

    def attempt(self, program):
        folder = self.work / "homm3-client-0.1.0-x86_64-unknown-linux-gnu"
        (folder / "data/clients").mkdir(parents=True, exist_ok=True)
        (folder / "data/clients/a.toml").write_text("")
        (folder / "SOURCE.txt").write_text(f"homm3 client\n\n  {COMMIT}\n")
        (folder / "h3-client").write_text(program)
        archive = self.work / f"{folder.name}.tar.gz"
        subprocess.run((sys.executable, PACKAGING / "write-archive.py", folder, archive, "--mtime", "1700000000",
                        "--program", "h3-client"), check=True)  # fmt: skip
        run = subprocess.run((sys.executable, PACKAGING / "try-client.py", archive), capture_output=True, text=True)
        return run.returncode, [line.split(": ", 2)[-1] for line in run.stderr.splitlines()]

    def test_a_client_as_it_should_be(self):
        self.assertEqual(self.attempt(CLIENT), (0, []))

    def test_one_thing_wrong_is_named(self):
        cases = {
            "h3-client version: exit 127": ("version | ", "version) exit 127 ;; "),
            "h3-client --version: exit 0, not 0 with 'cccc": (f"commit {COMMIT}", f"commit {'d' * 40}"),
            "h3-client check: exit 0, not 0 with '": ("($here/data", "(/home/somebody/homm3"),
            "h3-client: exit 0, not 1": ("'') refuse", "'') true"),
            # The machine's own game: found in spite of the one named.
            "h3-client install: exit 0, not 1": ("install) refuse install", "install) echo /games/heroes3"),
            "written, changed or removed by the program (1): elsewhere/settings.toml": (
                "check) ", "check) : > settings.toml; "),
            "written, changed or removed by the program (1): un pâcked/homm3-client-0.1.0-x86_64-unknown-linux-gnu/"
            "data/clients/a.toml": ("check) ", "check) echo x >> $here/data/clients/a.toml; "),
        }  # fmt: skip
        for wrong, (old, new) in cases.items():
            self.assertIn(old, CLIENT)
            code, said = self.attempt(CLIENT.replace(old, new))
            self.assertEqual(code, 1)
            self.assertTrue(said[0].startswith(wrong), said)
            # And nothing else is.
            self.assertEqual({line.split(": ")[0] for line in said}, {wrong.split(": ")[0]})

    def test_the_archive_is_the_one_its_sum_names(self):
        self.attempt(CLIENT)
        next(self.work.glob("*.sha256")).write_text("0" * 64 + "  other\n")
        run = subprocess.run((sys.executable, PACKAGING / "try-client.py", next(self.work.glob("*.gz"))),
                             capture_output=True, text=True)  # fmt: skip
        self.assertEqual(run.returncode, 1)
        self.assertIn("not what its .sha256 says", run.stderr)


if __name__ == "__main__":
    unittest.main()
