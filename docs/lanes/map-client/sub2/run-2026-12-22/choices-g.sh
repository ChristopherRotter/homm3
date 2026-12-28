cd /home/claude/homm3/clients
python3 capture/h3map.py frames --only battle-garrison --reuse 2>&1 | tail -30
P=/home/claude/bin/play
rm -rf out/choices/gfr
$P python3 capture/h3play.py run map/games/choice-garrison.window.txt --map out/choices/garrison.gz --humans 0 --seconds 400 --frames out/choices/gfr --drawn-cursor --bugs original --out out/choices/play2 2>&1 | tail -5
$P python3 capture/h3play.py run map/games/choice-event.window.txt --map out/choices/event.gz --humans 0 --seconds 400 --out out/choices/event 2>&1 | tail -5
echo GDONE
