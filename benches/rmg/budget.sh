#!/usr/bin/env bash
# The objective generator's budget (E30 decision 6: a whole run within twice the original's), in
# instructions, per map size and levels. The rule is the ratio of the sums over the maps of a size: what
# someone who makes many of them waits for. The presets' work comes from it.
#
#   benches/rmg/budget.sh [--maps 3] [--seed 1] [--waters "none normal islands"]
#                         [--sizes "s m l xl"] [--levels "1 2"] [--packs-dir packs]
#                         [--preset sod:default] [--tries N] [--work N] [--attempts N]
#                         [--redraws N] [--recounts N] [--fit "1 2"]
#                         [--target 1.9] [--each] [--template NAME] [-- options of the bench]
#
# For each size and levels it takes, for each water, the first `--maps` seeds from `--seed` on that the
# original makes a map of (with `--template` only of that template), and runs `h3 rmg bench` under
# callgrind twice for each, side by side: the original's generator and the preset (`--tries`,
# `--work`, `--attempts`, `--redraws` and `--recounts` over it), on the same settings and seed, so on
# the same template and players. What follows `--` goes to both, such as `--profile base:strict-fixed`
# or `--players 2`. It counts as `cargo xtask bench-check` does, inside `h3_cli::rmg::bench::generation`
# alone. The instructions do not depend on the machine's load.
#
# Columns, in millions of instructions a map, means: the original's whole run; the objective
# generator's; its search; steps 2 to 6 once; the rest, nearly all of it steps 7 to 15 of every map
# made and the recounts; the search's instructions per site pair. Then the ratio of the whole runs: of the sums, and the worst
# map's (one whose original is cheap, for the sea it leaves: our map has more land to fill). Then for
# each number of tries in `--fit` the work at which the sums stand at `--target`, twice less five per
# cent of room: (target x original - rest - tries x a try) / a pair (0: none is left). That is meant for
# `--redraws 0 --recounts 0`: what is tried on a layout has a budget of its own (E30 increment 6).
# `--each` prints a line per map too.
#
# It takes the release binary as built (`cargo build --release -p h3-cli`). valgrind is Linux's.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
maps=3 seed=1 waters="none normal islands" sizes="s m l xl" levels="1 2" preset=sod:default
packs="$root/packs" fit="1 2" target=1.9 each=0 over=() both=() template=
while [ $# -gt 0 ]; do
    if [ "$1" = --each ]; then
        each=1
        shift
        continue
    fi
    if [ "$1" = -- ]; then
        shift
        both=("$@")
        break
    fi
    value="${2:?$1 needs a value}"
    case "$1" in
        --maps) maps="$value" ;;
        --seed) seed="$value" ;;
        --waters) waters="$value" ;;
        --sizes) sizes="$value" ;;
        --levels) levels="$value" ;;
        --packs-dir) packs="$value" ;;
        --preset) preset="$value" ;;
        --tries | --work | --attempts | --redraws | --recounts) over+=("$1" "$value") ;;
        --fit) fit="$value" ;;
        --target) target="$value" ;;
        --template) template="$value" ;;
        *) echo "unknown option $1" >&2; exit 2 ;;
    esac
    shift 2
done
h3="${CARGO_TARGET_DIR:-$root/target}/release/h3"
[ -x "$h3" ] || { echo "$h3 is not built: cargo build --release -p h3-cli" >&2; exit 1; }
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT

# `count name options…`: the bench's one map, its callgrind profile in $scratch/name.
count() {
    local name="$1"
    shift
    valgrind --tool=callgrind --callgrind-out-file="$scratch/$name" \
        --toggle-collect=h3_cli::rmg::bench::generation \
        "$h3" rmg bench --packs-dir "$packs" --maps 1 "$@" \
        > "$scratch/$name.txt" 2> "$scratch/$name.err" && return
    grep '^error' "$scratch/$name.err" >&2 || tail -n 3 "$scratch/$name.err" >&2
    return 1
}

# `seeds options…`: the first `--maps` seeds the original makes a map of, by the template asked for.
seeds() {
    local k="$seed" found=0 drawn
    while [ "$found" -lt "$maps" ] && [ "$k" -lt $((seed + 1000)) ]; do
        if drawn="$("$h3" rmg bench --packs-dir "$packs" --maps 1 --seed "$k" "$@" 2> /dev/null)"; then
            if [ -z "$template" ] || [[ "$drawn" == "seed $k: $template ("* ]]; then
                echo "$k"
                found=$((found + 1))
            fi
        fi
        k=$((k + 1))
    done
}

# `part file function`: the instructions inside a function and what it calls.
part() {
    callgrind_annotate --inclusive=yes --threshold=100 "$1" 2> /dev/null |
        awk -v f="$2" 'index($0, f) { gsub(",", "", $1); print $1; exit }'
}

echo "$maps maps each of the waters $waters from seed $seed, \`$preset\` ${over[*]}"
echo
printf '| size, levels | maps | original | objective | search | a try | rest | a pair | ratio | worst map |'
for t in $fit; do printf ' work, %s tries |' "$t"; done
printf '\n|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|'
for t in $fit; do printf -- '---:|'; done
echo
for size in $sizes; do
    for level in $levels; do
        : > "$scratch/maps"
        for water in $waters; do
            map=(--size "$size" --levels "$level" --water "$water" ${both[@]+"${both[@]}"})
            for k in $(seeds "${map[@]}"); do
                theirs=("${map[@]}" --seed "$k")
                own=("${theirs[@]}" --preset "$preset" ${over[@]+"${over[@]}"})
                count original "${theirs[@]}" & original=$!
                count objective "${own[@]}" & objective=$!
                wait "$original"
                wait "$objective"
                # The work, tries and redraws the preset gives this size, from the map's provenance.
                "$h3" rmg generate --packs-dir "$packs" --out "$scratch/map.h3m" "${own[@]}" \
                    > "$scratch/provenance"
                given="$(sed -n 's/^objectives: .* --work \([0-9]*\) --tries \([0-9]*\) .* --redraws \([0-9]*\).*/\1 \2 \3/p' \
                    "$scratch/provenance")"
                o="$(sed -n 's/^summary: *//p' "$scratch/original")"
                p="$(sed -n 's/^summary: *//p' "$scratch/objective")"
                search="$(part "$scratch/objective" h3_rmg::placement::place)"
                layouts="$(part "$scratch/objective" '::to_step_3')"
                steps="$(part "$scratch/objective" '::to_step_6')"
                # Some templates' names have a line break.
                name="$(tr '\n' ' ' < "$scratch/objective.txt" |
                    sed -n 's/^seed \([0-9]*\): \(.*\), [0-9.]* ms, cost \([0-9.]* %\).*/\2, seed \1, cost \3/p')"
                echo "$given $o $p $search $layouts $steps $water, $name" >> "$scratch/maps"
            done
        done
        awk -v name="${size^^}, $level" -v fit="$fit" -v target="$target" -v each="$each" '
            {
                work = $1; tries = $2; o = $4; p = $5; s = $6; x = $7 / tries + $8 / (tries + $3)
                rest = p - s - $7 - $8
                n++; O += o; P += p; S += s; X += x; R += rest; W += work; ratio = p / o
                if (ratio > worst) worst = ratio
                if (each) {
                    line = $0
                    for (i = 1; i <= 8; i++) sub(/^[0-9]+ /, "", line)
                    printf "  %s: original %.0f, objective %.0f (search %.0f, a try %.0f, rest %.0f), ratio %.2f\n",
                        line, o / 1e6, p / 1e6, s / 1e6, x / 1e6, rest / 1e6, ratio > "/dev/stderr"
                }
            }
            END {
                k = 1e6 * n
                printf "| %s | %d | %.0f | %.0f | %.0f | %.0f | %.0f | %.0f | %.2f | %.2f |",
                    name, n, O / k, P / k, S / k, X / k, R / k, (W > 0 ? S / W : 0), P / O, worst
                m = split(fit, tried, " ")
                for (i = 1; i <= m; i++) {
                    left = target * O - R - tried[i] * X
                    printf " %d |", (W > 0 && left > 0 ? left * W / S / n : 0)
                }
                printf "\n"
            }' "$scratch/maps"
    done
done
