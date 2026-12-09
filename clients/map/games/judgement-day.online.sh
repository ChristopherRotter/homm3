#!/usr/bin/env bash
# E24 M8 T4b (design-m8 §8.17): two map clients play Judgement Day on a local `h3-server` to day 8,
# headless, each its own player's lines of `judgement-day.online.txt` (`h3-map-view connect
# --script`, the plain player after them), the server's computer playing Purple from the game's
# creation (`--computer 2`), its seeds pinned by the operator's `seeds` (`[[host_rules]]`) so that
# every run repeats. Red creates the game by uploading the map (`--upload`), Blue joins it.
# E24 M8 T4c (design-m8 §8.18): Blue drops its connection once its view shows day DROP (5) and
# re-takes its seat by its token at once (`--drop`); each client checks its seat's record against
# the server's at its end (byte for byte) and writes it (`--record`, `red.jsonl`, `blue.jsonl` in
# the scratch directory).
#
#   clients/map/games/judgement-day.online.sh [--keep]
#
# Needs the shipped map (`original-data/install/Maps/Judgement Day.h3m`, or MAP=<file>); builds
# `h3-server` (the root's workspace) and `h3-map-view` (the clients'). Each `# expect <player>:
# <line>` of the script is a line that player's report must hold. It prints both reports and ends
# 0 when both clients ended well and every expected line came; --keep keeps the scratch directory
# (the server's log and journal, `data/whole/1.journal`: every command played, the battles'
# among them).
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
map=${MAP:-$root/original-data/install/Maps/Judgement Day.h3m}
script=${SCRIPT:-$root/clients/map/games/judgement-day.online.txt}
days=${DAYS:-8}
drop=${DROP:-5}
port=${PORT:-7979}
keep=${1:-}

[ -f "$map" ] || { echo "no map: $map (stage the shipped maps, or MAP=<file>)" >&2; exit 2; }
(cd "$root" && cargo build -q -p h3-server --bin h3-server)
(cd "$root/clients" && cargo build -q -p h3-map-client --bin h3-map-view)
server=$root/target/debug/h3-server
view=$root/clients/target/debug/h3-map-view

work=$(mktemp -d "${TMPDIR:-/tmp}/judgement-day-online.XXXXXX")
cat > "$work/server.toml" <<EOF
[server]
bind = "127.0.0.1:$port"
data = "$work/data"
anonymous = true

[content]
packs = "$root/packs"

[limits]
messages_per_second = 2000          # two scripted clients on one address
messages_per_address = 4000

[[host_rules]]
id = "custom"
packs = ["base", "ab", "sod"]
profile = "base:faithful"
seeds = [0, 0]                      # the game's and its computer's: every run alike
EOF

"$server" "$work/server.toml" > "$work/server.log" 2>&1 &
server_pid=$!
cleanup() {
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
common=(--days "$days" --script "$script" --pins "$work/pins.txt" --packs "$root/packs")
"$view" connect "$address" --upload "$map" --rules custom --player 0 --computer 2 \
    --name red --record "$work/red.jsonl" "${common[@]}" > "$work/red.txt" 2>&1 &
red_pid=$!
# A fresh data directory's first game is game 1 (the client prints its lines at its end): Blue
# joins it once Red's upload created it.
join() {
    for _ in $(seq 300); do
        "$view" connect "$address" --game 1 --player 1 --name blue --drop "$drop" \
            --record "$work/blue.jsonl" "${common[@]}" > "$work/blue.txt" 2>&1 && return 0
        grep -q "refused: NoSuchGame" "$work/blue.txt" || return 1
        sleep 0.1
    done
    return 1
}
join &
blue_pid=$!
# The first to fail stops the other, which would wait for it until the server's idle timeout.
red=0 blue=0
while kill -0 "$red_pid" 2> /dev/null && kill -0 "$blue_pid" 2> /dev/null; do sleep 0.5; done
if ! kill -0 "$red_pid" 2> /dev/null; then
    wait "$red_pid" || red=$?
    [ "$red" = 0 ] || { pkill -P "$blue_pid" 2> /dev/null; kill "$blue_pid" 2> /dev/null; } || true
    wait "$blue_pid" || blue=$?
else
    wait "$blue_pid" || blue=$?
    [ "$blue" = 0 ] || kill "$red_pid" 2> /dev/null || true
    wait "$red_pid" || red=$?
fi

failed=0
for side in red blue; do
    echo "== $side"
    cat "$work/$side.txt"
done
[ "$red" = 0 ] && [ "$blue" = 0 ] || { echo "a client failed (red $red, blue $blue)" >&2; failed=1; }
while IFS= read -r expect; do
    player=${expect%%:*}
    line=${expect#*: }
    file=$work/$([ "$player" = 0 ] && echo red || echo blue).txt
    grep -qxF -- "$line" "$file" || { echo "missing for player $player: $line" >&2; failed=1; }
done < <(sed -n 's/^# expect \([0-9]\): /\1: /p' "$script")
# E24 M8 T4c: each seat's record the server's from its first message; Blue's drop and re-join.
for side in red blue; do
    grep -q "^the seat's record: the server's, messages 1 to " "$work/$side.txt" \
        || { echo "$side: its record is not the server's whole" >&2; failed=1; }
done
grep -qx "day $drop: dropped the connection" "$work/blue.txt" \
    && grep -q "^re-joined after message " "$work/blue.txt" \
    || { echo "blue: no drop and re-join on day $drop" >&2; failed=1; }
exit "$failed"
