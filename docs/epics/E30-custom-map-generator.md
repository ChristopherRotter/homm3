# E30 — The custom map generator

Status: **refined** (2026-12-03, with the user, RMG-Q4). Three phases: phase 1 the layout (increments 1
to 3, **closed 2026-12-22**), phase 2 obstacles and objects (increments 4, 6 and 5, **closed
2026-12-29**), then the verdict by simulated games (increment 7, refined; its games are being played). ·
Lane: **rmg** · Builds on E14 (`h3-rmg`, ADR-0029) · Input: the user's generator project, read into
`E30-design.md` · Consumers: E13 (generated maps for adventure training), the server and the shell (a
random map, through E14's paths)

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

**At increment 4's review (the user, 2026-12-23, in chat: "Yes"; `E30-log-guise.md`):**

25. **The seas follow the original's under the same rules:** decision 23's chances and sizes are `faithful`'s; by
    `strict-fixed` the original gives every map with normal water a sea, so the custom one does too, of its sizes.

**At increment 4's checkpoint (the user, 2026-12-23, in chat: "Follow the range"; `E30-log-kinds.md`):**

26. **The islands' sea follows the original's range** by the map's size and the rules, as normal water's does, in place of
    decision 13's 50 % on every size; it goes out with increment 6.

**At increment 6's end (the user, 2026-12-23, in chat: "Take 2.15, fairer"; `E30-log-fairest.md`, "The price"):**

27. **Small maps on one level by `strict-fixed` may take 2.15 times** the original's old instructions in the default: a redraw and
    10 recounts, unfairness 14.2 for 16.9. The one size over decision 21's two; it goes out with increment 5's presets.

**For increment 7 (the user, 2026-12-28, in chat: "Use these goals"; the pilots and the draft: `E30-log-verdict.md`):**

28. **The verdict's goals.** 200 new maps × 10 games on S and on M, two players, one town type on both sides, colours
    swapped, by the original, `sod:default` and `sod:fair`, once increment 5 is in. **S:** a start wins more than 7 of 10
    games on at most about 18 % of the maps (a spread of 0.15). **M:** no less even than the original's maps. **Undecided
    after day 112:** at most 5 % on S, 25 % on M. **Over by day 14:** at most 25 % on S, 5 % on M. **L and XL** are only
    reported. (On M a fixed 0.20 was dropped: it had been drawn after seeing the pilot's games.)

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

T2a to T2e; its scope and tasks in `E30-archive.md`, its records in `E30-log.md`. What it left: ADR-0032 built, the
generator chosen in the settings, `packs/<pack>/rmg-presets.toml`, the search in integers judged by the map step 2
draws: 5.8 % for the original's 15.2 % on 4 736 two-player cases.

### Increment 3 — the layout refined (closed 2026-12-22)

T3a to T3d and a cheaper step 13; its scope in `E30-archive.md`, its records `E30-log-{repair,search,kinds,fill,close3}.md`.
Zones of their size and in one piece, a better search with equal starts, a sea or none, rivers and gates that never
refuse a map. **Phase 1 is closed by decision 17's thresholds:** 3.3 % on 4 736 cases (3.1 without the sea, the original
14.0), under the original on every template, nearer its aim on all nine weighted objectives, 0.94 to 1.48 times the
original's old instructions per size. Its open question, the seas, is decision 23.

## Phase 2 — obstacles and objects (decisions 18 to 27)

### Increment 4 — the measures (closed 2026-12-23)

T4a to T4e; its scope in `E30-archive.md`, its records `E30-log-{look,balance,guise,fair,flood,coasts,kinds}.md`. Every
finished custom map is judged, by its starts, its balance (RMG-AIM-020 to -028) and its look (RMG-AIM-040 to -049), and
made again up to four times when it fails; borders and coasts as rough as the original's, seas by the map's size and
the ruleset's flag. The custom maps are **as fair as the original's, not fairer** (both 22.5 % unfair with two players, 0 is fair):
the rest is the objects' and the obstacles', increments 6 and 5. The price, all attempts counted, by `faithful` in
times the original's old instructions: S 1.47 and 1.48 (one and two levels), M 1.10 and 1.14, L 1.24 and 2.03, XL 1.81 and
1.83; L with two levels, a hair over decision 20's two, gets its work anew with increment 6.

### Increment 6 — the fairest of several maps (closed 2026-12-23)

T6a, T6b, T6d; its scope in `E30-archive.md`, its records `E30-log-{fairest,kinds}.md`. A layout gets several finished maps
(redraws, RMG-AIM-030) and the kept one its guards' counts drawn again where that is fairer (recounts, RMG-AIM-031), so
many as the budget lets: the default about twice the original's old instructions, `sod:fair` about six times (decision
21). **The custom maps are fairer than the original's now:** two players 13 for 23 by the default and 6 by `sod:fair` (0 is
fair), three to eight 26 for 35 and 20. The islands' seas follow the original's range (decision 26). Closed without: 8XM8
and "Dragons" on L by `strict-fixed` with a wide sea have now and then no map; how far apart the starts are is the
layout's, no redraw moves it.

### Increment 5 — obstacles (closed 2026-12-29)

T5a to T5e; its scope in `E30-archive.md`, its record `E30-log-thicket.md`. The guards between zones hold: the obstacles are
settled so that nobody walks round them, but where a place has no other way (RMG-AIM-060; two players about 1 map in 900,
seven on "Meeting" with a sea up to 1 in 3, all but one proved forced). A search opens and closes obstacles near guards
under the balance (RMG-AIM-061). **At the default's two times it wins no more than the recounts it takes the time from:** the custom
maps are as fair as after increment 6 (two players −0.1 ± 0.1 of 12.6); in `sod:fair` it adds a little. By `strict-fixed` L with two
levels and XL with one search the layout less and are 2 and 7 points fairer, layouts 0.2 and 0.5 points dearer, the census at
3.99 % of decision 17's 4. The price by callgrind: 1.92 to 2.04 times by both rules, S by `strict-fixed` 2.15 (decision 27).
Open for later: the same trade for `faithful`'s large sizes, which would change the maps the verdict plays.

## The verdict (refined 2026-12-28)

- **7 — Simulated games:** generated maps played by E31's fair computer player on every side (decision 7) with
  `h3 rmg games`, judged by decision 28's goals. The tool and its pilots are there (`E30-log-verdict.md`). The games
  have been running since 2026-12-29 with the build of 8739810a2, increment 5 before its last mends. The merged one makes the
  same maps to the byte: all 1 350 of the seeds played, by the original, `sod:default` and `sod:fair`, S to XL (checked 2026-12-29).

How the goals are read (agent's, fixed on 2026-12-28 **before** any of the verdict's games; `sod:default` and `sod:fair`
are judged each on its own):

- **The maps** are new: seeds from 10 000 on, the same for every generator; no pilot used them. One build plays all.
  `base:faithful`, difficulty Normal, normal monsters, levels and water by the seed, five pairs a map with own game seeds.
- **S, evenness:** the estimated spread (the root of the mean product of different pairs) is at most 0.15.
- **M, evenness:** the spread's square is not above the original's by more than two standard errors of their difference.
  The report says how large a difference this could have missed; "not less even" is not "more even".
- **More even than the original's** is said of a size only where the square is below the original's by more than two
  standard errors.
- **Draws and early ends:** the shares over all games of a size and generator, against the goal's number as it stands.
- **No second try:** more games or other seeds after seeing a result are reported beside it, never in its place. A goal
  missed is reported to the user, its cause sought in the maps, and only then a preset changed.
- **A seed of which a generator gives no map for two** (the original's, about 1 in 200 on S) is left out for all three and
  the next one taken; the report names it. (Added the same day, still before the games, as is the next line.)
- **A game that does not play out** (stuck, hung, crashed) has no score: the judgement stops, and its cause is found
  first. Games with a refused command count and are named.
- **L and XL:** 20 maps × 2 games to day 224. It is run by hand; CI keeps the tool's small tests.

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
