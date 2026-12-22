export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cd /home/claude/wt-merch
f() { grep "FAILED\|panicked\|left:\|right:\|test result\|^error\|^warning\|-->" | grep -v " 0 passed" | cut -c1-300 | tail -$1; }
cargo test --locked -p h3-game -p h3-protocol --lib 2>&1 | f 30
cargo clippy --locked -p h3-game -p h3-protocol -p h3-server --all-targets -- -D warnings 2>&1 | f 20; echo "clippy ${PIPESTATUS[0]}"
cargo check --locked --workspace --all-targets 2>&1 | f 10; echo "check ${PIPESTATUS[0]}"
for c in check-arch check-stubs check-docs check-rules "check-lane --cross-lane"; do cargo xtask $c 2>&1 | tail -1 | cut -c1-100; done
echo ADONE
