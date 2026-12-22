# Adventure lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E08 done** (2026-11-27; `docs/epics/E08-archive.md`, `E08-log.md`). **E10 done** (2026-12-05; `E10-archive.md`, `E10-design.md`, `E10-log.md`). **F1 to F5 done** (2026-12-05, -06; `QUEUE-ARCHIVE.md`). **E12** (`docs/epics/E12-map-objects.md`; four increments; the survey `docs/rules/surveys/E12-objects.md`; the design notes `E12-design.md`; each task's record in `E12-log.md`): **increments 1 to 3 closed** (2026-12-08, -11, -21: T11, T20, T35; `E12-archive.md`, decisions 31 to 80). **Increment 4** (the computer's own map rules and the close) refined 2026-12-21 (T36a, T36b; ADV-Q76, decisions 81 to 90; Part G, §54 to §72): nine tasks, T37 to T45, the last closing E12; **T37 done** 2026-12-22 (the drafts, the two flags, the re-hash), **T38 done** 2026-12-22 (the computer's moves into the fog, its free Dimension Door).
- **Open pull requests:** E12's stack, `shared/e12-t37` (T37, `cross-lane`, #1763) at its bottom, `adventure/e12-t38` (T38, `cross-lane`) on it, opened by the session's lead. #1760 (T36b) merged 2026-12-21.
- **Next:** the stack's next, T39 (`FlyTo`), then T40 to T44, in any order the queue's "Depends on" allows; then T45, the audit. The inbox holds only the three old seeds of `h3-map`'s properties (T43); the scoped coverage gate's last 4 regions on `master` too (`setup.rs`' Catapult wear, T43).
- **Versions** (`docs/08-work-process.md`, "Versions"; each with its last change; read from `master`'s constants at T35): game state hash v51 (the map-client lane's E24 M6 T6c1a: the rumours), **adventure state hash v36** (E12 T28b), **adventure ruleset part v37** (E24 M6 T6c1a; v36 E12 T34a), **map import v41** (E24 M6 T6c1a; v40 E12 T27a), adventure replay format v41 (E24 M8 T6c: Quick Combat); the adventure part's content hash `0x37cafd4eb7bf5ecf` (the goldens' and the bots' `engine.adventure`); the env's **action encoding v31** (E12 T28a); `h3-protocol`'s v150 (E24 M8 T7b1; v147 E12 T34b); shared: core ruleset hash v56, pack format v56 (the town lane's E09 T92d), the quirk registry's **96 positions** (E12 T37: `QuirkFlag(94)`, `QuirkFlag(95)`; `faithful`'s core hash **`0xcc8b571ff7f40c08`**, the goldens' `ruleset_hash` and the bots' `engine.core`); the battle lane's battle state hash v57; the ai lane's `POLICY_VERSION` 33 (E12 T38), its memory's encoding unmoved. No flat observation encoding for the adventure (decision 187). Ownership: `lanes.toml` (`OVERVIEW.md`, "Ownership").
- **ADRs accepted**: ADR-0015 to -0017, amended for E08, E10, F4, F5 and E12's increments 1 to 4 (T37; increment 4's as designed, ADR-0030's points 11 and 14 with it, rewritten as built by T45). No draft open.
- **Design notes:** the code cites each as "increment N's design note §M"; E12's are in `E12-design.md`.
- **Ids:** questions `ADV-Q<n>` (next 77; none open), quirks `ADV-QUIRK-<n>` (the ledger `docs/rules/quirks-adventure.md` holds 1 to 33, 35 to 93; 14, 16, 64 withdrawn, 34 unused; 86 the map-client sub-lane's door quirk; 87 E12 T34a, 88 E12 T35; 89 to 93 E12 T37, built by T38 (89, 92's Door) to T41; next 94), stubs `ADV-STUB-<n>` (next 26; open: 8 E31's, 23 E09's), rules `ADV-*` and `GAM-*` (E12's `ADV-MOV-015`, T38; `ADV-INF-001` to `-008`, `-010` to `-012`; the survey's proposed `ADV-INF-009` became TWN-VEW-003's, ADV-GAR-006's and the computer's CPU rows; the ai lane's `CPU-OBJ` next 017), disputes `D-<n>` (next 100; D-70 open, the town lane's; D-99 settled by `ADV-QUIRK-88`), reading candidates `A-<n>` (next 81), batch MOB-1 next row 8; E08's decisions end at 424, E10's at 64, E12's at 90. Versions owned: game state hash, adventure state and ruleset-part hashes, map import, adventure replay format.
- **Working agreement:** a couple of tasks per checkpoint; the user confirms seams and ADRs; tokens first; fuzzing stable-only.

## Standing traps

Moved to `TRAPS.md`: forks without deep copies, RNG seeds server-only, template masks, staging the user's archives (`maps.tar`, `extracted.tar`), a shallow clone, extra target directories under `target/`, an experiment's map and template from one compile, shared changes and `cross-lane`.

## Recent sessions

### 2026-12-21 (night, the second) — E12 T36b and two CI cases

Staged at the start and checked against the PC's sums: the four LODs, both executables, the DLLs, both `.snd`, the videos (`shell-videos.vid` too), `maps.tar`, `extracted.tar`, `maps-installs/`, `games/`, 40 MP3s, the three manuals. #1748 merged before the session. The CI case marked as a possible leak classified first with a second one (#1755: no leak, no engine bug), then T36b whole (the user's own, against the cut offered): the five rules left read again and measured, Part G closed, the drafts, ADV-Q76. Slip at the start: `git status`/`git log` ran in the user's repo folder (no new lock).

### 2026-12-21 (late evening) — E12 T36a, the computer's movement rules

Staged at the start: the four LODs, both executables, the DLLs, both `.snd`, the videos, `maps.tar`, `extracted.tar`, 40 MP3s, the three manuals (checked against the PC's sums). #1745 (T35) merged before the session (`master` a01932e). T36 cut in two by the user (decision 81); T36a docs only: five rules read again, measured over 160 games with a throwaway print in a worktree, Part G §54 to §60 written. Nothing decided: the four calls go to ADV-Q76 with T36b. Slip at the start: `git status`/`git log` ran in the user's repo folder (no new lock).

### 2026-12-21 (night) — E12 T35, increment 3's audit

Staged at the start: the four LODs, both executables, the DLLs, both `.snd`, the videos, `maps.tar`, `extracted.tar`, 40 MP3s, the three manuals. #1737 (T34c) merged before the session (`master` 714bbaa, CI green; the setup's light gates only). T35 whole with sub-agents (decision 78): three workers (the property; the shared docs as built; D-99's quirk and re-hash), two questions on the review (decisions 79, 80). The HANDOFF's versions line had gone stale (other lanes' bumps): read from the constants. Slip at the start: `git log`/`git status`/`git branch` ran in the user's repo folder (no new lock).
