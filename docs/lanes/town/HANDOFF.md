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
  **T81** the puzzle (decision 304): **T81a** the projection (TWN-PUZ-001 `verified`, -002,
  `TWN-QUIRK-28`; `h3_towns`' puzzle arithmetic, `h3_game::puzzle`) done 2026-12-08, pushed to
  `town/e09-t81` without a pull request; **next T81b** the wire, the server's pictures and the
  env's observation (its queue entry, the log's "For T81b"), then the branch's one `cross-lane`
  pull request; then T82 the dig. **Increment 9** (decision 272): the inbox's other town rules,
  refined at T85; E09 closes with it. Waiting elsewhere: `TWN-STUB-8` (the battle lane's inbox),
  `-13`, `-2`, `-16`, `-18`, `-23` (a pack's type-6 specialty), `-25` (the taverns' rumours).
- **Open pull requests:** none of the lane's. `master`'s bench is red since #1523 (the map-client
  sub-lane 2's `h3-towns` fix, merged red); #1527 re-baselines it: merge `master` into
  `town/e09-t81` once it lands, before T81b's pull request.
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions:** the lane's own: the town state hash (`TOWN_STATE_HASH_VERSION`, **v5**: T68b) and
  the town ruleset part (`TOWN_RULESET_HASH_VERSION`, **v12**: T77a; the goldens' town hash
  0xdef45c515bcabb29), both in `h3-towns`; the adventure lane's (game state hash **v48** since
  E24 M6 T3b3, map import **v35** since E12 T7, adventure part **v30** since E12 T8a, adventure
  state hash **v33** since T80), the env's action encoding (**v29**, T79b), the protocol's
  (**v120**, T80a) and the replay format (**v37**, T79a) are bumped `cross-lane`; T81a moved none. Shared: core ruleset hash **v55** (T76; base
  `faithful` 0x6c66e4e8aa86d276 since E12 T4c), pack format **v55** (E12 T4c), the quirk
  registry's 85 positions (`TWN-QUIRK-29`'s flag at 83).
- **Ids** (next): questions `TWN-Q51`; decisions 305; quirks: `-28`, `-29`, `-31` and `-32` entered,
  `-30`, `-33` planned for T-36, T-39, entered by their build tasks (`-34` unused);
  stubs `TWN-STUB-26`; experiment batch `TWN-9`; disputes `TD-49`; quirk candidates `T-42`.
  ADR-0028 is the lane's; no drafts open; every TWN-GLD rule `verified` but TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-12-08 — T81a: the puzzle map's projection

Baseline: CI's run on `master` bedc71e (green but the bench, #1523's; #1527 fixes it); the
setup's run killed in `test` (the first files were written into the main clone under it; the work
moved to the worktree `../wt-t81`). 57 files staged from the PC at the start. The cut (decision
304, the user): T81a now, T81b next, one branch; the half-shown column at 584. Built:
`h3-towns`' `puzzle.rs` (the count in `X87`, the walk, the origin, the mask; a span search per
piece), `h3_game::puzzle`; tests against TWN-8-1/-2 and the original packs; ~24 400 Ir a
projection. Reviewed #1523's `h3-towns` fix (archived). Pushed `town/e09-t81`, no pull request.

### 2026-12-08 — T80b: the Grail's place

Baseline: CI's green run on `master` b04ad34 (the setup's full run stopped in `test` to build
the branch). 57 files staged from the PC at the start (gone mid-session, as the user warned).
The cut: T80b whole (decision 303's). `master` merged three times (5c41003, 3996992, 946db05: protocol
v118 and v119 taken, so T80a's event v120; the goldens master's, then re-recorded). Built:
`town/grail.rs` (`place_grail`, the candidates, `diggable`), `StaticMap::grail`, the presence in
the town block, both hashed last under v33; the 169 replays (hash lines only). Checks, the
codegen units and the bench: the log's T80b entry. Pull request #1524.

### 2026-12-08 — T80a: the Obelisks numbered and marked, the guild's row 5

Baseline: CI's green run on `master` 80a3d09 (T79's merge; the setup's lost to a VM restart).
57 files staged from the PC at the start. The cut (decision 303, the user): T80a now, T80b next,
one branch; the marks in the flags block. Built on `master` c35daee (#1516 merged at the start):
the numbering, the marks and the visit (`state/obelisks.rs`), `ObeliskVisited`, state v33, protocol
v118, row 5; the 169 replays re-recorded (hash lines only). A `BTreeSet` in the numbering moved
the reach's codegen unit (+7 %); a selection fixed it (the trap). Checks: the log's T80a entry.
