. /home/claude/briefs/r6-env.sh
cd clients
cargo build --locked --release -p h3-map-client 2>&1 | tail -3
echo C3DONE
