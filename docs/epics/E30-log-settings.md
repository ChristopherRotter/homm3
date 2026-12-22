# E30 — log: the settings and the tries (T2b), the budget and the census (T2e)

## T2b — the settings and the tries (2026-12-22, increment 2)

- **Built:** an objective map can be asked for, configured, made in several tries and reported; only
  the layout is a stub (RMG-STUB-5).
  - **Selection** (ADR-0032 point 1): `Settings::generator: Generator`, `Original` from
    `resolve_random`, or `Objective(Objectives)`. `Choices` is unchanged and nobody outside the lane
    writes a `Settings` literal, so no other lane's file moved.
  - **One path** (point 2): `generate` picks the generator for step 1 only. `Frame::to_step_6` takes
    zones laid out through steps 2 to 6 for both and leaves a `Laid`; steps 7 to 15 go on from it as
    before. `layout.rs` shares the town types' draw (`zone_generator`) and the terrains' (`terrains`).
  - **The tries** (`tries.rs`, points 3 and 5): the town types drawn once, then per try the original's
    stream set back to that state, a layout, the terrains, steps 2 to 6, the measure. The best try's
    whole state is kept (map, objects, stream), so nothing runs twice. Try k's `Rng` is seeded by the
    k-th draw of `StreamId::MAP_LAYOUT`'s stream of the map's seed.
  - **The cost and the report** (points 7 and 9): `Objectives::cost`, `missed` and `report` are the one
    definition; `GeneratedMap::report: Option<LayoutReport>` holds the kept try's measure, cost, number,
    the tries lost and each missed bound with its score.
  - **The presets** (point 7): `packs/sod/rmg-presets.toml` (`sod:default`) and the synthetic pack's,
    parsed by `h3_pack_rmg::{parse_presets, presets}` (the format in `presets.rs`' head), resolved by
    `h3_rmg::Preset::objectives(size, two_levels)`.
  - **The probe** (`probe.rs`; the coordinator's addition, from T3a's finding that step 2's cells
    already hold a layout's outcome): `place` takes a `Probe` it may call as often as it likes, a
    layout in, `Drawn { cells, zones }` out, none where a step refuses it. Inside, on a copy of the
    original's stream and in buffers of its own: step 1's end, `partition`, then step 3's boxes,
    centroids and coasts without the painter (`terrain::shapes`, split from `paint` as `e30/optimisers`
    split it). It reports nothing and advances nothing.
  - **The sea** (RMG-AIM-012, merged from `e30/sea` at a6c4a3737): each try is measured against
    `Objectives::sea_target`; `sod:default` weighs it 1 until T2a proposes a weight.
  - **The trace:** `Trace::try_begins(number, layout, probe)` before a try's steps,
    `Trace::try_kept(&report)` before step 7. With `stop_after` 1 to 5 the run ends in its first try,
    with 6 once a try is kept, so the census can take the kept report at step 6's price.
- **The settings' checks:** `Objectives::check`, called by `Settings::check`: weights at most
  `MAX_WEIGHT` 1 000 and one above 0, bounds and the sea's targets at most 10 000, the work at most
  `MAX_WORK` 1 000 000 000 site pairs, 1 to `MAX_TRIES` 16 tries. A named template the settings do not
  keep is `GenerateError::TemplateNotKept`.
- **Agent decisions** (change freely):
  - **The template's index lives in `Objectives`** (`template: Option<u16>`): it is the objective
    generator's alone (decision 12), and there the provenance names it with the rest. A preset leaves
    it empty.
  - **A configuration without any weight is refused,** bounds or not: its cost would measure nothing.
  - **The cost's unit is a hundred-millionth** (`COST_WHOLE`), taken from the measures' exact ratios,
    not from the rounded scores.
  - **The excess is the plain sum** of the scores above their bounds, no weights in it. A bound holds
    for an objective without a weight too, and is met where there is nothing to measure.
  - **An error after step 6 ends the run,** though another try might have passed: point 3's "nothing
    runs twice".
  - **The defaults per size** are half of the lab's `ORIGINAL_MS` × `PAIRS_PER_MS` (T1c's `--work 0.5
    --tries 4`): 1.1 to 34.45 million pairs. T2e tunes them.
  - **The presets' format is described in the parser,** not in `packs/README.md`, which is the battle
    lane's file: a row there is a cross-lane line for whoever next edits it.
  - **`Placement`, `Probe` and `Drawn` are public,** because `try_begins` hands them to the trace: the
    test holds the probe to the run through it, and the lab can use the same door.
- **Measured** (the stub's uniform positions, so only where T2d starts from; `cargo run --release -p
  h3-pack-rmg --example objective -- --every 8`): 81 maps made to the end, none refused, no try lost,
  mean cost 27.7 % (S 19.5 and 23.6, M 27.1 and 25.8, L 29.4 and 31.4, XL 34.4 and 31.1 on one level
  and on two). The original's is 13.1 by the lab's weights, without the sea.
- **Tests:** determinism, the tries' independence of their number, the best try by excess, cost and
  number, a bound that changes the choice, a missed one reported, a named template and its refusals,
  each refused setting, one try lost, all lost, stops, a game started on an objective map, 24 random
  configurations a run. **The probe** over 96 tries (S and M, both levels, no water, normal, islands,
  both profiles): its cells and zone generators are the run's after steps 2 and 3, and map and draws are
  the same with and without it; a layout step 2 or a coast refuses has none. `h3-rmg` is covered whole,
  lines and regions. The original's maps: the corpus tests against the phase oracle's
  digests, unchanged.
- **Traps:**
  - `cargo xtask coverage --help` prints no help, it measures every logic crate. For this lane:
    `cargo llvm-cov -p h3-rmg -p h3-pack-rmg --json`, then the region entries that are not gap regions
    (`xtask/src/coverage.rs`); the file summaries count each instantiation of a generic function apart
    and look worse than the gate does.
  - The probe's test is the slowest of `tests/objective.rs` (a minute in debug); another size there
    costs minutes.
- **Open:**
  - `place` is a stub until T2c and T2d.
  - What a probe call costs in site pairs is the search's to say: `work` counts pairs only, and no cap
    bounds the probes but the search's own.
  - The instructions of the original's path were not compared with `master` (the sandbox was shared by
    many builds): the calls moved, no loop did. The bench gate's `rmg/generate-xl` checks it.
  - The lab's `cost` (`examples/lab/main.rs`) keeps its own seven weights, the sea not among them;
    `Objectives::cost` can replace it once the lab's branches are merged.
- **For the user:** nothing to decide.

## T2e, part 1 — the command line, the census, the budget's tool (2026-12-22, increment 2)

- **Built:**
  - **`h3 rmg generate` and `h3 rmg bench`** take `--preset`, `--template`, `--weight`, `--bound`,
    `--sea`, `--work` and `--tries` (`crates/h3-cli/src/rmg/objective.rs`, the forms in its head). Any of
    them turns the objective generator on; the values given go over the preset's. The provenance gains the
    version (`objective:  1`) and the resolved values written as these options again, so that its lines
    give the same map whatever becomes of the preset (a test runs them); after it the layout's report:
    the kept try, the tries lost, the cost, each score with its weight and bound, a missed bound marked
    `MISSED by`. Without these options every line is the old one.
  - **The census** (`cargo run --release -p h3-pack-rmg --example objective`, its head has the options):
    both generators over the baseline's cases, to step 6 or whole, judged by one preset; the cost and each
    objective by all, size, water and template, a template not beaten marked, exit (c)'s verdict.
    `--baseline FILE` looks the original's rows up in the baseline, `--presets FILE` tries other values
    without a build.
  - **`benches/rmg/budget.sh`:** both generators' whole runs in instructions, map by map, per size and
    levels: the search, a try's steps 2 to 6 and the rest apart, the ratio of the sums and the worst map's,
    and the work at which the sums stand at 1.9 with 1 and 2 tries. It passes over the seeds the original
    refuses, and takes one template or one profile where asked.
  - **Exit (a)'s property test** (`arbitrary_objectives_never_panic`): random choices, configurations,
    seeds and named templates, half of them kept ones; the same end twice, the report equal to a fresh
    measure of the kept try. A game is set up on an objective map of RoE, AB and SoD.
- **Agent decisions** (change freely):
  - **Without a preset `--work` and `--tries` must be given,** weights not named are 0, nothing is
    bounded, the sea's targets are the originals' means. Nothing else could say how long to search.
  - **A template is asked for by its name's words** (the table breaks some over two lines), by `name#k`
    where two share it, or by its index; an ambiguous name is refused with each form. The provenance
    names the index, which needs no quotes.
  - **The budget's tool is a script beside the workloads,** not an `xtask`: the gate stays one count,
    `rmg/objective-xl`; the table is for whoever tunes the work.
- **`rmg/generate-xl`** after T2b's restructuring: 12 344 706 310 instructions against the recorded
  12 349 639 133 (-0.04 %; `cargo xtask bench-check --workload generate-xl`).
- **The original's rows** of the census are the baseline's: 102 of 102 (`--players 2 --seeds 8 --only
  original --baseline docs/rules/surveys/E30-baseline.md`).
- **Traps:**
  - The property test costs two minutes of CPU in debug for 16 cases: a whole map of a large size is
    most of it, so those make one try.
  - A generation asked for random water draws it itself: a trace that measures the sea needs the map's
    water, not the settings'.
  - The provenance's `template:` line breaks where the table's name does ("Ready or Not"); it did so for
    the original's maps and is left alone.

## T2e, part 2 — the budget (2026-12-22, increment 2)

- **The rule** (decision 6 and exit (d), "per map size"): over the maps of a size and level count, the sum
  of the whole runs' instructions within twice the original's sum, five per cent of room left (1.9). The
  sums, not the mean of the ratios: they are what someone who makes many maps of a size waits for. The worst
  map's ratio stands beside it.
- **The cost against the work,** 592 cases (`--players 2 --seeds 8 --every 8`), the same cases throughout,
  before the last fixes of the search, so only to compare with each other; in brackets the million pairs:

  | size, levels | maps | original | half | T1c's work | full room | full room, 2 tries |
  |---|---:|---:|---:|---:|---:|---:|
  | S, 1 | 63 | 15.2 | 6.9 (0.55) | 6.9 (1.1) | 6.0 (2.0) | 5.7 (1.8) |
  | S, 2 | 77 | 14.1 | 7.4 (0.9) | 7.0 (1.8) | 6.3 (3.0) | 6.3 (2.6) |
  | M, 1 | 98 | 14.8 | 4.5 (3.1) | 4.0 (6.25) | 4.0 (9.5) | 3.8 (7.75) |
  | M, 2 | 109 | 14.3 | 6.6 (4.0) | 5.9 (7.95) | 5.7 (11.5) | 5.9 (8.75) |
  | L, 1 | 81 | 13.6 | 5.9 (6.6) | 5.3 (13.25) | 5.1 (25.5) | 5.1 (20.5) |
  | L, 2 | 55 | 17.4 | 9.2 (9.5) | 7.9 (19.0) | 7.1 (35.0) | 7.9 (21.5) |
  | XL, 1 | 69 | 14.7 | 6.2 (12.9) | 5.6 (25.75) | 5.2 (57.5) | 5.3 (41.5) |
  | XL, 2 | 40 | 19.0 | 9.0 (17.2) | 8.0 (34.45) | 7.6 (59.5) | 8.2 (39.5) |
  | all | 592 | 15.0 | 6.6 | 6.1 | 5.6 | 5.7 |

  The first doubling wins 0.5 points, the step to the full room 0.5 more, all of it on S, XL and L with
  two levels; on M and on L with one level it wins at most 0.2.
- **One try or two:** the same at the same instructions (5.6 and 5.7), one better where a try is dear (L and
  XL with two levels). No try was lost in any of these runs (2 960 tries).
- **Without any search** our maps already cost more on the large sizes: with one try and no work the sums
  stand at 0.87 to 1.19 of the original's, the worst map at 2.00 (L with two levels, 2SM4d(3), normal
  water: 4 427 of 2 214 million instructions, 3 852 of them steps 7 to 15). The reason is land: on that map
  the original leaves 6 801 cells of land on both levels, ours 13 523 (level 0: 5 421 and 9 340 of 11 664),
  and the later steps fill every cell of it.
- **Judged by the worst map instead** (nine maps per size) nothing would be left for L with two levels and
  2 to 10 million pairs for M and XL with two levels. Read off the curve above (partly past its end) that
  costs 0.7 to 2.2 points there, and on L with two levels nearly the whole gain.
- **The preset's work,** `sod:default`, one try. Instructions in millions a map over the maps measured (every
  number of players, the three waters, seeds from 1; the search's price from the reviewed search):

  | size, levels | maps | original | ours | search | a try | rest | a pair | work, million pairs | ratio | worst map | work at 1.9 |
  |---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
  | S, 1 | 45 | 242 | 453 | 234 | 29 | 190 | 138 | 1.7 | 1.87 | 2.75 | 1.75 |
  | S, 2 | 45 | 396 | 728 | 368 | 50 | 309 | 123 | 3.0 | 1.84 | 2.63 | 3.21 |
  | M, 1 | 27 | 1244 | 2049 | 789 | 196 | 1064 | 126 | 6.25 | 1.65 | 3.28 | 8.74 |
  | M, 2 | 27 | 1587 | 2560 | 897 | 261 | 1402 | 113 | 7.95 | 1.61 | 3.54 | 11.99 |
  | L, 1 | 21 | 2984 | 4462 | 1504 | 438 | 2519 | 114 | 13.25 | 1.49 | 2.83 | 23.90 |
  | L, 2 | 21 | 4315 | 8173 | 3383 | 1082 | 3708 | 97 | 35.0 | 1.89 | 4.16 | 35.26 |
  | XL, 1 | 18 | 5846 | 11060 | 5059 | 1417 | 4583 | 97 | 52.0 | 1.89 | 3.52 | 52.48 |
  | XL, 2 | 18 | 8260 | 13948 | 5065 | 2106 | 6777 | 85 | 59.5 | 1.69 | 2.94 | 80.01 |

  "Ours", "search" and both ratios are put together from the parts (the original, a try and the rest over all
  maps, a pair's price over the 9 to 12 a row of the build of e2227d923, where the probe stopped connecting
  the water). M and L
  with one level keep T1c's work, where more wins at most 0.2 points; XL with two levels keeps the largest
  work whose gain was measured. The seeds are `benches/rmg/budget.sh --each --maps 3` and, with `--seed 4`,
  `--maps 12` (S), `6` (M), `4` (L), `3` (XL).
- **Strict-fixed** (the review's case; L, one level, normal water, 8XM8, eight players, T1c's work): 5.22
  times the original's before the review's fixes, 897 instructions a pair; after them 1.76 and 108.
  Faithful's same map: 1.21 and 71 (`--sizes l --levels 1 --waters normal --maps 1 --template 8XM8 -- --players
  8`, for the first with `--profile base:strict-fixed`).
- **The review's last three commits leave faithful's maps alone:** 27 maps (S, M, L, each water, three seeds)
  written by the builds before and after them are the same bytes.
- **Traps:**
  - Nine maps a size are too few for five per cent of room: S with one level and 2.0 million
    pairs stood at 1.9 by seeds 1 to 3 and at 2.1 on the next 36 maps.
  - A test of several tries must set them: with the default's one the bounds' test still passed, but chose
    among nothing.
  - `h3 rmg bench` ends at the first seed the generator refuses, for example one whose template has fewer
    starts than the players drawn; the budget's tool passes such seeds over.
- **The census** (exit (c)), the default preset on every one of the baseline's 4 736 two-player cases (`cargo run
  --release -p h3-pack-rmg --example objective -- --players 2 --seeds 8 --baseline
  docs/rules/surveys/E30-baseline.md`), the original → ours, in per cent:

  | group | maps | cost | teleports | size | worst size | spread | levels | no zone | sea |
  |---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
  | all | 4736 | 15.2 → 5.8 | 11.5 → 2.1 | 21.6 → 8.3 | 44.8 → 18.0 | 18.2 → 12.9 | 34.2 → 11.5 | 10.1 → 8.9 | 53.3 → 17.8 |
  | S, 1 | 504 | 14.8 → 6.1 | 14.4 → 3.3 | 20.0 → 7.9 | 40.7 → 15.4 | 22.0 → 15.2 | – → – | 0.8 → 2.0 | 61.4 → 33.5 |
  | S, 2 | 616 | 14.8 → 6.5 | 5.9 → 2.1 | 18.7 → 6.2 | 39.7 → 13.0 | 22.6 → 14.1 | 42.0 → 19.8 | 4.6 → 12.7 | 70.2 → 23.0 |
  | M, 1 | 784 | 14.6 → 4.1 | 11.9 → 1.4 | 22.7 → 6.3 | 46.5 → 13.6 | 20.4 → 12.3 | – → – | 2.9 → 4.5 | 54.9 → 12.5 |
  | M, 2 | 872 | 14.9 → 5.8 | 8.0 → 1.6 | 17.2 → 6.8 | 39.0 → 15.0 | 16.5 → 12.7 | 34.6 → 10.8 | 26.1 → 17.1 | 51.9 → 14.9 |
  | L, 1 | 648 | 14.6 → 5.5 | 14.8 → 2.1 | 22.6 → 9.4 | 44.9 → 20.3 | 15.8 → 11.4 | – → – | 3.2 → 4.6 | 44.1 → 15.7 |
  | L, 2 | 440 | 17.0 → 7.2 | 11.4 → 2.8 | 25.3 → 11.2 | 52.5 → 25.4 | 16.3 → 13.8 | 25.8 → 5.8 | 20.6 → 12.5 | 53.1 → 21.5 |
  | XL, 1 | 552 | 14.8 → 5.2 | 15.7 → 1.9 | 22.9 → 9.2 | 45.4 → 20.9 | 14.2 → 10.9 | – → – | 2.9 → 4.8 | 42.3 → 12.4 |
  | XL, 2 | 320 | 18.6 → 7.5 | 12.3 → 2.7 | 29.4 → 13.9 | 61.5 → 30.7 | 17.4 → 14.3 | 29.4 → 5.2 | 20.4 → 11.7 | 51.7 → 13.9 |
  | none, 1 | 760 | 14.5 → 4.5 | 12.2 → 1.3 | 28.5 → 8.8 | 57.0 → 19.2 | 24.6 → 16.3 | – → – | 0.6 → 0.2 | – → – |
  | none, 2 | 744 | 15.4 → 5.4 | 7.9 → 1.6 | 24.4 → 8.6 | 52.4 → 18.8 | 22.2 → 16.7 | 43.8 → 9.3 | 15.4 → 7.6 | – → – |
  | normal, 1 | 760 | 18.4 → 6.9 | 14.1 → 1.6 | 24.4 → 10.0 | 49.5 → 21.1 | 19.6 → 13.8 | – → – | 3.0 → 5.0 | 78.2 → 30.2 |
  | normal, 2 | 744 | 17.6 → 7.1 | 8.2 → 2.2 | 21.6 → 9.6 | 46.7 → 21.1 | 19.1 → 14.0 | 25.0 → 7.6 | 16.2 → 13.5 | 79.7 → 22.3 |
  | islands, 1 | 968 | 11.9 → 4.2 | 15.3 → 3.0 | 15.4 → 6.0 | 31.2 → 12.9 | 11.9 → 8.1 | – → – | 3.8 → 6.4 | 28.2 → 7.3 |
  | islands, 2 | 760 | 14.4 → 7.0 | 10.0 → 2.6 | 16.9 → 7.3 | 36.3 → 16.3 | 13.7 → 10.0 | 33.8 → 17.4 | 23.3 → 21.5 | 34.5 → 14.3 |

  - **The cost is under the original's for all 48 templates,** with no water and normal water as with islands.
    The least is won on Dragons (18.8 → 13.7), 6LM10#1 (26.0 → 15.6) and 6LM10#2 (24.5 → 13.3); everywhere else
    the cost is at most half. On those the zones' sizes stay far off (worst size 60 to 64 % on Dragons and
    6LM10#1). Over all the unwanted teleports, the sizes and the sea are nearer their aims.
  - **Worse than the original's:** `no_zone` on S (4.6 → 12.7 with two levels) and on every one-level size;
    the shipyards (16.8 → 20.3), which have no weight; on Dragons the connections between levels whose zones do
    not meet (`ungated`, 2.7 → 8.8 without islands), no weight either.
  - None of our maps was refused and no try lost; the original loses one (step 6, `Outside`), as in the
    baseline. Its rows are the baseline's, 102 of 102.
- **Whole maps of every number of players** (`--seeds 6 --every 8 --whole`, 484 cases): cost 15.7 → 6.0, under the
  original's for all 53 templates; none of ours is refused after step 6, two of the original's are (step 15,
  the rivers, `Outside`). Three cases end for both before a layout (fewer starts than players). Ours have 7.4
  towns, 30.2 mines and 2 082 objects a map for 7.3, 30.0 and 1 881.
- **The workload** `rmg/objective-xl`: 26 530 505 251 instructions, 2.15 times `rmg/generate-xl`'s 12 351 933 802
  (+0.02 % on its record after the review's fixes). Two maps are no measure of the budget: their size stands at
  1.69 over 18.
- **For the user** (at the checkpoint):
  - **More work than the budget's room?** S, L with two levels and XL with one take nearly all of it; the
    others leave room (up to 80 million pairs on XL with two levels) for at most 0.2 points on M and L, not
    measured beyond 59.5 on XL. Recommended: leave it, a map done sooner is worth more.
  - **The worst map** takes up to 4.2 times the original's instructions (L with two levels), because the original
    floods such maps and has little to fill. The rule holds over a size, not for each map. Holding it for
    each map would leave no search on L with two levels. Recommended: the rule as it is.
