. /home/claude/briefs/r6-env.sh
cargo test --locked -p h3-towns --lib growth 2>&1 | tail -8
cargo test --locked -p h3-game --lib town:: 2>&1 | grep -v "\.\.\. ok$" | tail -60
cargo check --locked -p h3-protocol 2>&1 | tail -30
