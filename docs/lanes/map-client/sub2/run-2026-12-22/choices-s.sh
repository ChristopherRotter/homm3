cd /home/claude/homm3/clients
cargo fmt -p h3-map-view -p h3-map-client
cargo test --locked -p h3-map-view --lib -- timeline::tests::battles timeline::tests::opened 2>&1 | grep -v "\.\.\. ok$" | tail -20
cd /home/claude/homm3
/home/claude/bin/play python3 clients/capture/h3play.py run clients/map/games/choice-event.window.txt --map clients/out/choices/event.gz --humans 0 --seconds 400 --out clients/out/choices/event 2>&1 | tail -5
/home/claude/bin/play python3 clients/capture/h3play.py run clients/map/games/choice-garrison.window.txt --map clients/out/choices/garrison.gz --humans 0 --seconds 400 --frames clients/out/choices/gfr --drawn-cursor --bugs original --out clients/out/choices/play2 2>&1 | tail -5
/home/claude/bin/play python3 clients/capture/h3play.py run clients/map/games/town-levels.window.txt --map clients/out/choices/levels.gz --seconds 400 --out clients/out/choices/town-levels 2>&1 | tail -5
