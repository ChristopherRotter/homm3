cd /home/claude/homm3/clients
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0

echo "== view"; cargo test --locked -p h3-map-view --lib town::thieves 2>&1 | grep "test result"
echo "== client"; cargo test --locked -p h3-map-client --lib -- thieves hosted tavern 2>&1 | grep -v "\.\.\. ok" | tail -30
echo "== clippy"; cargo clippy --locked --all-targets -p h3-map-view -p h3-map-client -- -D warnings 2>&1 | tail -4
echo DONE
