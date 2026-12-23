#!/usr/bin/env bash
# The kit m6b in one command (E24 M6's last hand test): build.sh [<worktree>] [--no-build]
#
# From the worktree's checked-out commit: `h3-map-view` and `h3-server` for Windows and for Linux
# (release), the three maps, the kit's folder in <worktree>/clients/out/win/m6b (gitignored) and its
# zip here beside this folder: ../m6b.zip. Needs: x86_64-pc-windows-gnu (rustup), gcc and g++
# mingw-w64, cmake, zip; the staged installation (read for the maps' object templates alone).
# CARGO names another cargo for the Windows build (this VM's wrapper builds two crates at opt-level
# 1). The tree must be committed: the kit's data is `git archive HEAD`'s. Then `check.sh` plays every
# part.
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
WT=$(cd "${1:-/home/claude/wt/t6h}" && pwd)
INSTALL=${H3_INSTALL:-$WT/original-data/install}
WIN=x86_64-pc-windows-gnu
[ -z "$(git -C "$WT" status --porcelain)" ] || { echo "the worktree has changes that no commit holds"; exit 1; }

if [ "${2:-}" != "--no-build" ]; then
    rustup target list --installed | grep -qx $WIN || rustup target add $WIN
    command -v x86_64-w64-mingw32-g++ cmake zip > /dev/null || { echo "missing: apt-get install -y mingw-w64 cmake zip"; exit 1; }
    (cd "$WT/clients" && cargo build --release -p h3-map-client --bin h3-map-view)
    (cd "$WT" && cargo build --release -p h3-server --bin h3-server)
    (cd "$WT" && "${CARGO:-cargo}" build --release -p h3-server --bin h3-server --target $WIN)
    (cd "$WT/clients" && "${CARGO:-cargo}" build --release -p h3-map-client --bin h3-map-view --target $WIN)
fi
VIEW=$WT/clients/target/$WIN/release/h3-map-view.exe
SERVER=$WT/target/$WIN/release/h3-server.exe
LINUX=$WT/clients/target/release/h3-map-view

# Windows' own DLLs only (no mingw runtime to carry along).
for exe in "$VIEW" "$SERVER"; do
    dlls=$(x86_64-w64-mingw32-objdump -p "$exe" | sed -n 's/.*DLL Name: //p' | sort -fu)
    if echo "$dlls" | grep -iE '^(lib|SDL|zlib)'; then echo "$exe: a DLL that Windows has not"; exit 1; fi
done

OUT=$WT/clients/out/win
KIT=$OUT/m6b
rm -rf "$KIT" "$HERE/../m6b.zip"
mkdir -p "$KIT/maps" "$KIT/clients"
cp "$VIEW" "$HERE"/*.cmd "$HERE/server.toml" "$HERE/README.md" "$KIT/"
cp "$SERVER" "$KIT/m6b-server.exe" # a name of its own: the .cmd ends it by its name
git -C "$WT" archive HEAD packs clients/assets clients/layouts clients/map clients/text LICENSE | tar -x -C "$KIT"
for m in "Red $HERE/maps/two-players" "sounds $HERE/maps/sounds" "start $WT/clients/map/start/start"; do
    set -- $m
    "$LINUX" situation "$2.toml" --install "$INSTALL" --out "$KIT/maps/$1.h3m" > /dev/null
    gzip -n -f "$KIT/maps/$1.h3m"
done
git -C "$WT" log -1 --format='h3-map-view and h3-server of %H (%cs)' > "$KIT/VERSION.txt"
(cd "$OUT" && zip -q -r -X "$HERE/../m6b.zip" m6b)
cat "$KIT/VERSION.txt"
(cd "$HERE/.." && ls -l m6b.zip && sha256sum m6b.zip)
