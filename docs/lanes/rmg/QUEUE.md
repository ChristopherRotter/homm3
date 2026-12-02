# RMG lane — QUEUE

Pre-refined tasks of the rmg lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E14-original-map-generator.md` (increments 2 to 7 cut 2026-11-24, RMG-Q2; increments 1 to 5 closed, the last 2026-12-01, decision 24). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`) and the increment's exit criteria (a) to (f) (the epic, "Increments 2 to 7"). The design: ADR-0029 (`docs/adr/0029-original-map-generator.md`).

Increment 6 (rock, shores, obstacles, roads, rivers: steps 11 to 15, the road and river painter, the teams' draw), refined 2026-12-01 (decision 25); the epic's "Increment 6's tasks" has each task's scope and output. Each needs the oracle's set staged from the PC.

- **T6d1** — step 15, the rivers (RMG-RDR-005 to -009), RMG-QUIRK-2's byte as the oracle model and -21's fourth item: equal to the phase oracle to step 15 on 25 of 25; the dry flood and the river-marks candidate measured, then classified with the user (decisions 26, 28, 29). Every corpus test that checks step 15 generates no further (`TRAPS.md`, "The corpus tests' time"). Status: `ready`.
- **T6d2** — the teams' draw (RMG-WRT-004): the whole stream equal; RMG-QUIRK-2's, -17's (widened: the jumps' landing and straight runs, decision 28) and -31's flags in the one re-hash (`cross-lane`; decisions 25, 27, 28); the increment's exit, its checkpoint with the user (decision 29). After T6d1. Status: `ready`.

## Inbox

- 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18's shared core is built and ADR-0031 accepted (Q61).
  (a) **The counts audit's rows**, `docs/rules/surveys/E18-extensions.md` §2 "rmg": hard CT-88, CT-89; soft CT-90, CT-95, CT-97;
  ports CT-86, CT-87, CT-91 to CT-94, CT-96, CT-98 (O1 accepted: the ported generator keeps SoD's
  tables, keyed by content key, and refuses content it has no row for; HotA's generator is a port
  of its own, HT-62). Fixed with your current work (Q60 decision 4). **Decision 25:** a row whose file increment 6
  touches is fixed in passing; the rest, CT-88 and CT-89 among them, at increment 7.
  (b) `h3-pack-rmg`'s compile takes a profile only; the rmg part's `SwitchRegistry` (context
  `rmg`) comes with its first switch.
