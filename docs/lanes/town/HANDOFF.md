# Town lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`; for the adventure lane's crates, also the adventure lane's `TRAPS.md` (the group of the area you touch).

## Current state

- **E09** (towns): increments 1 to 8 closed (T10, T20, T30, T41, T51, T61, T72, T85;
  `E09-archive.md`, design notes Parts A to J). **Increment 9**, E09's last (`TWN-Q51`, decisions
  314 to 319), refined at T85: everything town-side in the inbox (decision 315: the original
  computer's town rules, AI-Q47's lot, the second-day build, AI-Q50's exchange, the Castle Gate
  jump and the Merchants' price, E31 T4b's trades; the client's town facts MCL-Q300, -Q303, -Q304
  and AI-STUB-40's read; the town's name, MCL-Q67; E14 T7e's start, GAM-1-4 on TWN-VEW-004), E18's
  town tree last (decision 316: CT-66 to CT-85, CT-1 in a `shared/` pull request first). **Next
  T86** (its queue entry): the survey and the design in one task with one checkpoint (decision
  317); the builds `cross-lane` with the user's consent per task. Waiting elsewhere:
  `TWN-STUB-8` (the battle lane's inbox), `-13`, `-18`, `-23` (a pack's type-6 specialty), `-25`
  (the taverns' rumours), `-26` (the puzzle's pictures).
- **Open pull requests:** `town/e09-t85`'s (#1599, T85, `cross-lane`: one test in `h3-adventure`'s
  `state/tests/altar.rs`, decision 318; docs; `master` merged in for the adventure inbox's
  conflict); watch it until it merges. `shared/e09-t85`'s (#1597, the README's row 8/9) merged.
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions:** the lane's own: the town state hash (`TOWN_STATE_HASH_VERSION`, **v5**: T68b) and
  the town ruleset part (`TOWN_RULESET_HASH_VERSION`, **v12**: T77a; the goldens' town hash
  0xdef45c515bcabb29), both in `h3-towns`; the adventure lane's (game state hash **v48**, map
  import **v37**, adventure part **v32**, adventure state hash **v34**), the env's action encoding
  (**v30**, T82b), the protocol's (**v134**) and the replay format (**v39**, T82a) are bumped
  `cross-lane`. Shared: core ruleset hash **v55** (T76), pack format **v55** (E12 T4c), the quirk
  registry's 87 positions (`TWN-QUIRK-29`'s flag at 83, `TWN-QUIRK-36`'s at 86).
- **Ids** (next): questions `TWN-Q52`; decisions 320; quirks: next new `-37` (`-34` unused);
  stubs `TWN-STUB-28`; experiment batch `TWN-9`; disputes `TD-49`; quirk candidates `T-42`.
  ADR-0028 is the lane's; no drafts open; every TWN-GLD rule `verified` but TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-12-10 — T85: the audit, increment 8 closed, increment 9 refined

Baseline: CI's green run on `master` e0c2b49 (the setup's full verify cut short by a VM restart).
63 files staged from the PC. The user: T85 whole (decision 314), then `TWN-Q51` (decisions 315 to
318, all as recommended). The twelve criteria hold; criterion 9's gap (the Grail at the Altar)
closed by a test `cross-lane`; TWN-DIG-001, TWN-GRB-002, -003 `verified` (rows TWN-8-5, -8, -6).
The inbox triaged by the session (15 notes archived, 13 kept for increment 9). Checks: the log's
T85 entry.

### 2026-12-09 — T84: the census, the plans, the travel map and its replays (by sub-agents)

Baseline: the setup's `test` on `master` 9571f49 (stopped after it; CI's green run stands in). 57
files staged from the PC. The cut (decision 313, the user): T84 whole, one sub-agent per part in
turn (A the census, B the plans, C the map, replays, goldens, workload); the runner merged
`master` (#1575's adventure state v34: the five `travel-*` replays re-recorded, only hash lines
moved), wrote the docs, ran the verify and opened the pull request. The worker process restarted
once mid-part B; it resumed from its transcript, nothing lost. Checks: the log's T84 entry.

### 2026-12-09 — T83b: the Grail buildings' morale and luck; the flag; the pull requests

Baseline: the setup's `test` on `master` a80976a (CI green), stopped by a VM restart. 57 files
staged from the PC. A false start first: a second T83a from `master`'s HANDOFF, dropped unpushed
(the trap in `TRAPS.md`). The cut (decision 312, the user): T83b whole, sub-agents for the re-hash
and the re-recording. Built: #1574 (`QuirkFlag(86)`, `faithful` re-hashed, ADR-0013 14.6,
ADR-0028), merged into the branch and read (`TWN-STUB-27` lifted); TWN-GRB-002; `master` merged
(protocol v131); four `e09-towns-36` goldens re-recorded (`towns-s1702-d21`'s siege re-played,
seed 32). Bench green. Checks: the log's T83b entry.
