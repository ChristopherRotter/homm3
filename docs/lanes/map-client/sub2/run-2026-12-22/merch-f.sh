export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cd /home/claude/wt-merch/clients
cargo test --locked -p h3-map-client --lib play::tests::town 2>&1 | grep -A3 "FAILED\|panicked\|test result\|^error" | cut -c1-400
cargo clippy --locked -p h3-map-view -p h3-map-client --all-targets -- -D warnings 2>&1 | grep "^error\|^warning\|-->"; echo "clippy ${PIPESTATUS[0]}"
cd ..; cargo test --locked -p h3-protocol --lib -- tests::wire tests::game_query::a_town 2>&1 | grep "test result\|FAILED"
cargo xtask check-docs 2>&1 | tail -1 | cut -c1-20
echo FDONE
