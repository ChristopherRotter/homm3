#!/bin/bash
cd /home/claude/wt-gate/clients
cargo fmt
cargo build --locked --release -p h3-map-client 2>&1 | grep -E "^error|^warning|Finished|-->" | head -40
bash /home/claude/briefs/gate-drawn.sh
