# RMG lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E14** (the original's random map generator, ported to give the same map per seed): in progress since 2026-11-23. **Increments 1 to 6 closed** (the last 2026-12-02, decision 32; `docs/epics/E14-archive.md`): the survey `docs/rules/surveys/E14-generator.md`, the ledger `docs/rules/quirks-rmg.md`, the oracle and the phase oracle `ORACLE.md`, **ADR-0029**; `h3-rmg`: the rmg part, the frame, steps 1 to 15, the painters and the teams' draw (**the whole stream and every step's cells equal the phase oracle on 25 of 25**), the catalog `docs/rules/catalog/rmg.toml`. **Increment 7 refined** (decision 32; T7c cut in three, decision 34): **T7a to T7c3 done** (T7c2 2026-12-03: **the whole uncompressed `.h3m` equal the oracle's on 25 of 25**, `kept.txt`'s `bytes=` and `h3m=`; T7c3 2026-12-03: RMG-QUIRK-16's flag and -21's description, both sides tested).
- **Next:** **T7d**, a game on a generated map (read, import, `GameSetup`, the CLI; RMG-QUIRK-23's neutral main town still the town lane's question). For T7e: an RoE map with a Conflux, which the original writes and the writer's RoE layout refuses (the property test pins the refusal; a candidate for the user; the log's `## T7c2`).
- **Open pull requests:** see the newest session entry (T7c3's `shared/e14-t7c3`, `cross-lane`): watch it until it merges. (#1342 T7c2 merged 2026-12-03.)
- **Owns** (`lanes.toml`): `crates/h3-rmg/`, `crates/h3-pack-rmg/` `h3-map`'s `src/generated*` (since T7c1, #1335), the packs' `rmg.toml`, the RMG rules (`docs/rules/catalog/rmg.toml`) and quirks, E14's epic, surveys and experiments, this folder.
- **Versions:** `RMG_RULESET_HASH_VERSION` 8 (T7c1), `RMG_GENERATOR_VERSION` 1 (no map written before increment 7; `h3-rmg`); the core's `RULESET_HASH_VERSION` 54 (T2c, shared). `CrtRand` has none (its sequence is the original's).
- **Ids:** questions `RMG-Q<n>` (next 4; none open), quirks `RMG-QUIRK-<n>` (next 32; four candidates open in the ledger, increments 3 and 4's, for increment 7's census), stubs `RMG-STUB-<n>` (next 5; none open: RMG-STUB-1 closed at T7c2), decisions next 35. Registry: 78 of 128 positions taken (52, 53, 56 to 72, 74 to 77 the rmg lane's `quirk.rmg` flags, 73 the town lane's); `faithful`'s core hash `0x69e0e2d235178fc9` (E14 T7c3), `strict-fixed`'s `0x0bd901a144728cc7`.
- **Waiting on other lanes:** the town lane's answer on a neutral main town (RMG-QUIRK-23, for T7d); the ai lane's slow `original_data` example (its inbox, 2026-12-01). E18's counts-audit rows (this lane's inbox): at T7a and T7e.
- **Working agreement:** a checkpoint with the user per increment (decision 6); tokens first; read the executable in the cloud sandbox (`docs/exe/README.md`, "Setup"); a big task cut at a seam with the user, worker sub-agents allowed for its parts (2026-11-23); a couple of small tasks or one bigger per session (2026-11-24; 2026-12-02: T7b whole, two workers one at a time; 2026-12-03: T7c in three, T7c2 whole); quirk candidates asked one by one with their context and consequences (the user, 2026-11-30).

## Recent sessions

### 2026-12-03 (3) — T7c3: the fixed sides (`shared/e14-t7c3`, `cross-lane`)

A new chat; #1342 merged; GitHub's taken. Staged the oracle's set (67 files and ERA's `CHANGELOG.md`, 58 sums checked; no oracle run). The setup's baseline passed every gate through `test`, stopped in coverage. T7c3 whole: `quirk.rmg.witch_hut_mask` at position 77 (off: 0x0FFFEFDF; the corpus's 40 Witch Huts both ways), RMG-QUIRK-21's description with `quirk.rmg.cosmetic` off (the town chosen, the humans counted; the computers the rest, an agent decision), `faithful`'s core hash `0x69e0e2d235178fc9`: 142 replays' hash lines, `h3-server`'s pin, the bot reports, three inboxes. Full record: the log's `## T7c3`.

### 2026-12-03 (2) — T7c2: the objects (#1342 `rmg/e14-t7c2`)

A new chat; the PC's repo was behind GitHub (#1331, #1337 merged): GitHub's taken. Staged the oracle's set (67 files and ERA's `CHANGELOG.md`, 58 sums checked). The setup's baseline passed every gate through `test`, stopped in coverage. T7c2 whole (a cut of decision 34). One oracle run (`corpus`, a 1.9 GB ballast): the 25 maps kept locally to diff. `h3_map::generated`: the template table as read, the order decorations first with the serials, every body by its object's kind (typed where the body is not the editor's default, extra objects otherwise): the whole `.h3m` equal on 25 of 25 at the first run. The property test now writes and reads back every map: an RoE map with a Conflux is refused by the writer's RoE layout (for T7e, with the user). Full record: the log's `## T7c2`.

### 2026-12-03 (1) — T7c1: the header and cells (#1335 `shared/e14-t7c1`, #1337 `rmg/e14-t7c1`)

A new chat; the PC's repo was 42 commits behind GitHub (#1331 merged): GitHub's taken. Staged the oracle's set (67 files and ERA's `CHANGELOG.md`, 58 sums checked). The user cut T7c in three and chose the description's texts harvested (decision 34). The shared edge and paths; the texts and the decoration flag harvested (hash version 8); `Colours`' allowed and main towns (past position 7 refused); `h3_map::generated`: the header and cells equal the oracle's on 25 of 25 at the first run (one `corpus --record`: `head=` added, every other digest reproduced). Full record: the log's `## T7c1`.
