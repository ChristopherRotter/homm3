#!/usr/bin/env bash
# E24 M8 T8b step b8 (design-m8 §8.50): a server's game to its end, headless: Red and Blue (`h3-map-view
# connect --script end.online.txt`) on the map of `end.online.toml` against a local `h3-server`,
# Red creating the game by uploading the map. Red beats Blue's only hero on day 2; Blue has no
# town: the game is over.
#
#   clients/map/games/end.online.sh
#
# What it needs and its settings: `seats.sh`; PORT= the server's port (7985). The expectations:
# Red's report tells the game won with a score, Blue's lost; each seat's record is the server's
# from its first message, the end in it; each seat's token is forgotten; the server's archive holds
# the game's replay, and `h3 adventure verify` plays it to the same end.
. "$(dirname "$0")/seats.sh"
games=$root/clients/map/games
seats_begin end-online "${PORT:-7985}"
seats_map "$games/end.online.toml"
(cd "$root" && cargo build -q -p h3-cli --bin h3)

script=(--script "$games/end.online.txt" --days 9 --packs "$root/packs")
mkdir -p "$work/red" "$work/blue"
"$view" connect "$address" --upload "$work/map.h3m" --rules custom --player 0 --name red \
    --pins "$work/red/pins.txt" --record "$work/red.jsonl" "${script[@]}" > "$work/red.txt" 2>&1 &
seat_pid[red]=$!
pids+=($!)
seats_until_game 1
"$view" connect "$address" --game 1 --player 1 --name blue --pins "$work/blue/pins.txt" \
    --record "$work/blue.jsonl" "${script[@]}" > "$work/blue.txt" 2>&1 &
seat_pid[blue]=$!
pids+=($!)
seats_ended red blue

expect "$work/red.txt" "^the game ended: won, Conquest, score [0-9]+ \\(base [0-9]+\\)\$"
expect "$work/blue.txt" "^the game ended: lost, Conquest"
for seat in red blue; do
    expect "$work/$seat.txt" "^the seat's record: the server's, messages 1 to [0-9]+\$"
    expect "$work/$seat.jsonl" "GameOver"
    ! grep -q "token" "$work/$seat/seats.toml" 2> /dev/null || fail "$seat's token is kept"
done
# The archive's replay names its map by its hash; the map itself lies beside it.
replay=$(find "$work/data/replays" -name '*.toml' | head -1)
if [ -n "$replay" ]; then
    mkdir -p "$work/verify"
    cp "${replay%.toml}.h3m" "$work/verify/$(sed -n 's/^path = "\(.*\)"$/\1/p' "$replay")"
    (cd "$root" && target/debug/h3 adventure verify --root "$work/verify" "$replay") \
        || fail "the replay does not verify"
else
    fail "the archive holds no replay"
fi
seats_done "the game ended on both machines, its replay verified"
