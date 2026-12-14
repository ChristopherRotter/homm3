# Adventure lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E08 done** (2026-11-27; `docs/epics/E08-archive.md`, `E08-log.md`). **E10 done** (2026-12-05; `E10-archive.md`, `E10-design.md`, `E10-log.md`). **F1 to F5 done** (2026-12-05, -06; `QUEUE-ARCHIVE.md`). **E12** (`docs/epics/E12-map-objects.md`; four increments; the survey `docs/rules/surveys/E12-objects.md`; the design notes `E12-design.md`; each task's record in `E12-log.md`): **increments 1 and 2** closed (2026-12-08, 2026-12-11; `E12-archive.md`, decisions 31 to 58). **Increment 3** (the information objects and the four spells) **refined** by T21 (2026-12-11: `E12-design.md` Part F, §36 to §53; the drafts `adr-drafts/0015-`, `0016-`, `0017-e12-increment-3.md`, accepted at ADV-Q75; decisions 59 to 66); its tasks T22 to T35 in the epic; **T22 and T23 done** (2026-12-14: the drafts applied; the two quirk flags).
- **Open pull requests:** **#1650** `shared/e12-t22` (T22, `cross-lane`, docs only) and **T23_PR** `shared/e12-t23` (T23, `cross-lane`, stacked on #1650: merge #1650 first, then rebase T23's with `git rebase --onto origin/master <T22's head>`); watch both until they merge. #1648 (T21) merged.
- **Next:** **T24** (`QUEUE.md`: the three kinds, the Eye's and the Hut's visits; adventure part v34), then T25 (the Cover's visit, `cross-lane` town). The inbox: the scoped coverage gate's last 4 regions on `master` (`h3-game`'s `setup.rs` Catapult wear, executed only by other crates' tests); five latent seeds of `master` in `h3-map`'s properties; the town, ai and map-client lanes' notes for review.
- **Versions** (`docs/08-work-process.md`, "Versions"; each with its last change): game state hash v49 (the town lane's E09 T88), adventure state hash v35 (the ai lane's E31 T5h: the seats' kinds; v34 E12 T14a), adventure ruleset part v33 (the ai lane's E31 T5h; v32 E12 T14a), **map import v39** (E12 T19: the quests; v38 the town lane's E09 T87), adventure replay format v40 (the town lane's E09 T90); the adventure part's content hash `0x348bb4f3651f282d` (the goldens' and the bots' `engine.adventure`); the env's action encoding v30; `h3-protocol`'s v138 (the map-client sub-lane's); shared: core ruleset hash v55, pack format v55, the quirk registry's 92 positions (E12 T23; `faithful`'s core hash `0xd0974f1504391ae2`, the goldens' `ruleset_hash` and the bots' `engine.core`); the battle lane's battle state hash v57. No flat observation encoding for the adventure (decision 187). Ownership: `lanes.toml` (`OVERVIEW.md`, "Ownership").
- **ADRs accepted**: ADR-0015 to -0017, amended for E08, E10, F4, F5 and E12's increments 1 to 3 (T13, T22; increment 3's as designed, rewritten as built by T35). No draft open.
- **Design notes:** the code cites each as "increment N's design note §M"; E12's are in `E12-design.md`.
- **Ids:** questions `ADV-Q<n>` (next 76; none open), quirks `ADV-QUIRK-<n>` (the ledger `docs/rules/quirks-adventure.md` holds 1 to 33, 35 to 83; 14, 16, 64 withdrawn, 34 unused; 84 and 85 reserved for T33 by increment 3's note §49; next 86), stubs `ADV-STUB-<n>` (next 26; open: 8 E31's, 19 and 24 E12's, 23 E09's), rules `ADV-*` and `GAM-*` (last `ADV-QST-010`, `-012`, `-013` (E12 T19); E12's proposed `ADV-INF-001` to `-012` (increment 3's note; the computer's as CPU rows); the ai lane's `CPU-OBJ` next 016), disputes `D-<n>` (next 99; D-70 open, the town lane's), reading candidates `A-<n>` (next 73), batch MOB-1 next row 8; E08's decisions end at 424, E10's at 64, E12's at 66. Versions owned: game state hash, adventure state and ruleset-part hashes, map import, adventure replay format.
- **Working agreement:** a couple of tasks per checkpoint; the user confirms seams and ADRs; tokens first; fuzzing stable-only.

## Standing traps

Moved to `TRAPS.md`: forks without deep copies, RNG seeds server-only, template masks, staging the user's archives (`maps.tar`, `extracted.tar`), a shallow clone, extra target directories under `target/`, an experiment's map and template from one compile, shared changes and `cross-lane`.

## Recent sessions

### 2026-12-14 — E12 T22 and T23, the drafts applied and the two quirk flags

Baseline: CI green on `master` 1a3b0f1 (#1649). Staged at the start: the four LODs, both executables, the DLLs, both `.snd`, the videos, `maps.tar`, `extracted.tar`, 40 MP3s. The user: a couple of small tasks per session, a big one cut at a seam and confirmed first; T22 and T23 taken. T22 (#1650): the drafts into ADR-0015 to -0017 (the quests' v39 correction already T20's), the glossary, the security section. T23 (stacked): `QuirkFlag(90)`, `(91)`; the new `faithful` hash read from a recorded header (`h3 adventure verify` names no value); 173 headers patched, all 180 verify; the bots regenerated (only `engine.core`). Scoped verify with original data: all pass but `check-lane` (by design) and coverage (`master`'s 4). T24 and T25 queued.

### 2026-12-11 — E12 T21, increment 3's design note

After T20 in the same sandbox (#1642 and #1643 merged). The user: no cut, sub-agents to keep the runner's context lean: three wrote Part F (the objects §36 to §41, the spells §42 to §48, the shared sections, drafts and ADV-Q75 §49 to §53), a fourth applied the checkpoint. ADV-Q75 asked in two rounds of four: decisions 59 to 66 (the user against the recommendation once: the env casts all ten, action encoding v31 at T28). Docs only; check-docs and doc-drift pass.

### 2026-12-11 — E12 T20, the audit of increment 2

Baseline: CI on `master` c4da3de (#1637) running at the start; the setup's full baseline stopped (code of 0b6d6e3). Staged at the start: the four LODs, both executables, the DLLs, both `.snd`, the videos, `maps.tar`, `extracted.tar`, 40 MP3s, the editions' map tars, the `sod-install` texts, the saves. The user: small tasks or one bigger one. The audit found criterion 6's property missing; the user: write it in T20 (decision 58). Scoped verify with original data: all pass but coverage (4 regions of `master`: the Catapult wear, the inbox note narrowed). The queue's informational inbox notes moved to `QUEUE-ARCHIVE.md` (13.6 KB).
