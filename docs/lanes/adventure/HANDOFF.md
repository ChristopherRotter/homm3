# Adventure lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E08 done** (2026-11-27; `docs/epics/E08-archive.md`, `E08-log.md`). **E10 done** (2026-12-05; `E10-archive.md`, `E10-design.md`, `E10-log.md`). **F1 to F5 done** (2026-12-05, -06; `QUEUE-ARCHIVE.md`). **E12** (`docs/epics/E12-map-objects.md`; four increments; the survey `docs/rules/surveys/E12-objects.md`; the design notes `E12-design.md`; each task's record in `E12-log.md`): **increment 1** closed 2026-12-08, **increment 2** (the quests) closed 2026-12-11 by T20 (the audit: five criteria held as built, criterion 6's property over random visits built by T20, decision 58; ADRs and the security doc as built in `shared/e12-t20`; both in `E12-archive.md`, decisions 31 to 58). **Increment 3** (the information objects and the four spells) next.
- **Open pull requests:** this session's **#1642** (`shared/e12-t20`, docs only; merges first) and the `adventure/e12-t20` pull request (the property, the epic's close, the queue). Watch both until they merge.
- **Next:** **T21** (`QUEUE.md`: increment 3's design note and drafts, the checkpoint ADV-Q75). The inbox: the scoped coverage gate's last 4 regions on `master` (`h3-game`'s `setup.rs` Catapult wear, executed only by other crates' tests); five latent seeds of `master` in `h3-map`'s properties; the town, ai and map-client lanes' notes for review.
- **Versions** (`docs/08-work-process.md`, "Versions"; each with its last change): game state hash v49 (the town lane's E09 T88), adventure state hash v35 (the ai lane's E31 T5h: the seats' kinds; v34 E12 T14a), adventure ruleset part v32 (E12 T14a), **map import v39** (E12 T19: the quests; v38 the town lane's E09 T87), adventure replay format v39 (E09 T82); the adventure part's content hash `0x348bb4f3651f282d` (the goldens' and the bots' `engine.adventure`); the env's action encoding v30; `h3-protocol`'s v138 (the map-client sub-lane's); shared: core ruleset hash v55, pack format v55, the quirk registry's 90 positions (the town lane's E09 T89a); the battle lane's battle state hash v57. No flat observation encoding for the adventure (decision 187). Ownership: `lanes.toml` (`OVERVIEW.md`, "Ownership").
- **ADRs accepted**: ADR-0015 to -0017, amended for E08, E10, F4, F5 and E12's increments 1 and 2 (T13). No draft open.
- **Design notes:** the code cites each as "increment N's design note §M"; E12's are in `E12-design.md`.
- **Ids:** questions `ADV-Q<n>` (next 75; none open), quirks `ADV-QUIRK-<n>` (the ledger `docs/rules/quirks-adventure.md` holds 1 to 33, 35 to 81; 14, 16, 64 withdrawn, 34 unused; next 82), stubs `ADV-STUB-<n>` (next 26; open: 8 E31's, 19 and 24 E12's, 23 E09's), rules `ADV-*` and `GAM-*` (last `ADV-QST-010`, `-012`, `-013` (E12 T19); E12's proposed `ADV-INF-001` to `-013`; the ai lane's `CPU-OBJ` next 016), disputes `D-<n>` (next 99; D-70 open, the town lane's), reading candidates `A-<n>` (next 73), batch MOB-1 next row 8; E08's decisions end at 424, E10's at 64, E12's at 58. Versions owned: game state hash, adventure state and ruleset-part hashes, map import, adventure replay format.
- **Working agreement:** a couple of tasks per checkpoint; the user confirms seams and ADRs; tokens first; fuzzing stable-only.

## Standing traps

Moved to `TRAPS.md`: forks without deep copies, RNG seeds server-only, template masks, staging the user's archives (`maps.tar`, `extracted.tar`), a shallow clone, extra target directories under `target/`, an experiment's map and template from one compile, shared changes and `cross-lane`.

## Recent sessions

### 2026-12-11 — E12 T20, the audit of increment 2

Baseline: CI on `master` c4da3de (#1637) running at the start; the setup's full baseline stopped (code of 0b6d6e3). Staged at the start: the four LODs, both executables, the DLLs, both `.snd`, the videos, `maps.tar`, `extracted.tar`, 40 MP3s, the editions' map tars, the `sod-install` texts, the saves. The user: small tasks or one bigger one. The audit found criterion 6's property missing; the user: write it in T20 (decision 58). Scoped verify with original data: all pass but coverage (4 regions of `master`: the Catapult wear, the inbox note narrowed). The queue's informational inbox notes moved to `QUEUE-ARCHIVE.md` (13.6 KB).

### 2026-12-10 — E12 T19, the import

Baseline: CI on `master` b6f3b34 (#1628) running at the start; the setup's full baseline stopped. Staged at the start: the four LODs, both executables, the DLLs, both `.snd`, the videos, `maps.tar`, `extracted.tar`, 40 MP3s. The user: T19 whole (two parts recommended), the prisoner as the original, the count pins `cross-lane`. The census needed the hut's three subclasses (the design note said one). Goldens' scripts found with a throwaway test in `h3-cli/tests`. Scoped verify with original data: all pass but `check-lane` (by design), coverage at `master`'s 51 once `GameSetup::prisoner_hero` had an `h3-game` test, and `h3-map`'s `every_step_keeps_the_commands_invariants` with a fifth latent seed of `master` (the inbox); re-run, `test` passes.

### 2026-12-10 — E12 T18b, the Seer's Hut's value and answer

Baseline: CI on `master` b544cd8 (#1621, the town lane's E09 T88) running at the start; the setup's full baseline stopped (#1619, T18a, merged at 18:27 UTC). Staged at the start: the four LODs, both executables, the DLLs, both `.snd`, the videos, `maps.tar`, `extracted.tar`, 39 MP3s. The user: small tasks or one bigger one, a seam confirmed if big; T18b whole (no seam needed). Code in `h3-game`'s `computer` (`objects/seer.rs` new, `objects.rs`, `quests.rs`, `answer.rs`; `cross-lane`); measured on `computer-turns-towns-36` (+0.054 %, the allocator). No version or replay moved. Scoped verify with original data: all pass but `check-lane` (by design), coverage at `master`'s 51 and `h3-map`'s `every_step_keeps_the_commands_invariants` with a fourth seed that fails identically on `master` b544cd8 (the inbox; `h3-pack-adventure` run alone: passes).
