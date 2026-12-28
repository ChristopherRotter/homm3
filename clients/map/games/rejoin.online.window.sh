#!/usr/bin/env bash
# E24 M8 T8a (design-m8 §8.50 step 6): a re-join inside a battle and a server's restart in it, in two
# windows against a local `h3-server`, unattended. Red's seat plays in a window under Xvfb, by the
# keys of `rejoin.online.window.txt` (`clients/capture/h3play.py run --connect`: `h3-map-view connect
# --window --check --pressed`, its battle's turns pressed by the battle client's presser), Blue's in
# a window of its own on a second Xvfb display (the same, nothing else done), on the map of
# `rejoin.online.toml` (written by `h3-map-view situation`, gzipped as the server takes a map). The
# game's turns are timed (`[[host_rules]] turn_minutes = 1`), each side's battle clock 180 s, the
# seeds pinned (`seeds`). Day 1: Red steps east and attacks Blue's hero; its connection drops once its
# first command in the battle was answered (`--drop-battle 1`) and its seat re-joins inside it; after
# its second command the server is stopped (SIGTERM twice: the first only drains it) and started
# again on the same data and port: both windows lose their connection, dial again, are told the game
# afresh, leave their battle and view, fight the battle on and open the view after it, Red's level-ups
# open over it (their boxes, each answered by its keys); End Turn.
# Blue's turn runs out in its window. Day 2: Red quits; Blue's window ends at its seconds.
#
#   clients/map/games/rejoin.online.window.sh [--keep]
#
# Needs the installation's files the window reads (`original-data/install`, or INSTALL=<dir>),
# xdotool, Xvfb and ImageMagick (as `h3play.py`); builds `h3-server` (the root's workspace) and
# `h3-map-view` (the clients', release: the window's frames are read back as they are made). PORT=
# the server's port (7984), SECONDS_RUN= Red's window's seconds (`--check`, 420), BLUE_SECONDS=
# Blue's (260), COMMANDS= another command file.
#
# The expectations: each window's checks held, both views' of it (every frame read back exact, every
# frame made afresh the same, the headless loop's check of the whole view the same); Red's report
# holds the drop inside the battle and its re-join, then as Blue's the connection lost, the re-join,
# the game told afresh, the view opened again, the battle open as it opens hosted and closed; no seat
# failed; the server's journal holds Red's two steps, both sides' battle commands and Red's one End
# Turn, each seat's commands numbered one after the other (none played twice), Blue's turn ended by
# the server's clock; each seat's record is the server's from its first message (checked by each
# client against the server's at its end, byte for byte). It prints both reports and ends 0 when all
# came; --keep keeps the scratch directory (the server's logs and journal, `data/whole/1.journal`;
# Red's report and its screens under `red/`, Blue's report `blue.txt`, the records `red.jsonl` and
# `blue.jsonl`, the map `rejoin.h3m`).
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
install=${INSTALL:-$root/original-data/install}
situation=$root/clients/map/games/rejoin.online.toml
commands=${COMMANDS:-$root/clients/map/games/rejoin.online.window.txt}
port=${PORT:-7984}
seconds=${SECONDS_RUN:-420}
blue_seconds=${BLUE_SECONDS:-260}
keep=${1:-}
# Blue's window's own display (Red's is h3play.py's :77).
blue_display=:78

[ -d "$install/Data" ] || { echo "no installation: $install (or INSTALL=<dir>)" >&2; exit 2; }
(cd "$root" && cargo build -q -p h3-server --bin h3-server)
(cd "$root/clients" && cargo build -q --release -p h3-map-client --bin h3-map-view)
server=$root/target/debug/h3-server
view=$root/clients/target/release/h3-map-view

work=$(mktemp -d "${TMPDIR:-/tmp}/rejoin-window.XXXXXX")
# The windows read no keys or settings of whoever runs this.
export H3_PLAYER_DIR=$work/player
map=$work/rejoin.h3m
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
turn_minutes = 1                    # the original's shortest
battle_ms = 180000                  # each side's battle clock: it outlasts the restart
seeds = [0, 0]                      # the game's and its computer's: every run alike
TOML

server_pid=
serve() {
    "$server" "$work/server.toml" >> "$work/server.log" 2>&1 &
    server_pid=$!
    for _ in $(seq 100); do
        (exec 3<> "/dev/tcp/127.0.0.1/$port") 2> /dev/null && return
        sleep 0.1
    done
    echo "the server does not answer" >&2
    return 1
}
serve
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

address=ws://127.0.0.1:$port
common=(--pins "$work/pins.txt" --packs "$root/packs")
# Red creates the game by uploading the map; its window opens once Blue joined (the game runs).
printf -v quoted '%q ' "$address" --upload "$map" --rules custom --player 0 --name red --pressed \
    --drop-battle 1 --record "$work/red.jsonl" "${common[@]}"
python3 "$root/clients/capture/h3play.py" run "$commands" --install "$install" \
    --out "$work/red" --seconds "$seconds" --connect "$quoted" > "$work/red.out" 2>&1 &
red_pid=$!
# A fresh data directory's first game is game 1: Blue's window joins it once Red's upload created
# it (a refused join ends before its window opens).
(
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
    exit "$blue"
) &
blue_pid=$!

# The server stopped inside the battle, once Red's second command there is in its journal (its drop
# is behind it), and started again on the same data and port.
journal=$work/data/whole/1.journal
restarted=no
for _ in $(seq 3000); do
    kill -0 "$red_pid" 2> /dev/null || break
    if [ "$(grep -cF '"command":"0 battle ' "$journal" 2> /dev/null || true)" -ge 2 ] 2> /dev/null; then
        kill -TERM "$server_pid"
        sleep 0.3
        kill -TERM "$server_pid" 2> /dev/null || true
        wait "$server_pid" 2> /dev/null || true
        # What each side's battle had played by then.
        cp "$journal" "$work/before.journal"
        sleep 1.5
        serve
        restarted=yes
        break
    fi
    sleep 0.1
done

red=0
wait "$red_pid" || red=$?
red_pid=
blue=0
wait "$blue_pid" || blue=$?
blue_pid=

failed=0
report=$work/red/play.txt
echo "== red"
cat "$report" 2> /dev/null || true
# h3play.py's own failure (a line that failed, the window never open) after its report.
[ "$red" = 0 ] || cat "$work/red.out"
echo "== blue"
cat "$work/blue.txt"
[ "$red" = 0 ] && [ "$blue" = 0 ] || { echo "a seat failed (red $red, blue $blue)" >&2; failed=1; }
[ "$restarted" = yes ] || { echo "the server was not started again: no battle" >&2; failed=1; }
expect() {
    grep -qE -- "$2" "$1" || { echo "missing in $(basename "$1"): $2" >&2; failed=1; }
}
count() {
    [ "$(grep -cE -- "$2" "$1")" = "$3" ] \
        || { echo "not $3 in $(basename "$1"): $2" >&2; failed=1; }
}
for file in "$report" "$work/blue.txt"; do
    # Both views' checks whole.
    count "$file" "read back: ([0-9]+) of \\1 frames exact" 2
    count "$file" "afresh: ([0-9]+) of \\1 frames made as the same frame" 2
    count "$file" "headless: ([0-9]+) of \\1 changes shown as the headless loop's\$" 2
    # The server's restart: the connection lost once, back, the game told afresh, the view opened
    # again, the battle first.
    count "$file" "the connection was lost: " 1
    count "$file" "the game told afresh: the server restarted\$" 1
    count "$file" " ms: the view opens again: the server restarted and told the game afresh\$" 1
    count "$file" "a battle open as the view opens \\(the record's events [0-9]+\\)\$" 1
    count "$file" "the battle hosted before the view, [0-9]+ frames shown, closed: Victory" 1
    expect "$file" "^the seat's record: the server's, messages 1 to [0-9]+\$"
done
# Red's drop inside the battle and its re-join, then the restart's.
count "$report" "battle: [0-9]+ ms in, day 1: dropped the connection\$" 1
count "$report" "re-joined after message [0-9]+: [0-9]+ since, [0-9]+ ms down" 2
count "$work/blue.txt" "re-joined after message [0-9]+: [0-9]+ since, [0-9]+ ms down" 1
# Red's level-ups, the first open as the view opens: its box asks it, each answered by its keys (E24
# M8 T10, design-m8 §8.57), none with its default.
expect "$report" "^ *0 ms: a decision open as the view opens: its box asks it\$"
count "$report" "which no box of it asks" 0
count "$journal" '"command":"0 answer ' "$(grep -c '^key 2 ' "$commands")"
# The journal: Red's two steps, its End Turn, Blue's turn ended by the server's clock, the battle's
# commands on both sides before and after the restart, no seat's number twice or left out.
for command in "0 move 0 6,5,0" "0 move 0 7,5,0" "0 end-turn"; do
    [ "$(grep -cF -- "\"command\":\"$command\"" "$journal")" = 1 ] \
        || { echo "the journal: not one: $command" >&2; failed=1; }
done
[ "$(grep -cF '"command":"1 end-turn"' "$journal")" = 0 ] \
    || { echo "the journal: an End Turn of Blue's own" >&2; failed=1; }
python3 - "$work/before.journal" "$journal" <<'PY' || failed=1
import json
import sys

before, after = ([json.loads(l) for l in open(p) if l.strip()] for p in sys.argv[1:])
numbered = lambda lines: [l["Numbered"] for l in lines if "Numbered" in l]
fights = lambda lines, p: sum(n["command"].startswith(f"{p} battle ") for n in numbered(lines))
wrong = []
if after[: len(before)] != before:
    wrong.append("the journal after the restart does not go on from the one before it")
for player in "01":
    seqs = [n["seq"] for n in numbered(after) if n["command"].startswith(player + " ")]
    if seqs != list(range(1, len(seqs) + 1)):
        wrong.append(f"player {player}'s numbers: {seqs}")
    if not 0 < fights(before, player) < fights(after, player):
        wrong.append(f"player {player}'s battle commands: {fights(before, player)} before the "
                     f"restart, {fights(after, player)} in all")
for why in wrong:
    print("the journal:", why, file=sys.stderr)
sys.exit(bool(wrong))
PY
exit "$failed"
