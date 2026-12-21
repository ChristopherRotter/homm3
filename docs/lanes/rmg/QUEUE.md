# RMG lane — QUEUE

Pre-refined tasks of the rmg lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

E30 (the custom map generator), **increment 2** (the objective layout; refined 2026-12-21, RMG-Q5):
each task's scope is in `docs/epics/E30-custom-map-generator.md`, "Increment 2", in this order; the ADR
draft is `docs/lanes/rmg/adr-drafts/objective-map-generator.md`. A checkpoint with the user at its end
(decision 8).

- **E30 T2a — The sea.** Acceptance: RMG-AIM-012 in the catalog with its test, 100 % coverage; the
  baseline's rows; the lab's tables with the sea in the cost, for two players and a sample of the rest,
  in the epic's log; the default build's maps unchanged. Read the log's `## T1c` and `## T1d` first.
  Depends on: none open. Status: `ready`.
- **E30 T2b — The settings and the tries.** Acceptance: the `shared/e30-objective-generator` pull request
  merged first (the user allowed that branch and its pull request, RMG-Q5); an objective map from a
  preset, by hand-set values and with a named template, its report and provenance; the oracle's digests
  unchanged. Depends on: T2a. Status: `ready`.
- **E30 T2c — The integer model.** Acceptance: within a stated distance of the lab's float model over the
  census's layouts, and its word on connections checked against maps. Depends on: T2b. Status: `ready`.
- **E30 T2d — The search.** Acceptance: `RMG-STUB-5` gone; the port's scores beside the lab's in the
  log. Depends on: T2c. Status: `ready`.
- **E30 T2e — The budget, the census, the checkpoint.** Acceptance: increment 2's exit (a) to (e).
  Depends on: T2d. Status: `ready` (its checkpoint waits for the user).

## Inbox

Empty.
