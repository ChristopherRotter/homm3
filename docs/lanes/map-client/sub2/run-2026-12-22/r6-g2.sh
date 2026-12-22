. /home/claude/briefs/r6-env.sh
cd clients
f() { grep "FAILED\|panicked\|test result\|^error\|^warning: un\|-->" | grep -v " 0 passed" | cut -c1-250 | tail -$1; }
cargo clippy --locked --workspace --all-targets -- -D warnings 2>&1 | f 20; echo "clippy ${PIPESTATUS[0]}"
cargo test --locked -p h3-map-view -p h3-map-client 2>&1 | f 40 | awk '{p+=$4} /FAILED|panicked|error/{print} END{print "passed", p}'
echo G2DONE
