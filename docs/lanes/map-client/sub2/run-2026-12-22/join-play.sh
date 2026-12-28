#!/bin/bash
# the town games on the release build, one after another; logs join-logs/<game>.log, a line each here
cd /home/claude/homm3/clients; L=/home/claude/briefs/join-logs; mkdir -p $L
one() {
  local g=$1 sit=$2; shift 2
  target/release/h3-map-view situation map/town/situations/$sit.toml --out /tmp/$sit.h3m > $L/$g.sit 2>&1 && gzip -c /tmp/$sit.h3m > /tmp/$sit.gz || { echo "== $g map failed"; return; }
  rm -rf out/join-$g
  PLAY_LIMIT=1500 /home/claude/bin/play python3 capture/h3play.py run map/games/$g.window.txt --map /tmp/$sit.gz "$@" --out out/join-$g > $L/$g.log 2>&1
  echo "== $g exit $?: $(grep -ho 'replay:.*' $L/$g.log out/join-$g/play.txt 2>/dev/null | head -1 | sed 's/.*(/(/') | $(grep -h 'read back' out/join-$g/play.txt | sed 's/ frames exact.*//;s/.*read back: //' | tr '\n' ' ')| amiss $(grep -cE 'refused|did not open|not opened|not laid out|not drawn|not decoded|in no archive|not closed|before the view began it' out/join-$g/play.txt)"
}
games() {
while read -r g sit args; do [ -n "$g" ] && { [ $# = 0 ] || [[ " $* " == *" $g "* ]]; } && one $g $sit $args; done <<'G'
town-afar ally-afar-play
town-allies allies-play --humans 0,1
town-ally-garrison ally-garrison-play --humans 0,1
town-ally ally-play
town-bars castle-bars
town-book castle-book
town-build-visit build-visit-play
town-build castle-hall
town-dialogs castle-upgrade
town-events-seat castle-events
town-events castle-events --humans 0
town-fort-hire castle-mixed
town-fort castle-hall
town-gate inferno-gates
town-guild stronghold-market
town-heroes castle-pair
town-hire castle-mixed
town-horde castle-horde
town-levels levels-play
town-list-three list-three
town-market dungeon-market
town-portal dungeon-portal
town-ship ship-play
town-shipyard castle-shipyard
town-smith castle-smith
town-tavern castle-tavern
town-thieves den-four --humans 0
town-transformer necropolis-transformer
town-university conflux-play
town-visit visit-play
town-windows castle-mixed
town-game game-play
G
}
games "$@"
echo PLAYDONE
