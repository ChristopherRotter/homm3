#!/bin/bash
cd /home/claude/wt-gate/clients
cargo fmt
cargo test --locked -p h3-map-view --lib hosted 2>&1 | grep -E "^error|test result|FAILED|panicked" 
cargo build --locked --release -p h3-map-client 2>&1 | grep -E "^error|^warning|Finished|-->" | head -40
python3 capture/h3play.py run map/games/town-gate.window.txt --map /tmp/gates.gz --out out/play-gate --seconds 600 > out/play-gate.log 2>&1
echo DONE6
