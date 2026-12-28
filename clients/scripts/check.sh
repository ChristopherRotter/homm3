#!/usr/bin/env bash
# The client workspace's gates (E17 M0 T2): what the CI job `.github/workflows/clients.yml` runs,
# and the full local check, in CI's place while CI cannot run (docs/05-testing.md, "CI").
#
#   clients/scripts/check.sh [--no-coverage]
#
# Needs cargo-deny and cargo-llvm-cov (`cargo install cargo-deny cargo-llvm-cov --locked`) and the
# LLVM tools (`rustup component add llvm-tools-preview`, or LLVM_COV/LLVM_PROFDATA as
# scripts/sandbox-verify.sh sets them). Prints one line per gate; stops at the first failure.
set -euo pipefail
cd "$(dirname "$0")/.."

coverage=true
for arg in "$@"; do
    case "$arg" in
        --no-coverage) coverage=false ;;
        *) echo "usage: clients/scripts/check.sh [--no-coverage]" >&2; exit 2 ;;
    esac
done

# The tests read no settings, keys or saves of whoever runs them (E22 M4,
# `h3_battle_client::folder`): the player's folder is the build output's.
H3_PLAYER_DIR=${H3_PLAYER_DIR:-$PWD/target/player}
export H3_PLAYER_DIR

step() { echo "== $*"; }

# Runs a command quietly: its last lines when it passes, all of its output when it fails.
run() {
    local tail_lines=$1 out
    shift
    if out=$("$@" 2>&1); then
        [ "$tail_lines" -gt 0 ] && printf '%s\n' "$out" | tail -n "$tail_lines"
        return 0
    fi
    printf '%s\n' "$out"
    echo "== failed: $*" >&2
    exit 1
}

# After a coverage run that failed: each region the gate misses, `file:line:column` to its end and
# its function (`--show-missing-lines` names only lines no region of which ran). A function compiled
# more than once (a generic one, or a library's own tests and its users' tests) counts by the
# instantiation that ran the most of it, as `llvm-cov`'s summary counts it, so a region only another
# one ran is missing too, and says so. Nothing when the run left no profile (a test failed to build).
uncovered() {
    cargo llvm-cov report --json --ignore-filename-regex "$ignore" 2> /dev/null | python3 -I -c '
import json, shutil, subprocess, sys
try:
    data = json.load(sys.stdin)["data"][0]
except (ValueError, KeyError, IndexError):
    sys.exit()
# (The functions come unfiltered; the files are the gate'"'"'s.)
gated = {f["filename"] for f in data["files"]}
groups = {}
for f in data["functions"]:
    regions = {}
    for l1, c1, l2, c2, count, file, _, kind in f["regions"]:
        if kind == 0 and f["filenames"][file] in gated:  # code: no expansion, skipped or gap
            at = (f["filenames"][file], l1, c1, l2, c2)
            regions[at] = max(count, regions.get(at, 0))
    if regions:
        groups.setdefault(min(regions), []).append((f["name"], regions))
found = []
for copies in groups.values():
    name, best = min(copies, key=lambda c: sum(n == 0 for n in c[1].values()))
    for at in (at for at, n in best.items() if n == 0):
        elsewhere = any(regions.get(at) for _, regions in copies)
        found.append((at, name, elsewhere))
names = "\n".join(name for _, name, _ in found)
if found and shutil.which("c++filt"):
    names = subprocess.run(["c++filt"], input=names, text=True, capture_output=True).stdout
for ((path, l1, c1, l2, c2), _, elsewhere), name in sorted(zip(found, names.splitlines())):
    note = " (run by another instantiation only)" if elsewhere else ""
    print(f"Uncovered region: {path}:{l1}:{c1} to {l2}:{c2} in {name}{note}")
' || true
}

# `--locked` everywhere: a change to the root Cargo.toml's workspace dependencies must not
# re-resolve clients/Cargo.lock silently.
step fmt
run 0 cargo fmt --check
step clippy
run 0 cargo clippy --locked --all-targets -- -D warnings
# The coverage gate below runs every test of the workspace (`--all-targets`; a failing test fails
# it), so with coverage this step runs only what it leaves out, the doc tests: each test runs once
# (user, 2026-10-14; docs/05-testing.md, "Each code state once").
if [ "$coverage" = true ]; then
    step "test (doc tests; coverage runs the rest)"
    run 1 cargo test --locked --quiet --doc
else
    step test
    run 1 cargo test --locked --quiet
fi
step deny
run 1 cargo deny --locked --all-features check

# The deny policy stays the engine's until the user's licence decision at M2 (ADR-0020 point 4).
step "deny policy"
run 1 python3 -I -c '
import sys, tomllib
a, b = (tomllib.load(open(p, "rb")) for p in sys.argv[1:])
if a.get("licenses") != b.get("licenses") or a.get("sources") != b.get("sources"):
    sys.exit("clients/deny.toml: [licenses] or [sources] differ from the root deny.toml")
print("deny policy: as the engine'"'"'s")
' deny.toml ../deny.toml

# Clippy reads the nearest clippy.toml alone: the clients' holds the engine's rules and the bans of
# the writes (E22 M4).
step "clippy policy"
run 1 python3 -I -c '
import sys, tomllib
ours, engine = (tomllib.load(open(p, "rb")) for p in sys.argv[1:])
bans = "disallowed-methods"
missing = [b for b in engine.pop(bans) if b not in ours[bans]]
if missing or engine != {k: v for k, v in ours.items() if k != bans}:
    sys.exit(f"clients/clippy.toml: a rule of the root clippy.toml is missing or differs {missing}")
print("clippy policy: the engine'"'"'s, and the writes")
' clippy.toml ../clippy.toml

# Coverage: 100 % of lines and regions in the pure crates' libraries (docs/05-testing.md). The
# binaries under `src/bin/` are adapters (files, clock, printing), left out by design; an engine
# crate outside this workspace is never in the report. Exclusions (*provisional*, E17 M0 T2; each
# with its reason, as the engine's coverage-exclusions.toml):
#   /src/bin/         the adapters
#   /crates/h3-sdl/   the platform adapter: every SDL call (E17 M2 T5a, ADR-0024); `h3-view
#                     window --check` exercises it
#   /crates/h3-battle-client/
#                     the battle client's adapters (E17 M7 T3a1: h3-view's binary until then, a
#                     library since so that another host runs the battle; the user, 2026-11-11):
#                     `h3-view window --check`, `drawn` and the harness exercise it
#   /crates/h3-map-client/
#                     the map client's adapters (E24 M5 T2a: h3-map-view's binary until then, a
#                     library since so that the shell runs the map, as h3-battle-client was made;
#                     the user, M5 T0): `h3-map-view window --check`, `drawn` and the harness
#                     exercise it
#   /crates/h3-client/
#                     the game shell's adapters and the player's program (E27: the shell's own
#                     crate, h3-battle-client's until then): `h3shell.py drawn` and the harness
#                     exercise it
ignore='/src/bin/|/crates/h3-sdl/|/crates/h3-battle-client/|/crates/h3-map-client/|/crates/h3-client/'
if [ "$coverage" = true ]; then
    step "coverage (excluded: $ignore)"
    if ! (run 1 cargo llvm-cov --locked --quiet --workspace --all-targets \
        --ignore-filename-regex "$ignore" --fail-under-lines 100 --fail-under-regions 100 \
        --show-missing-lines --summary-only); then
        uncovered
        exit 1
    fi
fi

# What may be in the player's package (E22 M4, packaging/client/test-archive.py): the checks' tests.
step "package"
run 1 python3 -m unittest discover -s ../packaging/client/tests

# The CI job's path filter must name every engine crate this workspace builds, in both of its
# lists (push and pull_request), so that a change to one of them runs the job (E17 M0 T2). The
# metadata goes through stdin: as an argument it outgrows the system's limit (E17 M1 T2).
workflow=../.github/workflows/clients.yml
step "ci paths"
if [ -f "$workflow" ]; then
    metadata=$(cargo metadata --locked --format-version 1)
    run 1 python3 -I -c '
import json, os, sys
workflow = open(sys.argv[1]).read()
root = os.path.realpath("..")
missing = []
for p in json.load(sys.stdin)["packages"]:
    if p["source"] is not None:
        continue
    d = os.path.relpath(os.path.dirname(os.path.realpath(p["manifest_path"])), root)
    if not d.startswith("clients" + os.sep) and workflow.count(f"\"{d}/**\"") != 2:
        missing.append(d)
if missing:
    sys.exit("clients.yml does not watch (in both lists): " + ", ".join(sorted(missing)))
print("ci paths: ok")
' "$workflow" <<< "$metadata"
else
    echo "ci paths: skipped (no .github/workflows/clients.yml)"
fi
echo "== all gates passed"
