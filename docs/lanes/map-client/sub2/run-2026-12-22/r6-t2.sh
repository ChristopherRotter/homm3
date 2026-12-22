. /home/claude/briefs/r6-env.sh
f() { grep -v "\.\.\. ok$\|Compiling\|Checking" | tail -$1; }
cargo test --locked -p h3-towns --lib 2>&1 | f 30
cargo test --locked -p h3-game 2>&1 | f 30
cargo test --locked -p h3-protocol 2>&1 | f 60
cargo clippy --locked -p h3-towns -p h3-game -p h3-protocol --all-targets -- -D warnings 2>&1 | f 60
echo T2DONE
