#!/usr/bin/env bash
# E24 L10 (design-last §9.107): the Kingdom Overview over a server, unattended: Red's seat plays in a
# window under Xvfb, by the keys of `overview.online.window.txt` (`clients/capture/h3play.py run
# --connect`: `h3-map-view connect --window --check`), against Blue's seat headless
# (`h3-map-view connect`, the plain player: each turn ended at once), on the map of the overview
# set's `overview-few` (written by `h3-map-view situation`, gzipped as the server takes a map). The
# game's turns are untimed and its seeds pinned (`seeds`). Day 1: the window by K, a stack
# dismissed, the towns' page, the Portal of Summoning's creatures hired, the town's picture to its
# screen; End Turn; day 2: the window by the panel's button on the page left; End Turn; quit.
#
#   clients/map/games/overview.online.window.sh [--keep]
#
# Needs the installation's files the window reads (`original-data/install`, or INSTALL=<dir>),
# xdotool, Xvfb and ImageMagick (as `h3play.py`); builds `h3-server` (the root's workspace) and
# `h3-map-view` (the clients', release: the window's frames are read back as they are made), but
# with SERVER= and VIEW=, built ones. PORT= the server's port (7980), SECONDS_RUN= the window's
# seconds (`--check`, 300), DAYS= Blue's day limit (1: it leaves at day 2), COMMANDS= another
# command file.
#
# The expectations: each seat ends well (Red's window's check held: every frame read back exact,
# every frame made afresh the same, the headless loop's check of the whole view the same); Red's
# report holds the overview twice, its dismissal and its hire taken, the town's screen it closed
# for; the server's journal holds Red's commands as listed below and no other; each seat's record is
# the server's from its first message. It prints both reports and ends 0 when all came; --keep keeps
# the scratch directory (as `quick.online.window.sh`'s).
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
install=${INSTALL:-$root/original-data/install}
situation=$root/clients/map/overview/overview-few.toml
commands=${COMMANDS:-$root/clients/map/games/overview.online.window.txt}
port=${PORT:-7980}
seconds=${SECONDS_RUN:-300}
days=${DAYS:-1}
keep=${1:-}

[ -d "$install/Data" ] || { echo "no installation: $install (or INSTALL=<dir>)" >&2; exit 2; }
[ -n "${SERVER:-}" ] || (cd "$root" && cargo build -q -p h3-server --bin h3-server)
[ -n "${VIEW:-}" ] || (cd "$root/clients" && cargo build -q --release -p h3-map-client --bin h3-map-view)
server=${SERVER:-$root/target/debug/h3-server}
view=${VIEW:-$root/clients/target/release/h3-map-view}

work=$(mktemp -d "${TMPDIR:-/tmp}/overview-window.XXXXXX")
map=$work/kingdom.h3m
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
printf -v quoted '%q ' "$address" --upload "$map" --rules custom --player 0 --name red \
    --record "$work/red.jsonl" "${common[@]}"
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
# Red's window: its check whole, the overviews, its record.
expect "$report" "read back: ([0-9]+) of \\1 frames exact"
expect "$report" "afresh: ([0-9]+) of \\1 frames made as the same frame"
expect "$report" "headless: ([0-9]+) of \\1 changes shown as the headless loop's\$"
count "$report" " ms: the Kingdom Overview hosted, [0-9]+ frames shown, closed" 2
expect "$report" "Dismiss.* taken"
expect "$report" "Recruit.* taken"
count "$report" " ms: the town screen hosted, [0-9]+ frames shown, closed" 1
expect "$report" "^the seat's record: the server's, messages 1 to [0-9]+\$"
expect "$work/blue.txt" "^the seat's record: the server's, messages 1 to [0-9]+\$"
# Red's commands as the server took them (its journal), in their order: the dismissal, the hire's
# opening and its purchase, the town's screen, its two End Turns; nothing else of the window. (Once
# the window left, the server's computer plays its seat: unnumbered.)
journal=$work/data/whole/1.journal
taken=$(grep -oE '"Numbered":\{"seq":[0-9]+,"command":"0 [^"]*"' "$journal" | sed -E 's/.*"command":"(.*)"/\1/' \
    | paste -sd'|') || true
wanted="0 army dismiss 0:1|0 town recruit 0 20|0 answer hire buy 0 14|0 town open 0|0 end-turn|0 end-turn"
[ "$taken" = "$wanted" ] || { echo "the journal: $taken" >&2; failed=1; }
exit "$failed"
