#!/bin/bash
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
B=/home/claude/bin/bld
cd /home/claude/wt-ally
$B cargo clippy --locked -p h3-game -p h3-protocol --all-targets -- -D warnings; echo "== engine clippy $?"
$B cargo test --locked -p h3-protocol --lib -- tests::game_query::an_ally tests::game_query::a_town tests::wire; echo "== proto $?"
cd clients
$B cargo test --locked -p h3-map-view; echo "== view $?"
$B cargo test --locked -p h3-map-client --lib -- play::tests::town hot_seat; echo "== client $?"
$B cargo build --release --locked -p h3-map-client; echo "== release $?"
echo TDONE
