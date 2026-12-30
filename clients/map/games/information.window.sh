#!/usr/bin/env bash
# E24 L8b (docs/epics/E24-design-last.md §9.84, §9.86, §9.87): the scenario information in play and Replay
# Opponent Turn after a load, in the game's own program (`h3-client shell --window`): the shell lends play its
# scenario screen, which `h3-map-view play` has not. A hot seat of two on the map of `map/screens/options-play.toml`,
# begun from the main menu, saved on Red's second day, the program ended; then again: the save loaded. By the lines
# of `information.parts.txt` (`h3play.py do`).
#
#   clients/map/games/information.window.sh [--keep]
#
# Needs the installation's files (`original-data/install`, or INSTALL=<dir>), xdotool, Xvfb and the release builds of
# `h3-client` and `h3-map-view` (CLIENT=, VIEW= others). DISPLAY_AT= the display (:77).
#
# The expectations: every line played, the main menu back after each part; each view's frames read back exact; the
# windows hosted and closed as the lines open them; the loaded game's others' turns shown again from the save's own.
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
install=${INSTALL:-$root/original-data/install}
client=${CLIENT:-$root/clients/target/release/h3-client}
view=${VIEW:-$root/clients/target/release/h3-map-view}
at=${DISPLAY_AT:-:77}
keep=${1:-}
[ -d "$install/Data" ] || { echo "no installation: $install (or INSTALL=<dir>)" >&2; exit 2; }

work=$(mktemp -d "${TMPDIR:-/tmp}/information.XXXXXX")
# The installation with this map alone: links and the map written here, gone with the scratch directory.
mkdir -p "$work/install/Maps" "$work/shots" "$work/player/games"
for entry in "$install"/*; do
    name=$(basename "$entry")
    [ "${name,,}" = maps ] || ln -s "$(realpath "$entry")" "$work/install/$name"
done
(cd "$root/clients" && "$view" situation map/screens/options-play.toml --out "$work/bare.h3m" --install "$install") \
    > "$work/situation.txt"
gzip -c "$work/bare.h3m" > "$work/install/Maps/Information.h3m"
printf '[battle]\nmusic_volume = 0\nsound_volume = 0\n' > "$work/player/settings.toml"

pids=()
cleanup() {
    for pid in "${pids[@]}"; do kill "$pid" 2> /dev/null || true; done
    wait 2> /dev/null || true
    if [ "$keep" = --keep ]; then echo "kept: $work"; else rm -rf "${work:?}"; fi
}
trap cleanup EXIT
Xvfb "$at" -screen 0 800x600x24 -nolisten tcp > /dev/null 2>&1 &
pids+=($!)
sleep 1

failed=0
fail() { echo "$1" >&2; failed=1; }
count() {
    local found
    found=$(grep -cE -- "$2" "$work/$1.txt" || true)
    [ "$found" = "$3" ] || fail "$found, not $3, in $1: $2"
}
# The program with the command file's lines of `part`, its report <part>.txt.
plays() {
    local part=$1 line on= pid
    (cd "$work/player" && DISPLAY=$at H3_PLAYER_DIR="$work/player" exec "$client" shell --window \
        --no-intro --scale 1 --install "$work/install" --check 900) \
        < /dev/null > "$work/$part.txt" 2>&1 &
    pid=$!
    pids+=("$pid")
    while IFS= read -r line; do
        case $line in
            "== $part") on=1; continue ;;
            "== "*) on=; continue ;;
            "" | "#"*) continue ;;
        esac
        [ -n "$on" ] || continue
        kill -0 "$pid" 2> /dev/null || { fail "$part: the program ended before: $line"; break; }
        # shellcheck disable=SC2086 # the command's words
        H3PLAY_DISPLAY=$at H3PLAY_TITLE="HoMMage" timeout 150 python3 "$root/clients/capture/h3play.py" \
            do $line --out "$work/shots" > /dev/null || { fail "$part: $line"; break; }
    done < "$root/clients/map/games/information.parts.txt"
    # Back at the main menu, its lines played: closed.
    kill "$pid" 2> /dev/null || fail "$part: the program ended by itself"
    wait "$pid" 2> /dev/null || true
    echo "== $part"
    grep -E "hosted|show again|did not open|notice|view:|exact|headless" "$work/$part.txt" | cut -c1-200 || true
    # Every view's frames as they were drawn.
    [ "$(grep -c "read back: " "$work/$part.txt")" = \
        "$(grep -cE "read back: ([0-9]+) of \1 frames exact" "$work/$part.txt")" ] \
        || fail "$part: a frame read back is another"
}
plays begun
count begun "the scenario information hosted, .* closed$" 3
count begun "the others' walks show again before the viewer's turn$" 1
plays loaded
# (Two steps in 200 ms: the map before them and their three draws, one of which a late machine passes over.)
count loaded "the others' last turns hosted, ([3-9]|[1-9][0-9]+) frames shown, closed$" 1
count loaded "the scenario information hosted, .* closed$" 1

[ $failed = 0 ] && echo "the scenario information in play, and the others' last turns after a load"
exit $failed
