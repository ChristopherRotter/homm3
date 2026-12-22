. /home/claude/briefs/t9c-env.sh; cd clients
f() { grep -E "^error|^warning|panicked|FAILED|test result|-->|left:|right:" | head -${1:-30}; }
/home/claude/bin/bld cargo test --locked -p h3-map-view 2>&1 | f 40; echo "view done"
/home/claude/bin/bld cargo test --locked -p h3-map-client --lib -- town hero 2>&1 | f 40; echo "client done"
/home/claude/bin/bld cargo clippy --locked --all-targets -p h3-map-view -p h3-map-client -- -D warnings 2>&1 | f 40; echo done-t2
