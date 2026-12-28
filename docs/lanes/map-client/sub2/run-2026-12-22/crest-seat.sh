#!/bin/bash
cd /home/claude/wt-crest/clients
rm -rf out/play-seat
PLAY_LIMIT=900 /home/claude/bin/bld /home/claude/bin/play python3 capture/h3play.py run /home/claude/briefs/crest-seat.window.txt --map /tmp/crest-castle-events.gz --out out/play-seat > /home/claude/briefs/crest-play-3.log 2>&1; echo "== seat $?"
grep -E "view:|End Turn|read back|headless|replay:" out/play-seat/play.txt | cut -c1-200
