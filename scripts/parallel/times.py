#!/usr/bin/env python3
"""times.py save|apply <worktree> <layer>: the file times that go with a layer's artifacts.

cargo takes an artifact for fresh when its sources are older than it. `save` keeps the time of every tracked file and
its directories in the worktree that built the layer; `apply` gives them to another worktree's files that are the same
as in the layer's commit, and the present to all others. So exactly what was fresh for the builder of the layer is
fresh here. (One old time for all unchanged files is not enough: an artifact of an older layer that the newer one did
not build again would count as fresh although its sources changed between the two.)
"""
import os
import subprocess
import sys
import time


def git(tree, *args):
    out = subprocess.run(["git", "-C", tree, *args], check=True, capture_output=True).stdout
    return [os.fsdecode(p) for p in out.split(b"\0") if p]


def with_dirs(files):
    every = set(files)
    for f in files:
        while f:
            f = os.path.dirname(f)
            every.add((f or ".") + "/")
    return every


def main():
    what, tree, layer = sys.argv[1:]
    manifest = os.path.join(layer, "times")
    tracked = git(tree, "ls-files", "-z")
    if what == "save":
        with open(manifest, "w", encoding="utf-8", errors="surrogateescape", newline="") as out:
            for p in sorted(with_dirs(tracked)):
                out.write(f"{os.lstat(os.path.join(tree, p)).st_mtime_ns} {p}\0")
        return
    with open(os.path.join(layer, "commit"), encoding="ascii") as f:
        commit = f.read().strip()
    with open(manifest, encoding="utf-8", errors="surrogateescape", newline="") as f:
        saved = dict(reversed(line.split(" ", 1)) for line in f.read().split("\0") if line)
    changed = git(tree, "diff", "--name-only", "--no-renames", "-z", commit)
    changed += git(tree, "ls-files", "-o", "--exclude-standard", "-z")
    own, now, compile_again = with_dirs(changed), time.time_ns(), 0
    for p in with_dirs(tracked + changed):
        path = os.path.join(tree, p)
        if not os.path.lexists(path):
            continue
        t = now if p in own or p not in saved else int(saved[p])
        compile_again += t == now and not p.endswith("/")
        os.utime(path, ns=(t, t), follow_symlinks=False)
    subprocess.run(["git", "-C", tree, "update-index", "-q", "--refresh"], check=False, stdout=subprocess.DEVNULL)
    print(f"times: {compile_again} files differ from the layer's commit {commit[:9]}", file=sys.stderr)


main()
