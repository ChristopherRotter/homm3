#!/usr/bin/env bash
cd /home/claude/homm3/clients
cargo test --locked --no-fail-fast -p h3-ui -p h3-map-view > /home/claude/briefs/market-test1.log 2>&1
cargo test --locked --no-fail-fast -p h3-map-client town > /home/claude/briefs/market-test2.log 2>&1
echo done2 >> /home/claude/briefs/market-test2.log
