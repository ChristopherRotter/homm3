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
