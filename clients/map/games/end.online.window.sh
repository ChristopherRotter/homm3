#!/usr/bin/env bash
# E24 M8 T8b step b8 (design-m8 §8.50): a server's game to its end in two windows of the game's own
# program (`h3-client shell --online`), driven by the lines of `end.online.windows.txt` in turn, on
# the map of `end.online.toml` against a local `h3-server`: Red beats Blue's only hero on day 2,
# Blue has no town. Red sees the won scenario's screen and enters High Scores, Blue the lost one;
# both come back to the main menu.
#
#   clients/map/games/end.online.window.sh
#
# What it needs and its settings: `seats.sh`; PORT= the server's port (7986), KEEP=1 keeps the
# scratch directory with the stills under `shots/`. The expectations: every line played; each
# window's view checked whole (every frame read back exact, made afresh the same, the headless
# loop's the same); each view told Blue's defeat once, the end won by Red and lost by Blue, then
# left; each seat's record the server's; the tokens forgotten; Red's name in its scores.
. "$(dirname "$0")/seats.sh"
games=$root/clients/map/games
seats_begin end-window "${PORT:-7986}" --windows
seats_map "$games/end.online.toml"

seats_window red "$address --upload $work/map.h3m --rules custom --player 0 --name red --packs $root/packs"
seats_until_game 1
seats_window blue "$address --game 1 --player 1 --name blue --packs $root/packs"
seats_drive "$games/end.online.windows.txt"
seats_ended red blue

for seat in red blue; do
    report=$work/$seat.txt
    seats_checked "$seat" 1
    count "$report" " ms: told: Defeated \\{ player: 1, why: NoHeroNoTown \\}\$" 1
    count "$report" " ms: the view left: Over" 1
    count "$report" "the seat's record: the server's, messages 1 to [0-9]+\$" 1
    ! grep -q "token" "$work/$seat/seats.toml" 2> /dev/null || fail "$seat's token is kept"
done
count "$work/red.txt" " ms: the game is over, won: Conquest\$" 1
count "$work/blue.txt" " ms: the game is over, lost: Conquest\$" 1
expect "$work/red/scores.toml" "Red"
seats_done "the game ended in both windows, won by Red and lost by Blue"
