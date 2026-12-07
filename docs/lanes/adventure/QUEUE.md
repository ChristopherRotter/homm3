# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E12 is cut** (2026-12-06, T2, ADV-Q70: `docs/epics/E12-map-objects.md`, decisions 10 to 30, four increments; T1's survey `docs/rules/surveys/E12-objects.md`, the records `E12-log.md`). **Increment 1** (the class rule, the Sign and the Sanctuary) is refined: T3 to T11 in the epic file, T3, T4a and T4b done (2026-12-06), T4c and T5 below; T6 to T11 are written here at T5's checkpoint. E10 and E08 are done (`E10-archive.md`, `E08-log.md`); F1 to F5 done (`QUEUE-ARCHIVE.md`). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`). Check first that a seed still fails on `master`: another lane's change may have moved it.

**E12 T4c — Uland's content flag** (increment 1; E12 decisions 33, 34; `ADV-QUIRK-76`).
**Scope:** a data quirk as Q-0006's (ADR-0007, amendment E04b T8e): (1) the core's registry:
`quirk.content.uland_advanced_wisdom` at the next position (`QuirkFlag(84)` on `master` at T4b's
end; the registry's 85 positions), on in `faithful`, off in `strict-fixed`, every expansion; (2)
`HeroPatch` (`h3-content`'s `pack.rs`) gains `skills` beside `specialty` (a pack format version,
`packs/README.md`), applied by the override's merge; (3) the harvester (`h3-harvest`, the battle
lane's, `cross-lane`): a gap-fill kind for a hero's starting skill levels
(`data_quirks.hero_skills`: flag, quirk, hero, the fixed skills, sources), its entry in
`data/gapfill.toml` (Uland: Wisdom 1, Ballistics 1), `packs/base/core.toml`'s `[[hero_override]]`
and both profiles' lines, regenerated; (4) the re-hash: the core hash in every profile, every
lane's goldens, battle replays, bots' records and hash literals (skill `homm3-rerecord-replays`;
E09 T76's record in `E09-log.md` is the model); (5) `ADV-QUIRK-76`'s flag line made current and
its test (`h3-pack`'s `the_data_quirks_are_fixed_in_strict_fixed`), the README's quirk count if
it names one. Branch `shared/e12-t4c`, label `cross-lane` (the user's consent: decision 34); the
battle, town, ai and server lanes told. **Depends on:** nothing. **Status:** ready.

**E12 T5 — increment 1's design note and drafts, at the user's checkpoint** (ADV-Q71; decisions
6, 10, 22 to 25, 29). **Scope:** `E12-design.md` §1 onwards: the Sign's and the Sanctuary's kinds
(entered, not from above, a message event at each visit); the Sanctuary's passage (the owner test
meanwhile, MOB-1-6; `reach`, `MoveHero`, the computer's search in every mode; what the mover
learns); the import's class rule (each class typed, scenery by the decoration data harvested from
0x63A854 into the adventure part, a hero or a boat, the listed blockers 83, 215, 27, 37, 15 until
their increments and 57, 36 under a new stub to E09 increment 8, else an `ImportError`; CT-60
amended; `import::in_static_layer` with `h3_map::pictures`); decision 29 (a) in the passage task;
the versions (map import, adventure part); the security lines; increment 1's exit criteria and
rounds (T6 to T11 as sketched in the epic, re-cut if the note shows a better seam); the drafts
`docs/lanes/adventure/adr-drafts/0015-`, `0016-`, `0029-e12-increment-1.md`; the client lane's
point (4) (a loaded game's human flags, a seam) asked at the checkpoint. **Inputs:** survey §3,
§5.3; E12 decisions 10 to 30. **Depends on:** nothing (T3, T4 may come first). **Status:** ready.

## Inbox

- 2026-12-07 (the town lane, E09 T78a and T78b, `town/e09-t78`, one `cross-lane` pull request
  with the user's consent (E09 decision 300); **for your review, nothing to do**): Town Portal is
  cast (the town epic's design note §144 and §154, their As built). In your crates:
  `AdventureSpell::targets` and `untargeted` now mean "at some mastery", `targets_at(mastery)` the
  cast's own (Town Portal's from Advanced, `PORTAL_CHOSEN_FROM`); `built` and
  `AdventureRuleset::bound_spell` are gone; `CastError` gained `NoTown`, `Occupied`,
  `NotDestination` (`NoPoints` is Town Portal's too); the new module `state/portal.rs`;
  `GameState::check_cast`, `legal_casts` and `cast_targets` read `targets_at`; `cast` calls the
  town lane's `town::travel::portal_arrival` after the spell points. The plans' oracles
  (`play.rs`' `accepted_casts`, `accepted_targets`; `view.rs`' `targets_hidden`) know Town Portal.
  T78b: `AdventureSpell::ALL` six (Town Portal the env's sixth cast code, `h3-sim`'s action
  encoding v28: every entry from `TOWN_MARKET` on +8), `from_key` reads `ALL`; `ADV-STUB-20`
  lifted (its entry and markers gone; GAM-VIC-014's summary names Town Portal's arrival).

- 2026-12-06 (`map-client-sub1`, E24 M6 T3b1, `map-client/e24-m6-t3b1`; **a question for the
  user, nothing to do yet**): **MCL-Q204**, every hero's Catapult. The original gives every hero
  the Catapult at position 16 (the type's artifacts or a map's customised ones alike: seven of the
  hero screen's recordings showed it where the engine's hero wears nothing); the engine gives none
  (the base pack's `catapult` is `pending: E08-E10`; a map's Catapult is kept). Recommended (a):
  the engine gives each new hero its Catapult (GAM-HER-001 amended, a state hash bump), as a
  `cross-lane` task of the sub-lane with the user's consent, before the hero screen's moves
  (T3c). Until then the screen's situations give it in the map.
