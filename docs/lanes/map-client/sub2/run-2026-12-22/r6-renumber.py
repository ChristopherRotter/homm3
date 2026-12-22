"""Renumber R6's protocol version: python3 r6-renumber.py <old> <new>, in the worktree, against origin/master."""
import subprocess, sys
old, new = sys.argv[1:3]
git = lambda *a: subprocess.run(["git", *a], capture_output=True, text=True).stdout
for f in git("diff", "origin/master", "--name-only").split():
    try: s = open(f).read()
    except FileNotFoundError: continue
    if "v" + old not in s and "u32 = " + old not in s: continue
    theirs = set(git("show", "origin/master:" + f).splitlines())
    out = [l if l in theirs else l.replace("v" + old, "v" + new) for l in s.split("\n")]
    s2 = "\n".join(out)
    if f == "crates/h3-protocol/src/lib.rs":
        s2 = s2.replace("PROTOCOL_VERSION: u32 = %s;" % old, "PROTOCOL_VERSION: u32 = %s;" % new)
    open(f, "w").write(s2)
