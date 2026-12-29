"""A test of packaging/client/build-client.sh: what the build's container gets to see. Stand-ins
answer for cargo, rustc and the container engine; nothing is built."""

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

CLIENT = Path(__file__).resolve().parent.parent
TARGET = "x86_64-unknown-linux-gnu"


class Container(unittest.TestCase):
    def setUp(self):
        held = tempfile.TemporaryDirectory()
        self.addCleanup(held.cleanup)
        self.work = Path(held.name).resolve()
        self.root = self.work / "source/hommage"
        shutil.copytree(CLIENT, self.root / "packaging/client", ignore=shutil.ignore_patterns("tests", "__pycache__"))
        (self.root / "clients").mkdir()
        (self.work / f"sysroot/lib/rustlib/{TARGET}/lib").mkdir(parents=True)
        self.said = self.work / "run.txt"
        for name, does in {
            "cargo": "exit 0",
            "rustc": f"echo '{self.work}/sysroot'",
            "engine": f"[ \"$1\" != run ] || printf '%s\\n' \"$@\" > '{self.said}'",
        }.items():
            tool = self.work / "bin" / name
            tool.parent.mkdir(exist_ok=True)
            tool.write_text(f"#!/bin/sh\n{does}\n")
            tool.chmod(0o755)

    def volumes(self):
        """What the build's container is started with, besides where it writes."""
        env = {"PATH": f"{self.work}/bin:{os.environ['PATH']}", "HOME": str(self.work / "home"), "CONTAINER_ENGINE": "engine"}
        subprocess.run((self.root / "packaging/client/build-client.sh", TARGET, "--container"),
                       env=env, check=True, capture_output=True)  # fmt: skip
        words = self.said.read_text().splitlines()
        self.assertEqual(words[words.index("--network") + 1], "none")
        return [words[i + 1] for i, word in enumerate(words) if word == "--volume"]

    def test_a_source_archive_builds_in_the_container(self):
        """Its crates lie beside the checkout, where the container sees nothing by itself."""
        above = self.work / "source"
        self.assertFalse([v for v in self.volumes() if v.startswith((f"{above}/crates", f"{above}/.cargo"))])
        script = (CLIENT.parent / "release/source-archive.sh").read_text()
        config = script.split("<<'CONFIG'\n", 1)[1].split("CONFIG\n", 1)[0]
        (above / "crates").mkdir()
        (above / ".cargo").mkdir()
        (above / ".cargo/config.toml").write_text(config)
        for path in (above / "crates", above / ".cargo"):
            self.assertIn(f"{path}:{path}:ro", self.volumes())


if __name__ == "__main__":
    unittest.main()
