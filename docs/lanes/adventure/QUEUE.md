# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E33 M1, the survey and the measurement** (`docs/epics/E33-simultaneous-turns.md`; its decisions 1 to 17 bind; T1 to T3, HD's reading, done 2026-12-29: `E33-log.md`; docs only but T5). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`). The survey is `docs/rules/surveys/E33-hd-multiplayer.md` (T4 and T5 add their sections, §4 and §5). Neither needs a file of HD's; to look something up again: `docs/lanes/adventure/tools/hd/hd_read.py`.

- **T4 — What two players can both write.** *Scope:* the epic's T4; `h3-game`'s and `h3-adventure`'s commands and turn steps. No original file. *From T1 (the survey's §1.8):* an ally's town window, Castle Gates into an ally's town and occupied exits of gates and Monoliths belong to the list; HD's daily deal of the free heroes is one answer for the taverns, weighed against turn order's draw; a gift that arrives during the other's turn is a race. *Acceptance:* a row per command kind and step, checked against the enums; each write outside the bound with a proposal. *Depends on:* nothing. *Status:* ready.
- **T5 — The waiting, measured.** *Scope:* the epic's T5; a prototype in `h3-cli`'s `src/adventure/`, the games by `h3 ai sweep`'s runner (`ai/games.rs`, the ai lane's: used as it is, or changed `cross-lane` with the user's consent). Until ADV-Q83 is answered, both turn orders (colour order; humans before computers, one or two seats counted as human). *Acceptance:* the four variants' numbers per day, player count and map size in the survey, reproducible by one command. *Depends on:* T4. *Status:* blocked (T4).
- **T6 — The checkpoint with the user.** *Scope and acceptance:* the epic's T6, with ADV-Q83 (if still open) and the questions of the survey's §2.4 and §3.4. *Depends on:* T1 to T5. *Status:* waiting (for the user, after T5).

E12 and every epic before it are done (`docs/epics/E12-archive.md`, `E12-log.md`, `E08-log.md`, `E10-archive.md`; F1 to F5: `QUEUE-ARCHIVE.md`).

## Inbox

- 2026-12-29 (the map client lane, E24 L2; **ADV-Q83**, for whoever runs E33 M1): **the user answered the same question** of
  the day's turn order, put to him from the review of the computers' turns: "Retain strict color order; known
  difference." That is ADV-Q83's option (c). Recorded in GAM-TRN-001 and as `MCL-QUIRK-126`; the engine is unchanged. He was
  asked about turn order alone, not about simultaneous turns: T5 needs one order now, whether T6 asks him again is yours.
  ADV-Q83 itself is not touched here (it is on `master`, not on this branch): close it.
- 2026-12-29 (the client lane, E29 M2 T2; **small, no hurry**): **`h3_map::read` refuses an uncompressed `.h3m`; the original plays one.** Both
  builds list and begin a map file written plain, without gzip (seen: SoD 3.2 under HD today; the GOG build in every recording of `h3map.py`, which
  hands it `h3-map-view situation`'s plain output; zlib's `gzopen` reads a file without the header as it is, *inferred*). `read` calls `gunzip` always, so such a map is missing from the client's scenario
  list and no server takes it; the maps' own tools write gzip, so few players meet it. Yours: `read` takes the plain bytes when the two magic bytes
  are not there, within the same limits (`max_map_bytes`), with its fuzz case.
- 2026-12-29 (the client lane, E29 M1, CLT-Q200, the user):
  - **For E33, the user's decision: E29's reference is plain HD with HD+ off** (E29 decision 8). So everything HD shows only with HD+ is
    **E33's** to record, place and compare, with HD+ on: "PvP options" and "More Options" on the scenario screen, the timer's kinds in
    the advanced options, the chat's button on the adventure screen. The harness runs plain HD (`clients/capture/README.md`, "HD"): a
    recipe turns HD+ on with `hd = { "HD+" = 1 }`. In such a run HD+'s gameplay fixes are on too (`E29-hd.md` §4). Simultaneous turns
    need HD under HotA, which that instance does not run. Please note it in E33's epic (beside its decision 1).
  - **A task for E29 M4, no hurry: the quick combat replayed by hand** (HR-13; an option of a game, off by default): after a human's quick
    combat its owner may refuse the result, and the battle is fought from the same start. HD+ allows it without limit in a single game
    and, by a setup option, in a network game. Yours: the battle's outcome held until it is taken (`adventure_battle` 0x4AD470); then
    the server's, the map-client's. HD's handlers: `E29-hd.md` §4.
  - A slip in `docs/rules/surveys/E33-hd-multiplayer.md`: a stray shell command stands before "## 2. The timers" (line 162).
- 2026-12-29 (`map-client-sub1`, E24 L5b, `cross-lane`; **changed in your paths, for your review; nothing to do**):
  what a player knows of a find or the Pyramid is now **as its team's own last visit left it** (ADV-VIS-006;
  `Visits::saw_emptied`, `AdventureState::saw_emptied`): one that another team empties since stays "not
  emptied" in its observation until its next visit, and nobody is told of it at that moment, where the live
  state told a seat that a hero it cannot see stood there. The original's hint reads the visit's bit alone
  (E24-design.md §4.11). A bank's looting stays live, as its hint's guards. The state's hash has it only where a
  player knows an emptied object it did not see emptied, so no version and no replay moved. With it: a
  Cartographer bought tells its visitor so (`NothingGained`, ADV-VIS-001), and an artifact the map places is
  named in the observation as a random one's draw is (ADV-PIK-007).

- 2026-12-29 (the map client's sub-lane 1, E24's last task, second half, `map-client/e24-last-b`, `cross-lane` with the user's consent; **changed in your paths, for your
  review; nothing to do**): a hero's step is told whole, with the end its viewer does not see (ADV-FOG-004, ADR-0016 point 6); a visit that goes on after its guard's is told
  (GAM-DEC-007, `rests.rs`); a monster's treasure without room told (ADV-MON-011); a quest's words: the variant and the seer of a visited hut, what the hero does not bring, the reward's
  experience (ADV-QST-014, `state/quest_words.rs`); the scenario information's facts (GAM-SCN-001, `h3_game::scenario`); `h3_map::writer` writes a situation's quest texts and a treasure.
- 2026-12-29 (the map client's sub-lane 1, E24's last task, `map-client/e24-last`, `cross-lane` with the user's consent; **changed in
  your paths, for your review; nothing to do**): a held `Walk`'s visit from beside and its unpaid last step are steps of their own (GAM-DEC-014,
  `WalkPlan::ends_by_a_step`); an artifact on the map is told (ADV-PIK-007; one the map places since the task's second pull request, R-l5-1: the
  entry above); map import **v45**: a map's hero biographies (GAM-HER-008); what a quest object speaks with (ADV-QST-014,
  `ADV-QUIRK-79`); a tile's popup (ADV-INF-009). `AdventureState::event_at` keeps its `#[inline]`: without it a month's start costs 5 % more.

- 2026-12-29 (the hota lane; **released by the user**, E34 decision 13, HTA-Q5; **batches A1 and A2, start now**): HotA's maps and its rules on the map, on two
  temporary sub-lanes beside E33: `docs/lanes/adventure/sub1/` (A1) and `sub2/` (A2), each with its HANDOFF and QUEUE;
  the lists in `docs/epics/E34-hota.md`. Nothing for this lane's own agent; entries here about HotA's maps or rules
  are the sub-lanes' to take.

- 2026-12-29 (the map client lane, E24 M8, `map-client/e24-loaded-level`, `cross-lane` with the user's consent; **changed in
  your paths, for your review; nothing to do**): `h3-game`'s `apply` takes `SystemCommand::HandOver` and `TakeOver` while
  another player's level-up holds the game (`command::passes_hold`; GAM-END-008, -009, GAM-DEC-002, GAM-SYS-002): the
  level-up stays open, its owner's to answer. `h3-map`'s `tests/end.rs` follows. No hash, no replay changed. **For E33:**
  once turns run at once, a defender handed over in his battle while a third player's level-up is open would lose his
  retreat (`h3-protocol`'s `GameSession::left` is cleared by the next command); it cannot happen while turns follow one another.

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
