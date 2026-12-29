#!/usr/bin/env bash
# E24 L1 (docs/epics/E24-design-last.md §9.10 to §9.17): the visits' window games over a server:
# `gifts.window.txt` on `gifts.toml`, `leaps.window.txt` on `leaps.toml`, `meets.window.txt` on
# `meets.toml`, since E24 L4 (§9.40 to §9.44) `after.window.txt` on `after.toml`, what follows a battle, and
# since L9b (§9.98) `errands.window.txt` on `errands.toml`, and since L5b (§9.117) a computer ally's gift
# and request, `ally.online.window.txt` on `ally.toml` (this folder), each by Red's
# seat of a local `h3-server` in a window under Xvfb (`h3play.py run --connect`: `h3-map-view connect
# --window --check`), Blue the server's computer (`ally`'s Green too); the seeds pinned.
#
#   clients/map/games/visits.online.window.sh [gifts|leaps|meets|after|errands|ally]... [--keep]
#
# Needs the installation's files the window reads (`original-data/install`, or INSTALL=<dir>), xdotool,
# Xvfb and ImageMagick (as `h3play.py`), and `h3-server` (the root's workspace, built here) and
# `h3-map-view` (the clients', release). PORT= the server's port (7984), SECONDS_RUN= the window's
# seconds (300).
#
# The expectations: the command files' own (`expect`: every new treasury on the resource bar at rest,
# each box's visit), no walk refused, the window's check whole, the seat's record the server's byte for
# byte. It prints the reports and ends 0 when all came; --keep keeps the scratch directory.
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
install=${INSTALL:-$root/original-data/install}
port=${PORT:-7984}
seconds=${SECONDS_RUN:-300}
keep=
games=()
for word in "$@"; do
    case $word in --keep) keep=1 ;; *) games+=("$word") ;; esac
done
[ ${#games[@]} -gt 0 ] || games=(gifts leaps meets after errands ally)

[ -d "$install/Data" ] || { echo "no installation: $install (or INSTALL=<dir>)" >&2; exit 2; }
[ -x "$root/target/debug/h3-server" ] || (cd "$root" && cargo build -q -p h3-server --bin h3-server)
server=$root/target/debug/h3-server
view=$root/clients/target/release/h3-map-view
[ -x "$view" ] || { echo "$view: build it first" >&2; exit 2; }

work=$(mktemp -d "${TMPDIR:-/tmp}/visits-window.XXXXXX")
export H3_PLAYER_DIR=$work/player
server_pid=
cleanup() {
    python3 "$root/clients/capture/h3play.py" stop 2> /dev/null || true
    [ -z "$server_pid" ] || kill "$server_pid" 2> /dev/null || true
    [ -z "$server_pid" ] || wait "$server_pid" 2> /dev/null || true
    if [ -n "$keep" ]; then echo "kept: $work"; else rm -rf "$work"; fi
}
trap cleanup EXIT
cat > "$work/server.toml" <<EOF
[server]
bind = "127.0.0.1:$port"
data = "$work/data"
anonymous = true

[limits]
games_per_address = 6               # the six games, one after another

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
for _ in $(seq 100); do
    (exec 3<> "/dev/tcp/127.0.0.1/$port") 2> /dev/null && break
    sleep 0.1
done

failed=0
for game in "${games[@]}"; do
    out=$work/$game
    mkdir -p "$out"
    (cd "$root/clients" && "$view" situation "$root/clients/map/games/$game.toml" \
        --out "$out/bare.h3m" --install "$install") > "$out/situation.txt"
    gzip -c "$out/bare.h3m" > "$out/$game.h3m"
    commands=$root/clients/map/games/$game.window.txt
    computers=(--computer 1)
    if [ "$game" = ally ]; then
        commands=$root/clients/map/games/ally.online.window.txt
        computers+=(--computer 2)
    fi
    printf -v quoted '%q ' "ws://127.0.0.1:$port" --upload "$out/$game.h3m" --rules custom \
        --player 0 "${computers[@]}" --name red --record "$out/red.jsonl" --pins "$work/pins.txt" \
        --packs "$root/packs"
    python3 "$root/clients/capture/h3play.py" run "$commands" \
        --install "$install" --out "$out/red" --seconds "$seconds" --drawn-cursor \
        --connect "$quoted" > "$out/red.out" 2>&1 || { cat "$out/red.out"; failed=1; }
    report=$out/red/play.txt
    echo "== $game"
    cat "$report" 2> /dev/null || true
    for line in "read back: ([0-9]+) of \\1 frames exact" \
        "headless: ([0-9]+) of \\1 changes shown as the headless loop's\$" \
        "^the seat's record: the server's, messages 1 to [0-9]+\$"; do
        grep -qE -- "$line" "$report" || { echo "$game: missing: $line" >&2; failed=1; }
    done
    if grep -E " refused: |not the engine's treasury" "$report" >&2; then failed=1; fi
done
exit "$failed"
