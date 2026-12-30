#!/usr/bin/env bash
# E24 M8 (design-m8 §8.63): Load Game over the network as two players sit down to it, in two windows
# of the game's own program from the main menu (`h3-client shell --window`) against a local
# `h3-server`, by the lines of `load.online.windows.txt`. Ann hosts "Good to Go" and Bob joins. On
# day 1 Ann saves by the key S, and Bob by the system options in Ann's turn: play goes on, both chats
# say who saved. Day 2 comes; both windows leave the game, which stops. Then Load Game, Multiplayer, TCP/IP:
# Ann hosts her save, its list her own saves; Bob, with no file of it, joins from the list; Ann
# gives Bob her colour and takes his by the flags, and back; Load: both are on the map at once, on
# day 1 again, and play to day 2. Both leave; the same save is loaded once more, Bob coming by New
# Game's list, and day 2 comes again.
#
#   clients/map/games/load.online.window.sh
#
# What it needs and its settings: `seats.sh`; PORT= the server's port (7992), KEEP=1 keeps the
# scratch directory with the stills under `shots/`. The expectations: every line played; each view
# checked whole, its record the server's; the files each player's own folder holds; the server's
# journals: the first game's of one day's turns, each loaded one's from the save on.
. "$(dirname "$0")/seats.sh"
games=$root/clients/map/games
seats_begin load-window "${PORT:-7992}" --windows "[limits]" "whole_empty_ms = 1000"

# The installation with one map alone (links: nothing of the original is copied or written).
mkdir -p "$work/install/Maps"
for entry in "$install"/*; do
    name=$(basename "$entry")
    [ "${name,,}" = maps ] || ln -s "$(realpath "$entry")" "$work/install/$name"
done
ln -s "$(realpath "$install/Maps/Good to Go.h3m")" "$work/install/Maps/"
install=$work/install

for seat in red blue; do seats_shell "$seat" --server "$address"; done
seats_drive "${COMMANDS:-$games/load.online.windows.txt}"
seats_ended red blue

seats_checked red 3
seats_checked blue 4
count "$work/red.txt" "the seat's record: the server's, messages 1 to [0-9]+\$" 3
count "$work/blue.txt" "the seat's record: the server's, messages 1 to [0-9]+\$" 4
count "$work/red.txt" " ms: the save: " 1
count "$work/blue.txt" " ms: the save: " 1
for n in 1 2 3; do expect "$work/blue.txt" "network: game $n began, seated as player 1\$"; done
for file in red/games/{AUTOSAVE,Friday}.GM2 blue/games/{AUTOSAVE,NEWGAME2}.GM2; do
    [ -f "$work/$file" ] || fail "no file $file"
done
# Each loaded game goes on from the save's lines: neither had ended a turn before.
for n in 2 3; do
    journal=$(find "$work/data" -name "$n.journal")
    [ -n "$journal" ] || { fail "no journal of game $n"; continue; }
    count "$journal" '"Loaded"' 1
    [ "$(grep -m 1 -nE '"Loaded"' "$journal" | cut -d: -f1)" -lt \
        "$(grep -m 1 -nE 'end-turn' "$journal" | cut -d: -f1)" ] || fail "game $n: a turn before the save"
done
seats_done "a network game saved, stopped and loaded twice in two windows"
