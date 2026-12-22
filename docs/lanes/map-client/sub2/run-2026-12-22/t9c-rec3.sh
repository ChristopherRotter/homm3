. /home/claude/briefs/t9c-env.sh
while [ -d /proc/$1 ]; do sleep 2; done
echo "== short $(date +%H:%M)"
/home/claude/bin/rec bash /home/claude/briefs/t9c-two.sh list-arrow-keys transformer-right
echo "== build-keys $(date +%H:%M)"
/home/claude/bin/rec bash /home/claude/briefs/t9c-pair.sh build-keys
echo done-all
