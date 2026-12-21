# RMG lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E30** (the custom map generator): **refined** (2026-12-03, RMG-Q4; decisions 1 to 8 in
  `docs/epics/E30-custom-map-generator.md`, the user's input project read into `E30-design.md`).
  Phase 1 the layout (increments 1 to 3), phase 2 obstacles and objects (4 to 6), the verdict by
  simulated games with E31's fair computer player (7, after E31 and E10). Objectives named, each a
  weight and an optional bound, presets in the packs; a `generator` setting with its own version
  and stream; a work budget, the default within twice the original's time per size; prototypes in a
  float lab on the adapter side, only winners ported.
- **Done of increment 1:** T1a (the objectives, `h3_rmg::LayoutMeasure`, RMG-AIM-001 to -011), T1b
  (the baseline, `docs/rules/surveys/E30-baseline.md`; its tool the example `layouts`) and T1c (the
  float lab, the example `lab`; the log's `## T1c` has its tables).
- **Next:** **E30 T1d** (`QUEUE.md`: the ADR draft and increment 1's checkpoint with the user).
- **E14** (the original's generator, the same map per seed): **done** (2026-12-03, decision 39;
  `docs/epics/E14-original-map-generator.md`, its archive and log; ADR-0029).
- **Open pull requests:** the one of `claude/zealous-cannon-c9ecvw` (T1c). Watch it until it merges.
- **Owns** (`lanes.toml`): `crates/h3-rmg/`, `crates/h3-pack-rmg/`, `h3-map`'s `src/generated*`, `h3-cli`'s `src/rmg/`, `benches/rmg/`, the packs' `rmg.toml`, the RMG rules and quirks, E14's and E30's epics, surveys and experiments, this folder.
- **Versions:** `RMG_RULESET_HASH_VERSION` 8, `RMG_GENERATOR_VERSION` 2 (T7e: `strict-fixed`'s maps moved); the core's `RULESET_HASH_VERSION` 54 (shared). `CrtRand` has none. E30's generator gets its own (decision 5, T1d's draft).
- **Ids:** questions `RMG-Q<n>` (next 5; none open), quirks `RMG-QUIRK-<n>` (next 35; **none open**), stubs `RMG-STUB-<n>` (next 5; none open), E14's decisions closed at 39, E30's at 8. Registry: 80 of 128 positions taken (52, 53, 56 to 72, 74 to 79 the rmg lane's flags, 73 the town lane's); `faithful`'s core hash `0x6b2b44bcc8ee8b09` (E14 T7e), `strict-fixed`'s `0x0bd901a144728cc7`.
- **Waiting on other lanes:** the ai lane's slow `original_data` example (its inbox, 2026-12-01); the town lane's review of the RoE Conflux import (its inbox, T7e).
- **Working agreement:** a checkpoint with the user per increment (E30 decision 8); tokens first; a big task cut at a seam with the user, worker sub-agents allowed for its parts (2026-11-23); a couple of small tasks or one bigger per session (2026-11-24); quirk candidates asked one by one with their context and consequences (the user, 2026-11-30).

## Recent sessions

### 2026-12-21 (2) — E30 T1c (`claude/zealous-cannon-c9ecvw`)

The same chat; #1749 merged; nothing staged. The lab: a lab-only entry of `h3-rmg` (feature `lab`), a float model of step 2's cells, three variants. The original's cost 13.1, its best of eight seeds 9.4, the input's approach 7.4, `hybrid` 6.4, all but the first in about the budget's time; the least zones need no floor. Play's build makes the same maps. Full record: `docs/epics/E30-log.md`, `## T1c`.

### 2026-12-21 — E30 T1a and T1b (`claude/zealous-cannon-c9ecvw`)

A new chat in a cloud session; #1378 merged; nothing staged (port-only work). T1a: `StepState` carries the kept template and step 6's `Connected`, which records each connection's `Way`s; `LayoutMeasure` over them, eleven objectives in ten-thousandths; `generate`'s output unchanged. T1b: 8 606 cases measured and the original's time per size. Teleports come almost only from zones that do not meet; zone sizes barely follow the template. Full record: `docs/epics/E30-log.md`.

### 2026-12-03 (7) — E30's refinement (#1375 `shared/e30-refinement`, #1378 `rmg/e30-refinement`)

A new chat; #1372 and #1373 merged; GitHub's taken; docs only, nothing staged but the user's project read on the PC (`Heroes3MapGenerator`) and three of its PNGs. The project read into `E30-design.md` (the layout's annealing, forces, costs and weights, the borders, reaction–diffusion, the viewer; its slips). Two rounds of questions (RMG-Q4): three phases (the layout; obstacles and objects with a measure of the look; the verdict by E31's computer player), configurable objectives with a budget, the input's optimiser ported deterministic after a float lab. The epic with increment 1 refined (T1a to T1d), the queue, `lanes.toml`'s E30 paths, BACKLOG, README and the global HANDOFF.
