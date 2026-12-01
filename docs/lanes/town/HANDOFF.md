# Town lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`; for the adventure lane's crates, also the adventure lane's `TRAPS.md` (the group of the area you touch).

## Current state

- **E09** (towns): increments 1 to 6 closed (T10, T20, T30, T41, T51, T61; `E09-archive.md`,
  design notes Parts A to H). **Increment 7** (the buildings for heroes and the map with the
  town's creature upgrade; refined at T61, `TWN-Q38`, decisions 233–237): **next T62** the survey
  `docs/rules/surveys/E09-hero-buildings.md` with its checkpoint `TWN-Q39` (decision 235; the
  Thieves' Guild's tie in the list order and the quirk candidate T-29, decision 236, read there),
  then T63 the drafts, Part I (§121 on), the cut and the exit criteria (the plans' cover test's
  war-machine count placed there, T61's audit note). In the inbox: E10 T1b's (T4a: a defeated
  player's tavern and Thieves' Guild rows, `cross-lane`), MCL-Q67 (a town's name drawn at the
  start), E14 T1c2's (the writer's main towns before E14 increment 7), the older notes of
  increments 7 and 8. Waiting elsewhere: `TWN-STUB-8` (the battle lane's inbox), `-13` (Visions'
  reach), `-2` (the victory conditions), `-16` (E10's loss condition), `-17` (increment 8), `-18`
  (E13).
- **Open pull requests:** T61's **#1267** (`town/e09-t61`, docs and TWN-VEW-005's markers); watch it until it
  merges (its `shared/e09-t61`, #1263, merged 2026-12-01).
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions:** the lane's own: the town state hash (`TOWN_STATE_HASH_VERSION`, v4: T47a2) and
  the town ruleset part (`TOWN_RULESET_HASH_VERSION`, v10: T56; the goldens' town hash
  0xc830faa47b612bfc), both in `h3-towns`; the adventure lane's (game state hash v42 by T59b1,
  map import v30, adventure part v26, adventure state hash v31, replay format v31 by T59b2), the
  env's action encoding (v26 by T59b2) and the protocol's (v90 by T59b2) are bumped `cross-lane`
  (each task's record in `E09-log.md`; the protocol v91 since E10 T3b2). Shared: core ruleset hash v53 (T55's base `faithful` hash 0x3f1f68842dab4e0c,
  `strict-fixed` 0x0bd901a144728cc7), pack format v53, quirk flags 55.
- **Ids** (next): questions `TWN-Q39`; decisions 238; quirks `TWN-QUIRK-24`; stubs `TWN-STUB-23`; experiment batch `TWN-7`; disputes
  `TD-32`; quirk candidates `T-30` (T-29 named, decision 236). ADR-0028 is the lane's; no drafts
  open; every TWN-GLD rule `verified` but TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-12-01 — T61: the audit, increment 6 closed, increment 7 refined

Baseline fce4940 (#1259 merged): the setup's full verify with the original data passes every step
but the harvest check (`H3sprite.lod` not staged; the PC disconnected later), the census and the
other checks run by hand. The user chose T61 whole with sub-agents, the town's creature upgrade
in increment 7, the survey then the drafts, both review notes into increment 7 (`TWN-Q38`,
decisions 233–236). The twelve criteria hold; TWN-VEW-005 (planned, never entered) entered with
its markers; two notes (no env rollout builds a town boat, the AI lane told; the plans' cover
test counts no war machine, T63's cut). Increment 6 archived, the inbox passed, the README's
row in #1263. One read-only sub-agent (criteria 10–12).

### 2026-11-30 — T60c: the town trades map, its replays, its workload (`cross-lane`)

Baseline ac4c42b (#1242 merged that evening; the setup's baseline lost to a VM restart, CI's
green `master` standing for it); 7 files staged. The user chose T60c whole (decision 232). The
map with its eight tests, the replays recorded from scripts, the goldens to 138 (`h3-cli`'s
replays, `h3-protocol`'s and `h3-server`'s suites pass), the workload `legal-trades-36` (99 996 769
Ir, master's engine code). §117's Bone Dragon read against TWN-TRF-001 (it becomes a Skeleton).
No engine code changed; no sub-agents. PR **#1259**.

### 2026-11-30 — T60b: the plans meet every service (`cross-lane`)

Baseline 0bb6cad (#1233; the setup's full run stopped after its test step: CI had verified the
engine code). The user chose T60b whole (decision 231) and to keep `master`'s advisory failure.
The service towns drawn apart from `plan()`, the hygiene's `vary` keeping the towns' spots, a
cover test of their own with the trades' oracles (256 cases, 7.7 s release). The play block at
ten times its cases and the view block at five, every plan with two to four service towns: three
oracle gaps met and closed (`check_timed`'s garrison views after a Tavern, the University's
garrison hero twice), then three clean rounds. Three engine mutations caught by the cover test.
The queue's informational inbox notes archived. No sub-agents. PR #1242.
