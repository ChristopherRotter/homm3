#!/bin/bash
cd /home/claude/homm3/clients
B=/home/claude/bin/bld; L=/home/claude/briefs/ans-logs; mkdir -p $L
$B cargo build --release --locked -p h3-map-client > $L/release.log 2>&1; echo "release $?"
$B cargo test --locked -p h3-map-view -p h3-map-client > $L/test.log 2>&1; echo "test $?"
$B python3 -c "
import sys; sys.path.insert(0,'capture')
import h3map; r=h3map.drawn_town_sequences(h3map.CLIENTS/'out/drawn/town-frames',None,False); print('RESULT',r); sys.exit(bool(r[0]))" > $L/drawn.log 2>&1; echo "drawn $?"
$B python3 -c "
import sys; sys.path.insert(0,'capture')
import h3map; r=h3map.played_town_sequences(h3map.CLIENTS/'out/played/town-frames',None); print('RESULT',r); sys.exit(bool(r))" > $L/played.log 2>&1; echo "played $?"
echo DONE
