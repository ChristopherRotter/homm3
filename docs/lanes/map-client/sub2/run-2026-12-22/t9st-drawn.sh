cd /home/claude/homm3/clients
for i in den-eight den-four den-four-creature den-four-hero den-four-name den-four-other den-four-skill map-tavern tavern-1 tavern-2 tavern-3 tavern-4; do python3 capture/h3map.py drawn --only thieves-$i 2>&1 | grep "thieves-"; done
