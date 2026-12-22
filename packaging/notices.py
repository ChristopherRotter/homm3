#!/usr/bin/env python3
"""The notices of a program this repository hands out in binary form (E22 M1 T4; ADR-0009; GPL
version 3, sections 4 to 6): what the program is passed on under, and everything that is linked into
it for one target beside its own code, with its licence, its copyright lines and the whole text of
the licence it is used under.

    packaging/notices.py --bin server --target x86_64-unknown-linux-musl --out NOTICES.txt
    packaging/notices.py --check [--bin server] [--release]
    packaging/notices.py --map FILE --target x86_64-unknown-linux-musl

`--out -` writes to standard output. `--check` makes the notices of every target of the program and
writes none; `--release` fails on an open licence question too. `--map` compares a linker's map of
the program with what the notices say is linked beside the crates.

What is linked comes from three places:

1. **The crates**: cargo's own resolution of the program for that target and its features, without
   dev- and build-dependencies and procedural macros (`cargo tree --edges normal,no-proc-macro`;
   `cargo metadata` unites the features of the whole workspace, so it only tells where a package's
   source is). The texts come from each package's own source.
2. **Rust's standard library**, from the toolchain's own files (`share/doc/rust`).
3. **What only a person can tell** (`notices.toml` beside this script): the platform's runtime, C
   code a build-dependency compiles in, a package without a licence text, a file with another
   licence than its package.

Nothing passes silently. An error: a licence `deny.toml` does not allow, in a package's manifest or
in one of its source files; anything linked, or anything `deny.toml` allows, that does not go with
the licence the program is passed on under (`[licence]`); a package without the text of its licence;
C code or a prebuilt library nobody reviewed; a part of the standard library not listed; an entry of
`notices.toml` that no longer applies.

cargo brings the packages that are not on this machine yet, dev-dependencies too, which a build of
the program leaves out; with all of them here it asks no network. Python 3.11 or later, its standard
library only.
"""

import argparse
import functools
import hashlib
import html
import json
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA = Path(__file__).resolve().parent / "notices.toml"
WIDTH = 100


class Problem(Exception):
    """What stops the notices, for the person who runs the script."""


# --- Licence expressions (SPDX) -----------------------------------------------------------------


def parse_expression(text):
    """An SPDX expression as `("or" | "and", parts)` or a licence's name, an exception with it. The
    old `MIT/Apache-2.0` is an `OR`, as cargo reads it."""
    tokens = re.findall(r"[()]|[^\s()]+", text.replace("/", " OR "))
    position = 0

    def peek():
        return tokens[position] if position < len(tokens) else None

    def take():
        nonlocal position
        token = peek()
        if token is None:
            raise Problem(f"not a licence expression: {text!r}")
        position += 1
        return token

    def atom():
        token = take()
        if token == "(":
            inner = level("OR")
            if take() != ")":
                raise Problem(f"not a licence expression: {text!r}")
            return inner
        if token == ")" or token.upper() in ("OR", "AND", "WITH"):
            raise Problem(f"not a licence expression: {text!r}")
        if (peek() or "").upper() == "WITH":
            take()
            return f"{token} WITH {take()}"
        return token

    def level(operator):
        parts = [atom() if operator == "AND" else level("AND")]
        while (peek() or "").upper() == operator:
            take()
            parts.append(atom() if operator == "AND" else level("AND"))
        return parts[0] if len(parts) == 1 else (operator.lower(), parts)

    parsed = level("OR")
    if peek() is not None:
        raise Problem(f"not a licence expression: {text!r}")
    return parsed


def choose(expression, allowed):
    """The licences taken of an expression, or None when it cannot be met: of an `OR` the
    alternative whose licences stand first in `allowed` (the allowlist's order, MIT first)."""
    if isinstance(expression, str):
        return [expression] if expression in allowed else None
    operator, parts = expression
    chosen = [choose(part, allowed) for part in parts]
    if operator == "and":
        if None in chosen:
            return None
        return sorted({name for part in chosen for name in part}, key=allowed.index)
    met = [part for part in chosen if part is not None]
    return min(met, key=lambda part: [allowed.index(name) for name in part], default=None)


def licences_in(text):
    """The licences whose text a file holds, by phrases only that licence has."""
    plain = " ".join(re.sub(r"[^\w.,\s-]", " ", text).lower().split())
    found = set()
    grants = plain.count("permission is hereby granted, free of charge")
    keeps = plain.count("permission notice shall be included in")
    if keeps:
        found.add("MIT")
    if grants > keeps:
        found.add("MIT-0")
    if "terms and conditions for use, reproduction, and distribution" in plain:
        found.add("Apache-2.0")
    for grant in re.finditer(
        r"permission to use, copy, modify, and(?: or)? distribute this software for any purpose "
        r"with or without fee is hereby granted(, provided)?",
        plain,
    ):
        found.add("ISC" if grant[1] else "0BSD")
    if "redistribution and use in source and binary forms" in plain:
        endorse = "endorse or promote products derived from" in plain
        found.add("BSD-3-Clause" if endorse else "BSD-2-Clause")
    for phrase, name in (
        ("altered source versions must be plainly marked", "Zlib"),
        ("this is free and unencumbered software released into the public domain", "Unlicense"),
        ("cc0 1.0 universal", "CC0-1.0"),
        ("boost software license - version 1.0", "BSL-1.0"),
        ("unicode license v3", "Unicode-3.0"),
        ("unicode, inc. license agreement - data files and software", "Unicode-DFS-2016"),
    ):
        if phrase in plain:
            found.add(name)
    return found


# --- A package's source -------------------------------------------------------------------------

NOTICE_FILE = re.compile(
    r"(?:un)?licen[cs]e|copying|copyright|notice|patents|authors|contributors", re.I
)
SOURCE_FILE = re.compile(r"\.(?:rs|c|cc|cpp|h|hpp|inc|s|asm|m)$", re.I)
PREBUILT_FILE = re.compile(r"\.(?:a|lib|o|obj|so|dll|dylib)$", re.I)
# Folders of a package that are not compiled into the program.
NOT_LINKED = {"tests", "benches", "examples", "fuzz", "ci", "docs", "testdata"}
COMMENT = re.compile(r"^\s*(?://[/!]?|/?\*+!?|#|;)\s?(.*?)\s*(?:\*/)?$")
COPYRIGHT = re.compile(r"^(?:portions )?(?:copyright\b|\(c\)|©)\W*(?:\(c\)|©)?[\s:,]*[\w<(]", re.I)
SPDX = re.compile(r"SPDX-License-Identifier:\s*(.+?)\s*$")


def read(path):
    """A text with LF line ends, no spaces at the lines' ends and no empty lines around it."""
    text = Path(path).read_bytes().decode("utf-8", "replace").lstrip("\ufeff")
    lines = [line.rstrip() for line in text.replace("\r\n", "\n").split("\n")]
    return "\n".join(lines).strip("\n") + "\n"


@functools.cache
def scan(folder):
    """What a package's folder tells: its notice files at the top (name to text), the copyright
    lines of its linked source files, each file's own licence expression, prebuilt libraries."""
    folder = Path(folder)
    notices, copyrights, licences, prebuilt = {}, {}, {}, []
    for path in sorted(folder.iterdir()):
        if path.is_file() and NOTICE_FILE.match(path.name) and not SOURCE_FILE.search(path.name):
            notices[path.name] = read(path)
    for parent, folders, files in os.walk(folder):
        folders[:] = sorted(f for f in folders if f not in NOT_LINKED and not f.startswith("."))
        for name in sorted(files):
            path = Path(parent, name)
            relative = path.relative_to(folder).as_posix()
            if PREBUILT_FILE.search(name):
                prebuilt.append(relative)
            if not SOURCE_FILE.search(name):
                continue
            text = path.read_bytes()
            if b"opyright" not in text and b"SPDX-" not in text and b"(c)" not in text.lower():
                continue
            for line in text.decode("utf-8", "replace").splitlines():
                comment = COMMENT.match(line)
                if not comment:
                    continue
                if spdx := SPDX.search(comment[1]):
                    licences[relative] = spdx[1]
                elif COPYRIGHT.match(comment[1]):
                    copyrights.setdefault(" ".join(comment[1].split()), relative)
    return notices, tuple(copyrights), licences, prebuilt


# --- Cargo --------------------------------------------------------------------------------------


def run(*command, cwd=ROOT):
    result = subprocess.run(command, cwd=cwd, capture_output=True, text=True, encoding="utf-8")
    if result.returncode != 0:
        raise Problem(f"{' '.join(command)}:\n{result.stderr.strip()}")
    return result.stdout


def metadata(manifest, *arguments):
    """Every package of a workspace, as cargo describes it."""
    command = "cargo metadata --locked --format-version 1".split()
    return json.loads(run(*command, *arguments, cwd=(ROOT / manifest).parent))["packages"]


def linked_packages(manifest, package, target):
    """The packages cargo links into `package` for `target`, as `cargo build -p` resolves it."""
    command = "cargo tree --locked --prefix none --no-dedupe --format {p}".split()
    command += ["--edges", "normal,no-proc-macro", "--package", package, "--target", target]
    names = set()
    for line in run(*command, cwd=(ROOT / manifest).parent).splitlines():
        if line.strip() and "(proc-macro)" not in line:
            name, version = line.split()[:2]
            names.add((name, version.removeprefix("v")))
    packages = metadata(manifest, "--filter-platform", target)
    packages = {(p["name"], p["version"]): p for p in packages}
    return [packages[key] for key in sorted(names)]


def locked(program):
    """The packages of a workspace's lockfile, by name and version."""
    lock = tomllib.loads((ROOT / program["manifest"]).with_name("Cargo.lock").read_text("utf-8"))
    return {(package["name"], package["version"]) for package in lock["package"]}


# --- The notices --------------------------------------------------------------------------------


class Part:
    """One thing linked into the program: its line in the list and its texts."""

    def __init__(self, name, version, licence, taken, source):
        self.name, self.version = name, version
        self.licence, self.taken, self.source = licence, taken, source
        self.lines, self.texts = [], []


class Notices:
    """The notices of one program for one target; `problems` holds what is wrong with them."""

    def __init__(self, data, program, target):
        self.data, self.program, self.target = data, program, target
        self.facts = data["program"][program]
        self.problems, self.open = [], []
        self.crates, self.platform = [], []
        if target not in self.facts["targets"]:
            raise Problem(f"no target of {self.facts['package']}: {target} ({DATA.name})")
        policy = tomllib.loads((ROOT / self.facts["deny"]).read_text("utf-8"))
        self.allowed = policy["licenses"]["allow"]
        for package in linked_packages(self.facts["manifest"], self.facts["package"], target):
            self.package(package)
        self.rust()
        for component in data.get("component", []):
            if applies(component, target):
                self.component(component)

        self.fits()

    def problem(self, text):
        self.problems.append(f"{self.target}: {text}")

    def question(self, name, entry):
        if "open" in entry:
            self.open.append(f"{name}: {entry['open']}")

    def fits(self):
        """The program is passed on under one licence (`[licence]`): everything in it, and whatever
        the allowlist lets in, goes with that one."""
        policy = [(self.facts["deny"], self.allowed)]
        policy += [(f"{part.name} {part.version}".rstrip(), part.taken) for part in self.crates]
        policy += [(f"{part.name} {part.version}".rstrip(), part.taken) for part in self.platform]
        policy += [("Rust's standard library", self.data["rust"]["holds"])]
        for entry in self.data.get("ported", []):
            if self.program in entry["programs"]:
                policy.append((entry["name"], [entry["licence"]]))
        for name, licences in policy:
            for one in " AND ".join(licences).split(" AND "):
                self.fit(name, one)

    def fit(self, name, licence):
        ours = self.data["licence"]
        if not {licence, licence.split(" WITH ")[0]} & set(ours["goes_with"]):
            self.problem(
                f"{name}: {licence} is not known to go with {ours['name']}, which the program is "
                f"passed on under ({DATA.name}'s [licence])"
            )

    # The crates.

    def package(self, package):
        if package["source"] is None:
            if package["license"] != "GPL-2.0-or-later":
                self.problem(f"{package['name']}: the project's own crate has another licence")
            return
        name, version = package["name"], package["version"]
        folder = Path(package["manifest_path"]).parent
        notices, copyrights, licences, prebuilt = scan(folder)
        entry = self.reviewed(name, version)
        if not package["license"]:
            self.problem(f"{name} {version}: its manifest names no licence")
            return
        expression = parse_expression(package["license"])
        prefer = [entry["choose"]] if entry and "choose" in entry else []
        taken = choose(expression, prefer + [a for a in self.allowed if a not in prefer])
        if taken is None or not set(taken) <= set(self.allowed):
            self.problem(
                f"{name} {version}: {package['license']} is not among the licences of "
                f"{self.facts['deny']}"
            )
            return
        part = Part(name, version, package["license"], taken, package["repository"] or "")
        self.crates.append(part)
        self.texts(part, entry, notices)
        self.files(part, entry, licences)
        self.compiled(package, prebuilt)
        known = " ".join(text for _, text in part.texts).lower()
        lines = [line for line in copyrights if line.lower() not in known]
        if not any(COPYRIGHT.match(line.strip()) for _, t in part.texts for line in t.split("\n")):
            authors = ", ".join(re.sub(r"\s*<[^>]*>", "", a) for a in package["authors"])
            if authors:
                part.lines.append(f"Authors: {authors}")
        part.lines += lines

    def reviewed(self, name, version):
        for entry in self.data.get("crate", []):
            if entry["name"] == name and version in entry["versions"]:
                return entry
        return None

    def texts(self, part, entry, notices):
        """The package's own files that hold the licences taken, and those that hold no licence's
        text (a `COPYRIGHT`, a `NOTICE`); a reviewed text where it ships none."""
        for name, text in notices.items():
            found = licences_in(text)
            if not found or found & set(part.taken):
                part.texts.append((f"{part.name} {part.version}, {name}", text))
        missing = set(part.taken) - {name for _, text in part.texts for name in licences_in(text)}
        if entry and "texts" in entry:
            if not missing:
                self.problem(
                    f"{part.name} {part.version} ships its licence's text now: {DATA.name}'s "
                    "`texts` are stale"
                )
            for text in entry["texts"]:
                part.texts.append(self.committed(text))
            missing -= {name for _, text in part.texts for name in licences_in(text)}
        if missing:
            self.problem(
                f"{part.name} {part.version} ships no text of {', '.join(sorted(missing))}: "
                f"review it and add an entry to {DATA.name}"
            )

    def files(self, part, entry, licences):
        """A source file whose own licence the package's texts do not cover needs a review."""
        name = f"{part.name} {part.version}"
        reviewed = {f["path"]: f for f in entry.get("file", [])} if entry else {}
        for path, expression in licences.items():
            known = reviewed.pop(path, None)
            covered = choose(parse_expression(expression), part.taken) is not None
            if known and (covered or known["licence"] != expression):
                self.problem(f"{name}, {path} is {expression} now: its entry is stale")
            elif known and applies(known, self.target):
                self.fit(f"{name}, {path}", expression)
                allowed = choose(parse_expression(expression), self.allowed) is not None
                if not allowed and not {"open", "decided"} & set(known):
                    self.problem(
                        f"{name}, {path}: {expression} is not among the licences of "
                        f"{self.facts['deny']}, so the user decides: {DATA.name}'s entry says "
                        "`open`, then `decided`"
                    )
                part.lines.append(f"{path} alone is under {expression}: {known['why']}")
                part.texts.append(self.committed(known["text"]))
                self.question(f"{name}, {path} ({expression})", known)
            elif not known and not covered:
                self.problem(
                    f"{name}, {path} is {expression}, not {' and '.join(part.taken)} as the "
                    f"package: review it and add an entry to {DATA.name}"
                )
        for path in reviewed:
            self.problem(f"{name} has no {path} with a licence: its entry is stale")

    def compiled(self, package, prebuilt):
        """C code a build script compiles in, and prebuilt libraries: linked, but no crate cargo
        lists; each needs a reviewed entry (`[[native]]`)."""
        name = package["name"]
        builders = {"cc", "cmake", "autotools", "pkg-config", "bindgen", "nasm-rs"}
        needs = [
            d["name"]
            for d in package["dependencies"]
            if d["kind"] == "build" and (d["name"] in builders or d["name"].endswith("-src"))
        ]
        if not (package["links"] or needs or prebuilt):
            return
        entries = [e for e in self.data.get("native", []) if e["linked_by"] == name]
        if not entries:
            what = (
                f"links {package['links']}" if package["links"] else ", ".join(needs + prebuilt[:3])
            )
            self.problem(
                f"{name} {package['version']} brings native code ({what}): review it and add a "
                f"[[native]] entry to {DATA.name}"
            )
        for entry in entries:
            self.native(entry)

    def native(self, entry):
        name, version = entry["name"], entry["version"]
        found = [p for p in metadata(self.facts["manifest"]) if p["name"] == name]
        if [p["version"] for p in found] != [version]:
            self.problem(f"{name} is not at {version}: its entry in {DATA.name} is stale")
            return
        folder = Path(found[0]["manifest_path"]).parent
        part = Part(name, version, entry["licence"], [entry["licence"]], entry["source"])
        part.lines.append(entry["why"])
        for text in entry["texts"]:
            if not (folder / text).is_file():
                self.problem(f"{name} {version} has no {text}: its entry in {DATA.name} is stale")
                continue
            part.texts.append((f"{name} {version}, {text}", read(folder / text)))
        part.texts += [self.committed(text) for text in entry.get("committed", [])]
        self.question(f"{name} {version}", entry)
        self.platform.append(part)

    # Rust's standard library and the platform's runtime.

    def rust(self):
        facts = self.data["rust"]
        toolchain = tomllib.loads((ROOT / "rust-toolchain.toml").read_text("utf-8"))["toolchain"]
        if toolchain["channel"] != facts["channel"]:
            self.problem(
                f"the toolchain is {toolchain['channel']}, the standard library's parts and the "
                f"runtime were reviewed for {facts['channel']}: review {DATA.name}'s [rust] and "
                "[[component]] entries (its header says how)"
            )
            return
        release, sysroot = rustc()
        if release != facts["channel"]:
            self.problem(f"rustc is {release}, not the pinned {facts['channel']}")
            return
        documents = sysroot / "share/doc/rust"
        if not (documents / "COPYRIGHT.html").is_file():
            self.problem(f"the toolchain has no {documents}/COPYRIGHT.html: use rustup's")
            return
        part = Part("Rust's standard library", release, facts["licence"], ["MIT"], facts["source"])
        part.lines += facts["copyright"]
        for name in facts["texts"]:
            part.texts.append((f"Rust {release}, {name}", read(documents / name)))
        for text in facts["committed"]:
            part.texts.append(self.committed(text))
        self.platform.append(part)
        crates = toolchain_crates(documents / "COPYRIGHT.html")
        for name in facts["crates"]:
            if name not in crates:
                self.problem(f"Rust {release} has no {name}: {DATA.name}'s [rust] crates are stale")
                continue
            licence, files = crates[name]
            taken = choose(parse_expression(licence), self.allowed)
            crate, version = name.rsplit("-", 1)
            if taken is None:
                self.problem(f"{name} in Rust's standard library: {licence} is not allowed")
                continue
            inner = Part(
                f"{crate} (in Rust's standard library)",
                version,
                licence,
                taken,
                f"https://crates.io/crates/{crate}/{version}",
            )
            for file, text in files.items():
                found = licences_in(text)
                if not found or found & set(taken):
                    inner.texts.append((f"{crate} {version}, {file}", text))
            if set(taken) - {name for _, text in inner.texts for name in licences_in(text)}:
                self.problem(f"{name} in Rust's standard library: the toolchain has no text of it")
            self.platform.append(inner)
        self.sysroot(sysroot, facts)

    def sysroot(self, sysroot, facts):
        """The target's standard library as installed holds the parts listed, no other."""
        folder = sysroot / "lib/rustlib" / self.target / "lib"
        if not folder.is_dir():
            self.unseen = True
            return
        there = {re.sub(r"^lib(.+)-[0-9a-f]+\.rlib$", r"\1", p.name) for p in folder.glob("*.rlib")}
        listed = {name.rsplit("-", 1)[0].replace("-", "_") for name in facts["crates"]}
        for name in sorted(there - listed - set(facts["in_tree"]) - set(facts["unlinked"])):
            self.problem(f"Rust's standard library for this target has a part not listed: {name}")

    unseen = False

    def component(self, entry):
        name, version = entry["name"], entry.get("version", "")
        part = Part(name, version, entry["licence"], [entry["licence"]], entry["source"])
        part.lines.append(entry["why"])
        for text in entry["texts"]:
            part.texts.append(self.committed(text))
        self.question(name, entry)
        if library := entry.get("library"):
            path = rustc()[1] / "lib/rustlib" / self.target / "lib" / library
            if not path.is_file():
                self.unseen = True
            elif f"\0{version}\0".encode() not in path.read_bytes():
                self.problem(f"{name} in the toolchain is not {version}: its entry is stale")
        if probe := entry.get("probe"):
            self.probe(name, version, probe)
        self.platform.append(part)

    def probe(self, name, version, compiler):
        """The runtime of the C compiler that links here is the version reviewed (MinGW-w64: its
        major number). A trial's build may differ, a release's not."""
        source = "#include <_mingw.h>\n__MINGW64_VERSION_MAJOR\n"
        try:
            told = subprocess.run(
                (compiler, "-E", "-P", "-"),
                input=source,
                capture_output=True,
                text=True,
                check=True,
            ).stdout.split()
        except (OSError, subprocess.CalledProcessError):
            self.unseen = True
            return
        if (there := told[-1]) != version.split(".")[0]:
            self.open.append(
                f"{name}: reviewed is {version}, this machine's {compiler} has {there}"
            )

    def committed(self, name):
        """A text of this repository, by its name in `[text]`, its hash checked."""
        entry = self.data["text"][name]
        path = DATA.parent / entry["file"]
        text = read(path)
        if hashlib.sha256(path.read_bytes()).hexdigest() != entry["sha256"]:
            self.problem(
                f"{entry['file']} is not the text that was reviewed ({DATA.name}'s sha256)"
            )
        return entry["of"], text

    # The file.

    def render(self):
        """The notices as text: the same bytes for the same lockfile, toolchain and data."""
        texts, order = {}, []
        for part in self.crates + self.platform:
            for title, text in part.texts:
                if text not in texts:
                    texts[text] = (len(order) + 1, [])
                    order.append(text)
                if title not in texts[text][1]:
                    texts[text][1].append(title)
        package = self.facts["package"]
        out = [f"NOTICES of {package} for {self.target}", ""]
        out += [*statement(self.data), "", *paragraphs(self.data["words"]["program"])]
        for entry in self.data.get("ported", []):
            if self.program in entry["programs"]:
                out += ["", *wrap(f"{entry['name']}: {entry['why']}", "- ")]
        out += ["", *paragraphs(self.facts.get("packs", self.data["words"]["packs"]))]
        out += ["", *paragraphs(self.data["words"]["list"])]
        for title, parts in (
            ("Rust packages", self.crates),
            ("The standard library and the platform's runtime", self.platform),
        ):
            out += ["", "", title, "=" * len(title)]
            for part in parts:
                numbers = sorted({texts[text][0] for _, text in part.texts})
                used = " and ".join(part.taken)
                licence = (
                    part.licence if part.licence == used else f"{part.licence}; used under {used}"
                )
                out += [
                    "",
                    f"{part.name} {part.version}".rstrip(),
                    *wrap(f"Licence: {licence}", "  ", "    "),
                ]
                if part.source:
                    out.append(f"  Source: {part.source}")
                for line in part.lines:
                    out += wrap(line, "  ", "    ")
                label = "Text" if len(numbers) == 1 else "Texts"
                out.append(f"  {label}: {', '.join(map(str, numbers))}")
        out += ["", "", "The texts", "========="]
        for text in order:
            number, titles = texts[text]
            out += [
                "",
                "-" * WIDTH,
                *wrap(f"Text {number}: {'; '.join(titles)}", "", "  "),
                "-" * WIDTH,
                "",
            ]
            out.append(text.rstrip("\n"))
        return "\n".join(out) + "\n"


def statement(data, who="This program is", its="Its own"):
    """What the program is passed on under and what its source is, in the words every package and
    page has."""
    return wrap(
        f"{who} {data['licence']['words'].strip()} {its} {data['licence']['source'].strip()}", ""
    )


def wrap(text, first, rest=None):
    """A line broken at spaces to the file's width."""
    rest = " " * len(first) if rest is None else rest
    lines, line = [], first
    for word in text.split():
        if line.strip() not in ("", "-") and len(line) + 1 + len(word) > WIDTH:
            lines.append(line)
            line = rest
        line += word if line == rest or line == first else f" {word}"
    return [*lines, line]


def paragraphs(text):
    lines = []
    for paragraph in text.strip().split("\n\n"):
        lines += [*([""] if lines else []), *wrap(paragraph, "")]
    return lines


def applies(entry, target):
    return target in entry.get("targets", [target])


@functools.cache
def rustc():
    """The toolchain cargo uses here: its version and its folder."""
    version = run("rustc", "--version").split()[1]
    return version, Path(run("rustc", "--print", "sysroot").strip())


@functools.cache
def toolchain_crates(path):
    """The crates of the toolchain's `COPYRIGHT.html`, by `name-version`: the licence and the
    files. (`COPYRIGHT-library.html` leaves out some that the library links, 1.97.0.)"""
    crates = {}
    for block in path.read_text("utf-8").split("<h3>")[1:]:
        title = html.unescape(re.sub(r"<[^>]*>", "", block.split("</h3>")[0])).split()[-1]
        licence = re.search(r"<b>License:</b>(.*?)</p>", block, re.S)
        files = {}
        for name, text in re.findall(
            r"<summary><code>(.*?)</code></summary>\s*<pre>\n?(.*?)</pre>", block, re.S
        ):
            lines = [line.rstrip() for line in html.unescape(text).split("\n")]
            files[html.unescape(name)] = "\n".join(lines).strip("\n") + "\n"
        crates[title] = (html.unescape(licence[1]).strip() if licence else "", files)
    return crates


# --- The linker's map ---------------------------------------------------------------------------


def map_inputs(text):
    """The object files a linker's map names as linked, a library's as `library(member)`. GNU ld's
    and lld's forms."""
    marker = "Linker script and memory map"
    if marker in text:
        # GNU ld: ` section  0xADDRESS  0xSIZE  path`, a long section's name on a line of its own;
        # before the marker it lists what it discarded.
        text = text[text.index(marker) :]
        found = re.findall(
            r"^ (?:\S+\n?)?[ \t]+0x[0-9a-f]+[ \t]+0x([0-9a-f]+)[ \t]+"
            r"(\S.*\.(?:o|obj|a|lib|rlib)(?:\(.*\))?)$",
            text,
            re.M,
        )
    else:
        # lld: `VMA LMA Size Align  path:(section)`.
        found = re.findall(
            r"^\s*[0-9a-f]+\s+[0-9a-f]+\s+([0-9a-f]+)\s+\d+\s+(\S.*?):\(.*\)$", text, re.M
        )
    return {path.replace("\\", "/") for size, path in found if int(size, 16)} - {"<internal>"}


def check_map(data, target, text):
    """What the map links that is neither a crate's Rust code nor a reviewed library (`linked` in
    the data file: the names, `self-contained/` before those of the toolchain's own folder)."""
    known = set(data["rust"]["linked"])
    for component in data["component"]:
        if applies(component, target):
            known |= set(component["linked"])
    # C code cargo keeps in the library of the crate that brings it.
    native = {library for entry in data["native"] for library in entry["linked"]}
    unknown = set()
    for path in map_inputs(text):
        library, _, member = path.removesuffix(")").partition("(")
        name = library.rsplit("/", 1)[-1]
        # A crate's code, and the stubs rustc makes to import from Windows' own DLLs; C code a build
        # script put into a crate's library has another name.
        if re.search(r"\.rcgu\.o$|\.dll(?:h|t|s\d+)\.o$", member or name):
            continue
        if f"/lib/rustlib/{target}/lib/" in library:
            name = re.sub(r"-[0-9a-f]+\.rlib$", ".rlib", name)
            if "/self-contained/" in library:
                name = f"self-contained/{name}"
        if name not in known and re.sub(r"-[0-9a-f]+\.rlib$", ".rlib", name) not in native:
            unknown.add(path if name.endswith(".rlib") else library)
    return sorted(unknown)


# --- The command --------------------------------------------------------------------------------


def stale(data):
    """Entries of the data file that match no lockfile of the repository."""
    everything = set().union(*(locked(program) for program in data["program"].values()))
    problems = []
    entries = [(e["name"], v) for e in data.get("crate", []) for v in e["versions"]]
    entries += [(e["name"], e["version"]) for e in data.get("native", [])]
    for name, version in entries:
        if (name, version) not in everything:
            problems.append(f"no lockfile has {name} {version}: its entry in {DATA.name} is stale")
    texts = {name for entry in data.get("crate", []) for name in entry.get("texts", [])}
    texts |= {file["text"] for entry in data.get("crate", []) for file in entry.get("file", [])}
    texts |= {name for entry in data["component"] for name in entry["texts"]}
    texts |= {name for entry in data["native"] for name in entry["committed"]}
    texts |= {*data["rust"]["committed"], data["licence"]["text"]}
    problems += [
        f"{DATA.name}'s text {name} is used by nothing"
        for name in sorted(set(data["text"]) - texts)
    ]
    return problems


def main(arguments):
    parser = argparse.ArgumentParser(prog="notices.py", description=__doc__.split("\n\n")[0])
    parser.add_argument("--bin", default="server", help="the program: server (default) or client")
    parser.add_argument("--target", help="the target's triple")
    parser.add_argument("--out", help="the file to write, `-` for standard output")
    parser.add_argument("--check", action="store_true", help="check the notices of every target")
    parser.add_argument("--release", action="store_true", help="fail on open licence questions")
    parser.add_argument("--map", help="a linker's map of the program to compare")
    options = parser.parse_args(arguments)
    data = tomllib.loads(DATA.read_text("utf-8"))
    if options.bin not in data["program"]:
        parser.error(f"no program {options.bin}: {', '.join(data['program'])}")
    if options.map:
        if not options.target:
            parser.error("--map needs --target")
        unknown = check_map(data, options.target, Path(options.map).read_text("utf-8", "replace"))
        for path in unknown:
            print(f"notices: linked, but in no notice: {path}", file=sys.stderr)
        return 1 if unknown else 0
    if options.check == bool(options.target and options.out):
        parser.error("either --check, or --target and --out")
    targets = [options.target] if options.target else data["program"][options.bin]["targets"]
    problems, questions, result = stale(data), {}, None
    for target in targets:
        result = Notices(data, options.bin, target)
        problems += result.problems
        for question in result.open:
            questions.setdefault(question, []).append(target)
        if options.check:
            size = len(result.render())
            print(
                f"notices: {options.bin}, {target}: {len(result.crates)} crates, "
                f"{len(result.platform)} other parts, {size // 1024} KiB"
                + (" (its toolchain is not installed: not compared)" if result.unseen else "")
            )
    for question, where in questions.items():
        print(f"notices: OPEN licence question ({', '.join(where)}): {question}", file=sys.stderr)
    for problem in problems:
        print(f"notices: {problem}", file=sys.stderr)
    if problems or (options.release and questions):
        return 1
    if options.out == "-":
        sys.stdout.write(result.render())
    elif options.out:
        Path(options.out).write_text(result.render(), encoding="utf-8", newline="\n")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except Problem as problem:
        print(f"notices: {problem}", file=sys.stderr)
        sys.exit(1)
