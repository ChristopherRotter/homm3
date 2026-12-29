# ADR-0032: The objective map generator beside the original's (E30)

- Status: Accepted (user, 2026-12-21, RMG-Q5: the draft confirmed at the checkpoint after E30
  increment 1, the template by name and the sea's share added; numbered and moved here by E30 T2b,
  2026-12-21)
- Date: 2026-12-21
- Deciders: the user (E30 decisions 1 to 13, RMG-Q4, RMG-Q5) + the rmg lane's session (E30 T1d)
- Builds on: ADR-0029 (the original's generator in `h3-rmg`)
- Amends with it: ADR-0003 point 7 (one more named stream; its revision history)
- Working detail: `docs/epics/E30-log.md` (`## T1a` to `## T1d`), the baseline
  `docs/rules/surveys/E30-baseline.md`

## Context

E30 makes maps to objectives the user can configure. Phase 1 replaces only the zones' layout, where
the original places greedily: 64 % of its two-player maps have a teleport the template did not ask for,
its zones miss their size by 21 %. The float lab (T1c) found a search that halves the original's cost
within the time budget. Its winner is ported under the logic crates' rules; this record fixes where it
enters, what configures it and what its maps depend on. The original's maps must not move.

## Decision

1. **Selection.** `h3_rmg::Settings` gains `generator: Generator`, `Original` (what `resolve_random`
   gives, so no caller changes) or `Objective(Objectives)`. One entry stays: `h3_rmg::generate`
   dispatches on it. The profile's flags hold for both; there is no generator profile.
2. **The seam.** The objective generator replaces step 1's placement alone (RMG-ZON-002 to -006).
   Everything else runs as ported, on the original's stream: the template's draw, the zones' town types
   before the placement, their terrains after it, steps 2 to 15. A layout is a position, a level and a
   size per zone, the size the radius of its share of the map times one factor the search chooses (it
   steers the sea). **The template** may be named instead of drawn: the settings hold its index in the
   part's table, refused unless the settings keep it; the draw is made either way.
   **From increment 3 on two steps may differ for objective maps** (the user, 2026-12-22, RMG-Q6, E30
   decision 16): step 2 moves border cells between the zones towards their target sizes, coasts included,
   and leaves room for gates between the levels as the preset says; step 15 leaves out a river it cannot
   finish. The original's maps keep every step.
   **Phase 2 works on the finished map** (the user, 2026-12-22, E30 decisions 18, 19, 21, 22): its balance
   and its look are measured, steps 4 to 15 are run again on the same layout (*redraws*) and the kept map's guards
   are counted again (*recounts*) where that is fairer (point 3). **The passages hold and obstacles move** (the user,
   2026-12-22, E30 decision 24): the obstacles are planned so that nobody walks round a guard between two zones,
   except where the map leaves no other way (RMG-AIM-060), and some near guards are moved where that makes the starts fairer
   (RMG-AIM-061), each as the preset says.
3. **Tries.** A run makes `tries` layouts. Each goes through steps 2 to 6 from the same state of the
   original's stream and is measured there by `LayoutMeasure`; the run goes on with the best one's
   state, so nothing runs twice. The best has the least excess over the bounds, then the least cost,
   then the least number. A try that a ported step refuses counts as lost; only if all are lost does
   the run end in the first one's error. The default presets make one try (RMG-Q6): with point 4's descent
   more win nothing at the same instructions.
   **Attempts, redraws, recounts** (phase 2). A finished map that breaks a gate (a start without a town of its own or
   shut in, a look farther from the original generator's maps than the limit) is made again from a new layout, up to
   the preset's attempts (RMG-AIM-029); if none passes, the best is kept and the report says what it misses. Within an
   attempt the redraws (RMG-AIM-030) and the recounts (RMG-AIM-031) keep the fairest map; a preset's bounds come
   before the balance. The look is a limit only, no search is paid for a better one (decision 19).
4. **The search** is the lab's `hybrid`: the input's connectivity stage (forces, swaps and level moves
   weighted by the zones' costs), then an annealing on an estimate of the objectives from the zones'
   Voronoi cells, step 2's added points included. It ends with a descent judged by the cells steps 2 and 3
   really draw, on a copy of the original's stream, so that nothing of the run moves (RMG-Q6, E30
   decision 14). How it searches is code (Tier 3) and may change with
   the version (point 8); increment 3 ports another only if it wins on the census within the budget.
5. **Its stream.** A new named stream of the kernel, `StreamId::MAP_LAYOUT` (10), derived from the
   map's seed; each try draws its own `Rng` from it. The layout never draws from `CrtRand`, and the
   ported steps never from it.
6. **Numbers: fixed-point integers,** no exception to ADR-0003. Positions in 1/256 of a cell, products
   in `i64`, square roots integer; the costs finer than the report's ten-thousandths. No transcendental:
   a worse move is taken when its loss is at most the temperature times an entry of a constant table of
   1 024 values −ln((k + ½) / 1 024), and the temperature falls in 64 steps of a fixed ratio.
7. **Configuration.** `Objectives` holds, resolved: per objective (RMG-AIM-001 to -012) a weight (0:
   off) and an optional bound, the greatest score accepted; from increment 3 on also RMG-AIM-013, equal land
   around the starts, with a small weight (RMG-Q6, E30 decision 16); the sea's target share for normal water and
   for islands; the work; the tries. The cost is the weighted mean of the scores that have something to
   measure. With normal water a map first draws from its own stream whether it has a sea, else it is meant
   dry (RMG-Q6, E30 decision 15; built in increment 3). The sea's chance and its size follow the original's by the
   map's size and the ruleset, the islands' size too (E30 decisions 23, 25, 26).
   - **Presets are data** (Tier 1): `packs/<pack>/rmg-presets.toml`, hand-written (`rmg.toml` is the
     harvest's), a key `pack:name` each, with the default work per size and levels. `h3-rmg` resolves a
     preset for a map size; the caller may then override any value.
   - Presets are not in the rmg part's hash: a map depends on the resolved values, which its
     provenance names, so a retuned preset changes no recorded map and nothing of the original's.
   - **The budget** (decision 6) is a count of *site pairs* the search looks at, never a clock. The
     presets' defaults keep the whole runs of a map size within twice the original's (over the size, not
     each map: RMG-Q6); the bench gate checks it in
     instructions, a workload `rmg/objective-xl` against `rmg/generate-xl`. `Settings::check` caps the
     work, the tries, the attempts, the redraws and the recounts of a whole run together, so a request from outside
     cannot ask for an endless run (ADR-0008).
     **Twice is measured against the original's instructions before step 13's fill got cheaper** (E30 decision 20),
     attempts included; the preset `sod:fair` may take about six times (decision 21), small one-level maps by
     `strict-fixed` 2.15 times (decision 27).
8. **Version and provenance.** `RMG_OBJECTIVE_VERSION` changes whenever the same inputs can give
   another objective map; `RMG_GENERATOR_VERSION` stays the original's, and an objective map depends on
   both. Its provenance is ADR-0029 point 7's with the objective version and the resolved
   `Objectives`; the CLI prints them.
9. **The report.** `GeneratedMap` gains the kept try's `LayoutMeasure`, cost and number, the tries lost
   and every missed bound with its score. A missed bound is no error: the caller decides. From phase 2 on it also
   holds the balance's measures, the look's score and the attempts made.
10. **The lab stays an adapter's tool.** `h3-rmg`'s feature `lab` (`Trace::lay_out`) is its only entry
    and no build of play turns it on. The full verify's clippy also builds the example with it, so it
    cannot rot unseen.

## Consequences

- Increment 2's `shared/` pull request: the stream id, the presets' files in `lanes.toml`, clippy's
  extra call, this ADR numbered, one line in ADR-0003's revision history (the stream).
- The integers cost speed: cutting a cell takes 1.5 to 1.7 times the plain floats' time. At the
  budget that is about 0.3 of cost (T1d's log: 7.0 for 6.7).
- `Trace` hears every try's steps, each after a call that names the try; the oracle's tests run only
  `Original` and see no change.
- Phase 2 can judge the tries at a later step and add objectives: ids after RMG-AIM-012, the
  configuration's shape unchanged.
- The server and the shell offer the generator only when their lanes take it up.

## Alternatives considered

- **`kernel::num::Real`** (checked binary64): about the integers' speed (1.4 to 1.5 times plain floats),
  but a documented exception, an error path per operation and no square root yet.
- **A post-processing of step 1's own layout:** the lab's `warm` (7.1 for 6.4), and it inherits step 1's
  refusals.
- **One long search instead of tries:** 7.8 for 6.7 at the same time; the model does not see step 2's
  jags.
- **Rerolling the original:** 9.4; no search to port, but half the gain.
- **A second entry beside `generate`:** every caller would choose twice, and the settings would no
  longer describe the map.
- **Presets in the part's hash:** tuning a preset would then change the original maps' provenance.

## Revision history

- 2026-12-21: Drafted (E30 T1d) and confirmed (RMG-Q5); numbered by E30 T2b.
- 2026-12-22: Points 2 to 4 and 7 as increment 2's checkpoint decided (RMG-Q6, E30 decisions 14 to 16).
- 2026-12-28: Phase 2 in points 2, 3, 7 and 9: attempts, redraws, recounts, the seas by size and ruleset, what the
  budget is measured against (the user, 2026-12-22 and 2026-12-23, E30 decisions 18 to 23, 25 to 27).
- 2026-12-29: Increment 5 in point 2: the passages between zones, the obstacles' moves (the user, 2026-12-22, E30
  decision 24).
