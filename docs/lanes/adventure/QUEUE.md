# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

None queued. **E12 is done** (closed 2026-12-22, T45; `docs/epics/E12-map-objects.md`, `E12-archive.md`, `E12-log.md`), as E08, E10 and F1 to F5 before it (`E08-log.md`, `E10-archive.md`, `QUEUE-ARCHIVE.md`); the lane's next work is the user's to name. Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`).

## Inbox

- 2026-12-28 (this lane's inbox sweep; **found by reading, not built: it moves the state's hash of every map with
  an expansion's decorations, the three replays of `fixtures/replays/adventure/original/` among them, so it needs the
  user's maps staged**): the battlefield picture's scenery (GAM-BAT-011; `h3-map`'s `codes::scenery`) reads the map's
  template class, where the original's 0x41ADB0 reads the class the map was loaded as (`object_class_values` 0x63A6E4):
  the expansions' decorations 165 to 205 count there as the base game's 114 to 161 (199 as the trees 155, 184 as the
  mountains 133, 170 as the dead vegetation 119) and here as `Other`. The fix: `codes::scenery(codes::loaded(class))`
  with the table `LOADED` that `game_class` already uses, `MAP_IMPORT_VERSION`, the goldens re-recorded. Only the
  picture's variant (`BattleSetup.background`) changes; no rule reads it.
- 2026-12-28 (this lane's inbox sweep; **small, tests alone**): the scoped verify's coverage fails on `master` a63b8c55 with
  eight entries only other crates' tests reach, all of E24's changes: `h3-adventure`'s `state/world_view.rs` 244 (a tile a
  marked object does not cover) and `town/rows.rs` 455 (`sighted_out` with nobody new), `h3-game`'s `observe.rs` 913 and
  914 (`TradePassed`, `TradeClosed` projected). CI's full verify covers them. A test of each in its own crate.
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
  45 golden replays did, all `faithful`: 13 are re-recorded from their own commands (checkpoints only, every final hash as
  before; `crates/h3-cli/tests/adventure_replays.rs`, "The original's obstacles", names them). In 32 a recorded battle
  move goes to a hex an obstacle of the original's blocks now, so their commands are no longer legal: they need the
  choice D-5 made on 2026-12-01 (the nearest reachable hex, or the battle played again), and until then they fail, with
  the tests of `h3-cli`, `h3-protocol` and `h3-server` that play them. The scripted ones: `bonuses-sirens-s1`,
  `builds-siege-s1`, `dwellings-guards-s1`, `garrisons-lost-s1`. The random ones: `banks-s804-d28`, `bonuses-s348-d28`,
  `bonuses-s61-d28`, `duel-s1-d28`, `duel-s3-easy-d7`, `duel-s3560-d28`, `duel-s4749-d28`, `duel-s4893-d28`,
  `duel-s5249-d28`, `duel-s645-d28`, `dwellings-s1087-d22`, `dwellings-s765-d22`, `economy-s1451-d60`, `economy-s792-d60`,
  `economy-s935-d60`, `garrisons-s1205-d28`, `garrisons-s1468-d28`, `garrisons-s169-d28`, `rewards-s162-d28`,
  `rewards-s88-d28`, `sea-s103-d28`, `sea-s1503-d28`, `sea-s2611-d28`, `spells-s415-d28`, `teleporters-s1711-d28`,
  `teleporters-s2002-d28`, `teleporters-s2647-d28`, `towns-s1702-d21`. A trial of D-5's way (not kept) saves every map
  command of 28; in `duel-s1-d28`, `duel-s3560-d28`, `duel-s4749-d28` and `duel-s4893-d28` a battle then ends otherwise
  and a later map command is refused.
