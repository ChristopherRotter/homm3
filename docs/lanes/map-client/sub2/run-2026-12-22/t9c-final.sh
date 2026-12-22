. /home/claude/briefs/t9c-env.sh
bash /home/claude/briefs/t9c-ours.sh
cd /home/claude/wt-comp/clients/capture
/home/claude/bin/bld python3 -c "
import h3map
for i in ('build-keys','transformer-right','rampart-luck','tavern-hire-visit'): h3map.drawn_town_sequences(h3map.CLIENTS/'out/drawn/town-frames', i, True)
print(h3map.played_town_sequences(h3map.CLIENTS / 'out/played/town-frames', None))"
echo done-final
