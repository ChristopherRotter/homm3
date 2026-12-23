cd /home/claude/homm3/clients
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
exec cargo build --locked --release -p h3-map-client
