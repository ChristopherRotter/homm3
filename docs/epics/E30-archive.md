# E30 — archive: closed increments

Moved out of `E30-custom-map-generator.md` verbatim when an increment closes. Each task's full record
is in `E30-log.md` (grep its id).

## Increment 1 — closed 2026-12-21 (the checkpoint, RMG-Q5)

Its exit, checked: (a) `LayoutMeasure`, RMG-AIM-001 to -011 with tests; (b) `E30-baseline.md`; (c) the
example `lab`, the log's `## T1c`; (d) the draft accepted.

### Increment 1 — the objectives, the baseline and the lab (refined)

Scope: phase 1's objectives defined and measured on the original's own layouts (the baseline E30 must
beat), the input's approach transcribed in the lab and scored against it, and the ADR draft for the
objective generator. No change to what `generate` makes.

- **T1a — The objectives measured:** done (2026-12-21; `E30-log.md`, `## T1a`): `h3_rmg::LayoutMeasure`
  at step 6's end, eleven objectives RMG-AIM-001 to -011; the target share by the base size's square.
- **T1b — The baseline:** done (2026-12-21; `E30-log.md`, `## T1b`):
  `docs/rules/surveys/E30-baseline.md`, its tool `h3-pack-rmg`'s example `layouts`.
- **T1c — The lab:** done (2026-12-21; `E30-log.md`, `## T1c`): `h3-pack-rmg`'s example `lab` over
  `Trace::lay_out` (`h3-rmg`'s feature `lab`, off in play); its `hybrid` (the input's connectivity
  stage, then an annealing on the objectives, four tries measured at step 6) halves the original's cost
  within the budget.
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

## Increment 2 — closed 2026-12-22 (the checkpoint, RMG-Q6)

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

## Increment 3 — closed 2026-12-22 (decision 17's thresholds met, `E30-log-close3.md`)

### Increment 3 — the layout refined (cut 2026-12-22, RMG-Q6)

Scope: the two prototypes that won in the lab, ported in this order, and decision 15's sea.

- **T3a — The borders' repair** *(done, `E30-log-repair.md`)* in step 2, for objective maps (`e30/borders`, its record's "For the port"):
  the zones' sizes with the sea's target, the islands' coasts, the rivers' rule, the gates' ground.
- **T3b — The search's next step** *(done, `E30-log-search.md`)* (`e30/optimisers`, its record's "For the port"): the starts by `embed`, two
  levels drawn one at a time, the soft misses; then the small weight for equal starts.
- **T3c — The sea drawn first** *(done, `E30-log-kinds.md`)* (decision 15; the lab's `--tune kinds=0.6,bare=1`).
- **T3d — The budget again, the census, the checkpoint** with decision 17's thresholds.

## Increment 4 — closed 2026-12-23 (its review's findings mended; what it asks the user: the islands' seas)

### Increment 4 — the measures (started 2026-12-22, decisions 18, 19, 22, 23 and 25)

Scope: a finished custom map is judged, by its balance and its look, and made again when it fails.

- **T4a, T4b — The research: done** (`docs/rules/surveys/E30-look.md`, `E30-balance.md`; `E30-log-look.md`, `-balance.md`).
- **T4c — The balance: done** (`E30-log-fair.md`): the loop of attempts (RMG-AIM-029), `Fairness` in the presets, the
  report, templates that cannot seat every player passed over, one cap on a whole run's work; the floods at a
  fraction of their price with the same numbers (`E30-log-flood.md`).
- **T4d — The look: done** (`E30-log-guise.md`): the statistics in integers, their tables in the packs, one for each of the
  original's two kinds of maps, the limit.
- **Rougher borders and coasts: done** (`E30-log-coasts.md`): the look's largest gap closed.
- **T3c, second part — The seas: done** (`E30-log-kinds.md`): chance and size by the map's size and by `partition_units`.
- **T4e — Review, price: done** (2026-12-23). An independent review found two serious faults (the look under
  `strict-fixed`, a player with neutral towns only) and three small ones, all mended with tests.

## Increment 6 — closed 2026-12-23 (its review's four findings done)

### Increment 6 — objects (decisions 21 and 26; `e30/fairest`, `e30/seas`)

Scope: several finished maps of one layout, the fairest kept.

- **T6a, T6d — Redraws: done** (`E30-log-fairest.md`): steps 4 to 15 made again on the same layout, two more while all are
  refused, before a new attempt.
- **T6b — Recounts: done:** the kept map's guards counted again, one in six at a time, kept where fairer.
- **T6c — Cheaper recounts: tried and left out,** dearer on most sizes.
- **The numbers in the presets** by size, levels and `partition_units`; `sod:fair`; one cap on a run's work holds them too.
- **Step 6's seal** goes over what was painted since its last pass alone: the same maps, islands 10 to 20 % cheaper.
- **The islands' seas** by the original's range (decision 26) and land kept for the starts (`E30-log-kinds.md`).
- **Review: done** (2026-12-23): two medium and two small findings, two mended, two written into the rules.

## Increment 5 — closed 2026-12-29 (two reviews, their findings mended)

### Increment 5 — obstacles (decision 24; `e30/thicket`)

Scope: the guards between zones hold, and the obstacles near guards searched under the balance.

- **T5a — The passages hold: done** (`E30-log-thicket.md`): between steps 12 and 13 the plan of the obstacles is settled so that no
  step 6 monster or Border Guard is walked round (RMG-AIM-060), a switch in the preset.
- **T5b — The moves: done:** after the recounts obstacles near guards are opened, closed or grown anew and stay so where the map is
  fairer (RMG-AIM-061).
- **T5c — Merged with increment 6: done;** the moves count in the cap on a run's work.
- **T5d — What the moves are worth: done:** by other armies, three to eight players, `strict-fixed`, `sod:fair`. About 50 recounts
  first, then moves.
- **T5e — The ways round that stayed, the presets' table: done:** what is left is forced; the numbers by size, levels and rules at
  the price of decisions 21 and 27; less search for the layout on two `strict-fixed` sizes.
- **Reaction–diffusion: tried in the lab and left out** (`E30-log-obstacles.md`, on its branch).
- **Reviews: done** (2026-12-23 and 2026-12-29): nine failing cases in the first, one rare way round and a price too low in the
  second, all mended with tests.

## Increment 7 — closed 2026-12-29 (both presets meet decision 28's goals)

### The verdict (refined 2026-12-28)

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

The tasks, each with its section in `E30-log-verdict.md`:

- **T7a — The pilot: done** (2026-12-23): `h3 rmg games`, 5 716 games; the draft of the goals. Two errors of its own
  (shared game seeds, the spread's estimate) mended in T7b.
- **T7b — The lower colour's start and the first mover: done** (2026-12-28): neither has an advantage
  beyond the error; the pilots' games with own seeds.
- **T7c — The judgement: done** (2026-12-28): `h3 rmg games --judge` by decision 28's goals, builds told apart.
- **T7d — The verdict: done** (2026-12-29): the goals' table, four questions answered from the results.
