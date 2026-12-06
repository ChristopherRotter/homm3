# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E12 is cut** (2026-12-06, T2, ADV-Q70: `docs/epics/E12-map-objects.md`, decisions 10 to 30, four increments; T1's survey `docs/rules/surveys/E12-objects.md`, the records `E12-log.md`). **Increment 1** (the class rule, the Sign and the Sanctuary) is refined: T3 to T11 in the epic file, the first three below; T6 to T11 are written here at T5's checkpoint. E10 and E08 are done (`E10-archive.md`, `E08-log.md`); F1 to F5 done (`QUEUE-ARCHIVE.md`). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`). Check first that a seed still fails on `master`: another lane's change may have moved it.

**E12 T3 — the small fixes** (increment 1; E12 decision 30; no rule moves, no design needed).
**Scope:** (1) the scoped coverage gate's regions of the lane's crates, executed today only by
`h3-protocol`'s tests: a unit test in the owning crate for each (`h3-adventure`'s
`state/flags.rs` 59 and `state/rewards.rs` 652, `h3-game`'s `state/cast.rs` 161, `h3-heroes`'
`spells.rs` 325 and 339; measured with `cargo llvm-cov test -p h3-protocol`, the lines may have
moved); the trap in `TRAPS.md` then names only the town lane's two modules (its inbox has them).
(2) The client lane's E27 M4 T6 points (1) to (3) (`QUEUE-ARCHIVE.md`, "Inbox notes placed by
E12 T2", 2026-11-21): a `Replay` apply that returns the state, with `verify`'s checks in its order
(`h3_sim::adventure::replay`), for the client's `save::load`; `ReplayError::Incompatible`'s
wording for the players' choices and the map (not "replay header mismatch"); the two "format v4"
comments in `h3-files`' `adventure/mod.rs`; the client lane told. **Depends on:** nothing.
**Status:** ready.

**E12 T4 — the ledger task** (increment 1; E12 decisions 26, 30). **Scope:** (1) T-33 (the town
lane, 2026-12-01: the Kingdom Overview dismisses a visitor's last stack; the engine never does,
ADV-ARM-004): an `ADV-QUIRK` row, fixed by construction; (2) WOG-Q5 (2) (the wog lane,
2026-12-01: stale maximum movement points and route lengths; the Stables in the days' count; a
University's visit registered; the Refugee Camp's Pikemen; Uland's Advanced Wisdom): each checked
in the engine, a flag on in `faithful` (off in `strict-fixed`) where the engine keeps SoD's
behaviour and should, else a ledger row; an ambiguous class the user's; ERA's `CHANGELOG.md`
(`original-data/wog/era-2.304/` on the PC, facts only, E35 decision 7) staged at the start;
(3) GAM-BAT-003 and ADV-VIS-008 `verified` by batch TWN-4's rows TWN-4-3, -4, -7 (the town lane,
2026-11-19); (4) MCL-Q203's row (decision 26: the engine sells a War Machine Factory's machine
to a hero with 64 artifacts in its backpack). **Inputs:** the notes in `QUEUE-ARCHIVE.md`,
"Inbox notes placed by E12 T2"; `docs/rules/quirks-adventure.md`; `docs/rules/surveys/E35-wog.md`
§4.3, §5.3. **Depends on:** nothing. **Status:** ready (a flag is a `shared/` pull request, the
core's quirk registry).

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

- 2026-12-06 (the town lane, E09 T78a, `town/e09-t78`, `cross-lane` with the user's consent
  (E09 decision 300); **for your review, nothing to do**; the pull request opens with T78b):
  Town Portal is cast (the town epic's design note §144 and its As built at T78a). In your crates:
  `AdventureSpell::targets` and `untargeted` now mean "at some mastery", `targets_at(mastery)` the
  cast's own (Town Portal's from Advanced, `PORTAL_CHOSEN_FROM`); `built` and
  `AdventureRuleset::bound_spell` are gone; `CastError` gained `NoTown`, `Occupied`,
  `NotDestination` (`NoPoints` is Town Portal's too); the new module `state/portal.rs`;
  `GameState::check_cast`, `legal_casts` and `cast_targets` read `targets_at`; `cast` calls the
  town lane's `town::travel::portal_arrival` after the spell points. The plans' oracles
  (`play.rs`' `accepted_casts`, `accepted_targets`; `view.rs`' `targets_hidden`) know Town Portal.
- 2026-12-06 (the town lane, E09 T77b, `town/e09-t77b`, `cross-lane` with the user's consent
  (E09 decisions 274, 298); **for your review, nothing to do**): your crates changed for
  increment 8's data (the town epic's design note §142, §143 As built). **Adventure part v29**:
  `AdventureSpell::TownPortal` (code 5, outside `ALL` until E09 T78 builds its cast; `built`,
  `AdventureRuleset::bound_spell`; `adventure_spell` answers none for it, the sources leave it
  out; `state/spells.rs` refuses one handed to it with `CastError::NoPoints` as `ADV-STUB-20`'s
  stand-in), `SpellParams::portal_points`, `ObjectKind::Obelisk` (tag 53, `effect` none until
  T80; the base pack's last type, so AB's and SoD's types move by one), `AdventureParams::
  obelisks` (48, required with an Obelisk). **Map import v34**: `MapSetup::grail`
  (`GrailSetup`; the Grail no static object, `in_static_layer` names 36), class 57 typed. The 169
  goldens re-recorded from their own commands (headers; 48 final hashes moved by the type ids, no
  command rejected); the bots' records' engine line.

- 2026-12-06 (`map-client-sub1`, E24 M6 T3b1, `map-client/e24-m6-t3b1`; **a question for the
  user, nothing to do yet**): **MCL-Q204**, every hero's Catapult. The original gives every hero
  the Catapult at position 16 (the type's artifacts or a map's customised ones alike: seven of the
  hero screen's recordings showed it where the engine's hero wears nothing); the engine gives none
  (the base pack's `catapult` is `pending: E08-E10`; a map's Catapult is kept). Recommended (a):
  the engine gives each new hero its Catapult (GAM-HER-001 amended, a state hash bump), as a
  `cross-lane` task of the sub-lane with the user's consent, before the hero screen's moves
  (T3c). Until then the screen's situations give it in the map.
