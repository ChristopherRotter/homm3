. /home/claude/briefs/r6-env.sh
cd clients
f() { grep -v "\.\.\. ok$\|Compiling\|Checking\|Downloaded\|^$\|running 0\|0 passed" | tail -$1; }
cargo build --locked --release -p h3-map-client 2>&1 | tail -2
cargo clippy --locked --workspace --all-targets -- -D warnings 2>&1 | f 30
cargo test --locked -p h3-map-view -p h3-map-client 2>&1 | f 40
echo F2DONE
