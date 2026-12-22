. /home/claude/briefs/r6-env.sh
f() { grep "FAILED\|panicked\|test result\|^error\|^warning: un\|-->" | grep -v " 0 passed" | cut -c1-250 | tail -$1; }
cargo test --locked -p h3-towns -p h3-game 2>&1 | f 8
cargo clippy --locked --workspace --all-targets -- -D warnings 2>&1 | f 20; echo "clippy ${PIPESTATUS[0]}"
cargo test --locked --profile fast-test -p h3-protocol -p h3-map --lib 2>&1 | f 12
for c in check-arch check-stubs check-docs check-rules "check-lane --cross-lane"; do cargo xtask $c 2>&1 | tail -1 | cut -c1-90; done
echo G1DONE
