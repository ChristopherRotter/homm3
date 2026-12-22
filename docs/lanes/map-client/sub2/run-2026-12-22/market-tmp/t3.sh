#!/usr/bin/env bash
cd /home/claude/homm3/clients
cargo test --locked --no-fail-fast -p h3-map-client town > /home/claude/briefs/market-test2.log 2>&1
echo done3 >> /home/claude/briefs/market-test2.log
