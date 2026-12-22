#!/bin/bash
# ally-pair.sh <id>: records the sequence, keeps its timeline when new, records it again (ok)
cd /home/claude/wt-ally/clients
id=$1; L=/home/claude/briefs/ally-logs
python3 capture/h3map.py town-frames --only $id > $L/rec-$id-1.log 2>&1
tail -n 2 $L/rec-$id-1.log
T=map/town/timelines/$id.txt
[ -e out/town-frames/$id/timeline.txt ] && { [ -e $T ] || cp out/town-frames/$id/timeline.txt $T; }
python3 capture/h3map.py town-frames --only $id > $L/rec-$id-2.log 2>&1
tail -n 2 $L/rec-$id-2.log
echo PAIRDONE
