#!/usr/bin/env bash
# The kit m6a in one command (E24 M6's closure): build.sh [<worktree>] [--no-build]
#
# From the worktree's checked-out commit: `h3-map-view` for Windows and for Linux (release), the two
# maps, the kit's folder and zip in <worktree>/clients/out/win/ (gitignored). Nothing else is written.
# Needs: x86_64-pc-windows-gnu (rustup), gcc and g++ mingw-w64, cmake, zip; the staged installation.
# CARGO names another cargo for the Windows build (this VM's wrapper builds two crates at opt-level 1).
# Then `check.sh` plays every part.
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
WT=$(cd "${1:-/home/claude/wt/f1}" && pwd)
INSTALL=${H3_INSTALL:-$WT/original-data/install}
WIN=x86_64-pc-windows-gnu
TARGET=${CARGO_TARGET_DIR:-$WT/clients/target}
cd "$WT/clients"

if [ "${2:-}" != "--no-build" ]; then
    rustup target list --installed | grep -qx $WIN || rustup target add $WIN
    command -v x86_64-w64-mingw32-g++ cmake zip > /dev/null || { echo "missing: apt-get install -y mingw-w64 cmake zip"; exit 1; }
    "${CARGO:-cargo}" build --release -p h3-map-client --target $WIN
    cargo build --release -p h3-map-client
fi
EXE=$TARGET/$WIN/release/h3-map-view.exe
LINUX=$TARGET/release/h3-map-view

# Windows' own DLLs only (no mingw runtime to carry along).
dlls=$(x86_64-w64-mingw32-objdump -p "$EXE" | sed -n 's/.*DLL Name: //p' | sort -fu)
if echo "$dlls" | grep -iE '^(lib|SDL|zlib)'; then echo "a DLL that Windows has not"; exit 1; fi

OUT=$WT/clients/out/win
KIT=$OUT/m6a
rm -rf "$KIT" "$OUT/m6a-kit.zip"
mkdir -p "$KIT/maps" "$KIT/clients"
cp "$EXE" "$HERE/m6a.cmd" "$HERE/m6a-timer.cmd" "$HERE/README.md" "$KIT/"
git -C "$WT" archive HEAD packs clients/assets clients/layouts clients/map clients/text LICENSE | tar -x -C "$KIT"
for m in "m6a windows-game" "m6a-timer turn-ends"; do
    set -- $m
    # A game's file stays out of T8's branch until T7 is merged: H3_KIT_GAMES names another folder.
    "$LINUX" situation "${H3_KIT_GAMES:-$WT/clients/map/games}/$2.toml" --install "$INSTALL" --out "$KIT/maps/$1.h3m" > /dev/null
    gzip -n -f "$KIT/maps/$1.h3m"
done
git -C "$WT" log -1 --format='h3-map-view of %H (%cs)' > "$KIT/VERSION.txt"
(cd "$OUT" && zip -q -r -X m6a-kit.zip m6a)
echo "kit: $OUT/m6a-kit.zip ($(du -h "$OUT/m6a-kit.zip" | cut -f1)), $(cat "$KIT/VERSION.txt")"
