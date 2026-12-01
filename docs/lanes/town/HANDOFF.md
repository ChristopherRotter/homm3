# Town lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`; for the adventure lane's crates, also the adventure lane's `TRAPS.md` (the group of the area you touch).

## Current state

- **E09** (towns): increments 1 to 6 closed (T10, T20, T30, T41, T51, T61; `E09-archive.md`,
  design notes Parts A to H). **Increment 7** (the buildings for heroes and the map with the
  town's creature upgrade) refined at T61 (`TWN-Q38`), surveyed at T62, designed at T63 (Part I
  §121 to §140), batch TWN-7 at T64, its drafts applied at T65 (`QuirkFlag(73)`), the town part
  v11 built at T66 (TWN-HBL-001; decisions 256, 257: whole, the AI lane's original building ids
  folded in). **Next T67**, the visit (`cross-lane`), then T68 to T72 (`QUEUE.md`, design §138).
  In the inbox: E18's counts rows (CT-66 to CT-85, with the current work), the hygiene seeds
  (`hygienic_town`), E10's sources, MCL-Q67, E14 T1c2's. Waiting elsewhere: `TWN-STUB-8` (the
  battle lane's inbox), `-13`, `-2`, `-16`, `-17`, `-18`.
- **Open pull requests:** T66's **#1304** (`town/e09-t66`, `cross-lane`; `master` merged after the
  adventure lane's #1296, its five new goldens patched); watch it until it merges. Its CI fails
  only the coverage job on `master`'s own red region since #1296 (`h3-protocol`'s
  `fold.rs:529`; the adventure lane's inbox), every other job green.
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions:** the lane's own: the town state hash (`TOWN_STATE_HASH_VERSION`, v4: T47a2) and
  the town ruleset part (`TOWN_RULESET_HASH_VERSION`, **v11**: T66; the goldens' town hash
  0x6aa94436113460aa), both in `h3-towns`; the adventure lane's (game state hash v43 since E10 T4, replay
  format v33 since E10 T6, map import v30, adventure part v26, adventure state hash v31), the env's
  action encoding (v26 by T59b2) and the protocol's (v94 since E10 T6) are bumped `cross-lane`.
  Shared: core ruleset hash v53 (`faithful` 0x4d623c166cba313d since T65), pack format v53, the
  quirk registry's 74 positions (`TWN-QUIRK-24` at 73). Increment 7 plans town state v5,
  adventure state v32, encoding v27 (design §135).
- **Ids** (next): questions `TWN-Q42`; decisions 258; quirks `TWN-QUIRK-24` (its flag registered,
  its ledger entry T68's); stubs `TWN-STUB-23`; experiment batch `TWN-8`; disputes `TD-37`; quirk
  candidates `T-34`. ADR-0028 is the lane's; no drafts open; every TWN-GLD rule `verified` but
  TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-12-01 — T66: the town part v11 with the original ids

Baseline 92031b6 (#1294 merged; the setup's baseline passed fmt to test, then stopped for the
build; CI's run on 92031b6 for the rest). Six files staged from the PC (the executable, the four
LODs, the two tars). Decisions 256 (T66 whole, one PR) and 257 (the AI lane's original building
ids folded in). Built: increment 7's eight roles, the Pond's parameters, `original_id`, the
checks, part v11; the synthetic pack by hand, the three original packs harvested; the 143
goldens' town hash line moved. TWN-HBL-001 `verified`. No sub-agents.

### 2026-12-01 — T64 and T65: batch TWN-7 run and scored, the drafts applied

Baseline 4db455f (#1278 merged at the start; the PC's copy 72 commits behind; the setup's full
run stopped in `h3-sim`'s original-data example after every other step passed, CI's green
4db455f standing for it). 57 files staged before the PC went offline. Decision 255: T64 then T65,
T64 whole, sub-agents two at a time (eight ran). T64: the specs 7a to 7e, the harness's reads and
the town screen's and the overview's stacks, two runs each (Wine waited an hour for Ubuntu's
archive), every row as read (T-30 confirmed; the row TWN-7-8's slip; T-33 to the adventure
lane). T65: the five drafts into the ADRs with the verdicts, the glossary, the security section,
the flag at 73 after the rmg lane's 70 to 72 (`master` merged twice, re-hashed twice).

### 2026-12-01 — T62 and T63: increment 7's survey and design

Baseline defa5b8 (#1267 merged; CI green; the setup's light gates only). 58 files staged from the
PC (SHA-256 as its sums; the PC's repository two merges behind GitHub); the PC went offline later.
Decision 238: T62 then T63 in one session, sub-agents two at a time (15 ran: the census, five code
readings, VCMI, the wiki, a second look, the map's merge, two reports of the reused paths, the
drafts' writer). T62: the survey, 78 map entries, `TWN-Q39` (T-29 the user's own option: such maps
refused, VCMI's fix the fallback). T63: Part I, five drafts, `TWN-Q40`, `TWN-Q41` (all as
recommended). One PR for both.
