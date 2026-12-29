"""The release's scripts (E22 M3): packaging/release/, tried without GitHub. `gh` and `skopeo` are
stand-ins that answer from a file and a folder.

    python3 -m unittest discover --start-directory packaging/tests
"""

import copy
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RELEASE = ROOT / "packaging" / "release"
sys.path.insert(0, str(RELEASE))

import changelog  # noqa: E402
import versions  # noqa: E402

REPOSITORY = "someone/homm3"
# The words every page has of what the programs are passed on under.
LICENCE = tomllib.loads((ROOT / "packaging/notices.toml").read_text("utf-8"))["licence"]

# `gh api <path> [--jq <filter>]` answers with the file's value for the path, 404 without one;
# `gh release download` writes the file's versions.json, or with --dir all of its `assets` folder;
# `gh release create` notes its arguments, and fails after that if the file says so.
GH = r"""#!/usr/bin/env python3
import json, os, shutil, subprocess, sys

answers = json.load(open(os.environ["FAKE_GH"]))
arguments = sys.argv[1:]
if arguments[0] == "api":
    path = next(a for a in arguments[1:] if a.startswith("repos/")).split("?")[0]
    if path not in answers:
        sys.exit("gh: Not Found (HTTP 404)")
    command = ["jq", "-r", arguments[arguments.index("--jq") + 1] if "--jq" in arguments else "."]
    sys.exit(subprocess.run(command, input=json.dumps(answers[path]), text=True).returncode)
if arguments[:2] == ["release", "download"] and "--dir" in arguments:
    shutil.copytree(answers["assets"], arguments[arguments.index("--dir") + 1])
elif arguments[:2] == ["release", "download"]:
    if "versions.json" not in answers:
        sys.exit("no assets match the file pattern")
    json.dump(answers["versions.json"], open(arguments[arguments.index("--output") + 1], "w"))
elif arguments[:2] == ["release", "create"]:
    json.dump(arguments, open(os.environ["FAKE_GH"] + ".created", "w"))
    if "upload" in answers:
        sys.exit(answers["upload"])
    print("https://github.com/someone/homm3/releases/tag/untagged-1")
else:
    sys.exit(f"unexpected: {arguments}")
"""

# A registry as a folder, an image as its one manifest: what publish.sh asks of `skopeo`. A
# package nobody has pushed to is refused, as ghcr.io does without a login.
SKOPEO = r"""#!/usr/bin/env python3
import hashlib, os, sys
from pathlib import Path

registry = Path(os.environ["FAKE_REGISTRY"])
command = sys.argv[1]
places = [a for a in sys.argv[2:] if not a.startswith("--")]

def file(place):
    kind, _, name = place.partition(":")
    return Path(name) if kind == "oci-archive" else registry / name.lstrip("/").replace("/", "%")

def read(place):
    if not file(place).exists():
        package = file(place).name.split("@")[0].rsplit(":", 1)[0]
        known = any(registry.glob(package + "[@:]*"))
        sys.exit("reading manifest: " + ("manifest unknown" if known else "denied"))
    return file(place).read_bytes()

if command == "inspect":
    sys.stdout.buffer.write(read(places[0]))
elif command == "copy":
    image = read(places[0])
    if "@" in places[1] and places[1].split("@sha256:")[1] != hashlib.sha256(image).hexdigest():
        sys.exit("the digest is another one")
    file(places[1]).write_bytes(image)
else:
    sys.exit(f"unexpected: {sys.argv}")
"""

REVIEWED = {
    "protection_rules": [
        {"type": "branch_policy"},
        {"type": "required_reviewers", "reviewers": [{"type": "User"}]},
    ],
    "deployment_branch_policy": {"protected_branches": False, "custom_branch_policies": True},
}


def git(*arguments):
    return subprocess.run(
        ("git", *arguments), cwd=ROOT, check=True, capture_output=True, text=True
    ).stdout.strip()


# A curl that has what the file in FAKE_CURL says for an address; for any other it leaves half a file
# and gives up, as after a timeout. It notes how it was called.
CURL = f"""#!{sys.executable}
import json, os, sys
from pathlib import Path

args = sys.argv[1:]
assert args[args.index("--proto") + 1] == "=https", args
with open(os.environ["FAKE_CURL"] + ".calls", "a") as calls:
    print(json.dumps(args), file=calls)
text = json.loads(Path(os.environ["FAKE_CURL"]).read_text()).get(args[-1])
Path(args[args.index("--output") + 1]).write_text("hal" if text is None else text)
if text is None:
    sys.exit("curl: (28) Connection timed out")
"""


class Versions(unittest.TestCase):
    """The guard of decision 9: `x` is raised when what ends a game moved."""

    @classmethod
    def setUpClass(cls):
        cls.now = versions.tree(ROOT)

    def release(self, version, **changes):
        """This tree as release `version`, some of its values changed."""
        value = copy.deepcopy(self.now)
        value["version"] = version
        for part, changed in changes.items():
            value[part].update(changed)
        return value

    def refusal(self, last, now):
        with self.assertRaises(versions.Refused) as caught:
            versions.compare(last, now)
        return str(caught.exception)

    def test_every_constant_is_found_in_this_tree(self):
        self.assertEqual(self.now["versions"].keys(), versions.CONSTANTS.keys())
        self.assertEqual(self.now["logs"].keys(), versions.LOGS.keys())
        self.assertEqual(versions.LOGS.keys(), versions.LOG_NAMES.keys())
        self.assertTrue(all(value > 0 for part in ("versions", "logs") for value in self.now[part].values()))
        self.assertIn("base/battle.toml", self.now["packs"])
        self.assertNotIn("sod/rmg.toml", self.now["packs"])
        self.assertIn("duel-s1.toml", self.now["replays"])

    def test_nothing_moved(self):
        lines = versions.compare(self.release("0.1.0"), self.release("0.1.1"))
        self.assertIn("goes on with the games", lines[0])
        lines = versions.compare(self.release("0.1.4"), self.release("0.2.0"))
        self.assertIn("ends the games", lines[0])

    def test_what_moved_needs_a_higher_x(self):
        now = self.now["versions"]
        last = self.release(
            "0.1.0",
            versions={"protocol": now["protocol"] - 1, "game_state_hash": 1},
            packs={"base/core.toml": "another"},
            replays={"duel-s1.toml": "another", "gone.toml": "gone"},
        )
        # A replay that only moved is the same one.
        last["replays"]["old-name.toml"] = last["replays"].pop("field-s5.toml")
        why = self.refusal(last, self.release("0.1.1"))
        self.assertIn("5 of the values", why)
        self.assertIn(f"protocol: {now['protocol'] - 1} -> {now['protocol']}", why)
        self.assertIn("packs/base/core.toml", why)
        self.assertIn("fixtures/replays/duel-s1.toml: recorded again", why)
        self.assertIn("fixtures/replays/gone.toml: gone", why)
        self.assertNotIn("name.toml", why)
        self.assertIn("as 0.2.0", why)
        lines = versions.compare(last, self.release("0.2.0"))
        self.assertEqual(len(lines), 6)
        # A new one says nothing.
        del last["replays"]["gone.toml"]
        self.assertEqual(len(versions.compare(last, self.release("0.2.0", replays={"new.toml": "new"}))), 5)

    def test_a_client_that_cannot_load_the_last_ones_saves(self):
        self.assertIn("client_save", self.now["versions"])
        last = self.release("0.1.0", versions={"client_save": 1})
        self.assertIn("client_save: 1 -> ", self.refusal(last, self.release("0.1.1")))
        self.assertIn("may not load its saves", versions.compare(last, self.release("0.2.0"))[0])

    def test_a_log_the_last_server_cannot_read(self):
        """No reason to refuse, for the new one reads every older format; the way back is named."""
        now = self.now["logs"]["player_log"]
        last = self.release("0.1.0", logs={"player_log": now - 1})
        head, empty, back = versions.compare(last, self.release("0.1.1"))
        self.assertIn("0.1.1 goes on with the games", head)
        self.assertEqual(empty, "")
        self.assertEqual(back, "The way back to 0.1.0 needs the backup from before the upgrade: 0.1.1 writes a "
                               f"format it does not read in the player log ({now - 1} -> {now}).")  # fmt: skip
        # Beside what ends the games, and after it.
        last["logs"]["ladder_log"] = 0
        last["versions"]["protocol"] = 1
        last["replays"]["duel-s1.toml"] = "another"
        lines, _ = versions.page(versions.compare(last, self.release("0.2.0")))
        self.assertEqual([line[:12] for line in lines], ["0.2.0 ends t", "  protocol: ", "  1 of the g", "", "The way back"])
        self.assertIn(" in the ladders' logs (0 -> ", lines[-1])
        self.assertIn(" and the player log (", lines[-1])

    def test_the_page_counts_the_replays(self):
        last = self.release("0.1.0", versions={"protocol": 1}, replays={"duel-s1.toml": "another", "gone.toml": "x"})
        lines, replays = versions.page(versions.compare(last, self.release("0.2.0")))
        self.assertEqual(len(lines), 3)
        self.assertIn("  protocol: 1 -> ", lines[1])
        self.assertTrue(lines[2].startswith("  2 of the golden replays: "))
        self.assertEqual([line.split(":")[0] for line in replays],
                         ["  fixtures/replays/duel-s1.toml", "  fixtures/replays/gone.toml"])  # fmt: skip
        self.assertEqual(versions.page(["head", "  a: 1 -> 2"]), (["head", "  a: 1 -> 2"], []))

    def test_a_value_only_one_of_them_has_moved_too(self):
        last = self.release("0.1.0")
        del last["versions"]["map_import"]
        self.assertIn("map_import: None", self.refusal(last, self.release("0.1.1")))

    def test_from_1_0_on_the_major_number_counts(self):
        last = self.release("1.2.0", versions={"protocol": 1})
        self.assertIn("as 2.0.0", self.refusal(last, self.release("1.3.0")))
        self.assertIn("ends the games", versions.compare(last, self.release("2.0.0"))[0])
        self.assertIn("ends the games", versions.compare(self.release("0.9.0"), self.release("1.0.0"))[0])

    def test_a_release_goes_up(self):
        for version in ("0.2.0", "0.1.9", "0.0.1"):
            self.assertIn("not higher", self.refusal(self.release("0.2.0"), self.release(version)))
        for version in ("0.2", "0.2.0-rc1", "v0.2.0", "0.02.0"):
            self.assertIn("no release's version", self.refusal(self.release("0.1.0"), self.release(version)))

    def test_a_constant_that_moved_away_is_an_error(self):
        with tempfile.TemporaryDirectory() as folder:
            Path(folder, "lib.rs").write_text("pub const OTHER: u32 = 1;\n")
            with self.assertRaises(versions.Refused):
                versions.constant(Path(folder), "lib.rs", "PROTOCOL_VERSION")
            Path(folder, "lib.rs").write_text("pub const PROTOCOL_VERSION: u32 = 1_000;\n")
            self.assertEqual(versions.constant(Path(folder), "lib.rs", "PROTOCOL_VERSION"), 1000)

    def test_a_comment_is_no_content(self):
        with tempfile.TemporaryDirectory() as folder:
            one, two = Path(folder, "one.toml"), Path(folder, "two.toml")
            one.write_text('engine = "0.1.0"\na = 1 # why\n\n[b]\nc = [2, 3]\n')
            two.write_text('a = 1\nb = { c = [2,3] }\nengine = "0.2.0"\n')
            self.assertEqual(versions.content(one, ["engine"]), versions.content(two, ["engine"]))
            self.assertNotEqual(versions.content(one), versions.content(two))
            two.write_text("a = 1\nb = { c = [3, 2] }\n")
            self.assertNotEqual(versions.content(one, ["engine"]), versions.content(two, ["engine"]))


class Names(unittest.TestCase):
    """names.sh: decided, open, lost and never there are four things."""

    OPEN = "# Open questions\n\n## Open\n\n### Q2 — Project name\n\nWhich?\n\n### Client lane\n\n#### CLT-Q190 — The names\n"
    ANSWERED = {
        "adr/answered-questions.md": "- *(2026-12-30, Q2; `shared/names`)* **The name.** CLT-Q190 with it.\n",
        "lanes/client/QUESTIONS-ANSWERED.md": "- *(E22 M4, CLT-Q190; asked and answered 2026-12-30)* **The names.**\n",
    }

    def check(self, questions, answered):
        with tempfile.TemporaryDirectory() as docs:
            for name, text in {"OPEN-QUESTIONS.md": questions, **answered}.items():
                if text is not None:
                    Path(docs, name).parent.mkdir(parents=True, exist_ok=True)
                    Path(docs, name).write_text(text)
            run = subprocess.run([RELEASE / "names.sh", docs], capture_output=True, text=True)
            return run.returncode, run.stdout

    def test_open(self):
        code, said = self.check(self.OPEN, {})
        self.assertEqual((code, said.count("\n")), (1, 1))
        self.assertIn("not decided: Q2 CLT-Q190 ", said)

    def test_answered(self):
        self.assertEqual(self.check("## Open\n\n### Q22 — Another\n", self.ANSWERED), (0, ""))
        one = self.OPEN.replace("### Q2 ", "### Q3 ")
        code, said = self.check(one, {name: self.ANSWERED[name] for name in ("adr/answered-questions.md",)})
        self.assertEqual(code, 1)
        self.assertIn("not decided: CLT-Q190 ", said)
        self.assertNotIn("neither", said)

    def test_lost(self):
        # An archive that speaks of the question holds no answer to it, nor does another's entry.
        for text in ("- *(2026-10-24, Q59, going public)* Q2 stays open.\n", "- *(M1, CLT-Q2; answered)* x\n", "- *(M1, Q22; x)* y\n"):
            code, said = self.check(self.OPEN.replace("### Q2 ", "### Q-2 "), {"adr/answered-questions.md": text})
            self.assertEqual(code, 1)
            self.assertIn("not decided: CLT-Q190 ", said)
            self.assertIn("neither open nor answered: Q2,", said)

    def test_a_check_that_finds_nothing_is_no_answer(self):
        self.assertEqual(self.check("## Open\n", {})[0], 2)
        code, said = self.check(None, self.ANSWERED)
        self.assertEqual(code, 2)
        self.assertIn("no file", said)


class Changelog(unittest.TestCase):
    TEXT = "# Changelog\n\nWords.\n\n## 0.2.0 (not released yet)\n\nNew.\n\n### More\n\n- A.\n\n## 0.1.0 (2026-12-31)\n\nFirst.\n\n## 0.0.9 (2026-01-01)\n\n"

    def test_an_entry(self):
        self.assertEqual(changelog.entry(self.TEXT, "0.1.0", dated=True), "First.")
        self.assertEqual(changelog.entry(self.TEXT, "0.2.0"), "New.\n\n### More\n\n- A.")

    def test_no_entry(self):
        for version in ("0.3.0", "0.1", "0.0.9"):
            with self.assertRaises(ValueError):
                changelog.entry(self.TEXT, version)
        with self.assertRaisesRegex(ValueError, "no date"):
            changelog.entry(self.TEXT, "0.2.0", dated=True)

    def test_this_version_has_one(self):
        text = changelog.CHANGELOG.read_text(encoding="utf-8")
        self.assertTrue(changelog.entry(text, versions.workspace_version(ROOT)))


class Source(unittest.TestCase):
    def test_every_library_built_in_has_its_sum(self):
        """The files fetch-runtime.sh fetches: the notices' libraries and Rust's musl patches."""
        data = tomllib.loads((ROOT / "packaging/notices.toml").read_text())
        archives = [data["rust"]["archive"], *(c["archive"] for c in data["component"] if "archive" in c)]
        self.assertIn(data["rust"]["channel"], (ROOT / "rust-toolchain.toml").read_text())
        sums = (RELEASE / "source-archives.sha256").read_text().splitlines()
        self.assertEqual(
            sorted(line.split("  ")[1] for line in sums),
            sorted(["musl.sh", *(url.rsplit("/", 1)[1] for url in archives)]),
        )

    def test_a_mirror_is_of_the_same_version(self):
        """The sum makes any mirror harmless; one forgotten at an update would only never help."""
        data = tomllib.loads((ROOT / "packaging/notices.toml").read_text())
        mirrors = {c["name"]: c for c in data["component"] if "mirror" in c}
        self.assertIn("musl", mirrors)
        for name, component in mirrors.items():
            first, second = component["archive"], component["mirror"]
            self.assertRegex(second, "^https://", name)
            self.assertIn(component["version"], second.rsplit("/", 1)[1], name)
            self.assertNotEqual(first.split("/")[2], second.split("/")[2], name)

    def test_every_crate_comes_with_its_sum(self):
        """source-archive.sh takes the crates from crates.io, compared with the lockfiles' sums: one
        from a git repository, or replaced by a patched one, would need lines of its own there."""
        for lockfile in ("Cargo.lock", "clients/Cargo.lock"):
            lock = tomllib.loads((ROOT / lockfile).read_text())
            self.assertNotIn("patch", lock, lockfile)
            others = [package for package in lock["package"] if "source" in package]
            self.assertTrue(others)
            for package in others:
                where = package["source"], len(package.get("checksum", ""))
                self.assertEqual(where, ("registry+https://github.com/rust-lang/crates.io-index", 64), package["name"])
        # SDL, which the client holds, is built from one of them.
        self.assertIn("sdl3-src", [package["name"] for package in others])


class Runtime(unittest.TestCase):
    """fetch-runtime.sh, with a list and sums of its own and the stand-in for curl."""

    RUST = "https://rust.test/rust-src-1.tar.xz"
    SCRIPT = "https://raw.githubusercontent.com/rust-lang/rust/1/src/ci/docker/scripts/musl.sh"
    FIRST = "https://small.test/releases/musl-1.tar.gz"
    SECOND = "https://large.test/musl/musl_1.orig.tar.gz"

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        for name in ("packaging/release", "bin", "out", "have"):
            (self.folder / name).mkdir(parents=True)
        shutil.copy(RELEASE / "fetch-runtime.sh", self.folder / "packaging/release")
        (self.folder / "packaging/notices.toml").write_text(
            f'[rust]\nchannel = "1"\narchive = "{self.RUST}"\n'
            f'[[component]]\nname = "musl"\narchive = "{self.FIRST}"\nmirror = "{self.SECOND}"\n'
            '[[component]]\nname = "nothing to fetch"\n'
        )
        self.files = {"rust-src-1.tar.xz": "rust", "musl.sh": "script", "musl-1.tar.gz": "musl"}
        (self.folder / "packaging/release/source-archives.sha256").write_text(
            "".join(f"{hashlib.sha256(text.encode()).hexdigest()}  {name}\n" for name, text in self.files.items())
        )
        (self.folder / "bin/curl").write_text(CURL)
        (self.folder / "bin/curl").chmod(0o755)
        self.web = {self.RUST: "rust", self.SCRIPT: "script", self.FIRST: "musl", self.SECOND: "musl"}

    def fetch(self, *options):
        """The script's success, what it said, and the addresses it asked with their patience."""
        web = self.folder / "web"
        web.write_text(json.dumps(self.web))
        run = subprocess.run(
            [self.folder / "packaging/release/fetch-runtime.sh", self.folder / "out", *options],
            env=os.environ | {"PATH": f"{self.folder}/bin:{os.environ['PATH']}", "FAKE_CURL": str(web)},
            capture_output=True, text=True,
        )  # fmt: skip
        calls = self.folder / "web.calls"
        lines = [json.loads(line) for line in calls.read_text().splitlines()] if calls.exists() else []
        asked = [(args[-1], int(args[args.index("--retry") + 1])) for args in lines]
        return run.returncode == 0, run.stdout + run.stderr, asked

    def got(self):
        return {file.name: file.read_text() for file in (self.folder / "out").iterdir()}

    def test_the_makers_address_is_asked_first(self):
        good, said, asked = self.fetch()
        self.assertTrue(good, said)
        self.assertEqual([url for url, _ in asked], [self.RUST, self.SCRIPT, self.FIRST])
        self.assertEqual(self.got(), self.files)

    def test_a_silent_server_is_replaced_by_the_mirror(self):
        """Under the first's name, and sooner than an only address is given up."""
        del self.web[self.FIRST]
        good, said, asked = self.fetch()
        self.assertTrue(good, said)
        self.assertEqual([url for url, _ in asked], [self.RUST, self.SCRIPT, self.FIRST, self.SECOND])
        patience = dict(asked)
        self.assertLess(patience[self.FIRST], patience[self.SECOND])
        self.assertEqual(patience[self.RUST], patience[self.SECOND])
        self.assertEqual(self.got(), self.files)
        self.assertIn(f"musl-1.tar.gz from {self.SECOND}", said)

    def test_other_bytes_are_taken_from_nowhere(self):
        self.web[self.FIRST] = "a page that says sorry"
        good, said, _ = self.fetch()
        self.assertTrue(good, said)
        self.assertIn(f"{self.FIRST}: not the file", said)
        self.assertEqual(self.got(), self.files)
        self.web[self.SECOND] = "musl, but not this one"
        good, said, _ = self.fetch()
        self.assertFalse(good)
        self.assertIn(f"{self.SECOND}: not the file", said)
        self.assertNotIn("musl-1.tar.gz", self.got())

    def test_no_address_has_it(self):
        del self.web[self.FIRST], self.web[self.SECOND]
        good, said, _ = self.fetch()
        self.assertFalse(good)
        self.assertIn(f"musl-1.tar.gz: no address has it: {self.FIRST} {self.SECOND}", said)
        self.assertNotIn("musl-1.tar.gz", self.got())

    def test_a_file_at_hand_is_not_fetched(self):
        have = self.folder / "have"
        (have / "musl-1.tar.gz").write_text("musl")
        good, said, asked = self.fetch("--have", have)
        self.assertTrue(good, said)
        self.assertEqual([url for url, _ in asked], [self.RUST, self.SCRIPT])
        self.assertEqual(self.got(), self.files)
        (have / "musl-1.tar.gz").write_text("another")
        good, said, _ = self.fetch("--have", have)
        self.assertFalse(good)
        self.assertIn("have/musl-1.tar.gz: not the file", said)

    def test_a_library_without_a_sum_is_refused(self):
        (self.folder / "packaging/release/source-archives.sha256").write_text("")
        good, said, asked = self.fetch()
        self.assertFalse(good)
        self.assertIn("has no sum for it", said)
        self.assertEqual(asked, [])


class Scripts(unittest.TestCase):
    """The scripts that ask GitHub, with the stand-in for it."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        for name, text in (("gh", GH), ("skopeo", SKOPEO)):
            (self.folder / name).write_text(text)
            (self.folder / name).chmod(0o755)
        self.registry = self.folder / "registry"
        self.registry.mkdir()
        self.version = versions.workspace_version(ROOT)
        # A repository without a release, where nobody set up anything.
        self.answers = {
            f"repos/{REPOSITORY}/git/matching-refs/tags/v": [],
            f"repos/{REPOSITORY}/releases": [],
        }

    def verified(self, commit, login="github-actions[bot]", code=None):
        code = code or subprocess.run(
            [ROOT / "scripts/verify-once.sh", "engine", "--fingerprint"],
            check=True, capture_output=True, text=True,
        ).stdout.strip()  # fmt: skip
        status = {
            "context": "verified (ubuntu-24.04)",
            "state": "success",
            "description": f"code {code}",
            "creator": {"login": login},
        }
        self.answers[f"repos/{REPOSITORY}/commits/{commit}/statuses"] = [status]

    def ready(self):
        """What a release needs, but for the changelog's date."""
        self.verified(git("rev-parse", "HEAD"))
        self.answers[f"repos/{REPOSITORY}/environments/release"] = REVIEWED

    def run_script(self, *command, ref="refs/heads/master"):
        file = self.folder / "answers.json"
        file.write_text(json.dumps(self.answers))
        environment = os.environ | {
            "PATH": f"{self.folder}:{os.environ['PATH']}",
            "FAKE_GH": str(file),
            "FAKE_REGISTRY": str(self.registry),
            "GITHUB_REPOSITORY": REPOSITORY,
            "GITHUB_REF": ref,
        }
        run = subprocess.run(
            [RELEASE / command[0], *command[1:]], env=environment, capture_output=True, text=True
        )
        return run.returncode, run.stdout + run.stderr

    def plan(self, *options, **also):
        out = self.folder / "plan"
        return self.run_script("plan.sh", *options, "--out", out, **also)

    def test_a_dry_run_only_warns_of_what_a_release_needs(self):
        code, said = self.plan(self.version, ref="refs/heads/a-branch")
        self.assertEqual(code, 0, said)
        for text in ("master, not from refs/heads/a-branch", "CI has not verified", "no environment"):
            self.assertRegex(said, f"::warning title=A release would stop here::.*{text}")
        for manifest in ("Cargo.toml", "clients/Cargo.toml"):
            self.assertIn(f"ok: {manifest} says {self.version}\n", said)
        self.assertNotIn("::error", said)
        written = json.loads((self.folder / "plan/versions.json").read_text())
        self.assertEqual(written, versions.tree(ROOT))
        self.assertIn("first release", (self.folder / "plan/upgrade.txt").read_text())

    def test_a_release_stops_at_each_of_them(self):
        code, said = self.plan(self.version, "--publish", ref="refs/heads/a-branch")
        self.assertEqual(code, 1)
        for text in ("master, not from refs/heads/a-branch", "CI has not verified", "no environment"):
            self.assertRegex(said, f"::error title=Release::.*{text}")

    def test_a_release_that_is_ready(self):
        self.ready()
        code, said = self.plan(self.version, "--publish")
        # The day of the release, the first one's words, the names and a clean checkout are the only
        # things this tree may lack.
        problems = [line for line in said.splitlines() if line.startswith("::error")]
        may = ("has no date", "no releases yet", "local changes", "the names a published client keeps")
        self.assertEqual([p for p in problems if not any(m in p for m in may)], [], said)
        self.assertEqual(code, 1 if problems else 0)
        # The guard finds the sentence wherever the lines break.
        security = " ".join((ROOT / "SECURITY.md").read_text(encoding="utf-8").split())
        self.assertEqual("no releases yet" in security, any("no releases yet" in p for p in problems))
        names = subprocess.run([RELEASE / "names.sh"], capture_output=True)
        self.assertEqual(names.returncode != 0, any("the names a published client keeps" in p for p in problems))

    def test_a_version_is_released_once(self):
        self.answers[f"repos/{REPOSITORY}/git/matching-refs/tags/v"] = [{"ref": f"refs/tags/v{self.version}"}]
        code, said = self.plan(self.version)
        self.assertEqual(code, 1)
        self.assertIn(f"v{self.version} exists already", said)

    def test_a_version_the_code_does_not_have(self):
        code, said = self.plan("7.0.0")
        self.assertEqual(code, 1)
        for manifest in ("Cargo.toml", "clients/Cargo.toml"):
            self.assertIn(f"::{manifest} says {self.version}, not 7.0.0", said)
        self.assertIn("CHANGELOG.md has 0 entries for 7.0.0", said)

    def test_a_version_that_is_none(self):
        for version in ("1.0", "v1.0.0", "1.0.0\n::add-mask::x", "$(id)", "1.0.0; id"):
            code, said = self.plan(version)
            self.assertEqual(code, 1)
            self.assertEqual(len(said.splitlines()), 1, said)
            self.assertNotIn("add-mask", said)

    def last_release(self, tag, **changes):
        last = versions.tree(ROOT)
        last["version"] = tag.removeprefix("v")
        last["versions"].update(changes)
        self.answers[f"repos/{REPOSITORY}/releases"] = [
            {"tag_name": "v9.9.9", "draft": True},
            {"tag_name": tag, "draft": False},
        ]
        self.answers["versions.json"] = last

    def test_the_last_release_is_compared(self):
        major, minor, patch = versions.numbers(self.version)
        self.last_release("v0.0.1")
        code, said = self.plan(self.version)
        self.assertEqual(code, 0, said)
        self.assertRegex(said, "ok: .* on 0.0.1")
        # The same tree, its version one patch above the last release's: impossible for x.y.0.
        if patch:
            self.last_release(f"v{major}.{minor}.{patch - 1}", protocol=1)
            code, said = self.plan(self.version)
            self.assertEqual(code, 1)
            self.assertIn("protocol: 1 ->", said)
        self.last_release("v0.0.1")
        del self.answers["versions.json"]
        code, said = self.plan(self.version)
        self.assertEqual(code, 1)
        self.assertIn("has no versions.json", said)

    def test_ci_green_where_ci_looks(self):
        head, before = git("rev-list", "--first-parent", "-n", "2", "HEAD").split()
        for commit in (head, before):
            self.answers = {}
            self.verified(commit)
            code, said = self.run_script("ci-green.sh", REPOSITORY)
            self.assertEqual(code, 0, said)
            self.assertIn(commit, said)
        # On the head of the pull request the commit came from.
        self.answers = {f"repos/{REPOSITORY}/commits/{head}/pulls": [{"head": {"sha": "f" * 40}}]}
        self.verified("f" * 40)
        self.assertEqual(self.run_script("ci-green.sh", REPOSITORY)[0], 0)

    def test_ci_green_takes_no_other_word(self):
        head = git("rev-parse", "HEAD")
        self.verified(head, login="someone")
        self.assertEqual(self.run_script("ci-green.sh", REPOSITORY)[0], 1)
        self.verified(head, code="0" * 40)
        self.assertEqual(self.run_script("ci-green.sh", REPOSITORY)[0], 1)

    def test_the_environment_must_ask_a_person(self):
        where = f"repos/{REPOSITORY}/environments/release"
        cases = [
            (None, "there is no environment"),
            ({"protection_rules": []}, "no required reviewer"),
            ({"protection_rules": [{"type": "wait_timer"}]}, "no required reviewer"),
            ({"protection_rules": [{"type": "required_reviewers", "reviewers": []}]}, "no required"),
        ]
        for answer, why in cases:
            self.answers = {where: answer} if answer else {}
            code, said = self.run_script("environment.sh", REPOSITORY)
            self.assertEqual(code, 1)
            self.assertIn(why, said)
        self.answers = {where: REVIEWED}
        code, said = self.run_script("environment.sh", REPOSITORY)
        self.assertEqual(code, 0, said)
        self.assertIn("1 named; only chosen branches", said)

    def files(self):
        """The built files as the workflow's jobs leave them, with a plan."""
        built, plan = self.folder / "built", self.folder / "plan"
        digest, image = "sha256:" + "a" * 64, "ghcr.io/someone/hommage-server"
        for job, program, target, kind in (
            ("archive", "server", "x86_64-unknown-linux-musl", "tar.gz"),
            ("archive", "server", "aarch64-unknown-linux-musl", "tar.gz"),
            ("archive", "server", "x86_64-pc-windows-gnu", "zip"),
            ("client", "client", "x86_64-pc-windows-gnu", "zip"),
            ("client", "client", "x86_64-unknown-linux-gnu", "tar.gz"),
        ):
            folder = built / f"{job}-{target}"
            folder.mkdir(parents=True)
            name = f"hommage-{program}-{self.version}-{target}.{kind}"
            (folder / name).write_text(target)
            sum_ = subprocess.run(["sha256sum", name], cwd=folder, check=True, capture_output=True)
            (folder / f"{name}.sha256").write_bytes(sum_.stdout)
        (built / "source").mkdir()
        (built / "source" / f"hommage-{self.version}-source.tar.gz").write_text("source")
        bundle = f"hommage-server-{self.version}-compose"
        (self.folder / bundle).mkdir()
        (self.folder / bundle / "compose.yaml").write_text(f"    image: {image}:{self.version}@{digest}\n")
        (built / "compose").mkdir()
        subprocess.run(
            ["tar", "-czf", built / "compose" / f"{bundle}.tar.gz", "-C", self.folder, bundle], check=True
        )
        plan.mkdir()
        (plan / "versions.json").write_text("{}")
        (plan / "upgrade.txt").write_text("The first.\n")
        return ["--from", built, "--plan", plan, "--image", image, "--digest", digest]

    def test_the_files_and_the_page(self):
        out = self.folder / "release"
        options = self.files()
        code, said = self.run_script("collect.sh", self.version, *options, "--out", out)
        self.assertEqual(code, 0, said)
        names = sorted(file.name for file in (out / "files").iterdir())
        self.assertEqual(len(names), 9)
        self.assertEqual(names[0], "SHA256SUMS")
        self.assertEqual(len((out / "files/SHA256SUMS").read_text().splitlines()), 8)
        notes = (out / "notes.md").read_text()
        for text in ("**Unofficial.**", "The first.", "gh attestation verify oci://ghcr.io/", *names[1:]):
            self.assertIn(text, notes)
        said = " ".join(notes.replace("`", "").split())
        for words in ("words", "source"):
            self.assertIn(" ".join(LICENCE[words].split()), said)

        code, said = self.run_script(
            "publish.sh", "draft", self.version, "b" * 40, out / "files", out / "notes.md"
        )
        self.assertEqual(code, 0, said)
        created = json.loads((self.folder / "answers.json.created").read_text())
        self.assertIn("--draft", created)
        self.assertEqual(created[created.index("--target") + 1], "b" * 40)
        self.assertEqual(len([a for a in created if a.startswith(str(out / "files"))]), 9)

        # On the page a command is a line, as Windows' consoles take it.
        self.assertNotIn("\\\n", notes)

        # What is checked by a stranger is the run on master, and nothing less, in both places.
        readme = (ROOT / "crates/h3-server/README.md").read_text(encoding="utf-8")
        for text, subjects in ((notes, 3), (readme, 2)):
            commands = re.findall(r"^gh attestation verify .*", re.sub(r" \\\n +", " ", text), re.M)
            self.assertEqual(len(commands), subjects)
            for command in commands:
                self.assertIn(" --repo ChristopherRotter/homm3 ", command)
                self.assertIn(" --source-ref refs/heads/master ", command)
                self.assertTrue(command.endswith(
                    " --signer-workflow ChristopherRotter/homm3/.github/workflows/release.yml"
                ))
        # Every file the README tells to download is there under that name.
        named = set(re.findall(rf"hommage-server-{re.escape(self.version)}-[\w.-]*\w", readme))
        files = {name for name in named if re.search(r"\.(gz|zip|sha256)$", name)}
        self.assertTrue(files)
        self.assertLessEqual(files, set(names))
        self.assertIn("sha256sum --check --ignore-missing SHA256SUMS\n", readme)

        # An upload that breaks off leaves half a draft, and says so.
        draft = ("publish.sh", "draft", self.version, "b" * 40, out / "files", out / "notes.md")
        self.answers["upload"] = "HTTP 502"
        code, said = self.run_script(*draft)
        self.assertEqual(code, 1)
        self.assertRegex(said, "HTTP 502\n.*not complete.*delete it and run this job again")
        del self.answers["upload"]

        # A second draft of the same version, a tag made meanwhile, or a file changed on the way, is
        # refused.
        self.answers[f"repos/{REPOSITORY}/releases"] = [
            {"tag_name": f"v{self.version}", "draft": True, "html_url": "there"}
        ]
        self.assertIn("already: there", self.run_script(*draft)[1])
        self.answers[f"repos/{REPOSITORY}/releases"] = []
        tags = f"repos/{REPOSITORY}/git/matching-refs/tags/v"
        self.answers[tags] = [{"ref": f"refs/tags/v{self.version}"}]
        self.assertIn(f"a tag v{self.version} already", self.run_script(*draft)[1])
        self.answers[tags] = [{"ref": f"refs/tags/v{self.version}0"}]
        self.assertEqual(self.run_script(*draft)[0], 0)
        (out / "files/versions.json").write_text("{ }")
        self.assertIn("not what SHA256SUMS says", self.run_script(*draft)[1])

    def test_the_image_gets_its_version_last(self):
        name, digest = "ghcr.io/someone/hommage-server", "sha256:" + hashlib.sha256(b"image").hexdigest()
        archive, files, commit = self.folder / "image.tar", self.folder / "files", "b" * 40
        archive.write_bytes(b"image")
        files.mkdir()
        (files / "versions.json").write_text("{}")
        version = ("publish.sh", "version", name, "0.1.0", digest, commit, files)

        # The first push of all, to a package the registry says nothing about; and again.
        for _ in range(2):
            code, said = self.run_script("publish.sh", "image", archive, name)
            self.assertEqual((code, said), (0, f"{digest}\n"))
        there = [file.name for file in self.registry.iterdir()]
        self.assertEqual(there, [f"ghcr.io%someone%hommage-server@{digest}"])

        # Not before the release is out, from this commit and with these files.
        release, tag = f"repos/{REPOSITORY}/releases/tags/v0.1.0", f"repos/{REPOSITORY}/git/ref/tags/v0.1.0"
        shutil.copytree(files, self.folder / "assets")
        self.answers |= {tag: {"object": {"sha": commit}}, "assets": str(self.folder / "assets")}
        self.assertIn("v0.1.0 is not published", self.run_script(*version)[1])
        self.answers[release] = {"draft": True}
        self.assertIn("v0.1.0 is not published", self.run_script(*version)[1])
        self.answers[release] = {"draft": False}
        self.answers[tag] = {"object": {"sha": "c" * 40}}
        self.assertIn("built from " + commit, self.run_script(*version)[1])
        self.answers[tag] = {"object": {"sha": commit}}
        (self.folder / "assets/versions.json").write_text("{ }")
        self.assertIn("not those this run made", self.run_script(*version)[1])
        (self.folder / "assets/versions.json").write_text("{}")
        self.assertEqual(len(list(self.registry.iterdir())), 1)

        for _ in range(2):
            code, said = self.run_script(*version)
            self.assertEqual(code, 0, said)
            self.assertIn(f"{name}:0.1.0 is {digest}", said)
        tagged = self.registry / "ghcr.io%someone%hommage-server:0.1.0"
        self.assertEqual(tagged.read_bytes(), b"image")

        # Never replaced, nor written where the registry does not say that it is free.
        tagged.write_bytes(b"another")
        self.assertIn("a version is never replaced", self.run_script(*version)[1])
        self.assertEqual(tagged.read_bytes(), b"another")
        shutil.rmtree(self.registry)
        self.registry.mkdir()
        self.assertIn("cannot tell whether", self.run_script(*version)[1])

    def test_what_the_client_does_on_a_server_is_said(self):
        """What a player is promised (TCP/IP) and told to be missing (Online, accounts), in each place
        and as the client's code has it. Whoever builds what is missing (E28) finds the places here. A
        dated entry of the changelog is a release that is out: it stays as it was."""
        code, said = self.run_script("collect.sh", self.version, *self.files(), "--out", self.folder / "release")
        self.assertEqual(code, 0, said)
        entry = changelog.entry(changelog.CHANGELOG.read_text(encoding="utf-8"), self.version)
        page = (self.folder / "release/notes.md").read_text(encoding="utf-8")
        self.assertIn(entry, page)
        places = {
            "the page's own words (packaging/release/collect.sh)": page.replace(entry, ""),
            "packaging/client/README.txt": (ROOT / "packaging/client/README.txt").read_text(encoding="utf-8"),
            "CHANGELOG.md": entry,
            "crates/h3-server/README.md": (ROOT / "crates/h3-server/README.md").read_text(encoding="utf-8"),
        }
        if re.search(rf"^## {re.escape(self.version)} \([0-9-]+\)$", changelog.CHANGELOG.read_text(encoding="utf-8"), re.M):
            del places["CHANGELOG.md"]

        # The registry lists the clients' stubs as comments. CLT-STUB-6 is what the dialog does not
        # do: its reason names each kind of connection that shows a notice, and TCP/IP as built.
        stubs = (ROOT / "docs/stubs.toml").read_text(encoding="utf-8")
        stub = re.search(r'^# id +=\s*"CLT-STUB-6"\n(?:# (?!\[\[).*\n)*?# reason +=\s*"(.*)"$', stubs, re.M)
        reason = stub[1] if stub else ""
        tcp_ip = not stub or "but New Game's TCP/IP" in reason
        online = not stub or "Online" not in reason
        accounts = '"account" =>' in (ROOT / "clients/crates/h3-client/src/main.rs").read_text(encoding="utf-8")
        for place, text in places.items():
            text = re.sub(r"\s+", " ", text)
            self.assertEqual("New Game, Multiplayer, TCP/IP" in text, tcp_ip, place)
            missing = '"Online", accounts and ranked play are not there yet' in text
            self.assertEqual(missing, not online and not accounts, place)
            self.assertNotRegex(text, r"(client|program)[^.]* (cannot|can not) (play on|join) a server", place)

    def test_a_player_reaches_the_server_as_it_comes(self):
        """What the README.txt has a player write is what the client reads, and the server's own
        configuration lets it play: whole games by the players' maps, without an account."""
        readme = (ROOT / "packaging/client/README.txt").read_text(encoding="utf-8")
        network = (ROOT / "clients/crates/h3-client/src/network.rs").read_text(encoding="utf-8")
        server = (ROOT / "packaging/server/server.toml").read_text(encoding="utf-8")
        lines = re.search(r"^ +(\[network\])\n +(server = .*)$", readme, re.M)
        self.assertEqual(tomllib.loads("\n".join(lines.groups())), {"network": {"server": "wss://h3.example.org"}})
        self.assertIn('file.get("network").and_then(|n| n.get("server"))', network)
        port = re.search(r"^pub const PORT: u16 = (\d+);$", network, re.M)[1]
        self.assertIn(f"port {port}", readme)
        config = tomllib.loads(server)
        self.assertTrue(config["server"]["bind"].endswith(f":{port}"))
        self.assertIs(config["server"]["anonymous"], True)
        self.assertTrue(config["host_rules"])
        # What a player reads of the server's limits.
        self.assertEqual(config["limits"]["games_per_address"], 2)

    def test_a_file_too_many_or_too_few(self):
        options = self.files()
        extra = self.folder / "built/source/notes.txt"
        extra.write_text("?")
        code, said = self.run_script("collect.sh", self.version, *options, "--out", self.folder / "one")
        self.assertEqual(code, 1)
        self.assertIn("nobody expects it", said)
        extra.unlink()
        next(self.folder.glob("built/archive-*windows*/*.zip")).write_text("changed")
        code, said = self.run_script("collect.sh", self.version, *options, "--out", self.folder / "two")
        self.assertIn("not what its .sha256 says", said)
        next(self.folder.glob("built/source/*")).unlink()
        code, said = self.run_script("collect.sh", self.version, *options, "--out", self.folder / "three")
        self.assertEqual(code, 1)


if __name__ == "__main__":
    unittest.main()
