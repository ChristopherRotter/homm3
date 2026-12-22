#!/bin/bash
cd /home/claude/wt-gate/clients
one() { python3 -c "
import sys; sys.path.insert(0,'capture')
import h3map; sys.exit(h3map.drawn_town_sequences(h3map.CLIENTS/'out/drawn/town-frames',$1,False) and 1 or 0)"; }
one None
echo DONE4
