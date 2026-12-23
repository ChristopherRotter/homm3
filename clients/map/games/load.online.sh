#!/usr/bin/env bash
# E24 M8 (design-m8 §8.63): a network game saved on a local `h3-server`, left, loaded and played on,
# headless (`h3-map-view connect`). Ann hosts and Bob joins; Ann saves as "Friday" at her turn of
# day 2, both play day 3 and leave: the game, nobody in it, stops. Ann hosts her save (`--host
# --load`), Bob joins with no file at all: both play on from day 2. The server starts again, and the
# same save is loaded a second time, Ann in Bob's colour; then Ann's automatic save, which the first
# game left behind, goes on from the end of her last turn. What is refused: another key,
# the stopped game's own seat.
#
#   clients/map/games/load.online.sh [--keep]
#
# Needs no file of the original (MAP=<file> plays another map). PORT= the server's port (7991).
# Builds `h3-server` (the root's workspace) and `h3-map-view` (the clients'). It prints every report
# and ends 0 when every expected line came, each seat's record the server's (`FetchRecord`, checked
# by each client at its end); --keep keeps the scratch directory.
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
map=${MAP:-$root/fixtures/maps/e10-start-36.h3m}
port=${PORT:-7991}
keep=${1:-}

(cd "$root" && cargo build -q -p h3-server --bin h3-server)
(cd "$root/clients" && cargo build -q -p h3-map-client --bin h3-map-view)
server=$root/target/debug/h3-server
view=$root/clients/target/debug/h3-map-view

work=$(mktemp -d "${TMPDIR:-/tmp}/load-online.XXXXXX")
cat > "$work/server.toml" <<TOML
[server]
bind = "127.0.0.1:$port"
data = "$work/data"
anonymous = true

[content]
packs = "$root/packs"

[limits]
whole_empty_ms = 500   # a game nobody is in stops, then only loads

[[host_rules]]
id = "custom"
packs = ["base", "ab", "sod"]
profile = "base:faithful"
TOML

server_pid=
serves() {
    "$server" "$work/server.toml" >> "$work/server.log" 2>&1 &
    server_pid=$!
    for _ in $(seq 100); do
        (exec 3<> "/dev/tcp/127.0.0.1/$port") 2> /dev/null && return
        sleep 0.1
    done
    echo "the server does not serve:" >&2
    cat "$work/server.log" >&2
    exit 1
}
stops() {
    kill "$server_pid" 2> /dev/null || true
    wait "$server_pid" 2> /dev/null || true
}
cleanup() {
    stops
    if [ "$keep" = --keep ]; then echo "kept: $work"; else rm -rf "${work:?}"; fi
}
trap cleanup EXIT

failed=0
fail() { echo "$1" >&2; failed=1; }
address=ws://127.0.0.1:$port
# <report> <who> <connect's arguments>…: one seat's session, the player's own folder its seats, pins
# and saves (Bob keeps none).
plays() {
    local report=$1 who=$2 saves=()
    shift 2
    mkdir -p "$work/$who"
    [ "$who" != Ann ] || saves=(--saves "$work/Ann")
    timeout 300 "$view" connect "$address" --name "$who" --packs "$root/packs" \
        --pins "$work/$who/servers.txt" --seats "$work/$who/seats.toml" "${saves[@]}" "$@" \
        > "$work/$report.txt" 2>&1
}
# <round> <Ann's arguments>… -- <Bob's>…: both seats of one game, their reports <round>-ann, -bob.
both() {
    local round=$1 ann=() bob_pid ann_pid ann_end=0 bob_end=0
    shift
    while [ "$1" != -- ]; do ann+=("$1"); shift; done
    shift
    plays "$round-ann" Ann "${ann[@]}" &
    ann_pid=$!
    plays "$round-bob" Bob "$@" &
    bob_pid=$!
    wait "$ann_pid" || ann_end=$?
    wait "$bob_pid" || bob_end=$?
    for side in ann bob; do
        echo "== $round: $side"
        cat "$work/$round-$side.txt"
        grep -q "^the seat's record: the server's, messages 1 to " "$work/$round-$side.txt" \
            || fail "$round-$side: its record is not the server's whole"
    done
    [ "$ann_end$bob_end" = 00 ] || fail "$round: a client failed (Ann $ann_end, Bob $bob_end)"
}
has() { grep -qxF -- "$2" "$work/$1.txt" || fail "$1: missing: $2"; }
# <report> <day>: the first turn it ended.
from() {
    local first
    first=$(grep -m 1 -oE '^day [0-9]+: ended' "$work/$1.txt" || true)
    [ "$first" = "day $2: ended" ] || fail "$1: begins with '$first', not day $2"
}

serves
both first --host "Friday night" --map "$map" --rules custom --colour red --begin-when 2 \
    --bonus gold --save 2:Friday --days 3 -- --join "Friday night" --bonus artifact --days 3
has first-ann "day 2: saves as Friday"
has first-ann "saved: Friday.GM2"
has first-ann "kept by itself: AUTOSAVE.GM2"
from first-ann 1
[ "$(cd "$work/Ann" && echo *.GM*)" = "AUTOSAVE.GM2 Friday.GM2" ] || fail "Ann's saves: $(ls "$work/Ann")"
grep -rlE '^key|token' "$work/Ann" > /dev/null || fail "Ann's files hold no key"
cp "$work/Ann/AUTOSAVE.GM2" "$work/first.GM2"
sleep 1.5

# The game nobody was in: over for its seats.
plays stopped-ann Ann --game 1 --player 0 --days 4 && fail "the stopped game took its seat back"
grep -q GameStopped "$work/stopped-ann.txt" || fail "stopped-ann: not told that the game stopped"

both second --host "Friday again" --load "$work/Ann/Friday.GM2" --begin-when 2 --days 3 \
    -- --join "Friday again" --days 3
has second-ann "slot 0 (Ann) plays red"
has second-ann "slot 1 (Bob) plays blue"
has second-ann "red: town random, hero random, bonus gold, handicap 0"
has second-bob "joined the setup 1 in slot 1"
has second-bob "content: Same"
from second-ann 2
from second-bob 2

stops
serves
both third --host "Friday thrice" --load "$work/Ann/Friday.GM2" --colour blue --begin-when 2 \
    --days 3 -- --join "Friday thrice" --days 3
has third-ann "slot 0 (Ann) plays blue"
has third-bob "slot 1 (Bob) plays red"
from third-ann 2
from third-bob 2

both fourth --host "The automatic one" --load "$work/first.GM2" --begin-when 2 --days 5 \
    -- --join "The automatic one" --days 5
from fourth-ann 4
grep -qE '^day 5: ended' "$work/fourth-bob.txt" || fail "fourth-bob: no day 5"

# Another key: the server knows no such save.
sed -E 's/^(key = ")[^"]*/\1another/' "$work/Ann/Friday.GM2" > "$work/another.GM2"
! cmp -s "$work/Ann/Friday.GM2" "$work/another.GM2" || fail "the file's key was not changed"
plays another-ann Ann --host Another --load "$work/another.GM2" && fail "another key was taken"
grep -q 'NoSuchSave' "$work/another-ann.txt" || fail "another-ann: not refused NoSuchSave"

for one in stopped-ann another-ann; do echo "== $one"; cat "$work/$one.txt"; done
[ "$failed" = 0 ] && echo "== saved, stopped, loaded three times: every seat's record is the server's"
exit "$failed"
