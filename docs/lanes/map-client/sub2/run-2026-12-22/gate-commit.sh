#!/bin/bash
# worker gate: commit all but the temporary probes, then push. $1 = message subject
cd /home/claude/wt-gate || exit 1
git add -A . ':!clients/map/town/situations/tmp-*' ':!clients/map/town/timelines/tmp-*' || exit 1
f=clients/map/town/sequences.toml
if grep -q '^# TEMP probes' $f; then
  h=$(sed '/^# TEMP probes/,$d' $f | sed -e :a -e '/^\n*$/{$d;N;ba' -e '}' | git hash-object -w --stdin)
  git update-index --cacheinfo 100644,$h,$f
fi
git commit -q -m "$1" && git log --oneline -1
git push -u origin map-client/e24-m7-t6e4 2>&1 | tail -2 || { sleep 5; git push -u origin map-client/e24-m7-t6e4 2>&1 | tail -2; }
