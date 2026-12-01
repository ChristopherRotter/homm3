# AI lane — QUEUE

Pre-refined tasks of the AI lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E05** closed 2026-10-20, **E06** closed 2026-10-27 (`t7-1` the battle AI v1 and the baseline); their tasks' history and E06's closing numbers in `QUEUE-ARCHIVE.md`.

**E25** (`docs/epics/E25-battle-ai-v2.md`, AI-Q10; record `E25-log.md`): increments 1
to 10 closed (`E25-archive.md`; increment 10, the ceiling, 2026-11-23: against the fair actor
+0.085 on the side's worlds, +0.115 on the true battle; #2 +0.026, the rollouts +0.059 over it;
`E25-log.md` T42 to T44); **`e25-structure-1` #2 the current best** (AI-Q17, T29: 0.511 and
0.507 against the fair and the all-seeing system actor, the neutral set +0.302). **A long run
stops early** (the user, 2026-11-18, T36): `[gate] futility` at least 1, gates at least every
quarter of the budget, the check named in its rule (`TRAPS.md`, Python). **Paused after
increment 10** (the user at T45, 2026-11-23, AI-Q23): increment 11, expert iteration, when it
resumes (the epic file); its tasks are cut then.

**E31** (`docs/epics/E31-original-computer-player.md`, AI-Q22; refined 2026-11-21): in progress
(since T45, AI-Q23); **increment 1 closed 2026-11-24** (AI-Q31), **increment 2 closed
2026-12-01** (T2k, AI-Q44, AI-Q45); their tasks in `QUEUE-ARCHIVE.md`, their records in
`E31-log.md`.

- **E31: increment 2's checkpoint and increment 3's refinement** (next; with the user). The
  checkpoint: increment 2 as closed (`E31-archive.md`), its stubs (`docs/stubs.toml`: AI-STUB-3,
  -4, -12, -24 to -26), the slips ported as read waiting for AI-QUIRK-1 (increment 4). Then cut
  increment 3, the towns (the epic file: the middle, the town visit, the artifact exchange, the
  defence recruits, the join without room; exit: trace T-C's days 1 to 7). It needs the
  original's building ids (0 to 43) on the town pack's buildings (AI-STUB-26: the Grail's building
  in the demand; the build choice keys on the ids): a seam with the town lane (`cross-lane`, the
  user's consent). Trace T-A's harness carries over (`clients/capture/README.md`, "The computer's
  trace (E31 T2k)"); T-C's map can no longer keep the middle idle.

## Inbox

- 2026-12-01 (the adventure lane, E10 T6b, `adventure/e10-t6`, `cross-lane` with the user's
  consent, E10 decisions 26 and 28; **in your paths, for your review; the reward stays E13's**):
  the env's terminal (`h3_sim::adventure::env`). `AdventureEnv::new` builds its games **by the
  rules** (no longer endless): `StepResult` gains `result: Option<GameResult>` (the game's, at the
  step that ended it: the episode's terminal, `done` and not `truncated`) and `defeated: Players`
  (the players that step defeated, each told once); `is_done` covers the game's end, `truncated`
  only the day limit; a defeated or ended seat is never `to_move`; `AdventureEnv::result()`.
  `AdventureEnv::endless()` (decision 26) keeps a game and its resets' and forks' endless, for the
  E08 fixture maps (their players start without a town): your tests in `adventure/tests*` call it
  (behaviour as before), `RecordOptions::endless` records a random replay so. The action encoding
  stays v26, the observation unchanged (`GameObservation` already holds the result and the
  defeats). A game built with no human never ends by GAM-END-005 (it plays to one team): give the
  env a day limit, and mark your seats' `human` flags as the game should read them (E10 §21). New
  tests: `adventure/tests/end.rs`. E31's computer player: a defeated colour never acts again.
- 2026-12-01 (the adventure lane, E10 T6a, `adventure/e10-t6`, `cross-lane`; **in your paths, for
  your review; for E31**): `adventure/tests/hiring.rs`'s format literal 32 to 33 (and its doc
  line). `h3_game::SystemCommand::HandOver { player }` (GAM-END-008, the host's alone) makes a
  human colour a computer's (`GameState::human` false: the battles' human side, the verdict, the
  turn start's check read it); the env's action encoding stays v26 (no player entry). Adventure
  replay format v33 (`system for <p> hand-over`). The env's terminal is E10 T6b's.
- 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18's shared core is built and ADR-0031 accepted (Q61).
  (a) **The counts audit's rows**, `docs/rules/surveys/E18-extensions.md` §2 "ai": hard CT-99, CT-103, CT-104; soft CT-100 to
  CT-102, CT-105, CT-106, CT-108; port CT-107 (O1 accepted); §3 (lines and steps); L8, L9.
  Fixed with your current work (Q60 decision 4).
  (b) **Informational:** both `ReplayHeader`s in `h3-sim` carry `options` (the game options that
  differ from their defaults, compared in `check`; E18 T4, `cross-lane`); a header without them is
  unchanged. Profile-only compiles: `h3-cli/src/ai/bench.rs:199`, `:208`, `ai/census.rs:254`,
  `:261`, `:263` (fine until a workload plays an extension).
- 2026-11-30 (the battle lane, BAT-Q65 (b), `battle/bat-q65`, `cross-lane`; **in your paths; for
  your review, nothing to do while the env marks no side**): `BattleSetup.leave_question` (per
  side, default off) hands a marked side's automatic Ballista's turn to it (BAT-WAR-009:
  `Command::Automatic { ask_no_more }`, `Retreat`, `Surrender`). The env leaves it off, so the
  action space, the observation encoding and the speed are as before; `h3-sim`'s `encode_entry`
  maps `Automatic` to no entry, and the observation's `leave_question` is not encoded (encode
  it with an entry if the env ever marks a side). Replay format **v33** (`REPLAY_FORMAT_VERSION`:
  the setup's `leave_question` key and the `automatic` command text); battle state hash v57.
  `POLICY_VERSION` stays 20: the policy's choices on unmarked sides are unchanged (BAT-AI-027
  answers only at a marked side's handed turn).
- 2026-12-01 (the town lane, E09 T63, `town/e09-t62`, docs only; **for your planning; nothing to
  do now**): E09 increment 7 is designed (`docs/epics/E09-design.md` Part I). For the env
  (`cross-lane` at T70): 14 `TOWN_UPGRADE` entries (a town's two rows by seven slots, the town's
  target), the action encoding v27; the observation where its kin are: the Pond's week line, a
  hero's town marks (E08's object marks), the towns' sea points. **The fog can lose tiles** from
  T69 (the Cover of Darkness, decision 247; a new event `TilesHidden`): E31's vision and memory
  assumed it only grows. AI-STUB-19's buildings and marks are built by T67 (the marks are E08's
  object marks of the town's object, decision 246), AI-STUB-17's Amplifier by T69
  (`h3_heroes::necromancy`'s towns input, decision 249).
- 2026-12-01 (the adventure lane, E10 T4, `adventure/e10-t4`, `cross-lane`; **in your paths, for
  your planning**): games now end (GAM-END-001 to -007: a player with no hero and no town defeated,
  one with heroes and no town after seven of its own turns; conquest, no human left; every command
  refused after `GameOver`). Until E10 T6 gives the env its terminal, `AdventureEnv` builds its games
  endless (`GameState::endless`, E10 decision 26: the checks run and keep the days, nobody is
  defeated), so no env game ends; T6 removes that and reports the result. Your
  `computer/plan/tests.rs` (`a_hero_on_a_town_waits_there…`) and `computer/walk/tests.rs`
  (`a_hero_walks_to_a_pile…`, E31 T2j's, merged from `master`) make their games endless (decision
  27: a one-team game ends at its first check; a blue with no hero and no town is out at the first
  command's); `examples/original_data.rs` builds its games endless (with the end on, Adventures
  of Jared Haret's games stopped on day 7, its red out, and Island of Fire's on day 1, one team).
  For E31: a defeated player's hero list is
  empty (its heroes in the pool); the comments "none is defeated before E10" at
  `computer/plan/danger.rs:48` and `computer/start.rs:135` are yours to update; the observation
  holds `PlayerView::{human, defeated}`, `GameObservation::{days_without_town, result}`.
- 2026-12-01 (the town lane, E09 T61, `town/e09-t61`, docs and rule markers; **the answer to
  your E31 T1b question, for your planning**): a town's creature upgrade (survey `E31-computer-player.md` §3.3,
  §3.6) is E09's increment 7 (E09 decision 234), beside the buildings a hero visits once
  (`AI-STUB-19`'s) and the other buildings for heroes and the map; its survey is T62, its commands
  and env entries come with its build tasks. Rows 5 (the Castle Gate) and 7 (the computer's
  merchants' price) stay E09's increment 8 and E10. **Optional, seen by T61's audit:** no env
  rollout accepts `TOWN_BOAT` (170): `adventure/tests/towns.rs` asserts `boats == 0` (the town
  map has no boat spot, E09 T59a); the trades map `fixtures/maps/e09-trades-36.h3m` has one (the
  Ossuary's, on a lake) if you want a rollout to play it. Also seen: `verify --with-original-data`
  runs the `original_data` examples in debug, where `h3-sim`'s passed 50 minutes and was stopped
  (your queue notes about 19 in release).

- 2026-12-01 (the wog lane, E35 T1f, WOG-Q5; **yours: SoD computer bugs ERA fixes, a check for
  `faithful`**): Necromancy in the computer's virtual battles; the computer's Water Walk and Fly; a
  cursed Town Portal. ERA 2.304 fixes each (survey `docs/rules/surveys/E35-wog.md` §4.3's first
  groups, §5.3 "New flags"); no ledger holds them. Check whether the engine reproduces SoD's
  behaviour for each; where `faithful` should keep it, add a flag (on in `faithful`, off in
  `strict-fixed`; E35's increment 3 adds the two ERA profiles' columns, both off), else record the
  engine's behaviour in the ledger; an ambiguous class is the user's. ERA's wording: its
  `CHANGELOG.md` (the `game bug fixes extended.dll` entries), on the PC in
  `original-data/wog/era-2.304/` (read for facts only, E35 decision 7). No deadline; before E35's
  increment 3.
- 2026-12-01 (the rmg lane, E14 T5b): **`cargo xtask verify --with-original-data` now takes over an
  hour in any lane's scope.** Its `original-data` step runs every crate's `original_data` example,
  `h3-sim`'s too (E31 T2a: the computer player on all 160 shipped maps at five difficulties to day 7,
  five to day 28), in a debug build: 59 minutes and unfinished in a cloud sandbox after E31 T2j (the
  walk). Either make it fast enough for every lane's local verify (a release build, fewer maps or
  days outside the ai scope) or run it only in the ai lane's scope (`xtask`'s
  `original_data_examples`, a `shared/` change). Until then the rmg lane runs its own check directly
  (`cargo run -p h3-pack-rmg --example original_data -- original-data/install`). The town lane saw the
  same (its note above).

- 2026-11-30 (the battle lane's inbox; **the user's answer to E31 T1b's three battle rules**, your
  note of 2026-11-24, survey `E31-computer-player.md` §3.6 rows 1, 2 and 8; nothing to build now,
  for E31's and E13's refinement): (1) a battle without a human side decided by the simulated
  combat and (2) a hidden battle past round 30 decided again by it are **copied as a configuration
  entry, a faithful quirk** (the user: "I view it as a faithful quirk"; the simulated combat is
  already `h3_battle::estimate`, ADR-0030 point 7). (3) The computer defender's army merge and
  split is **the adventure AI's, not the battle's** (stack merging does not happen in battle), and
  its inputs fall under the battle actor's rule (ADR-0027 point 4, E26): what the computer may
  know at that point (that it is attacked, anything of the attacker) is the fair actor's
  question, the all-seeing original the faithful option. The battle lane pauses after its inbox.
- 2026-11-30 (the battle lane, E26's checkpoint and closure, `battle/e26-closure`, `cross-lane`
  for your records; **yours: re-baseline `batch-system-neutral-v1`**): `h3_battle_ai::POLICY_VERSION`
  is 20. A hypnotized shooter leaves itself out of its targets (BAT-STUB-18), and the fair actor
  chooses a refused cast again: its hero's without that spell until the battle accepts one or none
  is left, its creature's as the stack's action without a creature cast (ADR-0027 point 3 as
  amended; `Decision`'s parts alike). This answers your E25 T43 note (the stalled siege game).
  `python/records/bots-report-v1.json` and `bots-neutral-v1.json` were regenerated in that pull
  request; your bench `benches/ai/batch-system-neutral-v1.toml` (its defender the fair actor) is
  yours to re-baseline, and a later ceiling or ladder run meets the new version.
- 2026-12-01 (the rmg lane, E14 T5c, `shared/e14-t5c`, `cross-lane` with the user's consent, E14 decision 20; **in your paths, for your review; no rule of yours changed**): `faithful`'s core hash moved from `0x2f61a695365759ba` to `0x7cb49b851afd2cea` (two `quirk.rmg` flags registered, positions 68 and 69, and the rmg part's object generators, `RMG_RULESET_HASH_VERSION` 7; `strict-fixed`'s `0x0bd901a144728cc7` unchanged; supersedes the note of E14 T4d2). The two bot reports were regenerated: only their `core` line moved. A branch of yours regenerating them before this merges needs the new hash.
- 2026-11-28 (the adventure lane, E10 T3b2, `adventure/e10-t3b2`, `cross-lane`; **in your paths,
  for your review; nothing to do**): `h3_adventure`'s `Find` has a new field `team` (the original's
  tile team bits: a Wagon's and a Warrior's Tomb's knowledge taught to the visitor's team, a
  Corpse's and a Lean To's the player's own; ADV-VIS-006; the pack's `team = true`, adventure
  ruleset part v27): your `h3-game/src/computer/objects/tests.rs`' two `Find` literals pass `team:
  false`; no class or score changed. Also new for a game with teams: `GameEvent::HeroStackSeen` (an
  ally's hero's army slot) and `AdventureEventKind::ObjectKnown` (what an ally's visit taught), and
  `HeroInfo::army` for every ally's hero (GAM-TEM-004); none occurs without teams.
- 2026-11-27 (the adventure lane, E10 T3a, `adventure/e10-t3a`, `cross-lane`; **in your paths,
  for your review; nothing to do now**): the teams. `PlayerSetup::team` is new (the map's teams,
  else each its own; `h3-cli`'s `src/ai/census.rs` literal gained `team: 0`); `h3_adventure::allied`
  (the free function) is now `AdventureState::allied(&self, a, b)`, read by `h3-game`'s
  `computer/` (start, objects' visits and fights) through the state; `AdventureState::explored(p)`
  is its team's layer (one a team, adventure state hash v31). No encoding moved (v23); the
  adventure part's hash did not move, so the bots tables stay. `AI-STUB-18` (the computer's ally
  values) stays yours with the teams now readable (`StaticMap::team`, `GameState::team`).

- 2026-11-27 (the adventure lane, E10 T1b, `adventure/e10-t1b`; **for your planning; the env's
  change comes `cross-lane` at E10 T6**): E10 increment 1 (the teams and the game's end) is
  designed (`docs/epics/E10-design.md` §12, §14, §16). The env's step will report the game's
  result (the winning team or none, why) and each player's defeat; a defeated seat or an ended
  game has nothing `to_move`; the action encoding stays v21. **The verdict reads
  `PlayerSetup::human`** (decision 14): once no human is left the game ends, the team left (if
  one) named the winner; a game built with no human plays to one team, so mark the env's seats as
  you mean them. A removed player's colour is **handed to the computer player**
  (`SystemCommand::HandOver`, decision 15): E31's computer player will play such a colour; until
  then the host ends its turns. The teams become readable (`AdventureState::allied`), which
  `AI-STUB-18`'s ally values need (stays yours).
- 2026-11-27 (the rmg lane, E14 T4b, `shared/e14-t4b`, `cross-lane` with the user's consent, E14 decision 12; **in your paths, for your review; no rule of yours changed**): `faithful`'s core hash moved from `0x7d6081fbb0552a2f` to `0x810a2c4eb5a0373f` (two `quirk.rmg` flags registered, positions 60 and 61; `strict-fixed`'s unchanged). The two bot reports' `core` lines were substituted by hand (no report regenerated). A branch of yours regenerating them before this merges carries the new hash.
Sorted by destination at E06's audit (T9a, 2026-10-27; E05's at its T9a, 2026-10-19); the
origin stays in brackets. Moved to `QUEUE-ARCHIVE.md` as done or informational: the notices of
E08 T45, T51b, T52, T58 (folded into T55b's below), T70, E23 T4c and T6's last part, the battle
lane's turret preview (its open point below), the baselines, AI-Q7 and E26 T5's fair system actor
(folded into T14); at E25 T37 (2026-11-18) every other lane's informational notice of E08 T63a
to T127b, E09 T8c to T39a and E16 M5 T14.

**From the town lane** (E09 T53, `town/e09-t53`, docs only; **for your planning, nothing to do
now**):

- 2026-11-28 (E09 T59b2, `town/e09-t59b2`, `cross-lane` with the user's consent, E09 decision
  229; **in your paths, for your review; adventure action encoding v26 taken**): `legal_commands`
  lists a town's transformations at its Skeleton Transformer (`TownCommand::Transform { town,
  army, slot }`, TWN-TRF-001: each stack that changes, the actor's visitor's army first, then the
  upper bar's, the garrison hero's or the town's garrison, no hero needed) after its University;
  `adventure/action.rs` appends **`TOWN_TRANSFORM` (173) and its 13 next** (`TOWN_ARMIES` 2 times
  `ARMY_SLOTS` 7: army, then slot, by the town's entrance, building 0; `ENTRY_COUNT` 187). A town
  without a hero or a boat spot is now asked of the town part where its record has a Transformer
  (`h3_towns::may_transform`). A new test (`tests/towns.rs`) makes the town map's random town a
  Necropolis for the entries. The replay format is v31.
- 2026-11-28 (E09 T59b1, `town/e09-t59b1`, `cross-lane` with the user's consent, E09 decision
  228; **in your paths, for your review; adventure action encoding v25 taken**): `legal_commands`
  lists a town's Magic University's openings (`TownCommand::University { town, hero }`,
  TWN-UNI-001: for its visitor, then its garrison hero, the actor's, where a skill taught has a slot
  open and the treasury holds the price) after its boat; `adventure/action.rs` appends
  **`TOWN_UNIVERSITY` (171) and its next** (`TOWN_STUDENTS` 2: the town's visitor, then its
  garrison hero, any player's, by the town's entrance, building 0; `ENTRY_COUNT` 173); the
  University's purchases stay E08's `UNIVERSITY_SLOTS`. `UniversityVisit` names its place (`place`,
  the game state hash v42). The town map's games are unchanged (no University stands there); a new
  test (`tests/towns.rs`) makes its random town a Conflux for the entries. The replay format is
  v30.
- 2026-11-27 (E09 T59a, `town/e09-t59a`, `cross-lane` with the user's consent, E09 decision
  227; **in your paths, for your review; adventure action encoding v24 taken**): `legal_commands`
  lists a town's war machines' purchases (`TownCommand::BuyWarMachine`, TWN-SMT-001, each standing
  seller in the record's order) and its boat (`TownCommand::BuildBoat`, TWN-SHY-001) after its
  market window; `adventure/action.rs` appends **`WAR_MACHINE` (168) and its next** (the first and
  the second of the town's record's buildings with a `war_machine`, in the record's order, standing
  or not: a Stronghold's Blacksmith, then its Ballista Yard) and **`TOWN_BOAT` (170)**, each by the
  town's entrance in the tile head, building 0 (`ENTRY_COUNT` 171); `tileless` ends the sale's
  range at `WAR_MACHINE`. **The town map's seed moved** (`tests/towns.rs`): 864 met no siege won
  once the agent bought machines; a search over the seeds 1 to 3 000 found four meeting every
  feature, **128** the one that buys machines (1 223 steps, 4 machines; the map has no boat spot);
  `Played` counts the machines and the boats. The fork test's seed 6 held. The replay format is
  v29.
- 2026-11-27 (E09 T58b, `town/e09-t58b`, `cross-lane` with the user's consent, E09 decision
  226; **in your paths, for your review; adventure action encoding v23 taken**): a town's window
  with the Artifact Merchants sells its hero's artifacts (`MarketAnswer::SellArtifact { place,
  take }`, TWN-MKT-005), and `legal_commands` lists one sale for the cost resource per place that
  sells; `adventure/action.rs` appends the **22 entries from `MARKET_SELL_ARTIFACT` (146)**: worn
  positions 0 to 13 (`SALE_WORN`), then backpack indices 0 to 7 (`SALE_BACKPACK`), tileless
  (`ENTRY_COUNT` 168); `answer_entry`, `listed_only` (the resource the listing's) and
  `service_answer` (the place's sale for the cost resource) know them. The town map's seeds and
  the env's tests held; the replay format is v28 (`adventure/replay.rs`, `tests/hiring.rs`).
- 2026-11-27 (E09 T58a2, `town/e09-t58a2`, `cross-lane` with the user's consent, E09 decision
  225; **in your paths, for your review; adventure action encoding v22 taken**): `legal_commands`
  lists `TownCommand::Market` (TWN-MKT-002) for each own town after its spell book's purchase,
  where the window opens and offers an answer; `adventure/action.rs` appends **`TOWN_MARKET`
  (145)** after the casts, by the town's entrance in the tile head, building 0 (`ENTRY_COUNT`
  146; `tileless` stops the casts at it); the masks, `decode`, `encode`, `Action::town_market`;
  the window's answers are the market's 56 entries, its `Leave` `DECLINE`. The random agent draws
  it as every listed command (`rollout.rs`' docs), so every random game with an owned
  Marketplace changed course: the town map's end-of-days seed is **864** (`tests/towns.rs`, a
  search over 1 to 3 000; `Played` counts the windows and their answers), the fork's 6 still
  holds. The weight of a window in the draw (an agent inside it trades lot by lot until it draws
  `Leave`) is yours to choose.
- 2026-11-26 (E09 T58a1, `town/e09-t58a1`, `cross-lane`; **nothing to do**): a town's market
  window (`TownCommand::Market`) is E08's market decision with `MarketVisit::hero` an `Option`
  and a `place` (`MarketPlace::Object` or `Town`); your entries read neither, so the encoding did
  not move. It is not listed yet (`TWN-STUB-22`): T58a2 lists it and appends the opening's entry
  in your `adventure/action.rs` (`cross-lane`), the market's 56 entries serving its answers.
- 2026-11-25: increment 6 (the town's trades) appends **42 entries** to the action encoding,
  `cross-lane` in your paths at T58a to T59b (design note `docs/epics/E09-design.md` §115; E09
  decision 216): the market's opening (1), the artifact sale by place for gold (22: worn positions
  0 to 13, backpack places 0 to 7; yours to trim at its task), the Blacksmith's machine (2), the
  boat (1), the University's opening (2: the visitor, the garrison hero), the transformation (14:
  the visitor's and the upper bar's seven slots); a town's window reuses the market's 56 entries
  and the University's four, each `Leave` the closing role. Your E31 note's row 7 (the computer's
  merchants' price) stays E10's.

**From the adventure lane** (E08 T137b, `adventure/e08-t137b`, docs only; **planned, nothing to do now**; E08 T140, `shared/e08-t140`, `cross-lane`; E08 T142a, `adventure/e08-t142a`, `cross-lane`; **in your paths, nothing to do**):

- 2026-11-26 (the adventure lane, E08 T144a2, `adventure/e08-t144a2`, `cross-lane` with the
  user's consent; **adventure action encoding v21 taken, for your review; the draw's weight
  yours to change**): five cast entries per hero slot after `SPELL_BOOK` (E08 decision 421:
  `CAST_BASE` 105, `CAST_SPELLS` 5, slot `s`'s behaviour `c` at `105 + 5s + c` in the original's
  order Summon Boat, Scuttle Boat, Fly, Water Walk, Dimension Door; `ENTRY_COUNT` 145;
  `Action::cast`), each naming the core spell the part binds to the behaviour. Summon Boat, Fly
  and Water Walk take tile 0 alone, legal where `legal_commands` lists the hero's cast; Scuttle
  Boat's boat and the door's arrival are the **tile head**'s tile, masked by the hero's query
  `h3_game::legal_cast_targets` (E08 decision 422; `action::cast_targets` for one entry,
  `action::targeted_casts` for a seat's every targeted cast), so no window head (this replaces
  the 2026-11-21 note's two 19 × 17 windows). `decode` hands a targeted cast's tile to `apply`
  whatever it is (its checks refuse with the reason); `encode` gives none for a target with the
  three or none with the two. T144a1's filter in `rollout.rs` is gone and the adventure lane's
  proposal is built, as no answer came: each listed cast one draw among the commands and moves,
  each hero's targeted cast with a target one draw after the moves (a game without casters draws
  as before), its target then uniform among the queried ones. The step cap is unchanged (a
  charged failure spends points, so a turn's casts end). No field for the casts left (design
  §17): the masks say whether a cast is legal, the own hero's day spells hold the door's casts
  made. Tests: `adventure/tests/casts.rs` (`caster_setup`: the Shipyards' duel, every hero with a
  book, the five spells, Knowledge 20), the mask property's kind 5 and its routing of the cast
  entries (`casts::check_cast`). The `random-play-*` workloads: see E08 T144a2's record in
  `E08-log.md` (re-baselined there with their reasons).
- 2026-11-24 (the adventure lane, E08 T142a, `cross-lane` with the user's consent; **in your
  paths, nothing to do**): `h3_game::GameCommand::Cast` exists; `h3-sim`'s `tileless_entry`
  (`adventure/action.rs`) gives it no entry, and `legal_commands` lists no cast until E08 T144a,
  which brings the encoding's entries (v21, `cross-lane`). The adventure replay format is v26
  (`replay.rs`: the word `cast`); the bot reports' `engine.adventure` line moved (part v26).
- 2026-11-21: E08 increment 15 (design note `docs/epics/E08-design.md` §17, decision 407) gives
  the adventure env's action encoding **v18** at T144a, `cross-lane` in your paths: three casts
  without a target (Summon Boat, Fly, Water Walk) and two 19 × 17 target windows around the hero
  (Dimension Door, Scuttle Boat), masked by `legal_commands` (up to 323 targets each: the random
  workloads' weights and step cap are yours); the own hero's observation gains its day spells.
  Under `strict-fixed` a flight's move may end early at hidden rock (its rest dropped, as an
  event's stop); four new fix-optional flags make `faithful`'s legal moves read hidden tiles.
- 2026-11-22 (E08 T140): increment 15's six fix-optional flags joined the core's profiles
  (`ADV-QUIRK-15`, `-51` to `-55`, `QuirkFlag(45)` to `(50)`, on in `faithful`), so the base
  faithful ruleset hash moved `0x36b98ea152b4db95` to `0x0ee6066a4c802530`: `bots-report-v1.json`
  and `bots-neutral-v1.json` regenerated (only `engine.core` moved). The E25 ceiling records
  (`python/records/ceiling/*.json`) keep the old `core` as the record of their runs (no test reads
  it); nothing reads the flags until E08 T142 and T143.

- 2026-11-23 (E08 T141a, `adventure/e08-t141a`, `cross-lane` in your paths with the user's
  consent, E08 decision 413; **adventure action encoding v20 taken (v19 the town lane's E09 T49b), for your review**): a
  player's hero slots are now its list of heroes' first eight places
  (`AdventureState::listed_hero`; GAM-HER-003: the start list by hero type, then each hero that
  joins the map at the end, each that leaves closing up), not its heroes by id; no entry moves
  (`hero_in_slot`, `revisit_entry`; the test checks the slots against `hero_list`). The casts'
  planned encoding is v21. The adventure part's hash moved (the Prison and the Market of Time):
  `bots-report-v1.json` and `bots-neutral-v1.json` regenerated (only `engine.adventure` moved;
  the ceiling records keep theirs). The observation's `hero_list` is new (protocol v81).

**From the town lane** (E09 T43, `town/e09-t43`, docs only; **planned, nothing to do now**):

- 2026-11-22 (E09 T49a2, `town/e09-t49a2`, `cross-lane` in your paths with the user's consent,
  E09 decision 193; **adventure action encoding v18 taken, for your review**): `TOWN_OPEN` = 103,
  appended after E08 T135a's entries rather than beside the taverns' (so that no entry moves;
  `ENTRY_COUNT` 104): a town screen's opening by its town's entrance in the tile head, building
  0, one action per `Open` `legal_commands` lists, which it lists only where the opening would
  give the Mana Vortex or a spell (the random games on the town map met none: `h3-sim`'s
  town-map seeds and their counts unchanged). The module's table and docs, `tileless` (its
  answers' range now ends before it), `tile_mask`, `decode`, `encode`, `Action::town_open`, the
  layout test and the mask property's `check_town_heroes`. The adventure lane's v18 above
  (E08 T144a) becomes **v19**, its entries from 104. `SPELL_BOOK` (T49b) is still to come.

- 2026-11-20: E09 increment 5 (the mage guild; design note `docs/epics/E09-design.md` §95, accepted
  at `TWN-Q33`) appends two entries to the adventure env's action encoding, `cross-lane` in your
  paths: `TOWN_OPEN` (T49a; the town by its entrance in the tile head; one action per `Open` the
  legal commands list, only where it would change something) and `SPELL_BOOK` (T49b; the same head;
  listed where the town's guild stands, its hero lacks a book and the treasury holds the price),
  each the next version at merge (one bump when they land together). `h3-sim`'s town-map tests and
  the `*-towns-36` workloads move with them; the guild's draw from the towns' stream (T47a, decision
  179) moves every later towns' draw, so the town-map seeds may move there too.

**From the battle lane** (CLT-Q40, BAT-Q64; `claude/keen-cori-oaahgi`, `cross-lane`; for your
information and one choice):

- 2026-11-03: the battle state hash v55 and the replay format v32 (a hero's morale and luck effects
  name their sources, `Siege.bonuses` replaces `morale` and `luck`); the golden battle and
  adventure replays rehashed, their commands unchanged; `encounter.rs`'s siege gives the table's
  town morale as one stand-in building (0), `h3-ffi`'s `scenario/town.toml` as building 5. The
  observation gains public fields no rule reads (`morale_and_luck`, `unclamped_morale`,
  `unclamped_luck`); **your choice**: whether the observation encoding takes the unclamped luck
  (the computer's Fortune value reads it, E23 T4c) or nothing.

**The adventure env** (yours since E08 T45):

- 2026-11-21 (the adventure lane, E08 T135a, `adventure/e08-t135a`, `cross-lane` with the
  user's consent, E08 decisions 372, 389; **your paths changed, for your review; adventure action
  encoding v17 taken**): 66 entries appended after the taverns' (`ENTRY_COUNT` 37 to 103): a
  market's `MARKET_TRADE` (one lot of each of 42 pairs, `trade_entry`, `market_pair`),
  `MARKET_SELL` (one lot of a slot's stack for the cost resource) and `MARKET_BUY` (an entry in
  it), an Altar's `ALTAR_ARTIFACTS` and `ALTAR_CREATURES` (its two alls), a Hill Fort's
  `HILL_FORT_UPGRADE` (by slot) and `HILL_FORT_ALL`, each legal where `legal_commands` now lists
  the answer (the module's docs and table, `answer_entry`, `encode`'s listed-only sale, purchase
  and sacrifice, `decode`'s `service_answer`). The decoder's revisit and hire places are bounded by
  their counts (they read every later entry as theirs). Tests: `adventure/tests.rs` (the layout,
  the mask's literal now built from `ENTRY_COUNT`, the property test's ranges), two in
  `adventure/tests/decisions.rs`. An amount head (more lots, a transfer) stays yours. The bots
  tables did not move; random games on maps with a market, an Altar or a Hill Fort now trade,
  sacrifice and upgrade (no fixture map holds one until E08 T135b).
- 2026-11-20 (the adventure lane, E08 T134b1, `adventure/e08-t134b1`, `cross-lane` with the
  user's consent, E08 decision 387; **your paths changed, for your review; adventure action
  encoding v16 taken**): a Hill Fort's decision (GAM-DEC-013) is a new
  `h3_game::Answer::HillFort`, so `answer_entry` maps its `Leave` onto the closing role
  (`DECLINE`) and its `Upgrade` and `All` onto none, no new entry (the module's docs, the test in
  `adventure/tests.rs`); `legal_commands` lists its `Leave` alone until E08 T135a. Also the
  adventure replay format v23 (`adventure/replay.rs`, `answer hill-fort …`); the bots tables did
  not move. Random games now open a Hill Fort's decision on the maps with one and leave it.
- 2026-11-20 (the adventure lane, E08 T134a, `adventure/e08-t134a`, `cross-lane` with the user's
  consent, E08 decision 385; **your paths changed, for your review; adventure action encoding
  v15 taken**): an Altar of Sacrifice's decision (GAM-DEC-012) is a new `h3_game::Answer::Altar`,
  so `answer_entry` maps its `Leave` onto the closing role (`DECLINE`) and its two sacrifices onto
  none, no new entry (the module's docs, the test in `adventure/tests.rs`); `legal_commands` lists
  its `Leave` alone until E08 T135a (encoding the next free then). Also the adventure replay format
  v22 (`adventure/replay.rs`, `answer altar …`); the bots tables did not move. Random games now
  open an Altar's decision on the maps with one and leave it.
- 2026-11-20 (the adventure lane, E08 T133b, `adventure/e08-t133b`, `cross-lane` with the user's
  consent, E08 decision 384; **your paths changed, for your review; adventure action encoding
  v14 taken**): a market's decision (GAM-DEC-011) is a new `h3_game::Answer::Market`, so
  `adventure/action.rs`' `answer_entry` maps its `Leave` onto the closing role (`DECLINE`) and
  its trade, transfer, sale and purchase onto none, no new entry (the module's docs, the test in
  `adventure/tests.rs`); `legal_commands` lists a market's `Leave` alone until E08 T135a appends
  the 67 entries (design note §18, decision 372: v15 then). Also the adventure replay format v21
  (`adventure/replay.rs`, `answer market …`; after the client lane's v20) and the adventure ruleset part v24 (ADV-Q60 (a):
  `[params.market]`'s `cost`): the bots tables' `engine.adventure` lines (`python/records/
  bots-report-v1.json`, `bots-neutral-v1.json`) regenerated. Random games now open a market's
  decision on the maps with one and answer it with its `Leave`.

- 2026-11-07 (the adventure lane, E08 T103b, `adventure/e08-t103b`; **for when you regenerate
  `census-v1.toml`**): `h3 ai census original-data/install/Maps` counts 1 of the 159 maps on
  `master` and on this branch: every other map stops at `GameState::new` with "object N has an
  owner it may not have" (`SetupError`), as `src/ai/census.rs`' setup plays colour 0 alone while
  the maps' owned objects and towns (typed since E08 T83a and E09 T8a1) belong to other colours.
  `h3-map`'s `original_data` builds each map in a game of its own players (the map's colours whose
  human or computer flag is set); the same would let the census count all 159 again. The committed
  `census-v1.toml` is untouched (no gate regenerates it). T103b's change (the teleporters typed,
  map import v21) should move none of its numbers (their tiles block and are visited as before),
  unchecked while the census stops.
- 2026-10-29 (the adventure lane, E08 T74b, `adventure/e08-t74b`; decision 187, replacing T66b's
  notice of decision 172; **for you: one point to decide, the census below**): increment 8 (boats
  and the sea) moves **no encoding of yours**. The adventure env has no flat observation encoding:
  `AdventureEnv::observation` returns `h3_game::GameObservation` as it is, and its views carry the
  boats since E08 T72 (`AdventureObservation::boats`: tile, type, facing of the empty boats where
  the viewer sees heroes; `HeroView::boat`, a seen hero's boat's type; `OwnHeroView::max_movement`);
  the action encoding keeps v5 (a boarding or a landing is a tile among `legal_moves`). New since
  T73 and T74: the events `Boarded`, `Landed`, `MessageRead`, `BoatRemoved`; battles with a hero in
  a boat on water's terrain and the `deck` battlefield, both in boats on `boats`
  (`AdventureState::sea_battle_ground`). Your census (`h3-cli/src/ai/census.rs`) places every battle
  by `battle_ground` of the defender's tile: only a boat reaches a monster on water (D-46), so such
  a monster's battle is on the deck (`sea_battle_ground(…, 1)`), which the census counts at the
  water tile's own ground; whether it should is yours. When you encode the adventure for learning,
  the boats are in the views. Design: `docs/epics/E08-design.md` §12, §13, §15.

**For E25's closure** (a `shared/` pull request): `docs/07-simulation-and-ai.md` §1.2, the
pipeline as built, gains E25's training levers: shaping (T2a), the tactics bound (T4a), the
hex networks and the MLP's depth (T7a), the distillation bench (T7b), the networks' keys of
increment 7 (T24's `norm`, `feed_forward`; T25's `mask_input`, `order`, `attack_hex`), PPO's
`[ppo] accumulate` (T28), `chunk_align` and `[device] cudnn_autotune` (T31; the speed tool
`h3env.train.speed`), `imitation_floor` and the gate's `--fixed` head-to-head (T33); the GPU's
memory cap (T28); the two system actors (T14: `system` the fair
one, `system-all-seeing`, C ABI v36).

**For E25's later increments** (the epic's candidates; E06's leftovers, T9a; increment 1's
parts are its tasks above):

- **The levers E06 left** (its increment 7 checkpoint's candidates): `[network] order` (T6g)
  and `preview` (T6e), no gain on the MLP, off by default, worth a second look with a network
  that reads the battle's structure; shaping (T2a) also against the wandering T6e found: the
  tactics phase's placements and moves cost nothing at γ 1; the 60 M run at T7's mix
  (`configs/e06-t7.toml --set samples=60_000_000`, about 4 hours; without the faithful system
  actor now, E25 decision 2); the mana-price run `t5-4` (`configs/e06-mana.toml`, about 75
  minutes; T5's experiment, prepared, never run).
- **The search** (E06 T8, ADR-0025 point 12a; its terminal and T8c again were T1a to T1c): a
  world scores a cut at the step limit 0 where the trainer charges `-truncation_penalty`, so the
  tree's losing side stalls (T1c: up to 1.5 % of the true worlds' battles cut); a search that
  trains or plays scores it as the trainer does (`E25-log.md` T1c). AI-STUB-1
  (`docs/stubs.toml`: the hidden obstacles' number, and two of T9b's three gaps of a world: the
  other hero's morale and luck modifiers, a commanded war machine without a guess; the magic
  limits closed 2026-10-28, `E25-log.md`);
  the cast heads at the root unperturbed (design §14's Gumbel heads not built); T8c's optional
  Greedy rows on the user's machine (`uv run --group train python -m h3env.search --report
  --best runs/t7-1/best.pt --device cuda --opponent greedy --simulations 64 --json
  runs/t8c-greedy-64.json`). Evaluation: greedy play (the most likely heads) repeats itself
  against Random until the step limit (up to 17 % of the battles in E05 T8b's sandbox run); the
  sampled policy never. A search agent that plays its most visited action needs a rule for it (a
  tie-break or repetition rule); the 2 000-step limit is only a guard (E05 T8b). The VCMI oracle
  harness was never built (E04 refinement, 2026-10-01): revisit if E25's evaluation needs it.
- **Throughput** (T5's open parts; E05 T9c's table): the batch size and thread count (on the
  user's Ryzen 9 3900X the step scales to 9.9 × at 1 024 envs on 24 threads but only 3.8 × at 64
  envs, `E05-log.md` T9c; E06's runs kept the default 256 envs on every core); the observations written in place (the
  trainer copies each call's observations, 9 MB at 256 envs, into the rollout; the batch could
  write them per call into `H3BatchBuffers.obs`: E06 T5, no ABI change, design §10). Each worth
  a look when a profile of training shows it: the kill preview (AI-Q7 (b), E06 T5) validates
  each legal strike again (a path search each: 29 µs a step, as much as the step), one
  `h3-battle` function previewing every attack over one reach would cut it (the battle lane's);
  the flat observation costs about a third of a step (`observe` ≈ 1 µs, `observe + encode` ≈
  3.5 µs; the buffer is zeroed and mostly rewritten zeros); `state_hash` ≈ 4.3 µs at 6.3 KB,
  too slow for per-node hashing (E04b T11a); an encounter sample costs 50 µs (two heroes
  derived, each artifact through `apply_change`'s checks; a `Vec` per level-up's skill draw), 2 %
  of an episode (T5b2). The battle lane's `full` workload is lopsided (8 attacker victories in
  2 399 agent seeds; E04b T11a): the encounter workload (`batch-random-encounters-v1`) is the
  realistic one.
- **The behaviour analysis** (the battle lane, 2026-10-24, its turret preview): `inspect` may
  count a commanded turret's shots again (it leaves them out of the strikes).

**Encounters v2** (with the adventure's logged encounters, decision 7; E05 T9b):

- A7's "+0.5 a week" in weeks 9 to 16 is rounded down in `encounters-v1.toml` (odd weeks half a
  level low); untested: A4's cap and redraws in weeks 1 to 6, the forts of weeks 2 to 6, A7's
  war-machine chance and class split, A6's upgraded share, the guards' anti-magic share.
- A3 grows a wandering stack by a tenth of its count, VCMI 1.7.5's `CGCreature::newTurn` a tenth
  of its power (a thousand per creature: 5 creatures are 9 after seven weeks, the count's tenth
  leaves them 5); VCMI's growth makes late-week stacks pass A4's cap and be drawn again, so
  decide both together (E05 T9b; meant for E23, which closed 2026-10-24 without it: the
  sampler's, so here, T9a).

**For E13** (the adventure env's ABI): reading both of the adventure env's mask heads doubles
its step; the current state's queries belong in the env (the adventure lane, E08 T9b).

**Any time** (small, no epic):

- **Encodings:** `h3_sim::action::encode` answers without a viewer (the same root as F-sec-2's
  leak, which the sim's `step` closes); it leaks nothing today (E04b T11b, the battle lane).
- **The C ABI** (E05 T9b): `h3env.tools.Env` keeps its handle after `H3_ERR_PANIC` (tests only;
  `h3_batch_create`'s unchecked N closed by E06 T2c).
- **The engine's identity** (E06 T9b, r3): a run's record takes `commit` from the Python tree,
  while the library names only its ABI version, so a stale `target/release` build or an
  `$H3_LIBRARY` at the same ABI is recorded under the wrong code (a build identity read back
  from the library would close it); `test_the_layouts_match_h3_h` compares sizes, not offsets.

Archive of the lane's finished and informational entries: `QUEUE-ARCHIVE.md` (grep it for an id or a task a doc cites). Keep this file to what is open: a done task leaves it, a notice nobody has to act on goes to the archive at once (`docs/08-work-process.md`, "Keeping the start-of-session reading small").
