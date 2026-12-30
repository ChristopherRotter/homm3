#!/usr/bin/env bash
# E24 L11 (design-last §9.115, MCL-Q127 (b)): a game the server does not open for its host, in the game's
# own window (`h3-client shell --window`) against a local `h3-server`: the Multiplayer dialog says that
# and why in two boxes and stays, its network open again (the original ends it with no word). Two servers, by the same
# lines (`refused.online.window.txt`, `h3play.py`'s commands): `full` takes one game in all, which another
# window holds in setup; `none` takes no game of a player's own (no rules for hosts' maps).
#
#   clients/map/games/refused.online.window.sh [--keep]
#
# Needs what `begin.online.window.sh` needs; PORT= the first server's port (7994, the next too).
#
# The expectations: every line played (the first box's paper awaited by a pixel, the boxes gone after their OKs); each
# window's report names the refusal. The windows are closed by the script. With --keep the stills under
# `shots/` and the reports stay.
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
install=${INSTALL:-$root/original-data/install}
port=${PORT:-7994}
profile=${PROFILE:-debug}
display=${RED_DISPLAY:-:78}
other=${BLUE_DISPLAY:-:79}
keep=
[ "${1:-}" != --keep ] || keep=1
[ -d "$install/Data" ] || { echo "no installation: $install (or INSTALL=<dir>)" >&2; exit 2; }
(cd "$root" && cargo build -q -p h3-server --bin h3-server)
if [ "$profile" = release ]; then release=(--release); else release=(); fi
(cd "$root/clients" && cargo build -q "${release[@]}" -p h3-client --bin h3-client)
client=$root/clients/target/$profile/h3-client
work=$(mktemp -d "${TMPDIR:-/tmp}/refused-window.XXXXXX")
mkdir -p "$work/shots"
pids=()
cleanup() {
    for pid in "${pids[@]}"; do kill "$pid" 2> /dev/null || true; done
    wait 2> /dev/null || true
    if [ -n "$keep" ]; then echo "kept: $work"; else rm -rf "${work:?}"; fi
}
trap cleanup EXIT
for d in "$display" "$other"; do
    Xvfb "$d" -screen 0 800x600x24 -nolisten tcp > /dev/null 2>&1 &
    pids+=($!)
done
sleep 1

# The server of <name> on <port>, its configuration on stdin.
serve() {
    cat > "$work/$1.toml"
    "$root/target/debug/h3-server" "$work/$1.toml" > "$work/$1.log" 2>&1 &
    pids+=($!)
    for _ in $(seq 100); do
        (exec 3<> "/dev/tcp/127.0.0.1/$2") 2> /dev/null && break
        sleep 0.1
    done
}
# A window of its own <name> on <display> for the server on <port>, driven by the lines of the command
# file up to its part `== refused` (`all`: to its end), then left.
window() {
    local name=$1 on=$2 at=$3 upto=$4 line
    mkdir -p "$work/$name"
    printf '[battle]\nmusic_volume = 0\nsound_volume = 0\n' > "$work/$name/settings.toml"
    (cd "$work/$name" && DISPLAY=$on H3_PLAYER_DIR="$work/$name" exec "$client" shell --window \
        --no-intro --scale 1 --install "$install" --server "127.0.0.1:$at") \
        < /dev/null > "$work/$name.txt" 2>&1 &
    pids+=($!)
    while IFS= read -r line <&3; do
        line=${line%%#*}
        line=${line//\{name\}/$name}
        [ -n "${line// /}" ] || continue
        if [ "$line" = "== refused" ]; then
            [ "$upto" = all ] || break
            continue
        fi
        # shellcheck disable=SC2086 # a command and its words
        H3PLAY_DISPLAY=$on H3PLAY_TITLE="h3-client shell" \
            python3 "$root/clients/capture/h3play.py" do $line --out "$work/shots" \
            || { echo "$name: $line" >&2; cat "$work/$name.txt" >&2; exit 1; }
    done 3< "$root/clients/map/games/refused.online.window.txt"
}
expect() {
    grep -E -- "$2" "$work/$1.txt" \
        || { echo "$1: missing: $2" >&2; cat "$work/$1.txt" >&2; exit 1; }
}
server() {
    cat <<EOF
[server]
bind = "127.0.0.1:$1"
addresses = ["ws://127.0.0.1:$1"]
data = "$work/data-$1"
anonymous = true

[content]
packs = "$root/packs"
EOF
}
rules='
[[host_rules]]
id = "custom"
packs = ["base", "ab", "sod"]
profile = "base:faithful"'
serve full "$port" < <(server "$port"; echo "$rules"; printf '\n[limits]\ngames = 1\n')
window first "$other" "$port" host
window full "$display" "$port" all
expect full "refused: TooManyGames"
kill "${pids[-1]}" "${pids[-2]}" 2> /dev/null || true
sleep 1
# (A server must offer something: a battle of the invented packs.)
offer="
[[offer]]
id = \"duel\"
scenario = \"$root/packs/synthetic/scenarios/duel.toml\""
serve none $((port + 1)) < <(server $((port + 1)); echo "$offer")
window none "$display" $((port + 1)) all
expect none "takes no host's map"
echo "== both refusals said in the window, the dialog as it was"
