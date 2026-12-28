#!/usr/bin/env bash
# E24 M7's review, item 3 (design-m7 §7.106; the user, 2026-12-23: a player's choice is always his):
# a level-up left to its time over a server costs its player that one choice and nothing after it. Red
# in a window of the game's own program, Blue's seat headless, on the map of `choice-event.toml`, a
# level-up's time 20 s, by the lines of `choice.online.windows.txt`: Red opens the Pandora's Box, its
# guards beaten under Auto Combat, the level-up run out by the server; then the Box's Gold Dragon,
# which has no room, joins and is swapped into the army by Red's hand.
#
#   clients/map/games/choice.online.window.sh
#
# What it needs and its settings: `seats.sh`; PORT= the server's port (7993), KEEP=1 keeps the
# scratch directory with the stills under `shots/`. The expectations: every line played; Red's view
# checked whole, its record the server's; the level-up run out, the battle's rest laid out after it;
# the journal: the level-up answered by the system, the army dialog's swap and its close by Red.
. "$(dirname "$0")/seats.sh"
games=$root/clients/map/games
seats_begin choice-window "${PORT:-7993}" --windows "level_up_ms = 20000"
seats_map "$games/choice-event.toml"
common=(--pins "$work/pins.txt" --packs "$root/packs")
seats_window red "$address" --upload "$work/map.h3m" --rules custom --player 0 --name red \
    --record "$work/red.jsonl" "${common[@]}"
seats_until_game 1
"$view" connect "$address" --game 1 --player 1 --name blue --days 1 "${common[@]}" \
    > "$work/blue.txt" 2>&1 &
pids+=($!)
seats_drive "${COMMANDS:-$games/choice.online.windows.txt}"
seats_ended red
journal=$work/data/whole/1.journal
seats_checked red 1
count "$work/red.txt" "the seat's record: the server's, messages 1 to [0-9]+\$" 1
count "$work/red.txt" " ms: the level-up to level 2 run out: the server's choice, offer [01], 0 more\$" 1
count "$work/red.txt" " ms: the battle's rest laid out after its level-ups\$" 1
count "$journal" '"command":"0 answer level-up ' 0
count "$journal" '"command":"system for 0 answer default"' 1
seats_done "a level-up run out, the battle's reward after it the player's"
