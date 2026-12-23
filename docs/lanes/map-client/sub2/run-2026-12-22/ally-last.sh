#!/bin/bash
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
B=/home/claude/bin/bld
cd /home/claude/wt-ally
for c in check-arch check-stubs check-docs check-rules check-exe-map; do $B cargo xtask $c; echo "== $c $?"; done
$B cargo xtask check-lane --cross-lane; echo "== check-lane $?"
python3 scripts/exe.py check; echo "== exe $?"
python3 scripts/exe.py sounds --check docs/exe/sounds.toml; echo "== sounds $?"
cd clients; cargo fmt --check; echo "== cfmt $?"
$B cargo clippy --locked --all-targets -p h3-map-view -p h3-map-client -- -D warnings; echo "== clippy $?"
echo LDONE
