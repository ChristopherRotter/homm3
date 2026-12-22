# E30 — log: the settings and the tries (T2b)

## T2b — the settings and the tries (2026-12-21, increment 2)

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
  - **The trace:** `Trace::try_begins(number)` before a try's steps, `Trace::try_kept(&report)` before
    step 7. With `stop_after` 1 to 5 the run ends in its first try, with 6 once a try is kept, so the
    census can take the kept report at step 6's price.
- **The settings' checks:** `Objectives::check`, called by `Settings::check`: weights at most
  `MAX_WEIGHT` 1 000 and one above 0, bounds and the sea's targets at most 10 000, the work at most
  `MAX_WORK` 1 000 000 000 site pairs, 1 to `MAX_TRIES` 16 tries. A named template the settings do not
  keep is `GenerateError::TemplateNotKept`.
- **Agent decisions** (change freely):
  - **The template's index lives in `Objectives`** (`template: Option<u16>`): it is the objective
    generator's alone (decision 12), and there the provenance names it with the rest. A preset leaves
    it empty.
  - **No objective with a weight is refused,** bounds or not: the cost would measure nothing.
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
