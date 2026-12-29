cd /home/claude/homm3/clients; L=/home/claude/briefs/m-logs
/home/claude/bin/bld cargo build --locked --release -p h3-map-client > $L/rel10.log 2>&1; echo "release $?"
g() { target/release/h3-map-view situation $2 --out /tmp/$1.h3m >/dev/null && gzip -c /tmp/$1.h3m > /tmp/$1.gz; PLAY_LIMIT=900 /home/claude/bin/bld /home/claude/bin/play python3 capture/h3play.py run map/games/$1.window.txt --map /tmp/$1.gz $3 $4 --out out/l2-$1 --seconds 600 > $L/l2-$1.log 2>&1; echo "== $1 exit $?: $(tail -1 $L/l2-$1.log) $(grep -h 'read back' out/l2-$1/play.txt | sed 's/ frames exact.*//;s/.*read back: //' | tr '\n' ' ')"; }
g choice-garrison map/situations/seq-battle-garrison.toml --humans 0
g choice-event map/games/choice-event.toml --humans 0
g town-levels map/town/situations/levels-play.toml
g town-build-visit map/town/situations/build-visit-play.toml
PLAY_LIMIT=900 /home/claude/bin/bld /home/claude/bin/play map/games/choice.online.window.sh > $L/l2-ch.log 2>&1; echo "choice online $?"
PLAY_LIMIT=900 /home/claude/bin/bld /home/claude/bin/play map/games/levelup.online.window.sh > $L/l2-lv.log 2>&1; echo "levelup online $?"
AGAIN=1 PLAY_LIMIT=900 /home/claude/bin/bld /home/claude/bin/play map/games/quick.online.window.sh > $L/l2-q.log 2>&1; echo "quick again $?"
echo FDONE
