#!/bin/bash
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
B=/home/claude/bin/bld
cd /home/claude/wt-ally/clients
$B cargo test --locked -p h3-map-view --test hero --test tavern --test town_played; echo "== view $?"
$B cargo build --release --locked -p h3-map-client; echo "== release $?"
$B bash /home/claude/briefs/ally-draw.sh ally-hero ally-garrison hero-screen; echo "== draw $?"
echo TDONE
