# RMG lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E14** (the original's random map generator, ported to give the same map per seed): in progress since 2026-11-23. **Increments 1 to 6 closed** (the last 2026-12-02, decision 32; `docs/epics/E14-archive.md`): the survey `docs/rules/surveys/E14-generator.md`, the ledger `docs/rules/quirks-rmg.md`, the oracle and the phase oracle `ORACLE.md`, **ADR-0029**; `h3-rmg`: the rmg part, the frame, steps 1 to 15, the painters and the teams' draw, the catalog `docs/rules/catalog/rmg.toml`. **Increment 7: T7a to T7e done** (T7c2: **the whole `.h3m` equal on the corpus**; T7d1: a game on each; T7d2: `h3 rmg generate`; T7e: **the census**, 3 079 port-only maps through the whole pipeline in three formats and both profiles, **32 oracle cases** now, the 7 RoE and AB ones equal byte for byte; the ledger has **no open candidate**).
- **Next:** **T7f**, the closure (the client lane's Begin, CLT-STUB-12, and the server lane's inboxes; README and BACKLOG; increment 7's checkpoint and E14's with the user).
- **Open pull requests:** #1370 (`shared/e14-t7e`, T7e, `cross-lane`): watch it until it merges; before the merge, merge `master` in and re-run the re-hash script on any new `faithful` replay another lane added (the log's `## T7e`).
- **Owns** (`lanes.toml`): `crates/h3-rmg/`, `crates/h3-pack-rmg/`, `h3-map`'s `src/generated*`, `h3-cli`'s `src/rmg/`, `benches/rmg/` (since T7e), the packs' `rmg.toml`, the RMG rules and quirks, E14's epic, surveys and experiments, this folder.
- **Versions:** `RMG_RULESET_HASH_VERSION` 8, `RMG_GENERATOR_VERSION` 2 (T7e: `strict-fixed`'s maps moved); the core's `RULESET_HASH_VERSION` 54 (shared). `CrtRand` has none.
- **Ids:** questions `RMG-Q<n>` (next 4; none open), quirks `RMG-QUIRK-<n>` (next 35; **none open**), stubs `RMG-STUB-<n>` (next 5; none open), decisions next 39. Registry: 80 of 128 positions taken (52, 53, 56 to 72, 74 to 79 the rmg lane's flags, 73 the town lane's); `faithful`'s core hash `0x6b2b44bcc8ee8b09` (E14 T7e), `strict-fixed`'s `0x0bd901a144728cc7`.
- **Waiting on other lanes:** the ai lane's slow `original_data` example (its inbox, 2026-12-01); the town lane's review of the RoE Conflux import (its inbox, T7e).
- **Working agreement:** a checkpoint with the user per increment (decision 6); tokens first; read the executable in the cloud sandbox (`docs/exe/README.md`, "Setup"); a big task cut at a seam with the user, worker sub-agents allowed for its parts (2026-11-23); a couple of small tasks or one bigger per session (2026-11-24; T7e whole by workers one at a time, decision 36); quirk candidates asked one by one with their context and consequences (the user, 2026-11-30).

## Recent sessions

### 2026-12-03 (5) — T7e: the census (#1370 `shared/e14-t7e`, `cross-lane`)

A new chat; #1351 merged; GitHub's taken. Staged the oracle's set (58 sums checked). The scoped verify passed. The user: T7e whole by workers one at a time; a flag for every extension's content in a format that cannot hold it (decision 36). Census tool `examples/census.rs`: 3 079 maps, no panic; its failures read (RMG-QUIRK-4 twice, two `strict-fixed` repairs). `quirk.rmg.format_content` (78, RMG-QUIRK-32: the RoE Conflux), `quirk.rmg.edge_walk_chord` (79, RMG-QUIRK-33), RMG-QUIRK-34 the pockets, the inbox's failing case not a quirk (decisions 37, 38); the re-hash (145 replays); seven RoE and AB oracle cases equal byte for byte (the harness's `H3RMGVERSION`, `H3RMGTOWN`); E18's audit rows; the bench workload. Full record: the log's `## T7e`.

### 2026-12-03 (4) — T7d1 and T7d2: a game on a generated map (#1350 `shared/e14-t7d1`, #1351 `shared/e14-t7d2`, both `cross-lane`)

A new chat; #1347 merged; GitHub's taken. Staged the oracle's set (67 files and ERA's `CHANGELOG.md`, 58 sums checked; no oracle run). The setup's baseline passed every gate through `test`, stopped in coverage. The user cut T7d in two and chose RMG-QUIRK-23's game side as the original (decision 35). `h3-pack-rmg`'s phase-oracle tests gzip, read, import and build a game on each of the 25 written maps (96 main towns, one neutral); TWN-SET-001 accepts a neutral main town (the town lane's `check_starts`, another player's still refused). Three generated maps played eight days with `h3 adventure run`. The property test's failing case from the inbox reproduced and narrowed, not fixed. After #1350 merged, T7d2 (the user): `h3 rmg generate` in `h3-cli/src/rmg/` (the lane's in `lanes.toml`), the provenance printed, the file played by `h3 adventure run`. Full records: the log's `## T7d1`, `## T7d2`.

### 2026-12-03 (3) — T7c3: the fixed sides (#1347 `shared/e14-t7c3`, `cross-lane`)

A new chat; #1342 merged; GitHub's taken. Staged the oracle's set (67 files and ERA's `CHANGELOG.md`, 58 sums checked; no oracle run). The setup's baseline passed every gate through `test`, stopped in coverage. T7c3 whole: `quirk.rmg.witch_hut_mask` at position 77 (off: 0x0FFFEFDF; the corpus's 40 Witch Huts both ways), RMG-QUIRK-21's description with `quirk.rmg.cosmetic` off (the town chosen, the humans counted; the computers the rest, an agent decision), `faithful`'s core hash `0x69e0e2d235178fc9`: 142 replays' hash lines, `h3-server`'s pin, the bot reports, three inboxes. Full record: the log's `## T7c3`.
