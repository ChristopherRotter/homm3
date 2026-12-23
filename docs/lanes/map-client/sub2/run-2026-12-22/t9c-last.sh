. /home/claude/briefs/t9c-env.sh
cd /home/claude/wt-comp/clients/capture
/home/claude/bin/bld python3 -c "
import h3map
o=h3map.CLIENTS/'out/drawn/town-frames'
h3map.drawn_town_sequences(o,'list-arrow-switch',True)
for i in ('list-three-slot','list-three-keys','list-five-keys','list-pair-music','gate-jump','gate-list','list-five-left','transformer-right','build-keys'): h3map.drawn_town_sequences(o,i,False)
print(h3map.played_town_sequences(h3map.CLIENTS/'out/played/town-frames','list-arrow-switch'))"
echo done-draw
cd /home/claude/wt-comp
/home/claude/bin/bld bash -c 'for c in check-docs check-stubs check-exe-map check-lane; do echo "== $c"; cargo run -q -p xtask -- $c 2>&1 | tail -4 | cut -c1-240; done'
echo done-last
