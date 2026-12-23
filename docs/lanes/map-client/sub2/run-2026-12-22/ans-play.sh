#!/bin/bash
# usage: ans-play.sh <game> <situation> <humans or -> …triples
cd /home/claude/homm3/clients
L=/home/claude/briefs/ans-logs
while [ $# -ge 3 ]; do
  game=$1 sit=$2 humans=$3; shift 3
  target/release/h3-map-view situation map/town/situations/$sit.toml --out /tmp/$sit.h3m && gzip -c /tmp/$sit.h3m > /tmp/$sit.gz || { echo "== $game map failed"; continue; }
  rm -rf out/play-$game
  f=map/games/$game.window.txt; [ -f $f ] || f=/home/claude/briefs/$game.window.txt
  h=(); [ $humans = - ] || h=(--humans $humans)
  PLAY_LIMIT=900 /home/claude/bin/bld /home/claude/bin/play python3 capture/h3play.py run $f --map /tmp/$sit.gz "${h[@]}" --out out/play-$game > $L/play-$game.log 2>&1; echo "== $game $?: $(tail -1 $L/play-$game.log | cut -c1-200)"
done
echo PLAYDONE
