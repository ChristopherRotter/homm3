cd /home/claude/homm3/clients
python3 capture/h3map.py drawn > out/choices/drawn.log 2>&1; echo "drawn exit $?"; grep -v " same" out/choices/drawn.log | tail -15
echo HDONE
