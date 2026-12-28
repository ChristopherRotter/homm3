cd /home/claude/homm3/clients
cargo test --locked -p h3-map-client --lib 2>&1 | grep -v "\.\.\. ok$" | tail -12
echo W2DONE
