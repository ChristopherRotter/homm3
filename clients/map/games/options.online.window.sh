#!/usr/bin/env bash
# E24 L8 (design-last §9.80 to §9.84): the adventure options, the puzzle map, the dig and Replay
# Opponent Turn over a server, unattended: Red's seat in a window under Xvfb by the keys of
# `options.online.window.txt` (`clients/capture/h3play.py run --connect`), Blue's a headless client's
# (`connect --script`: its hero steps twice in Red's sight on day 1, then it plays plainly to day 2 and
# goes), against a local `h3-server` on the map of `map/screens/options-play.toml`, a turn a minute long.
# So Red's puzzle and dig are the server's answers, what Blue did is shown again by the button, and on
# day 3 the options and the puzzle map open on Blue's turn, which only the server's clock ends.
#
#   clients/map/games/options.online.window.sh [--keep]
#
# Needs the installation's files the window reads (`original-data/install`, or INSTALL=<dir>), xdotool,
# Xvfb and ImageMagick (as `h3play.py`); builds `h3-server` and `h3-map-view` unless BUILT=1. PORT= the
# server's port (7984), SECONDS_RUN= Red's window's seconds (`--check`, 300), DAYS= Blue's last day (2).
#
# The expectations: Red's window's check held (every frame read back exact, every frame made afresh the
# same, the headless loop's the same) and its report's lines as the command file's expects say; the
# server's journal holds the dig and Blue's steps; each seat's record is the server's from its first
# message. It prints both reports and ends 0 when all came; --keep keeps the scratch directory.
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
install=${INSTALL:-$root/original-data/install}
situation=$root/clients/map/screens/options-play.toml
commands=${COMMANDS:-$root/clients/map/games/options.online.window.txt}
port=${PORT:-7984}
seconds=${SECONDS_RUN:-300}
days=${DAYS:-2}
keep=${1:-}

[ -d "$install/Data" ] || { echo "no installation: $install (or INSTALL=<dir>)" >&2; exit 2; }
if [ -z "${BUILT:-}" ]; then
    (cd "$root" && cargo build -q -p h3-server --bin h3-server)
    (cd "$root/clients" && cargo build -q --release -p h3-map-client --bin h3-map-view)
fi
server=$root/target/debug/h3-server
view=$root/clients/target/release/h3-map-view

work=$(mktemp -d "${TMPDIR:-/tmp}/options-window.XXXXXX")
map=$work/options.h3m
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
turn_minutes = 1                    # the original's shortest: day 3's turn of Blue's ends by it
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
printf -v quoted '%q ' "$address" --upload "$map" --rules custom --player 0 --name red \
    --record "$work/red.jsonl" "${common[@]}"
python3 "$root/clients/capture/h3play.py" run "$commands" --install "$install" \
    --out "$work/red" --seconds "$seconds" --connect "$quoted" > "$work/red.out" 2>&1 &
red_pid=$!
# A fresh data directory's first game is game 1: Blue joins it once Red's upload created it.
printf '1 to 3 12,14,0\n' > "$work/blue.script"
blue=0
for _ in $(seq 300); do
    blue=0
    "$view" connect "$address" --game 1 --player 1 --name blue --days "$days" \
        --script "$work/blue.script" \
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
# Red's window: its check whole, the clock, the windows on Blue's turn, its record (what its windows
# did: the command file's expects, h3play.py's).
expect "$report" "read back: ([0-9]+) of \\1 frames exact"
expect "$report" "afresh: ([0-9]+) of \\1 frames made as the same frame"
expect "$report" "headless: ([0-9]+) of \\1 changes shown as the headless loop's\$"
expect "$report" "^the game's turns: 60000 ms each\$"
expect "$report" "^the seat's record: the server's, messages 1 to [0-9]+\$"
expect "$work/blue.txt" "^the seat's record: the server's, messages 1 to [0-9]+\$"
# What the server took: Red's dig, Blue's walk.
journal=$work/data/whole/1.journal
for command in "0 dig 2" "1 move 3 "; do
    grep -qF -- "\"command\":\"$command" "$journal" \
        || { echo "missing in the journal: $command" >&2; failed=1; }
done
exit "$failed"
