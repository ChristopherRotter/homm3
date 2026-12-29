#!/usr/bin/env bash
# E24 L12 (design-last §9.120): the pictures of the boxes over every window held by the right button
# at a seat of a server's game: Red's window of the game's own program (`h3-client shell --online`)
# plays the lines of `box-pictures.window.txt`, the hot seat's, on the same map against a local
# `h3-server`, Blue's waits.
#
#   clients/map/games/box-pictures.online.window.sh
#
# What it needs and its settings: `seats.sh`; PORT= the server's port (7995), KEEP=1 keeps the
# scratch directory with the stills under `shots/`. About two minutes. The expectations: every line
# played (each text awaited over its window); each view checked whole; each seat's record the
# server's; each window told in Red's report as in the hot seat's.
. "$(dirname "$0")/seats.sh"
games=$root/clients/map/games
seats_begin box-pictures "${PORT:-7995}" --windows
seats_map "$root/clients/map/situations/game-box-pictures.toml"

# The hot seat's lines from her screen on (its cover's come first, its quit last) as Red's.
{
    echo "red await 5 5 ad9252 300"
    echo "blue await 5 5 ad9252 300"
    printf 'red %s\n' "wait 2" "key Return" "wait 2"
    sed -n '/^# her screen/,/^quit/p' "$games/box-pictures.window.txt" | grep -v '^#\|^quit' \
        | sed 's/^/red /'
    for seat in red blue; do
        echo "$seat key Escape"
        echo "$seat report ^main-menu"
        echo "$seat await 548 190 ffffb5 60"
        echo "$seat click 643 520"
        echo "$seat wait 1"
        echo "$seat key Return"
    done
} > "$work/lines.txt"

seats_window red "$address --upload \"$work/map.h3m\" --rules custom --player 0 --name red --packs $root/packs"
seats_until_game 1
seats_window blue "$address --game 1 --player 1 --name blue --packs $root/packs"
seats_drive "$work/lines.txt"
seats_ended red blue

for seat in red blue; do
    seats_checked "$seat" 1
    count "$work/$seat.txt" "the seat's record: the server's, messages 1 to [0-9]+\$" 1
    count "$work/$seat.txt" "not shown" 0
done
red=$work/red.txt
count "$red" "a box's picture's text held\$" 2
expect "$red" "the hero screen of hero 0 opened\$"
expect "$red" "the meeting of hero 0 with hero 1 opened\$"
expect "$red" "the spell book opened a box Popup\$"
expect "$red" "the Kingdom Overview opened a box\$"
expect "$red" "the visit's boxes: \\[Vortex, Scholars\\(1000\\)\\]\$"
expect "$red" "hero 0's level-up to level 2 taken: First\$"
expect "$red" "the town screen closed\$"
seats_done "the boxes' pictures at a server's seat"
