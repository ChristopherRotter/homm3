. /home/claude/briefs/r6-env.sh
f() { grep -v "\.\.\. ok$\|Compiling\|Checking" | tail -$1; }
cargo check --locked --workspace --all-targets 2>&1 | f 60
cargo xtask check-arch 2>&1 | tail -4
cargo xtask check-stubs 2>&1 | tail -4
cargo xtask check-docs 2>&1 | tail -8
cargo xtask check-lane --cross-lane 2>&1 | tail -4
echo T4DONE
