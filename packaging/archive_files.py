#!/usr/bin/env python3
"""The files an archive takes from the checkout as they are: the content packs, the layouts and
texts, the server's configuration (E22 M1 T3, M4).

    packaging/archive_files.py server <folder> [--windows]   copies the server's into <folder>
    packaging/archive_files.py client <folder>               the client's
    packaging/archive_files.py --check                       is every one of them decided?

Only what git tracks is taken: a pack folder may hold somebody's own files. All of TAKEN's folders
goes in but what LEFT_OUT names. What an archive may hold is listed apart, in test-archive.py and
client/test-archive.py, so that nothing goes out unseen: a new file in these folders is in neither
list, and `--check` (`cargo xtask check-packaging`, on every pull request) names it until somebody
has decided it, one way or the other. The copy refuses it too.
"""

import argparse
import fnmatch
import importlib.util
import shutil
import subprocess
import sys
from pathlib import Path

PACKAGING = Path(__file__).resolve().parent

# Of each program: a file, or a folder with all in it, and what its name begins with in the archive.
TAKEN = {
    "server": {"packs/": "packs/", "packaging/server/": ""},
    # What the program reads. The harness's files under clients/map (situations, timelines, games)
    # stay out, and so do the synthetic packs.
    "client": {
        name: f"data/{name}"
        for name in (
            "clients/assets/",
            "clients/layouts/",
            "clients/text/",
            "clients/map/assets/",
            "clients/map/layouts/",
            "clients/map/town/base.toml",
            "clients/map/town/ab.toml",
            "packs/base/",
            "packs/ab/",
            "packs/sod/",
        )
    },
}

# What stays out of them, each with its reason (`*` as in a shell).
LEFT_OUT = {
    "server": {
        "packs/hota/*": "Horn of the Abyss's pack is being made (E34 M2): no HotA map loads yet",
        "packs/wog/*": "In the Wake of Gods, being built (E35): no rule of it is played yet",
    },
    "client": {
        "packs/*/rmg-presets.toml": "the objective map generator's (E30), which it does not have",
        "packs/*/rmg-look.toml": "the objective map generator's too: what its maps are measured by",
    },
}
# Windows has no systemd.
UNIT = "hommage-server.service"

# Where a file that belongs into the archive is entered.
LISTED = {
    "server": "ALLOWED in packaging/test-archive.py",
    "client": "FILES in packaging/client/test-archive.py and in "
    "clients/crates/h3-battle-client/src/assets.rs (it holds what the program reads)",
}


def tracked(root):
    """The files git tracks in the checkout at `root`."""
    listed = subprocess.run(["git", "-C", root, "ls-files", "-z"], capture_output=True, check=True)
    return [name for name in listed.stdout.decode().split("\0") if name]


def left_out(program, file):
    return any(fnmatch.fnmatchcase(file, pattern) for pattern in LEFT_OUT[program])


def places(program, files, windows=False):
    """Where each of `files` that the archive takes goes in it."""
    found = {}
    for file in files:
        for begin, to in TAKEN[program].items():
            place = to + file.removeprefix(begin)
            if file.startswith(begin) and not left_out(program, file):
                if not (windows and place == UNIT):
                    found[file] = place
    return found


def script(path):
    """A script whose name is no module's."""
    spec = importlib.util.spec_from_file_location(path.parent.name + "_archive", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def expected(program):
    """What the archive's own check says: whether a file may be in it, and which of these must."""
    if program == "client":
        files = script(PACKAGING / "client/test-archive.py").FILES
        return files.__contains__, {name for name in files if name.startswith("data/")}
    server = script(PACKAGING / "test-archive.py")
    must = {n for n in server.REQUIRED if n.startswith(("packs/", "scenarios/"))}

    def may(name):
        return name in server.REQUIRED | {UNIT} or any(p.fullmatch(name) for p in server.ALLOWED)

    return may, must | {"server.toml", UNIT}


def problems(program, files):
    """What nobody has decided yet of the checkout's `files`, and what the lists name in vain."""
    found = places(program, files)
    may, must = expected(program)
    for file, place in found.items():
        if not may(place):
            yield (
                f"{file}: new to the {program}'s archive, and not decided. If it belongs into it, "
                f"enter {place} into {LISTED[program]}; if not, enter {file} into LEFT_OUT in "
                "packaging/archive_files.py, with the reason"
            )
    for place in sorted(must - set(found.values())):
        yield f"{place}: the {program}'s archive must hold it, and no file here becomes it"
    for begin in TAKEN[program]:
        if not any(file.startswith(begin) for file in files):
            yield f"{begin}: in TAKEN in packaging/archive_files.py, and not in this checkout"
    for pattern in LEFT_OUT[program]:
        if not fnmatch.filter(files, pattern):
            yield f"{pattern}: in LEFT_OUT in packaging/archive_files.py, and not in this checkout"


def main(arguments=None, root=PACKAGING.parent):
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawTextHelpFormatter
    )
    parser.add_argument("program", nargs="?", choices=TAKEN)
    parser.add_argument("folder", nargs="?", type=Path)
    parser.add_argument("--windows", action="store_true", help="for Windows: no systemd unit")
    parser.add_argument("--check", action="store_true")
    options = parser.parse_args(arguments)
    if options.check == bool(options.program and options.folder):
        parser.error("--check alone, or a program and its folder")

    files = tracked(root)
    programs = list(TAKEN) if options.check else [options.program]
    wrong = [why for program in programs for why in problems(program, files)]
    if wrong:
        sys.exit("\n".join(f"archive_files: {why}" for why in wrong))
    if options.check:
        told = ", ".join(f"the {name}'s {len(places(name, files))}" for name in programs)
        print(f"archive_files: every file an archive takes is decided ({told})")
        return
    for file, place in places(options.program, files, options.windows).items():
        to = options.folder / place
        to.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(root / file, to)


if __name__ == "__main__":
    main()
