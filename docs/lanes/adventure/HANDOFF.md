# Adventure lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **Every epic of the lane before E33 is done:** E08 (2026-11-27), E10 (2026-12-05), F1 to F5 (2026-12-06) and **E12** (closed 2026-12-22 by T45, the audit): `docs/epics/E12-map-objects.md`; its four increments' scopes, decisions 31 to 95 and tasks in `E12-archive.md`, the design notes `E12-design.md` (§1 to §72), each task's record and the audit's table in `E12-log.md`, the survey `docs/rules/surveys/E12-objects.md`.
- **Next: E33 M1 T4** (what two players can both write; the code alone, no original file), then T5 (the waiting, measured) and the checkpoint T6 (`docs/epics/E33-simultaneous-turns.md`, `QUEUE.md`). T1 to T3 are done: HD's simultaneous turns, timers and tournament rules read (`docs/rules/surveys/E33-hd-multiplayer.md`, `E33-log.md`). The inbox: first the seed of 2026-12-29 that fails `h3-map`'s play property on `master`, not looked into; else notes for review.
- **Two sub-lanes** beside E33 (E34 decision 13, the user, 2026-12-29; `docs/08-work-process.md`, "Sub-lanes"): **`adventure-sub1`**, HotA's maps (batch A1, `sub1/`), and **`adventure-sub2`**, HotA's rules on the map (batch A2, `sub2/`). Ids by range: this lane ADV-Q84 to Q199, ADV-QUIRK-96 to -199, ADV-STUB-26 to -99; sub1 ADV-Q200 to Q299, ADV-QUIRK-200 to -299, ADV-STUB-100 to -199; sub2 ADV-Q300 to Q399, ADV-QUIRK-300 to -399, ADV-STUB-200 to -299. This queue's inbox stays the one inbox.
- **Waits for the user: ADV-Q83**, the day's turn order (the original's: all humans, then all computers; the engine's: one colour order). T4 does not need it, T5 measures both, T6 does.
- **Open pull requests:** E33 M1 T1 to T3, #1863 (`adventure/e33-m1-t1`, docs only), and its shared half #1862 (`shared/e33-start`). Merged 2026-12-29: E33's refinement (#1842, #1853) and the inbox sweep (#1846).
- **Versions** (`docs/08-work-process.md`, "Versions"; read from the constants 2026-12-28): game state hash v51, adventure state hash **v37** (the town lane's, TWN-LST-001), adventure ruleset part v38 (E31 T7d4; its content hash `0x34d5601679d5445b`), **map import v44** (the inbox sweep), adventure replay format v46 (E24 M6 T9), the env's action encoding v31, protocol v169, the ai lane's `POLICY_VERSION` **44** (the sweep) and memory encoding v25; shared: core ruleset hash v56, the quirk registry's 97 positions, `faithful`'s core hash `0x65618d9da75fd099`; battle state hash v57. No flat observation encoding for the adventure (E08 decision 187). Ownership: `lanes.toml` (`OVERVIEW.md`, "Ownership").
- **ADRs accepted**: ADR-0015 to -0017, amended for E08, E10, F4, F5 and E12's four increments, as built (T45). No draft open.
- **Design notes:** the code cites each as "increment N's design note §M"; E12's are in `E12-design.md`.
- **Ids:** questions `ADV-Q<n>` (next 84; 83 open, 77 unused), quirks `ADV-QUIRK-<n>` (next 96; the ledger `docs/rules/quirks-adventure.md` holds 1 to 33, 35 to 95; 14, 16, 64 withdrawn, 34 unused), stubs `ADV-STUB-<n>` (next 26; none open), rules `ADV-*` and `GAM-*` (new since E12's increment 3: `ADV-MOV-015` to `-018`, `GAM-HER-007`, `GAM-MAN-004`; `ADV-INF-009`, `-013` never used; the ai lane's `CPU-OBJ` next 017), disputes `D-<n>` (next 100; D-70 open, the town lane's), reading candidates `A-<n>` (next 88; 81 to 86 unused), batch MOB-1 next row 8, E12's decisions end at 95, its tasks at T47; E33's decisions at 17. Versions owned: game state hash, adventure state and ruleset-part hashes, map import, adventure replay format.
- **Working agreement:** a couple of tasks per checkpoint; the user confirms seams and ADRs; tokens first; fuzzing stable-only.

## Standing traps

Moved to `TRAPS.md`: forks without deep copies, RNG seeds server-only, template masks, staging the user's archives (`maps.tar`, `extracted.tar`), a shallow clone, extra target directories under `target/`, an experiment's map and template from one compile, shared changes and `cross-lane`.

## Recent sessions

### 2026-12-29 — E33 M1 T1 to T3: HD 5.8 read (`adventure/e33-m1-t1`, docs only)

HD's DLLs from the user's HotA installation, read with `docs/lanes/adventure/tools/hd/`. Contact is tested in ten places by one function, by owner alone; the rest is found by a merge of the day's saves, which costs the later colours their day. Three cases E33 had not named go into T4 and T5. The timers and the thirteen tournament rules have a table each, with owner and form. Found with it: the original's day is humans first, then computers, a difference GAM-TRN-001 had noted without a stub: ADV-Q83. Slip at the start: `git status`/`git log` and a recursive `grep` ran in the user's repo folder again (no lock left).

### 2026-12-29 — E33 refined with the user (docs only; `shared/e33-refinement`, `adventure/e33-refinement`)

Two rounds of questions (ADV-Q82). Found on the way: HD's code for simultaneous turns and the competitive timer sits in its HotA adapter, most tournament options in the SoD one, so E29's survey of plain HD would have missed the first; E33 surveys them itself (the client lane's inbox told; the server lane's for M3). No original file was staged; the names were read on the PC. Slip at the start: `git status`/`git log` and a recursive `grep` ran in the user's repo folder (no lock left).

### 2026-12-28 — the inbox sweep (`adventure/inbox-2026-12-28`, one of six parallel sessions)

The inbox worked off: `h3-map`'s hire oracle and a hired Visions creature; a computer's reward joined stack by stack (AI-STUB-30); each object's original class in the static map for the Grail target (AI-STUB-41); the fork workloads re-baselined; the review entries read and archived. What became of each entry: `QUEUE-ARCHIVE.md`, "Inbox entries worked off". On the combined branch, with the user's maps staged: the battle picture counts the expansions' decorations (GAM-BAT-011), and all 189 golden games recorded once for the three lanes' changes and the battle's obstacles, the three of `original/` with them.
