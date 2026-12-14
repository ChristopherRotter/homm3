# Town lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`; for the adventure lane's crates, also the adventure lane's `TRAPS.md` (the group of the area you touch).

## Current state

- **E09** (towns): increments 1 to 8 closed (T10, T20, T30, T41, T51, T61, T72, T85;
  `E09-archive.md`, design notes Parts A to J). **Increment 9**, E09's last: refined at T85
  (`TWN-Q51`, decisions 314 to 319), surveyed and designed at **T86** (`TWN-Q52`, decisions 320 to
  331: the survey `docs/rules/surveys/E09-last-rules.md`, the design note's Part K §161 to §176, the
  ADRs amended by T87's `shared/` #1608). The user's rule (decision 323): every rule for a computer
  player is a slip under AI-QUIRK-1's flag or fairness with its own flag; the every-second-day build
  is the policy's, not the engine's (324). **T87 to T89b2 built** (T89b1: the gate's computer
  form TWN-CGT-002, `-39`; T89b2: the computer's market TWN-MKT-006, `TWN-QUIRK-38` complete).
  **T90 built** (#1649 merged): T90a the town screen's facts asked (TWN-VEW-008,
  `GameQuery::TownScreen`, protocol v139), T90b its switch (TWN-GLD-005, -006; replay format v40).
  **T91a and T91b built** (E18's tree, §169, "As built at T91a and T91b"): T91a CT-1
  (`TOWN_GROWTH_LEVELS` 8, `shared/` #1651), T91b the part's tree (`CreatureLine`,
  `Dwelling`/`Horde { line, step }`, `[line, step]` in the packs; the hash byte-equal; the interim
  bound `TWN-STUB-31`). **T91c and T91d1 built** (the import's `TownFormat` by edition, `SlotSet` 64 slots;
  the counts' storage by line and step at capacity 32, the interim bound kept). **Next T91d2**, the
  rules over a line (lifts `TWN-STUB-31`; the 8-line and 3-step fixtures), then T91e, T91f, T92 (the audit closing E09). Each build `cross-lane` with
  the user's consent at its start; a couple of small tasks or one bigger one a session (the user,
  T86). Waiting elsewhere: `TWN-STUB-8` (the battle lane's inbox), `-13`, `-18`, `-23` (a pack's
  type-6 specialty), `-25` (the taverns' rumours), `-26` (the puzzle's pictures).
- **Open pull requests:** T91d1's (`town/e09-t91d`, `cross-lane`: adventure, ai, with the user's
  consent; from `master` c59c11c after #1659's squash merge). Watch it to its merge.
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions:** the lane's own: the town state hash (`TOWN_STATE_HASH_VERSION`, **v6**: T88) and
  the town ruleset part (`TOWN_RULESET_HASH_VERSION`, **v14**: T88, v13 E31 T5h's; the goldens'
  town hash 0xed238c762afb4af9), both in `h3-towns`; the adventure lane's (game state hash **v49** (T88), map
  import **v39** (E12 T19), adventure part **v33**, adventure state hash **v35**), the env's action encoding
  (**v30**, T82b), the protocol's (**v139**, T90a) and the replay format (**v40**, T90b) are bumped
  `cross-lane`. Shared: core ruleset hash **v55** (T76), pack format **v55** (E12 T4c), the quirk
  registry's 92 positions (`TWN-QUIRK-29`'s flag at 83, `TWN-QUIRK-36`'s at 86, `TWN-QUIRK-40`'s at 88,
  `TWN-QUIRK-42`'s at 89; the adventure lane's 90, 91 since E12 T23; `faithful`'s core hash
  0xd0974f1504391ae2).
- **Ids** (next): questions `TWN-Q53`; decisions 332; quirks: next new `-43` (`-38`, `-39` entered at
  T89b1, `-38`'s market half at T89b2; `-37` at T88, `-41` at T87, `-40` and `-42` at T89a; `-34` unused); stubs `TWN-STUB-32` (`-28` to `-30` assigned to
  the tree, `-31` the interim bound T91d lifts); experiment batch `TWN-10` (TWN-9 numbered, not run); disputes `TD-50`; quirk candidates
  `T-54`.
  ADR-0028 is the lane's; no drafts open; every TWN-GLD rule `verified` but TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-12-14 (evening) — T91c and T91d1

Baseline: CI on `master` c1fed26 (#1654's merge; the setup's full run stopped). 57 files staged
from the PC. The user: T91c and T91d1 (T91d cut at the storage), `cross-lane` consent for T91d1
(adventure, ai). T91c: #1659, merged (one QUEUE conflict with map-client-sub2's inbox note merged
away). T91d1 by one worker sub-agent (the bench: the week's walk and a heap-size trap, now in
`TRAPS.md`), moved onto `master` as one commit after #1659's merge. Checks: the log's entries.

### 2026-12-14 — T91a and T91b: CT-1 and the part's tree

Baseline: `master` 1a3b0f1 (#1649's merge; the setup's `verify-once` found it verified). 57 files
staged from the PC. The user: T91a and T91b this session; `cross-lane` consents (adventure, battle,
ai, map-client; adventure for T91b asked mid-task). #1651 and `town/e09-t91b`. Checks: the log's
T91a and T91b entries.

### 2026-12-11 — T90b: the town screen's switch

Baseline: CI on `master` b191f14 (merged in first; the setup's full verify stopped). 57 files
staged from the PC. The user: T90b on the same branch (T90's cut and consent stand), `cross-lane`
for ai too (asked at the end: the rollout's skip, the hiring test's pin). `town/e09-t90`, its one
pull request opened. Checks: the log's T90b entry.
