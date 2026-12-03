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
- **Next:** **E30 T1a** (`QUEUE.md`: phase 1's objectives measured on `StepState` at step 6's end),
  then T1b (the baseline census), T1c (the lab), T1d (the ADR draft and increment 1's checkpoint).
- **E14** (the original's generator, the same map per seed): **done** (2026-12-03, decision 39;
  `docs/epics/E14-original-map-generator.md`, its archive and log; ADR-0029).
- **Open pull requests:** #1375 (`shared/e30-refinement`: `lanes.toml`'s E30 paths, BACKLOG,
  README, the global HANDOFF; merges first) and `rmg/e30-refinement` (the epic, the design notes,
  the queue, RMG-Q4): watch both until they merge.
- **Owns** (`lanes.toml`): `crates/h3-rmg/`, `crates/h3-pack-rmg/`, `h3-map`'s `src/generated*`, `h3-cli`'s `src/rmg/`, `benches/rmg/`, the packs' `rmg.toml`, the RMG rules and quirks, E14's and E30's epics, surveys and experiments, this folder.
- **Versions:** `RMG_RULESET_HASH_VERSION` 8, `RMG_GENERATOR_VERSION` 2 (T7e: `strict-fixed`'s maps moved); the core's `RULESET_HASH_VERSION` 54 (shared). `CrtRand` has none. E30's generator gets its own (decision 5, T1d's draft).
- **Ids:** questions `RMG-Q<n>` (next 5; none open), quirks `RMG-QUIRK-<n>` (next 35; **none open**), stubs `RMG-STUB-<n>` (next 5; none open), E14's decisions closed at 39, E30's at 8. Registry: 80 of 128 positions taken (52, 53, 56 to 72, 74 to 79 the rmg lane's flags, 73 the town lane's); `faithful`'s core hash `0x6b2b44bcc8ee8b09` (E14 T7e), `strict-fixed`'s `0x0bd901a144728cc7`.
- **Waiting on other lanes:** the ai lane's slow `original_data` example (its inbox, 2026-12-01); the town lane's review of the RoE Conflux import (its inbox, T7e).
- **Working agreement:** a checkpoint with the user per increment (E30 decision 8); tokens first; a big task cut at a seam with the user, worker sub-agents allowed for its parts (2026-11-23); a couple of small tasks or one bigger per session (2026-11-24); quirk candidates asked one by one with their context and consequences (the user, 2026-11-30).

## Recent sessions

### 2026-12-03 (7) — E30's refinement (#1375 `shared/e30-refinement`, `rmg/e30-refinement`)

A new chat; #1372 and #1373 merged; GitHub's taken; docs only, nothing staged but the user's project read on the PC (`Heroes3MapGenerator`) and three of its PNGs. The project read into `E30-design.md` (the layout's annealing, forces, costs and weights, the borders, reaction–diffusion, the viewer; its slips). Two rounds of questions (RMG-Q4): three phases (the layout; obstacles and objects with a measure of the look; the verdict by E31's computer player), configurable objectives with a budget, the input's optimiser ported deterministic after a float lab. The epic with increment 1 refined (T1a to T1d), the queue, `lanes.toml`'s E30 paths, BACKLOG, README and the global HANDOFF.

### 2026-12-03 (6) — T7f: E14's closure (#1372 `shared/e14-t7f`, `rmg/e14-t7f`)

A new chat; #1370 merged; GitHub's taken; docs only, nothing staged from the PC. Increment 7's exit (a) to (f) checked; the user closed increment 7 and E14 and chose E30's refinement next (decision 39). Inboxes: the client lane's (the shell's Begin, CLT-STUB-12: the engine's path, the original's Begin) and the server lane's (a game offered on a random map: a replay's map, the settings, the seed a secret, the cost; the rmg lane's note of 2026-11-21 replaced). The epic file cut to a done epic's (decisions 9 to 39, the increments' section and increment 7 to the archive). README, BACKLOG and the global HANDOFF in `shared/e14-t7f`. Full record: the log's `## T7f`.

### 2026-12-03 (5) — T7e: the census (#1370 `shared/e14-t7e`, `cross-lane`)

A new chat; #1351 merged; GitHub's taken. Staged the oracle's set (58 sums checked). The scoped verify passed. The user: T7e whole by workers one at a time; a flag for every extension's content in a format that cannot hold it (decision 36). Census tool `examples/census.rs`: 3 079 maps, no panic; its failures read (RMG-QUIRK-4 twice, two `strict-fixed` repairs). `quirk.rmg.format_content` (78, RMG-QUIRK-32: the RoE Conflux), `quirk.rmg.edge_walk_chord` (79, RMG-QUIRK-33), RMG-QUIRK-34 the pockets, the inbox's failing case not a quirk (decisions 37, 38); the re-hash (145 replays); seven RoE and AB oracle cases equal byte for byte (the harness's `H3RMGVERSION`, `H3RMGTOWN`); E18's audit rows; the bench workload. Full record: the log's `## T7e`.
