#!/bin/bash
cd /home/claude/homm3/clients; L=/home/claude/briefs/join-logs
ext() { target/release/h3-map-view situation $2 --out /tmp/$1.h3m >/dev/null && gzip -c /tmp/$1.h3m > /tmp/$1.gz; rm -rf out/join-$1; PLAY_LIMIT=900 /home/claude/bin/play python3 capture/h3play.py run map/games/$1.window.txt --map /tmp/$1.gz --humans 0 --out out/join-$1 --seconds 600 > $L/$1.log 2>&1; echo "== $1 exit $?: $(grep -h 'replay:' out/join-$1/play.txt | sed 's/.*(/(/') | $(grep -h 'read back' out/join-$1/play.txt | sed 's/ frames exact.*//;s/.*read back: //')"; }
ext choice-garrison map/situations/seq-battle-garrison.toml
/home/claude/briefs/join-play.sh
rm -rf out/join-judgement-day; PLAY_LIMIT=3000 /home/claude/bin/play python3 capture/h3play.py run map/games/judgement-day.window.txt --out out/join-judgement-day > $L/judgement-day.log 2>&1; echo "== judgement-day exit $?: $(grep -h 'replay:' out/join-judgement-day/play.txt | sed 's/.*(/(/') | $(grep -h 'read back' out/join-judgement-day/play.txt | sed 's/ frames exact.*//;s/.*read back: //' | tr '\n' ' ')"
echo GAMESDONE
