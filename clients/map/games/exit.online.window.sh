#!/usr/bin/env bash
# E24 M8 T8b step b8 (design-m8 §8.50): the exit's run of M8: two humans in two windows of the
# game's own program (`h3-client shell --online`) play Judgement Day to day 8 against a local
# `h3-server`, Purple the server's computer's (no human may play it), a turn a minute long, by the lines of
# `exit.online.windows.txt`: Red walks, says a line, ends its turns by its keys and loses its
# connection on day 5 (re-taken at once), Blue's turns run out.
#
#   clients/map/games/exit.online.window.sh
#
# What it needs and its settings: `seats.sh`; MAP= the shipped map (`Judgement Day.h3m` of the
# installation), PORT= the server's port (7988), KEEP=1 keeps the scratch directory with the stills
# under `shots/`. About twelve minutes. The expectations: every line played; each view checked
# whole; each seat's record the server's from its first message; Red's drop and re-join; Blue's
# expiry's boxes; the server's journal holds seven End Turns of Red's own, seven of Blue's by the
# clock, and Red's walk.
. "$(dirname "$0")/seats.sh"
games=$root/clients/map/games
SECONDS_RUN=${SECONDS_RUN:-1500}
seconds=$SECONDS_RUN
map=${MAP:-$install/Maps/Judgement Day.h3m}
[ -f "$map" ] || { echo "no map: $map (or MAP=<file>)" >&2; exit 2; }
seats_begin exit-window "${PORT:-7988}" --windows "turn_minutes = 1"

seats_window red "$address --upload \"$map\" --rules custom --player 0 --name red --drop 5 --packs $root/packs"
seats_until_game 1
seats_window blue "$address --game 1 --player 1 --name blue --packs $root/packs"
seats_drive "$games/exit.online.windows.txt"
seats_ended red blue

for seat in red blue; do
    seats_checked "$seat" 1
    count "$work/$seat.txt" "the seat's record: the server's, messages 1 to [0-9]+\$" 1
done
count "$work/red.txt" " ms: day 5: dropped the connection\$" 1
expect "$work/red.txt" " ms: re-joined after message [0-9]+: "
count "$work/blue.txt" " ms: the turn's time ran out: the expiry's box\$" 7
journal=$work/data/whole/1.journal
count "$journal" '"command":"0 end-turn"' 7
expect "$journal" '"command":"0 move 0 '
count "$journal" '"command":"system for 1 end-turn"' 7
seats_done "Judgement Day to day 8 in two windows"
