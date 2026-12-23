#!/bin/bash
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
B=/home/claude/bin/bld
cd /home/claude/wt-ally
$B cargo clippy --locked -p h3-game -p h3-protocol --all-targets -- -D warnings; echo "== eclippy $?"
$B cargo check --locked --workspace --all-targets; echo "== echeck $?"
$B cargo test --locked -p h3-protocol; echo "== proto $?"
$B cargo test --locked -p h3-game --lib -- town:: tests::casts allies ally; echo "== game $?"
for c in check-arch check-stubs check-docs check-rules check-exe-map; do $B cargo xtask $c; echo "== $c $?"; done
$B cargo xtask check-lane --cross-lane; echo "== check-lane $?"
$B python3 scripts/exe.py check; echo "== exe $?"
$B python3 scripts/exe.py sounds --check docs/exe/sounds.toml; echo "== sounds $?"
cargo fmt --check; echo "== fmt $?"
cd clients
cargo fmt --check; echo "== cfmt $?"
$B cargo check --locked --workspace --all-targets; echo "== ccheck $?"
$B cargo test --locked -p h3-map-view; echo "== view $?"
$B cargo test --locked -p h3-map-client; echo "== client $?"
echo FDONE
