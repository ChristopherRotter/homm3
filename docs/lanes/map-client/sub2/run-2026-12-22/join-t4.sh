cd /home/claude/homm3/clients
/home/claude/bin/bld cargo clippy --locked --all-targets -p h3-map-view -p h3-map-client -p h3-client -- -D warnings > /home/claude/briefs/join-c3.log 2>&1; echo "clippy $?"
/home/claude/bin/bld cargo test --locked -p h3-map-view --lib sequence > /home/claude/briefs/join-t4b.log 2>&1; echo "view sequence $?"
/home/claude/bin/bld cargo build --locked --release -p h3-map-client -p h3-client > /home/claude/briefs/join-rel3.log 2>&1; echo "release $?"
(cd ..; /home/claude/bin/bld cargo build --locked -p h3-server --bin h3-server > /home/claude/briefs/join-srv.log 2>&1; echo "server $?")
KEEP=1 PLAY_LIMIT=900 /home/claude/bin/bld /home/claude/bin/play map/games/choice.online.window.sh > /home/claude/briefs/join-ch.log 2>&1; echo "choice online $?"
/home/claude/bin/bld /home/claude/briefs/join-play.sh
