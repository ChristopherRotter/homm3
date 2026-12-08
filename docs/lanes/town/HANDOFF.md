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
  2026-12-07). **T79** the Castle Gate (decision 301): T79a the command (TWN-CGT-001,
  `TWN-QUIRK-29`'s entry, protocol v117, replay format v37), T79b the env's eight entries
  (encoding v29); #1514 merged 2026-12-07. **T80** the Obelisks and the Grail's place
  (decision 303): **T80a** the Obelisks done 2026-12-08 on `town/e09-t80` (pushed, no pull
  request: TWN-OBL-001, `TWN-QUIRK-32`, row 5, adventure state v33, protocol v118). **Next T80b**
  (the Grail's place; its queue entry), which continues the branch and opens its one `cross-lane`
  pull request. T81 has T77a's point on the half-shown column and the views' obelisk count.
  **Increment 9** (decision 272): the inbox's other town rules, refined at T85; E09 closes with
  it. Waiting elsewhere: `TWN-STUB-8` (the battle lane's inbox), `-13`, `-2`, `-16`, `-18`,
  `-23` (a pack's type-6 specialty).
- **Open pull requests:** none. `town/e09-t80` holds T80a (based on `master` c35daee, E12 T8a
  #1516): merge `master` in at T80b's start; any other lane's golden replay merged meanwhile is
  re-recorded at T80b (the state hash v33).
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions:** the lane's own: the town state hash (`TOWN_STATE_HASH_VERSION`, **v5**: T68b) and
  the town ruleset part (`TOWN_RULESET_HASH_VERSION`, **v12**: T77a; the goldens' town hash
  0xdef45c515bcabb29), both in `h3-towns`; the adventure lane's (game state hash **v47** since
  E24 M6 T3a, map import **v35** since E12 T7, adventure part **v30** since E12 T8a, adventure
  state hash v32 since T68c, **v33** on `town/e09-t80`), the env's action encoding (**v29**,
  T79b), the protocol's (**v117**, T79a; **v118** on `town/e09-t80`) and the replay format
  (**v37**, T79a) are bumped `cross-lane`. Shared: core ruleset hash **v55** (T76; base
  `faithful` 0x6c66e4e8aa86d276 since E12 T4c), pack format **v55** (E12 T4c), the quirk
  registry's 85 positions (`TWN-QUIRK-29`'s flag at 83).
- **Ids** (next): questions `TWN-Q51`; decisions 304; quirks: `-29` and `-32` entered, `-28`,
  `-30`, `-31`, `-33` planned for T-34, T-36, T-37, T-39, entered by their build tasks (`-34`
  unused); stubs `TWN-STUB-25` (planned, registered by T80b); experiment batch `TWN-9`; disputes
  `TD-49`; quirk candidates
  `T-42`. ADR-0028 is the lane's; no drafts open; every TWN-GLD rule `verified` but TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-12-08 — T80a: the Obelisks numbered and marked, the guild's row 5

Baseline: CI's green run on `master` 80a3d09 (T79's merge; the setup's lost to a VM restart).
57 files staged from the PC at the start. The cut (decision 303, the user): T80a now, T80b next,
one branch; the marks in the flags block. Built on `master` c35daee (#1516 merged at the start):
the numbering, the marks and the visit (`state/obelisks.rs`), `ObeliskVisited`, state v33, protocol
v118, row 5; the 169 replays re-recorded (hash lines only). A `BTreeSet` in the numbering moved
the reach's codegen unit (+7 %); a selection fixed it (the trap). Checks: the log's T80a entry.

### 2026-12-07 — T79b: the Castle Gate's eight env entries

Baseline ca63c37 (T79a's head); the setup's full baseline green through `test`, stopped in
coverage. 57 files staged from the PC at the start. The cut: T79b whole (told the user). Built:
`CASTLE_GATE_BASE` 209 + the slot (`ENTRY_COUNT` 217), encoding v29, `gate_entry` and
`visited_town` (an ally's visitor has no entry), `gates.rs`' test and `check_gate`; `master`
c8e790b merged. Bench and the scoped verify: the log's T79b entry. Opened its pull request, `cross-lane`.

### 2026-12-07 — T79a: the Castle Gate's command; the coverage fix

Baseline: CI's green run on `master`'s engine code (the setup's lost to VM restarts, three this
session). 57 files staged from the PC at the start. `TWN-Q50`: T79 split (301), the coverage fix
apart (302, #1505). Built: `TownCommand::CastleGate` with its refusals, the arrival
(`AdventureState::castle_gate`), the learning and the visitor's visit, the listing (`gate::Gates`),
the plans' oracle, protocol v117, the word `town gate` (format v37). Bench and checks: the log's
T79a entry (`legal-towns-36` re-baselined, +0.68 % on `master`'s count).
