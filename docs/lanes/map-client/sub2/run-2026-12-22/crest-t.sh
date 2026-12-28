#!/bin/bash
# crest: tests and clippy of the two crates
cd /home/claude/wt-crest/clients
cargo fmt --check -p h3-map-view -p h3-map-client || cargo fmt -p h3-map-view -p h3-map-client
/home/claude/bin/bld cargo test --locked -p h3-map-view --test engine; echo "== engine $?"
/home/claude/bin/bld cargo clippy --locked --all-targets -p h3-map-view -p h3-map-client -- -D warnings; echo "== clippy $?"
/home/claude/bin/bld cargo test --locked -p h3-map-client; echo "== client $?"
