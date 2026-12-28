while ! grep -q 'view tests' /home/claude/briefs/join-t5.log; do sleep 5; done
cd /home/claude/homm3
/home/claude/bin/bld cargo build --locked -p h3-cli -p h3-server > /home/claude/briefs/join-d0.log 2>&1; echo "h3 build $?"
cd clients
find target/debug/deps -maxdepth 1 -type f -size +100M -name '*-*' ! -name '*.rlib' ! -name '*.rmeta' ! -name 'h3_map_client*' -delete
/home/claude/bin/bld cargo build --locked -p h3-map-client > /home/claude/briefs/join-d1.log 2>&1; echo "client debug $?"
/home/claude/bin/bld python3 capture/h3map.py drawn > /home/claude/briefs/join-drawn.log 2>&1; echo "drawn exit $?"
