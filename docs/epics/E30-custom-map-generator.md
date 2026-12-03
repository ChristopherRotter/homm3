# E30 — The custom map generator

Status: **refined** (2026-12-03, with the user, RMG-Q4). Three phases: phase 1 the layout
(increments 1 to 3; **increment 1 refined**, 2 and 3 sketched), phase 2 obstacles and objects
(increments 4 to 6, sketched), then the verdict by simulated games (increment 7, sketched; after
E31 and E10). · Lane: **rmg** · Builds on E14 (`h3-rmg`, ADR-0029) · Input: the user's generator
project, read into `E30-design.md` · Consumers: E13 (generated maps for adventure training), the
server and the shell (a random map, through E14's paths)

## Goal

A generator that makes maps to **clearly defined, user-configurable objectives**, measured and
optimised within a performance budget: first a layout whose zones are the sizes and shapes the
template asks for, with its connections made by land rather than by fallback teleports; then
obstacles and objects placed for strategic balance while the map still looks like the original's;
finally balance shown by games the system's computer players play on it. It builds on E14's port:
the template model, the steps after the layout, the objects' values and the guards stay the
original's unless a phase replaces them. The original's maps (`faithful`, `strict-fixed`) never move.

## The input (2026-12-03; `E30-design.md`)

The user's project places zones by simulated annealing with a force simulation inside, scored on a
Voronoi diagram of the zone centres: stage 1 on overlap, adjacency misses, cross-level connections
and the levels' balance, stage 2 on area and compactness; a spectral split of the template graph
across levels; fractalised, area-biased borders; reaction–diffusion obstacle masks; a d3 viewer of
the annealing. It is a partial toy (an inverted acceptance rule, a cost slip, one level drawn, all
`f32`): E30 takes the approach and refines it (the table in `E30-design.md` §7).

Why it fits E14's port: the original lays zones out greedily (three passes, 32 candidate points per
connected zone, no convergence test; RMG-ZON-002 to -005), then draws their Voronoi borders (step 2).
A template connection whose zones do not touch falls back to a shipyard or to monoliths (RMG-CON-013,
-017): the teleports E30 is meant to cut.

## Decisions at the refinement (the user, 2026-12-03, RMG-Q4)

1. **Three phases.** Phase 1: the layout and its optimisation, the input's approach refined, the
   ported steps after it (partition, terrain, towns, connections, objects, obstacles, roads) run
   unchanged, so every phase-1 map is whole and playable. Phase 2: obstacles and object placement
   under strategic balance goals, with the added constraint that the map look interesting and
   pleasing like the original's (a quantified measure of that, to be developed). The verdict:
   simulated games (decision 7).
2. **Objectives:** each named, defined, with a unit and a normalised score, measured on what the
   generation made; **configured by a weight and an optional hard bound** each; named presets as
   pack data, any set overridable in the settings and the CLI; the cost a weighted sum of the
   normalised scores; a missed bound reported with the map, not hidden. Phase 1's set is **layout
   quality** (fallback teleports, zone size and shape against the template, the levels' balance);
   balance between players comes with phase 2.
3. **The optimiser:** the input's idea ported (two stages, forces with cost-weighted swap and level
   moves), made deterministic; variations and other approaches prototyped as opportunities arise.
4. **Prototypes run in a float harness** on the adapter side (the lab: an example of
   `h3-pack-rmg`), where a variant may use floats and any crate `deny.toml` allows, scored on the
   same objectives and corpus as the port; only a winner is ported into `h3-rmg` under its rules.
5. **Selection:** a setting of `h3-rmg`'s settings (`generator`: the original or the objective
   one), with **its own version and its own random stream**, so tuning it never moves the original's
   maps; the provenance names the generator, the objectives and the budget.
6. **Budget:** the optimiser stops after a count of work (evaluations), never a clock; the default
   keeps a run within **twice the original's time per map size** (the bench gate; the original
   takes about 0.3 to 0.7 s for XL); the count is configurable in the settings.
7. **The verdict:** games on generated maps played by **E31's fair computer player on every
   side**, battles by E26's fair actor, meeting balance criteria set when increment 7 is refined;
   E30's last increment, after E31 and E10's game end. Phases 1 and 2 use proxy measures meanwhile.
8. **A checkpoint with the user per increment** (as E14's decision 6): the cut, the seams and the
   ADR drafts confirmed at each.

**Agent decisions** (change freely):

- The objective generator lives in `h3-rmg` (decision 5's setting dispatches inside `generate`), in
  its own module tree; its measure of the objectives is public, so the census, the lab and the
  verdict share one definition.
- Phase 1 targets the original's template tables (`ab` and `sod`), every template the original keeps
  for the settings; the census reports the two-player templates first (E13's first maps).
- The objectives get catalog ids under a prefix of their own (T1a proposes it); they are the
  generator's definitions, sourced to this epic, not rules of the original.

## Phase 1 — the layout

### Increment 1 — the objectives, the baseline and the lab (refined)

Scope: phase 1's objectives defined and measured on the original's own layouts (the baseline E30 must
beat), the input's approach transcribed in the lab and scored against it, and the ADR draft for the
objective generator. No change to what `generate` makes.

- **T1a — The objectives measured.** Phase 1's objectives defined (a proposal to settle in the task:
  monoliths and shipyards placed for a template connection, i.e. the fallback ways of RMG-CON-013;
  same-level connections whose zones share no border; cross-level connections whose boxes do not
  overlap; each zone's cells against its target share of the level's land, mean and worst; each
  zone's compactness and pieces; the levels' land against the template's split; land of no zone),
  each with an id, a unit and a normalisation; a public, pure measure in `h3-rmg` over the state at
  step 6's end (`StepState`: the cells, the zone generators, the objects) with tests on synthetic
  templates. The target share's definition (the original's base sizes against the input's size²
  areas) decided here from the code reading (RMG-ZON-006).
- **T1b — The baseline.** The census (E14 T7e's frame, stopped after step 6 by `Trace::stop_after`)
  over every template the original keeps × sizes × levels × water × seeds, both tables: each
  objective's distribution per template, the templates that need fallback teleports and how often,
  the worst size errors; the original's time per map size (the budget's reference, decision 6).
  Written to `docs/rules/surveys/E30-baseline.md`.
- **T1c — The lab.** The float harness (decision 4): an example of `h3-pack-rmg` that takes a
  template and settings, places the zones with a variant, runs the ported steps 2 to 6 on that
  layout and scores T1a's objectives against T1b's baseline, with the time per run; the layout given
  to `h3-rmg` through a lab-only entry behind a feature that play never enables (recorded in T1d's
  draft). Its first variant the input's approach transcribed (`E30-design.md` §2, the acceptance
  fixed) beside the original's layout; an SVG of a run's layout, connections and per-zone costs (the
  input's viewer, as a dump). May split into the entry and the variant.
- **T1d — The ADR draft and the checkpoint.** `docs/lanes/rmg/adr-drafts/`: the objective generator
  on ADR-0029 (decisions 2, 5, 6): the `generator` setting and the seam (the layout replaces step
  1's positions and levels; step 1's terrain and town draws and steps 2 to 15 as ported), its stream
  (the kernel's `Rng` seeded from the seed beside `CrtRand`), its numbers (integers or
  `kernel::num`'s basic operations; no transcendental: the acceptance as an integer table), the
  objectives' data shape (weights, bounds, presets in the packs, overrides), the budget's unit and
  default per size, the version and provenance, the result's report of missed bounds, the lab's
  entry. The checkpoint: the baseline, the lab's first scores, the draft, increment 2's cut.

Exit: (a) phase 1's objectives defined with ids and tests, measured by one public function; (b) the
baseline table over the original's templates and its time per size; (c) the lab runs the input's
approach on the ported steps, its scores and time recorded against the baseline; (d) the ADR draft
written and confirmed or amended at the checkpoint.

### Increments 2 and 3 — sketched

- **2 — The objective layout:** the `generator` setting and the seam in `generate`; the lab's winner
  ported deterministic (stages, forces, moves, the level split, the acceptance table, adjacency from
  the ported triangulation); presets and overrides; the budget as a work count with its default per
  size; the version and provenance (`h3 rmg generate` names them); the census against the baseline;
  the bench gate (twice the original per size); property tests (never panics, the same map per
  seed, bounds reported).
- **3 — The layout refined:** the variations the lab finds worth porting (the input's area-biased
  borders, a repair of zone sizes by moving border cells, symmetric layouts for symmetric templates,
  other optimisers), each ported only when it wins on the objectives within the budget. Phase 1
  closes when the objective generator beats the baseline on every phase-1 objective (thresholds set
  at increment 2's checkpoint) within the budget on the census.

## Phase 2 — obstacles and objects (sketched; refined when phase 1 closes)

- **4 — The measures:** a quantified measure of a map that looks like the original's (candidates:
  statistics of the obstacle mask, object spacing and terrain against corpora of the original's
  generated maps and the shipped maps, a distance between their distributions; a learned critic
  later) and strategic balance objectives (each start's reach to mines, treasure and towns, the
  guards on the way, the distances between starts), measured by E14's floods in `h3-rmg` and checked
  by the game's own pathfinding in an adapter.
- **5 — Obstacles:** the obstacle plan (step 6's lanes and walls, step 13's fill) optimised under the
  balance objectives and the look's measure; reaction–diffusion among the lab's candidates.
- **6 — Objects:** mines, treasure, towns and guards placed or rebalanced under the balance
  objectives.

## The verdict (sketched)

- **7 — Simulated games:** generated maps played by E31's fair computer player on every side
  (decision 7), the balance criteria (for example each start's win rate within a band over N games
  per template and settings) set at its refinement; waits for E31 and E10's game end.

## Risks

- **The port of a float prototype:** rounding changes the optimiser's trajectory, so the lab's
  numbers are reproduced as distributions over the census, not run by run.
- **Speed:** the input rebuilds the Voronoi diagrams about 28 000 times a map; the port scores on the
  ported triangulation (at most about 40 sites a level) and draws the borders once at the end; the
  budget's gate is twice the original's time.
- **The ported steps on another layout:** steps 2 to 15 were proved on the original's layouts only; a
  new one may reach their typed errors (RMG-QUIRK-3 to -5) or their limits; the census finds them.
- **Objectives in conflict:** weights trade them; the bounds keep a preset honest; the census reports
  each objective, never only the sum.
- **Phase 2's measure of the look** is research: a measure that misses what makes a map look
  original would optimise the wrong thing.
- **The verdict's prerequisites:** E31's fair computer player and E10's game end; E12's objects
  (Seer's Huts and others) are blockers in play until E12.
