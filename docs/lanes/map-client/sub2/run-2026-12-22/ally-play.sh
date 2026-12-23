#!/bin/bash
# the two play games of T9
cd /home/claude/wt-ally/clients
B=/home/claude/bin/bld
for g in allies-play:town-allies ally-garrison-play:town-ally-garrison; do
  sit=${g%%:*}; game=${g##*:}
  target/release/h3-map-view situation map/town/situations/$sit.toml --out /tmp/$sit.h3m && gzip -c /tmp/$sit.h3m > /tmp/$sit.gz
  $B /home/claude/bin/play python3 capture/h3play.py run map/games/$game.window.txt --map /tmp/$sit.gz --humans 0,1 --out out/play-$game > /home/claude/briefs/ally-logs/play-$game.log 2>&1; echo "== $game $?"
done
echo PLAYDONE
