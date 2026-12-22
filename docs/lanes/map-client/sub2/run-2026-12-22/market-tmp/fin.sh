#!/usr/bin/env bash
cd /home/claude/homm3/clients
cargo clippy --locked --all-targets -p h3-ui -p h3-map-view -p h3-map-client -- -D warnings > /home/claude/briefs/market-clippy.log 2>&1; echo "clippy $?" >> /home/claude/briefs/market-clippy.log
cargo test --locked --no-fail-fast -p h3-map-view --test market > /home/claude/briefs/market-test1.log 2>&1
echo done5 >> /home/claude/briefs/market-test1.log
