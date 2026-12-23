#!/usr/bin/env bash
# The objective generator's budget (E30 decision 6: a whole run within twice the original's), in
# instructions, per map size and levels. The rule is the ratio of the sums over the maps of a size: what
# someone who makes many of them waits for. The presets' work comes from it.
#
# Twice what: the original's cost before step 13's fill was made cheap (E30 decision 20, RMG-Q7;
# docs/epics/E30-log-fill.md), the fixed numbers in `before` below. The ratio to what the original
# costs today stands beside it and judges nothing.
#
#   benches/rmg/budget.sh [--maps N] [--seed 1] [--waters "none normal islands"]
#                         [--sizes "s m l xl"] [--levels "1 2"] [--packs-dir packs]
#                         [--preset sod:default] [--tries N] [--work N] [--attempts N]
#                         [--redraws N] [--recounts N] [--fit "1 2"]
#                         [--target 1.9] [--each] [--template NAME] [-- options of the bench]
#
# For each size and levels it takes, for each water, the first `--maps` seeds from `--seed` on that the
# original makes a map of (15 on S, 9 on M, 7 on L, 6 on XL if not told; with `--template` only of that
# template), and runs `h3 rmg bench` under callgrind twice for each, side by side: the original's
# generator and the preset (`--tries`, `--work`, `--attempts`, `--redraws` and `--recounts` over it), on
# the same settings and seed, so on the same template and players. What follows `--` goes to both, such as
# `--profile base:strict-fixed` or `--players 2`. It counts as `cargo xtask bench-check` does, inside
# `h3_cli::rmg::bench::generation` alone. The instructions do not depend on the machine's load.
#
# Columns, in millions of instructions a map, means: the original's whole run before the fill and
# today; the objective generator's; its search; one try's steps 2 to 6; the rest, nearly all of it steps
# 7 to 15 of every map made and the recounts; the search's instructions per site pair. Then the ratio of
# the whole runs, of the sums: to the original's before (**over**: above 2, and the script ends with 1)
# and to today's; the worst map's to today's (one whose original is cheap, for the sea it leaves: our map
# has more land to fill). Then for each number of tries in `--fit` the work at which the sums stand at
# `--target`, twice less five per cent of room: (target x before - rest - tries x a try) / a pair (0: none
# is left). That is meant for `--redraws 0 --recounts 0`: what is tried on a layout has a budget of its
# own (E30 increment 6).
# `--each` prints a line per map too.
#
# The fixed numbers are the means of the sample above alone. With other seeds, waters, packs, a template
# or options after `--` nothing is judged: those columns are empty, and the work is fitted to today's.
#
# It takes the release binary as built (`cargo build --release -p h3-cli`). valgrind is Linux's.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
maps= seed=1 waters="none normal islands" sizes="s m l xl" levels="1 2" preset=sod:default
packs="$root/packs" fit="1 2" target=1.9 each=0 above=0 over=() both=() template=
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
# The original's whole run before the fill, millions of instructions a map: the means over the sample.
declare -A before=(
    [s,1]=242 [s,2]=396 [m,1]=1244 [m,2]=1587 [l,1]=2984 [l,2]=4315 [xl,1]=5846 [xl,2]=8260
)
declare -A sample=([s]=15 [m]=9 [l]=7 [xl]=6)
known=0
[ "$maps $seed $waters $packs $template ${#both[@]}" = " 1 none normal islands $root/packs  0" ] && known=1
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

# `seeds number options…`: the first so many seeds the original makes a map of, by the template asked for.
seeds() {
    local k="$seed" found=0 drawn of="$1"
    shift
    while [ "$found" -lt "$of" ] && [ "$k" -lt $((seed + 1000)) ]; do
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

echo "${maps:-15, 9, 7, 6} maps each of the waters $waters from seed $seed, \`$preset\` ${over[*]}"
echo
printf '| size, levels | maps | original before | today | objective | search | a try | rest | a pair | ratio to before | today | worst map |'
for t in $fit; do printf ' work, %s tries |' "$t"; done
printf '\n|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|'
for t in $fit; do printf -- '---:|'; done
echo
for size in $sizes; do
    for level in $levels; do
        : > "$scratch/maps"
        for water in $waters; do
            map=(--size "$size" --levels "$level" --water "$water" ${both[@]+"${both[@]}"})
            for k in $(seeds "${maps:-${sample[$size]}}" "${map[@]}"); do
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
        old=0
        [ "$known" = 1 ] && old="${before[$size,$level]}"
        awk -v old="$old" -v name="${size^^}, $level" -v fit="$fit" -v target="$target" -v each="$each" '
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
                to = (old > 0 ? P / k / old : 0)
                printf "| %s | %d | %s | %.0f | %.0f | %.0f | %.0f | %.0f | %.0f | %s | %.2f | %.2f |",
                    name, n, (old > 0 ? old : "–"), O / k, P / k, S / k, X / k, R / k,
                    (W > 0 ? S / W : 0),
                    (old > 0 ? sprintf("%.2f%s", to, (to > 2 ? " **over**" : "")) : "–"), P / O, worst
                m = split(fit, tried, " ")
                for (i = 1; i <= m; i++) {
                    left = target * (old > 0 ? old * k : O) - R - tried[i] * X
                    printf " %d |", (W > 0 && left > 0 ? left * W / S / n : 0)
                }
                printf "\n"
                exit (to > 2)
            }' "$scratch/maps" || above=1
    done
done
exit "$above"
