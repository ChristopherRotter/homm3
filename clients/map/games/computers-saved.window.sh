#!/usr/bin/env bash
# E24 L2 (docs/epics/E24-design-last.md §9.24): a single game against computers from the main menu, saved in the
# middle and loaded, in the game's own program (`h3-client shell --window`): the loaded game's computers go on as
# the saved one's. On `Free for All.h3m` alone: New Game, Single Scenario, Begin; two End Turns; Save (S) as `middle`;
# two End Turns more; Save as `whole`; quit. Then the program again: Load Game, `middle`, two End Turns, Save as
# `loaded`; quit. By the lines of `computers-saved.window.txt` (`h3play.py do`), the settings file's `[game]`
# naming the variant.
#
#   clients/map/games/computers-saved.window.sh [fair|faithful] [--keep]
#
# Needs the installation's files (`original-data/install`, or INSTALL=<dir>), xdotool, Xvfb and the release build of
# `h3-client` (CLIENT= another). DISPLAY_AT= the display (:77).
#
# The expectations: every line played; both programs' reports whole (every frame read back exact, the headless
# loop's the same); the settings' variant told as each game begins; `whole` and `loaded` hold the same commands,
# the computers' among them, the same hash and the same memories, though `loaded` was played from the save.
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
install=${INSTALL:-$root/original-data/install}
client=${CLIENT:-$root/clients/target/release/h3-client}
at=${DISPLAY_AT:-:77}
variant=fair keep=
for flag in "$@"; do
    case $flag in
        fair | faithful) variant=$flag ;;
        --keep) keep=1 ;;
        *) echo "usage: $(basename "$0") [fair|faithful] [--keep]" >&2; exit 2 ;;
    esac
done
[ -d "$install/Data" ] || { echo "no installation: $install (or INSTALL=<dir>)" >&2; exit 2; }

work=$(mktemp -d "${TMPDIR:-/tmp}/computers-saved.XXXXXX")
# The installation with this map alone: links, the map a copy (play takes none that leads out of `Maps`), gone with
# the scratch directory.
mkdir -p "$work/install/Maps" "$work/shots" "$work/player/games"
for entry in "$install"/*; do
    name=$(basename "$entry")
    [ "${name,,}" = maps ] || ln -s "$(realpath "$entry")" "$work/install/$name"
done
cp "$(realpath "$install/Maps/Free for All.h3m")" "$work/install/Maps/Free for All.h3m"
printf '[battle]\nmusic_volume = 0\nsound_volume = 0\n\n[game]\ncomputer = "%s"\n' "$variant" \
    > "$work/player/settings.toml"

pids=()
cleanup() {
    for pid in "${pids[@]}"; do kill "$pid" 2> /dev/null || true; done
    wait 2> /dev/null || true
    if [ -n "$keep" ]; then echo "kept: $work"; else rm -rf "${work:?}"; fi
}
trap cleanup EXIT
Xvfb "$at" -screen 0 800x600x24 -nolisten tcp > /dev/null 2>&1 &
pids+=($!)
sleep 1

failed=0
fail() { echo "$1" >&2; failed=1; }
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
        H3PLAY_DISPLAY=$at H3PLAY_TITLE="h3-client shell" timeout 150 python3 "$root/clients/capture/h3play.py" \
            do $line --out "$work/shots" > /dev/null || { fail "$part: $line"; break; }
    done < "$root/clients/map/games/computers-saved.window.txt"
    for _ in $(seq 60); do kill -0 "$pid" 2> /dev/null || break; sleep 1; done
    kill "$pid" 2> /dev/null && fail "$part: still running at its end"
    wait "$pid" || fail "$part: ended with an error"
    grep -q "the computers $variant" "$work/$part.txt" || fail "$part: no $variant computers told"
    grep -E "read back|headless|computers' turns" "$work/$part.txt" | cut -c1-200 || true
    grep -q "frames exact" "$work/$part.txt" || fail "$part: no frames read back"
}
plays begun
plays loaded

python3 -I - "$work/player/games" <<'EOF' || fail "the saves differ"
import pathlib, re, sys
games = {p.stem.lower(): p.read_text() for p in pathlib.Path(sys.argv[1]).iterdir()}
def facts(name):
    text = games[name]
    commands = re.search(r"^commands = \[(.*?)^\]", text, re.S | re.M).group(1).split("\n")
    ends = re.search(r"^final_hash = .*$", text, re.M).group(0)
    memories = re.findall(r'^memory = "(\w+)"$', text, re.M)
    return [c.strip() for c in commands if c.strip()], ends, memories
middle, whole, loaded = (facts(n) for n in ("middle", "whole", "loaded"))
others = [c for c in whole[0] if not c.startswith('"0 ')]
print(f"middle: {len(middle[0])} commands; whole and loaded: {len(whole[0])} and {len(loaded[0])}, "
      f"{len(others)} of the computers'; {whole[1]}; {len(whole[2])} memories")
assert whole == loaded and whole[0][: len(middle[0])] == middle[0]
assert len(whole[0]) > len(middle[0]) and others and whole[2]
EOF
[ $failed = 0 ] && echo "the loaded game's computers went on as the saved one's ($variant)"
exit $failed
