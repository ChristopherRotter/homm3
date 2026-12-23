cd /home/claude/homm3/clients
target/release/h3-map-view situation map/town/situations/den-four.toml --out /tmp/den-four.h3m && gzip -c /tmp/den-four.h3m > /tmp/den-four.gz
PLAY_LIMIT=900 /home/claude/bin/bld /home/claude/bin/play python3 capture/h3play.py run map/games/town-thieves.window.txt --map /tmp/den-four.gz --humans 0 --out out/play-town-thieves > /home/claude/briefs/t9st-play2.log 2>&1
echo "play $?" >> /home/claude/briefs/t9st-play2.log
