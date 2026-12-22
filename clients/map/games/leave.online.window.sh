#!/usr/bin/env bash
# E24 M8 T8b step b8 (design-m8 §8.50): the ways out of a server's game that goes on, in three
# windows of the game's own program (`h3-client shell --online`), driven by the lines of
# `leave.online.windows.txt` and `leave.online.again.windows.txt`, on the map of `leave.online.toml` against a
# local `h3-server`: a seat given up (Main Menu), the game stopped for another day (Save: Blue asks,
# Red, its host, stops it), both seats taken again by the tokens kept beside each window's pins, a
# seat away and back, the host's leaving and its role passed on.
#
#   clients/map/games/leave.online.window.sh
#
# What it needs and its settings: `seats.sh`; PORT= the server's port (7987), KEEP=1 keeps the
# scratch directory with the stills under `shots/`. The expectations: every line played; each view
# checked whole; the reports tell the question's answers, why each seat is gone, who is away, back
# and hosts the game; the server's journal holds both resignations and the pause, and turns of
# Purple's played by its computer; the seats given up are kept no more, Blue's is.
. "$(dirname "$0")/seats.sh"
games=$root/clients/map/games
seats_begin leave-window "${PORT:-7987}" --windows
seats_map "$games/leave.online.toml"

declare -A player=([red]=0 [blue]=1 [purple]=2)
joins() { seats_window "$1" "$address --game 1 --player ${player[$1]} --name $1 --packs $root/packs"; }
seats_window red "$address --upload $work/map.h3m --rules custom --player 0 --name red --packs $root/packs"
seats_until_game 1
joins blue
joins purple
seats_drive "$games/leave.online.windows.txt"
seats_waited red blue purple
if [ "$failed" = 0 ]; then
    joins red
    joins blue
    seats_drive "$games/leave.online.again.windows.txt"
fi
seats_ended red blue

seats_checked purple 1
expect "$work/red.txt" " ms: Save in a server's game: the game paused\$"
expect "$work/blue.txt" " ms: Save in a server's game: asked its host\$"
for seat in red blue; do expect "$work/$seat.txt" "the seat is gone: Paused "; done
# (Told at Red's second join too, where Blue's came after it.)
expect "$work/red.txt" "player 1's seat is away: [0-9]+ ms of its grace left\$"
expect "$work/red.txt" "player 1's seat is back\$"
count "$work/blue.txt" "player 1 hosts the game\$" 1
expect "$work/blue/seats.toml" "^game = 1\$"
for seat in red purple; do
    ! grep -q "token" "$work/$seat/seats.toml" 2> /dev/null || fail "$seat's token is kept"
done
journal=$work/data/whole/1.journal
cut -c1-160 "$journal" | tail -n +2 | head -60
seats_done "a seat given up, a game stopped and gone on with, a seat away and back, a new host"
