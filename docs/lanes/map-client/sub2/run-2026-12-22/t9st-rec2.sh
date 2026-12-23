cd /home/claude/homm3/clients
for n in 1 2 3 4 5 6 7 8; do python3 capture/h3map.py thieves --only tavern-4 --out out/t9st-rec3 2>&1 | grep recorded; done
for n in 1 2; do python3 capture/h3map.py thieves --only den-eight --out out/t9st-rec3 2>&1 | grep "(recorded"; done
echo RECDONE
