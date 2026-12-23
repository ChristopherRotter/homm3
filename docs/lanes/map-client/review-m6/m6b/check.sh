#!/usr/bin/env bash
# Every step of the kit m6b's sheet, from the zip that is sent: check.sh [<worktree>] [linux|wine|all]
#
# Unpacks ../m6b.zip outside any checkout, in a folder with a space in its name, looks that no file of
# the original is in it, then plays the sheet's parts (net: 1 to 3 in two windows on the kit's own
# server; waits-on 4, waits-off 5, start 6):
#   linux: the same commit's Linux builds on the kit's own data, maps and server.toml;
#   wine:  the kit's .cmd files as they are, `D:\Heroes3\HoMM 3 Complete` the staged installation.
# Run it under `winelock` (one screen game at a time). Shots, reports and records: $CHECK_OUT.
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
WT=$(cd "${1:-/home/claude/wt/t6h}" && pwd)
WHAT=${2:-all}
PARTS=${PARTS:-net waits-on waits-off start}
OUT=${CHECK_OUT:-/tmp/m6b-check}
D=$OUT/d
KIT="$D/my games/m6b"
rm -rf "$OUT"
mkdir -p "$D/my games" "$D/Heroes3/HoMM 3 Complete"
# Copied links, not the folder itself: whatever the program did there, the originals would be untouched.
cp -rs "$WT/original-data/install/." "$D/Heroes3/HoMM 3 Complete/"
(cd "$D/my games" && unzip -q "$HERE/../m6b.zip")
bad=0
# No file of the original: none by its kind, none with the content of one of the installation's.
if find "$KIT" -type f | grep -iE '\.(lod|snd|vid|mp3|def|pcx|h3c|bik|smk|dll|82m|wav|fnt)$'; then echo "FAILS a file of the original's kinds"; bad=1; else echo "ok    no file of the original's kinds"; fi
find "$WT/original-data/install/" -type f -exec md5sum {} + | cut -d' ' -f1 | sort -u > "$OUT/originals.md5"
if find "$KIT" -type f -size +0 -exec md5sum {} + | grep -F -f "$OUT/originals.md5"; then echo "FAILS a file of the installation's"; bad=1; else echo "ok    no file is one of the installation's $(wc -l < "$OUT/originals.md5")"; fi
state() { (cd "$D/Heroes3" && find . -printf '%p %l %s\n' | sort | md5sum); }
before=$(state)
export DISPLAY=:105 H3_PLAYER_DIR=$OUT/player SDL_AUDIO_DRIVER=dummy
Xvfb :105 -screen 0 1640x680x24 -noreset -nolisten tcp > /dev/null 2>&1 & x=$!
sleep 1
openbox > /dev/null 2>&1 & # two windows, one to bring to the front, as on his PC
sleep 1
part() { # <name> <part> <dryrun's options...> -- <command...>
    local name=$1 file=$2; shift 2
    if python3 -I "$HERE/dryrun.py" "$HERE/part-$file.window.txt" --capture "$WT/clients/capture" --out "$OUT/$name" "$@" \
        > "$OUT/$name.log" 2>&1; then echo "ok    $name"; else echo "FAILS $name: $OUT/$name.log"; bad=1; fi
    grep -A40 '^dryrun:' "$OUT/$name.log"
    mkdir -p "$OUT/$name"; rm -rf "$OUT/$name/out"; cp -r "$KIT/out" "$OUT/$name/out" 2> /dev/null
}
NET=(--two --report out/net/red.txt --report out/net/blue.txt)
solo() { case $1 in waits-on) echo "maps/sounds.h3m.gz --seed 0 --wait-for-sounds on";; waits-off) echo "maps/sounds.h3m.gz --seed 0 --wait-for-sounds off";; start) echo "maps/start.h3m.gz --seed 0 --humans 0 --bonus artifact";; esac; }
cd "$KIT" || exit 1
if [ "$WHAT" != wine ]; then
    V=$WT/clients/target/release/h3-map-view S=$WT/target/release/h3-server I="$D/Heroes3/HoMM 3 Complete"
    export H3_CLIENTS_DIR=$KIT/clients
    for p in $PARTS; do
        mkdir -p out
        if [ "$p" = net ]; then part linux-net net "${NET[@]}" -- bash "$HERE/net-linux.sh" "$S" "$V" "$I"
        else # shellcheck disable=SC2046 # its words
            part "linux-$p" "$p" -- "$V" play $(solo "$p") --install "$I" --records out --replay "out/$p-game.toml" --cues "out/$p-sounds.txt"; fi
        rm -rf out
    done
    unset H3_CLIENTS_DIR
fi
if [ "$WHAT" != linux ]; then
    unset TMP TEMP TMPDIR; export LANG=C.UTF-8 LC_ALL=C.UTF-8 # Wine 9 aborts otherwise (client TRAPS)
    export WINEPREFIX=${KIT_WINEPREFIX:-/root/.wine-m6b} WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml="
    [ -d "$WINEPREFIX" ] || wineboot -i > /dev/null 2>&1
    ln -sfn "$D" "$WINEPREFIX/dosdevices/d:"
    for p in $PARTS; do
        case $p in
            net) part wine-net net "${NET[@]}" --enter -- wine cmd /c m6b-net.cmd ;;
            waits-on) part wine-waits-on waits-on --report out/waits-on.txt -- wine cmd /c m6b-sounds.cmd ;;
            waits-off) part wine-waits-off waits-off --report out/waits-off.txt -- wine cmd /c m6b-sounds-off.cmd ;;
            start) part wine-start start --report out/start.txt -- wine cmd /c m6b-start.cmd ;;
        esac
        [ -z "$(pgrep -x m6b-server.exe)" ] || { echo "FAILS the server still runs after $p"; bad=1; }
        rm -rf out
    done
    wineserver -k
fi
kill $x 2> /dev/null
[ "$before" = "$(state)" ] && echo "ok    nothing made, moved or removed in the installation" || { echo "FAILS the installation's folder changed"; bad=1; }
exit $bad
