# RMG lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E14** (the original's random map generator, ported to give the same map per seed): in progress since 2026-11-23. **Increments 1 to 4 closed** (2026-11-24, RMG-Q2; 2026-11-25, decision 10; 2026-11-27, decision 11; 2026-11-30, decision 19; `docs/epics/E14-archive.md`): the survey `docs/rules/surveys/E14-generator.md`, the ledger `docs/rules/quirks-rmg.md`, the oracle and the phase oracle `ORACLE.md`, **ADR-0029** (`docs/adr/0029-original-map-generator.md`); `h3-rmg`: the rmg part, the frame, steps 1 to 7 and the game's terrain painter (**the draws and cells equal the phase oracle on 25 of 25 to step 7**, step 7 in the 7 cases that run it), the catalog `docs/rules/catalog/rmg.toml` (80 rules). **Increment 5 refined** (mines and treasures, steps 8 to 10; T5a to T5e, decision 19; the epic's "Increment 5's tasks").
- **Next:** **T5a** (the pile ring, code reading only; its queue entry), then T5b (steps 8 and 9). Open for later steps: RMG-QUIRK-1's form until step 10 (T5e, decision 19); the ledger's deferred items: the cost-1 re-carve (T5b), bit 27 on water beside walls (increment 6), the enclosed pockets (increment 7's census). Every oracle run needs the clone at `/home/claude/homm3` (`TRAPS.md`).
- **Open pull requests:** see the newest session entry (T4e's, `rmg/e14-t4e`; the README's row in a `shared/` one).
- **Owns** (`lanes.toml`): `crates/h3-rmg/`, `crates/h3-pack-rmg/` (`h3-map`'s `src/generated*` joins at increment 7), the packs' `rmg.toml`, the RMG rules (`docs/rules/catalog/rmg.toml`) and quirks, E14's epic, surveys and experiments, this folder.
- **Versions:** `RMG_RULESET_HASH_VERSION` 6 (T4d2), `RMG_GENERATOR_VERSION` 1 (no map written before increment 7; `h3-rmg`); the core's `RULESET_HASH_VERSION` 54 (T2c, shared). `CrtRand` has none (its sequence is the original's).
- **Ids:** questions `RMG-Q<n>` (next 4; none open), quirks `RMG-QUIRK-<n>` (next 28; six candidates open in the ledger: three deferred by decision 19, three for increment 7's census), stubs `RMG-STUB-<n>` (next 4; open: RMG-STUB-1 steps 8 to 15), decisions next 20. Registry: 68 of 128 positions taken (52, 53, 56 to 67 the rmg lane's `quirk.rmg` flags); `faithful`'s core hash `0x2f61a695365759ba` (T4d2).
- **Waiting on other lanes:** the writer's seven gaps (survey §3.3.3) before increment 7, in the adventure (1 to 6) and town (7) lanes' inboxes; the town lane's answer on a neutral main town (RMG-QUIRK-23).
- **Working agreement:** a checkpoint with the user per increment (decision 6); tokens first; read the executable in the cloud sandbox (`docs/exe/README.md`, "Setup"); a big task cut at a seam with the user, worker sub-agents allowed for its parts (2026-11-23); a couple of small tasks or one bigger per session (2026-11-24); quirk candidates asked one by one with their context and consequences (the user, 2026-11-30).

## Recent sessions

### 2026-11-30 — T4e step 7, the junctions; increment 4's checkpoint (`rmg/e14-t4e`)

A new chat; staged the oracle's set from the PC (67 files, 58 sums checked); #1239 had merged; the setup's baseline stopped in coverage (disk; CI's green `master` stands for it). Step 7 read and ported (`junctions.rs`, RMG-OBS-001, -002): equal to the phase oracle on the 7 junction cases at the first run, no oracle run needed. Step 7's faults typed; a treasure or junction zone's colour towns past position 7 refused (RMG-QUIRK-4). RMG-QUIRK-1's model through step 7: 23 of 25, no water town type read yet. **Checkpoint** (decision 19): increment 4 closed, increment 5 cut T5a to T5e, RMG-QUIRK-1 until step 10, RMG-QUIRK-25's fix kept, the eight open candidates one by one (five harmless, three deferred). Full record: the log's `## T4e`, `## Increment 4's checkpoint`.

### 2026-11-30 — T4d2 the Border Guards, whole (`shared/e14-t4d2`, `cross-lane`)

A new chat; staged the oracle's set from the PC (68 files, 58 sums checked); the VM restarted once (the baseline lost: CI's green `master` stands for it); the session's server stopped once (worker 2 resumed). **Why the tents find no room:** they don't lack it: the Keymaster colour +0xF5C is never initialised (the generator is a stack object), no tent matches, nothing is placed or drawn; step 10 never offers a tent either. The user: RMG-QUIRK-27 fix-optional, T4d2 whole with workers (decision 17); RMG-QUIRK-8 retired after worker 1's reading (decision 18). Two workers: the Border Guards (`h3-rmg`); the six flags (62 to 67), the guard tables harvested, the core hash re-pinned (123 replays, `record.rs`, the bot reports). Step 6 still equal on 25 of 25. Full record: the log's `## T4d2`.

### 2026-11-28 — T4d1 step 6's connections but the Border Guards (`rmg/e14-t4d1`)

A new chat; staged the oracle's set from the PC (67 files, 58 sums checked); #1217 had merged; the setup's local baseline stopped (CI's green `master` stands for it). The oracle's run showed no corpus case reaches a Border Guard: the user cut T4d at them (decision 15) and put the six flags in T4d2's one re-hash (decision 16). A Ready or Not case recorded (`m1-2p-ready`); seven oracle maps place no guard (the tents find no room). Three workers in turn: the frame, land and guards; shipyards and gates; monoliths and the whole step. Step 6's draws and cells equal on 25 of 25. Master merged in. Full record: the log's `## T4d1`.
