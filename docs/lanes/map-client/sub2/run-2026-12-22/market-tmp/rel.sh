#!/usr/bin/env bash
cd /home/claude/homm3/clients
cargo build --release --locked -p h3-map-client > /home/claude/briefs/market-build.log 2>&1
echo "built $?" >> /home/claude/briefs/market-build.log
cd capture
python3 - > /home/claude/briefs/market-ours.log 2>&1 <<'P'
import h3map
for i in "merchants-none guild-none market-trade guild-sale merchants conflux-merchants".split():
    if (h3map.TOWN_TIMELINES / f"{i}.txt").exists():
        h3map.drawn_town_sequences(h3map.CLIENTS / 'out/drawn/town-frames', i, False)
P
echo done-ours >> /home/claude/briefs/market-ours.log
