# Town lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`; for the adventure lane's crates, also the adventure lane's `TRAPS.md` (the group of the area you touch).

## Current state

- **E09** (towns): increments 1 to 7 closed (T10, T20, T30, T41, T51, T61, T72; `E09-archive.md`,
  design notes Parts A to I). **Increment 8** (travel and the Grail: Town Portal, the Castle Gate,
  the Obelisks with the puzzle map, the Grail's place, the dig, the Grail's building; `TWN-Q42`
  to `TWN-Q45`, decisions 270 to 291, design note Part J §141 to §160) in rounds, the map side
  `cross-lane` with the user's consent per task. T73 to T77b done (the survey, the design, batch
  TWN-8, `shared/`, the parts, the import; the epic's task list), **T78** Town Portal (#1499),
  **T79** the Castle Gate (#1514), **T80** the Obelisks and the Grail's place (#1524, merged).
  **T81** the puzzle (decisions 304 to 306): **T81a** the projection (TWN-PUZ-001 `verified`,
  -002, `TWN-QUIRK-28`), **T81b1** the count and the query (TWN-VEW-007;
  `GameObservation::obelisks`, `GameQuery::Puzzle`, `AdventureEnv::puzzle`) and **T81b2** the
  puzzle's pictures (decision 306: the original's decoration only; `h3_game::puzzle_origin`, the
  server's alone; `Puzzle::pictures`; `TWN-STUB-26`) done 2026-12-08, #1543 merged. **T82** the
  dig (decisions 307, 308): **T82a** the command done 2026-12-08 (TWN-DIG-001, `TWN-QUIRK-33`,
  `TWN-QUIRK-35`, `ADV-STUB-23` lifted) and **T82b** the env's entries done 2026-12-09
  (encoding v30, the dug Holes' grids, 27 workloads re-baselined); **next T83** (its queue entry)
  once T82's pull request merges. **Increment 9** (decision 272): the inbox's other town rules,
  refined at T85; E09 closes with it. Waiting elsewhere: `TWN-STUB-8` (the battle lane's inbox),
  `-13`, `-2`, `-16`, `-18`, `-23` (a pack's type-6 specialty), `-25` (the taverns' rumours).
- **Open pull requests:** `shared/e09-t82-security`'s (06-security.md's events lines,
  `TWN-QUIRK-35`; merges first) and `town/e09-t82`'s (T82, `cross-lane`): watch both until they
  merge. Protocol v128 (#1554 took v127), replay format v39 and the action encoding v30 there are
  the next at merge: re-check `master`'s before it merges.
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions:** the lane's own: the town state hash (`TOWN_STATE_HASH_VERSION`, **v5**: T68b) and
  the town ruleset part (`TOWN_RULESET_HASH_VERSION`, **v12**: T77a; the goldens' town hash
  0xdef45c515bcabb29), both in `h3-towns`; the adventure lane's (game state hash **v48** since
  E24 M6 T3b3, map import **v37** and adventure part **v31** since E12 T9, adventure state hash
  **v33** since T80), the env's action encoding (**v29**, T79b; **v30** on `town/e09-t82`), the
  protocol's (**v127** since E24 M8 T3c, #1554; **v128** on `town/e09-t82`) and the replay format
  (**v38**, E12 T9b; **v39** on `town/e09-t82`) are bumped `cross-lane`. Shared: core ruleset hash **v55** (T76; base
  `faithful` 0x6c66e4e8aa86d276 since E12 T4c), pack format **v55** (E12 T4c), the quirk
  registry's 85 positions (`TWN-QUIRK-29`'s flag at 83).
- **Ids** (next): questions `TWN-Q51`; decisions 309; quirks: `-28`, `-29`, `-31` to `-33` and `-35`
  entered, `-30` planned for T-36 (T83), `-34` unused, next new `-36`;
  stubs `TWN-STUB-27`; experiment batch `TWN-9`; disputes `TD-49`; quirk candidates `T-42`.
  ADR-0028 is the lane's; no drafts open; every TWN-GLD rule `verified` but TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-12-09 — T82b: the dig's env entries; the Holes' grids; the pull requests

Baseline: the setup's `test` passed on T82a's head, stopped in coverage; a VM restart mid-bench
(files kept). 57 files staged from the PC at the start. The cut is decision 307's (T82b whole).
Built: `DIG_BASE` 217 + slot, encoding v30, the rollout draws the digs (seeds moved in `h3-sim`,
`h3-cli`, `h3-protocol`; `fork-rewards-36` seed 3); `master` 1995a52 merged (protocol v128); the
first bench found `added_live`'s walk on every Hole's tile (random play up to +57 %): the Holes in
`Added::holes`, the searches on `Added::covers`; the code alone at master's counts, 27 workloads
re-baselined for the changed games; the bot reports unchanged. Checks: the log's T82b entry.

### 2026-12-08 — T82a: the dig's command, Hole and find

Baseline: CI's green run on `master` 62b9b32 (#1543 merged); the setup's baseline lost to a VM
restart. 57 files staged from the PC at the start. The cut (decision 307, the user): T82a now,
T82b (the env's entries, the pull request) next; `cross-lane` consented. Decision 308 (the user):
the dig on a hidden event's tile refused as the original's (`TWN-QUIRK-35`), found by the events'
property test. Built: `town/dig.rs` in both crates, the dug Hole an added object, `Dug`, the
finder, the listing, the plans' oracle, wire v127 (after `master` 8e3c73a merged in), word `dig` v39; the rollout leaves digs out of
its draw until T82b. Checks: the log's T82a entry.

### 2026-12-08 — T81b2: the puzzle's pictures; the branch's pull request

Baseline: `master` c01761b merged at the start (#1540 took v123: T81b1's at v124), pushed; the
setup's baseline passed `test` on the merge and was stopped in `coverage` (#1540's CI green).
57 files staged from the PC at the start. The cut (decision 306, the user): the original's
decoration only (the reading found the puzzle draws classes 114 to 161 but 124 and 139 to 146, not
flat), `Puzzle::pictures`, mask tiles and anchor for now (`TWN-STUB-26`: exact later, here and on
the regular map, the map-client lane's inbox), T81b2 whole. Built: `h3_game::puzzle_origin`,
`PuzzlePictures`, the session's `Painter::puzzle`. Checks: the log's T81b2 entry. #1543 opened
(CI green); then `master` d97af50 merged (#1542 took v124: the branch's protocol v125).
