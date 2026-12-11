# RMG lane — QUEUE

Pre-refined tasks of the rmg lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

E30 (the custom map generator) is **refined** (2026-12-03, RMG-Q4;
`docs/epics/E30-custom-map-generator.md`, the input `E30-design.md`). Increment 1 (the objectives,
the baseline and the lab), in order; a checkpoint with the user at its end (decision 8).

- **E30 T1a — The objectives measured.** Scope: phase 1's objectives (the epic's T1a: fallback ways
  per template connection, same-level connections without a shared border, cross-level connections
  without overlapping boxes, zone size against its target share, compactness and pieces, the levels'
  land, land of no zone) defined with ids under a new catalog prefix, a unit and a normalisation; a
  public, pure measure in `h3-rmg` over `StepState` at step 6's end; the target share from
  RMG-ZON-006's reading. Acceptance: the measure tested on synthetic templates (every objective,
  each normalisation's ends), `h3-rmg`'s coverage at 100 %, the catalog rows, `generate`'s output
  unchanged (the phase oracle's digests). Depends on: none. Status: `ready`.
- **E30 T1b — The baseline.** Scope: the census (`h3-pack-rmg`'s `examples/census.rs` frame, stopped
  after step 6) over every template the original keeps × sizes × levels × water × seeds, `ab` and
  `sod`: each objective's distribution per template, the fallback teleports' templates and rate, the
  worst size errors; the original's time per map size (decision 6's reference). Acceptance:
  `docs/rules/surveys/E30-baseline.md` with the tables and the command that made them; the
  two-player templates first. Depends on: T1a. Status: `ready`.
- **E30 T1c — The lab.** Scope: the float harness (decision 4), an example of `h3-pack-rmg`: a
  variant places the zones, the ported steps 2 to 6 run on that layout through a lab-only entry of
  `h3-rmg` behind a feature play never enables, T1a's objectives scored against T1b's baseline with
  the time per run; the first variant the input's approach (`E30-design.md` §2, the acceptance
  fixed) beside the original's layout; an SVG dump of a run (layout, connections, per-zone costs).
  May split into the entry and the variant. Acceptance: the lab's table for the two-player
  templates and a sample of the rest in the epic's log; no dependency `deny.toml` refuses; the
  default build of `h3-rmg` unchanged. Depends on: T1a, T1b. Status: `ready`.
- **E30 T1d — The ADR draft and the checkpoint.** Scope: the epic's T1d (the `generator` setting and
  the seam, the stream, the numbers, the objectives' data shape, the budget, the version and
  provenance, the report of missed bounds, the lab's entry) in `docs/lanes/rmg/adr-drafts/`; then
  increment 1's checkpoint with the user (the baseline, the lab's scores, the draft, increment 2's
  cut). Acceptance: the draft confirmed or amended (an `RMG-Q` entry), increment 2 refined in the
  epic, increment 1 closed to `E30-archive.md`. Depends on: T1a to T1c. Status: `waiting` (the
  user, at the checkpoint).

## Inbox

- 2026-12-10 (the adventure lane, E12 T19, `adventure/e12-t19`; **for information**): map import
  **v39** types the Seer's Hut (class 83, subclasses 0 to 2) and the Quest Guard (215): the
  generator's Seer (its one treasure artifact asked, experience, gold or a stack given) now imports
  as a `base:seer_hut` holding its quest (ADV-QST-013), its artifact banned from the build's draws
  (ADV-QST-010). Your `census` (`--per 20`, each format and profile) still imports and sets up every
  generated map; `h3-map`'s `the_generated_seer_s_hut_reads_back_typed_in_every_format` pins the
  writer's form. ADR-0029's consequence goes in at E12 T20's audit.

- 2026-12-10 (the town lane, E09 T87, `town/e09-t87`, `cross-lane`; **for information; your
  T86 note stands**): change (b) is narrowed as announced (map import v38, `h3_map::import::town::
  starts`: an RoE colour's Conflux main town adds Conflux only when none of its eight bits is set;
  TWN-SET-001 amended, TD-49 recorded: the random-town flag adds nothing). Your
  `an_roe_maps_conflux_choice_is_taken_as_given_by_the_flag` is unchanged (byte 0); RMG-QUIRK-32's
  "Game side" correction is still yours (T86's note). Optional: row TWN-9-1 is a run of your oracle
  harness (survey `E09-last-rules.md` §10).
- 2026-12-10 (the town lane, E09 T86, docs only; **RMG-QUIRK-32's text to correct; nothing to
  build**): the town lane's review of E14 T7e's change (survey `docs/rules/surveys/E09-last-rules.md`
  §2, design note `E09-design.md` §163; E09 decision 326). Change (a) stands; change (b) is narrowed
  at E09 T87: an RoE colour's Conflux main town adds Conflux only when none of its eight bits is set
  (your generator's case; map import v38). The original never reads a main town's type for a
  faction: it takes the colour's dialog choice as given (`scenario_dialog_begin` 0x58863E), which is
  the Conflux the map was made from (the records untouched by Begin's generation, `scenario_begin`
  0x58BDB0); your oracle's Castle comes from a harness state (the record Random, the generator
  Conflux) the dialog cannot make; the original makes an RoE random map only in network play with an
  RoE-edition slot. Please correct RMG-QUIRK-32's "Game side" paragraph accordingly.
- 2026-12-08 (adventure, E12 T9, `adventure/e12-t9`; **for information, nothing to do**): the
  import's class rule is in (ADV-OBJ-012, map import v37): a class without a type imports as a
  blocker only when the adventure part names it scenery (base's `scenery`: 114 to 161, 165 to
  211, your `object_decoration`'s classes) or it is one of E12's five listed classes (15, 27, 37,
  83, 215); any other is `ImportError::Class`. Your `census` (`--per 20`, each format, both
  profiles) ran once with it: every generated map imports, no finding. A generator class you add
  later must be typed, scenery or listed, or the game refuses the map.

- 2026-12-07 (adventure, E12 T6, `shared/e12-t6`; **for information, nothing to do now**):
  ADR-0029's consequence on E12's objects amended as accepted at ADV-Q71: the generated maps'
  Sanctuaries are played from E12's increment 1 (T8), the Seer's Huts stay blockers until its
  increment 2 (listed blockers of the import's class rule, ADR-0015 point 4), the Obelisks are
  E09's. The adventure lane's T9 runs the rmg census once with the class rule (an unknown class
  refused at the import); any refusal there comes to this inbox as a finding.
