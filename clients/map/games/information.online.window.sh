#!/usr/bin/env bash
# E24 L8b (docs/epics/E24-design-last.md §9.84, §9.86, §9.87): the scenario information over a server and Replay
# Opponent Turn after the server's restart, in two windows of the game's own program (`h3-client shell --online`),
# on the map of `map/screens/options-play.toml` against a local `h3-server`, driven by the lines of
# `information.online.windows.txt` and, once the server was ended and started again, `information.online.again.windows.txt`.
#
#   clients/map/games/information.online.window.sh
#
# What it needs and its settings: `seats.sh`; PORT= the server's port (7994), KEEP=1 keeps the scratch directory
# with the stills under `shots/`. The expectations: every line played; each view checked whole; the windows hosted
# and closed as the lines open them, Blue's on Red's turn too; each seat's record the server's; the journal holds
# each hero's two steps, and nothing of what either player looked up.
. "$(dirname "$0")/seats.sh"
games=$root/clients/map/games
seats_begin information-window "${PORT:-7994}" --windows
seats_map "$root/clients/map/screens/options-play.toml"

declare -A player=([red]=0 [blue]=1)
again() { seats_window "$1" "$address --game 1 --player ${player[$1]} --name $1 --packs $root/packs"; }
seats_window red "$address --upload $work/map.h3m --rules custom --player 0 --name red --packs $root/packs"
seats_until_game 1
again blue
seats_drive "$games/information.online.windows.txt"
seats_waited red blue
if [ "$failed" = 0 ]; then
    # The server alone ended, its journal kept, and started again (its pid `seats_begin`'s first).
    kill "${pids[0]}"
    wait "${pids[0]}" 2> /dev/null || true
    "$server" "$work/server.toml" >> "$work/server.log" 2>&1 &
    pids[0]=$!
    for _ in $(seq 100); do
        (exec 3<> "/dev/tcp/127.0.0.1/$port") 2> /dev/null && break
        sleep 0.1
    done
    again red
    again blue
    seats_drive "$games/information.online.again.windows.txt"
fi
seats_ended red blue

for seat in red blue; do
    seats_checked "$seat" 2
    count "$work/$seat.txt" "the seat's record: the server's, messages 1 to [0-9]+\$" 2
done
count "$work/red.txt" " ms: the scenario information hosted, .* closed\$" 3
count "$work/blue.txt" " ms: the scenario information hosted, .* closed\$" 1
for seat in red blue; do
    count "$work/$seat.txt" " ms: the others' last turns hosted, ([3-9]|[1-9][0-9]+) frames shown, closed\$" 1
done
journal=$work/data/whole/1.journal
count "$journal" '"command":"1 move 3 ' 2
count "$journal" '"command":"0 move 0 ' 2
count "$journal" '"command":"[01] end-turn"' 3
! grep -qi scenario "$journal" || fail "the journal tells of the scenario information"
seats_done "the scenario information and Replay Opponent Turn after a restart, in two windows"
