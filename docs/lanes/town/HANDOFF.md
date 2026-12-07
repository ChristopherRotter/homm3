# Town lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`; for the adventure lane's crates, also the adventure lane's `TRAPS.md` (the group of the area you touch).

## Current state

- **E09** (towns): increments 1 to 7 closed (T10, T20, T30, T41, T51, T61, T72; `E09-archive.md`,
  design notes Parts A to I). **Increment 8** (travel and the Grail: Town Portal, the Castle Gate,
  the Obelisks with the puzzle map, the Grail's place, the dig, the Grail's building; `TWN-Q42`
  to `TWN-Q45`, decisions 270 to 291, design note Part J §141 to §160) in rounds, the map side
  `cross-lane` with the user's consent per task. T73 to T77b done (the survey, the design, batch TWN-8,
  `shared/`, the town part v12, the adventure part v29 and the map import v34; the epic's task
  list), **T78** Town Portal (decision 300: T78a its cast, T78b the env's sixth code; #1499 merged
  2026-12-07). **T79** the Castle Gate in two sessions (decision 301): **T79a done** (the command,
  TWN-CGT-001, `TWN-QUIRK-29`'s entry, protocol v117, replay format v37; `town/e09-t79` pushed,
  **no pull request**); **next T79b** (the env's eight entries, encoding v29; its queue entry),
  continuing that branch and opening its one `cross-lane` pull request. T81 has T77a's point on the
  half-shown column. **Increment 9** (decision 272): the
  inbox's other town rules, refined at T85; E09 closes with it. Waiting elsewhere: `TWN-STUB-8`
  (the battle lane's inbox), `-13`, `-2`, `-16`, `-17`, `-18`, `-23` (a pack's type-6 specialty).
- **Open pull requests:** none. `town/e09-t79` (T79a) has none yet: T79b opens it, merging
  `master` into it first. #1505 (the E12 T2 note's two coverage tests) merged 2026-12-07.
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions:** the lane's own: the town state hash (`TOWN_STATE_HASH_VERSION`, **v5**: T68b) and
  the town ruleset part (`TOWN_RULESET_HASH_VERSION`, **v12**: T77a; the goldens' town hash
  0xdef45c515bcabb29), both in `h3-towns`; the adventure lane's (game state hash **v47** since
  E24 M6 T3a, replay format **v36** since F5, map import **v34** and adventure part **v29** since
  T77b, adventure state hash **v32** since T68c), the env's action encoding (**v28**, T78b), the
  protocol's (**v116**, T78a; **v117** on `town/e09-t79`) and the replay format (v36; **v37** on
  `town/e09-t79`) are bumped
  `cross-lane`. Shared: core ruleset hash **v55** (T76; base `faithful`
  0xd9bdf146153776a6), pack format **v54** (T76), the quirk registry's 84 positions
  (`TWN-QUIRK-29`'s flag at 83).
- **Ids** (next): questions `TWN-Q51`; decisions 303; quirks `TWN-QUIRK-28` (`-28` to `-33`
  planned for T-34 to T-39, entered by their build tasks; `-34` unused); stubs `TWN-STUB-25`
  (planned, registered by T80); experiment batch `TWN-9`; disputes `TD-49`; quirk candidates
  `T-42`. ADR-0028 is the lane's; no drafts open; every TWN-GLD rule `verified` but TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-12-07 — T79a: the Castle Gate's command; the coverage fix

Baseline: CI's green run on `master`'s engine code (the setup's lost to VM restarts, three this
session). 57 files staged from the PC at the start. `TWN-Q50`: T79 split (301), the coverage fix
apart (302, #1505). Built: `TownCommand::CastleGate` with its refusals, the arrival
(`AdventureState::castle_gate`), the learning and the visitor's visit, the listing (`gate::Gates`),
the plans' oracle, protocol v117, the word `town gate` (format v37). Bench and checks: the log's
T79a entry (`legal-towns-36` re-baselined, +0.68 % on `master`'s count).

### 2026-12-07 — T78b: Town Portal the env's sixth cast code

Baseline b30bd42 (T78a's branch); the setup's full baseline green through `test`, stopped in
coverage to free the CPUs. 56 files staged from the PC at the start. The cut: T78b whole (the
user). Built: `AdventureSpell::ALL` six, `CAST_SPELLS` 6 (every entry from `TOWN_MARKET` +8),
encoding v28, Town Portal's tiled entry (tile 0 below Advanced), the stub lifted; `master`
(#1494, #1496, #1497) merged. Bench, bots' reports and the scoped verify: the log's T78b entry.
Opened the one pull request of `town/e09-t78`, `cross-lane`.

### 2026-12-06 — T78a: Town Portal's cast

Baseline 9890e4c (#1490 merged before the start; the setup's light gates green). 57 files staged
from the PC at the start. `TWN-Q49`: T78 split, one branch and one pull request at T78b's end
(decision 300); `cross-lane` consented. Built: `state/portal.rs` (the refusals, the destination by
mastery, the arrival), `targets_at`, the game's target test, listing and `town::travel` (the
learning, goal 10), protocol v116, the env's guard, the plans' oracles; TWN-TPT-001 to -003.
Bench and scoped verify: the log's T78a entry. Pushed `town/e09-t78`, no pull request.
