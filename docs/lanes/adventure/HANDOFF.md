# Adventure lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **Every epic of the lane is done:** E08 (2026-11-27), E10 (2026-12-05), F1 to F5 (2026-12-06) and **E12** (closed 2026-12-22 by T45, the audit): `docs/epics/E12-map-objects.md`; its four increments' scopes, decisions 31 to 95 and tasks in `E12-archive.md`, the design notes `E12-design.md` (§1 to §72), each task's record and the audit's table in `E12-log.md`, the survey `docs/rules/surveys/E12-objects.md`.
- **Next: the user's to name.** Nothing queued; the inbox (`QUEUE.md`): the battle and town lanes' notes for review. Nothing waits for the user.
- **Open pull requests:** the inbox sweep's combined one, branch `adventure/inbox-sweep-2026-12-28` (`cross-lane`: adventure, battle, town and the original's battle obstacles). #1780 (T47) merged 2026-12-22.
- **Versions** (`docs/08-work-process.md`, "Versions"; read from the constants 2026-12-28): game state hash v51, adventure state hash **v37** (the town lane's, TWN-LST-001), adventure ruleset part v38 (E31 T7d4; its content hash `0x34d5601679d5445b`), **map import v44** (the inbox sweep), adventure replay format v46 (E24 M6 T9), the env's action encoding v31, protocol v169, the ai lane's `POLICY_VERSION` **44** (the sweep) and memory encoding v25; shared: core ruleset hash v56, the quirk registry's 97 positions, `faithful`'s core hash `0x65618d9da75fd099`; battle state hash v57. No flat observation encoding for the adventure (E08 decision 187). Ownership: `lanes.toml` (`OVERVIEW.md`, "Ownership").
- **ADRs accepted**: ADR-0015 to -0017, amended for E08, E10, F4, F5 and E12's four increments, as built (T45). No draft open.
- **Design notes:** the code cites each as "increment N's design note §M"; E12's are in `E12-design.md`.
- **Ids:** questions `ADV-Q<n>` (next 82; none open, 77 unused), quirks `ADV-QUIRK-<n>` (next 96; the ledger `docs/rules/quirks-adventure.md` holds 1 to 33, 35 to 95; 14, 16, 64 withdrawn, 34 unused), stubs `ADV-STUB-<n>` (next 26; none open), rules `ADV-*` and `GAM-*` (new since E12's increment 3: `ADV-MOV-015` to `-018`, `GAM-HER-007`, `GAM-MAN-004`; `ADV-INF-009`, `-013` never used; the ai lane's `CPU-OBJ` next 017), disputes `D-<n>` (next 100; D-70 open, the town lane's), reading candidates `A-<n>` (next 88; 81 to 86 unused), batch MOB-1 next row 8, E12's decisions end at 95, its tasks at T47. Versions owned: game state hash, adventure state and ruleset-part hashes, map import, adventure replay format.
- **Working agreement:** a couple of tasks per checkpoint; the user confirms seams and ADRs; tokens first; fuzzing stable-only.

## Standing traps

Moved to `TRAPS.md`: forks without deep copies, RNG seeds server-only, template masks, staging the user's archives (`maps.tar`, `extracted.tar`), a shallow clone, extra target directories under `target/`, an experiment's map and template from one compile, shared changes and `cross-lane`.

## Recent sessions

### 2026-12-28 — the inbox sweep (`adventure/inbox-2026-12-28`, one of six parallel sessions)

The inbox worked off: `h3-map`'s hire oracle and a hired Visions creature; a computer's reward joined stack by stack (AI-STUB-30); each object's original class in the static map for the Grail target (AI-STUB-41); the fork workloads re-baselined; the review entries read and archived. What became of each entry: `QUEUE-ARCHIVE.md`, "Inbox entries worked off". On the combined branch, with the user's maps staged: the battle picture counts the expansions' decorations (GAM-BAT-011), and all 189 golden games recorded once for the three lanes' changes and the battle's obstacles, the three of `original/` with them.

### 2026-12-28 — `h3-map`'s play property after a Rogue's purchase (`adventure/visions-purchase-oracle`)

The inbox's gap of 2026-12-22, met again by #1833's CI: a hero's first Rogues, bought at a dwelling, show the buyer the towns and map garrisons in his Visions' reach after the dialog's close (E12 T30), which `check_hire` forbade. The model's gap, no engine change: no hash, replay or version moved. `tests/play/visions.rs` (the model, the case as a fixed test), both seeds, a line in `TRAPS.md`. The scoped coverage gate failed on `master` too (eight violations, four lines the network trades and the world view's marks brought on 2026-12-22 and -23, run by other crates' tests alone): the lane's own tests run each now. Then (`adventure/nomads-purchase-oracle`, the user) the same model's other gap, found by reading and built as a fixed map: a hero who lost his Nomads on Cursed Ground's sand and buys new ones can move again (ADV-MOV-018), told after the close; `tests/play/walkers.rs`. Without the original data.

### 2026-12-22 — E12's increment 4 built and E12 closed (T37 to T46)

On the user's instruction the tasks were built in parallel: a lead and one sub-agent a task, all on Opus 5.6, each in a worktree and on a branch of its own; T38 to T44 each reviewed by a fresh agent that only read (must-fixes in T39, twice, T41 and T44, fixed). The sandbox's two cores were the bottleneck, so the full verify was dispatched on GitHub for the pushed branches (`docs/08-work-process.md`, "Local loop and gates"). T45, the audit, found one stub without a task; the user's three answers (E12 decisions 91 to 93): `FlyTo` as built, T46 inside E12, one combined pull request. Slip at the start: `git status`/`git log` ran in the user's repo folder (no new lock). After it **T47** (`adventure/e12-t47`): the user's answers to ADV-Q80 and ADV-Q81 (decisions 94, 95), as the original.
