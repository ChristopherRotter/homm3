#!/usr/bin/env bash
# each sequence recorded, then again (ok expected)
cd /home/claude/homm3/clients
for id in "$@"; do
  /home/claude/bin/rec python3 capture/h3map.py town-frames --only $id 2>&1 | tail -4
  [ -f map/town/timelines/$id.txt ] || cp out/town-frames/$id/timeline.txt map/town/timelines/$id.txt
done
echo done-all
