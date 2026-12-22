#!/bin/bash
# records the guild still castle-ally, writes its digest, records it again (ok)
cd /home/claude/wt-ally/clients
L=/home/claude/briefs/ally-logs
python3 capture/h3map.py guild --only castle-ally > $L/guild-1.log 2>&1; tail -n 2 $L/guild-1.log
d=$(sed -n 's/^castle-ally: \([0-9a-f]\{16\}\) .* new$/\1/p' $L/guild-1.log)
[ -n "$d" ] && python3 - "$d" <<'P'
import sys
p='map/town/guild.toml'; s=open(p).read()
a='id = "castle-ally"\nsituation = "castle-ally"\ntown = [20, 20]\nseed = 1\n'
assert s.count(a)==1
open(p,'w').write(s.replace(a, a+f'digest = "{sys.argv[1]}"\n'))
P
python3 capture/h3map.py guild --only castle-ally > $L/guild-2.log 2>&1; tail -n 2 $L/guild-2.log
echo GUILDDONE
