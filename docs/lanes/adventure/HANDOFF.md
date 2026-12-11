# Adventure lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E08 done** (2026-11-27; `docs/epics/E08-archive.md`, `E08-log.md`). **E10 done** (2026-12-05; `E10-archive.md`, `E10-design.md`, `E10-log.md`). **F1 to F5 done** (2026-12-05, -06; `QUEUE-ARCHIVE.md`). **E12** (`docs/epics/E12-map-objects.md`; four increments; the survey `docs/rules/surveys/E12-objects.md`; the design notes `E12-design.md`; each task's record in `E12-log.md`): **increments 1 and 2** closed (2026-12-08, 2026-12-11; `E12-archive.md`, decisions 31 to 58). **Increment 3** (the information objects and the four spells) **refined** by T21 (2026-12-11: `E12-design.md` Part F, §36 to §53; the drafts `adr-drafts/0015-`, `0016-`, `0017-e12-increment-3.md`, accepted at ADV-Q75; decisions 59 to 66); its tasks T22 to T35 in the epic.
- **Open pull requests:** this session's `adventure/e12-t21` pull request (docs only). #1642 and #1643 (T20) merged.
- **Next:** **T22** (`QUEUE.md`: the drafts applied, `shared/e12-t22`, docs only), then **T23** (the two quirk flags, `shared/`, `cross-lane`). The inbox: the scoped coverage gate's last 4 regions on `master` (`h3-game`'s `setup.rs` Catapult wear, executed only by other crates' tests); five latent seeds of `master` in `h3-map`'s properties; the town, ai and map-client lanes' notes for review.
- **Versions** (`docs/08-work-process.md`, "Versions"; each with its last change): game state hash v49 (the town lane's E09 T88), adventure state hash v35 (the ai lane's E31 T5h: the seats' kinds; v34 E12 T14a), adventure ruleset part v33 (the ai lane's E31 T5h; v32 E12 T14a), **map import v39** (E12 T19: the quests; v38 the town lane's E09 T87), adventure replay format v39 (E09 T82); the adventure part's content hash `0x348bb4f3651f282d` (the goldens' and the bots' `engine.adventure`); the env's action encoding v30; `h3-protocol`'s v138 (the map-client sub-lane's); shared: core ruleset hash v55, pack format v55, the quirk registry's 90 positions (the town lane's E09 T89a); the battle lane's battle state hash v57. No flat observation encoding for the adventure (decision 187). Ownership: `lanes.toml` (`OVERVIEW.md`, "Ownership").
- **ADRs accepted**: ADR-0015 to -0017, amended for E08, E10, F4, F5 and E12's increments 1 and 2 (T13). No draft open.
- **Design notes:** the code cites each as "increment N's design note §M"; E12's are in `E12-design.md`.
- **Ids:** questions `ADV-Q<n>` (next 76; none open), quirks `ADV-QUIRK-<n>` (the ledger `docs/rules/quirks-adventure.md` holds 1 to 33, 35 to 81; 14, 16, 64 withdrawn, 34 unused; next 82; 82 to 85 reserved by increment 3's note §49), stubs `ADV-STUB-<n>` (next 26; open: 8 E31's, 19 and 24 E12's, 23 E09's), rules `ADV-*` and `GAM-*` (last `ADV-QST-010`, `-012`, `-013` (E12 T19); E12's proposed `ADV-INF-001` to `-012` (increment 3's note; the computer's as CPU rows); the ai lane's `CPU-OBJ` next 016), disputes `D-<n>` (next 99; D-70 open, the town lane's), reading candidates `A-<n>` (next 73), batch MOB-1 next row 8; E08's decisions end at 424, E10's at 64, E12's at 66. Versions owned: game state hash, adventure state and ruleset-part hashes, map import, adventure replay format.
- **Working agreement:** a couple of tasks per checkpoint; the user confirms seams and ADRs; tokens first; fuzzing stable-only.

## Standing traps

Moved to `TRAPS.md`: forks without deep copies, RNG seeds server-only, template masks, staging the user's archives (`maps.tar`, `extracted.tar`), a shallow clone, extra target directories under `target/`, an experiment's map and template from one compile, shared changes and `cross-lane`.

## Recent sessions

### 2026-12-11 — E12 T21, increment 3's design note

After T20 in the same sandbox (#1642 and #1643 merged). The user: no cut, sub-agents to keep the runner's context lean: three wrote Part F (the objects §36 to §41, the spells §42 to §48, the shared sections, drafts and ADV-Q75 §49 to §53), a fourth applied the checkpoint. ADV-Q75 asked in two rounds of four: decisions 59 to 66 (the user against the recommendation once: the env casts all ten, action encoding v31 at T28). Docs only; check-docs and doc-drift pass.

### 2026-12-11 — E12 T20, the audit of increment 2

Baseline: CI on `master` c4da3de (#1637) running at the start; the setup's full baseline stopped (code of 0b6d6e3). Staged at the start: the four LODs, both executables, the DLLs, both `.snd`, the videos, `maps.tar`, `extracted.tar`, 40 MP3s, the editions' map tars, the `sod-install` texts, the saves. The user: small tasks or one bigger one. The audit found criterion 6's property missing; the user: write it in T20 (decision 58). Scoped verify with original data: all pass but coverage (4 regions of `master`: the Catapult wear, the inbox note narrowed). The queue's informational inbox notes moved to `QUEUE-ARCHIVE.md` (13.6 KB).

### 2026-12-10 — E12 T19, the import

Baseline: CI on `master` b6f3b34 (#1628) running at the start; the setup's full baseline stopped. Staged at the start: the four LODs, both executables, the DLLs, both `.snd`, the videos, `maps.tar`, `extracted.tar`, 40 MP3s. The user: T19 whole (two parts recommended), the prisoner as the original, the count pins `cross-lane`. The census needed the hut's three subclasses (the design note said one). Goldens' scripts found with a throwaway test in `h3-cli/tests`. Scoped verify with original data: all pass but `check-lane` (by design), coverage at `master`'s 51 once `GameSetup::prisoner_hero` had an `h3-game` test, and `h3-map`'s `every_step_keeps_the_commands_invariants` with a fifth latent seed of `master` (the inbox); re-run, `test` passes.
