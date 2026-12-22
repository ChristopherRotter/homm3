. <(sed '$d' /home/claude/briefs/merch-c.sh)
cd clients; cargo test --locked -p h3-map-client --lib play::tests::town 2>&1 | f 8
cargo clippy --locked -p h3-map-client --all-targets -- -D warnings 2>&1 | f 5; echo "clippy ${PIPESTATUS[0]}"
cd ..; cargo clippy --locked -p h3-game --all-targets -- -D warnings 2>&1 | f 5; echo "clippy ${PIPESTATUS[0]}"
echo DDONE
