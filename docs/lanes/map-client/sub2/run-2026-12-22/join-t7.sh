cd /home/claude/homm3/clients
/home/claude/bin/bld cargo clippy --locked --workspace --all-targets -- -D warnings > /home/claude/briefs/join-c7.log 2>&1; echo "clippy $?"
/home/claude/bin/bld cargo test --locked -p h3-map-client > /home/claude/briefs/join-t7a.log 2>&1; echo "client tests $?"
/home/claude/bin/bld cargo test --locked -p h3-map-view > /home/claude/briefs/join-t7b.log 2>&1; echo "view tests $?"
