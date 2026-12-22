. /home/claude/briefs/r6-env.sh
cd clients
f() { grep -v "\.\.\. ok$\|Compiling\|Checking" | tail -$1; }
cargo test --locked -p h3-map-view --test town_fired --test town_played --test engine --test creature 2>&1 | f 80
cargo clippy --locked -p h3-map-view -p h3-map-client --all-targets -- -D warnings 2>&1 | f 80
echo C1DONE
