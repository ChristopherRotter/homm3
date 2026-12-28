#!/usr/bin/env bash
# E24 M8 T7b3 (design-m8 §8.45): two map clients set a game up on a local `h3-server` and play it,
# headless, as the original's network scenario screen would (`h3-map-view connect --host` and
# `--join`). Red opens a game in setup with Judgement Day, its colour, the difficulty and its bonus
# by flags; Blue finds it by its name, joins, gets the colour free, sets its town (where the map
# lets it) and its bonus; a line passes each way; Red begins once two slots hold a colour, uploading
# the map; both play to day DAYS (2) with the plain player. The server runs under its own limits:
# the clients keep its pace.
#
#   clients/map/games/setup.online.sh [--keep]
#
# Needs the shipped map (`original-data/install/Maps/Judgement Day.h3m`, or MAP=<file>); PORT (7983)
# is the server's. Builds `h3-server` and `h3` (the root's workspace) and `h3-map-view` (the
# clients'). It prints both reports and ends 0 when both clients ended well, every expected line
# came in its report, the journal holds the setup's choices, and each seat's record is the server's
# (`FetchRecord`, checked by each client at its end) and `h3-server record`'s of the game's journal,
# byte for byte. --keep keeps the scratch directory (the server's log and journal, the reports,
# the records).
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
map=${MAP:-$root/original-data/install/Maps/Judgement Day.h3m}
port=${PORT:-7983}
days=${DAYS:-2}
town=${TOWN:-dungeon} # the one town Judgement Day gives its colours
keep=${1:-}

[ -f "$map" ] || { echo "no map: $map (stage the shipped maps, or MAP=<file>)" >&2; exit 2; }
(cd "$root" && cargo build -q -p h3-server --bin h3-server -p h3-cli --bin h3)
(cd "$root/clients" && cargo build -q -p h3-map-client --bin h3-map-view)
server=$root/target/debug/h3-server
view=$root/clients/target/debug/h3-map-view

work=$(mktemp -d "${TMPDIR:-/tmp}/setup-online.XXXXXX")
cat > "$work/server.toml" <<EOF
[server]
bind = "127.0.0.1:$port"
data = "$work/data"
anonymous = true

[content]
packs = "$root/packs"

[[host_rules]]
id = "custom"
packs = ["base", "ab", "sod"]
profile = "base:faithful"
EOF

"$server" "$work/server.toml" > "$work/server.log" 2>&1 &
server_pid=$!
cleanup() {
    kill "$server_pid" 2> /dev/null || true
    wait "$server_pid" 2> /dev/null || true
    if [ "$keep" = --keep ]; then echo "kept: $work"; else rm -rf "${work:?}"; fi
}
trap cleanup EXIT
for _ in $(seq 100); do
    (exec 3<> "/dev/tcp/127.0.0.1/$port") 2> /dev/null && break
    sleep 0.1
done

address=ws://127.0.0.1:$port
common=(--days "$days" --packs "$root/packs")
"$view" connect "$address" --host "Judgement night" --map "$map" --rules custom --name Ann \
    --colour red --difficulty hard --duration unlimited --begin-when 2 --bonus gold \
    --say "Ready when you are" --pins "$work/red.pins" --record "$work/red.jsonl" \
    "${common[@]}" > "$work/red.txt" 2>&1 &
red_pid=$!
"$view" connect "$address" --join "Judgement night" --name Bob --town "$town" --bonus artifact \
    --say "Hello Ann" --pins "$work/blue.pins" --record "$work/blue.jsonl" \
    "${common[@]}" > "$work/blue.txt" 2>&1 &
blue_pid=$!
# The first to fail stops the other, which would wait for it.
red=0 blue=0
while kill -0 "$red_pid" 2> /dev/null && kill -0 "$blue_pid" 2> /dev/null; do sleep 0.5; done
if ! kill -0 "$red_pid" 2> /dev/null; then
    wait "$red_pid" || red=$?
    [ "$red" = 0 ] || kill "$blue_pid" 2> /dev/null || true
    wait "$blue_pid" || blue=$?
else
    wait "$blue_pid" || blue=$?
    [ "$blue" = 0 ] || kill "$red_pid" 2> /dev/null || true
    wait "$red_pid" || red=$?
fi
for side in red blue; do
    echo "== $side"
    cat "$work/$side.txt"
done
[ "$red" = 0 ] && [ "$blue" = 0 ] || { echo "a client failed (red $red, blue $blue)" >&2; exit 1; }

failed=0
fail() { echo "$1" >&2; failed=1; }
# Each `<side> <line>` a line that side's report must hold.
while read -r side line; do
    grep -qxF -- "$line" "$work/$side.txt" || fail "$side: missing: $line"
done <<EOF
red opened the setup 1
red slot 1 came: Bob
red slot 1 (Bob) plays blue
red the options: hard, turns unlimited
red red: town random, hero random, bonus gold, handicap 0
red blue: town $town, hero random, bonus artifact, handicap 0
red heard from slot 1 (Bob): Hello Ann
red the game begins
red joined game 1 as player 0
red content: Same
red day $days: ended its turn
blue found the setup 1: Judgement night
blue joined the setup 1 in slot 1
blue slot 0 (Ann) plays red
blue slot 1 (Bob) plays blue
blue blue: town $town, hero random, bonus artifact, handicap 0
blue heard from slot 0 (Ann): Ready when you are
blue the game begins
blue joined game 1 as player 1
blue content: Same
blue day $days: ended its turn
EOF
for side in red blue; do
    grep -q "^the seat's record: the server's, messages 1 to " "$work/$side.txt" \
        || fail "$side: its record is not the server's whole"
    ! grep -q '^refused' "$work/$side.txt" || fail "$side: a request was refused"
done

# The game's journal: the setup's choices in its first line, then every command, which make the
# game's replay (`h3 adventure run --script` completes it) and that each seat's record.
played=$(python3 -I - "$work/data/whole/1.journal" "$work/commands.toml" <<'EOF'
import json, sys, tomllib

lines = [json.loads(line) for line in open(sys.argv[1], encoding="utf-8")]
text = lines[0]["replay"]
replay = tomllib.loads(text)
held = {p["colour"]: (p["human"], p["bonus"]) for p in replay["players"]}
want = {0: (True, "gold"), 1: (True, "artifact")}
if any(held.get(c) != w for c, w in want.items()) or any(
    human for c, (human, _) in held.items() if c not in want
):
    sys.exit(f"the journal's players are not the setup's: {held}")
if replay["replay"]["difficulty"] != 2:
    sys.exit(f"the journal's difficulty: {replay['replay']['difficulty']}")
played = [
    kind["command"]
    for line in lines[1:]
    for name, kind in line.items()
    if name in ("Command", "Numbered")
]
head = "commands = []\n"
if not text.startswith(head):
    sys.exit("the journal's replay does not start with its commands")
with open(sys.argv[2], "w", encoding="utf-8") as out:
    out.write("commands = " + json.dumps(played) + "\n" + text[len(head):])
print(replay["replay"]["seed"], replay["replay"]["checkpoint_every"])
EOF
) || fail "the journal does not hold the setup's game"
if [ -n "$played" ]; then
    maps=$(dirname "$map")
    "$root/target/debug/h3" adventure run --map "$(basename "$map")" --root "$maps" \
        --packs-dir "$root/packs" --seed "${played% *}" --difficulty 2 \
        --checkpoint-every "${played#* }" --script "$work/commands.toml" \
        --record "$work/game.toml" > "$work/replay.txt"
    "$server" record --packs-dir "$root/packs" --root "$maps" --out "$work" --game 1 \
        "$work/game.toml"
    cmp "$work/red.jsonl" "$work/game.player-0.jsonl" || fail "red: not h3-server record's"
    cmp "$work/blue.jsonl" "$work/game.player-1.jsonl" || fail "blue: not h3-server record's"
fi
[ "$failed" = 0 ] && echo "== the setup's game: both seats' records are the server's"
exit "$failed"
