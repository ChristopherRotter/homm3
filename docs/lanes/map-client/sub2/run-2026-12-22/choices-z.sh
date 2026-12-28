cd /home/claude/homm3/clients
cargo test --locked -p h3-map-client 2>&1 | grep -v "\.\.\. ok$" | tail -30
echo ZDONE
