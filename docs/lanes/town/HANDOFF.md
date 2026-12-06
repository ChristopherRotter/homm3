# Town lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`; for the adventure lane's crates, also the adventure lane's `TRAPS.md` (the group of the area you touch).

## Current state

- **E09** (towns): increments 1 to 7 closed (T10, T20, T30, T41, T51, T61, T72; `E09-archive.md`,
  design notes Parts A to I). **Increment 8** (travel and the Grail: Town Portal, the Castle Gate,
  the Obelisks with the puzzle map, the Grail's place, the dig, the Grail's building) refined at
  T72 (`TWN-Q42`, decisions 270 to 275): one increment in rounds (travel; the Obelisks, the puzzle
  and the dig; the Grail's building), the town lane building the map side `cross-lane` with the
  user's consent per task. **Increment 9** (decision 272): the inbox's other town rules (AI-Q47's
  lot, the computer's second-day build, AI-Q50's exchange, MCL-Q67's names, E18's count rows CT-66
  to CT-85), refined at increment 8's audit; E09 closes with it. **T73** the survey
  (`docs/rules/surveys/E09-travel-grail.md`; `TWN-Q43`, decisions 276 to 281). **T74** the design
  (design note Part J, §141 to §160; five drafts `docs/lanes/town/adr-drafts/*-increment-8.md`;
  `TWN-Q44`, `TWN-Q45`, decisions 282 to 291: the Grail's place static, the rest dynamic; the
  puzzle masked and view-local, **the Grail's exact place never disclosed**; T-39 fixed by
  construction, T-40 `faithful`; the cut T75 to T85, twelve exit criteria, the env's 24 entries).
  **T75** batch TWN-8 (survey §13.1: every row the reading's but TWN-8-6: a defeated carrier
  loses the Grail, so T-40 does not arise by decision 286's terms; T-35 confirmed). **Next T76**
  (`shared/`: the drafts with T75's verdicts, the core's `grail` flag, T-35's flag; its queue
  entry lists the verdicts). In the inbox: the
  notes decision 275 keeps for increments 8 and 9. Waiting elsewhere: `TWN-STUB-8` (the battle
  lane's inbox), `-13`, `-2`, `-16`, `-17`, `-18`, `-23` (a pack's type-6 specialty).
- **Open pull requests:** T75's #1466 (`town/e09-t75`, `cross-lane`: `h3-map`'s writer and
  `h3-experiment`, decision 293; the harness, the specs, the results): watch it until it merges.
  Its CI failed twice on one region outside the lane, `h3-protocol`'s `wire/game/query.rs:147:58`
  (F4's route decode, a step off the map's top never tested): covered in #1466 by one test
  (`cross-lane`, decision 294; the server lane's inbox told).
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions:** the lane's own: the town state hash (`TOWN_STATE_HASH_VERSION`, **v5**: T68b) and
  the town ruleset part (`TOWN_RULESET_HASH_VERSION`, **v11**: T66; the goldens' town hash
  0x6aa94436113460aa), both in `h3-towns`; the adventure lane's (game state hash **v45** since
  T68b, replay format **v34** since T70, map import v32 since E10 T10a1, adventure part v27,
  adventure state hash **v32** since T68c), the env's action encoding (**v27** by T70) and the
  protocol's (**v102**, the server lane's E16 M7 T1; v101 by T70) are bumped `cross-lane`.
  Shared: core ruleset hash v53 (`faithful` 0x4d623c166cba313d since T65), pack format v53, the
  quirk registry's 74 positions (`TWN-QUIRK-24` at 73).
- **Ids** (next): questions `TWN-Q46`; decisions 295; quirks `TWN-QUIRK-28` (`-28` to `-33`
  planned for T-34 to T-39, entered by their build tasks; `-34` unused: T-40 and T-41 do not
  arise); stubs `TWN-STUB-25` (planned, registered by T80); experiment batch `TWN-9`; disputes
  `TD-49`; quirk candidates `T-42`. ADR-0028 is the lane's; no drafts open; every TWN-GLD rule `verified` but
  TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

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

### 2026-12-04 — T73: increment 8's survey and its checkpoint TWN-Q43

Baseline 04ad4f4 (#1396 merged; the setup's full engine gates, no CI fingerprint yet). 62 files
staged from the PC at the start; the PC went offline mid-session. Decision 276 (T73 whole,
sub-agents two at a time): seven narrow jobs (three readings, VCMI, the wiki, two second looks),
the census by the session. Built: the survey (§0 to §15), 35 address-map entries and six re-read,
the Grail's and the obelisks' struct fields. Checkpoint `TWN-Q43` (decisions 277 to 281).
