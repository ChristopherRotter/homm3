. /home/claude/briefs/r6-env.sh
cargo xtask verify --scope town --summary > /tmp/r6-verify-full.log 2>&1; echo "verify exit $?"; tail -40 /tmp/r6-verify-full.log | cut -c1-250
echo V1DONE
