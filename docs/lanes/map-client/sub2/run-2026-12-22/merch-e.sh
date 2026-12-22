. <(head -3 /home/claude/briefs/merch-c.sh)
cargo test --locked -p h3-game --lib 2>&1 | grep "FAILED\|panicked\|left:\|right:\|test result\|^error"
cargo clippy --locked -p h3-game --all-targets -- -D warnings 2>&1 | grep "^error\|^warning"; echo "clippy ${PIPESTATUS[0]}"
for c in check-arch check-stubs check-docs check-rules "check-lane --cross-lane"; do cargo xtask $c 2>&1 | tail -1 | cut -c1-60; done
echo EDONE
