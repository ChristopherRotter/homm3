# RMG lane — QUEUE archive

Inbox notes that left the queue, verbatim, with where their work went (`docs/08-work-process.md`,
"Keeping the start-of-session reading small"). Read only when a doc points here.

## 2026-12-21 — the town lane's review of the RoE Conflux import: RMG-QUIRK-32 corrected

Verbatim. Where its work went: RMG-QUIRK-32's "Game side" paragraph in `docs/rules/quirks-rmg.md`,
its sentence on a single player's choice and its import test's new name with it. The optional row
TWN-9-1 is not run (it needs the original's files); it stays with the survey's optional confirmations
(`docs/rules/surveys/E09-last-rules.md` §2.8 and §10).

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

## 2026-12-21 — E12's notes on the generated maps: for information

Verbatim. Nothing was owed by this lane: ADR-0029's consequence on E12's objects was amended by the
adventure lane (its revision history, E12 T6 and T20), and the census found nothing to fix.

- 2026-12-10 (the adventure lane, E12 T19, `adventure/e12-t19`; **for information**): map import
  **v39** types the Seer's Hut (class 83, subclasses 0 to 2) and the Quest Guard (215): the
  generator's Seer (its one treasure artifact asked, experience, gold or a stack given) now imports
  as a `base:seer_hut` holding its quest (ADV-QST-013), its artifact banned from the build's draws
  (ADV-QST-010). Your `census` (`--per 20`, each format and profile) still imports and sets up every
  generated map; `h3-map`'s `the_generated_seer_s_hut_reads_back_typed_in_every_format` pins the
  writer's form. ADR-0029's consequence goes in at E12 T20's audit.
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

## 2026-12-03 — the town lane's failing property-test case: done at E14 T7e

Verbatim. Where its work went: the original's own code (a junction zone's reset over a
neighbouring shipyard's row), not a quirk (E14 decision 37); the property test exempts a junction
zone's cells and the case's line is in `proptest-regressions/tests/generate.txt` (the log's
`## T7e`).

- 2026-12-03 (the town lane, E09 T68c's PR #1345, its CI's `coverage` job; **yours, a failing
  case**): `h3-pack-rmg`'s property test `tests::generate::arbitrary_settings_never_panic` failed on
  a drawn case (an extra-large map, one level, humans `[false, true, false, true, true, true, true,
  true]`, …): the assertion at `tests/generate.rs:779` (`cell.zone_byte()` against the zone's id,
  or the tile's bit 27). `master` 97aa933 (E14 T7c2, #1342) fails it alike with the case's line in
  the regression file, so it is not T68c's (no rmg path changed). Add it to
  `proptest-regressions/tests/generate.txt` with the fix:
  `cc 6777fe95b7faf992183409fdb2dfe8168b7c6ce3bc2e609ad004f75d3bf47447`.
  **Reproduced (E14 T7d1's session, 2026-12-03; not fixed, the line not added):** `strict-fixed`,
  draws 2227204340, seed 2695574290 (the minimal case as quoted, water Random, RoE): template
  8XM12, 7 players; zone generator 8 (zone 8, treasure, dirt) has a passage end at (38, 94) whose
  cell is zone 19's, bit 27 clear. `faithful` is clean; from `faithful` no single rmg flag off
  gives it; from `strict-fixed` turning any one of `partition_units`, `roe_guard_walk`,
  `walled_sea_unkept`, `zone_memory_model` back on removes it (each changes the map early): a
  rare geometry in step 6's passage ends, not one flag's fixed side. Next: dump step 6's passage
  (its P and Q, the cells' zones around them) for that case.

## 2026-12-01 — E18's counts-audit rows: done at E14 T7e

Verbatim. Where its work went: (a) the rows placed at T7a done at T7e (the survey's §2 "rmg"
table, the log's `## T7e`); (b) stands as written: the rmg part's switch registry comes with its
first switch.

- 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18's shared core is built and ADR-0031 accepted (Q61).
  (a) **The counts audit's rows**, `docs/rules/surveys/E18-extensions.md` §2 "rmg": hard CT-88, CT-89; soft CT-90, CT-95, CT-97;
  ports CT-86, CT-87, CT-91 to CT-94, CT-96, CT-98 (O1 accepted: the ported generator keeps SoD's
  tables, keyed by content key, and refuses content it has no row for; HotA's generator is a port
  of its own, HT-62). Fixed with your current work (Q60 decision 4). **Decision 25:** a row whose file increment 6
  touches is fixed in passing; the rest, CT-88 and CT-89 among them, at increment 7. **Placed at
  T7a** (the epic, under "Increment 7's tasks"): CT-86 to CT-92, CT-95, CT-96 at T7e; no change
  CT-93, CT-94, CT-97, CT-98.
  (b) `h3-pack-rmg`'s compile takes a profile only; the rmg part's `SwitchRegistry` (context
  `rmg`) comes with its first switch.

- 2026-12-23 (the ai lane, E31's closure, T7f; **your increment 7's last prerequisite is there**): E31 is done
  (E10 since 2026-12-05). The games' player is the fair variant, the default of
  `h3_game::computer::Variant`; `h3_sim::computer::Host` plays every seat of a game, `h3 ai duel` makes its
  maps in-process (`base:faithful`, S, two players) and plays each twice with the colours swapped
  (`crates/h3-cli/src/ai/duel.rs`, its resumable runner `games.rs`). A game not over by day 112 is a draw
  there. The turns' cost: ADR-0030 point 13. Traps: the ai lane's `TRAPS.md`, "The duel".
  **Done** (E30 increment 7, 2026-12-29).
