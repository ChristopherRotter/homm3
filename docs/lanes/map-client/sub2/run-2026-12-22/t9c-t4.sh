. /home/claude/briefs/t9c-env.sh; cd clients
f() { grep -E "^error|^warning|panicked|FAILED|test result|-->|left:|right:" | head -${1:-30}; }
/home/claude/bin/bld cargo test --locked -p h3-map-view --test creature --test town_played 2>&1 | f 40
/home/claude/bin/bld cargo clippy --locked --all-targets -p h3-map-view -p h3-map-client -- -D warnings 2>&1 | f 40; echo clippy
/home/claude/bin/bld cargo test --locked -p h3-map-client --lib -- town hero 2>&1 | f 40; echo done-t4
