. /home/claude/briefs/t9c-env.sh
while [ -d /proc/$1 ]; do sleep 2; done; shift
for id in "$@"; do
  echo "== $id $(date +%H:%M)"
  /home/claude/bin/rec bash /home/claude/briefs/t9c-pair.sh $id
done
echo done-all
