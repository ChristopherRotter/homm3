#!/bin/bash
cd /home/claude/wt-gate/clients
cargo fmt
echo "== view"; cargo test --locked -p h3-map-view --lib town:: 2>&1 | grep -vE "\.\.\. ok$" | tail -30
echo "== clippy"; cargo clippy --locked --all-targets -p h3-ui -p h3-map-view -p h3-map-client --message-format short -- -D warnings 2>&1 | grep -E "error|warning|Finished" | head -60
echo "== map-client town tests"; cargo test --locked -p h3-map-client --lib town 2>&1 | grep -vE "\.\.\. ok$" | tail -60
echo DONE2
