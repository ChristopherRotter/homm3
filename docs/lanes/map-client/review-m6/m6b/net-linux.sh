#!/usr/bin/env bash
# What m6b-net.cmd does, for the Linux build of the same commit (check.sh; not in the zip):
# net-linux.sh <h3-server> <h3-map-view> <installation>, in the kit's folder.
set -u
S=$1 V=$2 I=$3
rm -rf out/net; mkdir -p out/net
"$S" server.toml > out/net/server.txt 2>&1 & s=$!
for _ in $(seq 100); do grep -q "listening on" out/net/server.txt && break; sleep 0.2; done
"$V" connect ws://127.0.0.1:7984 --upload maps/Red.h3m.gz --rules custom --player 0 --computer 2 --name Red --pins out/net/red.pins --seats out/net/red.seats --record out/net/red.jsonl --cues out/net/red-sounds.txt --packs packs --window --scale 1 --install "$I" > out/net/red.txt 2>&1 & r=$!
for _ in $(seq 100); do [ -e out/net/server/whole/1.journal ] && break; sleep 0.2; done
"$V" connect ws://127.0.0.1:7984 --game 1 --player 1 --name Blue --pins out/net/blue.pins --seats out/net/blue.seats --record out/net/blue.jsonl --cues out/net/blue-sounds.txt --packs packs --window --scale 1 --install "$I" > out/net/blue.txt 2>&1 & b=$!
wait $r; a=$?; wait $b; c=$?
kill $s
exit $((a + c))
