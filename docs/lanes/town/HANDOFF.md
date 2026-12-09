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
  dig (decisions 307, 308): T82a, T82b done (#1563 merged). **T83** the Grail's building and the
  Grail (decisions 309 to 312): **T83a** (TWN-GRB-001, -003, the ban (`TWN-STUB-2` lifted), the
  capture's skip, `TWN-QUIRK-30`, `-36`) and **T83b** (TWN-GRB-002, the flag, `TWN-STUB-27`
  lifted, AI-STUB-17 narrowed) done 2026-12-09 on `town/e09-t83`; **next T84** (its queue entry)
  once both pull requests merge.
  **Increment 9** (decision 272): the inbox's other town rules, refined at T85; E09 closes with
  it. Waiting elsewhere: `TWN-STUB-8` (the battle lane's inbox), `-13`, `-16`, `-18`, `-23` (a
  pack's type-6 specialty), `-25` (the taverns' rumours).
- **Open pull requests:** #1574 `shared/e09-t83b` (the flag, `cross-lane`; CI green; merges
  first) and `town/e09-t83`'s (T83, `cross-lane`, stacked on it: after #1574's squash merge, merge
  `master` in; the flag's commits fall away). Protocol v131 there (`master` v130, E24 M8 T3e1):
  re-check at the merge. Watch both until they merge.
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions:** the lane's own: the town state hash (`TOWN_STATE_HASH_VERSION`, **v5**: T68b) and
  the town ruleset part (`TOWN_RULESET_HASH_VERSION`, **v12**: T77a; the goldens' town hash
  0xdef45c515bcabb29), both in `h3-towns`; the adventure lane's (game state hash **v48** since
  E24 M6 T3b3, map import **v37** and adventure part **v31** since E12 T9, adventure state hash
  **v33** since T80), the env's action encoding (**v30**, T82b), the protocol's (**v130** since
  E24 M8 T3e1; **v131** on `town/e09-t83`) and the replay format (**v39**, T82a) are bumped
  `cross-lane`. Shared: core ruleset hash **v55** (T76; base
  `faithful` 0x0fade538de3250ff since E12 T13b, **0xd73c5ec87b1153bf** with #1574), pack format
  **v55** (E12 T4c), the quirk registry's 86 positions (87 with #1574: `TWN-QUIRK-29`'s flag at
  83, `TWN-QUIRK-36`'s at 86).
- **Ids** (next): questions `TWN-Q51`; decisions 313; quirks: `-28` to `-33`, `-35`, `-36`
  entered, `-34` unused, next new `-37`; stubs
  `TWN-STUB-28`; experiment batch `TWN-9`; disputes `TD-49`; quirk candidates `T-42`.
  ADR-0028 is the lane's; no drafts open; every TWN-GLD rule `verified` but TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-12-09 — T83b: the Grail buildings' morale and luck; the flag; the pull requests

Baseline: the setup's `test` on `master` a80976a (CI green), stopped by a VM restart. 57 files
staged from the PC. A false start first: a second T83a from `master`'s HANDOFF, dropped unpushed
(the trap in `TRAPS.md`). The cut (decision 312, the user): T83b whole, sub-agents for the re-hash
and the re-recording. Built: #1574 (`QuirkFlag(86)`, `faithful` re-hashed, ADR-0013 14.6,
ADR-0028), merged into the branch and read (`TWN-STUB-27` lifted); TWN-GRB-002; `master` merged
(protocol v131); four `e09-towns-36` goldens re-recorded (`towns-s1702-d21`'s siege re-played,
seed 32). Bench green. Checks: the log's T83b entry.

### 2026-12-09 — T83a: the Grail's building, the ban, the Grail lost at a battle's end

Baseline: CI's green run on `master` fdfa628 (#1563 merged), the setup's light gates. 57 files
staged from the PC at the start. The cut (decision 309, the user): T83a now, T83b (the morale and
luck, the flag's `shared/` pull request, the bench, the one pull request) next; `cross-lane`
consented. Decisions 310 (the Grail lost by the side that did not win: `battle_end` 0x4774A9, the
wiki) and 311 (`TWN-QUIRK-36` fix-optional, its flag in T83b). Built: `town/grail.rs`, the build,
the ban, the loss, the skip, protocol v130; `master` 2c22653 merged (#1561 took v129). Checks: the
log's T83a entry (no golden or workload moved). Branch pushed, no pull request.

### 2026-12-09 — T82b: the dig's env entries; the Holes' grids; the pull requests

Baseline: the setup's `test` passed on T82a's head, stopped in coverage; a VM restart mid-bench
(files kept). 57 files staged from the PC at the start. The cut is decision 307's (T82b whole).
Built: `DIG_BASE` 217 + slot, encoding v30, the rollout draws the digs (seeds moved in `h3-sim`,
`h3-cli`, `h3-protocol`; `fork-rewards-36` seed 3); `master` 1995a52 merged (protocol v128); the
first bench found `added_live`'s walk on every Hole's tile (random play up to +57 %): the Holes in
`Added::holes`, the searches on `Added::covers`; the code alone at master's counts, 27 workloads
re-baselined for the changed games; the bot reports unchanged. Checks: the log's T82b entry.
