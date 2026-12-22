export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cd /home/claude/wt-merch/clients
f() { grep "FAILED\|panicked\|test result\|^error\|^warning\|-->" | cut -c1-220 | tail -$1; }
cargo clippy --locked --workspace --all-targets -- -D warnings 2>&1 | f 10; echo "clippy ${PIPESTATUS[0]}"
cargo test --locked -p h3-map-view 2>&1 | f 90 | grep -v "test result: ok"; echo "map-view done"
cargo test --locked -p h3-map-client --lib 2>&1 | f 8
cd ..
cargo check --locked --workspace --all-targets 2>&1 | f 5; echo "check ${PIPESTATUS[0]}"
cargo test --locked -p h3-game --lib town:: 2>&1 | f 3
for c in check-arch check-stubs check-docs check-rules "check-lane --cross-lane"; do cargo xtask $c 2>&1 | tail -1 | cut -c1-40; done
echo GDONE
