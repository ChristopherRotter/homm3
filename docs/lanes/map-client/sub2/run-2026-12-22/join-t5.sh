cd /home/claude/homm3/clients
/home/claude/bin/bld cargo test --locked -p h3-map-client > /home/claude/briefs/join-t5a.log 2>&1; echo "client tests $?"
/home/claude/bin/bld cargo build --locked --release -p h3-map-client > /home/claude/briefs/join-rel5.log 2>&1; echo "release $?"
/home/claude/bin/bld cargo test --locked -p h3-map-view > /home/claude/briefs/join-t5b.log 2>&1; echo "view tests $?"
