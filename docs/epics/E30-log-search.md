# E30 — log: the search and the equal starts in the engine (increment 3, T3b)

## T3b — the better search ported (2026-12-22, increment 3)

- **Built** (decision 16; the research: `E30-log-optimisers.md`), each on top of the one before:
  - **`placement/embed.rs`** in place of `connect.rs`: the four starts, an annealing over the zones' discs and the
    connections' crossings, no cell cut. Integers; an acceptance by the audited logarithm of `chance.rs`.
  - **A level at a time:** `Probe` has `above` (level 0 alone) and `below` (level 1 under the level 0 of the last
    whole map) beside `draw`; `probe.rs`'s `StepTwo` keeps the state between the levels in a `Half`.
    `placement/drawn.rs` tallies a level by itself (`Surface`, `Part`), `placement/search.rs` descends on level 0,
    then on level 1. No move of the drawn descent changes the sizes' factor any more; the annealing's do.
  - **Soft misses:** a connection's lack of common cells counts `(1 - common / safe)²` in the model too
    (`estimate.rs`'s `doubt`), safe 12 on one level and 150 cells of common ground across.
  - **Prices in instructions:** every part of the work is charged in units of 110 instructions, as measured (below).
  - **RMG-AIM-013, equal starts:** `LayoutObjective::Starts`, `starts.rs`, weight 1 in `sod:default`.
- **Gone:** `connect.rs`, the lab's `LabProbe` and `LabHalf` (the lab draws its maps with the engine's `StepTwo`; its
  variants give the same maps as before on 66 and 85 cases). The lab itself stays.
- **`RMG_OBJECTIVE_VERSION`** is T3a's 2; `RMG_GENERATOR_VERSION` stays 2, the original's maps did not move.

### Acceptance

`lab --players 2 --work 0.5 --tries 1 --variants port` (592 cases) and `--every 3` in place of `--players 2` (215 cases of
all counts); `--tune fair=0` leaves the equal starts out, as the lab's `drawn` does. The cost is always that of the other
objectives. Before the merge of the repair:

| step | 592, two players (one / two levels) | 215, all counts |
|---|---|---|
| the reviewed search | 6.06 (5.31 / 6.88) | 6.01 |
| + the starts by `embed` | 5.75 (5.27 / 6.28) | 5.77 |
| + a level at a time, no factor moves | 5.61 (5.25 / 6.00) | 5.73 |
| + the drawn maps' prices as measured | 5.57 (5.13 / 6.05) | 5.63 |
| + soft misses | 5.41 (4.99 / 5.87) | 5.57 |
| + every price as measured | **5.28 (4.98 / 5.61)** | **5.39 (5.08 / 5.72)** |
| the same, two runs of other seeds | 5.36, 5.36 (5.77, 5.74 on two levels) | 5.44, 5.43 |
| the lab's `drawn`, two runs | 5.28, 5.30 (5.60, 5.64 on two levels) | 5.45, 5.43 |

Map by map the engine less the lab is −0.01 ± 0.07, +0.05 ± 0.06 and +0.05 ± 0.07 on the 592. The task asked for 5.3 on two
levels; neither the engine nor the lab has it on these cases, the lab's 5.3 was measured on every second one after step 2.

**With the repair on the result** (T3a merged), the whole chain:

| | maps | cost | one level | two levels | without the sea | maps with a teleport % | teleports | size | worst size | spread | levels | no zone | sea |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 592, the lab's `drawn+all` | 592 | 3.31 | 2.93 | 3.74 | 2.8 | 14 | 1.4 | 1.6 | 4.1 | 14.7 | 13.0 | 4.6 | 13.6 |
| 592, the engine, starts' weight 0 | 592 | 3.39 | 2.96 | 3.85 | 2.9 | 15 | 1.6 | 1.6 | 4.1 | 14.3 | 13.1 | 4.5 | 14.5 |
| **592, the engine** | 592 | **3.45** | 3.00 | 3.95 | 2.9 | 16 | 1.6 | 1.6 | 4.2 | 14.5 | 14.2 | 4.4 | 14.6 |
| other seeds: the lab | 592 | 3.38 | 3.02 | 3.78 | 2.8 | 14 | 1.5 | 1.5 | 3.9 | 14.7 | 13.1 | 4.4 | 14.8 |
| other seeds: weight 0 | 592 | 3.45 | 2.96 | 3.99 | 2.9 | 16 | 1.6 | 1.6 | 4.4 | 14.4 | 13.4 | 4.8 | 14.4 |
| other seeds: the engine | 591 | 3.54 | 3.11 | 4.01 | 3.0 | 17 | 1.7 | 1.6 | 4.3 | 14.6 | 13.8 | 4.7 | 15.1 |
| 215, the lab's `drawn+all` | 215 | 3.24 | 2.72 | 3.80 | 2.8 | 12 | 1.0 | 1.5 | 3.8 | 15.0 | 14.0 | 4.9 | 13.2 |
| 215, the engine, starts' weight 0 | 215 | 3.37 | 2.75 | 4.03 | 2.8 | 13 | 1.4 | 1.5 | 3.8 | 14.6 | 14.9 | 4.4 | 14.7 |
| **215, the engine** | 215 | **3.38** | 2.78 | 4.03 | 2.9 | 15 | 1.4 | 1.5 | 3.9 | 14.5 | 16.3 | 4.4 | 14.1 |

- **The engine is 0.07 behind the lab** (+0.07 ± 0.07 on both runs of the 592), all of it on two levels (+0.11 ± 0.09, +0.22 ±
  0.10). The lab pays too little for its draws: 2.5 site pairs a cell where 3.2 is what two levels cost. At
  `--tune cell=3.2` it has 3.38, and the engine is +0.01 ± 0.06 beside it.
- **What the search is worth after the repair:** the engine had 3.9 and 22 % of the maps with a teleport (T3a's record), and
  has 3.4 and 15.
- **By settings,** cost and maps with a teleport in %, the lab's `drawn+all` / the engine, both runs of the 592 together:

  | | one level | two levels |
  |---|---:|---:|
  | none | 1.8 (14) / 1.9 (16) | 2.5 (9) / 2.5 (10) |
  | normal | 3.6 (19) / 3.6 (18) | 3.5 (9) / 3.9 (10) |
  | islands | 3.4 (18) / 3.5 (21) | 5.2 (15) / 5.5 (20) |
  | S | 4.0 (18) / 4.0 (18) | 4.0 (3) / 4.3 (4) |
  | M | 2.2 (8) / 2.3 (9) | 3.5 (4) / 3.7 (6) |
  | L | 3.1 (21) / 3.1 (23) | 3.9 (24) / 4.1 (28) |
  | XL | 3.0 (25) / 3.2 (27) | 3.7 (29) / 3.9 (34) |

- **`base:strict-fixed`:** 3.4 on 296 cases (`objective --players 2 --every 2 --profile base:strict-fixed --only objective
  --work 0.5 --tries 1`, the starts counted in), none refused, no try lost; 5.8 before increment 3.
- **2 million random moves** (1 million of the walk, 1 million on a coarse grid, players' starts in both), every one
  compared with a fresh model, overflow checks and debug assertions on. Raise the two loops of `placement/model/tests.rs`.
- **Nothing hangs on what came before:** the probe's maps after other layouts, a level alone against the whole map, and the
  tries (`the_probe_draws_the_map_the_layout_gets`, `the_best_of_independent_tries_is_kept`), both profiles, every water.
@@PRICES@@
### Equal starts (RMG-AIM-013)

- **The definition,** settled on the map after step 6 (`starts.rs`; the catalog has it in full). Over the start zones that
  have a player, two spreads, each 1 − least / greatest, a whole each: the land for its demand, and the mean straight way
  from the zone's middle to those of the zones it is connected with. Nothing to measure with one player. The land is
  divided by the demand because four templates give their players unlike base sizes (Dragons, Gauntlet, South of Hell,
  Meeting in Muzgob). A start of 8XM8 has no connection: it counts for the land alone.
- **The original** has 18 to 44 % (`docs/rules/surveys/E30-baseline.md`, the column *starts*).
- **The search asks for the ways alone.** The land is the repair's work. Two rows with the repair, 592 / 215 cases, the
  score and what it adds to the others' cost, mean and standard error of the maps' differences:

  | the search looks at | weight | land | ways | score | the others' cost |
  |---|---:|---:|---:|---:|---:|
  | nothing | 0 | 4.4 / 4.6 | 15.5 / 16.6 | 9.9 / 10.5 | |
  | land and ways | 1/2 | 4.4 / 4.8 | 8.7 / 9.5 | 6.5 / 7.1 | +0.13 ± 0.06 / +0.09 ± 0.11 |
  | the ways | 1/2 | 4.3 / 4.6 | 9.0 / 10.7 | 6.6 / 7.6 | +0.01 ± 0.07 / −0.07 ± 0.11 |
  | **the ways** | **1** | 4.9 / 4.9 | 7.2 / 7.8 | **6.0 / 6.3** | +0.07 ± 0.06 / +0.01 ± 0.10 |
  | the same, other seeds | 1 | 4.5 / 4.6 | 7.4 / 8.5 | 5.9 / 6.6 | +0.08 ± 0.06 / +0.17 ± 0.12 |

  Weight 1 costs 0.08 on average over the four runs, under the 0.1 the task allows.
- **The search sees another map than the report.** The repair runs after it, so on the same layouts (a build without the
  repair beside this one, 592 cases) the land's spread falls from 11.6 to 4.9 % and the ways' rises from 4.6 to 7.2 %, the
  score from 8.1 to 6.0; on the 215 from 9.2 to 6.3 (land 13.1 to 4.9, ways 5.2 to 7.8). A single map's ways change by 4.1
  points on average, its land by 10 to 11. What the search wins on the ways is so partly lost; it is still half of what
  there is without the weight.
- **Before the repair was there** the weight stood on both halves, in the model and on the drawn maps; on the drawn maps
  alone it did less for more (score 7.1 for +0.18 against 5.4 for +0.16 at weight 1).

### Agent decisions (change freely)

- **The ways are measured on the plan whatever the levels:** a gate is one step, and the two zones lie one over the other.
- **A zone without land has no middle,** so no way leads to it.
- **The model has the starts too,** not only the drawn maps: see above.
- **A round of the descent gives each layout as many draws as there are levels, or none:** with fewer nothing could move.

### What this supersedes in `E30-log-optimisers.md`

- **"For the port", point 2 and step 5 (the soft misses are inside the noise) is wrong.** The lab's `drawn` with `--tune
  soft=0` has 5.66 for 5.28, +0.37 ± 0.06 on the 592; the ported search gained 0.16 from them. They were judged there on one
  run of 296 maps by the means, not map by map.
- **Point 3's prices** (2.5 and 3.5 site pairs a cell) are the lab's; the engine's are in `search.rs`.
- **Point 5:** `LabHalf` is `probe.rs`'s `Half`. "`LabProbe` and `LabHalf` stay" no longer holds.
- **`fair.rs`** measures the lab's variants only; the measure is RMG-AIM-013.

### Traps

- **Compare map by map,** not means: two runs of 592 maps differ by 0.1 where their pairs tell 0.05.
- **A price per cell is measured on the dear cases too** (8XM8, L, `strict-fixed`), or the budget is not kept there.
- **`Problem::starts` is emptied by `place`** when nobody weighs or bounds RMG-AIM-013: a test that sets up a `Problem` by hand
  decides it itself.
- **After a change of `cut.rs`** run the two walks long: their short form does not meet every tie.
- **On one spot two zones have the same cell each** (clamped into a corner, once in some 10 000 moves), so the cells' areas
  then sum to more than the map.

### Open

- **One try can still end without a map:** 1 of 1 614 (case 349 of `--salt 1`) was refused at step 6, `an object: Outside`
  (RMG-QUIRK-4's kind, the original's own refusal; it has one in 4 736). With one try the run then has none, and the caller
  takes another seed.
- **The ways after the repair:** a repair that keeps the middles, or a descent that judges repaired maps (`E30-log-optimisers.md`,
  "Where the repair sits"), would keep more of what the search finds.
- **`rmg/objective-xl`'s baseline** is set once, after T3a, T3b and T3c.
