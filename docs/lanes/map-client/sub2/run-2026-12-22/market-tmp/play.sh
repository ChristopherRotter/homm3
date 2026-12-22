#!/usr/bin/env bash
cd /home/claude/homm3/clients
python3 capture/h3play.py run map/games/town-market.window.txt --map /tmp/mk-dungeon.gz > /home/claude/briefs/market-play1.log 2>&1; echo "exit $?" >> /home/claude/briefs/market-play1.log
python3 capture/h3play.py run map/games/town-guild.window.txt --map /tmp/mk-stronghold.gz > /home/claude/briefs/market-play2.log 2>&1; echo "exit $?" >> /home/claude/briefs/market-play2.log
