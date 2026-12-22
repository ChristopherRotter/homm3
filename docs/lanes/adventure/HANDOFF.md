# Adventure lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **Every epic of the lane is done:** E08 (2026-11-27), E10 (2026-12-05), F1 to F5 (2026-12-06) and **E12** (2026-12-22, T45, the audit; pending the user's word): `docs/epics/E12-map-objects.md`, its four increments' scopes, decisions 31 to 90 and tasks in `E12-archive.md`, the design notes `E12-design.md` (§1 to §72), each task's record and the audit's table in `E12-log.md`, the survey `docs/rules/surveys/E12-objects.md`.
- **Next: the user's to name.** Waiting for the user: **ADV-Q79** (`TWN-STUB-32`, the one stub left with E12: a specialist's upgrade away from a town; the queue's one entry, T46, `waiting`) and **ADV-Q78** (`FlyTo` as exactly a walk and its stop, built so). The inbox: `QUEUE.md`.
- **Open pull requests:** E12's stack, merged in this order: `shared/e12-t37` (#1763), `adventure/e12-t38` (#1766), `adventure/e12-t41` (#1768), `adventure/e12-t39`, `adventure/e12-t40`, `adventure/e12-t44` (each `cross-lane`), `adventure/e12-t42`, `adventure/e12-t45` with `shared/e12-t45`; `adventure/e12-t43` (#1767) goes to `master` alone.
- **Versions** (`docs/08-work-process.md`, "Versions"; read from the constants at T45): game state hash v51 (E24 M6 T6c1a), adventure state hash v36 (E12 T28b), adventure ruleset part v37 (E24 M6 T6c1a; its content hash `0x37cafd4eb7bf5ecf`, the goldens' and the bots' `engine.adventure`), **map import v42** (E12 T40), **adventure replay format v43** (E12 T44), the env's action encoding v31 (E12 T28a), **protocol v154** (E12 T44), the ai lane's `POLICY_VERSION` **37** and memory encoding **v22** (E12 T44); shared: core ruleset hash v56 and pack format v56 (E09 T92d), the quirk registry's **96 positions** (E12 T37), `faithful`'s core hash **`0xcc8b571ff7f40c08`** (the goldens' `ruleset_hash`, the bots' `engine.core`); battle state hash v57. No flat observation encoding for the adventure (E08 decision 187). Ownership: `lanes.toml` (`OVERVIEW.md`, "Ownership").
- **ADRs accepted**: ADR-0015 to -0017, amended for E08, E10, F4, F5 and E12's four increments, as built (T45). No draft open.
- **Design notes:** the code cites each as "increment N's design note §M"; E12's are in `E12-design.md`.
- **Ids:** questions `ADV-Q<n>` (next 80; 78 and 79 open, 77 unused), quirks `ADV-QUIRK-<n>` (next 94; the ledger `docs/rules/quirks-adventure.md` holds 1 to 33, 35 to 93; 14, 16, 64 withdrawn, 34 unused), stubs `ADV-STUB-<n>` (next 26; open: 8, E31's), rules `ADV-*` and `GAM-*` (new since E12's increment 3: `ADV-MOV-015`, `-016`, `GAM-HER-007`; `ADV-INF-009`, `-013` never used; the ai lane's `CPU-OBJ` next 017), disputes `D-<n>` (next 100; D-70 open, the town lane's), reading candidates `A-<n>` (next 81), batch MOB-1 next row 8, E12's decisions end at 90, its tasks at T45 (T46 proposed). Versions owned: game state hash, adventure state and ruleset-part hashes, map import, adventure replay format.
- **Working agreement:** a couple of tasks per checkpoint; the user confirms seams and ADRs; tokens first; fuzzing stable-only.

## Standing traps

Moved to `TRAPS.md`: forks without deep copies, RNG seeds server-only, template masks, staging the user's archives (`maps.tar`, `extracted.tar`), a shallow clone, extra target directories under `target/`, an experiment's map and template from one compile, shared changes and `cross-lane`.

## Recent sessions

### 2026-12-22 — E12's increment 4 built and E12 closed (T37 to T45)

On the user's instruction the stack was built in parallel: a lead and one sub-agent a task, all on Opus 5.6, each in a worktree and on a branch of its own, T38 to T41 and T44 each reviewed by a fresh agent that only read; then stacked and re-recorded in order. The sandbox's two cores were the bottleneck, so the full verify was dispatched on GitHub for the pushed branches (`docs/08-work-process.md`, "Local loop and gates"). T45, the audit: increment 4's five criteria and E12's seven, one gap for the user (ADV-Q79). Slip at the start: `git status`/`git log` ran in the user's repo folder (no new lock).

### 2026-12-21 (night, the second) — E12 T36b and two CI cases

Staged at the start and checked against the PC's sums: the four LODs, both executables, the DLLs, both `.snd`, the videos (`shell-videos.vid` too), `maps.tar`, `extracted.tar`, `maps-installs/`, `games/`, 40 MP3s, the three manuals. #1748 merged before the session. The CI case marked as a possible leak classified first with a second one (#1755: no leak, no engine bug), then T36b whole (the user's own, against the cut offered): the five rules left read again and measured, Part G closed, the drafts, ADV-Q76. Slip at the start: `git status`/`git log` ran in the user's repo folder (no new lock).

### 2026-12-21 (late evening) — E12 T36a, the computer's movement rules

Staged at the start: the four LODs, both executables, the DLLs, both `.snd`, the videos, `maps.tar`, `extracted.tar`, 40 MP3s, the three manuals (checked against the PC's sums). #1745 (T35) merged before the session (`master` a01932e). T36 cut in two by the user (decision 81); T36a docs only: five rules read again, measured over 160 games with a throwaway print in a worktree, Part G §54 to §60 written. Nothing decided: the four calls go to ADV-Q76 with T36b. Slip at the start: `git status`/`git log` ran in the user's repo folder (no new lock).
