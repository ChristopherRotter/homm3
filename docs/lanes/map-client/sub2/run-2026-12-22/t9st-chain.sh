while kill -0 4101 2>/dev/null; do sleep 5; done
B=/home/claude/bin/bld
$B bash /home/claude/briefs/t9st-drawn.sh > /home/claude/briefs/t9st-drawn.log 2>&1
cd /home/claude/homm3/clients
PLAY_LIMIT=600 $B /home/claude/bin/play python3 capture/h3play.py run map/games/town-thieves.window.txt --map /tmp/den-four.gz --humans 0 --out out/play-town-thieves > /home/claude/briefs/t9st-play.log 2>&1
echo "play $?" >> /home/claude/briefs/t9st-play.log
echo CHAINDONE >> /home/claude/briefs/t9st-play.log
