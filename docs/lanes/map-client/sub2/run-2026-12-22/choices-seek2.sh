for b in $(seq 13 10 603); do
  bash /home/claude/briefs/choices-seek.sh $b $((b+9)) > /tmp/seek.$b
  grep '"Defense","offers":\[23,11\]' /tmp/seek.$b && exit 0
done
echo none
