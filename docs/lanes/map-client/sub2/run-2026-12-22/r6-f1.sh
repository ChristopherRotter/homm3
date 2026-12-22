. /home/claude/briefs/r6-env.sh
f() { grep -v "\.\.\. ok$\|Compiling\|Checking\|Downloaded\|^$\|running 0\|0 passed" | tail -$1; }
cargo test --locked -p h3-towns -p h3-game 2>&1 | f 12
cargo test --locked -p h3-protocol --lib 2>&1 | f 20
cargo clippy --locked --workspace --all-targets -- -D warnings 2>&1 | f 30
cargo test --locked -p h3-server -p h3-sim 2>&1 | f 30
cargo build --locked -p h3-cli -p h3-server 2>&1 | tail -2
echo F1DONE
