cd /home/claude/homm3/clients
/home/claude/bin/bld cargo test --locked -p h3-map-client > /home/claude/briefs/join-t3a.log 2>&1; echo "client tests $?"
/home/claude/bin/bld cargo test --locked -p h3-map-view --lib > /home/claude/briefs/join-t3b.log 2>&1; echo "view lib $?"
/home/claude/bin/bld cargo build --locked --release -p h3-map-client -p h3-client > /home/claude/briefs/join-rel3.log 2>&1; echo "release $?"
