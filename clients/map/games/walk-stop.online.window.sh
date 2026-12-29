#!/usr/bin/env bash
# E24 L7 (docs/epics/E24-design-last.md §9.76; MCL-Q87 (b), MCL-Q39 (a)): a walk stopped by a click and by a key over a
# local `h3-server`, in both players' windows, unattended. Red's seat plays in a window under Xvfb, by the keys of
# `walk-stop.online.window.txt` (`clients/capture/h3play.py run --connect`), Blue's waits in a window of its own on a
# second Xvfb display, on the map of `walk-stop.toml` (written by `h3-map-view situation`, gzipped as the server takes
# a map). Red walks to a pile of gold, stops by the right button's press, walks on by M and takes it; eight tiles on,
# stopped by Space, and on to the end, in Blue's sight from mid-walk on; End Turn.
#
#   clients/map/games/walk-stop.online.window.sh [--keep]
#
# Needs the installation's files the window reads (`original-data/install`, or INSTALL=<dir>), xdotool, Xvfb and
# ImageMagick (as `h3play.py`); builds `h3-server` (the root's workspace) and `h3-map-view` (the clients', release: the
# window's frames are read back as they are made). PORT= the server's port (7987), WAY= the milliseconds each message is
# on its way, there and back alike (0; `slow_wire.py`), SECONDS_RUN= Red's window's seconds (`--check`, 300),
# BLUE_SECONDS= Blue's (90), COMMANDS= another command file.
#
# The expectations: each window's check held (every frame read back exact, every frame made afresh the same, the
# headless loop's check of the whole view the same); Red's report holds the four walks, two of them stopped (the
# command file's `expect`); the server's journal holds each as one `walk`, its later steps the server's `step`s, two
# stops of Red's, the pile's visit's step among them; each seat's record is the server's from its first message
# (checked by each client against the server's at its end, byte for byte). It prints both reports and the longest wait
# for a step, and ends 0 when all came; --keep keeps the scratch directory (the server's log and journal,
# `data/whole/1.journal`; Red's report and its screens under `red/`, Blue's report `blue.txt`, the records `red.jsonl`
# and `blue.jsonl`, the map `walk-stop.h3m`).
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
install=${INSTALL:-$root/original-data/install}
situation=$root/clients/map/games/walk-stop.toml
commands=${COMMANDS:-$root/clients/map/games/walk-stop.online.window.txt}
port=${PORT:-7987}
seconds=${SECONDS_RUN:-300}
blue_seconds=${BLUE_SECONDS:-90}
way=${WAY:-0}
keep=${1:-}
# Blue's window's own display (Red's is h3play.py's :77).
blue_display=:78

[ -d "$install/Data" ] || { echo "no installation: $install (or INSTALL=<dir>)" >&2; exit 2; }
(cd "$root" && cargo build -q -p h3-server --bin h3-server)
(cd "$root/clients" && cargo build -q --release -p h3-map-client --bin h3-map-view)
server=$root/target/debug/h3-server
view=$root/clients/target/release/h3-map-view

work=$(mktemp -d "${TMPDIR:-/tmp}/walk-stop-window.XXXXXX")
# The windows read no keys or settings of whoever runs this.
export H3_PLAYER_DIR=$work/player
map=$work/walk-stop.h3m
(cd "$root/clients" && "$view" situation "$situation" --out "$work/bare.h3m" --install "$install") \
    > "$work/situation.txt"
gzip -c "$work/bare.h3m" > "$map"
cat > "$work/server.toml" <<EOF
[server]
bind = "127.0.0.1:$port"
data = "$work/data"
addresses = ["ws://127.0.0.1:$((port + 100))"]  # the slow wire's (WAY=)
anonymous = true

[content]
packs = "$root/packs"

[[host_rules]]
id = "custom"
packs = ["base", "ab", "sod"]
profile = "base:faithful"
turn_minutes = 1                    # the original's shortest
seeds = [0, 0]                      # the game's and its computer's: every run alike
EOF

"$server" "$work/server.toml" > "$work/server.log" 2>&1 &
server_pid=$!
Xvfb "$blue_display" -screen 0 1024x768x24 -nolisten tcp > /dev/null 2>&1 &
xvfb_pid=$!
red_pid=
wire_pid=
cleanup() {
    [ -z "$red_pid" ] || kill "$red_pid" 2> /dev/null || true
    [ -z "$wire_pid" ] || kill "$wire_pid" 2> /dev/null || true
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
if [ "$way" != 0 ]; then
    address=ws://127.0.0.1:$((port + 100))
    python3 -I "$root/clients/map/games/slow_wire.py" "$((port + 100))" "$port" 10000000 10000000 "$way" \
        > "$work/wire.log" 2>&1 &
    wire_pid=$!
    sleep 1
fi
common=(--pins "$work/pins.txt" --packs "$root/packs")
# Red creates the game by uploading the map; its window opens once Blue joined (the game runs).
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
        --player 1 --name blue --record "$work/blue.jsonl" "${common[@]}" --window \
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
done
count "$report" " ms: a walk of [0-9]+ tiles, 1 steps taken so far, " 4
count "$report" " ms: a walk of [0-9]+ tiles, [0-9]+ steps taken, stopped, " 2
# The journal: four walks, a stop of each stopped one, the steps between the server's: fifteen tiles walked onto and
# the pile taken from beside, the first step of each walk its own command's.
journal=$work/data/whole/1.journal
count "$journal" '"command":"0 walk 0 ' 4
count "$journal" '"command":"0 answer stop"' 2
count "$journal" '"command":"system for 0 step"' 12
exit "$failed"
