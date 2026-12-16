#!/usr/bin/env bash
# E24 M8 T6c (design-m8 §8.39): Auto Combat over the wire and Quick Combat's hidden battle in the
# seat's window against a local `h3-server`, unattended. Red's seat plays in a window under Xvfb,
# by the keys of `quick.online.window.txt` (`clients/capture/h3play.py run --connect`:
# `h3-map-view connect --window --check --quick-combat 2`, its battles by hand), against Blue's
# seat headless (`h3-map-view connect`, the plain player: each turn ended at once), on the map of
# `quick.online.toml` (written by `h3-map-view situation`, gzipped as the server takes a map). The
# game's turns are untimed and its seeds pinned (`seeds`). Day 1: Red's battle against 15
# Peasants hosted in the window, A pressed at Red's first turn: the server's computer plays Red's
# side to the victory (`GameAuto`, each the seat's numbered command); day 2: the machine's Quick
# Combat turned on at the view's first pass (`--quick-combat 2`, *provisional*: a seat's window
# lends no system options), the battle against the other 15 Peasants hidden: nothing hosted, the
# server plays Red's side (its commands unnumbered, the host's), the result window over the map;
# day 3: the hidden battle against 50 Royal Griffins, the server's computer asking Red whether to
# retreat (`GameAsked` with no number, the box over the map), its OK the Retreat (Red's numbered
# command), the result window over the map; End Turn and quit.
#
#   clients/map/games/quick.online.window.sh [--keep]
#
# Needs the installation's files the window reads (`original-data/install`, or INSTALL=<dir>),
# xdotool, Xvfb and ImageMagick (as `h3play.py`); builds `h3-server` (the root's workspace) and
# `h3-map-view` (the clients', release: the window's frames are read back as they are made). PORT=
# the server's port (7979), SECONDS_RUN= the window's seconds (`--check`, 300), DAYS= Blue's day
# limit (3: it leaves at day 4), COMMANDS= another command file.
#
# The expectations: each seat ends well (Red's window's check held: every frame read back exact,
# every frame made afresh the same, the headless loop's check of the whole view the same); Red's
# report holds day 1's battle hosted and closed, Quick Combat sent on day 2, two hidden battles'
# ends with nothing hosted, day 3's question and its OK; the server's journal holds Red's three
# steps, its three End Turns, its Quick Combat on as its numbered command, day 1's battle
# commands numbered as Red's (Auto Combat's), day 2's unnumbered (the host's), day 3's Retreat
# numbered (the answer's), none the system's; each seat's record is the
# server's from its first message (checked by each client against the server's at its end, byte
# for byte). It prints both reports and ends 0 when all came; --keep keeps the scratch directory
# (the server's log and journal, `data/whole/1.journal`; Red's report and its screens under
# `red/`, Blue's `blue.txt`, the records `red.jsonl` and `blue.jsonl`, the map `quick.h3m`).
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
install=${INSTALL:-$root/original-data/install}
situation=$root/clients/map/games/quick.online.toml
commands=${COMMANDS:-$root/clients/map/games/quick.online.window.txt}
port=${PORT:-7979}
seconds=${SECONDS_RUN:-300}
days=${DAYS:-3}
keep=${1:-}

[ -d "$install/Data" ] || { echo "no installation: $install (or INSTALL=<dir>)" >&2; exit 2; }
(cd "$root" && cargo build -q -p h3-server --bin h3-server)
(cd "$root/clients" && cargo build -q --release -p h3-map-client --bin h3-map-view)
server=$root/target/debug/h3-server
view=$root/clients/target/release/h3-map-view

work=$(mktemp -d "${TMPDIR:-/tmp}/quick-window.XXXXXX")
map=$work/quick.h3m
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
# Its battles by hand (the command file's A, its result windows' OK), the machine's Quick Combat
# turned on at day 2's first pass.
printf -v quoted '%q ' "$address" --upload "$map" --rules custom --player 0 --name red \
    --quick-combat 2 --record "$work/red.jsonl" "${common[@]}"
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
# Red's window: its check whole, day 1's battle hosted and closed, the setting sent, two hidden
# battles with nothing hosted, day 3's question and its answer, its record.
expect "$report" "read back: ([0-9]+) of \\1 frames exact"
expect "$report" "afresh: ([0-9]+) of \\1 frames made as the same frame"
expect "$report" "headless: ([0-9]+) of \\1 changes shown as the headless loop's\$"
count "$report" " ms: the battle hosted, [0-9]+ frames shown, closed: " 1
count "$report" " ms: day 2: Quick Combat on \\(1 sent\\)\$" 1
count "$report" " ms: the hidden battle's end came at [0-9]+ ms, nothing hosted\$" 2
count "$report" " ms: the hidden battle asks Retreat over the map\$" 1
count "$report" " ms: the hidden battle's question 0 answered OK\$" 1
expect "$report" "^the seat's record: the server's, messages 1 to [0-9]+\$"
expect "$work/blue.txt" "^the seat's record: the server's, messages 1 to [0-9]+\$"
# Red's commands as the server took them (its journal): its three steps, its three End Turns,
# its Quick Combat numbered; day 1's battle commands numbered as Red's (Auto Combat's
# `GameAuto`), day 2's unnumbered (the host's hidden battle), day 3's Retreat numbered (the
# question's OK, `GameAutoAnswer`); none the system's.
journal=$work/data/whole/1.journal
for command in "0 move 0 5,4,0" "0 move 0 5,6,0" "0 move 0 6,5,0"; do
    grep -qF -- "\"command\":\"$command\"" "$journal" \
        || { echo "missing in the journal: $command" >&2; failed=1; }
done
[ "$(grep -cF '"command":"0 end-turn"' "$journal")" = 3 ] \
    || { echo "the journal: not three End Turns of Red's" >&2; failed=1; }
grep -qE '"Numbered":\{"seq":[0-9]+,"command":"0 quick-combat on"' "$journal" \
    || { echo "the journal: no Quick Combat of Red's numbered" >&2; failed=1; }
grep -qE '"Numbered":\{"seq":[0-9]+,"command":"0 battle ' "$journal" \
    || { echo "the journal: no numbered battle command of Red's (day 1)" >&2; failed=1; }
grep -qF '"Command":{"command":"0 battle ' "$journal" \
    || { echo "the journal: no unnumbered battle command of Red's (day 2)" >&2; failed=1; }
grep -qE '"Numbered":\{"seq":[0-9]+,"command":"0 battle retreat"' "$journal" \
    || { echo "the journal: no numbered Retreat of Red's (day 3)" >&2; failed=1; }
[ "$(grep -cF '"command":"system for 0 battle ' "$journal")" = 0 ] \
    || { echo "the journal: a battle command of the system's for Red" >&2; failed=1; }
exit "$failed"
