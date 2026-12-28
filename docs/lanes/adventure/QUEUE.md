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
