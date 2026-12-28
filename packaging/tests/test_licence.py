"""What the programs are passed on under (ADR-0009, amendment 5): the GPL's version 3, their own
source staying under version 2 or any later one. Every package holds both texts and says so in the
same words.

    python3 -m unittest discover --start-directory packaging/tests
"""

import hashlib
import importlib.util
import re
import sys
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PACKAGING = ROOT / "packaging"
sys.path.insert(0, str(PACKAGING))

import notices  # noqa: E402

spec = importlib.util.spec_from_file_location("archive_check", PACKAGING / "test-archive.py")
archive = importlib.util.module_from_spec(spec)
spec.loader.exec_module(archive)

DATA = tomllib.loads(notices.DATA.read_text("utf-8"))


def plain(text):
    """A page's or a script's words: no line ends, no marks of Markdown or of bash's `echo`."""
    return " ".join(re.sub(r'\\`|`|"$|^ *echo "', "", text, flags=re.M).split())


class Licence(unittest.TestCase):
    def test_the_texts_are_the_licences(self):
        texts = {
            "LICENSE-GPL-3.txt": PACKAGING / DATA["text"][DATA["licence"]["text"]]["file"],
            "LICENSE-GPL-2.txt": ROOT / "LICENSE",
        }
        for name, file in texts.items():
            sha256 = hashlib.sha256(file.read_bytes()).hexdigest()
            self.assertEqual(sha256, archive.LICENCES[name], file)

    def test_the_notices_have_the_words_an_archive_is_asked_for(self):
        said = plain("\n".join(notices.statement(DATA)))
        for words in archive.UNDER:
            self.assertIn(words, said)

    def test_every_page_says_the_same(self):
        pages = [
            ROOT / "crates/h3-server/README.md",
            PACKAGING / "client/README.txt",
            PACKAGING / "release/collect.sh",
            PACKAGING / "release/source-archive.sh",
        ]
        for page in pages:
            for words in archive.UNDER:
                self.assertIn(words, plain(page.read_text("utf-8")), page)

    def test_nothing_says_version_2_or_later_of_a_program(self):
        pages = [ROOT / "crates/h3-server/README.md", ROOT / "CHANGELOG.md"]
        for page in [*pages, *sorted(PACKAGING.rglob("*"))]:
            own = "tests" not in page.parts and "licences" not in page.parts
            if page.suffix == ".pyc" or not page.is_file() or not own:
                continue
            found = archive.NO_LONGER.search(plain(page.read_text("utf-8")))
            self.assertIsNone(found, page)

    def test_everything_passed_on_is_given_both_texts(self):
        """The archives are asked for them by their checks; the source archive and the image's have
        none, so their scripts are read."""
        for script in (
            "archive-server.sh",
            "client/archive-client.sh",
            "release/source-archive.sh",
        ):
            text = (PACKAGING / script).read_text("utf-8")
            self.assertRegex(
                text,
                r'(?m)^cp \S*packaging/licences/gpl-3\.0\.txt"? "\$folder/LICENSE-GPL-3\.txt"$',
            )
            self.assertRegex(
                text, r'(?m)^cp (LICENSE|"\$folder/hommage/LICENSE") "\$folder/LICENSE-GPL-2\.txt"$'
            )
        # The image is the server's archive as it is, and the compose example takes them from there.
        image = (PACKAGING / "image/Containerfile").read_text("utf-8")
        self.assertIn("\nCOPY ${TARGETARCH}/ /opt/hommage-server/\n", image)
        build = (PACKAGING / "image/build-image.sh").read_text("utf-8")
        self.assertRegex(build, r'(?m)^cp .*/LICENSE-GPL-\[23\]\.txt "\$work/\$bundle/"$')

    def test_the_programs_say_it_themselves(self):
        """Section 5, d: the notice in the usage. One text in both programs, naming the licence's
        file beside them and the source's; its copyright line is the notices'."""
        said = set()
        for file in (
            "crates/h3-server/src/version.rs",
            "clients/crates/h3-battle-client/src/version.rs",
        ):
            text = (ROOT / file).read_text("utf-8")
            said |= set(re.findall(r'LEGAL_NOTICE: &str = "\\\n(.*?)";', text, re.S))
        self.assertEqual(len(said), 1, said)
        notice = plain(said.pop())
        owner = "Copyright (c) 2026 the authors of HoMMage"
        for words in (owner, "without any warranty", "GNU General Public License, version 3."):
            self.assertIn(words, notice)
        self.assertIn(owner, plain(DATA["words"]["program"]))
        named = re.findall(r"\S+\.txt", notice)
        self.assertEqual(named, ["LICENSE-GPL-3.txt", "packaging/licences/gpl-3.0.txt"])
        self.assertIn(named[0], archive.LICENCES)
        self.assertTrue((ROOT / named[1]).is_file())

    def test_the_images_label(self):
        build = (PACKAGING / "image/build-image.sh").read_text("utf-8")
        label = re.findall(r'"org\.opencontainers\.image\.licenses=(.*)"', build)
        self.assertEqual(label, [f"{DATA['licence']['name']} AND MPL-2.0"])

    def test_the_source_keeps_its_licence(self):
        for manifest in ("Cargo.toml", "clients/Cargo.toml"):
            package = tomllib.loads((ROOT / manifest).read_text("utf-8"))["workspace"]["package"]
            self.assertEqual(package["license"], "GPL-2.0-or-later", manifest)

    def test_whatever_a_program_may_link_goes_with_it(self):
        fine = DATA["licence"]["goes_with"]
        self.assertNotIn("GPL-2.0-only", fine)
        for policy in ("deny.toml", "clients/deny.toml"):
            allowed = tomllib.loads((ROOT / policy).read_text("utf-8"))["licenses"]["allow"]
            self.assertLessEqual(set(allowed), set(fine), policy)
            # ADR-0009 point 3: the bar for a new dependency is version 2 still.
            self.assertNotIn("Apache-2.0", allowed, policy)


if __name__ == "__main__":
    unittest.main()
