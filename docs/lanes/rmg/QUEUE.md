# RMG lane — QUEUE

Pre-refined tasks of the rmg lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E14-original-map-generator.md` (increments 2 to 7 cut 2026-11-24, RMG-Q2; increments 2 and 3 closed, increment 4 refined 2026-11-27, decision 11; T4a to T4c done 2026-11-27; T4d cut, decision 15; T4d1 done 2026-11-28, T4d2 2026-11-30). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`) and the increment's exit criteria (a) to (f) (the epic, "Increments 2 to 7"). The design: ADR-0029 (`docs/adr/0029-original-map-generator.md`). Each task's scope in full: the epic's "Increment 4's tasks".

- **T4e — step 7, the junctions.** Scope: RMG-OBS-001, -002; RMG-QUIRK-1's form (decision 11); the increment's exit (a) to (e), then increment 4's checkpoint with the user. Depends on: T4d2 (done). Also, found in T4b: step 1 gives no town choice for a start position of 8 or more, where the original reads past the colours (RMG-QUIRK-4's class: type it). Status: `ready`.

## Inbox

- 2026-12-01 (the wog lane, E35 T1f, WOG-Q5; **yours: a SoD generator bug ERA fixes, a check for
  `faithful`**): the Subterranean Gate placed between terrains. ERA 2.304 fixes each (survey
  `docs/rules/surveys/E35-wog.md` §4.3's first groups, §5.3 "New flags"); no ledger holds them.
  Check whether the engine reproduces SoD's behaviour for each; where `faithful` should keep it, add
  a flag (on in `faithful`, off in `strict-fixed`; E35's increment 3 adds the two ERA profiles'
  columns, both off), else record the engine's behaviour in the ledger; an ambiguous class is the
  user's. ERA's wording: its `CHANGELOG.md` (the `game bug fixes extended.dll` entries), on the PC
  in `original-data/wog/era-2.304/` (read for facts only, E35 decision 7). No deadline; before E35's
  increment 3.
- **The corpus tests' time** (found in T4c, `TRAPS.md`, "The port's code"): step 6's seal makes the islands maps' generation slow in debug and coverage builds (the transition pass per flush over the whole level). T4c made the pass 3.5 times faster with two exact shortcuts; after T4d1 (25 cases, the connections) `h3-pack-rmg`'s tests take 127 s in a debug build, `xl2-8p-t4-islands` 55 % of a corpus pass, 577 s under the local coverage. If CI's coverage job nears its 60 minutes again, two more ways, either measured on the corpus: the tests that check steps up to 5 stop there (a `Trace` hook), or the transition pass skips the cells whose last evaluation kept everything and whose 5×5 terrain and own tile are unchanged since (the corpus proves the draws and writes unchanged). Status: `ready` (when needed).
