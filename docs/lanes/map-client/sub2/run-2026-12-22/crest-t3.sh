#!/bin/bash
cd /home/claude/wt-crest/clients
/home/claude/bin/bld cargo build --locked --release -p h3-map-client; echo "== release $?"
/home/claude/briefs/crest-play.sh
