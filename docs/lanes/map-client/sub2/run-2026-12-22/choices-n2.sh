cd /home/claude/homm3/clients
P=/home/claude/bin/play; O=out/choices
echo "== hidden"; $P python3 capture/h3play.py run $O/hid.window.txt --map $O/garrison.gz --humans 0 --quick-combat --seconds 200 --out $O/hid 2>&1 | tail -4
echo N2DONE
