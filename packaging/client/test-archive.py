#!/usr/bin/env python3
"""Checks what is in a client's archive (E22 M4), without a network:

    test-archive.py <archive>... [--forbid TEXT]... [--release | --local] [--run]

The archive holds what this file lists and nothing else: a new file or folder is added here on
purpose or fails. So nothing of the original game goes out (no map, archive, picture, sound, video
or captured frame has a name allowed here, and every file but the program is a text), no file of
the builder's and no path of its machine. Also checked, as for the server's archives
(packaging/test-archive.py, whose reading this uses): the .sha256 beside it, one top folder of the
archive's name, the owners, modes, times and order that make its bytes repeatable, the texts that
must say something; and the program: its target, the libraries it needs before it starts, on Linux
at most glibc 2.31.

`--forbid` names a text no file may hold, as a build directory; `--release` asks for a release's
archive, `--local` lets a trial's pass (a changed checkout, stand-in notices, a newer glibc);
`--run` unpacks a Linux archive into an empty folder and has the program read its own files there,
from another working directory and with nobody's home. The checks' own tests: tests/.
"""

import argparse
import hashlib
import importlib.util
import os
import re
import struct
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

spec = importlib.util.spec_from_file_location("server_archive", Path(__file__).resolve().parents[1] / "test-archive.py")
server = importlib.util.module_from_spec(spec)
spec.loader.exec_module(server)

NAME = re.compile(r"(homm3-client-(\d+\.\d+\.\d+)-([a-z0-9_-]+))\.(tar\.gz|zip)")
WINDOWS, LINUX = "x86_64-pc-windows-gnu", "x86_64-unknown-linux-gnu"
TARGETS = {WINDOWS: ("zip", "h3-client.exe"), LINUX: ("tar.gz", "h3-client")}

# Everything beside the program: the archive holds these files, no more and no fewer.
FILES = {
    "README.txt", "NOTICES.txt", "SOURCE.txt", "FILES.txt", "Cargo.lock", *server.LICENCES,
    *(f"data/clients/assets/{pack}.toml" for pack in ("base", "ab", "sod")),
    "data/clients/layouts/battle.toml", "data/clients/layouts/shell.toml",
    "data/clients/text/keys.toml", "data/clients/text/en.json",
    "data/clients/text/map/keys.toml", "data/clients/text/map/en.json",
    "data/clients/map/assets/base.toml",
    "data/clients/map/layouts/adventure.toml", "data/clients/map/layouts/town.toml",
    "data/clients/map/town/base.toml", "data/clients/map/town/ab.toml",
    *(f"data/packs/{pack}/{part}.toml" for pack in ("base", "ab", "sod") for part in ("core", "battle", "adventure", "towns")),
    "data/packs/ab/rmg.toml", "data/packs/sod/rmg.toml",
}

# The first line of FILES.txt, by which the program knows a package of its own.
FORM = "The files of a package of the unofficial client for Heroes III, form 1"

# The libraries the program may ask for before it starts: Windows' own, glibc's. SDL loads the
# others (X11, OpenGL, the sound's) as it runs, when they are there.
LIBRARIES = {
    WINDOWS: re.compile(
        r"(advapi32|bcryptprimitives|bcrypt|cfgmgr32|crypt32|gdi32|imm32|kernel32|msvcrt|ntdll|ole32|oleaut32"
        r"|setupapi|shell32|user32|userenv|version|winmm|ws2_32|api-ms-win-[a-z0-9-]+)\.dll", re.I),
    LINUX: re.compile(r"(libc|libm|libdl|libpthread|librt|libgcc_s|ld-linux-x86-64)\.so\.[0-9]+"),
}
GLIBC = 31  # 2.31: Debian 11, Ubuntu 20.04


def text_at(data, at):
    return data[at:data.index(b"\0", at)].decode("ascii", "replace")


def elf_needs(data):
    """The libraries an ELF program for x86_64 names (DT_NEEDED)."""
    start, size, count = struct.unpack_from("<Q", data, 32)[0], *struct.unpack_from("<HH", data, 54)
    headers = [struct.unpack_from("<IIQQQQ", data, start + size * i) for i in range(count)]
    dynamic = next(((at, length) for kind, _, at, _, _, length in headers if kind == 2), None)
    if not dynamic:
        return []
    tags = [struct.unpack_from("<qQ", data, at) for at in range(dynamic[0], dynamic[0] + dynamic[1], 16)]
    strings = next(value for tag, value in tags if tag == 5)
    base = next(at - address for kind, _, at, address, _, length in headers
                if kind == 1 and address <= strings < address + length)
    return [text_at(data, base + strings + value) for tag, value in tags if tag == 1]


def pe_needs(data):
    """The libraries a Windows program for x86_64 imports."""
    header = struct.unpack_from("<I", data, 0x3C)[0]
    sections, optional = struct.unpack_from("<H", data, header + 6)[0], struct.unpack_from("<H", data, header + 20)[0]
    table = header + 24 + optional
    parts = [struct.unpack_from("<IIII", data, table + 40 * i + 8) for i in range(sections)]

    def at(address):
        return next(raw + address - start for size, start, length, raw in parts if start <= address < start + max(size, length))

    place, needs = at(struct.unpack_from("<I", data, header + 24 + 120)[0]), []
    while name := struct.unpack_from("<I", data, place + 12)[0]:
        needs.append(text_at(data, at(name)))
        place += 20
    return needs


def program(data, target, local):
    """What is wrong with the program of a target."""
    if target == WINDOWS:
        header = struct.unpack_from("<I", data, 0x3C)[0] if data[:2] == b"MZ" and len(data) > 0x40 else 0
        if data[header:header + 6] != b"PE\0\0\x64\x86":
            yield "not a Windows program for x86_64"
            return
        needs = pe_needs(data)
    else:
        if data[:6] != b"\x7fELF\x02\x01" or struct.unpack_from("<H", data, 18)[0] != 62:
            yield "not a Linux program for x86_64"
            return
        needs = elf_needs(data)
        newest = max((int(minor) for minor in re.findall(rb"GLIBC_2\.([0-9]+)", data)), default=0)
        if newest > GLIBC and not local:
            yield f"asks for glibc 2.{newest}, more than 2.{GLIBC}: build it with --container"
    for library in needs:
        if not LIBRARIES[target].fullmatch(library):
            yield f"needs {library}, which a player's system may lack"


def check(archive, forbidden=(), release=False, local=False):
    """Everything wrong with `archive`."""
    match = NAME.fullmatch(archive.name)
    if not match or match[3] not in TARGETS or TARGETS[match[3]][0] != match[4]:
        return [f"{archive.name}: not an archive's name (homm3-client-<version>-<target>)"]
    top, version, target, kind = match.groups()
    binary = TARGETS[target][1]
    wrong = []
    say = wrong.append

    sums = archive.with_name(archive.name + ".sha256")
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    if not sums.is_file() or sums.read_bytes() != f"{digest}  {archive.name}\n".encode():
        say(f"{sums.name}: missing, or another file's")

    found, form = server.read(archive, kind)
    wrong += form
    names = [entry.name for entry in found]
    if names != sorted(set(names)):
        say("its entries are not in the order of their names, each once")
    if len({entry.time for entry in found}) != 1:
        say("its entries' times differ")
    expected = FILES | {binary}
    folders = {parent.as_posix() for name in expected for parent in Path(name).parents if parent.name}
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
        if name not in (folders if entry.folder else expected):
            say(f"{name}: not expected in an archive (packaging/client/test-archive.py lists what is)")
        if entry.folder:
            continue
        files[name] = entry.data
        if name != binary:
            try:
                if "\0" in entry.data.decode() or b"\r" in entry.data:
                    say(f"{name}: a text with NUL or carriage returns")
            except UnicodeDecodeError:
                say(f"{name}: not a text")
        if path := server.MACHINE.search(entry.data):
            say(f"{name}: a path of the machine it was built on: {entry.data[path.start():path.start() + 80]!r}")
        for text in forbidden:
            if text.encode() in entry.data:
                say(f"{name}: holds {text!r}")
    for name in sorted(expected - files.keys()):
        say(f"{name}: missing")

    if binary in files:
        wrong += [f"{binary}: {why}" for why in program(files[binary], target, local)]
    source = files.get("SOURCE.txt", b"").decode(errors="replace")
    commit = re.search(r"^ +[0-9a-f]{40}$", source, re.M)
    if not source.startswith(f"homm3 client {version} for {target}\n") or not commit:
        say("SOURCE.txt: does not name this version, target and a commit")
    if "LOCAL CHANGES" in source and not local:
        say("SOURCE.txt: built from a changed checkout")
    if "/releases/tag/" not in source and release:
        say("SOURCE.txt: names no release")
    # An update replaces what the list names, and leaves everything else to the player.
    listed = [FORM, f"version {version}", f"target {target}", f"program {binary}", *sorted(f"file {n}" for n in expected)]
    if "FILES.txt" in files and files["FILES.txt"].decode(errors="replace").splitlines() != listed:
        say("FILES.txt: does not name this version, target, program and exactly the archive's files")
    wrong += server.licence(files, ("README.txt", "NOTICES.txt", "SOURCE.txt"), local)
    if len(files.get("NOTICES.txt", b"")) < (1 if local else 10_000):
        say("NOTICES.txt: too short to hold every library's licence")
    readme = files.get("README.txt", b"")
    for words in (b"YOU NEED THE GAME", b"not affiliated", b"unknown publisher"):
        if words not in readme:
            say(f"README.txt: does not say {words.decode()!r}")
    return wrong


def run(archive):
    """What goes wrong when the program of a checked Linux archive reads its own files, unpacked."""
    with tempfile.TemporaryDirectory() as work:
        place, elsewhere, home = (Path(work) / name for name in ("place", "elsewhere", "home"))
        for folder in (place, elsewhere, home):
            folder.mkdir()
        with tarfile.open(archive, "r:gz") as tar:
            tar.extractall(place, filter="data")
        top = next(place.iterdir())
        # An environment of its own: no checkout, no installation, nobody's folder.
        env = {"PATH": os.environ.get("PATH", ""), "HOME": str(home)}
        for command, want in ((["check"], str(top / "data" / "clients")), (["version"], "h3-client ")):
            done = subprocess.run([top / "h3-client", *command], cwd=elsewhere, env=env, text=True,
                                  stdin=subprocess.DEVNULL, capture_output=True, timeout=60)
            if done.returncode or want not in done.stdout:
                yield f"h3-client {command[0]}: exit {done.returncode}: {(done.stdout + done.stderr).strip()[:400]}"
        # Without an installation it says how to name one, and leaves the working directory alone.
        done = subprocess.run([top / "h3-client"], cwd=elsewhere, env=env, text=True,
                              stdin=subprocess.DEVNULL, capture_output=True, timeout=60)
        if done.returncode == 0 or "h3-client install" not in done.stderr:
            yield f"without an installation: exit {done.returncode}: {(done.stdout + done.stderr).strip()[:400]}"
        if left := [path.name for path in elsewhere.iterdir()]:
            yield f"it left {left} in the working directory"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    parser.add_argument("archives", nargs="+", type=Path)
    parser.add_argument("--forbid", action="append", default=[])
    kind = parser.add_mutually_exclusive_group()
    kind.add_argument("--release", action="store_true")
    kind.add_argument("--local", action="store_true")
    parser.add_argument("--run", action="store_true")
    args = parser.parse_args()
    wrong = []
    for archive in args.archives:
        found = check(archive, args.forbid, args.release, args.local)
        if args.run and not found and archive.name.endswith(".tar.gz"):
            found = list(run(archive))
        wrong += [f"{archive.name}: {why}" for why in found]
        if not found:
            print(f"test-archive: {archive.name}: as expected")
    for why in wrong:
        print(f"test-archive: {why}", file=sys.stderr)
    sys.exit(bool(wrong))


if __name__ == "__main__":
    main()
