# RMG lane — QUEUE

Pre-refined tasks of the rmg lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E14-original-map-generator.md` (increments 2 to 7 cut 2026-11-24, RMG-Q2; increments 1 to 5 closed, the last 2026-12-01, decision 24). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`) and the increment's exit criteria (a) to (f) (the epic, "Increments 2 to 7"). The design: ADR-0029 (`docs/adr/0029-original-map-generator.md`).

Increment 6 (rock, shores, obstacles, roads, rivers: steps 11 to 15, the road and river painter, the teams' draw), refined 2026-12-01 (decision 25); the epic's "Increment 6's tasks" has each task's scope and output. Each needs the oracle's set staged from the PC.

- **T6d** — step 15 and the teams' draw (RMG-RDR-005 to -009, RMG-WRT-004); RMG-QUIRK-2's, -17's (widened: the jumps' landing and straight runs, decision 28) and -31's flags in the one re-hash (`cross-lane`; decisions 25, 27, 28); the dry flood and the river-marks candidate measured, then classified (decisions 26, 28); the increment's exit, the whole stream. After the corpus tests' time is cut (the inbox). Status: `ready`.

## Inbox

- 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18's shared core is built and ADR-0031 accepted (Q61).
  (a) **The counts audit's rows**, `docs/rules/surveys/E18-extensions.md` §2 "rmg": hard CT-88, CT-89; soft CT-90, CT-95, CT-97;
  ports CT-86, CT-87, CT-91 to CT-94, CT-96, CT-98 (O1 accepted: the ported generator keeps SoD's
  tables, keyed by content key, and refuses content it has no row for; HotA's generator is a port
  of its own, HT-62). Fixed with your current work (Q60 decision 4). **Decision 25:** a row whose file increment 6
  touches is fixed in passing; the rest, CT-88 and CT-89 among them, at increment 7.
  (b) `h3-pack-rmg`'s compile takes a profile only; the rmg part's `SwitchRegistry` (context
  `rmg`) comes with its first switch.
- **The corpus tests' time** (found in T4c, `TRAPS.md`, "The port's code"): step 6's seal makes the islands maps' generation slow in debug and coverage builds (the transition pass per flush over the whole level). T4c made the pass 3.5 times faster with two exact shortcuts; after T4d1 (25 cases, the connections) `h3-pack-rmg`'s tests take 127 s in a debug build (138 s after T5b's steps 8 and 9), 302 s after T6b's steps 11 to 13 (step 13 15.8 s a debug corpus pass after three exact shortcuts; T6c's step 14 0.95 s of 69 s after two, the tests 323 to 411 s, ±40 s run to run), `xl2-8p-t4-islands` 55 % of a corpus pass, 577 s under the local coverage. If CI's coverage job nears its 60 minutes again, two more ways, either measured on the corpus: the tests that check steps up to 5 stop there (a `Trace` hook), or the transition pass skips the cells whose last evaluation kept everything and whose 5×5 terrain and own tile are unchanged since (the corpus proves the draws and writes unchanged). **Now needed, before T6d's step 15** (E14 T6c: CI's coverage job took 55.8 minutes on #1311, master's 46 on 5591a0d; step 15 floods per Water Wheel, `xl1-4p-seed1` 224 410 draws in step 15 alone). Status: `ready`.
