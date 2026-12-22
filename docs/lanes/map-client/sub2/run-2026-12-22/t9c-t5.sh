. /home/claude/briefs/t9c-env.sh; cd clients
f() { grep -E "^error|^warning|panicked|FAILED|test result|-->|left:|right:" | head -${1:-30}; }
while [ -n "$(ps -eo args | grep '[b]ash /home/claude/briefs/t9c-t2.sh')" ]; do sleep 3; done
/home/claude/bin/bld cargo test --locked -p h3-map-view --lib town 2>&1 | f 60; echo done-t5
