#!/bin/bash
for i in shipyard-poor tavern-hire; do /home/claude/homm3/clients/target/release/h3-map-view town-frames $i --engine --out /tmp/pre-$i 2>&1 | tail -2 | cut -c1-300; done
cd /home/claude/wt-gate/clients
cargo fmt
echo "== clippy"; cargo clippy --locked --all-targets -p h3-ui -p h3-map-view -p h3-map-client --message-format short -- -D warnings 2>&1 | grep -E "error|warning|Finished" | head -60
echo "== tests"; cargo test --locked -p h3-ui -p h3-map-view -p h3-map-client 2>&1 | grep -E "^error|test result|FAILED|panicked|failed" | head -80
echo "== capture"; (cd capture && python3 -m unittest 2>&1 | tail -4)
cd ..; python3 scripts/exe.py check | tail -1; python3 scripts/exe.py sounds --check docs/exe/sounds.toml | tail -1
echo DONE7
