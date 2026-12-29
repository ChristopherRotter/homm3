# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E33 M1, the survey and the measurement** (`docs/epics/E33-simultaneous-turns.md`; its decisions 1 to 17 bind; docs only but T5). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`). The survey is `docs/rules/surveys/E33-hd-multiplayer.md`; HD's DLLs are read as `HotA.dll` was (E29 decision 5, `docs/exe/README.md`), staged from `D:\Heroes3\HoMM 3 HotA` into `original-data/`, their sizes and SHA-256 written down; never a listing or a text of HD's.

- **T1 — HD's simultaneous turns, read.** *Scope:* the epic's T1; start at the names of the contact checks in `HD_HOTA.dll` and the heroes' pools (`HeroesEnabledForSimTurnsPools`, also in `HotA.dll`). *Acceptance:* each place where HD tests contact, with its address and what counts; the setting's range; computers' place in the day; whatever cannot be found named as open. *Depends on:* nothing. *Status:* ready.
- **T2 — The timers, read.** *Scope:* the epic's T2; `HD_HOTA.dll`, `HD_SOD.dll`. *Acceptance:* a table of the two timers' parts with their ends, beside `docs/epics/E16-timer-survey.md` §10; the server lane's inbox told. *Depends on:* nothing. *Status:* ready.
- **T3 — The Tournament Rules and the start options, read.** *Scope:* the epic's T3; `HW_SOD.dll` first. *Acceptance:* a row per rule: condition, numbers, adapter, owner, form. *Depends on:* nothing. *Status:* ready.
- **T4 — What two players can both write.** *Scope:* the epic's T4; `h3-game`'s and `h3-adventure`'s commands and turn steps. No original file. *Acceptance:* a row per command kind and step, checked against the enums; each write outside the bound with a proposal. *Depends on:* nothing. *Status:* ready.
- **T5 — The waiting, measured.** *Scope:* the epic's T5; a prototype in `h3-cli`'s `src/adventure/`, the games by `h3 ai sweep`'s runner (`ai/games.rs`, the ai lane's: used as it is, or changed `cross-lane` with the user's consent). *Acceptance:* the four variants' numbers per day, player count and map size in the survey, reproducible by one command. *Depends on:* T4. *Status:* blocked (T4).
- **T6 — The checkpoint with the user.** *Scope and acceptance:* the epic's T6. *Depends on:* T1 to T5. *Status:* waiting (for the user, after T5).

E12 and every epic before it are done (`docs/epics/E12-archive.md`, `E12-log.md`, `E08-log.md`, `E10-archive.md`; F1 to F5: `QUEUE-ARCHIVE.md`).

## Inbox

- 2026-12-29 (`map-client-sub1`, E24 L5b, `cross-lane`; **changed in your paths, for your review; nothing to do**):
  what a player knows of a find or the Pyramid is now **as its team's own last visit left it** (ADV-VIS-006;
  `Visits::saw_emptied`, `AdventureState::saw_emptied`): one that another team empties since stays "not
  emptied" in its observation until its next visit, and nobody is told of it at that moment, where the live
  state told a seat that a hero it cannot see stood there. The original's hint reads the visit's bit alone
  (E24-design.md §4.11). A bank's looting stays live, as its hint's guards. The state's hash has it only where a
  player knows an emptied object it did not see emptied, so no version and no replay moved. With it: a
  Cartographer bought tells its visitor so (`NothingGained`, ADV-VIS-001), and an artifact the map places is
  named in the observation as a random one's draw is (ADV-PIK-007).

- 2026-12-29 (the hota lane, #1852's CI): `h3-map`'s `every_step_keeps_the_commands_invariants` fails
  on plain `master` (cc63c9947) with the seed
  `cc 4f350f9e39a1893631ebb889bc3cd3570dea1be680cbb10dca2a93df76ca7495`: "a battle at (3, 5, 0)"
  (`tests/play.rs`, the ADV-GAR-005 check): the battle is anti-magic, the garrison the check finds
  under the tile before the command is not one, or none. The check or the engine: not looked into.
  1.7 s with `PROPTEST_CASES=1` once the line is in `proptest-regressions/tests/play.txt`.
- 2026-12-28 (the map client lane, E24 M8, MCL-Q189 (a), `cross-lane` with the user's consent; **changed in your
  paths, for your review; nothing to do**): **`MoveHero` and `Walk` take a path whose last step alone the points left
  do not pay** (ADV-MOV-006): the hero walks the steps before it and his points are 0, as the original's walk
  (0x480864). `state.rs`'s `plan_by` and `end_move`, `PlanEnd::Unpaid` (`state/walk.rs`; a held walk's end, a new tag in
  the hash of such a walk alone), `AdventureOutcome::dropped` 1. A flyer's and a water walker's path is refused as
  before but for a move of one step. `Reach`, `legal_commands` and `move_points` are unchanged, and no replay, hash or
  bench moved. Tests: `state/tests/unpaid.rs`, `events.rs`, `h3-game`'s `tests/walks.rs`; `h3-map`'s play property knows
  such a step.
- 2026-12-28 (the town lane, `town/inbox-2026-12-28`, `cross-lane`; **changed in your paths, for your
  review, nothing to do**): the adventure state hash v37 (each town's place in its owner's list,
  TWN-LST-001, in the merchants' block: no fork pays), `AdventureState::new` lists the towns; a side
  without a hero is loose in every profile (GAM-BAT-001, `ADV-QUIRK-92`'s entry: heroes alone).
- 2026-12-28 (the battle lane, `battle/inbox-2026-12-28-obstacles`, `cross-lane` as the user's request of MCL-Q49 needs;
  **changed in your paths, for your review; the replays below**): **a map battle's obstacles are the original's for the
  tile** under `ADV-QUIRK-5` (`faithful`; GAM-BAT-001, BAT-GEO-004, `docs/formats/installation.md` §7.66). `h3-game`'s
  `state/battle.rs`: `tile_seed` became `tile_draws(tile, hidden)`, the original's `rand` (`h3_kernel::rng::CrtRand`)
  seeded from the tile, one draw taken for a shown battle's opening sound and none for a hidden one, given to
  `h3_battle::generate_original_obstacles`; `strict-fixed` draws as before. So a tile has one layout for its shown
  battles and another for its hidden ones, as in the original. No format, hash version or player's stream moved.
  45 golden replays did, all `faithful`: 13 by checkpoints inside a battle alone; in 32 a recorded battle move went to
  a hex an obstacle blocks now, and they were mended as D-5's were on 2026-12-01, every map command unchanged
  (`crates/h3-cli/tests/adventure_replays.rs`, "The original's obstacles", names each).
  Twelve of your workloads were re-baselined with it (-12.4 % to +13.6 % against `master`): their random games changed
  course, the code did not slow (with the old draw put back, all twelve measure `master`'s count within 0.03 %).
