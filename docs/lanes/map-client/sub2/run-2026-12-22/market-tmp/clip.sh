#!/usr/bin/env bash
cd /home/claude/homm3/clients
cargo clippy --locked --all-targets -p h3-ui -p h3-map-view -p h3-map-client -- -D warnings > /home/claude/briefs/market-clippy.log 2>&1; echo "clippy $?" >> /home/claude/briefs/market-clippy.log
(cd capture; python3 - <<'P'
import h3map
for i in "merchants-none guild-none market-trade guild-sale merchants conflux-merchants".split():
    h3map.drawn_town_sequences(h3map.CLIENTS / 'out/drawn/town-frames', i, True)
print(h3map.played_town_sequences(h3map.CLIENTS / 'out/played/town-frames', 'conflux-merchants'))
P
) > /home/claude/briefs/market-drawn2.log 2>&1
cargo test --locked --no-fail-fast -p h3-map-view town:: > /home/claude/briefs/market-test1.log 2>&1
cargo test --locked --no-fail-fast -p h3-map-view --tests >> /home/claude/briefs/market-test1.log 2>&1
echo done4 >> /home/claude/briefs/market-test1.log
