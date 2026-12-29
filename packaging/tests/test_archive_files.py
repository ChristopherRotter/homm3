"""Tests of packaging/archive_files.py, on a small git checkout of its own.

python3 -m unittest discover --start-directory packaging/tests
"""

import contextlib
import io
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "packaging"))

import archive_files  # noqa: E402


class Files(unittest.TestCase):
    def setUp(self):
        """A checkout with this one's files that an archive takes or leaves out, all empty."""
        held = tempfile.TemporaryDirectory()
        self.addCleanup(held.cleanup)
        self.root = Path(held.name) / "checkout"
        self.root.mkdir()
        self.git("init", "--quiet")
        for file in archive_files.tracked(ROOT):
            if file.startswith(
                tuple(archive_files.TAKEN["server"] | archive_files.TAKEN["client"])
            ):
                self.write(file)
        self.git("add", "--all")

    def git(self, *arguments):
        subprocess.run(["git", "-C", self.root, *arguments], check=True)

    def write(self, file):
        path = self.root / file
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("")

    def run_it(self, *arguments):
        """What it says, or stops with."""
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            try:
                archive_files.main([str(argument) for argument in arguments], self.root)
            except SystemExit as stopped:
                return str(stopped.code)
        return said.getvalue()

    def test_every_file_here_is_decided(self):
        self.assertIn("every file an archive takes is decided", self.run_it("--check"))

    def test_a_new_file_is_named_until_it_is_decided(self):
        news = {
            "packs/sod/sounds.toml": ("server", "client"),
            "packs/synthetic/sounds.toml": ("server",),
            "packs/another/core.toml": ("server",),
            "packaging/server/notes.txt": ("server",),
            "clients/text/de.json": ("client",),
            "clients/map/layouts/hero.toml": ("client",),
        }
        for file, programs in news.items():
            with self.subTest(file):
                # Somebody's own file is no archive's.
                self.write(file)
                self.assertIn("is decided", self.run_it("--check"))
                self.git("add", file)
                said = self.run_it("--check").splitlines()
                self.assertEqual(len(said), len(programs), said)
                for line, program in zip(said, programs, strict=True):
                    self.assertTrue(
                        line.startswith(f"archive_files: {file}: new to the {program}'s")
                    )
                    self.assertIn(archive_files.LISTED[program], line)
                    self.assertIn("LEFT_OUT in packaging/archive_files.py", line)
                # Nor is an archive packed with it.
                folder = self.root.parent / "packed"
                self.assertIn(file, self.run_it(programs[0], folder))
                self.assertFalse(folder.exists())
                self.git("rm", "--quiet", "--force", file)

    def test_what_the_lists_name_in_vain_is_named(self):
        self.git("rm", "--quiet", "--force", "packs/base/towns.toml", "clients/map/town/ab.toml")
        self.git(
            "rm",
            "--quiet",
            "--force",
            "packs/sod/rmg-presets.toml",
            "packs/synthetic/rmg-presets.toml",
            "packs/sod/rmg-look.toml",
            "packs/synthetic/rmg-look.toml",
        )
        self.git("rm", "--quiet", "--force", "packaging/server/server.toml")
        said = self.run_it("--check")
        for place in ("server.toml", "data/packs/base/towns.toml", "data/clients/map/town/ab.toml"):
            self.assertIn(f"{place}: the ", said)
        self.assertIn("clients/map/town/ab.toml: in TAKEN", said)
        self.assertIn("packs/*/rmg-presets.toml: in LEFT_OUT", said)
        self.assertIn("packs/*/rmg-look.toml: in LEFT_OUT", said)

    def test_the_copy(self):
        self.write("packs/sod/own-map.h3m")
        for arguments, unit in (
            (["server"], True),
            (["server", "--windows"], False),
            (["client"], False),
        ):
            with tempfile.TemporaryDirectory() as folder:
                self.assertEqual(self.run_it(arguments[0], folder, *arguments[1:]), "")
                held = {
                    p.relative_to(folder).as_posix() for p in Path(folder).rglob("*") if p.is_file()
                }
            self.assertEqual("hommage-server.service" in held, unit)
            self.assertFalse([name for name in held if name.endswith(".h3m")])
            if arguments == ["client"]:
                self.assertEqual(held, archive_files.expected("client")[1])
                self.assertFalse([name for name in held if "rmg-presets" in name or "rmg-look" in name])
            else:
                self.assertLessEqual(
                    {"server.toml", "scenarios/field.toml", "packs/README.md"}, held
                )
                self.assertIn("packs/sod/rmg-presets.toml", held)
                self.assertIn("packs/sod/rmg-look.toml", held)

    def test_a_command_line_that_is_none(self):
        for arguments in ([], ["server"], ["--check", "server", "folder"]):
            with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
                archive_files.main(arguments, self.root)


if __name__ == "__main__":
    unittest.main()
