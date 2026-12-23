cd /home/claude/homm3/clients
for n in 1 2; do for i in den-eight tavern-4; do echo "-- run $n $i"; python3 capture/h3map.py thieves --only $i --out out/t9st-rec$n 2>&1 | tail -3; done; done
echo RECDONE
