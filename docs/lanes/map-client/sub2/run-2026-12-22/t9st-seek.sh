cd /home/claude/homm3/clients
run() { echo "== $1"; SEEK="$2" ROWS="$3" timeout "${4:-250}" target/release/h3-map-view thieves map/town/kept/thieves-$1.toml --out /tmp/t9st-$1.png 2>&1 | cut -c1-${5:-2200}; }
run tavern-3 3,1,2 "2:0,1,2;3:0,1,1;4:0,1,1"
run tavern-4 3,2,0 "2:0,2,1;3:0,1,1;4:0,1,1"
run den-four 3,0,1,0 "2:0,3,1,2;3:0,1,1,1;4:0,1,1,1"
run den-eight 3,1,1,1,0,2,2,0 ""
( unset SEEK ROWS; for i in tavern-1 tavern-2 map-tavern; do echo "== $i"; timeout 60 target/release/h3-map-view thieves map/town/kept/thieves-$i.toml --out /tmp/t9st-$i.png 2>&1 | cut -c1-2200; done )
