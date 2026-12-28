cd /home/claude/homm3/clients
cargo fmt -p h3-map-view -p h3-map-client
cargo clippy --locked -p h3-map-view -p h3-map-client --all-targets -- -D warnings || exit 1
cargo build --locked --release -p h3-map-client 2>&1 | tail -1
echo WBUILT
O=out/choices
/home/claude/bin/play python3 capture/h3play.py run map/games/choice-garrison.window.txt --map $O/garrison.gz --humans 0 --seconds 400 --out $O/choice-garrison 2>&1 | tail -2
PLAY_LIMIT=5400 /home/claude/bin/play python3 capture/h3play.py run map/games/judgement-day.window.txt --seconds 5000 --out $O/jd 2>&1 | tail -5
echo WDONE
