cd /home/claude/homm3/clients
for id in battle-garrison battle-garrison-exchange battle-garrison battle-garrison-exchange; do
  /home/claude/bin/rec python3 capture/h3map.py frames --only $id --no-check 2>&1 | tail -4
  f=map/timelines/$id.txt
  if [ -f $f ]; then diff $f out/map-frames/$id/timeline.txt > /dev/null && echo "$id: the same again" || echo "$id: DIFFERS"; else cp out/map-frames/$id/timeline.txt $f; fi
done
echo RECDONE
