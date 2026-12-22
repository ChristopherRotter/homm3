. /home/claude/briefs/r6-env.sh
f() { grep -v "\.\.\. ok$\|Compiling\|Checking" | tail -$1; }
cargo test --locked -p h3-protocol --lib -- tests::game_event tests::wire tests::game_query::a_town 2>&1 | f 12
cargo test --locked -p h3-towns --lib growth 2>&1 | f 6
cargo test --locked -p h3-server -p h3-sim -p h3-files 2>&1 | f 40
echo T5DONE
