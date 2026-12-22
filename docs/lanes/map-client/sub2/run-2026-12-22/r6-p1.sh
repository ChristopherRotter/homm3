cd /home/claude/wt-r6/clients
V=target/release/h3-map-view; mkdir -p out/r6
mk() { $V situation map/town/situations/$1.toml --out out/r6/$1.h3m && gzip -kfn out/r6/$1.h3m && mv out/r6/$1.h3m.gz out/r6/$1.gz.h3m; }
mk castle-upgrade; mk castle-events
play() { echo "== $1"; timeout 900 python3 capture/h3play.py run map/games/$1.window.txt --map out/r6/$2.gz.h3m --out out/r6/$1$4 $3 > out/r6/$1.log 2>&1; echo "exit $?"; tail -4 out/r6/$1.log | cut -c1-300; grep -i "exact\|differ\|refused\|frames" out/r6/$1$4/play.txt | tail -4 | cut -c1-300; }
play town-dialogs castle-upgrade
play town-events castle-events "--humans 0"
play town-events-seat castle-events
echo "== drawn"; cd capture
python3 -c "import h3map,sys; print(h3map.drawn_town_sequences(h3map.CLIENTS / 'out/drawn/town-frames', None, False))" > ../out/r6/drawn.log 2>&1; grep -c "exact, same\|exact.*same" ../out/r6/drawn.log; grep -v "exact.*same" ../out/r6/drawn.log | tail -8 | cut -c1-250
echo "== played"
python3 -c "import h3map,sys; print(h3map.played_town_sequences(h3map.CLIENTS / 'out/played/town-frames', None))" > ../out/r6/played.log 2>&1; tail -3 ../out/r6/played.log | cut -c1-250; grep -c exact ../out/r6/played.log
echo P1DONE
