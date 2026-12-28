cd /home/claude/homm3/clients/out/choices/seek
H=/home/claude/homm3/target/debug
for s in $(seq $1 $2); do
  for shots in 2 3; do
    { echo "0 move 0 5,4,0"; echo "0 battle shoot 1 100"; for k in $(seq 2 $shots); do echo "1 battle defend"; echo "0 battle shoot 1 100"; done; } > s$1.txt
    $H/h3 adventure run --map map.h3m --packs-dir /home/claude/homm3/packs --script s$1.txt --record s$1.toml --seed $s >/dev/null 2>&1 || continue
    $H/h3-server record s$1.toml --packs-dir /home/claude/homm3/packs --root . --out . >/dev/null 2>&1
    o=$(grep -o '"LevelUpOpened[^}]*}' s$1.player-0.jsonl | head -1)
    [ -n "$o" ] && { echo "$s $shots $o"; break; }
  done
done
