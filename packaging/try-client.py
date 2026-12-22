#!/usr/bin/env python3
"""Tries a client's archive on a machine of its kind (E22 M4 T7), as far as that goes without a
screen and without the game:

    packaging/try-client.py <archive> [--run-with COMMAND]

It checks the archive's .sha256, unpacks it into an empty folder whose name has a blank and a letter
outside ASCII, and starts the program there from another working directory: its version (the commit
SOURCE.txt names), its help, `check` (it reads the tables, layouts, texts and packs beside it), and
what it says when there is no game. Then nothing may have been written: neither beside the program
nor into the working, the home, the temporary or the player's folder.

What keeps it off the machine it runs on: every folder the program could write to is one of the
trial's own; H3_INSTALL names an empty folder, and the program passes over no installation named, so
that it looks nowhere for the machine's own; SDL is told to use its driver without a screen, should
the start come as far as a window after all. Commands that change the system (`register-link`) or
will one day open a window (`open`) are not tried. The game in its window is tried by a person.

`--run-with` starts a program of another system, e.g. `wine` (WINEPREFIX names a prefix of its own,
made before).
It runs on Linux and Windows with Python 3 alone; what is in the archive at all is
packaging/client/test-archive.py's to check.
"""

import argparse
import hashlib
import os
import re
import shlex
import subprocess
import sys
import tarfile
import tempfile
import zipfile
from pathlib import Path


def tree(folder):
    """What lies in a folder: every path, a file's with its bytes' sum."""
    return {
        path.relative_to(folder).as_posix(): hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else ""
        for path in folder.rglob("*")
    }


def unpack(archive, place):
    if archive.name.endswith(".zip"):
        with zipfile.ZipFile(archive) as packed:
            packed.extractall(place)
    else:
        with tarfile.open(archive, "r:gz") as packed:
            packed.extractall(place, filter="data")
    (top,) = place.iterdir()
    return top


def surroundings(work, runner):
    """The program's environment: the system's own places to read, the trial's to write."""
    folders = {name: work / name for name in ("elsewhere", "home", "temporary", "player", "no game")}
    for folder in folders.values():
        folder.mkdir()
    env = {name: str(folders["home"]) for name in ("HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA", "XDG_DATA_HOME")}
    env |= {name: str(folders["temporary"]) for name in ("TMPDIR", "TEMP", "TMP")}
    env |= {"H3_PLAYER_DIR": str(folders["player"]), "H3_INSTALL": str(folders["no game"])}
    env |= {"SDL_VIDEO_DRIVER": "dummy", "SDL_AUDIO_DRIVER": "dummy"}
    if root := os.environ.get("SystemRoot"):
        env |= {"SystemRoot": root, "PATH": str(Path(root) / "System32")}
    elif runner:
        # Wine 9 crashes when these are set, and has its own.
        env = {name: value for name, value in env.items() if name not in ("TMPDIR", "TEMP", "TMP")}
        env |= {name: os.environ[name] for name in ("PATH", "WINEPREFIX", "WINEDEBUG") if name in os.environ}
        # The folder's name; and no menu entries of Wine's own in the home.
        env |= {"LC_ALL": "C.UTF-8", "WINEDLLOVERRIDES": "winemenubuilder.exe=d"}
    else:
        env["PATH"] = str(folders["elsewhere"])
    return folders, env


def plain(text, runner):
    """A path or text to compare: with `/`, and without Wine's drive."""
    text = text.replace("\\", "/")
    return re.sub(r"\b[A-Z]:(?=/)", "", text) if runner else text


def trial(archive, work, runner):
    """What goes wrong, a line each."""
    (work / "un pâcked").mkdir()
    top = unpack(archive, work / "un pâcked")
    program = next((top / name for name in ("h3-client.exe", "h3-client") if (top / name).is_file()), None)
    if not program:
        yield "no program in it"
        return
    commit = re.search(r"^ +([0-9a-f]{40})$", (top / "SOURCE.txt").read_text("utf-8"), re.M)
    if not commit:
        yield "SOURCE.txt names no commit"
        return
    version = archive.name.split("-")[2]
    folders, env = surroundings(work, runner)
    before = tree(work)

    data, no_game = f"{top.as_posix()}/data/clients", folders["no game"].as_posix()
    nothing_there = f"{no_game}: no installation of Heroes III Complete"
    tries = [
        # The command, its exit code, what it must say.
        (["version"], 0, f"h3-client {version} "),
        (["--version"], 0, commit[1]),
        (["--help"], 0, "usage: h3-client"),
        (["check"], 0, data),
        (["install"], 1, nothing_there),
        (["install", str(folders["elsewhere"])], 1, "no installation of Heroes III Complete"),
        (["nonsense"], 2, "unknown command `nonsense`"),
        # The player's start, a double click, without the game: it says so and ends.
        ([], 1, nothing_there),
    ]
    for arguments, code, words in tries:
        shown = " ".join(["h3-client", *arguments[:1]])
        try:
            done = subprocess.run([*runner, str(program), *arguments], cwd=folders["elsewhere"], env=env,
                                  stdin=subprocess.DEVNULL, capture_output=True, timeout=120)  # fmt: skip
        except subprocess.TimeoutExpired:
            yield f"{shown}: still running after two minutes"
            continue
        said = (done.stdout + done.stderr).decode("utf-8", "replace").strip()
        if done.returncode != code or words not in plain(said, runner):
            yield f"{shown}: exit {done.returncode}, not {code} with {words!r}: {said[:600]}"
        else:
            print(f"try-client: {shown}: {said.splitlines()[0][:150]}")
    after = tree(work)
    touched = [path for path in sorted(before.keys() | after.keys()) if before.get(path) != after.get(path)]
    if touched:
        yield f"written, changed or removed by the program ({len(touched)}): {', '.join(touched[:10])}"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--run-with", type=shlex.split, default=[], metavar="COMMAND")
    args = parser.parse_args()
    archive = args.archive.resolve()
    sums = archive.with_name(archive.name + ".sha256").read_text("utf-8")
    if sums != f"{hashlib.sha256(archive.read_bytes()).hexdigest()}  {archive.name}\n":
        sys.exit(f"try-client: {archive.name}: not what its .sha256 says")
    # Resolved: Windows may name the temporary folder by a short name.
    with tempfile.TemporaryDirectory() as work:
        wrong = list(trial(archive, Path(work).resolve(), args.run_with))
    for why in wrong:
        print(f"try-client: {archive.name}: {why}", file=sys.stderr)
    if not wrong:
        print(f"try-client: {archive.name}: as expected")
    sys.exit(bool(wrong))


if __name__ == "__main__":
    # A path's letters on whatever console this runs in.
    sys.stdout.reconfigure(errors="replace")
    sys.stderr.reconfigure(errors="replace")
    main()
