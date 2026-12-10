# Town lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`; for the adventure lane's crates, also the adventure lane's `TRAPS.md` (the group of the area you touch).

## Current state

- **E09** (towns): increments 1 to 8 closed (T10, T20, T30, T41, T51, T61, T72, T85;
  `E09-archive.md`, design notes Parts A to J). **Increment 9**, E09's last: refined at T85
  (`TWN-Q51`, decisions 314 to 319), surveyed and designed at **T86** (`TWN-Q52`, decisions 320 to
  331: the survey `docs/rules/surveys/E09-last-rules.md`, the design note's Part K §161 to §176, the
  ADRs amended by T87's `shared/` #1608). The user's rule (decision 323): every rule for a computer
  player is a slip under AI-QUIRK-1's flag or fairness with its own flag; the every-second-day build
  is the policy's, not the engine's (324). **T87 built** (the RoE start narrowed, the town hire's
  close, `merged_visitor`, GAM-1-4's sources). **Next T88** (the names; its queue entry), then T89
  (the computer's rules), T90 (the town screen's query and `Switch`), T91a to f (E18's tree), T92
  (the audit closing E09). Each build `cross-lane` with the user's consent at its start; a couple of
  small tasks or one bigger one a session (the user, T86). Waiting elsewhere: `TWN-STUB-8` (the battle lane's inbox), `-13`,
  `-18`, `-23` (a pack's type-6 specialty), `-25` (the taverns' rumours), `-26` (the puzzle's
  pictures).
- **Open pull requests:** **#1608** (`shared/e09-t87-adrs`, the ADRs, `cross-lane`, merges first)
  and **#PRNUM** (`town/e09-t87`, T87, `cross-lane`); watch both until they merge.
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions:** the lane's own: the town state hash (`TOWN_STATE_HASH_VERSION`, **v5**: T68b) and
  the town ruleset part (`TOWN_RULESET_HASH_VERSION`, **v12**: T77a; the goldens' town hash
  0xdef45c515bcabb29), both in `h3-towns`; the adventure lane's (game state hash **v48**, map
  import **v38** (T87), adventure part **v32**, adventure state hash **v34**), the env's action encoding
  (**v30**, T82b), the protocol's (**v134**) and the replay format (**v39**, T82a) are bumped
  `cross-lane`. Shared: core ruleset hash **v55** (T76), pack format **v55** (E12 T4c), the quirk
  registry's 87 positions (`TWN-QUIRK-29`'s flag at 83, `TWN-QUIRK-36`'s at 86).
- **Ids** (next): questions `TWN-Q53`; decisions 332; quirks: next new `-43` (`-37` to `-40`, `-42`
  assigned at T86, entered when built; `-41` entered at T87; `-34` unused); stubs `TWN-STUB-31` (`-28` to `-30` assigned to
  the tree); experiment batch `TWN-10` (TWN-9 numbered, not run); disputes `TD-50`; quirk candidates
  `T-54`.
  ADR-0028 is the lane's; no drafts open; every TWN-GLD rule `verified` but TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-12-10 — T87: the ADRs, the RoE start, the hire's close, `merged_visitor`, GAM-1-4

Baseline: CI's green run on `master` 9b4f5a6 (the setup's full verify stopped in its `test` step to
free the CPUs). 76 files staged from the PC. The user: T87 whole, `cross-lane` (adventure, ai).
`shared/` #1608 first (the three drafts into the ADRs; `Switch` checked as `Open`, as §168.3 says,
the draft's ally clause dropped; the security lines T90 needs), then `town/e09-t87`. Checks: the
log's T87 entry.

### 2026-12-10 — T86: increment 9's survey and design, the checkpoint `TWN-Q52`

Baseline: `master` 6d110dd (docs only; CI stands in). 76 files staged from the PC. The user: no cut,
sub-agents used efficiently (decision 320). Seven narrow jobs two at a time from one shared brief (its
shape in the log); the session merged them, asked
`TWN-Q52` in three rounds before writing the final text (decisions 321 to 331), merged the map
lines (28 new, 87 refs). Checks: the log's T86 entry.

### 2026-12-10 — T85: the audit, increment 8 closed, increment 9 refined

Baseline: CI's green run on `master` e0c2b49 (the setup's full verify cut short by a VM restart).
63 files staged from the PC. The user: T85 whole (decision 314), then `TWN-Q51` (decisions 315 to
318, all as recommended). The twelve criteria hold; criterion 9's gap (the Grail at the Altar)
closed by a test `cross-lane`; TWN-DIG-001, TWN-GRB-002, -003 `verified` (rows TWN-8-5, -8, -6).
The inbox triaged by the session (15 notes archived, 13 kept for increment 9). Checks: the log's
T85 entry.
