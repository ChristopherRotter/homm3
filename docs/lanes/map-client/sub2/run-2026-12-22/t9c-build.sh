. /home/claude/briefs/t9c-env.sh; cd clients
/home/claude/bin/bld cargo build --locked --release -p h3-map-client 2>&1 | tail -20; echo "build ${PIPESTATUS[0]}"
