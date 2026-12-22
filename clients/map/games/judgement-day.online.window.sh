#!/usr/bin/env bash
# E24 M8 T5c3 (design-m8 §8.34): the window's live play against a local `h3-server`, unattended.
# Red's seat plays in a window under Xvfb, by the keys of `judgement-day.online.window.txt`
# (`clients/capture/h3play.py run --connect`: `h3-map-view connect --window --check`), against
# Blue's seat headless (`h3-map-view connect`: a line said in the chat in its first turn, by its
# script, then the plain player, each turn ended at once), the server's computer playing Purple
# (`--computer 2`). The game's turns are timed (`[[host_rules]] turn_minutes = 1`) and its seeds
# pinned (`seeds`), as T5c1's to T5c's check's runs by hand were.
# Red walks, says a line in the chat and ends its turn on day 1; drops its connection at day 2's
# first pass and re-takes its seat by its token (`--drop 2`, T5c2), then leaves its turn to run out
# (the expiry's box, T5c1); it quits (Escape) once day 3 is its turn.
#
#   clients/map/games/judgement-day.online.window.sh [--keep]
#
# Needs the shipped map (`original-data/install/Maps/Judgement Day.h3m`, or MAP=<file>) and the
# installation's files the window reads (`original-data/install`, or INSTALL=<dir>), xdotool, Xvfb
# and ImageMagick (as `h3play.py`); builds `h3-server` (the root's workspace) and `h3-map-view`
# (the clients', release: the window's frames are read back as they are made). PORT= the server's
# port (7979), SECONDS_RUN= the window's seconds (`--check`, 420), DAYS= Blue's day limit (2).
#
# The expectations: each seat ends well (Red's window's check held: every frame read back exact,
# every frame made afresh the same, the headless loop's check of the whole view the same); Red's
# report holds the game's clock, its timer with the server's time left at each start (days 1 and
# 2 nearly the whole minute, day 3 less the expiry's box's 15 s), its inputs (the refused step, the
# walk, the key's step), Blue's line heard, the drop at day 2 and its re-join, the expiry's box;
# Blue's report holds Red's line heard;
# the server's journal holds Red's walk and step and one End Turn of Red's (day 2's ended by the
# server's clock); each seat's record is the server's from its first message (checked by each
# client against the server's at its end, byte for byte). It prints both reports
# and ends 0 when all came; --keep keeps the scratch directory (the server's log and journal,
# `data/whole/1.journal`; Red's report and its screens under `red/`, Blue's `blue.txt`, the
# records `red.jsonl` and `blue.jsonl`).
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
map=${MAP:-$root/original-data/install/Maps/Judgement Day.h3m}
install=${INSTALL:-$root/original-data/install}
commands=$root/clients/map/games/judgement-day.online.window.txt
port=${PORT:-7979}
seconds=${SECONDS_RUN:-420}
days=${DAYS:-2}
word=hello                          # Red's line in the chat: its command file's `type`
answer="hail, Red"                  # Blue's, said in its first turn (its script)
keep=${1:-}

[ -f "$map" ] || { echo "no map: $map (stage the shipped maps, or MAP=<file>)" >&2; exit 2; }
[ -d "$install/Data" ] || { echo "no installation: $install (or INSTALL=<dir>)" >&2; exit 2; }
(cd "$root" && cargo build -q -p h3-server --bin h3-server)
(cd "$root/clients" && cargo build -q --release -p h3-map-client --bin h3-map-view)
server=$root/target/debug/h3-server
view=$root/clients/target/release/h3-map-view

work=$(mktemp -d "${TMPDIR:-/tmp}/judgement-day-window.XXXXXX")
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
turn_minutes = 1                    # the original's shortest: an idle turn runs out in a minute
seeds = [0, 0]                      # the game's and its computer's: every run alike
EOF

"$server" "$work/server.toml" > "$work/server.log" 2>&1 &
server_pid=$!
red_pid=
cleanup() {
    [ -z "$red_pid" ] || kill "$red_pid" 2> /dev/null || true
    python3 "$root/clients/capture/h3play.py" stop 2> /dev/null || true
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
printf -v quoted '%q ' "$address" --upload "$map" --rules custom --player 0 --computer 2 \
    --name red --drop 2 --record "$work/red.jsonl" "${common[@]}"
python3 "$root/clients/capture/h3play.py" run "$commands" --install "$install" \
    --out "$work/red" --seconds "$seconds" --connect "$quoted" > "$work/red.out" 2>&1 &
red_pid=$!
# A fresh data directory's first game is game 1: Blue joins it once Red's upload created it.
echo "1 say $answer" > "$work/blue.script"
blue=0
for _ in $(seq 300); do
    blue=0
    "$view" connect "$address" --game 1 --player 1 --name blue --days "$days" \
        --script "$work/blue.script" --record "$work/blue.jsonl" "${common[@]}" \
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
# Red's window: its check whole, the clock, its inputs, the drop and its re-join, the expiry, its
# record.
expect "$report" "read back: ([0-9]+) of \\1 frames exact"
expect "$report" "afresh: ([0-9]+) of \\1 frames made as the same frame"
expect "$report" "headless: ([0-9]+) of \\1 changes shown as the headless loop's\$"
expect "$report" "^the game's turns: 60000 ms each\$"
# The server's time left at each of its days' starts, day by day (the least and the most, ms): the
# whole limit at every start is a time left never told.
starts=(55000 59999 55000 59999 40000 50000)
mapfile -t left < <(sed -nE "s/^.* ms: the turn's timer started, ([0-9]+) ms left\$/\1/p" "$report")
for day in 0 1 2; do
    at=${left[$day]:-none}
    [ "$at" != none ] && [ "$at" -ge "${starts[$((2 * day))]}" ] \
        && [ "$at" -le "${starts[$((2 * day + 1))]}" ] \
        || { echo "day $((day + 1)): the timer started with $at ms left" >&2; failed=1; }
done
expect "$report" " ms: colour 1 said: $answer\$"
expect "$report" " ms: a walk onto Some\\(\\(3, 34, 0\\)\\) refused: "
expect "$report" " ms: a walk of 8 tiles, "
expect "$report" " ms: a walk of 1 tiles, 1 steps taken"
expect "$report" "^  [0-9]+ ms: day 2: dropped the connection\$"
expect "$report" "^  [0-9]+ ms: re-joined after message [0-9]+: "
expect "$report" " ms: the turn's time ran out: the expiry's box\$"
expect "$report" "^the seat's record: the server's, messages 1 to [0-9]+\$"
# Blue's seat: its line said, Red's heard, its record the server's.
expect "$work/blue.txt" "^day 1: said: $answer\$"
expect "$work/blue.txt" "^heard from player 0: $word\$"
expect "$work/blue.txt" "^the seat's record: the server's, messages 1 to [0-9]+\$"
# Red's commands as the server took them (its journal): the walk by clicks, the key's step, its End
# Turn once (day 2's turn ended by the server's clock).
journal=$work/data/whole/1.journal
for command in "0 move 0 3,35,0 4,35,0 5,34,0 5,33,0 5,32,0 4,31,0 3,30,0 3,29,0" \
    "0 move 0 2,30,0"; do
    grep -qF -- "\"command\":\"$command\"" "$journal" \
        || { echo "missing in the journal: $command" >&2; failed=1; }
done
[ "$(grep -cF '"command":"0 end-turn"' "$journal")" = 1 ] \
    || { echo "the journal: not one End Turn of Red's" >&2; failed=1; }
exit "$failed"
