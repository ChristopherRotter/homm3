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
  (`docs/rules/surveys/E09-travel-grail.md`; checkpoint `TWN-Q43`, decisions 276 to 281: the
  disputes the original's, T-34 fixed, **T-35 `fix-optional`**, T-36 `faithful`, the ten agent's
  calls accepted). **Next T74** (the drafts, Part J from §141, the cut, the exit criteria; T-39 and
  T-40 classified with batch TWN-8's rows; docs only). In the inbox: the notes decision 275 keeps
  for increments 8 and 9. Waiting elsewhere: `TWN-STUB-8` (the battle lane's inbox), `-13`, `-2`,
  `-16`, `-17`, `-18`, `-23` (a pack's type-6 specialty).
- **Open pull requests:** T73's (`town/e09-t73`, docs and the address map): watch it until it
  merges.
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
- **Ids** (next): questions `TWN-Q44`; decisions 282; quirks `TWN-QUIRK-28` (`-24` to `-27`
  entered; T-34 to T-41 wait for T74); stubs `TWN-STUB-25` (`-23`, `-24` registered); experiment
  batch `TWN-8` (eight rows proposed, survey §13); disputes `TD-49`; quirk candidates `T-42`. ADR-0028 is the lane's; no drafts open; every TWN-GLD rule `verified` but
  TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-12-04 — T73: increment 8's survey and its checkpoint TWN-Q43

Baseline 04ad4f4 (#1396 merged; the setup's full engine gates, no CI fingerprint yet). 62 files
staged from the PC at the start; the PC went offline mid-session. Decision 276 (T73 whole,
sub-agents two at a time): seven narrow jobs (three readings, VCMI, the wiki, two second looks),
the census by the session. Built: the survey (§0 to §15), 35 address-map entries and six re-read,
the Grail's and the obelisks' struct fields. Checkpoint `TWN-Q43` (decisions 277 to 281).

### 2026-12-04 — T72: the audit; increment 7 closed; increment 8 refined

Baseline 030bf47 (#1388 merged; the setup's light gates on CI's fingerprint). 63 files staged from
the PC at the start. Decision 270 (T72 whole, sub-agents as needed). The twelve criteria of §139
hold; criterion 2's gap (the mark through dismissal and re-hire, untested) closed by a test in
`h3-game`'s `town/tests/visit.rs`. Increment 7 moved to the archive, the README's row in
`shared/e09-t72`. Increment 8 refined (`TWN-Q42`, decisions 271 to 275), increment 9 sketched; eight
inbox notes archived. One read-only sub-agent (increment 8's first look). Scoped verify with the
original data on `master` d59db23: every step passes.

### 2026-12-04 — T71c: the hero buildings map, its replays, its workload

Baseline 2049ae9 (#1384 merged; the VM restarted in the setup's baseline, CI's run on `master`
for it). 63 files staged from the PC at the start. Decision 269 (T71c whole, the user's choice).
Built: `e09-heroes-36.h3m` (`h3-map`'s `town_heroes_map.rs`, ten towns, nine heroes, two boats),
the replays `town-heroes-{gains,week,lighthouse,cover,upgrade}-s1` with their tests (the goldens
160; the fold gate met `TilesHidden` unchanged), the workload `legal-heroes-36` (109.6 M Ir). No
engine change, no version. Scoped verify with the original data passed (a resume after
coverage). No sub-agents.
