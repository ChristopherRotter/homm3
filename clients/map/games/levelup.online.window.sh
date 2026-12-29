#!/usr/bin/env bash
# E24 M8 T6b3 (design-m8 §8.38): a level-up's own time and the wait for another's in both windows
# against a local `h3-server`, unattended. Red's seat plays in a window under Xvfb, by the keys of
# `levelup.online.window.txt` (`clients/capture/h3play.py run --connect`: `h3-map-view connect
# --window --check --pressed`, its battles' turns and result windows pressed by the battle
# client's presser), Blue's in a window of its own on a second Xvfb display (`h3-map-view connect
# --window --check --pressed`: nothing else done), on the map of `levelup.online.toml` (written by
# `h3-map-view situation`, gzipped as the server takes a map). The game's turns are timed
# (`[[host_rules]] turn_minutes = 1`), a level-up's time 20 s (`level_up_ms = 20000`, short for a
# quick run: the server's default is 60 s), the seeds pinned (`seeds`). Day 1: Red's step onto the
# Peasants, the battle pressed; its level-up holds the game: Red idles, the level-up's warnings in
# its chat (9 … 1 seconds), its run-out closing the dialog with the server's choice, the turn's
# timer held through it and running again with its time; the next hero's step onto Blue's hero:
# the battle in both windows, Blue's Angel wins; Blue's level-up in its waiting window, idle, its
# warnings and its run-out; meanwhile Red's window shows the wait's box (GENRLTXT 472 over a
# creature walking in place), its commands held, its turn's timer held and running again after;
# End Turn. Blue's turn runs out in its window. Day 2: Red quits; Blue's window ends at its
# seconds.
#
#   clients/map/games/levelup.online.window.sh [--keep]
#
# Needs the installation's files the window reads (`original-data/install`, or INSTALL=<dir>),
# xdotool, Xvfb and ImageMagick (as `h3play.py`); builds `h3-server` (the root's workspace) and
# `h3-map-view` (the clients', release: the window's frames are read back as they are made). PORT=
# the server's port (7982), SECONDS_RUN= Red's window's seconds (`--check`, 300), BLUE_SECONDS=
# Blue's (190), COMMANDS= another command file.
#
# The expectations: each window's check held (every frame read back exact, every frame made
# afresh the same, the headless loop's check of the whole view the same); Red's report holds the
# game's clock, two battles hosted and closed, its level-up's nine warnings in the chat and its
# run-out, the wait's box shown and ended, the turn's timer held twice and running again twice
# with more than 30 s left; Blue's the battle told on Red's walk, its end laid out (Blue's win, a
# level-up), its level-up's nine warnings and its run-out; the server's journal holds Red's two
# steps, the system's two level-up answers, no command of Red's between Blue's battle's end and
# the system's answer of Blue's level-up, one End Turn of Red's and Blue's turn ended by the
# server's clock; each seat's record is the server's from its first message (checked by each
# client against the server's at its end, byte for byte). It prints both reports and ends 0 when
# all came; --keep keeps the scratch directory (the server's log and journal,
# `data/whole/1.journal`; Red's report and its screens under `red/`, Blue's report `blue.txt`,
# the records `red.jsonl` and `blue.jsonl`, the map `levelup.h3m`).
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
install=${INSTALL:-$root/original-data/install}
situation=$root/clients/map/games/levelup.online.toml
commands=${COMMANDS:-$root/clients/map/games/levelup.online.window.txt}
port=${PORT:-7982}
seconds=${SECONDS_RUN:-300}
blue_seconds=${BLUE_SECONDS:-190}
keep=${1:-}
# Blue's window's own display (Red's is h3play.py's :77).
blue_display=:78

[ -d "$install/Data" ] || { echo "no installation: $install (or INSTALL=<dir>)" >&2; exit 2; }
(cd "$root" && cargo build -q -p h3-server --bin h3-server)
(cd "$root/clients" && cargo build -q --release -p h3-map-client --bin h3-map-view)
server=$root/target/debug/h3-server
view=$root/clients/target/release/h3-map-view

work=$(mktemp -d "${TMPDIR:-/tmp}/levelup-window.XXXXXX")
# The windows read no keys or settings of whoever runs this.
export H3_PLAYER_DIR=$work/player
map=$work/levelup.h3m
(cd "$root/clients" && "$view" situation "$situation" --out "$work/bare.h3m" --install "$install") \
    > "$work/situation.txt"
gzip -c "$work/bare.h3m" > "$map"
cat > "$work/server.toml" <<EOF
[server]
bind = "127.0.0.1:$port"
data = "$work/data"
anonymous = true

[content]
packs = "$root/packs"

[[host_rules]]
id = "custom"
packs = ["base", "ab", "sod"]
profile = "base:faithful"
turn_minutes = 1                    # the original's shortest
level_up_ms = 20000                 # a level-up's time (the server's default 60 s): a quick run
seeds = [0, 0]                      # the game's and its computer's: every run alike
EOF

"$server" "$work/server.toml" > "$work/server.log" 2>&1 &
server_pid=$!
Xvfb "$blue_display" -screen 0 1024x768x24 -nolisten tcp > /dev/null 2>&1 &
xvfb_pid=$!
red_pid=
blue_pid=
cleanup() {
    [ -z "$red_pid" ] || kill "$red_pid" 2> /dev/null || true
    [ -z "$blue_pid" ] || kill "$blue_pid" 2> /dev/null || true
    python3 "$root/clients/capture/h3play.py" stop 2> /dev/null || true
    kill "$xvfb_pid" 2> /dev/null || true
    kill "$server_pid" 2> /dev/null || true
    wait "$server_pid" 2> /dev/null || true
    if [ "$keep" = --keep ]; then echo "kept: $work"; else rm -rf "$work"; fi
}
trap cleanup EXIT
for _ in $(seq 100); do
    (exec 3<> "/dev/tcp/127.0.0.1/$port") 2> /dev/null && break
    sleep 0.1
done

address=ws://127.0.0.1:$port
common=(--pins "$work/pins.txt" --packs "$root/packs")
# Red creates the game by uploading the map; its window opens once Blue joined (the game runs).
# Its battles pressed (`--pressed`): its turns and its result windows by the battle client's
# presser; nothing presses the map's level-up dialog, which runs out.
printf -v quoted '%q ' "$address" --upload "$map" --rules custom --player 0 --name red \
    --pressed --record "$work/red.jsonl" "${common[@]}"
python3 "$root/clients/capture/h3play.py" run "$commands" --install "$install" \
    --out "$work/red" --seconds "$seconds" --connect "$quoted" > "$work/red.out" 2>&1 &
red_pid=$!
# A fresh data directory's first game is game 1: Blue's window joins it once Red's upload created
# it (a refused join ends before its window opens).
blue=0
for _ in $(seq 300); do
    blue=0
    (cd "$root/clients" && DISPLAY=$blue_display exec "$view" connect "$address" --game 1 \
        --player 1 --name blue --pressed --record "$work/blue.jsonl" "${common[@]}" --window \
        --install "$install" --mute --scale 1 --check "$blue_seconds") \
        > "$work/blue.txt" 2>&1 || blue=$?
    [ "$blue" != 0 ] && grep -q "refused: NoSuchGame" "$work/blue.txt" || break
    sleep 0.1
done
red=0
wait "$red_pid" || red=$?
red_pid=

failed=0
report=$work/red/play.txt
echo "== red"
cat "$report" 2> /dev/null || true
# h3play.py's own failure (a line that failed, the window never open) after its report.
[ "$red" = 0 ] || cat "$work/red.out"
echo "== blue"
cat "$work/blue.txt"
[ "$red" = 0 ] && [ "$blue" = 0 ] || { echo "a seat failed (red $red, blue $blue)" >&2; failed=1; }
expect() {
    grep -qE -- "$2" "$1" || { echo "missing in $(basename "$1"): $2" >&2; failed=1; }
}
count() {
    [ "$(grep -cE -- "$2" "$1")" = "$3" ] \
        || { echo "not $3 in $(basename "$1"): $2" >&2; failed=1; }
}
# Both windows' checks whole.
for file in "$report" "$work/blue.txt"; do
    expect "$file" "read back: ([0-9]+) of \\1 frames exact"
    expect "$file" "afresh: ([0-9]+) of \\1 frames made as the same frame"
    expect "$file" "headless: ([0-9]+) of \\1 changes shown as the headless loop's\$"
    expect "$file" "^the seat's record: the server's, messages 1 to [0-9]+\$"
    count "$file" " ms: the level-up's warning in the chat: " 9
    count "$file" " ms: the level-up to level [0-9]+ run out: the server's choice, offer [01], 0 more\$" 1
done
# Red's window: its two battles, its level-up's time, the wait's box, the turn's timer held twice: by
# its level-up and through its battle against Blue's hero.
expect "$report" "^the game's turns: 60000 ms each\$"
count "$report" " ms: the battle hosted, [0-9]+ frames shown, closed: " 2
count "$report" " ms: the wait for another player's level-up shown \\(its creature's [A-Za-z0-9]+\\.def\\)\$" 1
count "$report" " ms: the wait for another player's level-up ended \\(the battle's events [0-9]+\\)\$" 1
count "$report" " ms: the turn's timer held by a level-up\$" 1
count "$report" " ms: the turn's timer held through a battle until the map is back\$" 1
count "$report" " ms: the battle's end passed the turn on" 0
for left in $(grep -oE "the turn's timer runs again, [0-9]+ ms left" "$report" | grep -oE "[0-9]+ ms" | grep -oE "^[0-9]+"); do
    [ "$left" -gt 30000 ] || { echo "red: the turn's timer ran again with $left ms left" >&2; failed=1; }
done
count "$report" " ms: the turn's timer runs again, [0-9]+ ms left\$" 2
# Blue's window: the battle on Red's walk, its end laid out with its level-up asked.
count "$work/blue.txt" " ms: the battle hosted, [0-9]+ frames shown, closed: " 1
count "$work/blue.txt" " ms: a battle against the viewer told \\(the record's events [0-9]+\\)\$" 1
expect "$work/blue.txt" " ms: the defended battle's end laid out: won by 1, 1 level-ups, 1 heroes off the map, 0 flags\$"
expect "$work/blue.txt" " ms: the defender's level-up to level 2 asked in the view\$"
count "$work/blue.txt" " ms: the level-up to level 2 the game holds open: its box over the map\$" 0
# The journal: Red's two steps, the system's answers of both level-ups, Red's End Turn once,
# Blue's turn ended by the server's clock; no command of Red's while it waited.
journal=$work/data/whole/1.journal
check() {
    [ "$(grep -cF -- "\"command\":\"$1" "$journal")" -ge "$2" ] \
        || { echo "the journal: fewer than $2 of: $1" >&2; failed=1; }
}
check "0 move " 3
check "system for 0 answer default" 1
check "system for 1 answer default" 1
# Between Red's attack and the system's answer of Blue's level-up only the battle's commands.
python3 -I - "$journal" <<'PY' || failed=1
import json, sys
commands = []
for line in open(sys.argv[1]):
    entry = json.loads(line)
    for value in entry.values() if isinstance(entry, dict) else []:
        command = value.get("command") if isinstance(value, dict) else None
        commands.extend([command] if isinstance(command, str) else [])
attack = commands.index("0 move 1 11,10,0") if "0 move 1 11,10,0" in commands else None
answer = commands.index("system for 1 answer default") if "system for 1 answer default" in commands else None
between = commands[attack + 1:answer] if attack is not None and answer is not None else None
if between is None or any(" battle " not in c for c in between):
    sys.exit(f"the journal: a command while Red waited: {between}")
PY
[ "$(grep -cF '"command":"0 end-turn"' "$journal")" = 1 ] \
    || { echo "the journal: not one End Turn of Red's" >&2; failed=1; }
[ "$(grep -cF '"command":"1 end-turn"' "$journal")" = 0 ] \
    || { echo "the journal: an End Turn of Blue's own" >&2; failed=1; }
exit "$failed"
