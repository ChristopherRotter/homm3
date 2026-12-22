#!/usr/bin/env bash
cd /home/claude/homm3/clients
for p in market:market-post guild:market-guild black:market-black; do
  g=${p%%:*}; s=${p##*:}
  target/release/h3-map-view situation map/market/$s.toml --out /tmp/mk6-$g.h3m && gzip -cf /tmp/mk6-$g.h3m > /tmp/mk6-$g.gz
  /home/claude/bin/play python3 capture/h3play.py run map/games/$g.window.txt --map /tmp/mk6-$g.gz --drawn-cursor > /home/claude/briefs/market-m6-$g.log 2>&1; echo "$g exit $?" >> /home/claude/briefs/market-m6.log
  grep -E 'read back|afresh|headless|refused' /home/claude/briefs/market-m6-$g.log | cut -c1-160 >> /home/claude/briefs/market-m6.log
done
echo done-m6 >> /home/claude/briefs/market-m6.log
