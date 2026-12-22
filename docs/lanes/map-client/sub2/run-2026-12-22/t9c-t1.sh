. /home/claude/briefs/t9c-env.sh; cd clients
/home/claude/bin/bld cargo test --locked -p h3-map-view --lib --test town_played 2>&1 | grep -E "^error|^warning|panicked|FAILED|failed|test result|-->" | head -40
echo done-t1
