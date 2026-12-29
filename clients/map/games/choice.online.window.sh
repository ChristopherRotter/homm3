#!/usr/bin/env bash
# E24 M7's review, item 3 (design-m7 §7.106; the user, 2026-12-23: a player's choice is always his):
# a level-up left to its time over a server costs its player that one choice and nothing after it. Red's
# seat in a window by the keys of `choice.online.window.txt` (`h3play.py run --connect`), Blue's
# headless, on the map of `choice-event.toml`, a level-up's time 20 s: Red opens the Pandora's Box, its
# guards beaten under Auto Combat, the level-up run out by the server; then the Box's Gold Dragon,
# which has no room, joins and is swapped into the army by Red's hand.
#
#   clients/map/games/choice.online.window.sh
#
# What it needs and its settings: `seats.sh` (xdotool, Xvfb and ImageMagick as `h3play.py`); PORT= the
# server's port (7993), KEEP=1 keeps the scratch directory (Red's report and stills under `red/`). The
# expectations: the command file's, Red's view checked whole, its record the server's; the journal: the
# level-up answered by the system, the army dialog's swap and its close by Red.
. "$(dirname "$0")/seats.sh"
games=$root/clients/map/games
seats_begin choice-window "${PORT:-7993}" "level_up_ms = 20000"
seats_map "$games/choice-event.toml"
common=(--pins "$work/pins.txt" --packs "$root/packs")
printf -v quoted '%q ' "$address" --upload "$work/map.h3m" --rules custom --player 0 --name red \
    --record "$work/red.jsonl" "${common[@]}"
python3 "$root/clients/capture/h3play.py" run "$games/choice.online.window.txt" --install "$install" \
    --out "$work/red" --seconds "$seconds" --connect "$quoted" &
red_pid=$!
seats_until_game 1
"$view" connect "$address" --game 1 --player 1 --name blue --days 1 "${common[@]}" \
    > "$work/blue.txt" 2>&1 || fail "Blue's seat failed"
wait "$red_pid" || fail "Red's window failed"
report=$work/red/play.txt
count "$report" "read back: ([0-9]+) of \\1 frames exact" 1
count "$report" "headless: ([0-9]+) of \\1 changes shown as the headless loop's\$" 1
count "$report" "the seat's record: the server's, messages 1 to [0-9]+\$" 1
journal=$work/data/whole/1.journal
count "$journal" '"command":"0 answer level-up' 0
count "$journal" '"command":"system for 0 answer default"' 1
count "$journal" '"command":"0 army move ' 1
seats_done "a level-up run out, the battle's reward after it the player's"
