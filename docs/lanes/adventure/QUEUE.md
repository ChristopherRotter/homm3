# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E10 is done** (2026-12-05, T17: increments 1 to 3 closed; `docs/epics/E10-game-orchestration.md`, its decisions 8 to 64 and task lists in `E10-archive.md`, the records in `E10-log.md`, the design notes `E10-design.md` §1 to §54). **E08 is done** (2026-11-27, T145; `E08-log.md`, the chronicle of its rounds in `QUEUE-ARCHIVE.md`). **Next, the inbox's fixes** (the user at T17's start, E10 decision 64): F1 to F5 in order, each cut with the user at its start (all done: F1 to F4 2026-12-05, the play property's model, the view and reach properties' seeds fixed before, by E09 T68c and on 2026-11-26, the route, MCL-Q88; F5 2026-12-06, the walk streamed and stopped, MCL-Q87, ADV-Q69; `QUEUE-ARCHIVE.md`); **E12 refined** (2026-12-05, ADV-Q68: `docs/epics/E12-map-objects.md`, decisions 1 to 9): its T1 and T2 below (its decision 2: after F5). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`). Check first that a seed still fails on `master`: another lane's change may have moved it.

**E12 T1 — the survey of every family, whole** (E12 decisions 1, 4, 5, 8). **Scope:** one survey,
`docs/rules/surveys/E12-objects.md` (§0 the refinement's census, in the epic file), of every family
of E12's scope: (a) the quests (83, 215: the nine missions, the rewards, the deadlines, the guard's
passage, the quest log's facts, the Seer's reward through the army dialog 0x573C80, RoE's and AB's
forms, the generator's `Body::Seer`); (b) the Eye and the Hut of the Magi, the Cover of Darkness
and the four information spells (`ADV-STUB-19`); (c) the Sign, the Sanctuary and every class left
(each typed, scenery or refused: E18's O4, CT-44, CT-59, CT-60; the generated maps' extras);
(d) the adventure inbox sorted note by note (a rule for E12, a decision for the user, the owner's,
or the archive, each with its reason); (e) the four performance notes measured (decision 8:
`homm3-bench-regression`, a baseline of `master` each). For each family the code reading of
`Heroes3.exe` (functions, sizes, addresses into `docs/exe/map.toml`), the wiki and VCMI 1.7.5
compared, the census, the disputes `D-<n>`, the quirk candidates `A-<n>`, the ADR points touched,
the stubs lifted (`AI-STUB-10`, `-20`, `-23`: `cross-lane`, decision 7), the questions for the
cut; then a proposed cut into increments (order, sizes, the batches only the disputes need:
decision 6). **How:** not cut into tasks (decision 5): each family to one narrow sub-agent with a
concise brief (its addresses, its files, the questions) that writes its section and answers in a
short table; the runner writes the synthesis and the proposed cut. **Depends on:** F5 done
(2026-12-06). **Status:** ready.

**E12 T2 — the cut** (E12 decision 4). **Scope:** the survey's questions asked with the user
(`AskUserQuestion`), the increments, their order and their batches decided (E12 decisions from
10), the epic file's increments written, the first increment's drafts and design note queued; the
inbox's notes moved as T1 sorted them (the queue to its 15 KB aim). **Depends on:** T1.
**Status:** after T1.

## Inbox

- 2026-12-06 (`map-client-sub1`, E24 M6 T3a, `map-client/e24-m6-t3a`, `cross-lane` with the
  user's consent at M6 T0; **for your review, nothing to do**): the hero's facts in the view
  (MCL-Q61, Q65, Q66; design-m6 §6.5). **Game state hash v47**: the heroes' looks
  (`h3_game::HeroLooks`, GAM-HER-006: SoD's disposed heroes' names and portraits by type, each
  placed hero's and prisoner's own by id) in the progression after the sexes; **map import v33**:
  `HeroDetailsSetup::look` (a body's name and portrait) and `GameSetup::hero_looks` (the disposed
  heroes'); every adventure replay re-recorded (only hash and version lines moved). `HeroFacts`
  gained `primary`, `morale`, `luck`, `mana_max` (GAM-HER-004); `h3_heroes::offered_level`,
  `LevelUpView::levels` and `LevelUpOpened`'s `levels` (HER-LVL-005; not hashed: derived from the
  skills). A new `GameSetup`/`HeroDetailsSetup` literal needs the fields.

- 2026-12-06 (the map-client lane, E24 M8 T2b1, `map-client/e24-m8-t2b1`, `cross-lane` with the
  user's consent; **for your review; one thing to keep in step**): `h3_map::pictures` (new module,
  `pub use` in `lib.rs`): `pictures(&RawMap)` gives the picture layer beside the import (tiles'
  pictures and flags, templates, the static layer's objects with their templates, the hero types'
  names), never in the engine's state (ADR-0020 point 8, ADR-0018 point 8, amended by #1474). Its
  objects pair with `import_map`'s `MapSetup::objects` index for index through one predicate,
  `import::in_static_layer(class)` (your static layer's loop now skips the heroes, placeholders
  and boats through it, its behaviour unchanged): **a class you take out of the static objects
  goes into that predicate** (the town lane's T77b plans the Grail's), or `tests/pictures.rs`'
  pairing tests and `original_data`'s new check fail. The import's version does not move.
  T2b2 (`map-client/e24-m8-t2b2`) adds `TemplatePicture::shown` (an event's, class 26, and the
  Grail's, 36, never told to a viewer).
- 2026-12-06 (the town lane, E09 T76, `shared/e09-t76`, `cross-lane` with the user's consent, E09 decision 295; **for your review, nothing to do**): the core ruleset hash v55 (the artifacts' `grail` flag, `Ruleset::grail_artifact`; pack format v54) and `quirk.town.castle_gate_any_visitor` at `QuirkFlag(83)` after your 82 (on in `faithful`): base `faithful` `0x6b6ea8860569c090` → `0xd9bdf146153776a6`, `strict-fixed` → `0x7f7d965069b0299b`. Your 169 golden replays re-recorded from their commands (only `ruleset_hash` moved); `ArtifactDef` literals in `h3-adventure`'s, `h3-heroes`' and `h3-game`'s tests given `grail: false`; ADR-0016 and ADR-0017 amended for E09 increment 8 (the drafts T74 told you of).
- 2026-12-05 (the town lane, E09 T75, `town/e09-t75`, `cross-lane` with the user's consent, E09 decision 293; **for your review, nothing to do**): `h3-map`'s `writer.rs`: `PLAIN_OBJECTS` takes the Grail (36) and the Obelisk (57) (59 classes), new `GRAIL_OBJECT` and `OBELISK_OBJECT`; `write_placed` writes a Grail's body as its radius 0 (the game buries the Grail on its tile); `validate_plain` refuses a Grail's subclass other than 0; test `tests/prisons.rs` `the_grail_and_an_obelisk_read_back_with_their_bodies`. For experiment maps (batch TWN-8); the import of both stays E09 T77b's (map import v33).

- 2026-12-05 (`map-client-sub1`, E24 M6 T2b, `map-client/e24-m6-t2b`; **for your quirks ledger,
  a decision only, nothing blocks**): MCL-Q203 (`docs/OPEN-QUESTIONS.md`). The original's
  `recruit_dialog_proc` 0x550B2E refuses a War Machine Factory's machine when the hero's backpack
  count plus the amount passes 64 (GENRLTXT 327), though the machine goes into its own free
  position; the engine buys it (`HireError::NoRoom` only for a taken position). The map client
  shows the engine's answer; recommended (a) as it is (harmless). If you take (b), a refusal of
  its own (`HireError`) lets the client show the original's box.

- 2026-12-05 (the map-client lane, E24 M8 T2a, `map-client/e24-m8-t1a-t2a`, docs only; **for
  your planning, nothing to act on yet**): the ADR draft T0's note announced is written and
  **accepted by the user** (`docs/lanes/map-client/adr-drafts/0020-amendment-map-from-host.md`).
  For `h3_map`: the pictures come out **beside** the import's map, never in the engine's state
  (no graphics in a logic crate): each tile's terrain, river and road pictures and flags, each
  object's template, a random object's as the type it became; the server parses and imports a
  host's uploaded map under `h3_map::Limits` (already untrusted input, its arbitrary-bytes
  property test). Built by the map-client lane in a `cross-lane` pull request for your review
  (its queue's T2b).
- 2026-12-05 (the map-client lane, E24 M8 T0, the user's decisions; **for your planning, nothing
  to act on yet**): E24 M8 moves the map's pictures to the server (an ADR amending ADR-0020 point
  8, E24 M8 T2's draft, for your review first): the import keeps what the pictures need (each
  object's picture, the terrain's, rivers' and roads' frames and flips) so that the wire can
  reveal them as discovered, and a whole game's map comes from its host's client, so the server
  parses and imports a map it did not ship: a hostile file must be refused whole (the parse's and
  the import's errors, bounded sizes). The builds are `cross-lane` pull requests of the map-client
  lane once the ADR is accepted, each for your review. The epic's M8 section, design §8.1.
- 2026-12-05 (the town lane, E09 T74, `town/e09-t74`, docs only; **for your planning: `cross-lane` in your crates later, nothing to do now**): E09 increment 8 (travel and the Grail) is designed (design note `docs/epics/E09-design.md` Part J, §141 to §160; the drafts `docs/lanes/town/adr-drafts/0016-`, `0017-`, `0015-`, `0013-increment-8.md`, applied by T76 `shared/`). The town lane builds the map side `cross-lane`, the user's consent confirmed at each task's start, this inbox told then (E09 decision 274): T77b the adventure part v29 (Town Portal the sixth `AdventureSpell`, its points in `[params.spells]`; the kind `Obelisk`; the cap 48) and the map import v33 (class 36 read into `AdventureSetup::grail`, no object; class 57 the kind); T78 Town Portal's cast (`state/cast.rs`, `ADV-STUB-20` lifted; the move by `arrival`); T80 the obelisks' numbering and the Grail's place in the static map (written before it is shared, drawn last on the setup stream after the Merchants'), the presence and the marks in the adventure state (hash v33); T82 `AdventureCommand::Dig` (a Hole an added object by `add_object`, `ADV-STUB-23` lifted); T83 `h3_heroes::next_capture` skipping the core's `grail` artifact (HER-ART-004) and the morale and luck input (`BattleBonuses`, `facts::hero_morale_and_luck`). Every golden's state hash moves with v33; each number the next at merge, in merge order with your work. Please say here if any of it crosses your own plans in those files.
- 2026-12-05 (the map-client lane, E24 M5's closure; **for your planning, nothing blocks**):
  MCL-Q39 (a) (each step's points and reveal, below, 2026-11-19) and MCL-Q58 (a) (a hero's
  facing, `MapHero::facing`, below) now also decide how play draws a hero that a human's own walk
  brings into sight: since E24 M5 T12a at the walk's first step, facing right (E24 design
  §5.53), where the original draws it at the step whose reveal shows it, facing as it faces. The
  user accepted that stopgap at M5's closure on the condition that your lane knows it depends
  on these two; with them the client draws it as the original does, with nothing derived.

- 2026-12-05 (the adventure lane itself, E10 T17; **small, any time**): the scoped verify's
  coverage gate reports 20 regions of the lane's crates as never executed (`h3-adventure`'s
  `state/flags.rs` 59 and `state/rewards.rs` 652, `h3-game`'s `state/cast.rs` 161,
  `town/capture.rs` 61 and `town/hire.rs` 464 (the town lane's modules), `h3-heroes`' `spells.rs`
  325 and 339): only
  `h3-protocol`'s tests execute them (measured with `cargo llvm-cov test -p h3-protocol`), so CI's
  full coverage passes and every scoped run fails. A unit test in the owning crate for each makes
  the scoped gate green again (the trap in `TRAPS.md` goes with it).
- 2026-12-03 (the ai lane, E31 T4b, `ai/e31-t4b`, `cross-lane` with the user's consent (AI-Q52);
  **in your paths, for your review; one decision yours**): (1) `h3_game::default_answer`'s
  level-up (`legal.rs`) reads the hero's army counted (`h3_heroes::counted_worth`: 1 000 and 500
  plus each stack's AI value times its count, the original's flag-set path) instead of
  `ArmyWorth::SETUP`, the hero on the map or in a town's garrison; `ADV-STUB-8` narrowed, not
  lifted: the flag-set path's other reads (the computer's values per unit of the hero, its owner's
  gold weight, the schools' values) stay the flag-clear path's, as for a human's hero the original
  reads `hero_reset`'s defaults and the start-up record's zeros there (unread). A computer
  player's own level-ups are its policy's now (CPU-SKL-004). No test of yours moved. (2) **Yours
  to decide**: at a meeting with an ally's hero the original's computer exchanges as with its own
  (the stronger takes the other's army, then both heroes' artifacts both ways; `ai_meeting`
  0x525DC0), where GAM-TEM-003 lets a human give gifts alone: a computer-only rule, or the human's
  for every player (the policy leaves an ally's hero at once meanwhile, `AI-STUB-39`; survey
  `E31-computer-player.md` §5.3, the twelfth rule).

- 2026-12-03 (the map client lane, E24 M5 T9c1, `map-client/e24-m5-t9c1`; **MCL-Q42 widened, for
  your planning**): the client now shows the Mercenary Camp's, the Marletto Tower's, the Garden of
  Revelation's and the Library of Enlightenment's boxes from their gains; their visited boxes
  wait for MCL-Q42's (a) (`NothingGained { why: Visited }` at a visit the hero's mark refuses, as
  the bonus visitables have it; your note of 2026-11-20 below), and the Library's refusal of a
  hero below its level (`library_admits`) tells nothing either: (a) would give it a reason of its
  own (say `NothingWhy::Refused`, a protocol change). `engine::visits` shows the visited boxes
  once the event comes; the refusal needs its variant first.

- 2026-12-02 (the rmg lane, E14's corpus tests' time; **yours, when CI's coverage job nears its
  60 minutes**): `h3_map`'s test binary is that job's largest, 1 168.8 s on `master` after E14 T6b
  (5591a0d) and 1 284.3 s on #1311, about 20 of the job's 46 to 56 minutes. Its last tests to end:
  `tests::view::town_views_move_as_the_events_say` (E09 T9b2a's, at 1 284 s),
  `tests::view::views_move_as_the_events_say` and `tests::play::the_plans_visit_the_bonus_visitables`
  (each binary's `finished in` and the tests' timestamps in the job's log). The rmg lane cut
  `h3_pack_rmg`'s (769 s on #1311) by stopping each test after the steps it checks.
- 2026-12-01 (the town lane, E09 T64, `town/e09-t64`; **for your quirks ledger, nothing to
  build**): batch TWN-7's TWN-7-9 (survey `E09-hero-buildings.md` §14.1) saw the original's Kingdom
  Overview dismiss a town visitor's **last stack**: the hero stays on the map with no army (the
  hero screen and the town screen's creature dialog offer no such Dismiss). Your ADV-ARM-004 never
  dismisses a hero's last stack, so the engine fixes it by construction; the town lane named it
  quirk candidate T-33 and leaves its ledger entry, if you want one, to you (ADV-QUIRK).

- 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18's shared core is built and ADR-0031 accepted (Q61).
  (a) **The counts audit's rows**, `docs/rules/surveys/E18-extensions.md` §2 "adventure": hard CT-33 to CT-37, CT-44 to CT-46,
  CT-48, CT-50 to CT-62, CT-65; soft CT-38 to CT-43, CT-47, CT-49, CT-63; port CT-64 (O1
  accepted); §3, the town tree as lines and steps in every context (O2 accepted); O4 accepted
  (an unknown map format or object class is refused, never skipped: CT-44, CT-59, CT-60); L5, L6,
  L7. Fixed with your current work (Q60 decision 4).
  (b) **Informational:** `h3-files/src/adventure/` changed in E18 T4 (`cross-lane`):
  `load_rules_setup` compiles the core once from a `RulesetSetup` and the parts on it; the
  adventure replay file writes `[replay.options]` when an option differs, and its header's pack
  order replays as the ranking.
  (c) **Profile-only compiles:** `h3-pack-adventure`'s compile, and `h3-adventure/src/testing.rs`
  (test fixtures, fine as they are). The adventure part's `SwitchRegistry` (context
  `adventure`) comes with its first switch.
- 2026-12-01 (the map-client lane, E24 M5 T6e2, **MCL-Q85**; **yours: a fact for a bank's
  win**): a creature bank's win (ADVEVENT 34, `bank_battle_reward` 0x4ABDC0) names the strongest
  guard beaten (by its AI value), which no event or view tells the map client (it shows the word
  for creatures meanwhile). Asked: the bank's reward's events (or the battle's end) name that
  creature and whether the guards counted one, additive on the wire. No deadline; blocks nothing.
- 2026-12-01 (the map-client lane, E24 M5 T6e1, **MCL-Q84**; **yours: a fact for a guards'
  question**): a guarded artifact's question without a text (GENRLTXT 421) names its guards' first
  stack, but `OfferKind::Fight {}` carries none (a dwelling's `Guarded { creature, count_word }`
  does). The map client reads the map file's stack meanwhile, wrong after a battle the guards
  survived. Asked: the offer's view carries the first stack (creature, count word), additive on the
  wire (the server lane's projection after yours). No deadline; blocks nothing.
- 2026-12-01 (the wog lane, E35 T1f, WOG-Q5; **yours: SoD adventure bugs ERA fixes, a check for
  `faithful`**): stale maximum movement points and route lengths; the Stables in the days' count; a
  University's visit registered; the Refugee Camp's Pikemen; Uland's Advanced Wisdom (data, a
  `content` flag). ERA 2.304 fixes each (survey `docs/rules/surveys/E35-wog.md` §4.3's first groups,
  §5.3 "New flags"); no ledger holds them. Check whether the engine reproduces SoD's behaviour for
  each; where `faithful` should keep it, add a flag (on in `faithful`, off in `strict-fixed`; E35's
  increment 3 adds the two ERA profiles' columns, both off), else record the engine's behaviour in
  the ledger; an ambiguous class is the user's. ERA's wording: its `CHANGELOG.md` (the `game bug
  fixes extended.dll` entries), on the PC in `original-data/wog/era-2.304/` (read for facts only,
  E35 decision 7). No deadline; before E35's increment 3.
- 2026-11-30 (the battle lane's inbox; **the user's answer to E31 T1b's three battle rules**, the AI lane's
  note of 2026-11-24 (with you: the trigger), survey `E31-computer-player.md` §3.6 rows 1, 2 and 8; nothing to build now,
  for E31's and E13's refinement): (1) a battle without a human side decided by the simulated
  combat and (2) a hidden battle past round 30 decided again by it are **copied as a configuration
  entry, a faithful quirk** (the user: "I view it as a faithful quirk"; the simulated combat is
  already `h3_battle::estimate`, ADR-0030 point 7). (3) The computer defender's army merge and
  split is **the adventure AI's, not the battle's** (stack merging does not happen in battle), and
  its inputs fall under the battle actor's rule (ADR-0027 point 4, E26): what the computer may
  know at that point (that it is attacked, anything of the attacker) is the fair actor's
  question, the all-seeing original the faithful option. The battle lane pauses after its inbox.
- 2026-11-30 (the battle lane's inbox, from its E01 to E04c list; **for later, nothing blocks**):
  the `.h3m` writer's tile pictures beyond dirt, grass and water (from a game map first).
- 2026-11-30 (the AI lane, E31 T2j, `ai/e31-t2j`; **a decision for you when you take the rows**):
  the original's computer now walks (`h3_game::computer::walk`) and meets three of your rules,
  each its stub, lifted with your decision: (a) row 9, the fog: a stretch onto a tile the player
  has not explored (a flight longer than the hero's sight, a place of the computer's fog test) is
  refused by ADV-MOV-008, so the walk takes it as a step it cannot pay (`AI-STUB-24`); (b) **new**:
  the engine tests a flyer's guard at each move's end (ADV-MON-006), and a computer's walk ends a
  move at each place, where the original's flyer meets a guard only at its walk's last step or its
  destination (`after_step_guard_check` 0x480090 at 0x480122..0x4801F2; `AI-STUB-24`); (c) row 4,
  the Dimension Door: the walk casts the human's, which takes 300 points (200 at Expert,
  ADV-SPL-007), where `ai_walk_dimension_door` 0x430AB0 relocates for none (`AI-STUB-25`). Also
  for your information: the computer's visit costs one movement point (`hero_visit_here` 0x4ACCA0)
  where the engine's costs none; the policy keeps that point itself (CPU-WLK-011), so nothing is
  needed unless a rule of yours reads a hero's points left after a visit.
- 2026-11-27 (the map-client lane, E24 M5 T4c, `map-client/e24-m5-t4c`; **for your planning,
  nothing blocks**): the facts audit of play (E24 design §5.29) takes every fact an event carries
  from the record (the Tomb's morale, a Cartographer's tiles, the prices paid, the slots joined,
  the observatories' `TilesRevealed`) and asks the rest. Yours: **MCL-Q61** (a hero's own name and
  custom portrait in the state from the import, as a town's), **MCL-Q62** (a map text in its
  event or offer: Pandora's Box, signs, bottles, map, timed and town events, guarded messages,
  Seer's texts), **MCL-Q63** (a monster's offer naming the stack offered), **MCL-Q65** (a hero's
  derived primary skills, morale and luck as its window shows them), **MCL-Q69** (the slot a join
  fills: `CreaturesJoined` comes with no `StackChanged`). Each recommends (a).
- 2026-11-26 (the map-client lane, E24 M5 T4b, `map-client/e24-m5-t4b`; **for your planning,
  nothing blocks**): play now answers a visit's questions and level-ups and Space's revisit
  through the engine, and some facts a box needs are still the client's (**MCL-Q59**, facts
  first). From the engine's side: a visit that changes only a once-per-hero mark tells nothing
  (a visited Learning Stone, by a walk or by `Revisit`: the original's box says it was visited;
  `SRV-STUB-4`), an object's own text (Pandora's Box's, an event's, a sign's) is in no event
  (the client reads the map file), and where an added artifact lands is not told (`SRV-STUB-7`).
  Each a candidate event or field when you next touch the visits; MCL-Q59 recommends it.

- 2026-11-26 (the map-client lane, E24 M5 T3b, `map-client/e24-m5-t3b`; **a fact the view lacks,
  MCL-Q58, nothing blocks**): the hot seat sets each human's view up again at its turn from a
  snapshot of its `GameObservation`, and `MapHero` names no facing (the original's hero +0x47),
  so the client draws a hero as its own window last drew it, else facing right. Asked: the
  engine keeps each hero's facing and the view shows it where it shows the hero
  (`MapHero::facing`; its moves set it as the original's steps do). Recommended in MCL-Q58 (a).
- 2026-11-25 (the town lane, E09 T53, `town/e09-t53`, docs only; **for your planning, nothing to
  build now**): increment 6, the town's trades, is designed (design note `docs/epics/E09-design.md`
  Part H; drafts `docs/lanes/town/adr-drafts/*-increment-6.md`, accepted at `TWN-Q37`). Planned
  `cross-lane` in your paths, each with the user's consent at its task: **T57** the artifact
  pool's marks kept in `AdventureState` after the build (ADV-OBJ-006) and the Artifact Merchants'
  stock beside them (the adventure state hash; the town lane's code in `src/town*`), every golden
  replay re-recorded; **T58a** your market decision with a town as its place (`MarketVisit`'s
  place, its hero optional; `markets.rs`' checks on a resolved window, the map's markets byte for
  byte), the decision's hash, `MarketOpened`'s place, the word `town market`; **T58b**
  `MarketAnswer::SellArtifact` and `MarketParams::artifact_sale` (ADV-MKT-002), `MarketOffers`'
  sale places, `answer market sell-artifact`; **T59a** the town's boat through `launch` at the
  town's spot (ADV-SHY-003's rule); **T59b** `UniversityVisit`'s place (GAM-DEC-006) and
  `UniversityOpened`'s, the words `town machine`, `town boat`, `town university`, `town transform`.
  The month's draw is the towns' stream's at the month's start's end (GAM-CAL-002). Whichever
  merges first takes each number; the second rebases and bumps again.

- 2026-11-24 (the AI lane, E31 T1b, `ai/e31-t1b`, docs only; **for your decision and your
  planning, nothing to build now**): the original's computer player's rules on the map (survey
  `docs/rules/surveys/E31-computer-player.md` §3.6; E31 decision 2: you decide whether the engine
  copies each, keyed on `human`; the policy plans as a human until then). Row 3: a marked tile's
  boat bought from afar at a map Shipyard without its visit (`ai_boat_create` 0x430F80); your
  `BuildBoat` already does it at an own or an ally's Shipyard (ADV-SHY-003), so only another
  player's or an unowned Shipyard is left to compare. Row 4: Dimension Door applied without
  movement points (`ai_walk_dimension_door` 0x430AB0; the human's cast takes 300, 200 at Expert).
  Row 5 (with the town lane): the Castle Gate's jump made even when the gate's purchase fails, and
  from an ally's gateless Inferno the walk buys the gate there (§5.5 #59). Row 6: a placed computer
  hero's patrol radius (the map's field: please keep it in the state; the policy honours it).
  Row 7 (with the town lane): the Black Market's artifact at trunc(cost / rate), one unit under
  the human's rounding in 61 % of costs. Rows 1 and 8 (the quick battle, the defender's split) are
  the battle lane's with your trigger. Outside the computer's code (§5.3, the wiki's AI Behavior
  page): an explorer-type computer hero gets 50 more movement points a day; no rule or reading yet.
  Row 9 (§5.3; not in §3.6's table): the pathfinder's fog
  test lets a computer step one tile into the unexplored while it owns a town and ignores the fog
  while it owns none (`pathfinder_fog_test` 0x4B25D4); ADV-MOV-008 holds every player to the
  human's rule, so until you decide the policy plans and walks on explored tiles only. Also: at a meeting of two heroes of one team the visitor
  moves both heroes' troops and artifacts, an ally's included (`visit_hero` 0x4A2800): please check
  your meeting command; the map loader's two crashes (§5.5 #54: a 49th Seer's Hut divides by zero;
  #60: a creature quest's counts read without a length test) for your reader's refusals. What the
  port will ask of your API (the pathfinder's query with the walk's marks as an overlay, the
  objects' contents read as the original does, the computer facts of ADV-STUB-8 and -9):
  `docs/epics/E31-design.md` §3, at E31's increments 2 and 4.

- 2026-11-24 (the map-client lane, E24 M5 T0, `map-client/e24-m5-t0`, docs only; **for your
  planning: facts the client needs from the engine**): the user's rule at E24 M5 T0 (MCL-Q54):
  **the engine and the server are the only authority for a client**; reading a game's facts
  from files at run time is phased out (facts first; the map's pictures later, by an ADR, so that
  a server's generated map reveals its contents only as discovered). E24 M5 (hot seat, in-process)
  reads no rules table and no map text in play, so it needs, each built plainly in the client
  meanwhile: (1) **MCL-Q53 (a)**: a hero coming into another player's sight told with its owner,
  type and boat (**built** 2026-12-04 by E24 M5 T11b, `cross-lane`: `AdventureEventKind::HeroSighted`,
  `move_town_hero` given the details store; nothing left to act on); (2) **MCL-Q54
  (a)**: a Pandora's Box's reward record as the original shows it (the parts the hero does not
  get, the creatures' order between those that joined and those without room, an empty Box,
  ADVEVENT 15); (3) **MCL-Q55 (a)**: a flagged mine's production (the new owner's view, then the
  server lane's wire lifting `SRV-STUB-10`); (4) the map's texts a visit shows (a sign's, an
  event's, a Box's, a Seer's) as the events' own; M5 T4 lists any further gap here. Also for M5:
  the step that changes a loaded game's humans (the client lane's note of 2026-11-21) lets M5
  start a game from Load.

- 2026-11-23 (the map-client lane, E24 M4 T6, `map-client/e24-m4-t6`; **for your planning,
  nothing to do now**): three facts a player's record lacks that the map viewer would show, each a
  question there with the gap built plainly meanwhile: (1) **MCL-Q53**, a hero coming into sight
  arrives as `HeroStepped { from: None }` without owner, type or boat (**built** 2026-12-04 by E24
  M5 T11b: `HeroSighted`, `SRV-STUB-3` lifted); (2)
  **MCL-Q55**, a flagged mine's production (`SRV-STUB-10`): the viewer captions the mine's box with
  the original's income; (3) **MCL-STUB-4**, the seven days without a town (E10): when you build
  them, their warnings (GENRLTXT 7's box, the days left, the banishment) as events in the record,
  so the viewer shows them; until then a record shows none.

- 2026-11-21 (the map-client lane, E24 M4 T5b2, MCL-Q48; **for a later task, nothing blocks**):
  a record does not tell a flagged mine's resource, so the map viewer cannot show an abandoned
  mine's MINEEVNT box after its guards' battle as the original does (its record by the resource
  the import drew). Recommended: `ObjectFlagged` (or the mine's view) carries the resource; the
  server lane's wire follows (`docs/OPEN-QUESTIONS.md`, MCL-Q48).

- 2026-11-21 (the client lane, E27 M4 T6, `client/e27-m4-t6`; **for your planning; nothing
  blocks**): M4's review of the client's saves (E27 decision 78) asks four things of yours.
  (1) A `Replay` function that applies a replay's commands and returns the state
  (`h3_sim::adventure::Replay`, with `verify`'s checks in its order): the client's load
  (`h3-battle-client`'s `save::load`) copies `verify`'s loop today and would call it instead.
  (2) `ReplayError::Incompatible` for the players' choices and the map prints "replay header
  mismatch", though neither is a header field (`replay.rs` ~278): a wording of their own.
  (3) Two comments in `h3-files`' `adventure/mod.rs` (~950, ~1001) still say "format v4".
  (4) CLT-Q160 (a) and CLT-Q170 (a): after a hot-seat load the names decide who is human (fewer
  names: the saved humans past them play on as computers; more: a name takes a computer's colour;
  a hot-seat save loaded from Load Game single: the loaded game's current player alone), so E24
  M5's play needs an engine step that changes a loaded game's human flags (a command or a setup
  step; the map-client lane told). Informational: the user wants the saves reworked later to be
  independent of the engine's version (CLT-Q173); today a save is your replay, refused under
  other rules or hash versions.

- 2026-11-21 (the map client lane, E24 M4 T4c2, `map-client/e24-m4-t4c2`; **MCL-Q46, for your
  planning; the user's answer first**): another player's hero that takes a pile or an artifact
  from beside without a step (it stands next to it already) leaves in the viewer's record only the
  command's `ObjectRemoved` (type and anchor), so the viewer cannot select that hero, centre the
  view on it and turn it to the object as the original does (E24 design §5.18, `game-ai-boat`'s day
  3). Recommended: the visit told to the viewers who see it with its hero (the hero in
  `ObjectRemoved`, or an event of the visit). Meanwhile the viewer takes the object off as the
  next turn starts.

- 2026-11-20 (the map client lane, E24 M4 T4c, `map-client/e24-m4-t4c`; **MCL-Q43 and MCL-Q44,
  for your planning; the user's answers first**): another player's turn played from a viewer's
  record (E24 design §5.16). (1) MCL-Q43: the record holds no other player's heroes' points, which
  the original's kind 5 hourglass shows every player (1 000 plus the computer's heroes' maximum
  points, the points left at each step); recommended: the two numbers told to every viewer (with
  the server lane). (2) MCL-Q44: a step seen by one end only comes with the other end none
  (ADR-0016 point 6), where the original draws the hero stepping from or into the fog;
  recommended: both tiles of a step the viewer sees by either end.

- 2026-11-20 (the map client lane, E24 M4 T4b1, `map-client/e24-m4-t4b1`; **MCL-Q41 and MCL-Q42,
  for your planning; the user's answers first**): a record's visits played (E24 design §5.14).
  (1) MCL-Q41: `ChoiceOpened` and `OfferOpened` carry no view, so a chest's choice box cannot show
  both parts before the answer (the server lane's SRV-STUB-5 too); recommended: the events carry
  what the observation's `Decision` holds. (2) MCL-Q42: a once-per-hero object's visit the hero's
  mark refuses (the Learning Stone, the Star Axis: `revisit` gives an empty event list) tells
  nothing, where a Temple's gives `NothingGained { why: Visited }`; recommended: the same event
  for the marks' objects.

- 2026-11-19 (the map client lane, E24 M4 T4a1, `map-client/e24-m4-t4a`; **MCL-Q39 and MCL-Q40,
  for your planning; the user's answers first**): a record's walk (E24 design §5.12) tells the
  points left once, after the walk (`MovementChanged`), but the original's bar falls at each
  step's end (`hero_move_step` 0x4805E0 takes the step's price after its animation, 0x481182):
  recommended (MCL-Q39 (a)) the points left with each `HeroStepped` (or a `MovementChanged`
  after each step). A normal week's and month's message names it (ArrayTxt 133, 130), a draw of
  the original's game the engine does not make (`WeekStarted`, `MonthStarted`: `Normal` only):
  recommended (MCL-Q40 (a)) the name's index drawn with the kind (on a stream of its own, so the
  golden replays' other draws stay) and told. Also seen: the original banishes a player who has
  held no town for seven days (the scripted game `game-week`'s first take: Blue, with a hero and
  no town, banished on day 8, then Red's victory), a rule of E10's victory and loss; the
  scripted games give every player a town meanwhile. Nothing to build before the user answers.

- 2026-11-19 (the town lane, E09 T41, `town/e09-t41`, docs only; **the town's services renumbered,
  and two of your rules a town batch played; nothing to build**): (1) at T41 (`TWN-Q30`, E09
  decision 162) the user made E09's increment 5 **the mage guild alone**; the services are
  **increment 6** (the town's Marketplace, Artifact Merchants and Freelancer's Guild on your
  market of increment 14, the Blacksmith, the town's Shipyard and the rest) and travel and the
  Grail increment 7. Where your docs and ADR-0016's Consequences say "E09 increment 5" for the
  Marketplace or the artifact sale (screen 3), read increment 6; nothing of yours waits on it.
  (2) Batch TWN-4 (survey `docs/rules/surveys/E09-tavern.md` §14, both runs) played two rules of
  your catalogs as they read: **GAM-BAT-003** (rows TWN-4-3 and TWN-4-4: a retreating, a
  surrendering and a beaten hero each left the map, its owner none) and **ADV-VIS-008** (row
  TWN-4-7: the Den of Thieves' visit showed the guild at everything, its message ADVEVENT 142).
  Both stay `implemented`; marking them `verified` with the observation is yours if you agree.

- 2026-11-19 (the map client lane, E24 M4 T3b2, `map-client/e24-m4-t3b2`; **MCL-Q37, for your
  planning; the user's answer first**): a record's hover (E24 design §5.11) lacks the cursor's
  facts the view does not hold: the selected hero's costs over several days (the cursor's day
  groups; `legal_moves` answers today's), the tiles a monster guards (ADV-MON-006: the reach knows
  them), whether another team's town or map garrison holds an army at the viewer's level 0
  (TWN-VEW-002 shows nothing), and a visited creature bank's guards (the view shows a mine's
  only). Recommended (MCL-Q37 (a)): the view (or a `Moves` answer extended to days and attacks)
  carries them, the server lane's record keeps them. Also seen: the views show no Seer's Hut,
  Quest Guard or Obelisk yet (their hint is their name). Nothing to build before the user answers
  MCL-Q37.

- 2026-11-19 (the map client lane, E24 M4 T3b1, `map-client/e24-m4-t3b1`; **MCL-Q36, for your
  planning; the user's answer first**): a whole game's record shows the panels of the original's
  adventure screen (E24 design §5.10), and two facts of a viewer's own hero are not in the view:
  its morale and luck as the status window shows them (`H3Hero::GetMoraleBonus` 0x4E39B0,
  `GetLuckBonus` 0x4E36C0: its skills, artifacts, specialty and army's alignments, outside battle;
  today derived only into a battle, `h3_heroes::derive_battle_hero`) and whether it can still move
  today (`hero_can_move` 0x4E5F30: its points against the cheapest step from its tile). The map
  client lane recommends (MCL-Q36 (a)) that the engine derives them once for the adventure (an
  `h3-heroes` or `h3-game` reader the server lane's view then carries on `OwnMapHero`); the client
  copies no rule meanwhile (it draws 0, 0 and "has points"). Nothing to build before the user
  answers MCL-Q36.

- 2026-11-19 (the map client lane, E24 M4 T3a, `map-client/e24-m4-t3a`; **your inbox's entry of
  2026-10-31 from this lane (moved to `QUEUE-ARCHIVE.md` 2026-12-05, F1), answered in part**): (1) **the object identity is withdrawn** (the
  user, 2026-11-19): the map viewer finds each object of a view in the map's file by its type and
  anchor (the server lane's note of 2026-11-12: a view's objects come in tile order without an
  index), a random one by its anchor among the file's random objects (a random dwelling's moved
  anchor allowed), a town by its `TownId`; an object added in play (a creature month's monster)
  is drawn after the file's, its order checked against the original's at E24 M4 T4. Nothing to
  build for it. (2) **Still asked: a random artifact's drawn artifact** (classes 65 to 69):
  `ObjectView` names no artifact, so the viewer cannot draw the picture the original draws
  (`ava%04d.def` of its id, E24 design §2.7; MCL-Q3: the client the artifact's own). Its picture
  shows it to every viewer that sees the object, so the view could carry it as it carries a
  random resource's drawn pile type (an artifact's id, or a type per artifact): your call. Until
  then the viewer draws a random artifact as its random template's own picture (`MCL-STUB` to
  come with T3a). The random resources (the pile's type), monsters (`MonsterView::creature`),
  dwellings (your T94a) and towns (the town's view) are covered. (3) **MCL-Q21 (b)** stays asked:
  tell this lane which of the cases you refuse at the import (the viewer's load refuses what the
  import refuses, from T3a on). (4) **A random dwelling's drawn picture** needs its class and
  subclass (17 or 20 and the original's subclass, design §2.9): the view gives the drawn
  dwelling's type, and the table from (class, subclass) to type is `h3_map::import::codes`'
  (crate-private). A public lookup the other way (a type's key to the original's class and
  subclass, `h3_map`) would serve; or say which you prefer. For E24 M4 T3b (`MCL-STUB-1`).

- 2026-11-12 (the client lane, E17 M7 T4, at E17's closure; **the harness check's growth, yours
  to take when a batch needs it**, placed by the user): the harness's own check
  (`clients/capture/checks/harness-check.toml`, its recipe `capture/batches/harness-check.toml`)
  can gain what your tools placed since E08 T22a1: a monster's offers (join, join for gold, flee:
  `[encounter.opponent]`'s `disposition`, `flees`), a guarded pile's question (`[[map.pile]]`'s
  `guards`, `question`) and a walk on level 1 (`[map.underground]`); H1 checked those only on a
  local map, H2 the underground on the shipped `Arrogance`. The client lane's notes:
  `docs/lanes/client/NOTES.md`, "The adventure lane's harness".

- 2026-11-09 (the server lane, E16 M5 T3c2, SRV-Q26 and SRV-Q27; **the user's decisions**, for
  the whole game on the wire): **the fold's gaps are the stubs `SRV-STUB-1` to `-11`**
  (`docs/stubs.toml`; `-12` and `-13` are the town lane's). The server lane's fold
  (`h3-protocol`'s `wire/game/fold.rs`) keeps a viewer's view current by its projected events; its
  gate (`tests/game_fold.rs`, the 55 golden replays) asserts it equals `observe` after every
  command for every viewer but for the parts a stub names. The SRV-Q26 note (moved to `QUEUE-ARCHIVE.md` 2026-12-05, F1): its (1) is
  `SRV-STUB-1` (the query; landed 2026-11-11, `h3_game::reveal`, the server lane's T5c lifts the
  stub), ~~(2) `-2`~~ (lifted 2026-11-11: `MovementChanged`, protocol v42), (3) `-3` (its heroes; in the golden replays objects and boats
  appear with a reveal only), (4) `-4`. Beyond it (SRV-Q27 (2): what the rules derive):
  `-4` also what any visit tells (`AdventureObservation::known`, ADV-VIS-006, and
  `OwnHeroView::marks`: no event carries them); `-5` the views of an offer, a choice, a University
  and a hire dialog (their `…Opened` events open them without their view, nor tell a University's
  slots or a hire's counts after a purchase); `-6` the spell points a new day restores (no
  `SetSpellPoints` at the day's start); `-7` an added artifact's place (`HeroChange::AddArtifact`:
  a pickup, a reward, a battle's spoils); `-8` `GameEvent::LevelGained`'s levels at which Wisdom
  and a school were last offered (as `HeroChange::GainLevel` carries them); `-9` the slot where
  joined, hired or raised creatures land (`CreaturesJoined`, `CreaturesRaised`) and each hero's
  survivors at a battle's end (`BattleEnded`); `-10` what an object's new owner's team sees at
  `ObjectFlagged` (a mine's production, a Shipyard's boat tile); `-11` a Cartographer's type at
  `OfferAnswered`. Each lands as an event field or variant, which breaks `h3-protocol`'s build
  until mapped (the global trap: map it in the same `cross-lane` pull request, or ask the server
  lane first); once the fold folds it the gate fails until the stub is lifted from its part, and
  from the registry when no part and no marker names it.

- 2026-11-09 (E08 T104, decision 285; **a performance task**): the gates' pairing
  (`state/channels.rs`' `pair_gates`) is 91.6 % of `build-gates-xl-144`'s build (898.7 M of
  981.3 M Ir for two builds of 8 116 gates, 63 ms each in release; about 17 M comparisons a build,
  about 26 Ir each: the scan visits the paired entries too). The levers: a compacted list of the
  unpaired entries per level (half the scan, no `is_some` test) or design §18's row-band search;
  both must keep the original's walk order and first-on-tie. Harmless on the shipped maps (a few
  dozen gates a map). Measure with `homm3-bench-regression`; re-baseline the workload down.

- 2026-11-06 (the town lane, E09 T8c2, `town/e09-t8c2`, `cross-lane` with the user's consent;
  **for when E08 places Visions**): new `h3_heroes::power` (HER-ADV-001 amended: the effective
  Power beside `attack_defense`); the 47 adventure replays' `town_ruleset_hash` line moved (town
  part v3), nothing else. A Rogue's Visions for the towns is town part data (`TownParams::
  visions_factor`, `visions_min_radius`, `visions_creatures`; the packs' `[town_visions]`, the AB
  pack's Rogue; E09 decision 31). The original's same test (`hero_visions_level` 0x4E5DE0: the
  day's cast, or expert with a Rogue; `hero_visions_reach` 0x4E5E10) also feeds the hero, garrison
  and monster popups (`hero_popup` 0x416590, `garrison_popup` 0x416F80, `monster_popup` 0x417150,
  inferred in `docs/exe/map.toml`): when you place Visions or the Rogue's effect on those views,
  read the same parameters, or move them to the spell's record and the core with us (a town part
  version to bump).

- 2026-11-03 (E08 T87, decision 230; **a performance task**): the month's walk's tile test
  from the static map's flags, without a lookup of the events per tile (increment 9's design
  note §19): `month-start-xl-144` costs 12.7 M Ir a creature month's start, mostly the walk
  (`E08-log.md` T86b2). Measure against `master` (`homm3-bench-regression`).

- 2026-10-23 (T42, measured; for a performance task): **a flyer's or water walker's reach costs
  about 1.9 times a walker's query** on the XL map (`reach-lifted-xl-144`: 279 k Ir a query
  against `reach-xl-144`'s 148 k on the same games), and random play on the duel with one of each
  costs 56 % more a step (`random-play-duel-36`): `Reach::search_layered`'s second layer is the
  lever (`crates/h3-adventure/src/reach.rs`). E08 T75a: on the sea map (`random-play-sea-36`,
  one flyer and one water walker beside a 12-column sea) `Reach::expand_layered` is 52 % of the
  workload's Ir, the boats' search 4 %. E08 T75b: a boat's query on the open sea costs about
  2.29 M Ir (`reach-sea-xl-144`), 91 % in `Reach::expand_sail`; 8.7 % is `Search::landed`
  computing the land's day points (`movement::day_points`) at every landing tile, the same for
  all of a query's landings: computing it once a query is an easy cut.

- 2026-10-22 (the battle lane, E23 T4c, `battle/e23-t4c`; **for the neutral seat**, E23 exit criterion 5): the original's battle AI for a side without a hero is complete: `h3_battle_ai::choose(&BattleState, &BattleRuleset, BattleSide, &mut Rng) -> Command` (shots, melee, moves, waits, defends, the creature casts), pure, deterministic, its draws from the stream given, its choice validated (Defend if refused). The neutral seat (decision 27, your random stand-in) can call it for a monster battle's unowned side; `POLICY_VERSION` 9. A side with a hero (a computer player's) casts nothing and never retreats until E23 T5 and T6 (BAT-STUB-5).

- 2026-10-22 (ADV-Q20, decision 75; restated at ADV-Q21, decision 78, in ADR-0016's draft point 4; for the increment that revisits flying): **A-13's trade-off.** Flying stays on explored tiles (A-13 fixed for now, provisional), so wide obstacle ranges with unexplored tiles beyond them stop a flyer; the user: "probably fix, but gameplay impacts have to be considered (wide obstacle ranges become impassable); perhaps deserves a compromise, like allowing to route to the closest unexplored, but free hex; TBD later anyway". Decide the compromise, what it tells the player of the hidden tiles, and `ADV-QUIRK-15`'s class (built by T41: the unexplored tile's row of `AdventureState::passage`, `crates/h3-adventure/src/state/passage.rs`). ~~**A-14's gap**~~ (closed by T38: the tile bit +0xC 0x40 means "no object blocks the tile", not the coast, so `hero_flight_tile_test` passes on every free land tile and a flyer visits as a walker). ~~**D-23**: Cursed Ground's movement effect is built only if batch E5's row E5-6 confirms it.~~ (E5-6 confirmed it for both grounds, T38: built by T40.)
  *(E08 T117: a flight passes over a garrison's entrance, its own team's or another's, as over any entered object's tile, ADV-MOV-009, ADV-GAR-004; batch E12 flew over none: the same increment checks it.)*

- 2026-10-20 (T24a2b1, survey §6; for the increments that build them): **levels at load beyond placed heroes.** 61 prisoners in 28 shipped maps have a custom experience (levels 3 to 15, two at 42 in `Pandora's Box `) and 18 random heroes carry one: their levels at load come with prisons and random heroes (the wiki's "fictitious level-ups" of a prisoner, §5). `Marshland Menace` gives 15 hero types a map-wide experience of 2 000 that only its taverns reach (E09); a hired hero type may start with a skill its map bans (19 SoD maps ban skills; D-18), where the original's handling of such a skill was not read.

- 2026-10-20 (T22b, E3-9's reading; for E10's computer players or the formation command: increment 6 since decision 90, T44a's survey point 4): the battle places an army in the tight formation only for a human player's side (`battle_war_machine_stacks` 0x463679, the side's +0x54A4): a computer player's hero always fights loose, whatever its formation. The engine has no computer player and keeps the map's formation (`ADV-QUIRK-8`); decide then whether a computer player's side fights loose (a rule or a quirk; the battle lane's inbox has the tables).

Archive of the lane's finished and informational entries: `QUEUE-ARCHIVE.md` (grep it for an id or a task a doc cites). Keep this file to what is open: a done task leaves it, a notice nobody has to act on goes to the archive at once (`docs/08-work-process.md`, "Keeping the start-of-session reading small").
