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
  the counts' storage by line and step at capacity 32, the interim bound kept). **T91d2a built**
  (the user cut T91d2: the steps now, the lines next): the rules over a line's steps,
  `TWN-STUB-29`, the 3-step fixture. **T91d2b built** (taken whole): `MAX_LINES` 15 and
  `TownCompileError::Capacity`, the level-keyed inputs by the level's first line (`TWN-STUB-28`),
  the events by line, `TWN-STUB-31` lifted; the 8-line and two-lines-one-level fixtures. **T91e
  built** (taken whole): the view and the wire by the part (`h3_towns::Counts`, the wire's lists,
  protocol v141, the map client's readers), `TWN-STUB-30` lifted. **T91f built** (taken whole):
  CT-75's appends (`TownPatch`'s lines and buildings), `synthetic-ext`'s level-8 line onto `vale`,
  the catalog by line and step, E18's rows (`shared/` pull request), the hota, wog and ai inboxes;
  **ADR-0028's amendment draft** (`adr-drafts/0028-amendment-lines-and-steps.md`) waits for the
  user's acceptance, folded by T92's `shared/` pull request. **Next T92** (the audit closing E09,
  §175). Each build `cross-lane` with
  the user's consent at its start; a couple of small tasks or one bigger one a session (the user,
  T86). Waiting elsewhere: `TWN-STUB-8` (the battle lane's inbox), `-13`, `-18`, `-23` (a pack's
  type-6 specialty), `-25` (the taverns' rumours), `-26` (the puzzle's pictures).
- **Open pull requests:** T91f's **#PR_TOWN** (`town/e09-t91f`, `cross-lane`: battle, with the
  user's consent; from `master` 0dcbeaa) and its `shared/` **#PR_SHARED**
  (`shared/e09-t91f-e18-rows`: the survey's marks; merges first). Watch both to their merge.
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions:** the lane's own: the town state hash (`TOWN_STATE_HASH_VERSION`, **v6**: T88) and
  the town ruleset part (`TOWN_RULESET_HASH_VERSION`, **v14**: T88, v13 E31 T5h's; the goldens'
  town hash 0xed238c762afb4af9), both in `h3-towns`; the adventure lane's (game state hash **v49** (T88), map
  import **v40** (E12 T27a), adventure part **v33**, adventure state hash **v35**), the env's action encoding
  (**v30**, T82b), the protocol's (**v141**, T91e) and the replay format (**v40**, T90b) are bumped
  `cross-lane`. Shared: core ruleset hash **v55** (T76), pack format **v55** (E12 T4c), the quirk
  registry's 92 positions (`TWN-QUIRK-29`'s flag at 83, `TWN-QUIRK-36`'s at 86, `TWN-QUIRK-40`'s at 88,
  `TWN-QUIRK-42`'s at 89; the adventure lane's 90, 91 since E12 T23; `faithful`'s core hash
  0xd0974f1504391ae2).
- **Ids** (next): questions `TWN-Q53`; decisions 332; quirks: next new `-43` (`-38`, `-39` entered at
  T89b1, `-38`'s market half at T89b2; `-37` at T88, `-41` at T87, `-40` and `-42` at T89a; `-34` unused); stubs `TWN-STUB-32` (`-28` registered at
  T91d2b, `-29` at T91d2a, both E34's; `-30` lifted at T91e, `-31` at T91d2b); experiment batch `TWN-10` (TWN-9 numbered, not run); disputes `TD-50`; quirk candidates
  `T-54`.
  ADR-0028 is the lane's; no drafts open; every TWN-GLD rule `verified` but TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-12-15 (late afternoon) — T91f: the appends, the proof, the docs

Baseline: `master` 0dcbeaa (#1687's merge; the setup's `verify-once` found it verified). 57 files
staged from the PC. The user: T91f whole (a cut at the docs offered), `cross-lane` consent for
battle (`synthetic-ext`'s core and battle files). Built by the session itself; `town/e09-t91f`,
the survey's marks on `shared/e09-t91f-e18-rows`. Checks: the log's T91f entry.

### 2026-12-15 (afternoon) — T91e: the view and the wire

Baseline: CI on `master` d89d94b (#1679's merge; the setup's run died with a VM restart). 58
files staged from the PC. The user: T91e whole (a cut at the wire offered), `cross-lane`
consents server, map-client, ai, then adventure (the re-export and two doc comments). Built by
the session itself; `town/e09-t91e`. Checks: the log's T91e entry.

### 2026-12-15 — T91d2b: the rules over the lines

Baseline: CI on `master` 0919a50 (the setup's full run died with a VM restart after its test step
passed). 57 files staged from the PC. The user: T91d2b whole (a cut at the events offered),
`cross-lane` consents ai, adventure, map-client. One worker sub-agent, interrupted once by a
server stop and resumed from its transcript; `master` 1b4ca9e merged in. `town/e09-t91d2b`, its
pull request opened. Checks: the log's T91d2b entry.
