. /home/claude/briefs/t9c-env.sh
bash /home/claude/briefs/t9c-ours.sh transformer-right rampart-luck
bash /home/claude/briefs/t9c-ours.sh
cd /home/claude/wt-comp/clients/capture
/home/claude/bin/bld python3 -c "import h3map,sys; print(h3map.played_town_sequences(h3map.CLIENTS / 'out/played/town-frames', None))"
echo done-all
