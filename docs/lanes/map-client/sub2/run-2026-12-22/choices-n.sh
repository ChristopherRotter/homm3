cd /home/claude/homm3/clients
P=/home/claude/bin/play; O=out/choices
target/release/h3-map-view situation map/town/situations/build-visit-play.toml --out $O/bv.h3m && gzip -c $O/bv.h3m > $O/bv.gz
g() { echo "== $1"; $P python3 capture/h3play.py run map/games/$1.window.txt --out $O/$1 "${@:2}" 2>&1 | tail -4; }
g choice-garrison --map $O/garrison.gz --humans 0 --seconds 400
g choice-event --map $O/event.gz --humans 0 --seconds 400
g town-levels --map $O/levels.gz --seconds 400
g town-build-visit --map $O/bv.gz --seconds 400
echo NDONE
