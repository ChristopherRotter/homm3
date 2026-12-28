#!/usr/bin/env python3
"""Checks what is in a server's archive (E22 M1 T3), without unpacking or network:

    test-archive.py <archive>... [--forbid TEXT]... [--release | --local]

The archive holds what this file lists and nothing else: a new file, pack or folder is added here on
purpose or fails. So nothing of the original game (`original-data/`, maps, archives, pictures: none
has a name allowed here), no file of the builder's and no path of its machine goes out. Also checked:
the .sha256 beside it, one top folder of the archive's name, the owners, modes, times and order that
make its bytes repeatable, the program (its target; on Linux static) and the texts that must say
something. `--forbid` names a text no file may hold, as a build directory. `--release` asks for an
archive that belongs to a release, as one that is published must; `--local` lets one of a changed
checkout, or with a stand-in for its notices, pass. Its own tests: packaging/tests/test_archive.py.
"""

import argparse
import hashlib
import re
import struct
import sys
import tarfile
import tomllib
import zipfile
from pathlib import Path

NAME = re.compile(r"(hommage-server-(\d+\.\d+\.\d+)-([a-z0-9_-]+))\.(tar\.gz|zip)")

# Each target's archive and program: its ELF machine, or none for Windows' PE.
TARGETS = {
    "x86_64-unknown-linux-musl": ("tar.gz", "hommage-server", 62),
    "aarch64-unknown-linux-musl": ("tar.gz", "hommage-server", 183),
    "x86_64-pc-windows-gnu": ("zip", "hommage-server.exe", None),
}

# The GPL's versions 3, the program's, and 2, its source's: every archive holds both, word for word.
LICENCES = {
    "LICENSE-GPL-3.txt": "3972dc9744f6499f0f9b2dbf76696f2ae7ad8af9b23dde66d6af86c9dfb36986",
    "LICENSE-GPL-2.txt": "8177f97513213526df2cf6184d8ff986c675afb514d4e68a404010521b880643",
}
# What each text that says something of the licence says, whatever its lines and marks: the words of
# packaging/notices.toml's [licence]. And what none may say: it was the programs' licence once.
UNDER = (
    "free software under the GNU General Public License, version 3 (LICENSE-GPL-3.txt), without any warranty.",
    "own source is under version 2 of that licence or, at your option, any later version (LICENSE-GPL-2.txt).",
)
NO_LONGER = re.compile(r"version 2 or (?:later|\(at your option\))", re.I)

# The files every archive has, beside the program and, on Linux, the unit.
REQUIRED = {
    "server.toml", "example.toml", "README.md", "NOTICES.txt", "SOURCE.txt", "Cargo.lock", *LICENCES,
    "scenarios/field.toml",
    *(f"packs/{pack}/{part}.toml" for pack in ("base", "ab", "sod", "synthetic") for part in ("core", "battle", "adventure")),
    "packs/synthetic/scenarios/duel.toml",
}

# What else may be in it.
ALLOWED = [re.compile(pattern) for pattern in (
    r"scenarios/[a-z0-9-]+\.toml",
    r"packs/README\.md",
    r"packs/(base|ab|sod|synthetic|synthetic-ext)/(core|battle|adventure|towns|rmg|rmg-presets|rmg-look)\.toml",
    r"packs/synthetic/scenarios/[a-z0-9-]+\.toml",
    # The portal (E21): no picture or font yet, so none is allowed.
    r"web/([A-Za-z0-9_-]+/)*[A-Za-z0-9_.-]+\.(html|js|css|svg|json|txt|webmanifest)",
)]

# A path of the machine it was built on. The compiler's own (/rustc/<hash>) is everybody's.
MACHINE = re.compile(
    rb"/(?:home|Users)/[A-Za-z0-9._-]+/|/root/|(?<![A-Z])[A-Z]:[/\\]+(?:Users|a)[/\\]|\.cargo[/\\]+registry|\.rustup[/\\]", re.I)


class Entry:
    def __init__(self, name, folder, mode, owner, time, data):
        self.name, self.folder, self.mode, self.owner, self.time, self.data = name, folder, mode, owner, time, data


def read(archive, kind):
    """The archive's entries as it holds them, and what is wrong with their form."""
    found, wrong = [], []
    if kind == "zip":
        with zipfile.ZipFile(archive) as pack:
            for info in pack.infolist():
                mode, folder = info.external_attr >> 16, info.is_dir()
                if (mode & 0o170000) != (0o040000 if folder else 0o100000):
                    wrong.append(f"{info.filename}: neither a file nor a directory")
                found.append(Entry(info.filename.rstrip("/"), folder, mode & 0o7777, (0, 0, "", ""), info.date_time, pack.read(info)))
    else:
        if archive.read_bytes()[3:8] != b"\0\0\0\0\0":
            wrong.append("the gzip header names a file or a time")
        with tarfile.open(archive, "r:gz") as tar:
            for info in tar:
                if not (info.isfile() or info.isdir()):
                    wrong.append(f"{info.name}: neither a file nor a directory")
                data = tar.extractfile(info).read() if info.isfile() else b""
                owner = (info.uid, info.gid, info.uname, info.gname)
                found.append(Entry(info.name, info.isdir(), info.mode, owner, info.mtime, data))
    return found, wrong


def program(data, machine):
    """What is wrong with the program of a target."""
    if machine is None:
        header = struct.unpack_from("<I", data, 0x3C)[0] if data[:2] == b"MZ" and len(data) > 0x40 else 0
        if data[header:header + 6] != b"PE\0\0\x64\x86":
            yield "not a Windows program for x86_64"
        return
    if data[:6] != b"\x7fELF\x02\x01" or struct.unpack_from("<H", data, 18)[0] != machine:
        yield "not a Linux program for the target"
        return
    start, size, count = struct.unpack_from("<Q", data, 32)[0], *struct.unpack_from("<HH", data, 54)
    if any(struct.unpack_from("<I", data, start + size * i)[0] == 3 for i in range(count)):
        yield "not static: it asks for a loader (PT_INTERP)"


def check(archive, forbidden=(), release=False, local=False):
    """Everything wrong with `archive`."""
    match = NAME.fullmatch(archive.name)
    if not match or match[3] not in TARGETS or TARGETS[match[3]][0] != match[4]:
        return [f"{archive.name}: not an archive's name (hommage-server-<version>-<target>)"]
    top, version, target, kind = match.groups()
    _, binary, machine = TARGETS[target]
    wrong = []
    say = wrong.append

    sums = archive.with_name(archive.name + ".sha256")
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    if not sums.is_file() or sums.read_bytes() != f"{digest}  {archive.name}\n".encode():
        say(f"{sums.name}: missing, or another file's")

    found, form = read(archive, kind)
    wrong += form
    names = [entry.name for entry in found]
    if names != sorted(set(names)):
        say("its entries are not in the order of their names, each once")
    if len({entry.time for entry in found}) != 1:
        say("its entries' times differ")
    unit = set() if machine is None else {"hommage-server.service"}
    required = REQUIRED | {binary} | unit
    folders = {top}
    files = {}
    for entry in found:
        name = entry.name.removeprefix(top + "/")
        if entry.name == top and entry.folder:
            continue
        if name == entry.name or name.startswith("/") or "\\" in name or ".." in name.split("/"):
            say(f"{entry.name}: outside the folder {top}")
        if entry.owner[:2] != (0, 0) or any(entry.owner[2:]):
            say(f"{name}: owned by {entry.owner}")
        if entry.mode != (0o755 if entry.folder or name == binary else 0o644):
            say(f"{name}: mode {entry.mode:o}")
        if entry.folder:
            folders.add(entry.name)
            continue
        files[name] = entry.data
        if name not in required and not any(pattern.fullmatch(name) for pattern in ALLOWED):
            say(f"{name}: not expected in an archive (packaging/test-archive.py lists what is)")
        if name != binary:
            try:
                if "\0" in entry.data.decode() or b"\r" in entry.data:
                    say(f"{name}: a text with NUL or carriage returns")
            except UnicodeDecodeError:
                say(f"{name}: not a text")
        if path := MACHINE.search(entry.data):
            say(f"{name}: a path of the machine it was built on: {entry.data[path.start():path.start() + 80]!r}")
        for text in forbidden:
            if text.encode() in entry.data:
                say(f"{name}: holds {text!r}")
    for name in sorted(required - files.keys()):
        say(f"{name}: missing")
    # A folder is there for its files: none of its own.
    needed = {f"{top}/{parent.as_posix()}" for name in files for parent in Path(name).parents if parent.name}
    for name in sorted(folders - needed - {top}):
        say(f"{name}: an empty folder")

    if binary in files:
        wrong += [f"{binary}: {why}" for why in program(files[binary], machine)]
    for name in ("server.toml", "example.toml"):
        try:
            config = tomllib.loads(files.get(name, b"").decode())
        except (tomllib.TOMLDecodeError, UnicodeDecodeError) as error:
            say(f"{name}: {error}")
            continue
        scenarios = [offer["scenario"] for offer in config.get("offer", [])]
        scenarios += [path for ladder in config.get("ladder", []) for path in ladder["scenarios"]]
        for path in scenarios:
            if path not in files:
                say(f"{name}: its scenario {path} is not in the archive")
        if config.get("content", {}).get("packs") != "packs":
            say(f"{name}: its packs are not the archive's")
        if not config.get("server", {}).get("bind", "").startswith("127.0.0.1:"):
            say(f"{name}: it does not listen on this machine alone")
    source = files.get("SOURCE.txt", b"").decode(errors="replace")
    commit = re.search(r"^ +[0-9a-f]{40}$", source, re.M)
    if not source.startswith(f"HoMMage server {version} for {target}\n") or not commit:
        say("SOURCE.txt: does not name this version, target and a commit")
    if "LOCAL CHANGES" in source and not local:
        say("SOURCE.txt: built from a changed checkout")
    if "/releases/tag/" not in source and release:
        say("SOURCE.txt: names no release")
    wrong += licence(files, ("README.md", "NOTICES.txt", "SOURCE.txt"), local)
    if len(files.get("NOTICES.txt", b"")) < (1 if local else 10_000):
        say("NOTICES.txt: too short to hold every library's licence")
    return wrong


def licence(files, texts, local=False):
    """What is wrong with the licences' texts among `files`, and with what `texts` say of them; a
    missing file is told elsewhere. A stand-in for the notices (`local`) says nothing."""
    for name, wanted in LICENCES.items():
        if name in files and hashlib.sha256(files[name]).hexdigest() != wanted:
            yield f"{name}: not the licence's text"
    for name in texts:
        said = " ".join(files.get(name, b"").decode(errors="replace").replace("`", "").split())
        if local and name == "NOTICES.txt" and len(said) < 10_000:
            continue
        for words in UNDER:
            if words not in said:
                yield f"{name}: does not say {words!r}"
        if old := NO_LONGER.search(said):
            yield f"{name}: says {old[0]!r} of a program"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    parser.add_argument("archives", nargs="+", type=Path)
    parser.add_argument("--forbid", action="append", default=[])
    kind = parser.add_mutually_exclusive_group()
    kind.add_argument("--release", action="store_true")
    kind.add_argument("--local", action="store_true")
    args = parser.parse_args()
    wrong = []
    for archive in args.archives:
        found = check(archive, args.forbid, args.release, args.local)
        wrong += [f"{archive.name}: {why}" for why in found]
        if not found:
            print(f"test-archive: {archive.name}: as expected")
    for why in wrong:
        print(f"test-archive: {why}", file=sys.stderr)
    sys.exit(bool(wrong))


if __name__ == "__main__":
    main()
