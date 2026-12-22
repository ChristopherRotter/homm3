# RMG lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E30** (the custom map generator; `docs/epics/E30-custom-map-generator.md`, decisions 1 to 21, ADR-0032):
  phase 1 the layout (increments 1 to 3), phase 2 obstacles and objects (4 to 6), the verdict by
  simulated games (7, after E31 and E10). **Increment 2 is closed** (T2a to T2e, 2026-12-22, RMG-Q6): `h3 rmg generate
  --preset sod:default` makes maps at a layout cost of 5.8 % for the original's 15.2 %.
- **Next:** **increment 3** is built and merged into the working branch (T3a, T3b, T3c, a cheaper step 13; records
  `E30-log-{repair,search,kinds,fill}.md`); T3d is running: the budget, the census (`e30/close3`), a review, then the pull request.
  **Increment 4** (decisions 18, 19) stands on `e30/fair` (the balance and the look, `e30/guise` merged), **increment 6**
  (decision 21) has started on `e30/fairest`, `e30/flood` makes the balance's floods cheaper; all from `e30/inc4`, merged after
  increment 3's pull request.
- **Research branches on GitHub** (no pull requests; the user allowed the four): `e30/borders`,
  `e30/optimisers` (increment 3's ports, the second holds both), `e30/look`, `e30/balance` (increment 4's
  measures). Each has its record `docs/epics/E30-log-<name>.md`, folded into the log when its code is merged.
- **Half-done, on branches of their own** (backups, no pull requests; as of 2026-12-22): `e30/research` (all four
  joined, tested, with a table of layout, look and balance), `e30/obstacles` and `e30/objects` (the prototypes of
  increments 5 and 6, finished: `E30-log-obstacles.md`, `E30-log-objects.md` there; both in one lab: `e30/joined`, local).
- **E14** (the original's generator, the same map per seed): **done** (2026-12-03, decision 39;
  `docs/epics/E14-original-map-generator.md`, its archive and log; ADR-0029).
- **Open pull requests:** none.
- **Owns** (`lanes.toml`): `crates/h3-rmg/`, `crates/h3-pack-rmg/`, `h3-map`'s `src/generated*`, `h3-cli`'s `src/rmg/`, `benches/rmg/`, the packs' `rmg.toml` and `rmg-presets.toml`, the RMG rules and quirks, E14's and E30's epics, surveys and experiments, this folder.
- **Versions:** `RMG_RULESET_HASH_VERSION` 8, `RMG_GENERATOR_VERSION` 2 (T7e: `strict-fixed`'s maps moved); the core's `RULESET_HASH_VERSION` 54 (shared). `CrtRand` has none. `RMG_OBJECTIVE_VERSION` 2 (raise it when the same inputs give another objective map, once a map of it is in use).
- **Ids:** questions `RMG-Q<n>` (next 8; none open), quirks `RMG-QUIRK-<n>` (next 35; **none open**), stubs `RMG-STUB-<n>` (next 6; none open), E14's decisions closed at 39, E30's at 21; objectives `RMG-AIM-<nnn>` (next 013; 020 to 028 are `e30/balance`'s, 040 on the look's). Registry: 80 of 128 positions taken (52, 53, 56 to 72, 74 to 79 the rmg lane's flags, 73 the town lane's); `faithful`'s core hash `0x6b2b44bcc8ee8b09` (E14 T7e), `strict-fixed`'s `0x0bd901a144728cc7`.
- **Waiting on other lanes:** the ai lane's slow `original_data` example (its inbox, 2026-12-01); the town lane's review of the RoE Conflux import (its inbox, T7e).
- **Working agreement:** a checkpoint with the user per increment (E30 decision 8); tokens first; a big task cut at a seam with the user, worker sub-agents allowed for its parts (2026-11-23); a couple of small tasks or one bigger per session (2026-11-24); quirk candidates asked one by one with their context and consequences (the user, 2026-11-30).

## Recent sessions

### 2026-12-22 — E30 increment 2, the research for 3 and 4 (`claude/funny-mayer-ky65j0`)

A coordinator with parallel workers, as the user asked; #1761, #1774 (the shared parts) and #1773 merged; nothing staged. T2a to T2e
built and reviewed: the sea, the settings with presets and tries, the integer model, the search with a descent on
drawn maps, the budget and the census. An independent review found five faults, one a hang (a 256th zone). The
lab beside it: the borders' repair, a better search, a measure of the look, seven of balance, all on their own
branches. Prototypes for increments 5 and 6 begun. Full record: `docs/epics/E30-log.md`, `## T2a` to `## T2e`.

### 2026-12-21 (2) — E30 T1c and T1d (`claude/zealous-cannon-c9ecvw`)

The same chat; #1749 and #1756 (T1c) merged; nothing staged. The lab: a lab-only entry of `h3-rmg` (feature `lab`), a float model of step 2's cells, three variants. The original's cost 13.1, its best of eight seeds 9.4, the input's approach 7.4, `hybrid` 6.4, all but the first in about the budget's time; the least zones need no floor. Play's build makes the same maps. T1d: the ADR draft (integers measured at 1.5 to 1.7 times the floats' time) and the checkpoint (RMG-Q5): accepted, the sea and the template by name added, increment 2 cut. Full record: `docs/epics/E30-log.md`, `## T1c`, `## T1d`.

### 2026-12-21 — E30 T1a and T1b (`claude/zealous-cannon-c9ecvw`)

A new chat in a cloud session; #1378 merged; nothing staged (port-only work). T1a: `StepState` carries the kept template and step 6's `Connected`, which records each connection's `Way`s; `LayoutMeasure` over them, eleven objectives in ten-thousandths; `generate`'s output unchanged. T1b: 8 606 cases measured and the original's time per size. Teleports come almost only from zones that do not meet; zone sizes barely follow the template. Full record: `docs/epics/E30-log.md`.
