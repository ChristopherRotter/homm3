# Town lane — QUEUE

Pre-refined tasks of the town lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

E09 is **done** (2026-12-15, T92; `docs/epics/E09-towns.md`, its increments in `E09-archive.md`,
every task in `E09-log.md`). No task is queued: the town lane's next work is the user's to name.

## Inbox

Notes from earlier work for E09, gathered at the lane's opening (2026-10-31, T0); each points to
where the detail is (grep the date or id in the adventure lane's `QUEUE-ARCHIVE.md` or `QUEUE.md`).

- 2026-12-16 (the map-client lane, E24 M8 T6c stage 2, `map-client/e24-m8-t6c`, `cross-lane`;
  **in your paths; for your review, nothing to do**; design-m8 §8.39): `town/tests/siege.rs`'
  `expected_setup` gives every side with a hero its retreat facts (MCL-Q111 (a'), GAM-BAT-015
  amended: a human side's too), the leave question still a computer side's alone.

- 2026-11-04 (the client lane, E17 M6 T3c3, `client/e17-m6-t3c3`; **when you change
  `h3-towns`' or `h3-pack-towns`' public API**): the battle client's binary now compiles the packs'
  town part (`h3_pack_towns::compile`) and reads `TownRuleset::town`, `TownRecord::building` and
  `buildings`, `Building::key` and `slot` and `BuildingId::from_index` (a siege's buildings and a
  Grail building by key in the stats dialog, the original's map by slot; design E17 §12.11). CI's
  clients job watches both crates (#704): a change there runs `clients/scripts/check.sh`, locally
  `scripts/verify-once.sh clients --base origin/master`; a dependency change updates
  `clients/Cargo.lock`.
