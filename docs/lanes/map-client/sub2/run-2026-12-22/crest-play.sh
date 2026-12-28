#!/bin/bash
# crest: the turns' drawn sequences and the two play games
cd /home/claude/wt-crest/clients
L=/home/claude/briefs
target/release/h3-map-view situation map/town/situations/castle-events.toml --out /tmp/crest-castle-events.h3m && gzip -c /tmp/crest-castle-events.h3m > /tmp/crest-castle-events.gz || exit 1
rm -rf out/play-town-events out/play-town-events-seat
PLAY_LIMIT=900 /home/claude/bin/bld /home/claude/bin/play python3 capture/h3play.py run map/games/town-events.window.txt --map /tmp/crest-castle-events.gz --humans 0 --out out/play-town-events > $L/crest-play-1.log 2>&1; echo "== town-events $?: $(tail -1 $L/crest-play-1.log | cut -c1-300)"
PLAY_LIMIT=900 /home/claude/bin/bld /home/claude/bin/play python3 capture/h3play.py run map/games/town-events-seat.window.txt --map /tmp/crest-castle-events.gz --out out/play-town-events-seat > $L/crest-play-2.log 2>&1; echo "== town-events-seat $?: $(tail -1 $L/crest-play-2.log | cut -c1-300)"
(cd .. && /home/claude/bin/bld cargo build --locked -p h3-cli -p h3-server > $L/crest-engine.log 2>&1; echo "== engine build $?")
cat > /tmp/crest-drawn.sh <<'D'
for i in turn-town-visit turn-day turn-question turn-week turn-week-creature turn-month turn-month-creature turn-plague turn-no-town ai-walk ai-walk-slow ai-walk-fast ai-walk-blackout ai-walk-fog game-day game-week game-ai game-ai-boat seat-hand-over seat-new-day seat-new-day-ai seat-new-week seat-timed-event seat-start seat-defend-hero seat-defend-town seat-walk-in-sight seat-town-event seat-town-many seat-town-start; do python3 capture/h3map.py drawn --only $i 2>&1 | grep "sequences/\|rror"; done
D
/home/claude/bin/bld bash /tmp/crest-drawn.sh > $L/crest-drawn.log 2>&1; echo "== drawn: $(grep -c 'frames same' $L/crest-drawn.log) same of $(grep -c 'sequences/' $L/crest-drawn.log)"
echo ALLDONE
