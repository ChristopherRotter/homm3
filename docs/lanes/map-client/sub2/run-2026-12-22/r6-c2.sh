. /home/claude/briefs/r6-env.sh
cd clients
f() { grep -v "\.\.\. ok$\|Compiling\|Checking" | tail -$1; }
cargo test --locked -p h3-map-view --lib 2>&1 | f 30
cargo test --locked -p h3-map-client 2>&1 | f 80
echo C2DONE
