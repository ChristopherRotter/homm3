# shellcheck shell=bash
# What the runners of whole network games in windows share (E24 M8 T8b step b8; design-m8 §8.50):
# a local `h3-server`, a map written from a situation, windows of the game's own program at seats
# of the server's games (`h3-client shell --window --online`), each on a display and in a folder of
# its own (its pins, its seats kept, its settings and scores), all driven by one file of lines in
# turn (`clients/capture/h3play.py do`: the mouse and the keys by xdotool). Sourced:
#
#   . "$(dirname "$0")/seats.sh"
#   seats_begin <name> <port> [--windows] [<a line of the server's rules>]…
#   seats_map <situation.toml>                  writes $work/map.h3m, gzipped as the server takes it
#   seats_window <seat> <connect's arguments>…  a window at a seat: $work/<seat>.txt its report
#   seats_shell <seat> <shell's arguments>…     the same window at the main menu
#   seats_until_game <n>                        waits until the server has game <n>
#   seats_drive <file>                          plays the file's lines, `<seat> <h3play's command>`,
#                                               or `<seat> report <regex>`: waits for the next line
#                                               of the seat's report that matches (the screens and
#                                               a view's end and check are told there); `<seat>
#                                               joins`: the runner's own function `joins <seat>`;
#                                               `<seat> journal <n> <regex>`: waits until game 1's
#                                               journal holds n lines that match
#   seats_waited <seat>…                        waits for the windows' ends
#   seats_ended <seat>…                         waits for the windows' ends, prints their reports
#   expect <file> <regex>, count <file> <regex> <n>, fail <why>; seats_done at the end
#
# Needs the installation's files (`original-data/install`, or INSTALL=<dir>); with --windows also
# xdotool, Xvfb and ImageMagick. Builds `h3-server`, `h3-map-view` and with --windows `h3-client`
# (PROFILE= release, the default, or debug: a view's check takes the server's answers as come at
# once, so a window too slow to draw between them fails it); BUILT=1 takes them as they stand,
# SERVER= another server's file, a release build's (one older than the client ends the game: "goodbye: Protocol").
# KEEP=1 keeps the scratch directory.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)
install=${INSTALL:-$root/original-data/install}
profile=${PROFILE:-release}
seconds=${SECONDS_RUN:-600}
failed=0
pids=()
declare -A seat_pid=() seat_display=() seat_read=()

fail() { echo "$1" >&2; failed=1; }
expect() { grep -qE -- "$2" "$1" || fail "missing in $(basename "$1"): $2"; }
count() {
    local found
    found=$(grep -cE -- "$2" "$1" || true)
    [ "$found" = "$3" ] || fail "$found, not $3, in $(basename "$1"): $2"
}

seats_cleanup() {
    for pid in "${pids[@]}"; do kill "$pid" 2> /dev/null || true; done
    wait 2> /dev/null || true
    if [ -n "${KEEP:-}" ]; then echo "kept: $work"; else rm -rf "${work:?}"; fi
}

seats_begin() {
    local name=$1 windows= release=() line
    port=$2
    shift 2
    if [ "${1:-}" = --windows ]; then windows=1; shift; fi
    [ -d "$install/Data" ] || { echo "no installation: $install (or INSTALL=<dir>)" >&2; exit 2; }
    [ "$profile" != release ] || release=(--release)
    if [ -z "${BUILT:-}" ]; then
        (cd "$root" && cargo build -q -p h3-server --bin h3-server)
        (cd "$root/clients" && cargo build -q "${release[@]}" -p h3-map-client --bin h3-map-view)
        [ -z "$windows" ] \
            || (cd "$root/clients" && cargo build -q "${release[@]}" -p h3-client --bin h3-client)
    fi
    server=${SERVER:-$root/target/debug/h3-server}
    view=$root/clients/target/$profile/h3-map-view
    client=$root/clients/target/$profile/h3-client
    work=$(mktemp -d "${TMPDIR:-/tmp}/$name.XXXXXX")
    trap seats_cleanup EXIT
    mkdir -p "$work/shots"
    {
        printf '[server]\nbind = "127.0.0.1:%s"\ndata = "%s"\nanonymous = true\n\n' \
            "$port" "$work/data"
        printf '[content]\npacks = "%s"\n\n' "$root/packs"
        printf '[[host_rules]]\nid = "custom"\npacks = ["base", "ab", "sod"]\n'
        printf 'profile = "base:faithful"\nseeds = [0, 0]\n'
        for line in "$@"; do printf '%s\n' "$line"; done
    } > "$work/server.toml"
    "$server" "$work/server.toml" > "$work/server.log" 2>&1 &
    pids+=($!)
    for _ in $(seq 100); do
        (exec 3<> "/dev/tcp/127.0.0.1/$port") 2> /dev/null && break
        sleep 0.1
    done
    address=ws://127.0.0.1:$port
}

seats_map() {
    (cd "$root/clients" && "$view" situation "$1" --out "$work/bare.h3m" --install "$install") \
        > "$work/situation.txt"
    gzip -c "$work/bare.h3m" > "$work/map.h3m"
}

seats_window() {
    local seat=$1
    shift
    seats_shell "$seat" --online "$*"
}

seats_shell() {
    local seat=$1 display
    shift
    if [ -z "${seat_display[$seat]:-}" ]; then
        display=:$((90 + ${#seat_display[@]}))
        seat_display[$seat]=$display
        Xvfb "$display" -screen 0 800x600x24 -nolisten tcp > /dev/null 2>&1 &
        pids+=($!)
        sleep 0.5
        mkdir -p "$work/$seat"
        printf '[battle]\nmusic_volume = 0\nsound_volume = 0\n' > "$work/$seat/settings.toml"
    fi
    (cd "$work/$seat" && DISPLAY=${seat_display[$seat]} H3_PLAYER_DIR="$work/$seat" \
        exec "$client" shell --window --no-intro \
        --scale 1 --install "$install" --check "$seconds" "$@") \
        < /dev/null >> "$work/$seat.txt" 2>&1 &
    seat_pid[$seat]=$!
    pids+=($!)
}

seats_until_game() {
    for _ in $(seq 600); do
        [ ! -s "$work/data/whole/$1.journal" ] || return 0
        sleep 0.1
    done
    fail "the server has no game $1"
}

# The next line of the seat's report that matches, past the one matched before; three minutes.
seats_report() {
    local seat=$1 at from
    from=${seat_read[$seat]:-0}
    for _ in $(seq 360); do
        at=$(tail -n "+$((from + 1))" "$work/$seat.txt" | grep -nE -m1 -- "$2" | cut -d: -f1 || true)
        if [ -n "$at" ]; then
            seat_read[$seat]=$((from + at))
            return 0
        fi
        sleep 0.5
    done
    return 1
}

# The journal of the server's game 1 holds at least `n` lines that match; four minutes.
seats_journal() {
    local found
    for _ in $(seq 480); do
        found=$(grep -cE -- "$2" "$work/data/whole/1.journal" || true)
        [ "$found" -lt "$1" ] || return 0
        sleep 0.5
    done
    return 1
}

seats_drive() {
    local line seat rest n regex number=0
    while IFS= read -r line <&3; do
        number=$((number + 1))
        line=${line%%#*}
        [ -n "${line// /}" ] || continue
        read -r seat rest <<< "$line"
        if [ "${rest%% *}" = report ]; then
            seats_report "$seat" "${rest#report }" \
                || { fail "$(basename "$1"), line $number: $seat's report has no: ${rest#report }"; return; }
            continue
        fi
        if [ "${rest%% *}" = journal ]; then
            read -r _ n regex <<< "$rest"
            seats_journal "$n" "$regex" \
                || { fail "$(basename "$1"), line $number: the journal has not $n: $regex"; return; }
            continue
        fi
        if [ "$rest" = joins ]; then
            seats_waited "$seat"
            joins "$seat"
            continue
        fi
        # shellcheck disable=SC2086 # a command and its words
        H3PLAY_DISPLAY=${seat_display[$seat]} H3PLAY_TITLE="h3-client shell" \
            python3 "$root/clients/capture/h3play.py" do $rest --out "$work/shots" \
            || { fail "$(basename "$1"), line $number: $seat $rest"; return; }
    done 3< "$1"
}

# The windows of these seats closed, waited for.
seats_waited() {
    local seat status
    for seat in "$@"; do
        status=0
        # A line that failed: the windows still open are not waited for.
        [ "$failed" = 0 ] || kill "${seat_pid[$seat]}" 2> /dev/null || true
        wait "${seat_pid[$seat]}" || status=$?
        [ "$status" = 0 ] || fail "$seat's window failed ($status)"
    done
}

# As [`seats_waited`], every seat's report printed.
seats_ended() {
    local seat
    seats_waited "$@"
    for seat in "${!seat_pid[@]}"; do
        echo "== $seat"
        cat "$work/$seat.txt"
    done
}

# Each window's report: `n` views of server's games shown, each checked whole.
seats_checked() {
    local seat=$1 n=$2
    count "$work/$seat.txt" "read back: ([0-9]+) of \\1 frames exact" "$n"
    count "$work/$seat.txt" "afresh: ([0-9]+) of \\1 frames made as the same frame" "$n"
    count "$work/$seat.txt" "headless: ([0-9]+) of \\1 changes shown as the headless loop's\$" "$n"
}

seats_done() {
    [ "$failed" != 0 ] || echo "== $1"
    exit "$failed"
}
