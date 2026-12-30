#!/usr/bin/env bash
# E24 M8's third look (design-m8 §8.70): two windows of the game's own program from the main menu
# (`h3-client shell --window`) against a local `h3-server`, by the lines of
# `look3.online.windows.txt`. Ann hosts "Good to Go" and Bob joins; Ann's mouse goes over tiles near
# and far, her hero walks and it goes over them again; she saves by the key S, and both chats say so.
# Both leave the game, which lives on for two minutes. Ann opens her lobby by Load Game: Bob's list
# there shows it alone, whatever save she looks at. She gives it up: Bob's list has the old game again,
# marked as running. She opens another, Bob joins it from a list of one, and both play on from the save.
#
#   clients/map/games/look3.online.window.sh
#
# What it needs and its settings: `seats.sh`; PORT= the server's port (7994), KEEP=1 keeps the scratch
# directory with the stills under `shots/`.
. "$(dirname "$0")/seats.sh"
games=$root/clients/map/games
seats_begin look3-window "${PORT:-7994}" --windows

# The installation with one map alone (links: nothing of the original is copied or written).
mkdir -p "$work/install/Maps"
for entry in "$install"/*; do
    name=$(basename "$entry")
    [ "${name,,}" = maps ] || ln -s "$(realpath "$entry")" "$work/install/$name"
done
ln -s "$(realpath "$install/Maps/Good to Go.h3m")" "$work/install/Maps/"
install=$work/install

for seat in red blue; do seats_shell "$seat" --server "$address"; done
seats_drive "${COMMANDS:-$games/look3.online.windows.txt}"
seats_ended red blue

seats_checked red 2
seats_checked blue 2
for seat in red blue; do
    count "$work/$seat.txt" "player 0 saved the game" 1
    count "$work/$seat.txt" "the seat's record: the server's, messages 1 to [0-9]+\$" 2
done
seats_done "a save announced, one entry for one game"
