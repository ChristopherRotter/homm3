# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E12 is cut** (2026-12-06, T2, ADV-Q70: `docs/epics/E12-map-objects.md`, decisions 10 to 30, four increments; T1's survey `docs/rules/surveys/E12-objects.md`, the records `E12-log.md`). **Increments 1 to 3** closed by T11, T20 and T35 (2026-12-08, -11, -21; `E12-archive.md`). E10 and E08 are done (`E10-archive.md`, `E08-log.md`); F1 to F5 done (`QUEUE-ARCHIVE.md`). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`). Check first that a seed still fails on `master`: another lane's change may have moved it.

Increment 4's design note is `docs/epics/E12-design.md` Part G (§54 to §72), its decisions 81 to 90 in the epic. Each rule is keyed on the server's mark of the seat, tested for a computer's and a human's seat in both profiles; `cross-lane` for T37 to T41 and T44 given (decisions 88, 89). T38 to T41 each bench `computer-turns-towns-36` once against `master` and sweep the maps their rule was met on. T45 last.

- **E12 T42** the layered step's tuning (§67; decision 29 (b); skill `homm3-bench-regression`, one narrow side task): the common cases of `expand_layered` inline, no replay moved; the aims in §67, under half of them closed with its numbers; T38 left `passage` about 1 Ir a call dearer (`Side::sees_every_tile`). **Depends on:** T39 (T38 done).
- **E12 T45** the audit (§71): increment 4's and E12's exit criteria, the sweep over the 160 maps again, the ADRs and the security doc as built, both archived, the README and the backlog (`shared/`). **Depends on:** all.

## Inbox

Nothing open.
