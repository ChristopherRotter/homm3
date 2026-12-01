# Town lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`; for the adventure lane's crates, also the adventure lane's `TRAPS.md` (the group of the area you touch).

## Current state

- **E09** (towns): increments 1 to 6 closed (T10, T20, T30, T41, T51, T61; `E09-archive.md`,
  design notes Parts A to H). **Increment 7** (the buildings for heroes and the map with the
  town's creature upgrade) refined at T61 (`TWN-Q38`), surveyed at T62 (`E09-hero-buildings.md`,
  `TWN-Q39`) and designed at T63 (Part I §121 to §140, the five drafts
  `adr-drafts/*-increment-7.md`, `TWN-Q40`, `TWN-Q41`; decisions 238–254). **Next T64**, batch
  TWN-7 (nine rows; needs the original data and the harness), then T65 to T72 (`QUEUE.md`, design
  §138). In the inbox: E10 T1b's (T4a: a defeated player's tavern and Thieves' Guild rows,
  `cross-lane`), MCL-Q67 (a town's name drawn at the start), E14 T1c2's (the writer's main towns
  before E14 increment 7). Waiting elsewhere: `TWN-STUB-8` (the battle lane's inbox), `-13`
  (Visions' reach), `-2` (the victory conditions), `-16` (E10's loss condition), `-17` (increment
  8), `-18` (E13).
- **Open pull requests:** T62 and T63's **#1278** (`town/e09-t62`: docs, `docs/exe/` entries and
  five lanes' inbox notes); watch it until it merges.
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions:** the lane's own: the town state hash (`TOWN_STATE_HASH_VERSION`, v4: T47a2) and
  the town ruleset part (`TOWN_RULESET_HASH_VERSION`, v10: T56; the goldens' town hash
  0xc830faa47b612bfc), both in `h3-towns`; the adventure lane's (game state hash v43 and replay
  format v32 since E10 T4, map import v30, adventure part v26, adventure state hash v31), the env's
  action encoding (v26 by T59b2) and the protocol's (v92 since E10 T4) are bumped `cross-lane`. Shared: core ruleset hash v53, pack format v53, quirk flags 55. Increment 7 plans
  part v11, town state v5, adventure state v32, encoding v27 (design §135).
- **Ids** (next): questions `TWN-Q42`; decisions 255; quirks `TWN-QUIRK-24`; stubs `TWN-STUB-23`;
  experiment batch `TWN-7`; disputes `TD-37`; quirk candidates `T-33`. ADR-0028 is the lane's;
  five drafts open (increment 7's); every TWN-GLD rule `verified` but TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-12-01 — T64 and T65: batch TWN-7, then the drafts applied (in progress)

Baseline 0f4495b (#1278 merged; the setup's baseline lost to a VM restart, run again). 57 files
staged from the PC before it went offline (sizes as the PC's, the executable's SHA-256 as
recorded). Decision 255: T64 then T65 in one session, T64 whole, `cross-lane` consented in
`h3-experiment` and `docs/experiments/README.md`, sub-agents two at a time. **Done:** the
harness's reads (marks, the Pond, a disc's explored tiles, the movement table, the messages'
numbers, the creature dialog's Upgrade; `test_h3adv.py`) and the five specs 7a to 7e with their
templates (no spec feature needed), on `town/e09-t64`. **Next:** the recipes and the runs (one
sub-agent), the scoring, then T65.

### 2026-12-01 — T62 and T63: increment 7's survey and design

Baseline defa5b8 (#1267 merged; CI green; the setup's light gates only). 58 files staged from the
PC (SHA-256 as its sums; the PC's repository two merges behind GitHub); the PC went offline later.
Decision 238: T62 then T63 in one session, sub-agents two at a time (15 ran: the census, five code
readings, VCMI, the wiki, a second look, the map's merge, two reports of the reused paths, the
drafts' writer). T62: the survey, 78 map entries, `TWN-Q39` (T-29 the user's own option: such maps
refused, VCMI's fix the fallback). T63: Part I, five drafts, `TWN-Q40`, `TWN-Q41` (all as
recommended). One PR for both.

### 2026-12-01 — T61: the audit, increment 6 closed, increment 7 refined

Baseline fce4940 (#1259 merged): the setup's full verify with the original data passes every step
but the harvest check (`H3sprite.lod` not staged; the PC disconnected later), the census and the
other checks run by hand. The user chose T61 whole with sub-agents, the town's creature upgrade
in increment 7, the survey then the drafts, both review notes into increment 7 (`TWN-Q38`,
decisions 233–236). The twelve criteria hold; TWN-VEW-005 (planned, never entered) entered with
its markers; two notes (no env rollout builds a town boat, the AI lane told; the plans' cover
test counts no war machine, T63's cut). Increment 6 archived, the inbox passed, the README's
row in #1263. One read-only sub-agent (criteria 10–12).
