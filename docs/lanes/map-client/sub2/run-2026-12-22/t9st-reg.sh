cd /home/claude/homm3/clients
for i in tavern-hire ally-hero ally-book; do echo "-- $i"; python3 capture/h3map.py drawn --only $i 2>&1 | grep -v "^drawn: 0 situations" | tail -2; done
