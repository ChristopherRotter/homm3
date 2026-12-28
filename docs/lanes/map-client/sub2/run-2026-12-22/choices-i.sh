cd /home/claude/homm3/clients
for f in crates/h3-map-view/tests/*.rs; do t=$(basename $f .rs)
  cargo test --locked -p h3-map-view --test $t 2>&1 | grep -E "^test result|FAILED|panicked|^error" | sed "s/^/$t: /"
  rm -f target/debug/deps/$t-????????????????
done
echo IDONE
