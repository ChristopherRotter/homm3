"""Tests of packaging/notices.py and packaging/source.py: `python3 -m unittest discover -s
packaging/tests`. No network, no cargo, no toolchain."""

import copy
import hashlib
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import notices  # noqa: E402
import source  # noqa: E402

DATA = tomllib.loads(notices.DATA.read_text("utf-8"))
LINUX = "x86_64-unknown-linux-musl"
ALLOWED = ["MIT", "MIT-0", "BSD-3-Clause", "ISC", "Unicode-3.0"]

MIT = """Copyright (c) 2020 Somebody

Permission is hereby granted, free of charge, to any person obtaining a copy.
The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.
"""
ISC = """Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.
"""
APACHE = "TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION\n"


class Expressions(unittest.TestCase):
    def choose(self, text, allowed=ALLOWED):
        return notices.choose(notices.parse_expression(text), allowed)

    def test_mit_is_taken_of_a_choice_whatever_its_order(self):
        for text in (
            "MIT OR Apache-2.0",
            "Apache-2.0 OR MIT",
            "MIT/Apache-2.0",
            "Unlicense OR MIT",
        ):
            self.assertEqual(self.choose(text), ["MIT"], text)

    def test_both_sides_of_an_and_are_taken(self):
        self.assertEqual(self.choose("(MIT OR Apache-2.0) AND Unicode-3.0"), ["MIT", "Unicode-3.0"])
        self.assertIsNone(self.choose("MIT AND Apache-2.0"))
        # AND binds closer than OR.
        self.assertEqual(self.choose("Apache-2.0 AND MIT OR ISC"), ["ISC"])

    def test_the_allowlists_order_decides(self):
        self.assertEqual(self.choose("Apache-2.0 OR ISC OR MIT-0"), ["MIT-0"])
        self.assertEqual(self.choose("Apache-2.0 OR ISC OR MIT-0", ["ISC", *ALLOWED]), ["ISC"])

    def test_an_exception_is_part_of_its_licence(self):
        text = "Apache-2.0 WITH LLVM-exception"
        self.assertEqual(notices.parse_expression(text), text)
        self.assertIsNone(self.choose(text))

    def test_what_is_no_expression_is_refused(self):
        for text in ("", "MIT OR", "(MIT", "MIT)", "MIT ISC", "OR MIT", "MIT WITH"):
            with self.assertRaises(notices.Problem, msg=text):
                notices.parse_expression(text)


class Texts(unittest.TestCase):
    def test_a_text_tells_its_licences(self):
        endorse = "Redistribution and use in source and binary forms, are permitted.\n"
        for text, expected in (
            (MIT, {"MIT"}),
            (
                MIT.replace("The above copyright notice and this permission notice shall", ""),
                {"MIT-0"},
            ),
            (ISC, {"ISC"}),
            (ISC.replace(", provided that the above", "."), {"0BSD"}),
            (APACHE, {"Apache-2.0"}),
            (MIT + APACHE, {"MIT", "Apache-2.0"}),
            (endorse, {"BSD-2-Clause"}),
            (endorse + "used to endorse or promote products derived from it", {"BSD-3-Clause"}),
            ("Licensed under MIT, see LICENSE-MIT.", set()),
        ):
            self.assertEqual(notices.licences_in(text), expected, text)

    def test_the_repositorys_own_texts_hold_what_they_are_for(self):
        for name, licence in (
            ("graviola", "ISC"),
            ("s2n-bignum", "ISC"),
            ("musl", "MIT"),
            ("apache-2.0", "Apache-2.0"),
            ("rust-libm", "MIT"),
            ("llvm-libunwind", "Apache-2.0"),
        ):
            text = notices.read(notices.DATA.parent / DATA["text"][name]["file"])
            self.assertIn(licence, notices.licences_in(text), name)


class Package(unittest.TestCase):
    """A made-up crate in a folder of its own, in the notices of a made-up program."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        (self.folder / "src").mkdir()
        self.package = {
            "name": "thing",
            "version": "1.0.0",
            "license": "MIT OR Apache-2.0",
            "source": "registry",
            "manifest_path": str(self.folder / "Cargo.toml"),
            "repository": "https://example.org/thing",
            "authors": ["A. Nybody <a@example.org>"],
            "dependencies": [],
            "links": None,
        }
        self.data = copy.deepcopy(DATA)
        self.data |= {"crate": [], "native": [], "component": []}
        self.write("LICENSE-MIT", MIT)
        self.write("LICENSE-APACHE", APACHE)

    def write(self, name, text):
        path = self.folder / name
        path.parent.mkdir(exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def text(self, name, text):
        """A reviewed text beside the data file."""
        file = self.folder / f"{name}.reviewed"
        file.write_text(text, encoding="utf-8")
        digest = hashlib.sha256(file.read_bytes()).hexdigest()
        self.data["text"][name] = {"file": str(file), "of": name, "from": "", "sha256": digest}

    def notices(self):
        notices.scan.cache_clear()
        with (
            mock.patch.object(notices, "linked_packages", return_value=[self.package]),
            mock.patch.object(notices.Notices, "rust"),
        ):
            return notices.Notices(self.data, "server", LINUX)

    def assert_problem(self, part):
        problems = self.notices().problems
        self.assertTrue(any(part in problem for problem in problems), problems)

    def test_the_text_of_the_licence_taken_is_printed(self):
        self.write("src/lib.rs", "// Copyright 2019 Another Hand\n// Copyright (c) 2020 Somebody\n")
        self.write("tests/a.rs", "// Copyright 2018 A Test\n")
        made = self.notices()
        self.assertEqual(made.problems, [])
        text = made.render()
        self.assertIn("thing 1.0.0\n  Licence: MIT OR Apache-2.0; used under MIT\n", text)
        self.assertIn(MIT, text)
        self.assertNotIn(APACHE, text)
        # A copyright line of the source that the licence's text lacks; not the tests'.
        self.assertIn("  Copyright 2019 Another Hand\n", text)
        self.assertNotIn("A Test", text)
        self.assertEqual(text.count("Copyright (c) 2020 Somebody"), 1)
        # The authors stand in only where a text names nobody.
        self.assertNotIn("Nybody", text)
        self.write("LICENSE-MIT", MIT.split("\n", 2)[2])
        self.assertIn("  Authors: A. Nybody\n", self.notices().render())

    def test_the_first_line_names_the_program_as_its_archive_does(self):
        self.assertTrue(self.notices().render().startswith(f"NOTICES of hommage-server for {LINUX}\n"))
        for program, script in (("server", "archive-server.sh"), ("client", "client/archive-client.sh")):
            packs = (notices.DATA.parent / script).read_text(encoding="utf-8")
            self.assertIn(f'--program "{DATA["program"][program]["name"]}$exe"', packs)

    def test_a_notice_file_is_printed_too(self):
        self.write("NOTICE", "This holds the work of others.\n")
        self.assertIn("This holds the work of others.", self.notices().render())

    def test_the_same_text_stands_once(self):
        text = self.notices().render()
        self.assertEqual(
            text.count(
                "Permission is hereby granted, free of charge, to any person obtaining a copy.\n"
            ),
            1,
        )
        self.assertEqual(text, self.notices().render())

    def test_a_missing_text_is_an_error_until_reviewed(self):
        (self.folder / "LICENSE-MIT").unlink()
        self.assert_problem("thing 1.0.0 ships no text of MIT")
        self.text("thing", MIT)
        self.data["crate"] = [{"name": "thing", "versions": ["1.0.0"], "texts": ["thing"]}]
        self.assertEqual(self.notices().problems, [])
        self.assertIn(MIT, self.notices().render())
        # Another version is reviewed anew, and a text that came with it makes the entry stale.
        self.data["crate"][0]["versions"] = ["1.0.1"]
        self.assert_problem("ships no text of MIT")
        self.data["crate"][0]["versions"] = ["1.0.0"]
        self.write("LICENSE-MIT", MIT)
        self.assert_problem("`texts` are stale")

    def test_a_reviewed_text_that_changed_is_an_error(self):
        (self.folder / "LICENSE-MIT").unlink()
        self.text("thing", MIT)
        self.data["crate"] = [{"name": "thing", "versions": ["1.0.0"], "texts": ["thing"]}]
        (self.folder / "thing.reviewed").write_text(MIT + "\n", encoding="utf-8")
        self.assert_problem("is not the text that was reviewed")

    def test_a_licence_not_allowed_is_an_error(self):
        self.package["license"] = "Apache-2.0"
        self.assert_problem("Apache-2.0 is not among the licences of deny.toml")
        self.package["license"] = None
        self.assert_problem("names no licence")

    def test_a_file_under_another_licence_is_an_error_until_reviewed(self):
        self.write("src/fine.rs", "// SPDX-License-Identifier: Apache-2.0 OR MIT\n")
        self.assertEqual(self.notices().problems, [])
        self.write("src/odd.rs", "/* SPDX-License-Identifier: Apache-2.0 */\n")
        self.assert_problem("src/odd.rs is Apache-2.0, not MIT as the package")
        file = {
            "path": "src/odd.rs",
            "licence": "Apache-2.0",
            "targets": [LINUX],
            "text": "apache-2.0",
            "why": "from elsewhere",
        }
        self.data["crate"] = [{"name": "thing", "versions": ["1.0.0"], "file": [file]}]
        # What deny.toml does not allow is the user's to decide, not the entry's writer's.
        self.assert_problem("src/odd.rs: Apache-2.0 is not among the licences of deny.toml")
        file["decided"] = "by the user"
        made = self.notices()
        self.assertEqual((made.problems, made.open), ([], []))
        del file["decided"]
        file["open"] = "undecided"
        made = self.notices()
        self.assertEqual(made.problems, [])
        self.assertEqual(made.open, ["thing 1.0.0, src/odd.rs (Apache-2.0): undecided"])
        self.assertIn("src/odd.rs alone is under Apache-2.0: from elsewhere", made.render())
        self.assertIn("Text 2: Apache License, version 2.0", made.render())
        # Not compiled for this target: no part of its notices.
        file["targets"] = ["aarch64-unknown-linux-musl"]
        self.assertEqual(self.notices().open, [])
        self.assertNotIn("from elsewhere", self.notices().render())
        # Gone, or under another licence now: stale.
        self.write("src/odd.rs", "// SPDX-License-Identifier: MIT\n")
        self.assert_problem("its entry is stale")
        self.write("src/odd.rs", "\n")
        self.assert_problem("its entry is stale")

    def test_an_allowed_licence_the_package_does_not_name_needs_a_text(self):
        self.write("src/odd.rs", "// SPDX-License-Identifier: ISC\n")
        self.assert_problem("src/odd.rs is ISC, not MIT as the package")
        # Reviewed, it is nobody's decision: deny.toml allows it.
        self.text("isc", ISC)
        file = {"path": "src/odd.rs", "licence": "ISC", "text": "isc", "why": "from elsewhere"}
        self.data["crate"] = [{"name": "thing", "versions": ["1.0.0"], "file": [file]}]
        made = self.notices()
        self.assertEqual((made.problems, made.open), ([], []))

    def test_what_does_not_go_with_the_programs_licence_is_an_error(self):
        """The programs are passed on under version 3 of the GPL: GPL-2.0-only cannot be in one,
        wherever it comes from. An exception only allows more."""
        entry = {"name": "a runtime", "source": "", "why": "linked", "texts": []}
        for licence in ("Zlib AND ZPL-2.1", "Apache-2.0 WITH LLVM-exception", "GPL-2.0-or-later"):
            self.data["component"] = [entry | {"licence": licence}]
            self.assertEqual(self.notices().problems, [], licence)
        for licence in ("GPL-2.0-only", "MIT AND GPL-2.0-only", "GPL-2.0-only WITH Some-exception"):
            self.data["component"] = [entry | {"licence": licence}]
            self.assert_problem("GPL-2.0-only")
            self.assert_problem("is not known to go with GPL-3.0-only")
        self.data["component"] = []
        ported = {"name": "Theirs", "programs": ["server"], "licence": "GPL-2.0-only", "why": ""}
        self.data["ported"] = [ported]
        self.assert_problem("Theirs: GPL-2.0-only is not known to go with GPL-3.0-only")
        self.data["ported"] = [ported | {"programs": ["client"]}]
        self.assertEqual(self.notices().problems, [])
        # Nor may the allowlist let one in, linked yet or not.
        policy = self.folder / "deny.toml"
        policy.write_text('[licenses]\nallow = ["MIT", "GPL-2.0-only"]\n', encoding="utf-8")
        self.data["program"]["server"]["deny"] = str(policy)
        self.assert_problem("GPL-2.0-only is not known to go with GPL-3.0-only")

    def test_native_code_is_an_error_until_reviewed(self):
        self.package["links"] = "z"
        self.assert_problem("thing 1.0.0 brings native code (links z)")
        self.package["links"] = None
        self.package["dependencies"] = [
            {"name": "cc", "kind": "build"},
            {"name": "cc", "kind": "dev"},
        ]
        self.assert_problem("brings native code (cc)")
        self.package["dependencies"] = []
        self.write("lib/libthing.a", "!<arch>\n")
        self.assert_problem("brings native code (lib/libthing.a)")

    def test_a_linking_compiler_of_another_version_is_a_question(self):
        """A trial goes on, a release (`--release`) fails."""
        self.text("runtime", ISC)
        self.data["component"] = [
            {
                "name": "a runtime",
                "version": "11.0.1",
                "licence": "ISC",
                "source": "https://example.org/runtime",
                "why": "linked",
                "texts": ["runtime"],
                "probe": "some-gcc",
            }
        ]
        for major, questions in (("11", 0), ("12", 1)):
            told = mock.Mock(stdout=f"void declared (void);\n{major}\n")
            with mock.patch.object(notices.subprocess, "run", return_value=told):
                result = self.notices()
            self.assertEqual(len(result.open), questions, result.open)
            self.assertEqual(result.problems, [])

    def test_a_target_of_another_program_is_refused(self):
        with self.assertRaises(notices.Problem):
            notices.Notices(self.data, "client", LINUX)


class DataFile(unittest.TestCase):
    def test_every_entry_matches_a_lockfile_and_every_text_is_used(self):
        self.assertEqual(notices.stale(DATA), [])

    def test_an_entry_of_no_lockfile_is_stale(self):
        data = copy.deepcopy(DATA)
        data["crate"].append({"name": "graviola", "versions": ["0.0.1"]})
        data["native"][0]["version"] = "0.0.2"
        data["text"]["spare"] = {}
        problems = notices.stale(data)
        self.assertEqual(len(problems), 3, problems)
        self.assertIn("graviola 0.0.1", problems[0])
        self.assertIn("sdl3-src 0.0.2", problems[1])
        self.assertIn("spare is used by nothing", problems[2])

    def test_the_texts_are_the_reviewed_ones(self):
        for name, entry in DATA["text"].items():
            content = (notices.DATA.parent / entry["file"]).read_bytes()
            self.assertEqual(hashlib.sha256(content).hexdigest(), entry["sha256"], name)

    def test_the_toolchain_is_the_reviewed_one(self):
        toolchain = tomllib.loads((notices.ROOT / "rust-toolchain.toml").read_text("utf-8"))
        self.assertEqual(DATA["rust"]["channel"], toolchain["toolchain"]["channel"])


class LinkerMap(unittest.TestCase):
    LIB = f"/r/lib/rustlib/{LINUX}/lib"
    LLD = f"""             VMA              LMA     Size Align In
             270              270       18     8 .dynsym
             270              270       18     8 <internal>:(.dynsym)
             300              300       20    16 /t/deps/h3_server.0a.rcgu.o:(.text.main)
             320              320       20    16 {LIB}/libcompiler_builtins-0.rlib(x.o):(.text)
             340              340       20    16 {LIB}/self-contained/libc.a(a.lo):(.text)
             360              360        0    16 /t/deps/libempty.a(nothing.o):(.text)
             360              360       20    16 {{}}:(.text.f)
             360              360        8     1         f
"""
    GNU = """Discarded input sections

 .text          0x0000000000000000       0x10 /usr/lib/libnever.a(a.o)

Linker script and memory map

LOAD /usr/lib/libloaded.a
 .text          0x0000000140001000      0x4b0 /usr/lib/crt2.o
 .text$a_long_section_name
                0x0000000140002000       0x20 /usr/lib/libmingw32.a(lib64_a-merr.o)
 .idata$7       0x0000000140003000        0x4 C:\\t\\libwindows_sys-0a.rlib(ntdll.dlls00008.o)
 .bss           0x0000000140004000        0x0 /usr/lib/libempty.a(b.o)
                0x0000000140005000        0x4 LONG 0x0
 *fill*         0x0000000140005000        0x8
{}"""

    def unknown(self, text, target=LINUX):
        return notices.check_map(DATA, target, text)

    def test_llds_map(self):
        rest = "/t/deps/libthing-0a.rlib(thing.0a.rcgu.o)"
        self.assertEqual(self.unknown(self.LLD.format(rest)), [])
        for other in ("/usr/lib/libgcc_eh.a(unwind.o)", "/t/deps/libthing-0a.rlib(0a-code.o)"):
            self.assertEqual(
                self.unknown(self.LLD.format(other)), [other.replace("(unwind.o)", "")]
            )
        # The toolchain's own C library, not one of the machine's.
        self.assertEqual(
            self.unknown(self.LLD.format("/usr/lib/libc.a(exit.lo)")), ["/usr/lib/libc.a"]
        )

    def test_gnu_lds_map(self):
        windows = "x86_64-pc-windows-gnu"
        self.assertEqual(self.unknown(self.GNU.format(""), windows), [])
        line = " .text          0x0000000140006000       0x10 /usr/lib/libwinpthread.a(c.o)\n"
        self.assertEqual(self.unknown(self.GNU.format(line), windows), ["/usr/lib/libwinpthread.a"])


class Source(unittest.TestCase):
    COMMIT = "0123456789abcdef0123456789abcdef01234567"

    def test_a_release_names_the_source_beside_it(self):
        text = source.text(DATA, "server", LINUX, "0.2.0", self.COMMIT, release="v0.2.0")
        self.assertTrue(text.startswith(f"HoMMage server 0.2.0 for {LINUX}\n"))
        self.assertIn(f"\n    {self.COMMIT}\n", text)
        self.assertIn("hommage-0.2.0-source.tar.gz", text)
        self.assertIn("/releases/tag/v0.2.0\n", text)
        self.assertIn("musl-1.2.5.tar.gz", text)
        self.assertNotIn("trial", text)
        self.assertNotIn("LOCAL CHANGES", text)

    def test_a_trial_says_it_is_one(self):
        text = source.text(DATA, "server", LINUX, "0.2.0", self.COMMIT, changed=True)
        self.assertIn("This is a trial build and belongs to no release", text)
        self.assertIn("LOCAL CHANGES", text)
        self.assertNotIn("source.tar.gz", text)

    def test_windows_names_its_own_runtime(self):
        text = source.text(DATA, "server", "x86_64-pc-windows-gnu", "0.2.0", self.COMMIT)
        self.assertIn("/mingw-w64-v11.0.1.tar.bz2", text)
        self.assertIn("(libgcc), which the release's source archive leaves out", text)
        self.assertNotIn("musl", text)

    def test_a_release_of_a_changed_checkout_is_refused(self):
        for commit, release, changed in ((self.COMMIT, "v1", True), ("0123456", None, False)):
            with self.assertRaises(notices.Problem):
                source.text(DATA, "server", LINUX, "0.2.0", commit, release, changed)


if __name__ == "__main__":
    unittest.main()
