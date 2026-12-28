cd /home/claude/homm3/clients
rm -rf out/choices/agf
/home/claude/bin/play python3 capture/h3play.py run out/choices/ag.txt --map out/choices/garrison.gz --humans 0 --seed 136 --seconds 200 --frames out/choices/agf --drawn-cursor --bugs original --out out/choices/ag 2>&1 | tail -5
python3 capture/h3map.py drawn --only battle-garrison --record 2>&1 | tail -4
echo AGDONE
