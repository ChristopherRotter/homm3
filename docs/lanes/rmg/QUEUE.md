# RMG lane — QUEUE

Pre-refined tasks of the rmg lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

E30 (the custom map generator): **increment 2** is closed (2026-12-22; `docs/epics/E30-log.md`), increment 3
cut at its checkpoint (RMG-Q6, decisions 14 to 17 of `docs/epics/E30-custom-map-generator.md`):

- **E30 T3b — The search's next step.** Port from `e30/optimisers` (`docs/epics/E30-log-optimisers.md` there,
  "For the port"): the starts by `embed`, two levels drawn one at a time, the soft misses. In the lab 3.8 →
  3.3 % on top of T3a, nearly all of it on two levels. Status: in progress (`e30/search`).
- **E30 T3d — The budget, the census, the checkpoint,** phase 1's closing thresholds (decision 17). Depends on:
  T3b. Status: `ready` (its checkpoint waits for the user).
- **E30 increment 4** (the measures): `e30/look` and `e30/balance` hold both, their questions in their records;
  `e30/balance` needs `arch.toml` in a `shared/` pull request. Its refinement with the user comes first. Status: `blocked`.

## Inbox

Empty.
