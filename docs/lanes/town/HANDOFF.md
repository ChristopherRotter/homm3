# Town lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`; for the adventure lane's crates, also the adventure lane's `TRAPS.md` (the group of the area you touch).

## Current state

- **E09** (towns): increments 1 to 5 closed (T10, T20, T30, T41, T51; `E09-archive.md`, design
  notes Parts A to G). **Increment 6** (the town's trades; decisions 196–230): T52 the survey
  `docs/rules/surveys/E09-trades.md`; T53 the design note's Part H §101 to §120; T54 batch TWN-6
  (survey §14); T55 `shared/` (the ADRs, `TWN-QUIRK-15`'s and `-16`'s flags 54, 55); T56 the town
  part v10 (TWN-TRD-001); T57 the stock (TWN-STK-001, -002); T58 the market at a town
  (TWN-MKT-001 to -005); T59a the war machines and the boat (TWN-SMT-001, TWN-SHY-001, decision
  227); T59b1 the University (TWN-UNI-001, decision 228); **T59b2** the Transformer (TWN-TRF-001:
  `Transform`, `TWN-QUIRK-23`, decision 229); **T60** cut in three (decision 230): **T60a** the
  census and the stock's properties (#1231, merged); **T60b** the plans meet every service
  (decision 231, not cut: the service towns of `h3-map`'s `play/services.rs`, their cover test,
  three oracle gaps closed; `cross-lane`). **Next:** T60c (the trades map), T61. In the inbox for
  review: E08 T141a's note (2) (the Thieves' Guild's best hero row may follow
  `AdventureState::hero_list`); the AI lane's E31 note (a town's creature upgrade: where planned?);
  E10 T3c1's (an enemy hero placed on an own town's gate: the original opens the town, no siege).
  For the next `shared/` pull request: ADR-0028 point 6's `marketplaces(store, part, player)` is
  `(store, part, towns)` as built (design §103's *As built*). Waiting elsewhere: `TWN-STUB-8` (the
  battle lane's inbox), `-13` (Visions' reach), `-2` (the victory conditions), `-16` (E10's loss
  condition), `-17` (increment 8), `-18` (E13), `-21` (E10's teams). `master`'s weekly advisory
  check fails since 2026-11-30 (RUSTSEC-2026-0620, `h3-server`'s `curve25519-dalek` 5.0.0; fix:
  5.1.0 in the lockfile): the user keeps it.
- **Open pull requests:** T60b's (`town/e09-t60b`, `cross-lane`, PR_NUMBER); watch it until it
  merges (T60a's #1231 merged 2026-11-28).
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
  (each task's record in `E09-log.md`). Shared: core ruleset hash v53 (T55's base `faithful` hash 0x3f1f68842dab4e0c,
  `strict-fixed` 0x0bd901a144728cc7), pack format v53, quirk flags 55.
- **Ids** (next): questions `TWN-Q38`; decisions 232; quirks `TWN-QUIRK-24`; stubs `TWN-STUB-23`; experiment batch `TWN-7`; disputes
  `TD-32`; quirk candidates `T-29`. ADR-0028 is the lane's; no drafts open; every TWN-GLD rule
  `verified` but TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-11-30 — T60b: the plans meet every service (`cross-lane`)

Baseline 0bb6cad (#1233; the setup's full run stopped after its test step: CI had verified the
engine code). The user chose T60b whole (decision 231) and to keep `master`'s advisory failure.
The service towns drawn apart from `plan()`, the hygiene's `vary` keeping the towns' spots, a
cover test of their own with the trades' oracles (256 cases, 7.7 s release). The play block at
ten times its cases and the view block at five, every plan with two to four service towns: three
oracle gaps met and closed (`check_timed`'s garrison views after a Tavern, the University's
garrison hero twice), then three clean rounds. Three engine mutations caught by the cover test.
The queue's informational inbox notes archived. No sub-agents. PR PR_NUMBER.

### 2026-11-28 — T60a: the census and the stock's properties (`cross-lane`)

Baseline db1b64f (#1230 merged at the start; the setup's full run stopped once CI's run on
`master` passed its gates, replays and bench). The user cut T60 in three (decision 230). The
user's computer was offline for about three hours after it: the properties (`check_stock`, the
month's redraw in `check_trades`, `town_count` in the listing's check and the towns' cover test,
the forks' stock), the census's code and the scoped verify first; then the five files staged and
the census run: 160 maps hold, two survey numbers read the maps rather than the built games
(noted in the survey), the stock's repeats checked against their class's pool running out.
Three mutations caught. No sub-agents.

### 2026-11-28 — T59b2: the Skeleton Transformer at a town (`cross-lane`)

Baseline 1bbf5ff (#1224 merged a minute before the start; the setup's light gates, CI's
fingerprint); 7 files staged. The user named T59b2 one pull request (decision 229). The rule
(`TownArmy`, `check_transformer`, `AdventureState::transform_stack`, `TWN-QUIRK-23`), the listing
after the University, the wire v90 (E10 T3b1's #1227 took v89 first: merged in), the word format v31 (the goldens' `format` lines), the env's
14 entries v26, the plans. `legal-towns-36` +0.30 % on `master`'s games (no Transformer on the
town map). No sub-agents. PR **#1230**.
