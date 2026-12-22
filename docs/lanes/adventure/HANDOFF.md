# Adventure lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **Every epic of the lane is done:** E08 (2026-11-27), E10 (2026-12-05), F1 to F5 (2026-12-06) and **E12** (closed 2026-12-22 by T45, the audit): `docs/epics/E12-map-objects.md`; its four increments' scopes, decisions 31 to 94 and tasks in `E12-archive.md`, the design notes `E12-design.md` (§1 to §72), each task's record and the audit's table in `E12-log.md`, the survey `docs/rules/surveys/E12-objects.md`.
- **Next: the user's to name.** Nothing queued; the inbox: `QUEUE.md`. Waiting for the user: **ADV-Q81** (a computer's flight over a monster on the water beside the shore: refused by the engine, the walk then ends for the day; recommended the original's, as ADV-Q80's answer; blocks nothing).
- **Open pull requests:** **#1776** `adventure/e12-increment-4` (`cross-lane`): the rest of E12's increment 4 in one (T39, T40, T44, T42, T46, T45, the shared documents; E12 decision 93); after it `adventure/e12-t47` (`cross-lane` ai: ADV-Q80's answer, a computer's flight over the water an object is entered from; decision 94). Merged 2026-12-22: #1763 (T37), #1766 (T38), #1768 (T41), #1767 (T43).
- **Versions** (`docs/08-work-process.md`, "Versions"; read from the constants at T45): game state hash v51 (E24 M6 T6c1a), adventure state hash v36 (E12 T28b), adventure ruleset part v37 (E24 M6 T6c1a; its content hash `0x37cafd4eb7bf5ecf`, the goldens' and the bots' `engine.adventure`), **map import v42** (E12 T40), **adventure replay format v44 (E12 T46)**, the env's action encoding v31 (E12 T28a), **protocol v156 (E12 T46)**, the ai lane's `POLICY_VERSION` **38** (E12 T47) and memory encoding **v22** (E12 T44); shared: core ruleset hash v56 and pack format v56 (E09 T92d), the quirk registry's **96 positions** (E12 T37), `faithful`'s core hash **`0xcc8b571ff7f40c08`** (the goldens' `ruleset_hash`, the bots' `engine.core`); battle state hash v57. No flat observation encoding for the adventure (E08 decision 187). Ownership: `lanes.toml` (`OVERVIEW.md`, "Ownership").
- **ADRs accepted**: ADR-0015 to -0017, amended for E08, E10, F4, F5 and E12's four increments, as built (T45). No draft open.
- **Design notes:** the code cites each as "increment N's design note §M"; E12's are in `E12-design.md`.
- **Ids:** questions `ADV-Q<n>` (next 82; 81 open, 77 unused), quirks `ADV-QUIRK-<n>` (next 94; the ledger `docs/rules/quirks-adventure.md` holds 1 to 33, 35 to 93; 14, 16, 64 withdrawn, 34 unused), stubs `ADV-STUB-<n>` (next 26; open: 8, E31's), rules `ADV-*` and `GAM-*` (new since E12's increment 3: `ADV-MOV-015`, `-016`, `GAM-HER-007`, `GAM-MAN-004`; `ADV-INF-009`, `-013` never used; the ai lane's `CPU-OBJ` next 017), disputes `D-<n>` (next 100; D-70 open, the town lane's), reading candidates `A-<n>` (next 88; 81 to 86 unused), batch MOB-1 next row 8, E12's decisions end at 94, its tasks at T47. Versions owned: game state hash, adventure state and ruleset-part hashes, map import, adventure replay format.
- **Working agreement:** a couple of tasks per checkpoint; the user confirms seams and ADRs; tokens first; fuzzing stable-only.

## Standing traps

Moved to `TRAPS.md`: forks without deep copies, RNG seeds server-only, template masks, staging the user's archives (`maps.tar`, `extracted.tar`), a shallow clone, extra target directories under `target/`, an experiment's map and template from one compile, shared changes and `cross-lane`.

## Recent sessions

### 2026-12-22 — E12's increment 4 built and E12 closed (T37 to T46)

On the user's instruction the tasks were built in parallel: a lead and one sub-agent a task, all on Opus 5.6, each in a worktree and on a branch of its own; T38 to T44 each reviewed by a fresh agent that only read (must-fixes in T39, twice, T41 and T44, fixed). The sandbox's two cores were the bottleneck, so the full verify was dispatched on GitHub for the pushed branches (`docs/08-work-process.md`, "Local loop and gates"). T45, the audit, found one stub without a task; the user's three answers (E12 decisions 91 to 93): `FlyTo` as built, T46 inside E12, one combined pull request. Slip at the start: `git status`/`git log` ran in the user's repo folder (no new lock). After it **T47** (`adventure/e12-t47`): the user's answer to ADV-Q80 (decision 94), as the original.

### 2026-12-21 (night, the second) — E12 T36b and two CI cases

Staged at the start and checked against the PC's sums: the four LODs, both executables, the DLLs, both `.snd`, the videos (`shell-videos.vid` too), `maps.tar`, `extracted.tar`, `maps-installs/`, `games/`, 40 MP3s, the three manuals. #1748 merged before the session. The CI case marked as a possible leak classified first with a second one (#1755: no leak, no engine bug), then T36b whole (the user's own, against the cut offered): the five rules left read again and measured, Part G closed, the drafts, ADV-Q76. Slip at the start: `git status`/`git log` ran in the user's repo folder (no new lock).

### 2026-12-21 (late evening) — E12 T36a, the computer's movement rules

Staged at the start: the four LODs, both executables, the DLLs, both `.snd`, the videos, `maps.tar`, `extracted.tar`, 40 MP3s, the three manuals (checked against the PC's sums). #1745 (T35) merged before the session (`master` a01932e). T36 cut in two by the user (decision 81); T36a docs only: five rules read again, measured over 160 games with a throwaway print in a worktree, Part G §54 to §60 written. Nothing decided: the four calls go to ADV-Q76 with T36b. Slip at the start: `git status`/`git log` ran in the user's repo folder (no new lock).
