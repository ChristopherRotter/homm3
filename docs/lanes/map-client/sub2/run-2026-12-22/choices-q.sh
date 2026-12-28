cd /home/claude/homm3/clients
cargo fmt -p h3-map-view -p h3-map-client
cargo clippy --locked -p h3-map-view -p h3-map-client --all-targets -- -D warnings || exit 1
cargo test --locked -p h3-map-view --lib 2>&1 | grep -v "\.\.\. ok$" | tail -20
cargo test --locked -p h3-map-view --test engine 2>&1 | grep -v "\.\.\. ok$" | tail -20
echo QDONE
