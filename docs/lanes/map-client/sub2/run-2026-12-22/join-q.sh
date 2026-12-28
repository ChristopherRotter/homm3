cd /home/claude/homm3/clients
(cd .. && /home/claude/bin/bld cargo build -q -p h3-server --bin h3-server)
AGAIN=1 PLAY_LIMIT=900 /home/claude/bin/bld /home/claude/bin/play map/games/quick.online.window.sh --keep > /home/claude/briefs/join-q1.log 2>&1; echo "again $?"
PLAY_LIMIT=900 /home/claude/bin/bld /home/claude/bin/play map/games/quick.online.window.sh > /home/claude/briefs/join-q2.log 2>&1; echo "plain $?"
