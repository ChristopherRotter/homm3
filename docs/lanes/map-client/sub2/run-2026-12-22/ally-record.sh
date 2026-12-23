#!/bin/bash
cd /home/claude/wt-ally/clients/capture
python3 - ally-hero ally-garrison garrison-hero-screen ally-book <<'P'
import sys, h3map
for id in sys.argv[1:]:
    print('drawn', h3map.drawn_town_sequences(h3map.CLIENTS / 'out/drawn/town-frames', id, True))
    print('played', h3map.played_town_sequences(h3map.CLIENTS / 'out/played/town-frames', id))
P
