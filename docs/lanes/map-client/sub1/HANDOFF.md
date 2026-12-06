# Map client sub-lane 1 (`map-client-sub1`, E24 M6) — HANDOFF

Read after `docs/HANDOFF.md` and the lane's `docs/lanes/map-client/HANDOFF.md`, whose ownership,
autonomy contract, writer, engine side and checkpoints bind here. A temporary sub-lane
(`docs/08-work-process.md`, "Sub-lanes"; opened by the user 2026-12-04): the lane's paths,
branches (`map-client/e24-m6-<task>`), checks, scoped verify (`--scope map-client`) and consents;
one agent at a time. Tasks: `QUEUE.md` here. Traps: the lane's `TRAPS.md`. Budget and shape: the
lane HANDOFF's (three sessions).

## Current state

- **E24 M6** (the hero's screens: the epic's M6 section and "The parallel plan"): **refined**
  2026-12-04 at T0 with the user (the log's "M6 T0"); **T1 done** (the army's parts: T1a #1406,
  T1b1 #1416/#1427, T1b2 #1438, T1c1 #1446, T1c2 #1456); **T2 done** (the recruit dialog: T2a
  #1463, T2b #1470). **T3** (the hero screen) cut by the user 2026-12-06 into T3a (the facts,
  whole; the looks a public table), T3b (the screen drawn), T3c (its actions, in play): **T3a
  done** (#1483, protocol v114, game state hash v47, map import v33). **T3b** cut by the user
  2026-12-06 into T3b1 (the still) and T3b2 (the mouse): **T3b1 done** (#1489). **T3b2** cut by
  the user into T3b2a (the status line) and T3b2b (the boxes): **T3b2a done** 2026-12-06
  (thirty-one recordings exact; HEROSCRN's keys `cross-lane` by one word in the client lane's
  test). MCL-Q204 answered (a): **T3b3**, the engine's Catapult, a task of its own after T3b2b
  and before T3c. **Next: T3b2b** (the queue's entry; Wine and the originals staged as T3b1's).
- **Beside it:** the lane (M8) and `map-client-sub2` (M7). The dialogs the town screen shows too
  are this sub-lane's (confirmed at T0): tell `sub2/QUEUE.md`'s inbox each one's entry for a town
  when it merges (T1c2's, T2b's and T3a's facts told).
- **Ids:** MCL-Q200 to Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q205**, **MCL-STUB-102**.
  Done tasks in full: `docs/epics/E24-log-m6.md`; the design: `E24-design-m6.md` (§6).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M6 into this
  queue's inbox in your next pull request.
- **Open pull requests:** **#1496** (T3b2a, `map-client/e24-m6-t3b2a`, `cross-lane`): watch it
  until it merges.

## Recent sessions

- **2026-12-06, M6 T3b2a** (the PC's originals staged first; CI's fingerprint on `master` for the
  setup's baseline; Wine set up, a ballast for the disk check). T3b2 cut with the user (the
  status line, then the boxes), MCL-Q204 answered (a, T3b3 before T3c), HEROSCRN's keys consented
  `cross-lane`. Read `hero_screen_hover` whole; built `hero::hint` and `hero::Open`, the harness's
  hover inputs; thirty-one recordings exact after the Tactics flag was kept apart from the skill.

- **2026-12-06, M6 T3b1** (the PC's originals staged first; CI's fingerprint on `master` for the
  setup's baseline; Wine set up, a ballast sized once the builds had moved the free space). T3b
  cut with the user (the still, then the mouse). Two reader sub-agents tabled the window's 138
  items and the refresh; built `h3_map_view::hero` and `h3map.py hero`; nine recordings exact
  after the situations gave the experience and the Catapult (MCL-Q204) and the harness wrote a
  tight hero's formation (ADV-QUIRK-8). PR #1489.

- **2026-12-06, M6 T3a** (the PC's originals staged first; CI green on `master` standing for the
  setup's baseline after a VM restart; Wine set up with a ballast for the disk check). T3 cut
  with the user (T3a whole; the looks a public table: events are `Copy`). The engine's facts
  (`h3_game::looks`, `HeroFacts`' totals, `offered_level`), the 169 adventure replays
  re-recorded, the server's pinned hashes; a worker switched play to them (the client's tables
  kept for the tooling alone); `engine-start-*` exact, four battle sequences captured again
  (MCL-Q36's pixels gone); `master` merged (protocol v113 taken by #1478: ours v114).
