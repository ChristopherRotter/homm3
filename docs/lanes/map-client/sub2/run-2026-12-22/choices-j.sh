cd /home/claude/homm3
/home/claude/bin/play bash clients/map/games/levelup.online.window.sh > clients/out/choices/levelup-online.log 2>&1; echo "levelup.online exit $?"
cd clients
PLAY_LIMIT=5400 /home/claude/bin/play python3 capture/h3play.py run map/games/judgement-day.window.txt --seconds 5000 --out out/choices/jd 2>&1 | tail -5
echo JDONE
