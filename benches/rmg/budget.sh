#!/usr/bin/env bash
# The objective generator's budget (E30 decision 6: a whole run within twice the original's), in
# instructions, per map size and levels. T2e sets the presets' work from it.
#
#   benches/rmg/budget.sh [--maps 2] [--seed 1] [--water normal] [--sizes "s m l xl"]
#                         [--levels "1 2"] [--preset sod:default] [--tries N]
#
# For each size and levels it runs `h3 rmg bench` under callgrind, as `cargo xtask bench-check`
# runs the workloads (counted inside `h3_cli::rmg::bench::generation` alone): the original's
# generator, the preset, and the preset with no work, on the same settings and seeds, so on the
# same templates and players. The instructions do not depend on the machine's load.
#
# Columns, in millions of instructions a map: the original's; the preset's; without work, the tries'
# fixed cost (steps 1 to 6 for each); the preset's over the original's; the work it was given; and
# the work at which a run takes twice the original's, on the straight line through the two
# measurements (- while the work changes nothing, as with the layout's stub).
#
# It takes the release binary as built (`cargo build --release -p h3-cli`). valgrind is Linux's.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
maps=2 seed=1 water=normal sizes="s m l xl" levels="1 2" preset=sod:default tries=()
while [ $# -gt 0 ]; do
    value="${2:?$1 needs a value}"
    case "$1" in
        --maps) maps="$value" ;;
        --seed) seed="$value" ;;
        --water) water="$value" ;;
        --sizes) sizes="$value" ;;
        --levels) levels="$value" ;;
        --preset) preset="$value" ;;
        --tries) tries=(--tries "$value") ;;
        *) echo "unknown option $1" >&2; exit 2 ;;
    esac
    shift 2
done
target="${CARGO_TARGET_DIR:-$root/target}"
h3="$target/release/h3"
[ -x "$h3" ] || { echo "$h3 is not built: cargo build --release -p h3-cli" >&2; exit 1; }
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
cd "$root"

# The instructions of one run with the options given.
count() {
    if ! valgrind --tool=callgrind --callgrind-out-file="$scratch/out" \
        --toggle-collect=h3_cli::rmg::bench::generation \
        "$h3" rmg bench --maps "$maps" --seed "$seed" --water "$water" "$@" \
        > "$scratch/stdout" 2> "$scratch/stderr"; then
        grep '^error' "$scratch/stderr" >&2 || tail -n 3 "$scratch/stderr" >&2
        return 1
    fi
    sed -n 's/^summary: *//p' "$scratch/out"
}

echo "$maps maps each from seed $seed, water $water, \`$preset\` ${tries[*]}"
echo
echo "| size, levels | original | objective | without work | ratio | without work | work | work at ratio 2 |"
echo "|---|---:|---:|---:|---:|---:|---:|---:|"
for size in $sizes; do
    for level in $levels; do
        map=(--size "$size" --levels "$level")
        original="$(count "${map[@]}")"
        # The work the preset gives this size, from the provenance of a map by it.
        "$h3" rmg generate --out "$scratch/map.h3m" --seed "$seed" --water "$water" \
            "${map[@]}" --preset "$preset" "${tries[@]}" > "$scratch/provenance"
        work="$(sed -n 's/^objectives: .* --work \([0-9]*\) .*/\1/p' "$scratch/provenance")"
        objective="$(count "${map[@]}" --preset "$preset" "${tries[@]}")"
        idle="$(count "${map[@]}" --preset "$preset" "${tries[@]}" --work 0)"
        awk -v name="${size^^}, $level" -v maps="$maps" -v o="$original" -v p="$objective" \
            -v i="$idle" -v w="$work" 'BEGIN {
                m = 1e6 * maps
                at = p > i * 1.001 ? sprintf("%d", w * (2 * o - i) / (p - i)) : "-"
                printf "| %s | %.0f | %.0f | %.0f | %.2f | %.2f | %d | %s |\n",
                    name, o / m, p / m, i / m, p / o, i / o, w, at
            }'
    done
done
