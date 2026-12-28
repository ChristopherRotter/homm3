"""Tests of packaging/try-service.sh as far as they need no systemd: `python3 -m unittest discover
-s packaging/tests`. The trial itself is package.yml's."""

import os
import re
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "packaging/try-service.sh"
PAGE = ROOT / "crates/h3-server/README.md"
STEPS = ["install", "bring", "restart", "backup", "restore", "prepare", "upgrade", "back"]


def run(*arguments, ci=""):
    env = {key: value for key, value in os.environ.items() if key != "CI"} | ({"CI": ci} if ci else {})
    done = subprocess.run((SCRIPT, *arguments), env=env, capture_output=True, text=True, check=False)
    return done.returncode, done.stdout, done.stderr


class Service(unittest.TestCase):
    def test_the_page_has_the_commands_it_tries(self):
        code, shown, said = run("--show", PAGE)
        self.assertEqual(code, 0, said)
        found = re.split(r"(?m)^# (\w+)\n", shown)
        self.assertEqual(found[1::2], STEPS)
        page = PAGE.read_text(encoding="utf-8").splitlines()
        for step, commands in zip(found[1::2], found[2::2]):
            checked = subprocess.run(("bash", "-n"), input=commands, capture_output=True, text=True, check=False)
            self.assertEqual(checked.returncode, 0, f"{step}: {checked.stderr}")
            # Nothing is left to fill in, and nothing but the editor's line is another than the page's.
            self.assertNotRegex(commands, r"<\w+>|nano")
            other = [line for line in commands.splitlines() if line not in page]
            self.assertEqual(len(other), step == "install", f"{step}: {other}")

    def test_a_page_whose_commands_moved_is_named(self):
        page = PAGE.read_text(encoding="utf-8")
        for old, new, why in (
            ("## As a service (Linux, systemd)", "## A service", 'in block 1 of "## As a service'),
            ("sudo nano ", "sudo vi ", "no line with the editor"),
            ("sudo ln -sfn $old ", "sudo ln -s $old ", 'in block 3 of "### An upgrade"'),
        ):
            self.assertIn(old, page)
            with tempfile.TemporaryDirectory() as folder:
                moved = Path(folder) / "README.md"
                moved.write_text(page.replace(old, new), encoding="utf-8")
                code, _, said = run("--show", moved)
            self.assertEqual(code, 1, old)
            self.assertIn(why, said)

    def test_it_installs_nothing_outside_ci_unasked(self):
        for ci in ("", "false"):
            code, _, said = run(PAGE, "--client", SCRIPT, ci=ci)
            self.assertEqual(code, 1)
            self.assertIn("run it in CI, or say --on-this-machine", said)


if __name__ == "__main__":
    unittest.main()
