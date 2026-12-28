cd /home/claude/homm3/clients
cargo fmt -p h3-map-view -p h3-map-client
cargo test --locked -p h3-map-view --lib -- timeline::tests::battles timeline::tests::opened 2>&1 | grep -v "\.\.\. ok$" | tail -20
cargo build --locked --release -p h3-map-client 2>&1 | tail -3
cd /home/claude/homm3 && cargo build --locked -p h3-cli -p h3-server 2>&1 | tail -3
/home/claude/bin/play python3 clients/capture/h3play.py run clients/map/games/choice-garrison.window.txt --map clients/out/choices/garrison.gz --humans 0 --seconds 300 --out clients/out/choices/play1 2>&1 | tail -5
