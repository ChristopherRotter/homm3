# RMG lane — QUEUE

Pre-refined tasks of the rmg lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E14-original-map-generator.md` (increments 2 to 7 cut 2026-11-24, RMG-Q2; increments 1 to 6 closed, the last 2026-12-02, decision 32). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`) and the increment's exit criteria (a) to (f) (the epic, "Increments 2 to 7"). The design: ADR-0029 (`docs/adr/0029-original-map-generator.md`).

Increment 7 (the file and the game: the writer, a game on a generated map, the census), refined 2026-12-02 at increment 6's checkpoint (decision 32); the epic's "Increment 7's tasks" has each task's scope and output. In this order, about one session each:

- **T7d2** — the CLI's command: a map generated, its provenance printed, its `.h3m` written; a game on it through `h3 adventure run` (decision 35; the log's `## T7d1` names the paths). Status: `ready` (T7d1 done 2026-12-03).
- **T7e** — the census (RoE and AB oracle cases, port-only runs in both profiles, E18's audit rows, the benchmark; an RoE map with a Conflux, which the original writes and the writer's RoE layout refuses: a candidate for the user, the log's `## T7c2`). Status: after T7d2.
- **T7f** — the closure (the client's and server's inboxes, README, BACKLOG, the checkpoints). Status: after T7e.

## Inbox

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
