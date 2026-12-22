. /home/claude/briefs/t9c-env.sh; cd clients
V=target/release/h3-map-view; mkdir -p out/t9c
mk() { $V situation map/town/situations/$1.toml --out out/t9c/$1.h3m && gzip -kfn out/t9c/$1.h3m && mv out/t9c/$1.h3m.gz out/t9c/$1.gz.h3m; }
play() { mk $2; echo "== $1 $(date +%H:%M)"; /home/claude/bin/bld /home/claude/bin/play timeout 900 python3 capture/h3play.py run map/games/$1.window.txt --map out/t9c/$2.gz.h3m --out out/t9c/$1 > out/t9c/$1.log 2>&1; echo "exit $?"; tail -3 out/t9c/$1.log | cut -c1-300; grep -i "exact\|differ\|refused" out/t9c/$1/play.txt | tail -4 | cut -c1-300; }
play town-gate inferno-gates
play town-university conflux-play
play town-dialogs castle-upgrade
echo done-play
