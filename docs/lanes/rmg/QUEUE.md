# RMG lane — QUEUE

Pre-refined tasks of the rmg lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

E30 (the custom map generator): **increment 2** is closed (2026-12-22; `docs/epics/E30-log.md`), increment 3
cut at its checkpoint (RMG-Q6, decisions 14 to 17 of `docs/epics/E30-custom-map-generator.md`):

- **E30 T3a — The borders' repair.** Port from `e30/borders` (`docs/epics/E30-log-borders.md` there, "For the
  port"): the zones' sizes with the sea's target, the islands' coasts, the rivers' rule, the gates' ground. In the
  lab 6.1 → 3.8 % on the engine's search. Acceptance: the census under increment 2's on every objective it
  aims at, the original's digests unchanged, the budget. Depends on: none open (the shared pull request merges
  before it does). Status: `ready`.
- **E30 T3b — The search's next step.** Port from `e30/optimisers` (`docs/epics/E30-log-optimisers.md` there,
  "For the port"): the starts by `embed`, two levels drawn one at a time, the soft misses. In the lab 3.8 →
  3.3 % on top of T3a, nearly all of it on two levels. Depends on: T3a. Status: `ready`.
- **E30 T3c — The sea drawn first** (decision 15; the lab's `--tune kinds=0.6,bare=1`, `docs/epics/E30-log.md`,
  T2a's "Open"). Acceptance: the shares of dry maps and large seas beside the original's on the census.
  Depends on: T3b. Status: `ready`.
- **E30 T3d — The budget, the census, the checkpoint,** phase 1's closing thresholds (decision 17). Depends on:
  T3a to T3c. Status: `ready` (its checkpoint waits for the user).
- **E30 increment 4** (the measures): `e30/look` and `e30/balance` hold both, their questions in their records;
  `e30/balance` needs `arch.toml` in a `shared/` pull request. Its refinement with the user comes first. Status: `blocked`.

## Inbox

Empty.
