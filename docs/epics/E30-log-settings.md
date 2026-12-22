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
    levels: the search, a try's steps 2 to 6 and the rest apart, the mean and the worst ratio, and the work
    at which the worst map takes twice the original's with 1, 2 and 4 tries.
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
