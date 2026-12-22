#!/usr/bin/env bash
cd /home/claude/homm3/clients
cargo build --release --locked -p h3-map-client > /home/claude/briefs/market-build.log 2>&1
echo "built $?" >> /home/claude/briefs/market-build.log
for i in merchants-none guild-none market-trade guild-sale merchants conflux-merchants; do target/release/h3-map-view town-frames $i --out /tmp/mk-$i; done > /home/claude/briefs/market-ours.log 2>&1
echo done-ours >> /home/claude/briefs/market-ours.log
