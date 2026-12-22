export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cd /home/claude/wt-merch
f() { grep "FAILED\|panicked\|left:\|right:\|refused\|Err\|test result\|^error\|^warning\|-->" | grep -v " 0 passed" | cut -c1-300 | tail -$1; }
cargo test --locked -p h3-game --lib town:: 2>&1 | f 12
cargo test --locked -p h3-protocol -p h3-server --lib 2>&1 | f 12
echo CDONE
