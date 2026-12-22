# E30 — The custom map generator

Status: **refined** (2026-12-03, with the user, RMG-Q4). Three phases: phase 1 the layout
(increments 1 to 3; **increment 1 closed 2026-12-21, increment 2 refined**, 3 sketched), phase 2 obstacles and objects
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

**At increment 1's checkpoint (the user, 2026-12-21, RMG-Q5):**

9. **The ADR draft accepted** (ADR-0032 since T2b, `docs/adr/0032-objective-map-generator.md`): fixed-point
   integers, several tries a map judged after step 6, presets as data, a version of its own.
10. **The default preset:** the lab's weights (`teleports` and `unmade` 4, `size` 2, `worst_size`,
    `spread`, `levels`, `no_zone` 1), no bound.
11. **A zone's target land** goes with its base size's square, the base size read as a radius (T1a's
    agent decision confirmed).
12. **The template can be chosen by name** with the objective generator; the original's draw stays the
    default.
13. **The amount of sea is an objective** (level 0's share of water against a target), its default
    target the original's mean: 20 % with normal water, 50 % with islands, adjustable. The borders' look
    waits for phase 2's measure of the look.

**At increment 2's checkpoint (the user, 2026-12-22, RMG-Q6):**

14. **The search judges its layouts by the map step 2 draws** (ADR-0032's point 4 gets a sentence); one try a
    map by default; the budget of decision 6 holds per map size, not for each map.
15. **With normal water each map draws first whether it has a sea** (chance 60 %, then a target of 45 % of
    level 0, else dry and kept so by its zones' sizes), the original's two kinds. Replaces decision 13's 20 %;
    islands stay at 50 %.
16. **Increment 3 is the borders' repair, then the search's next step.** Objective maps may differ from the
    original in step 2 (a sentence in the ADR). A river the original's step cannot finish is left out of
    them; the room for gates between levels is a preset's value, on; equal starts get a small weight.
17. **Phase 1 closes** at a census cost of at most 4 %, better than the original's on every template and, over
    all, on every weighted objective, within the budget.

**At increment 4's start (the user, 2026-12-22, on the research's proposals in chat):**

18. **The balance is measured by all seven measures** (RMG-AIM-020 to -028) with the weights 3, 2, 2, 2, 2, 1, 4 for
    treasure, mines, towns, basics, rush, close and shut; heroes may buy boats, allies count as one side by
    their mean, a template unfair by nature is still asked for equal starts. How fast armies grow stays an
    estimate until increment 7. A map on which a player has no usable start is thrown away.
19. **The look is a limit, not an aim:** a finished map farther from the original generator's maps than all but 5 %
    of these are (a score above 1 000) is thrown away; no optimiser is paid for a lower score.

**On the prototypes of increments 5 and 6 (the user, 2026-12-22, RMG-Q7; the numbers: `E30-log-joined.md`, on its branch):**

20. **The limit of twice the original's time** (decisions 6 and 14) is measured against the original's cost before step 13
    got cheaper (`E30-log-fill.md`).
21. **Increment 6 comes before increment 5:** several finished maps of one layout, the fairest kept. A custom map may take
    about two times that cost, and about six in a second preset, `sod:fair`.

**At increment 4's end (the user, 2026-12-22, in chat, on T4c's recommendations; `E30-log-fair.md`, on its branch):**

22. **Starts are too close under a week apart, on small maps under four days.** A map is made again when a start is shut in
    (no enemy reaches it and it reaches none). The custom generator passes over a template that cannot seat every
    player; the original's draw stays as it is.

**On the seas by map size and on increment 5 (the user, 2026-12-22, in chat: "Yes to both"; `E30-log-kinds.md` and
`E30-log-obstacles.md`, on their branches):**

23. **The sea's chance and its size go by the map's size,** as the original's do: small maps mostly dry, else a small sea;
    larger maps' seas vary. In place of decision 15's one rule for every size; it comes with increment 4.
24. **Increment 5 is built:** obstacles near guards opened and closed by a search under the balance, 300 moves to start with,
    and the guards between zones hold (no way round them), a switch in the preset.

**Agent decisions** (change freely):

- The objective generator lives in `h3-rmg` (decision 5's setting dispatches inside `generate`), in
  its own module tree; its measure of the objectives is public, so the census, the lab and the
  verdict share one definition.
- Phase 1 targets the original's template tables (`ab` and `sod`), every template the original keeps
  for the settings; the census reports the two-player templates first (E13's first maps).
- The objectives get catalog ids under a prefix of their own (T1a proposes it); they are the
  generator's definitions, sourced to this epic, not rules of the original.

## Phase 1 — the layout

### Increment 1 — the objectives, the baseline and the lab (closed 2026-12-21)

T1a to T1d; its scope and tasks in `E30-archive.md`, its records in `E30-log.md`. What it left: eleven
objectives (`h3_rmg::LayoutMeasure`), the baseline (`docs/rules/surveys/E30-baseline.md`), the float lab
whose `hybrid` halves the original's cost (6.4 for 13.1), the ADR draft accepted.

### Increment 2 — the objective layout (closed 2026-12-22, RMG-Q6)

Scope: ADR-0032 built (`docs/adr/0032-objective-map-generator.md`; its points cited as
"D1" to "D10"): the generator selected in the settings, the lab's winner ported in integers, configured
by presets, its maps scored against the baseline. The original's maps do not move.

- **T2a — The sea: done** (2026-12-22). RMG-AIM-012, the zones' common size factor in the search, the lab's
  tables with the sea at weight 1 (`hybrid` confirmed: 7.0 % for the original's 15.0 %).
- **T2b — The settings and the tries: done** (2026-12-22; the shared part #1761). `Settings::generator`,
  `Objectives`, `packs/<pack>/rmg-presets.toml`, the tries, the report, `RMG_OBJECTIVE_VERSION` 1.
- **T2c — The integer model: done** (2026-12-22). `placement/{problem,points,cut,model,estimate}.rs`.
- **T2d — The search: done** (2026-12-22). Starts, an annealing on the model, then a descent judged by the map
  step 2 really draws (decision 14). An independent review found five faults, all
  fixed (the log's `## Review`).
- **T2e — The budget, the census: done** (2026-12-22), exit (a) to (d) met: 5.8 % for the original's 15.2 % on
  4 736 two-player cases, under it on all 48 templates; 1.49 to 1.89 times its instructions per size, one try.
- **The checkpoint: held** (2026-12-22, RMG-Q6; decisions 14 to 17). Increment 2 is closed.

Exit: (a) the same map for the same inputs on the supported targets, no panic (property tests), the
original's maps unchanged (the oracle's digests); (b) weights, bounds, the sea's target, the work, the
tries and the template set by a preset or by hand, a missed bound reported, all of it in the
provenance; (c) on the census the objective generator's cost under the original's for every template,
and the unwanted teleports, the sizes and the sea nearer their aims over all; (d) a whole run within
twice the original's instructions per size; (e) the checkpoint held.

### Increment 3 — the layout refined (cut 2026-12-22, RMG-Q6)

Scope: the two prototypes that won in the lab, ported in this order, and decision 15's sea.

- **T3a — The borders' repair** *(done, `E30-log-repair.md`)* in step 2, for objective maps (`e30/borders`, its record's "For the port"):
  the zones' sizes with the sea's target, the islands' coasts, the rivers' rule, the gates' ground.
- **T3b — The search's next step** *(done, `E30-log-search.md`)* (`e30/optimisers`, its record's "For the port"): the starts by `embed`, two
  levels drawn one at a time, the soft misses; then the small weight for equal starts.
- **T3c — The sea drawn first** *(done, `E30-log-kinds.md`)* (decision 15; the lab's `--tune kinds=0.6,bare=1`).
- **T3d — The budget again, the census, the checkpoint** with decision 17's thresholds.

## Phase 2 — obstacles and objects (sketched; refined when phase 1 closes)

- **4 — The measures** (started 2026-12-22, decisions 18 and 19; on branches until increment 3's pull request is
  out): a finished custom map is judged, by its balance and its look, and made again when it fails.
  - T4a, T4b, the research: done (`docs/rules/surveys/E30-look.md`, `E30-balance.md`, with their branches).
  - **T4c — The balance** (`e30/fair`): the loop of attempts, `Fairness` in the presets, the report, the numbers.
  - **T4d — The look** (`e30/guise`): the statistics in integers, their table in the packs, the limit.
  - **T4e — Review, price, the checkpoint.**
- **6 — Objects** (before 5, decision 21; started 2026-12-22 on `e30/fairest`): the guards' counts drawn again (cheap
  tries), steps 4 to 15 made again (whole tries), the fairest map kept, the counts in the presets. Its research:
  placement by rules won nothing (`E30-log-objects.md`, on its branch).
- **5 — Obstacles** (decision 24; started 2026-12-22 on `e30/thicket`): the obstacles near guards opened and closed by
  a search under the balance (300 moves), the guards between zones held against ways round them. Its research:
  reaction–diffusion did not pay (`E30-log-obstacles.md`, on its branch).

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
