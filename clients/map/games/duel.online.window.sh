#!/usr/bin/env bash
# E24 M8 T6b2 (design-m8 §8.37): two humans' battle in both windows against a local `h3-server`,
# unattended. Red's seat plays in a window under Xvfb, by the keys of `duel.online.window.txt`
# (`clients/capture/h3play.py run --connect`: `h3-map-view connect --window --check`, its battle by
# hand: nobody presses its turns), Blue's in a window of its own on a second Xvfb display
# (`h3-map-view connect --window --check --pressed`: its battle's turns and its result window's OK
# pressed by the battle client's presser, nothing else done), on the map of `duel.online.toml`
# (written by `h3-map-view situation`, gzipped as the server takes a map). The game's turns are
# timed (`[[host_rules]] turn_minutes = 1`), each side's battle clock 30 s plus 10 s a command
# (`battle_ms`, `battle_increment_ms`: SRV-Q32), the seeds pinned (`seeds`). Day 1: Red steps east
# and attacks Blue's hero; the battle in both windows (Blue's box-less, on Red's walk); Red says a
# line in the battle's chat, which both windows show (E24 M8, design-m8 §8.55), and idles: its
# clock warns in that chat and runs out, the server's computer plays Red's Angels on
# against Blue's pressed Pikemen; Red's turn's timer resumed after the battle with what it had
# left; End Turn. Blue's turn runs out in its window. Day 2: Red quits; Blue's window ends at its
# seconds.
#
#   clients/map/games/duel.online.window.sh [--keep]
#
# Needs the installation's files the window reads (`original-data/install`, or INSTALL=<dir>),
# xdotool, Xvfb and ImageMagick (as `h3play.py`); builds `h3-server` (the root's workspace) and
# `h3-map-view` (the clients', release: the window's frames are read back as they are made). PORT=
# the server's port (7981), SECONDS_RUN= Red's window's seconds (`--check`, 300), BLUE_SECONDS=
# Blue's (190), COMMANDS= another command file.
#
# The expectations: each window's check held (every frame read back exact, every frame made
# afresh the same, the headless loop's check of the whole view the same); Red's report holds the
# game's clock, the battle hosted and closed, its clock's ten warnings and its run-out's line in
# the battle's chat, the turn's timer stopped through the battle with more than 40 s left at the
# return and no battle's time taken off it, no turn passed on by the battle; Blue's the battle
# told on Red's walk, hosted and closed, its end laid out (Red's win, Blue's hero off the map: its
# dissolve whole in both windows), the view waiting on, Red's line alone in its battle's chat; the
# server's journal holds Red's two steps, its battle commands the server's computer's (none of
# Red's own), Blue's own battle commands, one End Turn of Red's and Blue's turn ended by the
# server's clock; each seat's record is the server's
# from its first message (checked by each client against the server's at its end, byte for byte).
# It prints both reports and ends 0 when all came; --keep keeps the scratch directory (the
# server's log and journal, `data/whole/1.journal`; Red's report and its screens under `red/`,
# Blue's report `blue.txt`, the records `red.jsonl` and `blue.jsonl`, the map `duel.h3m`).
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
install=${INSTALL:-$root/original-data/install}
situation=$root/clients/map/games/duel.online.toml
commands=${COMMANDS:-$root/clients/map/games/duel.online.window.txt}
port=${PORT:-7981}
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

work=$(mktemp -d "${TMPDIR:-/tmp}/duel-window.XXXXXX")
# The windows read no keys or settings of whoever runs this.
export H3_PLAYER_DIR=$work/player
map=$work/duel.h3m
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
battle_ms = 30000                   # each side's battle clock: its warnings and run-out in time
battle_increment_ms = 10000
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
# Its battle by hand (no `--pressed`): nobody plays its side but the server's computer once its
# clock ran out; its result window's OK by the command file's Enter.
printf -v quoted '%q ' "$address" --upload "$map" --rules custom --player 0 --name red \
    --record "$work/red.jsonl" "${common[@]}"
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
    count "$file" " ms: the battle hosted, [0-9]+ frames shown, closed: " 1
    expect "$file" "^the seat's record: the server's, messages 1 to [0-9]+\$"
    # Blue's beaten hero dissolves in both, no step left out by a late window (E24 M8, the second look).
    count "$file" " ms: a dissolve shown in [0-9]+ steps\$" 1
    count "$file" " ms: a dissolve shown in 8 steps\$" 1
done
# Red's window: the clock, its line, the battle's warnings and run-out in its chat, the turn's
# timer resumed.
expect "$report" "^the game's turns: 60000 ms each\$"
count "$report" "a line in the chat: [^:<]*: hello\$" 1
count "$report" "a line in the chat: .*remaining in your turn" 10
count "$report" "a line in the chat: .*Your time has expired.  The computer plays your side" 1
count "$report" " ms: the battle took [0-9]+ ms of the turn's time\$" 0
count "$report" " ms: the battle's end passed the turn on" 0
left=$(grep -oE "the turn's timer stopped through the battle against another player's side: [0-9]+ ms left at the return" "$report" | grep -oE "[0-9]+ ms left" | grep -oE "^[0-9]+" || true)
[ -n "$left" ] && [ "$left" -gt 40000 ] \
    || { echo "red: the turn's timer not resumed with more than 40 s left (${left:-none})" >&2; failed=1; }
# Blue's window: the battle on Red's walk, box-less, its end laid out, Red's line in its chat.
count "$work/blue.txt" " ms: a battle against the viewer told \\(the record's events [0-9]+\\)\$" 1
expect "$work/blue.txt" " ms: the defended battle's end laid out: won by 0, 0 level-ups, 1 heroes off the map, 0 flags\$"
expect "$work/blue.txt" " ms: the defended battle returned: the view waits on\$"
count "$work/blue.txt" "a line in the chat: " 1
count "$work/blue.txt" "a line in the chat: [^:<]*: hello\$" 1
# The journal: Red's two steps, its battle played by the server's computer alone, Blue's own
# battle commands, Red's End Turn once, Blue's turn ended by the server's clock.
journal=$work/data/whole/1.journal
for command in "0 move 0 6,5,0" "0 move 0 7,5,0"; do
    grep -qF -- "\"command\":\"$command\"" "$journal" \
        || { echo "missing in the journal: $command" >&2; failed=1; }
done
check() {
    [ "$(grep -cF -- "\"command\":\"$1" "$journal")" -ge "$2" ] \
        || { echo "the journal: fewer than $2 of: $1" >&2; failed=1; }
}
check "system for 0 battle " 1
check "1 battle " 1
[ "$(grep -cF '"command":"0 battle ' "$journal")" = 0 ] \
    || { echo "the journal: a battle command of Red's own" >&2; failed=1; }
[ "$(grep -cF '"command":"0 end-turn"' "$journal")" = 1 ] \
    || { echo "the journal: not one End Turn of Red's" >&2; failed=1; }
# Each battle's clock began at its window's word (design-m8 §8.68), Red's turn's at its start's and
# again once the map was back.
for word in '{"Begun":{"player":0,"screen":"Battle"}}' '{"Begun":{"player":1,"screen":"Battle"}}'; do
    [ "$(grep -cF -- "$word" "$journal")" = 1 ] || { echo "the journal: not one $word" >&2; failed=1; }
done
[ "$(grep -cF '{"Begun":{"player":0}}' "$journal")" -ge 2 ] \
    || { echo "the journal: Red's turn not begun again after the battle" >&2; failed=1; }
[ "$(grep -cF '"command":"1 end-turn"' "$journal")" = 0 ] \
    || { echo "the journal: an End Turn of Blue's own" >&2; failed=1; }
exit "$failed"
