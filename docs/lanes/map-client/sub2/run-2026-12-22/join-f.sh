cd /home/claude/homm3/clients; L=/home/claude/briefs/join-logs
/home/claude/bin/bld cargo build --locked --release -p h3-map-client > /home/claude/briefs/join-rel7.log 2>&1; echo "release $?"
g() { target/release/h3-map-view situation $2 --out /tmp/$1.h3m >/dev/null && gzip -c /tmp/$1.h3m > /tmp/$1.gz; PLAY_LIMIT=900 /home/claude/bin/bld /home/claude/bin/play python3 capture/h3play.py run map/games/$1.window.txt --map /tmp/$1.gz $3 $4 --out out/join-$1 --seconds 600 > $L/$1.log 2>&1; echo "== $1 exit $?: $(tail -1 $L/$1.log) $(grep -h 'read back' out/join-$1/play.txt | sed 's/ frames exact.*//;s/.*read back: //' | tr '\n' ' ')"; }
g choice-garrison map/situations/seq-battle-garrison.toml --humans 0
g choice-event map/games/choice-event.toml --humans 0
g town-bars map/town/situations/castle-bars.toml
g town-fort-hire map/town/situations/castle-mixed.toml
g town-gate map/town/situations/inferno-gates.toml
g town-events map/town/situations/castle-events.toml --humans 0
g town-events-seat map/town/situations/castle-events.toml
g town-levels map/town/situations/levels-play.toml
g town-list-three map/town/situations/list-three.toml
AGAIN=1 PLAY_LIMIT=900 /home/claude/bin/bld /home/claude/bin/play map/games/quick.online.window.sh > /home/claude/briefs/join-q3.log 2>&1; echo "quick again $?"
PLAY_LIMIT=900 /home/claude/bin/bld /home/claude/bin/play map/games/choice.online.window.sh > /home/claude/briefs/join-ch.log 2>&1; echo "choice online $?"
PLAY_LIMIT=900 /home/claude/bin/bld /home/claude/bin/play map/games/levelup.online.window.sh > /home/claude/briefs/join-lv.log 2>&1; echo "levelup online $?"
echo FDONE
