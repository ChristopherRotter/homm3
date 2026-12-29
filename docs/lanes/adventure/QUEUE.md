# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E33 M1, the survey and the measurement** (`docs/epics/E33-simultaneous-turns.md`; its decisions 1 to 17 bind; T1 to T3, HD's reading, done 2026-12-29: `E33-log.md`; docs only but T5). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`). The survey is `docs/rules/surveys/E33-hd-multiplayer.md` (T4 and T5 add their sections, §4 and §5). Neither needs a file of HD's; to look something up again: `docs/lanes/adventure/tools/hd/hd_read.py`.

- **T4 — What two players can both write.** *Scope:* the epic's T4; `h3-game`'s and `h3-adventure`'s commands and turn steps. No original file. *From T1 (the survey's §1.8):* an ally's town window, Castle Gates into an ally's town and occupied exits of gates and Monoliths belong to the list; HD's daily deal of the free heroes is one answer for the taverns, weighed against turn order's draw; a gift that arrives during the other's turn is a race. *Acceptance:* a row per command kind and step, checked against the enums; each write outside the bound with a proposal. *Depends on:* nothing. *Status:* ready.
- **T5 — The waiting, measured.** *Scope:* the epic's T5; a prototype in `h3-cli`'s `src/adventure/`, the games by `h3 ai sweep`'s runner (`ai/games.rs`, the ai lane's: used as it is, or changed `cross-lane` with the user's consent). Until ADV-Q83 is answered, both turn orders (colour order; humans before computers, one or two seats counted as human). *Acceptance:* the four variants' numbers per day, player count and map size in the survey, reproducible by one command. *Depends on:* T4. *Status:* blocked (T4).
- **T6 — The checkpoint with the user.** *Scope and acceptance:* the epic's T6, with ADV-Q83 (if still open) and the questions of the survey's §2.4 and §3.4. *Depends on:* T1 to T5. *Status:* waiting (for the user, after T5).

E12 and every epic before it are done (`docs/epics/E12-archive.md`, `E12-log.md`, `E08-log.md`, `E10-archive.md`; F1 to F5: `QUEUE-ARCHIVE.md`).

## Inbox

- 2026-12-29 (the hota lane, E34 M2 T2e; **M3, HotA's maps, and M4, its rules on the map**; **not to start before the user releases it at M2's checkpoint**):
  - **M3, first (nothing reads a HotA map yet):** format 0x20 with sub-version 10 in `h3_map` (HT-65; VCMI
    reads only up to 3: `HotA.dll`'s loader), the 69 shipped maps as the census, `packs/hota/numbers.toml`
    the original numbers by sub-version. With it: the town row of `import/town.rs` (12 factions, 215 heroes,
    the building slots and whether 0x20 renumbers them, the event's and the random stacks' layouts), maps
    past 144 (HT-31; E18's CT-36, CT-114, CT-115, `limits.rs`), the Quest Gate's quest, Sea Portals
    (ADV-QUIRK-44, HTA-STUB-9), the event system (HT-32), the campaigns with E20 (HT-33).
  - **M4, read already** (survey §3, "Read at M2 T2e"): starting armies (HT-42) and map dwellings (HT-60),
    the switches `game.starting_army` (`SWITCH_CONTEXTS` has no `game` yet) and
    `adventure.dwelling_growth`; the game's Hill Fort keeps its prices, the second is an object (HT-47).
  - **M4, leads only:** movement (HT-56), guarded objects (HT-39, HT-57), new months (HT-34, HT-58), taverns
    and refusable skills (HT-59), sixteen skills and the specialties (HT-40, HT-44), objects (HT-47),
    Conflux's native terrain (HT-28; the pack has it), Frederick (HT-11, HTA-STUB-5).
  - **M4, what the pack names:** nineteen objects (HT-22 to HT-24, HTA-STUB-9; ships, the Airship, water
    Taverns and Prisons HT-26), the Churchyard (HTA-STUB-7), the Kobolds (HTA-STUB-1).
  - **The setup** (HT-12, HT-64): off by default Resistance, the Orb of Inhibition, the Recanter's Cloak and
    the Cloak of the Undead King's assembly. A new game offers Lord Haart the Knight; Thorgrim, Galthran
    and Sir Mullich are campaign heroes only (`E34-log.md`, `## M2 T2d2`).
  - Each item is one of the survey's (`docs/rules/surveys/E34-hota.md` §6 names them, §1 to §3 hold what is known, "Read at …" what was read in code); the data are in `packs/hota/`, `docs/exe/hota-map.toml` names what `HotA.dll` changes in each function, and `docs/lanes/hota/TRAPS.md` says how to read it.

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
