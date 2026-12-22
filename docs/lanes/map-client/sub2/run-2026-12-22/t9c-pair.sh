# both runs of one sequence in one recording slot (the first already made: the second alone)
cd /home/claude/wt-comp/clients; id=$1; n="1 2"
if [ ! -f map/town/timelines/$id.txt ] && [ -f out/town-frames/$id/timeline.txt ]; then
  cp out/town-frames/$id/timeline.txt map/town/timelines/$id.txt; n=2
fi
for run in $n; do
  python3 capture/h3map.py town-frames --only $id 2>&1 | tail -3
  [ -f map/town/timelines/$id.txt ] || cp out/town-frames/$id/timeline.txt map/town/timelines/$id.txt
done
[ "$id" = build-keys ] && [ ! -f map/town/timelines/tavern-hire-visit.txt ] && bash $0 tavern-hire-visit && bash $0 list-arrow-switch
