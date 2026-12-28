#!/bin/bash
cd /home/claude/wt-crest/clients
/home/claude/bin/bld cargo clippy --locked --all-targets -p h3-map-view -p h3-map-client -- -D warnings; echo "== clippy $?"
/home/claude/bin/bld cargo build --locked --release -p h3-map-client; echo "== release $?"
/home/claude/bin/bld cargo test --locked -p h3-map-client; echo "== client $?"
