"""The guards of a release that stand in the workflows' text (.github/workflows/release.yml and
package.yml, E22 M1 T5 and M3): read here by their indentation, so that nothing but Python is needed.
What the scripts guard is test_release.py's."""

import re
import unittest
from pathlib import Path

WORKFLOWS = Path(__file__).resolve().parents[2] / ".github/workflows"

# The jobs that write, each behind the approval, and all they may write.
WRITERS = {
    "publish": ["contents: write", "packages: write", "id-token: write", "attestations: write"],
    "image-version": ["packages: write"],
}


def lines(name):
    """The file without its comments and empty lines."""
    text = (WORKFLOWS / name).read_text(encoding="utf-8").splitlines()
    cut = (re.sub(r"(^|\s)#.*", "", line).rstrip() for line in text)
    return [line for line in cut if line]


def blocks(some, depth):
    """The keys `depth` spaces deep, each with its value's lines, its own rest of line first."""
    found, key = {}, None
    for line in some:
        if match := re.match(rf" {{{depth}}}([\w-]+):(.*)", line):
            key = match[1]
            found[key] = [match[2].strip()] if match[2] else []
        elif key:
            found[key].append(line)
    return found


def jobs(name):
    """Each job's keys, each with its value's lines."""
    found = blocks(blocks(lines(name), 0)["jobs"], 2)
    return {
        job: {key: [line.strip() for line in value] for key, value in blocks(body, 4).items()}
        for job, body in found.items()
    }


class Guards(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.release, cls.package = jobs("release.yml"), jobs("package.yml")

    def test_a_person_starts_and_approves(self):
        self.assertEqual(list(blocks(blocks(lines("release.yml"), 0)["on"], 2)), ["workflow_dispatch"])
        for name in WRITERS:
            job = self.release[name]
            self.assertEqual(
                job["if"],
                ["github.event_name == 'workflow_dispatch' && github.ref == 'refs/heads/master' && inputs.publish"],
            )
            self.assertEqual(job["environment"], ["release"])
            first = next(line for line in job["steps"] if line.startswith("run:"))
            self.assertEqual(first, 'run: packaging/release/environment.sh "$GITHUB_REPOSITORY"')

    def test_only_the_publishing_jobs_write(self):
        for name in ("release.yml", "package.yml"):
            self.assertEqual(blocks(lines(name), 0)["permissions"], ["{}"], name)
        for name, job in {**self.release, **self.package}.items():
            writes = [right for right in job["permissions"] if not right.endswith(": read")]
            self.assertEqual(writes, WRITERS.get(name, []), name)
        # What they write is what was made and tried before them.
        for name in WRITERS:
            self.assertFalse([s for s in self.release[name]["steps"] if re.search(r"\b(cargo|rustc|build)\b", s)])
        self.assertFalse([line for line in lines("package.yml") if "secrets" in line or "environment:" in line])

    def test_it_waits_for_every_trial(self):
        self.assertEqual(self.release["publish"]["needs"], ["[plan, package, collect]"])
        self.assertEqual(self.release["image-version"]["needs"], ["[plan, publish]"])
        self.assertEqual(self.release["package"]["uses"], ["./.github/workflows/package.yml"])
        self.assertEqual(self.release["package"]["needs"], ["plan"])
        self.assertEqual(
            sorted(self.package),
            ["archive", "client", "image", "replays", "source", "try-archive", "try-client", "try-image"],
        )
        # A job left out or allowed to fail would count as a success of the whole.
        for name, job in self.package.items():
            self.assertNotIn("if", job, name)
        text = lines("package.yml") + lines("release.yml")
        self.assertFalse([line for line in text if "continue-on-error" in line])

    def test_the_service_is_tried_on_a_runner(self):
        steps = "\n".join(self.package["try-archive"]["steps"])
        self.assertLess(steps.index("packaging/try-archive.sh"), steps.index("packaging/try-service.sh"))
        only = "if: matrix.target == 'x86_64-unknown-linux-musl'"
        self.assertEqual([line for line in self.package["try-archive"]["steps"] if line.startswith("if:")], [only])

    def test_no_archive_leaves_unchecked(self):
        for job, script in {"archive": "packaging/test-archive.py", "client": "packaging/client/test-archive.py"}.items():
            steps = "\n".join(self.package[job]["steps"])
            check = f'\n{script} ${{RELEASE:+--release}} "$archive"\n'
            self.assertIn(check, steps)
            self.assertLess(steps.index(check), steps.index("actions/upload-artifact@"))
            # A release's archives are built as such, and an open licence question stops them.
            self.assertIn('${RELEASE:+--release "$RELEASE"}', steps)
        self.assertIn(
            'for program in server client; do\n'
            'python3 packaging/notices.py --bin "$program" --check ${RELEASE:+--release}\n',
            "\n".join(self.package["source"]["steps"]),
        )
        # The release's page is made of what these jobs kept, and `publish` takes no other files.
        self.assertIn('pattern: "{archive-*,client-*,source,compose}"', self.release["collect"]["steps"])
        self.assertIn('pattern: "{release,image}"', self.release["publish"]["steps"])

    def test_actions_are_pinned_and_jobs_end(self):
        for name in ("release.yml", "package.yml"):
            for line in lines(name):
                if match := re.search(r"\buses: +([^.\s]\S*)", line):
                    self.assertRegex(match[1], r"@[0-9a-f]{40}$", name)
        # The images a release is made of or built in, too.
        files = sorted((WORKFLOWS.parents[1] / "packaging").glob("*/Containerfile"))
        self.assertEqual([file.parent.name for file in files], ["client", "image"])
        for file in files:
            for base in re.findall(r"^FROM (?!scratch$)(\S+)", file.read_text(encoding="utf-8"), re.M):
                self.assertRegex(base, r"@sha256:[0-9a-f]{64}$", file)
        for name, job in {**self.release, **self.package}.items():
            if "uses" not in job:
                self.assertLessEqual(int(job["timeout-minutes"][0]), 60, name)


if __name__ == "__main__":
    unittest.main()
