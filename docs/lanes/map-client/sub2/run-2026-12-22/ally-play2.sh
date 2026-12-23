#!/bin/bash
cd /home/claude/wt-ally/clients
sit=ally-garrison-play; game=town-ally-garrison
target/release/h3-map-view situation map/town/situations/$sit.toml --out /tmp/$sit.h3m && gzip -c /tmp/$sit.h3m > /tmp/$sit.gz || { echo "== map failed"; echo PLAYDONE; exit 1; }
rm -rf out/play-$game
export PLAY_LIMIT=600;  /home/claude/bin/bld /home/claude/bin/play python3 capture/h3play.py run map/games/$game.window.txt --map /tmp/$sit.gz --humans 0,1 --out out/play-$game > /home/claude/briefs/ally-logs/play-$game.log 2>&1; echo "== $game $?"
echo PLAYDONE
