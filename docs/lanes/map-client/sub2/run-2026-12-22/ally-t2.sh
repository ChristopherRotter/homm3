#!/bin/bash
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
B=/home/claude/bin/bld
cd /home/claude/wt-ally
$B cargo test --locked -p h3-game --lib -- town::tests::screen; echo "== engine $?"
cd clients
$B cargo clippy --locked --all-targets -p h3-map-view -p h3-map-client -- -D warnings; echo "== clippy $?"
$B cargo test --locked -p h3-map-view --lib; echo "== view $?"
$B cargo test --locked -p h3-map-client --lib -- town_frames; echo "== frames $?"
$B cargo build --release --locked -p h3-map-client; echo "== release $?"
echo TDONE
