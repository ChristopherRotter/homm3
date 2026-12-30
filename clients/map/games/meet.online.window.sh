#!/usr/bin/env bash
# E24 M8 (design-m8 §8.64, §8.69, the user's answers of 2026-12-29): an ally's hero meets a waiting player's, in
# both windows against a local `h3-server`, unattended. Red's and Blue's seats, allies, each in a
# window on an Xvfb display of its own (`h3-map-view connect --window --check`), driven in turn by the
# lines below (`clients/capture/h3play.py do`: the keys and the mouse by xdotool), the server's
# computer the third player, on the map of `meet.online.toml` (written by `h3-map-view situation`,
# gzipped as the server takes a map); the turns untimed, the seeds pinned. Day 1: Red's End Turn. Blue's
# hero walks east eight steps, the last onto Red's: his exchange screen at once. In Red's window his
# walk shows as it happens, then the map on Red's hero, then the screen. Blue gives a stack, which Red's
# window shows, then OK closes both. Blue steps back, End Turn; the computer's turn. Day 2: Blue's whole
# walk, that step too, shows again before Red's turn; both quit.
#
#   clients/map/games/meet.online.window.sh [--keep]
#
# Needs the installation's files the window reads (`original-data/install`, or INSTALL=<dir>),
# xdotool, Xvfb and ImageMagick (as `h3play.py`); builds `h3-server` (the root's workspace) and
# `h3-map-view` (the clients', release). PORT= the server's port (7988), SECONDS_RUN= each window's
# seconds at most (`--check`, 180).
#
# The expectations: each window's check held (every frame read back exact, every frame made afresh the
# same, the headless loop's check of the whole view the same); Red's report holds the walk shown as it
# happens, the meeting, the screen hosted and closed with Blue's, and the walks shown again before its
# turn alone, in this order; the journal the meeting's move, the stack given and its close; each seat's record
# the server's. It prints both reports and ends 0 when all came; --keep keeps the scratch directory (the
# stills under `red/` and `blue/`, the reports, the records, the server's log and journal).
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
install=${INSTALL:-$root/original-data/install}
port=${PORT:-7988}
seconds=${SECONDS_RUN:-180}
keep=${1:-}
declare -A display=([red]=:77 [blue]=:78)

[ -d "$install/Data" ] || { echo "no installation: $install (or INSTALL=<dir>)" >&2; exit 2; }
(cd "$root" && cargo build -q -p h3-server --bin h3-server)
(cd "$root/clients" && cargo build -q --release -p h3-map-client --bin h3-map-view)
server=$root/target/debug/h3-server
view=$root/clients/target/release/h3-map-view

work=$(mktemp -d "${TMPDIR:-/tmp}/meet-window.XXXXXX")
# The windows read no keys or settings of whoever runs this.
export H3_PLAYER_DIR=$work/player
map=$work/meet.h3m
(cd "$root/clients" && "$view" situation "$root/clients/map/games/meet.online.toml" \
    --out "$work/bare.h3m" --install "$install") > "$work/situation.txt"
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

pids=()
"$server" "$work/server.toml" > "$work/server.log" 2>&1 &
pids+=($!)
for d in "${display[@]}"; do
    Xvfb "$d" -screen 0 800x600x24 -nolisten tcp > /dev/null 2>&1 &
    pids+=($!)
done
declare -A seat
cleanup() {
    kill "${seat[@]}" "${pids[@]}" 2> /dev/null || true
    wait "${pids[@]}" 2> /dev/null || true
    if [ "$keep" = --keep ]; then echo "kept: $work"; else rm -rf "$work"; fi
}
trap cleanup EXIT
for _ in $(seq 100); do
    (exec 3<> "/dev/tcp/127.0.0.1/$port") 2> /dev/null && break
    sleep 0.1
done

# A seat's window: its name, then connect's own arguments.
window() {
    local name=$1
    shift
    (cd "$root/clients" && DISPLAY=${display[$name]} exec "$view" connect "ws://127.0.0.1:$port" "$@" \
        --name "$name" --record "$work/$name.jsonl" --pins "$work/pins.txt" --packs "$root/packs" \
        --window --install "$install" --mute --scale 1 --check "$seconds") > "$work/$name.txt" 2>&1 &
    seat[$name]=$!
}
# A line of `h3play.py` in the window of `$1`.
at() {
    local name=$1
    shift
    H3PLAY_DISPLAY=${display[$name]} python3 "$root/clients/capture/h3play.py" do "$*" \
        --out "$work/$name" > /dev/null
}
# Until the server's journal holds the command that begins as `$1`, a minute at most.
played() {
    for _ in $(seq 600); do
        grep -qF -- "\"command\":\"$1" "$journal" 2> /dev/null && return
        sleep 0.1
    done
    echo "the journal: not in a minute: $1" >&2
    return 1
}

journal=$work/data/whole/1.journal
window red --upload "$map" --rules custom --player 0 --computer 2
for _ in $(seq 100); do
    [ -e "$journal" ] && break
    sleep 0.1
done
window blue --game 1 --player 1

# Day 1: both windows open (the view's frame, its gold); Red ends its turn (E, then Enter for the move
# reminder's question).
at red await 5 5 ad9252 120
at blue await 5 5 ad9252 120
sleep 2
at red key e
sleep 1.5
at red key Return
played "0 end-turn"
sleep 2
at red shot waiting
# Blue's hero to Red's by two clicks on it: the exchange in Blue's window at once, the walk in Red's.
at blue click 568 280
sleep 1
at blue click 568 280
played "1 walk"
for k in 1 2 3; do at red shot "walk$k"; done
sleep 2
at blue shot exchange
at red shot exchange
# Blue gives its third stack to Red's hero's fifth slot (a click on each), then OK.
at blue click 157 147
at blue click 647 147
played "1 army move"
sleep 1
at red shot given
at blue key Return
played "1 answer close"
sleep 1
at red shot after
# A step back, End Turn; the computer's turn; Red's day 2 after that step alone.
at blue key Left
played "1 move 1 10,5,0"
at blue key e
sleep 1.5
at blue key Return
at red await 774 584 ffffff 60
sleep 2
at red shot day2
at red quit
at blue quit
failed=0
for name in red blue; do
    wait "${seat[$name]}" || { echo "$name's seat failed" >&2; failed=1; }
    unset "seat[$name]"
    echo "== $name"
    cat "$work/$name.txt"
done
expect() {
    grep -qE -- "$2" "$1" || { echo "missing in $(basename "$1"): $2" >&2; failed=1; }
}
count() {
    [ "$(grep -cE -- "$2" "$1")" = "$3" ] \
        || { echo "not $3 in $(basename "$1"): $2" >&2; failed=1; }
}
for name in red blue; do
    report=$work/$name.txt
    expect "$report" "read back: ([0-9]+) of \\1 frames exact"
    expect "$report" "afresh: ([0-9]+) of \\1 frames made as the same frame"
    expect "$report" "headless: ([0-9]+) of \\1 changes shown as the headless loop's\$"
    expect "$report" "^the seat's record: the server's, messages 1 to [0-9]+\$"
done
# Red's window: the meeting, its screen closed with Blue's, the walks again before Red's turn alone; in
# this order; the walk to the meeting shown before its screen.
report=$work/red.txt
order=" ms: (an ally's hero met the viewer's|the others' walks show again before .*|the others' walks are shown|the meeting closed: the trade is over|the host's meeting hosted, [0-9]+ frames shown, closed: Return)$"
told=$(grep -oE -- "$order" "$report" | sed -E 's/[0-9]+ frames/n frames/' | uniq || true)
want=" ms: an ally's hero met the viewer's
 ms: the meeting closed: the trade is over
 ms: the host's meeting hosted, n frames shown, closed: Return
 ms: the others' walks show again before the viewer's turn
 ms: the others' walks are shown"
[ "$told" = "$want" ] || { printf 'red: not in this order:\n%s\n' "$told" >&2; failed=1; }
walk=$(grep -nE " ms: another's walk shows as it happens\$" "$report" | head -1 | cut -d: -f1 || true)
screen=$(grep -nE " ms: the host's meeting hosted, " "$report" | head -1 | cut -d: -f1 || true)
[ "${walk:-9999}" -lt "${screen:-0}" ] || { echo "red: no walk shown before the exchange" >&2; failed=1; }
count "$report" "the meeting was over before it could show" 0
count "$work/blue.txt" "an ally's hero met the viewer's" 0
exit "$failed"
