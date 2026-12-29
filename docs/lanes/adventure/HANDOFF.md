# Adventure lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **Every epic of the lane before E33 is done:** E08 (2026-11-27), E10 (2026-12-05), F1 to F5 (2026-12-06) and **E12** (closed 2026-12-22 by T45, the audit): `docs/epics/E12-map-objects.md`; its four increments' scopes, decisions 31 to 95 and tasks in `E12-archive.md`, the design notes `E12-design.md` (§1 to §72), each task's record and the audit's table in `E12-log.md`, the survey `docs/rules/surveys/E12-objects.md`.
- **Next: E33 M1** (`docs/epics/E33-simultaneous-turns.md`, refined 2026-12-29, ADV-Q82): HD's simultaneous turns, timers and tournament features surveyed, what two players can both write, the waiting measured; T1 to T4 are ready in any order (`QUEUE.md`; the inbox there too). Nothing waits for the user.
- **Open pull requests:** E33's refinement, #1853 (`adventure/e33-refinement`, docs only; its shared half, #1842, merged 2026-12-29); the inbox sweep's #1846 (another session's) changes this file and the server lane's inbox too: the second to merge keeps both. Merged 2026-12-22: #1763 (T37), #1766 (T38), #1768 (T41), #1767 (T43), #1776 (the rest of E12's increment 4: T39, T40, T44, T42, T46, T45; decision 93), #1780 (T47: a computer's flight over the water an object is entered from or, off the shore, a monster's; ADV-Q80, ADV-Q81, decisions 94, 95).
- **Versions** (`docs/08-work-process.md`, "Versions"; read from the constants at T45): game state hash v51 (E24 M6 T6c1a), adventure state hash v36 (E12 T28b), adventure ruleset part v37 (E24 M6 T6c1a; its content hash `0x37cafd4eb7bf5ecf`, the goldens' and the bots' `engine.adventure`), **map import v43** (E31 T7f6), **adventure replay format v44 (E12 T46)**, the env's action encoding v31 (E12 T28a), **protocol v156 (E12 T46)**, the ai lane's `POLICY_VERSION` **38** (E12 T47) and memory encoding **v22** (E12 T44); shared: core ruleset hash v56 and pack format v56 (E09 T92d), the quirk registry's **96 positions** (E12 T37), `faithful`'s core hash **`0xcc8b571ff7f40c08`** (the goldens' `ruleset_hash`, the bots' `engine.core`); battle state hash v57. No flat observation encoding for the adventure (E08 decision 187). Ownership: `lanes.toml` (`OVERVIEW.md`, "Ownership").
- **ADRs accepted**: ADR-0015 to -0017, amended for E08, E10, F4, F5 and E12's four increments, as built (T45). No draft open.
- **Design notes:** the code cites each as "increment N's design note §M"; E12's are in `E12-design.md`.
- **Ids:** questions `ADV-Q<n>` (next 83; none open, 77 unused), quirks `ADV-QUIRK-<n>` (next 96; the ledger `docs/rules/quirks-adventure.md` holds 1 to 33, 35 to 95; 14, 16, 64 withdrawn, 34 unused), stubs `ADV-STUB-<n>` (next 26; open: 8, E31's), rules `ADV-*` and `GAM-*` (new since E12's increment 3: `ADV-MOV-015`, `-016`, `GAM-HER-007`, `GAM-MAN-004`; `ADV-INF-009`, `-013` never used; the ai lane's `CPU-OBJ` next 017), disputes `D-<n>` (next 100; D-70 open, the town lane's), reading candidates `A-<n>` (next 88; 81 to 86 unused), batch MOB-1 next row 8, E12's decisions end at 95, its tasks at T47; E33's decisions at 17. Versions owned: game state hash, adventure state and ruleset-part hashes, map import, adventure replay format.
- **Working agreement:** a couple of tasks per checkpoint; the user confirms seams and ADRs; tokens first; fuzzing stable-only.

## Standing traps

Moved to `TRAPS.md`: forks without deep copies, RNG seeds server-only, template masks, staging the user's archives (`maps.tar`, `extracted.tar`), a shallow clone, extra target directories under `target/`, an experiment's map and template from one compile, shared changes and `cross-lane`.

## Recent sessions

### 2026-12-29 — E33 refined with the user (docs only; `shared/e33-refinement`, `adventure/e33-refinement`)

Two rounds of questions (ADV-Q82). Found on the way: HD's code for simultaneous turns and the competitive timer sits in its HotA adapter, most tournament options in the SoD one, so E29's survey of plain HD would have missed the first; E33 surveys them itself (the client lane's inbox told; the server lane's for M3). No original file was staged; the names were read on the PC. Slip at the start: `git status`/`git log` and a recursive `grep` ran in the user's repo folder (no lock left).

### 2026-12-28 — `h3-map`'s play property after a Rogue's purchase (`adventure/visions-purchase-oracle`)

The inbox's gap of 2026-12-22, met again by #1833's CI: a hero's first Rogues, bought at a dwelling, show the buyer the towns and map garrisons in his Visions' reach after the dialog's close (E12 T30), which `check_hire` forbade. The model's gap, no engine change: no hash, replay or version moved. `tests/play/visions.rs` (the model, the case as a fixed test), both seeds, a line in `TRAPS.md`. The scoped coverage gate failed on `master` too (eight violations, four lines the network trades and the world view's marks brought on 2026-12-22 and -23, run by other crates' tests alone): the lane's own tests run each now. Then (`adventure/nomads-purchase-oracle`, the user) the same model's other gap, found by reading and built as a fixed map: a hero who lost his Nomads on Cursed Ground's sand and buys new ones can move again (ADV-MOV-018), told after the close; `tests/play/walkers.rs`. Without the original data.

### 2026-12-22 — E12's increment 4 built and E12 closed (T37 to T46)

On the user's instruction the tasks were built in parallel: a lead and one sub-agent a task, all on Opus 5.6, each in a worktree and on a branch of its own; T38 to T44 each reviewed by a fresh agent that only read (must-fixes in T39, twice, T41 and T44, fixed). The sandbox's two cores were the bottleneck, so the full verify was dispatched on GitHub for the pushed branches (`docs/08-work-process.md`, "Local loop and gates"). T45, the audit, found one stub without a task; the user's three answers (E12 decisions 91 to 93): `FlyTo` as built, T46 inside E12, one combined pull request. Slip at the start: `git status`/`git log` ran in the user's repo folder (no new lock). After it **T47** (`adventure/e12-t47`): the user's answers to ADV-Q80 and ADV-Q81 (decisions 94, 95), as the original.
