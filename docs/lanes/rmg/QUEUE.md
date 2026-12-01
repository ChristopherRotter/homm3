# RMG lane — QUEUE

Pre-refined tasks of the rmg lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E14-original-map-generator.md` (increments 2 to 7 cut 2026-11-24, RMG-Q2; increments 2 to 4 closed, increment 5 refined 2026-11-30, decision 19; T5a to T5c done 2026-12-01). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`) and the increment's exit criteria (a) to (f) (the epic, "Increments 2 to 7"). The design: ADR-0029 (`docs/adr/0029-original-map-generator.md`). Each task's scope in full: the epic's "Increment 5's tasks"; each needs the oracle's set staged from the PC.

- **T5d — step 10's piles.** Scope: RMG-TRS-001 to -008, -012; RMG-QUIRK-3's density filter, -15, -20; T5a's three ring candidates and T5c's 0-dragon rewards (the ledger's open table) measured on the corpus for the user's classification; the towns' counts (RMG-QUIRK-28, unconfirmed) first checked against the oracle where step 10's values read them; step 10 owns +0xF58 and +0x10B4 and passes `ValueInput`'s `town_type` from the zone generator's +0x8 (T5c). Depends on: T5c (done). Status: `in progress` (2026-12-01, `rmg/e14-t5d`; the flags at T5e, decision 21).
- **T5e — step 10's hooks and the increment's exit.** Scope: RMG-TRS-009 to -011 (the Keymaster's Tents, none in `faithful`; the seer huts; the near zones); RMG-QUIRK-1's form (decision 19); the exit (a) to (e), then increment 5's checkpoint with the user. Depends on: T5d. Status: `ready`.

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
- **The corpus tests' time** (found in T4c, `TRAPS.md`, "The port's code"): step 6's seal makes the islands maps' generation slow in debug and coverage builds (the transition pass per flush over the whole level). T4c made the pass 3.5 times faster with two exact shortcuts; after T4d1 (25 cases, the connections) `h3-pack-rmg`'s tests take 127 s in a debug build (138 s after T5b's steps 8 and 9), `xl2-8p-t4-islands` 55 % of a corpus pass, 577 s under the local coverage. If CI's coverage job nears its 60 minutes again, two more ways, either measured on the corpus: the tests that check steps up to 5 stop there (a `Trace` hook), or the transition pass skips the cells whose last evaluation kept everything and whose 5×5 terrain and own tile are unchanged since (the corpus proves the draws and writes unchanged). Status: `ready` (when needed).
