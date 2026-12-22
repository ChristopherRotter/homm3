#!/bin/bash
cd /home/claude/wt-gate/clients
python3 - <<'P'
p='map/town/sequences.toml'
s=open(p).read(); i=s.find('\n# TEMP probes')
if i>=0: open(p,'w').write(s[:i].rstrip('\n')+'\n')
P
rm -f map/town/situations/tmp-gate-path.toml map/town/timelines/tmp-gate-path*
python3 -c "
import sys; sys.path.insert(0,'capture')
import h3map; h3map.drawn_town_sequences(h3map.CLIENTS/'out/drawn/town-frames',None,True)" | grep -v "exact; ours same" | cut -c1-300
echo "== played"
python3 -c "
import sys; sys.path.insert(0,'capture')
import h3map; sys.exit(h3map.played_town_sequences(h3map.CLIENTS/'out/played/town-frames',None))" | grep -E "gate|UNEXPECTED|^played|^  " | cut -c1-600 | tail -30
echo DONE5
