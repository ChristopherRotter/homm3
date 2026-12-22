#!/bin/bash
# the town's drawn and played sequences with the current release binary
cd /home/claude/wt-ally/clients/capture
python3 -c "
import h3map, sys
print('drawn rc', h3map.drawn_town_sequences(h3map.CLIENTS / 'out/drawn/town-frames', None, False))
print('played rc', h3map.played_town_sequences(h3map.CLIENTS / 'out/played/town-frames', None))"
echo REGDONE
