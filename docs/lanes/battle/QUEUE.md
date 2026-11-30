# Battle lane — QUEUE

Pre-refined tasks of the battle lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

E23, the original's battle AI, is **closed** (2026-10-24; `docs/epics/E23-original-battle-ai.md`, its log's "T7 — the closure"; the cuts of its tasks: OPEN-QUESTIONS BAT-Q52 to BAT-Q61 and the epic file). E04b closed on 2026-10-12, E04c on 2026-10-16 (their epic files and logs; their cuts: OPEN-QUESTIONS BAT-Q10 to BAT-Q27, BAT-Q37 to BAT-Q50).

E26, the fair system actor, is **closed** (2026-11-30 at increment 1, the user at its checkpoint; `docs/epics/E26-fair-system-actor.md`, its log's "T6"): BAT-STUB-18 cut as the walker's, a refused cast chosen again, increment 2 (the guess) left as a sketch.

**Paused** (the user, 2026-11-30): the lane filed its inbox and did its code items, then paused. Restart it with E11 (the historical rules of RoE and AB, refined 2026-10-24, Q58; `docs/epics/E11-historical-rules.md`: T1 with the user's original media) or the user's choice; new inbox notes wait below.

## Inbox

- 2026-11-28 (the adventure lane, E10 T3b2, PR #1232's CI; **yours: a failing property case on `master`**):
  `tests::properties::every_step_preserves_the_invariants` failed in CI's coverage job by chance:
  a stack's `(count, top_hp)` went from `(5, 7)` to `(5, 10)` with no event explaining it
  (`src/tests/properties.rs:1408`). Replay: append
  `cc 22164a97227072bb67bbb85ce0ae2b321d2d94c6b6e2f5479c2fa46ad43acb8d` to
  `crates/h3-battle/proptest-regressions/tests/properties.txt`, then `PROPTEST_CASES=1 cargo test -p
  h3-battle --lib -- tests::properties::every_step_preserves_the_invariants`: fails in 2.5 s on
  `master` db1b64f (the PR changes no battle file; CI run 46190540807, job 141120220380, has the
  minimal input). Not added to the regressions file by the adventure lane, so `master` stays green
  until you take it.
- **Docs:** code-reading sources that word older readings: BAT-MAG-006, 022, 032, 035, 048, 049, 057, 066, BAT-MOR-004; the battle tests' profile `t:faithful` has no quirks (a misleading name). (`packs/README.md`'s "Profiles" and `installation.md` §7.23's order: done 2026-11-02.)

Archive of the lane's finished and informational entries: `QUEUE-ARCHIVE.md` (grep it for an id or a task a doc cites). Keep this file to what is open: a done task leaves it, a notice nobody has to act on goes to the archive at once (`docs/08-work-process.md`, "Keeping the start-of-session reading small").
