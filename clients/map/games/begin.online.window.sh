#!/usr/bin/env bash
# E24 M8 T7e (design-m8 §8.48): a network game from the main menu to day 2 in two windows of the
# game's own program (`h3-client shell --window`), as two players would sit down to it, against a
# local `h3-server`. Each window has a display of its own and is driven by the lines of
# `begin.online.windows.txt` in turn (`clients/capture/h3play.py do`: the mouse and the keys by
# xdotool). Red: New Game, Multiplayer, its name, TCP/IP, Host, the map, the advanced options, a
# line of the chat, Begin. Blue: the same up to TCP/IP, then the game by the list and Join (or with
# --search by its address: Search, then Join), its town, a line. Begin: the loading screen on Red's
# side, the wait, then the loading screen on Blue's, both on the map; Red's
# End Turn, Blue's, day 2; each quits. Then both start again with the seats they kept (by
# `begin.online.again.windows.txt`): Red's window by `--online`, open on its day 2; Blue's from the
# main menu (E24 M8 T10, design-m8 §8.58, §8.63): Load Game, the begun game's row in the Multiplayer
# dialog's list, open to its seat's holder there alone, and Join; it opens waiting. Red's End Turn, Blue's turn; each quits.
#
#   clients/map/games/begin.online.window.sh [--search] [--slow] [--keep]
#
# --slow puts a slow wire between the clients and the server (SLOW_BYTES a second up and down,
# "3000 60000"): the guest's wait then lasts, its box on several stills. (The host's bar has its
# file's part at once all the same: it counts what the socket took, and the system's buffer takes
# these files whole.) The maps offered are the three of MAPS below, so that the list is short and the same
# everywhere. A first Begin is refused: the host's file is another map's by then (the server's
# `OtherMap`), the setup goes on.
#
# Needs the installation's files (`original-data/install`, or INSTALL=<dir>), xdotool, Xvfb and
# ImageMagick; builds `h3-server` (the root's workspace) and `h3-client` (the clients'; PROFILE=
# debug, its default, or release). PORT= the server's port (7984), SECONDS_RUN= each window's play's
# seconds (`--check`, 600).
#
# The expectations: every line of the command file played (each `await` sees its pixel in time);
# each window's report holds the screens it passed, the seat played, its check whole (every frame
# read back exact, made afresh the same, the headless loop's the same), its record the server's,
# byte for byte; the game's journal holds the setup's choices (Blue's town, both human) and one End
# Turn of each. It prints both reports and ends 0 when all came; --keep keeps the scratch directory
# (the server's log and journal, `red.txt` and `blue.txt`, the stills under `shots/`).
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
install=${INSTALL:-$root/original-data/install}
commands=${COMMANDS:-$root/clients/map/games/begin.online.windows.txt}
port=${PORT:-7984}
seconds=${SECONDS_RUN:-600}
profile=${PROFILE:-debug}
slow_bytes=${SLOW_BYTES:-3000 60000}
red_display=${RED_DISPLAY:-:78}
blue_display=${BLUE_DISPLAY:-:79}
MAPS=("Good to Go.h3m" "Judgement Day.h3m" "Elbow Room.h3m")
way=list slow= keep=
for flag in "$@"; do
    case $flag in
        --search) way=search ;;
        --slow) slow=1 ;;
        --keep) keep=1 ;;
        *) echo "usage: $(basename "$0") [--search] [--slow] [--keep]" >&2; exit 2 ;;
    esac
done

[ -d "$install/Data" ] || { echo "no installation: $install (or INSTALL=<dir>)" >&2; exit 2; }
(cd "$root" && cargo build -q -p h3-server --bin h3-server)
if [ "$profile" = release ]; then release=(--release); else release=(); fi
(cd "$root/clients" && cargo build -q "${release[@]}" -p h3-client --bin h3-client)
server=$root/target/debug/h3-server
client=$root/clients/target/$profile/h3-client

work=$(mktemp -d "${TMPDIR:-/tmp}/begin-window.XXXXXX")
# The installation with these maps alone (links: nothing of the original is copied or written).
mkdir -p "$work/install/Maps" "$work/shots"
for entry in "$install"/*; do
    name=$(basename "$entry")
    [ "${name,,}" = maps ] || ln -s "$(realpath "$entry")" "$work/install/$name"
done
for map in "${MAPS[@]}"; do ln -s "$(realpath "$install/Maps/$map")" "$work/install/Maps/$map"; done
cat > "$work/server.toml" <<EOF
[server]
bind = "127.0.0.1:$port"
addresses = ["ws://127.0.0.1:$((port + 100))"]  # the slow wire's (--slow)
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

pids=()
cleanup() {
    for pid in "${pids[@]}"; do kill "$pid" 2> /dev/null || true; done
    wait 2> /dev/null || true
    if [ -n "$keep" ]; then echo "kept: $work"; else rm -rf "${work:?}"; fi
}
trap cleanup EXIT
"$server" "$work/server.toml" > "$work/server.log" 2>&1 &
pids+=($!)
address=127.0.0.1:$port
if [ -n "$slow" ]; then
    address=127.0.0.1:$((port + 100))
    # shellcheck disable=SC2086 # up and down
    python3 -I "$root/clients/map/games/slow_wire.py" "$((port + 100))" "$port" $slow_bytes \
        > "$work/wire.log" 2>&1 &
    pids+=($!)
fi
for display in "$red_display" "$blue_display"; do
    Xvfb "$display" -screen 0 800x600x24 -nolisten tcp > /dev/null 2>&1 &
    pids+=($!)
done
for port_open in "$port" "${address#*:}"; do
    for _ in $(seq 100); do
        (exec 3<> "/dev/tcp/127.0.0.1/$port_open") 2> /dev/null && break
        sleep 0.1
    done
done

# Each window in a folder of its own (its settings, pins and saves), no sound.
declare -A display=([red]=$red_display [blue]=$blue_display)
# The shell's window of <seat> with these options more, its report <seat><round>.txt.
declare -A window=()
starts() {
    local seat=$1 round=$2
    shift 2
    (cd "$work/$seat" && DISPLAY=${display[$seat]} H3_PLAYER_DIR="$work/$seat" \
        exec "$client" shell --window --no-intro \
        --scale 1 --install "$work/install" --check "$seconds" "$@") \
        < /dev/null > "$work/$seat$round.txt" 2>&1 &
    window[$seat]=$!
    pids+=($!)
}
for seat in red blue; do
    mkdir -p "$work/$seat"
    printf '[battle]\nmusic_volume = 0\nsound_volume = 0\n' > "$work/$seat/settings.toml"
    known=(--server "$address")
    [ "$seat $way" != "blue search" ] || known=()
    starts "$seat" "" "${known[@]}"
done

failed=0
fail() { echo "$1" >&2; failed=1; }
# Both windows as they stand at a failing line.
stills() {
    for seat in red blue; do
        DISPLAY=${display[$seat]} import -window root "$work/shots/failed-$seat.png" || true
    done
}
# The command file's lines in turn: `<seat> <command>`, `<seat>@<way> <command>` for one way alone,
# {address} the server's; `files swap` and `files back` for the refused Begin.
drive() {
    local line seat rest number=0
    while IFS= read -r line <&3; do
        number=$((number + 1))
        line=${line%%#*}
        [ -n "${line// /}" ] || continue
        read -r seat rest <<< "$line"
        case $seat in
            # The host's selected map's file another map's from now on (the server then refuses
            # its Begin), and its own again.
            files)
                case $rest in
                    swap) map=${MAPS[2]} ;;
                    back) map=${MAPS[0]} ;;
                esac
                ln -sfn "$(realpath "$install/Maps/$map")" "$work/install/Maps/${MAPS[0]}"
                continue
                ;;
            *@*) [ "${seat#*@}" = "$way" ] || continue; seat=${seat%@*} ;;
        esac
        rest=${rest//\{address\}/$address}
        # shellcheck disable=SC2086 # a command and its words
        H3PLAY_DISPLAY=${display[$seat]} H3PLAY_TITLE="h3-client shell" \
            python3 "$root/clients/capture/h3play.py" do $rest --out "$work/shots" \
            || { fail "line $number: $seat $rest"; stills; return; }
    done 3< "$1"
}
expect() { grep -qE -- "$2" "$work/$1.txt" || fail "$1: missing: $2"; }
# The lines of <file> driven, both windows' ends waited for, their reports <seat><round>.txt printed
# and checked.
played() {
    local seat round=$2
    drive "$1"
    if [ "$failed" = 0 ]; then
        for seat in red blue; do wait "${window[$seat]}" || fail "$seat's window failed ($?)"; done
    fi
    for seat in red blue; do
        echo "== $seat$round"
        cat "$work/$seat$round.txt"
    done
    [ "$failed" = 0 ] || exit 1
    for seat in red blue; do
        expect "$seat$round" "read back: ([0-9]+) of \\1 frames exact"
        expect "$seat$round" "afresh: ([0-9]+) of \\1 frames made as the same frame"
        expect "$seat$round" "headless: ([0-9]+) of \\1 changes shown as the headless loop's\$"
        expect "$seat$round" "online: the seat's record: the server's, messages 1 to [0-9]+\$"
    done
}
played "$commands" ""
expect red "network: game 1 began, seated as player 0\$"
expect blue "network: game 1 began, seated as player 1\$"
python3 -I - "$work/data/whole/1.journal" <<'EOF' || fail "the journal does not hold the game"
import json, sys, tomllib

lines = [json.loads(line) for line in open(sys.argv[1], encoding="utf-8")]
replay = tomllib.loads(lines[0]["replay"])
players = {p["colour"]: p for p in replay["players"]}
humans = [c for c, p in players.items() if p["human"]]
if humans != [0, 1]:
    sys.exit(f"the journal's humans: {humans}")
print(f"the journal's Blue: {players[1]}")
played = [
    kind["command"]
    for line in lines[1:]
    for name, kind in line.items()
    if name in ("Command", "Numbered")
]
for turn in ("0 end-turn", "1 end-turn"):
    if played.count(turn) != 1:
        sys.exit(f"not one `{turn}`: {played}")
EOF
[ "$failed" = 0 ] || exit 1

# Both started again on the seats they kept, the game on day 2: each opens where the game stands.
starts red -again --online "ws://$address --game 1 --player 0 --packs $root/packs"
starts blue -again --server "$address"
played "$root/clients/map/games/begin.online.again.windows.txt" -again
[ "$failed" = 0 ] && echo "== the two windows' game: both seats' records are the server's"
exit "$failed"
