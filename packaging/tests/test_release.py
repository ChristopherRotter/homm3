"""The release's scripts (E22 M3): packaging/release/, tried without GitHub. `gh` is a stand-in
that answers from a file.

    python3 -m unittest discover --start-directory packaging/tests
"""

import copy
import json
import os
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

# `gh api <path> [--jq <filter>]` answers with the file's value for the path, 404 without one;
# `gh release download` writes the file's versions.json; `gh release create` notes its arguments.
GH = r"""#!/usr/bin/env python3
import json, os, subprocess, sys

answers = json.load(open(os.environ["FAKE_GH"]))
arguments = sys.argv[1:]
if arguments[0] == "api":
    path = next(a for a in arguments[1:] if a.startswith("repos/")).split("?")[0]
    if path not in answers:
        sys.exit("gh: Not Found (HTTP 404)")
    command = ["jq", "-r", arguments[arguments.index("--jq") + 1] if "--jq" in arguments else "."]
    sys.exit(subprocess.run(command, input=json.dumps(answers[path]), text=True).returncode)
if arguments[:2] == ["release", "download"]:
    if "versions.json" not in answers:
        sys.exit("no assets match the file pattern")
    json.dump(answers["versions.json"], open(arguments[arguments.index("--output") + 1], "w"))
elif arguments[:2] == ["release", "create"]:
    json.dump(arguments, open(os.environ["FAKE_GH"] + ".created", "w"))
    print("https://github.com/someone/homm3/releases/tag/untagged-1")
else:
    sys.exit(f"unexpected: {arguments}")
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
        self.assertTrue(all(value > 0 for value in self.now["versions"].values()))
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
        why = self.refusal(last, self.release("0.1.1"))
        self.assertIn("4 of the values", why)
        self.assertIn(f"protocol: {now['protocol'] - 1} -> {now['protocol']}", why)
        self.assertIn("packs/base/core.toml", why)
        self.assertIn("fixtures/replays/duel-s1.toml: recorded again", why)
        self.assertNotIn("gone.toml", why)
        self.assertIn("as 0.2.0", why)
        lines = versions.compare(last, self.release("0.2.0"))
        self.assertEqual(len(lines), 5)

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
        """The files source-archive.sh fetches: the notices' libraries and Rust's musl patches."""
        data = tomllib.loads((ROOT / "packaging/notices.toml").read_text())
        archives = [data["rust"]["archive"], *(c["archive"] for c in data["component"] if "archive" in c)]
        self.assertIn(data["rust"]["channel"], (ROOT / "rust-toolchain.toml").read_text())
        sums = (RELEASE / "source-archives.sha256").read_text().splitlines()
        self.assertEqual(
            sorted(line.split("  ")[1] for line in sums),
            sorted(["musl.sh", *(url.rsplit("/", 1)[1] for url in archives)]),
        )


class Scripts(unittest.TestCase):
    """The scripts that ask GitHub, with the stand-in for it."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        (self.folder / "gh").write_text(GH)
        (self.folder / "gh").chmod(0o755)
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
        # The day of the release, and a clean checkout, are the only things this tree may lack.
        problems = [line for line in said.splitlines() if line.startswith("::error")]
        left = [p for p in problems if "has no date" not in p and "local changes" not in p]
        self.assertEqual(left, [], said)
        self.assertEqual(code, 1 if problems else 0)

    def test_a_version_is_released_once(self):
        self.answers[f"repos/{REPOSITORY}/git/matching-refs/tags/v"] = [{"ref": f"refs/tags/v{self.version}"}]
        code, said = self.plan(self.version)
        self.assertEqual(code, 1)
        self.assertIn(f"v{self.version} exists already", said)

    def test_a_version_the_code_does_not_have(self):
        code, said = self.plan("7.0.0")
        self.assertEqual(code, 1)
        self.assertIn(f"Cargo.toml says {self.version}, not 7.0.0", said)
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
        digest, image = "sha256:" + "a" * 64, "ghcr.io/someone/homm3-server"
        for target, kind in (
            ("x86_64-unknown-linux-musl", "tar.gz"),
            ("aarch64-unknown-linux-musl", "tar.gz"),
            ("x86_64-pc-windows-gnu", "zip"),
        ):
            folder = built / f"archive-{target}"
            folder.mkdir(parents=True)
            name = f"homm3-server-{self.version}-{target}.{kind}"
            (folder / name).write_text(target)
            sum_ = subprocess.run(["sha256sum", name], cwd=folder, check=True, capture_output=True)
            (folder / f"{name}.sha256").write_bytes(sum_.stdout)
        (built / "source").mkdir()
        (built / "source" / f"homm3-{self.version}-source.tar.gz").write_text("source")
        bundle = f"homm3-server-{self.version}-compose"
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
        self.assertEqual(len(names), 7)
        self.assertEqual(names[0], "SHA256SUMS")
        self.assertEqual(len((out / "files/SHA256SUMS").read_text().splitlines()), 6)
        notes = (out / "notes.md").read_text()
        for text in ("**Unofficial.**", "The first.", "gh attestation verify oci://ghcr.io/", *names[1:]):
            self.assertIn(text, notes)

        code, said = self.run_script(
            "publish.sh", "draft", self.version, "b" * 40, out / "files", out / "notes.md"
        )
        self.assertEqual(code, 0, said)
        created = json.loads((self.folder / "answers.json.created").read_text())
        self.assertIn("--draft", created)
        self.assertEqual(created[created.index("--target") + 1], "b" * 40)
        self.assertEqual(len([a for a in created if a.startswith(str(out / "files"))]), 7)

        # A second draft of the same version, or a file changed on the way, is refused.
        self.answers[f"repos/{REPOSITORY}/releases"] = [
            {"tag_name": f"v{self.version}", "draft": True, "html_url": "there"}
        ]
        draft = ("publish.sh", "draft", self.version, "b" * 40, out / "files", out / "notes.md")
        self.assertIn("already: there", self.run_script(*draft)[1])
        self.answers[f"repos/{REPOSITORY}/releases"] = []
        (out / "files/versions.json").write_text("{ }")
        self.assertIn("not what SHA256SUMS says", self.run_script(*draft)[1])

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
