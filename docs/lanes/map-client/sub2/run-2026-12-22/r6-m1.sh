. /home/claude/briefs/r6-env.sh
S="cc 903e72c0ccb9db72260f09d4df4bbd08943709cff4becd8608ac2aff722eac26"

# the seed on master's code, then mine back
git checkout -q origin/master -- crates; echo "$S" >> crates/h3-map/proptest-regressions/tests/play.txt
PROPTEST_CASES=1 cargo +stable test --locked --profile fast-test -p h3-map --lib -- tests::play::every_step_keeps 2>&1 | grep "Test failed\|test result\|^error" | cut -c1-420
git checkout -q HEAD -- crates; git status --short | head -3
echo M1DONE
cargo +stable test --locked --profile fast-test -p h3-pack-towns -p h3-map -p h3-pack-adventure --all-targets --quiet 2>&1 | grep "FAILED\|test result\|^error" | cut -c1-300
git status --short | head -3
cargo xtask check-docs 2>&1 | tail -1 | cut -c1-80; cargo xtask check-lane --cross-lane 2>&1 | tail -1; cargo xtask check-rules 2>&1 | tail -1
echo M2DONE
