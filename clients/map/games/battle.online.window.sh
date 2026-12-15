#!/usr/bin/env bash
# E24 M8 T6a (design-m8 §8.35): the seat's own battles in its window against a local `h3-server`,
# unattended. Red's seat plays in a window under Xvfb, by the keys of `battle.online.window.txt`
# (`clients/capture/h3play.py run --connect`: `h3-map-view connect --window --check --pressed`, its
# battles' turns pressed by the battle client's presser), against
# Blue's seat headless (`h3-map-view connect`, the plain player: each turn ended at once), on the
# map of `battle.online.toml` (written by `h3-map-view situation`, gzipped as the server takes a
# map). The game's turns are timed (`[[host_rules]] turn_minutes = 1`) and its seeds pinned
# (`seeds`). Day 1: Red's battle against 15 Peasants, its human turns pressed by the window's check,
# the turn's time it took moving the map's timer on; day 2: a battle begun 45 s into the turn, in
# which the minute runs out (the server's computer plays Red's side out and ends the turn); day 3
# quit.
#
#   clients/map/games/battle.online.window.sh [--keep]
#
# Needs the installation's files the window reads (`original-data/install`, or INSTALL=<dir>),
# xdotool, Xvfb and ImageMagick (as `h3play.py`); builds `h3-server` (the root's workspace) and
# `h3-map-view` (the clients', release: the window's frames are read back as they are made). PORT=
# the server's port (7979), SECONDS_RUN= the window's seconds (`--check`, 300), DAYS= Blue's day
# limit (3), COMMANDS= another command file.
#
# The expectations: each seat ends well (Red's window's check held: every frame read back exact,
# every frame made afresh the same, the headless loop's check of the whole view the same); Red's
# report holds the game's clock, both battles hosted and closed, each battle's time taken off the
# turn's (day 2's nearly the whole of what was left), day 2's battle's end passing the turn on with
# the view waiting, and the expiry's box; the server's journal holds Red's two steps, one End Turn
# of Red's (day 2's ended by the server's clock) and battle commands the server's computer played
# for Red (day 2's battle after the minute); each seat's record is the server's from its first message (checked by each
# client against the server's at its end, byte for byte). It prints both reports and ends 0 when
# all came; --keep keeps the scratch directory (the server's log and journal,
# `data/whole/1.journal`; Red's report and its screens under `red/`, Blue's `blue.txt`, the records
# `red.jsonl` and `blue.jsonl`, the map `battle.h3m`).
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
install=${INSTALL:-$root/original-data/install}
situation=$root/clients/map/games/battle.online.toml
commands=${COMMANDS:-$root/clients/map/games/battle.online.window.txt}
port=${PORT:-7979}
seconds=${SECONDS_RUN:-300}
days=${DAYS:-3}
keep=${1:-}

[ -d "$install/Data" ] || { echo "no installation: $install (or INSTALL=<dir>)" >&2; exit 2; }
(cd "$root" && cargo build -q -p h3-server --bin h3-server)
(cd "$root/clients" && cargo build -q --release -p h3-map-client --bin h3-map-view)
server=$root/target/debug/h3-server
view=$root/clients/target/release/h3-map-view

work=$(mktemp -d "${TMPDIR:-/tmp}/battle-window.XXXXXX")
map=$work/battle.h3m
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
turn_minutes = 1                    # the original's shortest: a battle begun late outlasts it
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
# Its battles pressed by the battle client's presser (`--pressed`: an unattended window's seat
# plays by hand otherwise), its result window's OK too.
printf -v quoted '%q ' "$address" --upload "$map" --rules custom --player 0 --name red \
    --pressed --record "$work/red.jsonl" "${common[@]}"
python3 "$root/clients/capture/h3play.py" run "$commands" --install "$install" \
    --out "$work/red" --seconds "$seconds" --connect "$quoted" > "$work/red.out" 2>&1 &
red_pid=$!
# A fresh data directory's first game is game 1: Blue joins it once Red's upload created it.
blue=0
for _ in $(seq 300); do
    blue=0
    "$view" connect "$address" --game 1 --player 1 --name blue --days "$days" \
        --record "$work/blue.jsonl" "${common[@]}" > "$work/blue.txt" 2>&1 || blue=$?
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
# Red's window: its check whole, the clock, both battles, the first's time taken off the turn's,
# the second's end passing the turn on, the expiry, its record.
expect "$report" "read back: ([0-9]+) of \\1 frames exact"
expect "$report" "afresh: ([0-9]+) of \\1 frames made as the same frame"
expect "$report" "headless: ([0-9]+) of \\1 changes shown as the headless loop's\$"
expect "$report" "^the game's turns: 60000 ms each\$"
count "$report" " ms: the battle hosted, [0-9]+ frames shown, closed: " 2
count "$report" " ms: the battle took [0-9]+ ms of the turn's time\$" 2
expect "$report" " ms: the battle's end passed the turn on: the view waits\$"
expect "$report" " ms: the turn's time ran out: the expiry's box\$"
expect "$report" "^the seat's record: the server's, messages 1 to [0-9]+\$"
expect "$work/blue.txt" "^the seat's record: the server's, messages 1 to [0-9]+\$"
# Red's commands as the server took them (its journal): its two steps, its End Turn once (day 2's
# turn ended by the server's clock, its battle's last commands the system's).
journal=$work/data/whole/1.journal
for command in "0 move 0 5,4,0" "0 move 0 5,6,0"; do
    grep -qF -- "\"command\":\"$command\"" "$journal" \
        || { echo "missing in the journal: $command" >&2; failed=1; }
done
[ "$(grep -cF '"command":"0 end-turn"' "$journal")" = 1 ] \
    || { echo "the journal: not one End Turn of Red's" >&2; failed=1; }
# Day 2's battle: Red's side played by the server's computer once the minute ran out.
grep -qF '"command":"system for 0 battle ' "$journal" \
    || { echo "the journal: no battle command of the server's for Red" >&2; failed=1; }
exit "$failed"
