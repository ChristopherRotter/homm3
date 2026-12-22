#!/usr/bin/env bash
# Every precondition of the kit m6a's sheet, from the zip that is sent: check.sh [<worktree>] [linux|wine|all]
#
# Unpacks <worktree>/clients/out/win/m6a-kit.zip outside any checkout, in a folder with a space in its
# name, then plays the sheet's six parts (part-red: 1 to 3, part-blue: 4 and 5, part-timer: 6):
#   linux: the same commit's Linux build on the kit's own data and maps;
#   wine:  the kit's .cmd files as they are, `D:\Heroes3\HoMM 3 Complete` the staged installation.
# Run it under `winelock` (one screen game at a time). Shots, reports and records: $CHECK_OUT.
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
WT=$(cd "${1:-/home/claude/wt/f1}" && pwd)
WHAT=${2:-all}
PARTS=${PARTS:-$HERE}
OUT=${CHECK_OUT:-/tmp/m6a-check}
D=$OUT/d
KIT="$D/my games/m6a"
rm -rf "$OUT"
mkdir -p "$D/my games" "$D/Heroes3"
# Copied links, not the folder itself: whatever the program did there, the originals would be untouched.
mkdir "$D/Heroes3/HoMM 3 Complete"
cp -rs "$WT/original-data/install/." "$D/Heroes3/HoMM 3 Complete/"
cp -s "$WT/original-data/tavern-videos.vid" "$D/Heroes3/HoMM 3 Complete/Data/Video.vid"
(cd "$D/my games" && unzip -q "$WT/clients/out/win/m6a-kit.zip")
before=$(cd "$D/Heroes3" && find . | sort | md5sum)
bad=0
part() { # <name> <report or -> -- <command...>
    local name=$1 report=$2; shift 3
    local more=(); [ "$report" = - ] || { more=(--report "$report"); rm -f "$report"; }
    if python3 -I "$HERE/dryrun.py" "$PARTS/part-${name#*-}.window.txt" --capture "$WT/clients/capture" --out "$OUT/$name" \
        "${more[@]}" -- "$@" > "$OUT/$name.log" 2>&1; then echo "ok    $name"; else echo "FAILS $name: $OUT/$name.log"; bad=1; fi
    grep -A40 '^dryrun:' "$OUT/$name.log"
}
export H3_PLAYER_DIR=$OUT/player SDL_AUDIO_DRIVER=dummy
if [ "$WHAT" != wine ]; then
    BIN=${CARGO_TARGET_DIR:-$WT/clients/target}/release/h3-map-view
    lin() { local name=$1 map=$2; shift 2; mkdir -p "$OUT/$name/r"; part "$name" - -- env H3_CLIENTS_DIR="$KIT/clients" "$BIN" play "$KIT/maps/$map" --seed 0 "$@" \
        --install "$D/Heroes3/HoMM 3 Complete" --records "$OUT/$name/r" --replay "$OUT/$name/r/game.toml" --cues "$OUT/$name/r/sounds.txt"; }
    lin linux-red m6a.h3m.gz; lin linux-blue m6a.h3m.gz; lin linux-timer m6a-timer.h3m.gz --humans 0 --duration 0
fi
if [ "$WHAT" != linux ]; then
    unset TMP TEMP TMPDIR; export LANG=C.UTF-8 LC_ALL=C.UTF-8 # Wine 9 aborts otherwise (client TRAPS)
    export WINEPREFIX=${KIT_WINEPREFIX:-/root/.wine-m6a} WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" DISPLAY=:105
    Xvfb :105 -screen 0 1024x768x24 -nolisten tcp > /dev/null 2>&1 & x=$!
    sleep 1
    [ -d "$WINEPREFIX" ] || wineboot -i > /dev/null 2>&1
    ln -sfn "$D" "$WINEPREFIX/dosdevices/d:"
    win() { ( cd "$KIT" && part "$1" "$KIT/m6a.txt" -- wine cmd /c "$2"; exit $bad ) || bad=1; cp "$KIT/m6a.txt" "$OUT/$1/" 2> /dev/null; cp -r "$KIT/out" "$OUT/$1/" 2> /dev/null; }
    win wine-red m6a.cmd; win wine-blue m6a.cmd; win wine-timer m6a-timer.cmd
    wineserver -k; kill $x 2> /dev/null
fi
after=$(cd "$D/Heroes3" && find . | sort | md5sum)
[ "$before" = "$after" ] && echo "ok    nothing made, moved or removed in the installation" || { echo "FAILS the installation's folder changed"; bad=1; }
exit $bad
