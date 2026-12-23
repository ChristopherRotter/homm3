cd /home/claude/homm3; export CARGO_INCREMENTAL=0; L=/home/claude/briefs
/home/claude/bin/bld bash $L/t9st-test.sh > $L/t9st-test.log 2>&1
mv original-data /home/claude/od-aside
(cd clients && env -u H3_INSTALL /home/claude/bin/bld scripts/check.sh > $L/t9st-check.log 2>&1; echo "check.sh $?")
mv /home/claude/od-aside original-data
for c in check-docs check-stubs check-lane; do echo "== $c"; /home/claude/bin/bld cargo xtask $c 2>&1 | tail -3; done
echo GATESDONE
