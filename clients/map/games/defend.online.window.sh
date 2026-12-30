#!/usr/bin/env bash
# E24 M8 T6b1 (design-m8 §8.36): the server's computer's attack on a waiting seat, in its window
# against a local `h3-server`, unattended. Red's seat plays in a window under Xvfb, by the keys of
# `defend.online.window.txt` (`clients/capture/h3play.py run --connect`: `h3-map-view connect
# --window --check --pressed`, its battle's turns pressed by the battle client's presser), Blue the
# server's computer (`--computer 1`: the game runs with Red's join), on the map of
# `defend.online.toml` (written by `h3-map-view situation`, gzipped as the server takes a map). The
# game's turns are untimed and its seeds pinned (`seeds`). Day 1: Red's End Turn; the view waits
# through Blue's turn: the computer's hero walks to Red's and attacks it, the battle handed over
# in the waiting window after its walk shown there (no box, no cover: a network game's), Red's side pressed
# to its defeat, the map back with Red's hero's dissolve and the computer's turn going on; day 2,
# Red's turn in place: quit.
#
#   clients/map/games/defend.online.window.sh [--keep]
#
# Needs the installation's files the window reads (`original-data/install`, or INSTALL=<dir>),
# xdotool, Xvfb and ImageMagick (as `h3play.py`); builds `h3-server` (the root's workspace) and
# `h3-map-view` (the clients', release: the window's frames are read back as they are made). PORT=
# the server's port (7980), SECONDS_RUN= the window's seconds (`--check`, 300), COMMANDS= another
# command file.
#
# The expectations: the seat ends well (its window's check held: every frame read back exact,
# every frame made afresh the same, the headless loop's check of the whole view the same); Red's
# report holds the battle told with its attacker's walk on Blue's turn, hosted and closed, its end
# laid out (the attacker's win, Red's hero off the map, no level-up), the view waiting on after it,
# the viewer's next turn; the server's journal holds Red's End Turn once, the computer's walk and
# its battle commands for Blue, Red's battle commands pressed in the window and the computer's End
# Turn after the battle; Red's record is the server's from its first message (checked by the client
# against the server's at its end, byte for byte). It prints the report and ends 0 when all came;
# --keep keeps the scratch directory (the server's log and journal, `data/whole/1.journal`; Red's
# report and its screens under `red/`, the record `red.jsonl`, the map `defend.h3m`).
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
install=${INSTALL:-$root/original-data/install}
situation=$root/clients/map/games/defend.online.toml
commands=${COMMANDS:-$root/clients/map/games/defend.online.window.txt}
port=${PORT:-7980}
seconds=${SECONDS_RUN:-300}
keep=${1:-}

[ -d "$install/Data" ] || { echo "no installation: $install (or INSTALL=<dir>)" >&2; exit 2; }
(cd "$root" && cargo build -q -p h3-server --bin h3-server)
(cd "$root/clients" && cargo build -q --release -p h3-map-client --bin h3-map-view)
server=$root/target/debug/h3-server
view=$root/clients/target/release/h3-map-view

work=$(mktemp -d "${TMPDIR:-/tmp}/defend-window.XXXXXX")
map=$work/defend.h3m
(cd "$root/clients" && "$view" situation "$situation" --out "$work/bare.h3m" --install "$install") \
    > "$work/situation.txt"
gzip -c "$work/bare.h3m" > "$map"
cat > "$work/server.toml" <<TOML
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
TOML

"$server" "$work/server.toml" > "$work/server.log" 2>&1 &
server_pid=$!
cleanup() {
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
# Red creates the game by uploading the map, Blue the computer's: its window opens at once. Its
# battle pressed by the battle client's presser (`--pressed`: an unattended window's seat plays by
# hand otherwise), its result window's OK too.
printf -v quoted '%q ' "$address" --upload "$map" --rules custom --player 0 --computer 1 \
    --name red --pressed --record "$work/red.jsonl" --pins "$work/pins.txt" --packs "$root/packs"
red=0
python3 "$root/clients/capture/h3play.py" run "$commands" --install "$install" \
    --out "$work/red" --seconds "$seconds" --connect "$quoted" > "$work/red.out" 2>&1 || red=$?

failed=0
report=$work/red/play.txt
echo "== red"
cat "$report" 2> /dev/null || true
# h3play.py's own failure (a line that failed, the window never open) after its report.
[ "$red" = 0 ] || { cat "$work/red.out"; echo "the seat failed ($red)" >&2; failed=1; }
expect() {
    grep -qE -- "$2" "$1" || { echo "missing in $(basename "$1"): $2" >&2; failed=1; }
}
count() {
    [ "$(grep -cE -- "$2" "$1")" = "$3" ] \
        || { echo "not $3 in $(basename "$1"): $2" >&2; failed=1; }
}
# Red's window: its check whole, the battle told with its attacker's walk, hosted and closed, its
# end, the view waiting on, Red's next turn, its record.
expect "$report" "read back: ([0-9]+) of \\1 frames exact"
expect "$report" "afresh: ([0-9]+) of \\1 frames made as the same frame"
expect "$report" "headless: ([0-9]+) of \\1 changes shown as the headless loop's\$"
expect "$report" " ms: End Turn, another player's turn runs: the view waits\$"
count "$report" " ms: a battle against the viewer told \\(the record's events [0-9]+\\)\$" 1
# The attacker's walk as it happens before the battle; all of the turn again once, at Red's own.
walk=$(grep -nE " ms: another's walk shows as it happens\$" "$report" | head -1 | cut -d: -f1 || true)
fight=$(grep -nE " ms: the battle hosted, " "$report" | head -1 | cut -d: -f1 || true)
[ "${walk:-9999}" -lt "${fight:-0}" ] || { echo "no walk shown before the battle" >&2; failed=1; }
count "$report" " ms: the others' walks show again before the viewer's turn\$" 1
count "$report" " ms: the battle hosted, [0-9]+ frames shown, closed: " 1
expect "$report" " ms: the defended battle's end laid out: won by 0, 0 level-ups, 1 heroes off the map, 0 flags\$"
expect "$report" " ms: the defended battle returned: the view waits on\$"
expect "$report" " ms: the viewer's next turn came\$"
expect "$report" "^the seat's record: the server's, messages 1 to [0-9]+\$"
# The commands as the server took them (its journal): Red's End Turn once, the computer's walk
# for Blue and its End Turn after the battle, battle commands of Red's (pressed) and the
# computer's for Blue.
journal=$work/data/whole/1.journal
check() {
    [ "$(grep -cF -- "\"command\":\"$1" "$journal")" -ge "$2" ] \
        || { echo "the journal: fewer than $2 of: $1" >&2; failed=1; }
}
[ "$(grep -cF '"command":"0 end-turn"' "$journal")" = 1 ] \
    || { echo "the journal: not one End Turn of Red's" >&2; failed=1; }
check "1 move " 1
check "1 end-turn" 1
check "0 battle " 1
check "system for 1 battle " 1
exit "$failed"
