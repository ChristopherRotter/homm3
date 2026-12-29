#!/usr/bin/env bash
# E24 L3 (design-last §9.32): the right mouse button on the adventure screen in two windows of the
# game's own program (`h3-client shell --online`) at the seats of one game of a local `h3-server`,
# on `game-right-press.toml`'s map, by the lines of `right-press.online.windows.txt`: Red's presses
# on its turn, Blue's while it waits, a level-up's offer.
#
#   clients/map/games/right-press.online.window.sh
#
# What it needs and its settings: `seats.sh`; PORT= the server's port (7991), KEEP=1 keeps the
# scratch directory with the stills under `shots/`. About two minutes. The expectations: every line
# played; each view checked whole; each seat's record the server's; the popups each report tells,
# none of them refused.
. "$(dirname "$0")/seats.sh"
games=$root/clients/map/games
seats_begin right-press "${PORT:-7991}" --windows
seats_map "$root/clients/map/situations/game-right-press.toml"

seats_window red "$address --upload \"$work/map.h3m\" --rules custom --player 0 --name red --packs $root/packs"
seats_until_game 1
seats_window blue "$address --game 1 --player 1 --name blue --packs $root/packs"
seats_drive "$games/right-press.online.windows.txt"
seats_ended red blue

for seat in red blue; do
    seats_checked "$seat" 1
    count "$work/$seat.txt" "the seat's record: the server's, messages 1 to [0-9]+\$" 1
    count "$work/$seat.txt" "not shown" 0
done
red=$work/red.txt
expect "$red" "the popup of Tile\\(Tile\\(Tile \\{ class: 53, .* at the cell \\[6, 6\\] shown"
expect "$red" "the popup of Tile\\(Tile\\(Tile \\{ class: 84, .* at the cell \\[10, 12\\] shown"
expect "$red" "the popup of Tile\\(Unexplored\\) at the cell \\[17, 16\\] shown"
count "$red" "the popup of Town\\(Map\\([0-9]+\\)\\) at the cell .* shown" 1
count "$red" "the popup of Garrison\\([0-9]+\\) at the cell .* shown" 2
expect "$red" "the popup of Town\\(Listed\\(0\\)\\) at the row's line [0-9]+ shown"
expect "$red" "the popup of Skill\\(Offer .* shown"
blue=$work/blue.txt
expect "$blue" "the popup of Tile\\(Tile\\(Tile \\{ class: 0, .* at the cell \\[10, 9\\] shown"
expect "$blue" "the popup of Town\\(Listed\\(0\\)\\) at the row's line [0-9]+ shown"
expect "$blue" "the popup of Help\\(StatusWindow\\) shown"
count "$blue" "the popup of " 5
seats_done "the right button at two seats"
