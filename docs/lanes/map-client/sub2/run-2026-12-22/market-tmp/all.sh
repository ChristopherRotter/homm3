#!/usr/bin/env bash
cd /home/claude/homm3/clients
cargo clippy --locked --all-targets -p h3-ui -p h3-map-view -p h3-map-client -- -D warnings > /home/claude/briefs/market-clippy.log 2>&1; echo "clippy $?" >> /home/claude/briefs/market-clippy.log
(cd capture; python3 - <<'P'
import h3map
print(h3map.drawn_town_sequences(h3map.CLIENTS / 'out/drawn/town-frames', None, False))
for i in "merchants-none guild-none market-trade guild-sale merchants".split():
    print(i, h3map.played_town_sequences(h3map.CLIENTS / 'out/played/town-frames', i))
P
) > /home/claude/briefs/market-drawn.log 2>&1
V=target/release/h3-map-view
$V situation map/town/situations/dungeon-market.toml --out /tmp/mk-dungeon.h3m && gzip -cf /tmp/mk-dungeon.h3m > /tmp/mk-dungeon.gz
$V situation map/town/situations/stronghold-market.toml --out /tmp/mk-stronghold.h3m && gzip -cf /tmp/mk-stronghold.h3m > /tmp/mk-stronghold.gz
python3 capture/h3play.py run map/games/town-market.window.txt --map /tmp/mk-dungeon.gz > /home/claude/briefs/market-play1.log 2>&1; echo "exit $?" >> /home/claude/briefs/market-play1.log
python3 capture/h3play.py run map/games/town-guild.window.txt --map /tmp/mk-stronghold.gz > /home/claude/briefs/market-play2.log 2>&1; echo "exit $?" >> /home/claude/briefs/market-play2.log
