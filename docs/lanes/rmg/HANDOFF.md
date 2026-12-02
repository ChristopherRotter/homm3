# RMG lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E14** (the original's random map generator, ported to give the same map per seed): in progress since 2026-11-23. **Increments 1 to 6 closed** (the last 2026-12-02, decision 32; `docs/epics/E14-archive.md`): the survey `docs/rules/surveys/E14-generator.md`, the ledger `docs/rules/quirks-rmg.md`, the oracle and the phase oracle `ORACLE.md`, **ADR-0029**; `h3-rmg`: the rmg part, the frame, steps 1 to 15, the painters and the teams' draw (**the whole stream, `draws=` and `log=`, and every step's cells equal the phase oracle on 25 of 25**), the catalog `docs/rules/catalog/rmg.toml`. **Increment 7 refined** (decision 32: T7a to T7f, the epic's "Increment 7's tasks"; T7b closes the writer's gaps `cross-lane`, the user's consent).
- **Next:** **T7a** (read first, docs only: WRT-007's +0xC, the file's last fields, `rmg_write_map` against `h3_map::writer` field by field, the final gap list; RMG-QUIRK-16, -21's description, -23; E18's audit rows placed). It needs the executable staged; an oracle run needs the clone at `/home/claude/homm3` (`TRAPS.md`).
- **Open pull requests:** #1324 `shared/e14-t6d2` (`cross-lane`; T6d2 and increment 6's checkpoint; `rmg/e14-t6d2`, its first commits, has no PR of its own): watch it until it merges.
- **Owns** (`lanes.toml`): `crates/h3-rmg/`, `crates/h3-pack-rmg/` (`h3-map`'s `src/generated*` joins at increment 7, T7c), the packs' `rmg.toml`, the RMG rules (`docs/rules/catalog/rmg.toml`) and quirks, E14's epic, surveys and experiments, this folder.
- **Versions:** `RMG_RULESET_HASH_VERSION` 7 (T5c), `RMG_GENERATOR_VERSION` 1 (no map written before increment 7; `h3-rmg`); the core's `RULESET_HASH_VERSION` 54 (T2c, shared). `CrtRand` has none (its sequence is the original's).
- **Ids:** questions `RMG-Q<n>` (next 4; none open), quirks `RMG-QUIRK-<n>` (next 32; four candidates open in the ledger, increments 3 and 4's, for increment 7's census), stubs `RMG-STUB-<n>` (next 5; open: RMG-STUB-1 the writer's content), decisions next 33. Registry: 77 of 128 positions taken (52, 53, 56 to 72, 74 to 76 the rmg lane's `quirk.rmg` flags, 73 the town lane's); `faithful`'s core hash `0x9a8d4332e8ea5ca9` (E14 T6d2), `strict-fixed`'s `0x0bd901a144728cc7`.
- **Waiting on other lanes:** the town lane's answer on a neutral main town (RMG-QUIRK-23, for T7d); the ai lane's slow `original_data` example (its inbox, 2026-12-01). E18's counts-audit rows (this lane's inbox): at T7a and T7e.
- **Working agreement:** a checkpoint with the user per increment (decision 6); tokens first; read the executable in the cloud sandbox (`docs/exe/README.md`, "Setup"); a big task cut at a seam with the user, worker sub-agents allowed for its parts (2026-11-23); a couple of small tasks or one bigger per session (2026-11-24; 2026-12-02: T6d2 whole, one worker for the flags and the re-hash); quirk candidates asked one by one with their context and consequences (the user, 2026-11-30).

## Recent sessions

### 2026-12-02 (4) — T6d2 and increment 6's checkpoint (`shared/e14-t6d2`, #1324)

A new chat; staged the oracle's set from the PC (67 files and ERA's `CHANGELOG.md`, 58 sums checked; no oracle run). The setup's baseline passed every gate through `test`, stopped in coverage. The user kept T6d2 whole. `teams.rs` (RMG-WRT-004): the whole stream equal on 25 of 25 at the first run, once the rebuilt log used CR LF. The fixed sides of RMG-QUIRK-17 and -31; one worker registered the three flags (74 to 76) and re-hashed (136 replays). Decision 31: RMG-QUIRK-31's fix keeps bit 27 on every water cell (the ring is mostly water zones'); the teams' crash is RMG-QUIRK-3's. Decision 32: increment 6 closed, increment 7 cut into T7a to T7f, T7b's writer gaps `cross-lane`. Full record: the log's `## T6d2`, `## Increment 6's checkpoint`.

### 2026-12-02 (3) — T6d1: step 15, the rivers (`rmg/e14-t6d1`)

A new chat; staged the oracle's set from the PC (67 files and ERA's `CHANGELOG.md`, 58 sums checked); the setup's baseline ran the light gates (CI's fingerprint on `master`). The harness logs the cell past the generator's cells at step 15 (`xdd.c` 10., RMG-QUIRK-2); one oracle run (25 of 25, no ballast needed). One worker: `rivers.rs`, **25 of 25 to step 15 at the first run**, 0.16 s of a debug corpus pass; RMG-QUIRK-2's model `PAST`. The user classed the dry flood (RMG-QUIRK-4), the river marks (RMG-QUIRK-21's seventh item, its `strict-fixed` side here) and the left-border delta (RMG-QUIRK-2) (decision 30). Full record: the log's `## T6d1`.

### 2026-12-02 (2) — the corpus tests' time (`rmg/e14-corpus-time`, #1314)

A new chat; staged the oracle's set from the PC (67 files and ERA's `CHANGELOG.md`, 58 sums checked; not used: no oracle run). The setup's baseline passed every gate through `test`, stopped in coverage. CI's coverage log per binary: `h3_pack_rmg` 409 s after T6b, 769 s on #1311 (six tests generated all 25 cases to step 14 whatever they checked); `h3_map` 1 169 to 1 284 s, the job's largest (the adventure lane's inbox). `Trace::stop_after` and `GenerateError::Stopped`; the tests stop at their last step, the own-bytes test runs its 9 differing cases, the phase oracle's test takes the templates' checks and splits into land and islands. The user cut T6d after step 15 (decision 29). Full record: the log's `## The corpus tests' time`.
