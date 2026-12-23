#!/bin/bash
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
B=/home/claude/bin/bld
cd /home/claude/wt-ally/clients
$B cargo clippy --locked --all-targets -p h3-map-view -p h3-map-client -- -D warnings; echo "== clippy $?"
$B cargo build --release --locked -p h3-map-client; echo "== release $?"
$B bash /home/claude/briefs/ally-record.sh; echo "== record $?"
echo TDONE
