export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cd /home/claude/wt-merch/clients
f() { grep "FAILED\|panicked\|left:\|right:\|test result\|^error\|^warning\|-->" | grep -v " 0 passed" | cut -c1-300 | tail -$1; }
cargo test --locked -p h3-map-view --test market --test town_played 2>&1 | f 20
cargo test --locked -p h3-map-view --lib town:: 2>&1 | f 10
cargo test --locked -p h3-map-client --lib 2>&1 | f 20
cargo clippy --locked -p h3-map-view -p h3-map-client --all-targets -- -D warnings 2>&1 | f 20; echo "clippy ${PIPESTATUS[0]}"
cargo check --locked --workspace --all-targets 2>&1 | f 10; echo "check ${PIPESTATUS[0]}"
echo BDONE
