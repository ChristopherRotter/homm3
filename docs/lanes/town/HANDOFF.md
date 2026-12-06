# Town lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`; for the adventure lane's crates, also the adventure lane's `TRAPS.md` (the group of the area you touch).

## Current state

- **E09** (towns): increments 1 to 7 closed (T10, T20, T30, T41, T51, T61, T72; `E09-archive.md`,
  design notes Parts A to I). **Increment 8** (travel and the Grail: Town Portal, the Castle Gate,
  the Obelisks with the puzzle map, the Grail's place, the dig, the Grail's building; `TWN-Q42`
  to `TWN-Q45`, decisions 270 to 291, design note Part J §141 to §160) in rounds, the map side
  `cross-lane` with the user's consent per task. **T73** the survey, **T74** the design, **T75**
  batch TWN-8 (survey §13.1: the Grail leaves the game with its defeated carrier, T-40 does not
  arise; T-35 confirmed), **T76** `shared/` (the ADRs amended, the drafts gone; the glossary, the
  security section; the core's `grail` flag, `Ruleset::grail_artifact`; `TWN-QUIRK-29`'s flag at
  `QuirkFlag(83)`; the goldens re-hashed). **Next T77** (the parts: T77a the town part v12, T77b
  the adventure part v29 and the import v33; `cross-lane`). **Increment 9** (decision 272): the
  inbox's other town rules, refined at T85; E09 closes with it. Waiting elsewhere: `TWN-STUB-8`
  (the battle lane's inbox), `-13`, `-2`, `-16`, `-17`, `-18`, `-23` (a pack's type-6 specialty).
- **Open pull requests:** T76's #1476 (`shared/e09-t76`, `cross-lane`) and #1477 (`town/e09-t76`, this
  lane's docs; merge after #1476): watch both until they merge.
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions:** the lane's own: the town state hash (`TOWN_STATE_HASH_VERSION`, **v5**: T68b) and
  the town ruleset part (`TOWN_RULESET_HASH_VERSION`, **v11**: T66; the goldens' town hash
  0x6aa94436113460aa), both in `h3-towns`; the adventure lane's (game state hash **v46** since
  F5, replay format **v36** since F5, map import v32, adventure part v28, adventure state hash
  **v32** since T68c), the env's action encoding (**v27** by T70) and the protocol's (**v112**,
  F5) are bumped `cross-lane`. Shared: core ruleset hash **v55** (T76; base `faithful`
  0xd9bdf146153776a6), pack format **v54** (T76), the quirk registry's 84 positions
  (`TWN-QUIRK-29`'s flag at 83).
- **Ids** (next): questions `TWN-Q46`; decisions 296; quirks `TWN-QUIRK-28` (`-28` to `-33`
  planned for T-34 to T-39, entered by their build tasks; `-34` unused); stubs `TWN-STUB-25`
  (planned, registered by T80); experiment batch `TWN-9`; disputes `TD-49`; quirk candidates
  `T-42`. ADR-0028 is the lane's; no drafts open; every TWN-GLD rule `verified` but TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-12-06 — T76: `shared/`, increment 8's ADRs and the core's flags

Baseline f23aec5 (#1471; the setup's baseline lost to a VM restart, CI's runs on `master` stand).
17 files staged from the PC at the start. Decision 295 (T76 whole, the user; the seam offered).
Built: the five ADRs from the drafts with TWN-8's verdicts (two sub-agents), the glossary, the
security section, the `grail` flag (core hash v55, pack format v54), `TWN-QUIRK-29`'s flag; the
goldens re-hashed. `master` merged once (F5 took position 82): the flag renumbered, regenerated.

### 2026-12-05 — T75: batch TWN-8, its eight rows scored

Baseline c6ef5d7 (#1461 merged; the setup's light gates on CI's fingerprint). 57 files staged from
the PC at the start. Decision 292 (T75 whole, the user); decision 293 (`cross-lane`: the Grail and
the Obelisks in `h3-map`'s writer and `h3-experiment`, a map town's `level`). Built: the specs
`E09-batch-8a` to `-8c`, the harness's travel, puzzle and dig reads and actions, two runs each,
the scoring (survey §13.1). Three worker sub-agents (a and b side by side, b in a worktree with
the harness's second instance, then c); the lead merged their harness work (the runbook's and the
tests' conflicts) and ran the harness check (23 steps).

### 2026-12-05 — T74: increment 8's design, its checkpoints TWN-Q44 and TWN-Q45

Baseline 1f45b20 (#1405 merged; the setup's full engine gates, no CI fingerprint yet). 17 files
staged from the PC at the start (none needed: docs only). Decision 282 (T74 whole, sub-agents two
at a time): two read-only reports of the engine's ground, then two writers of the drafts. Built:
Part J (§141 to §160), the five drafts, the queue's T75 to T85, five lanes' inboxes. Checkpoints
`TWN-Q44` (decisions 283 to 286; the user added that the Grail's place is never disclosed) and
`TWN-Q45` (288 to 291, as recommended). No version moved.
