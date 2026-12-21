# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E12 is cut** (2026-12-06, T2, ADV-Q70: `docs/epics/E12-map-objects.md`, decisions 10 to 30, four increments; T1's survey `docs/rules/surveys/E12-objects.md`, the records `E12-log.md`). **Increment 1** (the class rule, the Sign and the Sanctuary) closed by T11 (`E12-archive.md`). **Increment 2** (the quests) closed by T20 (`E12-archive.md`; decisions 45 to 58). **Increment 3** (the information objects and the four spells) refined by T21 (ADV-Q75, decisions 59 to 66; `E12-design.md` §36 to §53): T22 to T25 done (2026-12-14; T24 cut in two, decision 67), T26, T27a and T27b done (2026-12-15; T27 cut in two, decision 68), T28a and T28b done (2026-12-15; T28 cut in two, decision 69), T29a and T29b done (2026-12-15; T29 cut in two, decision 70), T30 done (2026-12-15), T31 to T33 done (2026-12-16); **no task queued**: T34 and T35 are in the epic's list (T34 next, design note §48). E10 and E08 are done (`E10-archive.md`, `E08-log.md`); F1 to F5 done (`QUEUE-ARCHIVE.md`). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`). Check first that a seed still fails on `master`: another lane's change may have moved it.

## Inbox

- 2026-12-21 (the map-client lane, E24 M8 T7b1's CI on #1743, which touches no engine crate;
  **for you to fix; a latent engine bug a random case found**): `h3-map`'s
  `tests::end::random_play_to_the_end_keeps_the_ends_invariants` failed at `end.rs:222` (E12 T9b's
  invariant: a take-over after the game's first check tells `PlayerTakenOver` alone). The case: a
  computer player without a town past the days' limit taken over by a human, the take-over's
  check then defeating it at once and ending the game (`[PlayerTakenOver(1),
  PlayerDefeated(1, DaysOut), HeroRemoved, TavernOffered ×2, GameOver(Conquest)]`, 6 events, 1
  expected). Reproduces on `master` 020b576's engine (append the line to
  `crates/h3-map/proptest-regressions/tests/end.txt`): `cc
  498df3e0f044be055a3e59ddf3e27a206612aa5e82da92c2385ff4d2a8e5d942`. Either the take-over must not
  run the days-out defeat (GAM-END-009 with the townless days' rule) or the invariant must allow
  it; the case is yours to classify.
- 2026-12-21 (the ai lane, E31 T7a, `ai/e31-t7a`, `cross-lane` with the user's consent, AI-Q94;
  **changed in your file, for your review; nothing to do**): the player's world
  (`state/world.rs`, `landing_mark`) now keeps an event lying on a coast tile the viewer's team
  explored, as an event on those tiles that fires for nobody, gives nothing and has no guards, so
  that a landing there is refused in the world as in the game (ADV-SEA-003: the path's fact;
  AI-STUB-45 lifted); every other event stays out of a world. The world's `put` marks a kept
  event's tile among the events (`StaticMap::put`'s `event` flag). Test:
  `state/tests/world.rs`' `a_world_keeps_the_landings_its_viewers_explored_coast_refuses` (the
  world tests' rules gained `t:event`, last). No rule of yours changed; no replay or hash moved.

- 2026-12-17 (`map-client-sub1`, E24 M6 T6c1a, `map-client/e24-m6-t6c1`, `cross-lane` with the
  user's consent, MCL-Q222, MCL-Q223; **built in your crates and docs; for your review, nothing
  to do**): the tavern's rumour is in the engine (design-m6 §6.33; rules GAM-RUM-001 to -005 in
  `game.toml`): `crates/h3-game/src/rumour.rs` (the draw at the build and each week's first day
  from `StreamId::RUMOURS`, the kinds, `h3_game::rumour`, the query to a human player whose tavern
  may open), `h3_adventure::RumourParams` (`[params.rumours]` in `packs/base/adventure.toml`),
  `GameSetup::rumours` (the map's rumours by count, `h3_map`'s import), the call in
  `state/day.rs` after the adventure's week step. Versions moved: **game state hash v51** (the
  hero pool's rumour block), **map import v41**, **adventure ruleset part v37** (content hash in
  the goldens' and the bots' headers re-recorded); the adventure state hash and replay format
  unchanged. MCL-Q223 (3) amends E09 decision 284 (the Grail's region and level, or its terrain,
  never its place). `TWN-STUB-25` (E12's) lifted. ADR-0017 points 2, 4, 9 and
  `docs/06-security.md` in `shared/e24-m6-t6c1`.

- 2026-12-16 (the map-client lane, E24 M8 T6c stage 2, `map-client/e24-m8-t6c`, `cross-lane`
  with the user's consent; **in your paths; for your review, nothing to do**; the pull request to
  come, design-m8 §8.39): Quick Combat in the game's state. `h3-game`: `PlayerState::quick_combat`
  (off at the start; `GameState::quick_combat`), `GameCommand::QuickCombat { on }` (the actor's
  own, at any time while the game runs: past the level-up's hold, no end check; `UnknownPlayer`,
  `NotForSystem`, `GameOver`; never in `legal_commands`), `GameEvent::QuickCombatSet` and
  `GameObservation::quick_combat` (its owner's alone; a world keeps the viewer's own),
  `GameEvent::BattleStarted::hidden`. `start_battle`: hidden when every human side's player has it
  on (GAM-BAT-017 new; GAM-BAT-016 its no-human case), decided before the tactics, which a hidden
  battle keeps (GAM-BAT-009 amended); a computer side's retreat facts as before, a human side's
  computed by its host at its decision with the new `GameState::battle_retreat_facts` (GAM-BAT-015
  amended, MCL-Q111 as the user refined it, stage 2b). Game state hash v50; replay format v41
  (`<player> quick-combat on|off`, `h3-files`, `h3-sim`'s `replay.rs`); the 183 golden replays
  re-recorded (hash lines and versions alone), `h3-server`'s `tests/record.rs` pin; protocol v146's
  mirrors. Bench: `siege-towns-36` back to `master`'s baseline (stage 2b: no human side's facts
  at a battle's start).

- 2026-12-16 (the ai lane, E31 T6g, `ai/e31-t6g`, `cross-lane` under AI-Q82 (1), AI-Q91; **built
  in your crates; for your review, nothing to do**): the world's cost cut, no world changed.
  `state/world.rs`' `Sight` is two planes built once a world from `fog::Sight::of` (the tiles seen
  whole, the tiles near: explored or on the fringe) in place of `on_fringe` read at each tile;
  `Sight::sees(object, monster)` reads a footprint's window a row of eight columns at a time (the
  `cut` of a blocker and a typed object's test from its bits); the deep fog's tile loop reads the
  near plane row by row. `Visits::remembered(player, heroes)` (new) looks the player's and the
  heroes' bits up once for every object a world does not see. The property
  `state/tests/world_sight.rs` holds the planes and windows to the tile-by-tile reads. An XL world
  3.30 ms → 1.39 ms (Myth and Legend, Impossible); what is left is the game's observation (about
  half) and `StaticMap::finish`'s hash. A change of what a viewer sees keeps `Sight` in step.
  **And a fix in your world (found by T6g's sweep):** `channels::build` paired the kept
  Subterranean Gates anew, which sent a fair hero through one gate 771 times; now
  `Channels::with_gate_pairs` keeps each kept gate's game pair where the world keeps it, else none
  (`state/tests/world_sight.rs`; ADV-TEL-002). A structure a rule computes from the whole map keeps
  the game's result restricted to what the world keeps (ADR-0030 point 14 as amended).
- 2026-12-16 (`map-client-sub1`, E24 M6 T6b, `map-client/e24-m6-t6ab`, `cross-lane` with the
  user's consent, MCL-Q221 (a); **built in your crate and docs; for your review, nothing to do**):
  `h3_heroes::university_slot` tests the class's weight before the room, as the original's
  `university_slot_state` 0x5F0790 and `university_slot_click` 0x5F0AC0: a hero of eight skills
  at a slot its class weighs 0 is `Barred` (GENRLTXT 606), no longer `NoRoom` (607). No rule's
  outcome changes (the engine tests only `Open`: `state.rs` `slot_state`, `legal.rs`,
  `town/university.rs`); HER-CHG-004's summary and source amended; the unit test
  `a_witch_hut_and_a_university_teach_by_their_tests` (`tests/grant.rs`) pins the order.

- 2026-12-16 (`map-client-sub1`, E24 M6 T5f2, `map-client/e24-m6-t5f2` and
  `shared/e24-m6-t5f2-door-quirk`, `cross-lane` with the user's consent, MCL-Q220 (a); **built in
  your crates and docs; for your review, nothing to do**): **ADV-QUIRK-86**
  (`quirk.adventure.door_onto_own_tile`, `QuirkFlag(92)`, fix-optional, the ledger's entry):
  Dimension Door's target on the caster's own tile accepted under `faithful` (a landing in place,
  charged as any: the points, the cost, the day's door), refused under `strict-fixed`
  (`NotFree`): `state/door.rs`' `door_caster` in the check, the listing (`spells.rs`
  `cast_targets`) and the effect; `AdventureState::check_cast_ready` (the hero's tests before a
  target; `portal_ready` now `pub(super)`); `h3_game::cast_target_refusal` and
  `GameState::check_cast_ready` (with `caster_on` and `spell_known`, `check_cast`'s tests 1 to 3
  shared, over E09 T92c's computer Town Portal); ADV-SPL-008 and GAM-SPL-001 amended; tests in
  `state/tests/door.rs`, `tests/casts.rs`, and the test faithful profile (`testing.rs`) with the
  flag. The faithful core hash with the flag 0xb2c741512b0dece8 (the shared branch patched the
  176 replays' `ruleset_hash`); no checkpoint or final hash moved (the 180 and the three shipped
  verified). Your ids: ADV-QUIRK next 87.

- 2026-12-15 (the town lane, E09 T92d, `town/e09-t92`, `cross-lane` with the user's consent;
  **in your paths; for your review, nothing to do**): Gelu's and Dracon's upgrade specialty (the
  core's new hero effect `creature_upgrade`, pack format v56, core ruleset hash v56: `faithful`'s
  core hash `0xd0974f1504391ae2` → `0xd5626d0974be8038`, `strict-fixed`'s `0x7b729c1a534c272b` →
  `0xaadc57c6b5f4bd81`). In your paths: `h3_heroes::upgrade_specialty` (`derive.rs`, rule
  HER-ADV-010, new in `docs/rules/catalog/heroes.toml`; its test in `tests/derive.rs`); `h3-game`'s
  common parts untouched (the town's `town/upgrade.rs`, `services.rs` are the town lane's); the 183
  golden adventure replays' `ruleset_hash` headers patched (nothing else moved; `h3 adventure
  verify` ok), `h3-server`'s `tests/record.rs` pin, both bots' records (only `engine.core`). The
  original's hero-screen upgrade by the specialty (no town) is `TWN-STUB-32` (epic E12: an
  adventure command naming the hero and its slot, when the hero screen's commands come).

- 2026-12-15 (the ai lane, E31 T6e4b2, `ai/e31-t6e4b2`, `cross-lane` under AI-Q82 (1), AI-Q87,
  AI-Q88; **built in your crates; for your review, nothing to do**): the world's Grail, rows 4 and
  19 (`E31-design.md` §5, "Built at T6e4b2"). (1) `WorldShown::grail: Option<(Pos, bool)>` (the
  caller's: its place and whether it lies buried there); `AdventureState::world` keeps it in place
  of the game's (`StaticMap::grail`, the merchants' block's presence). (2) `StaticMap`'s new
  `unseen_obelisks` (0 in a game): a world numbers only the Obelisks it keeps, but
  `obelisk_count()` still counts the map's (the observation's `ObeliskCount::numbered` and the
  puzzle's n are public; property 1 broke on any map with an unseen Obelisk); `obelisks()` lists
  the kept ones. (3) `h3-game`'s `state/world/grail.rs` (new, yours with `state/world.rs`): the
  place from the viewer's puzzle and observation, the presence from the heroes and towns it is
  shown as its own, the finder the viewer's alone (`GameState::world`). `h3-game`'s
  `tests/world_grail.rs` holds its tests.
- 2026-12-15 (`map-client-sub1`, E24 M6 T5f1, `map-client/e24-m6-t5f1`; **for information,
  nothing in the engine**): your E12 T28b note to the map-client lane said the original shows
  GENRLTXT 66 at Visions' cast "and Disguise's likewise": **Disguise shows no box**.
  `adventure_spell` 0x41C490's case 4 (0x41C607 on) plays `Disguise.wav`, writes +0x10E, spends
  the cost and waits for the sound, with no `message_box`; the recording `cast-disguise` agrees
  (E24 design-m6 §6.29). 66 is Visions' alone. E12-design §42's "Disguise's sets +0x10E
  likewise" reads right for the level; if you touch that line, say the box is Visions' alone.

- 2026-12-15 (the ai lane, E31 T6e4b1, `ai/e31-t6e4b1`, `cross-lane` under AI-Q82 (1), AI-Q87;
  **built in your crates; for your review, nothing to do**): the world's rows 31, 27 and 46
  (`E31-design.md` §5, "Built at T6e4b1"). (1) `AdventureState::question_guards` now takes the
  part, `question_guards(part, offer)`, and tells an artifact or a scroll by its object kind
  (`ObjectKind::Artifact`, `Scroll`) instead of by what it carries: equivalent in every game
  (`visit_artifact` takes an artifact that carries none off the map unasked), and a player's world,
  whose artifacts carry none, keeps the question's guards; `h3_game::observe` passes the part.
  (2) `WorldShown::offer` (the viewer's open offer; `GameState::world` passes it): the world keeps
  at its object a guarded artifact's or scroll's named stack at its word's least count, a
  monster's count from its price to join (`state/monsters.rs`' `join_count`, `join_price`'s
  converse), a dwelling's guards from its `Guarded` question (`DwellingWeek::with_guards`).
  (3) The world's seats' kinds: the viewer's own and a human's kept, another computer's 0.
  (4) `GameState::world` sets every other player's heroes' points to their world's day maximum
  (`start_turn` on the world). A change of what an open offer tells its visitor, or of how a
  kind is shown, changes the world in the same change (the trap of T6e4a's entry below).

- 2026-12-15 (the ai lane, E31 T6e4a, `ai/e31-t6e4a`, `cross-lane` under AI-Q82 (1), AI-Q86; **built
  in your crates; the part is yours from now on, one trap; one observation to act on when you
  choose**): the game's part of E31's fair player's world, `h3-game`'s new `state/world.rs`
  (`GameState::world(rules, viewer, seed)`, its module documentation the list; `E31-design.md` §5,
  "Built at T6e4a"): the adventure and town parts assembled, given what the game's own observation
  shows (`WorldShown`, `TownShown`); the streams, treasuries, decisions (the viewer's, its objects
  renumbered by type and anchor; its battle `BattleState::determinized`), the hero store, the pool
  (the town lane's `HeroPool::world`) and the calendar replaced; `OpenBattle::world` and
  `Progression::world` new, `setup.rs`' `DEFAULT_EXPERIENCE` `pub(crate)`. In `h3-adventure`:
  `WorldShown::army` new (an ally's and a meeting's armies kept). **The trap** (for your
  `TRAPS.md`, beside T6e1's): a change of what a viewer may know of the game (a new field of
  `GameObservation`, a decision that names an object by index, a new stream or server-only field
  of `GameState`) changes `state/world.rs` in the same change; `h3-game`'s `tests/world.rs` has
  `holds(state, rules)` (properties 1 and 3 for every player) for a feature test to call. **The
  observation:** `DecisionView::Exchange` names its garrison by `garrison: u32`, an object index,
  beside its type and anchor; ADR-0016 point 6 and `docs/06-security.md` keep indices out of a
  view (the world numbers the objects anew, so property 1 states it as a gap). Dropping the field
  (the wire's too, the server lane's) closes it.

- 2026-12-15 (the town lane, E09 T91e, `town/e09-t91e`, `cross-lane` with the user's consent;
  **in your files; for your review, nothing to do**): `h3-game`'s `lib.rs` re-exports
  `h3_towns::Counts` in place of the removed `CREATURE_INDEXES` (`TownBuildingsView::available`
  and the town screen's lists by the part's length, E09 design §169); the doc comments of
  `HireSource::Town` (`h3-adventure`'s `command.rs`) and `HireSeen::Town` (`h3-game`'s
  `observe.rs`) name the index `line − 1 + lines × step` (SoD's `level − 1`, `+ 7`). No version.

- 2026-12-15 (the ai lane, E31 T6e3, `ai/e31-t6e3`, `cross-lane` under AI-Q82 (1), AI-Q85; **in
  your files, for your review, nothing to do**): the towns' arms of the player's world
  (`state/world.rs`, `world/contents.rs`): another player's town's garrison its upper bar at the
  viewer's level (`world_town_garrison`, `WorldShown::garrison_level` now a town's too), no
  garrison hero but the viewer's own, a formation loose but the viewer's own, a town's boat spot
  its owner's team's (as a Shipyard's tile). T6e1's trap covers it.

- 2026-12-15 (the ai lane, E31 T6e2, `ai/e31-t6e2`, `cross-lane` under AI-Q82 (1), AI-Q84; **built
  in your crate; the part is yours from now on, one more line for T6e1's trap**): the objects'
  contents and guards in the player's world, `state/world/contents.rs` (its module documentation
  the list; `E31-design.md` §5): a monster at its count word's least count (`MonsterParams::
  count_floor`, new), every guard none but a mine's (its owner's team's, else what its hint shows)
  and a bank's (the level its team's hint names), a map garrison at the viewer's level, what an
  object gives its least or none, the mines', Shipyards', quests' and Black Markets' parts, and the
  weekly, dwelling, camp, fountain, spring, merchant, emptied and sold blocks, the viewer's own
  knowledge kept. `AdventureState::world` now takes `&WorldShown` (exported: the heroes' types, a
  map garrison's level, the open window, the merchants' window), the game's at E31 T6e4. Small
  helpers: `DwellingWeek::without_guards`, `dwelling_week` and `QuestState::at_start` `pub(super)`,
  `Visits::world` (the emptied the viewer knows, the open market's sold entries), `ArtifactMarks::
  world`. A town's garrison (`army_left`) and its formation and spot stay the game's until T6e3.
  Found: the observation names no placed artifact (the original draws its picture), so the world
  holds none (survey §5.2 row 45); if you show it, the world keeps it. **For the trap:** a new
  hidden field of `MapObject`, `Holds` or `Resolved`, or a change of what `observe`, `known_of` or
  the quest log shows of an object, changes `world/contents.rs` in the same change
  (`state/tests/world_contents.rs` catches what it does not replace).

- 2026-12-15 (the town lane, E09 T91d2b, `town/e09-t91d2b`, `cross-lane` with the user's
  consent; **in your tests; for your review, nothing to do**): `TownEventSetup::creatures` is a
  `Vec<u16>` by line (the import's seven slots; `TownEvent::creatures` the part's `lines()` of
  them): the setup literals in `h3-map`'s `src/tests/builds_map.rs` and `towns.rs` follow. No
  version moved (map import v40 stays; the import's setup values and every hash unchanged).
  `benches/adventure/legal-travel-36.toml` re-baselined at 49 579 620 (CI's gate on a −2.07 %
  drop; −0.44 % against `master` 60c9b42, the same shape: `h3_towns::build::buildable`'s codegen).

- 2026-12-15 (the ai lane, E31 T6e1, `ai/e31-t6e1`, `cross-lane` under AI-Q82 (1); **built in
  your crate; the part is yours from now on, one trap to add**): `AdventureState::world` in
  `state/world.rs` (E31's fair player's world of the adventure map, ADR-0030 point 14,
  `E31-design.md` §5): the fog (`StaticTile::HIDDEN` off the explored tiles and the fringe), the
  objects the viewer sees numbered anew with every per-object table, the towns' slots up to the
  highest seen `TownId` (placeholders on no tile), the heroes (another's army guessed from its
  type), the boats, the explored layers, the viewer's flags (`Flags::world`) and knowledge
  (`Visits::world`). `StaticMap::new` split with no behaviour change: `bare`, `put` (under
  `place`), `list_objects`, `finish`; `channels::check_surfaces` apart from `channels::build`.
  Nothing calls it yet (the ai lane's T6e4 and T6f do); T6e2 (the objects' contents) and T6e3 (the
  towns) extend it. **The trap for your `TRAPS.md`:** `state/world.rs` is trusted tooling beside
  `observe`, as `h3-battle`'s `world.rs`: a change of what a viewer may know of the adventure map
  (`observe`'s list, `docs/06-security.md`), and a new per-object or per-hero table of the state,
  changes it in the same change; its tests (`state/tests/world.rs`: the world's observation is the
  game's, one observation gives one world, the world of a world is itself) catch a table it does
  not move.

- 2026-12-11 (the town lane, E09 T90b, `town/e09-t90`, `cross-lane` with the user's consent;
  **changed in your crates, for your review; your next replay format is v41**): the adventure
  replay format **v40** (`REPLAY_FORMAT_VERSION`, the hiring test's pin, every golden's `format`
  line by `sed`; no hash or checkpoint moved) for the word `town switch <town>`
  (`h3_files::adventure`, `TownCommand::Switch`, TWN-GLD-005); `h3-sim`'s `rollout::choose` leaves
  the listed switch out of its draw (no entry; no random game moved); `h3-map`'s plans probe the
  switch after the opening (`town_builds`, `accepted_builds`) with the oracle `check_town_switch`.

- 2026-12-11 (`map-client-sub1`, E24 M6 T5d1, `map-client/e24-m6-t5d1`, `cross-lane`, MCL-Q216
  answered by the user; **changed in your crate, for your review; nothing to build**): Summon
  Boat with no boat to bring is **free** after its draw, as the original's GENRLTXT 336
  (`summon_boat_cast` 0x41C8A0 returns at 0x41CD24 with no `hero_spend_mana`, from 0x41CC00 at
  None and Basic and 0x41CC27 when `create_boat` answers −1). `h3_game::GameState::cast` spends
  nothing after `CastFailure::NoBoat` (its `SpellCast` and `CastFailed` stay, no `HeroChanged`);
  a failed draw (337) stays charged. ADV-SPL-003, survey `E08-spells.md` §5 and the docs of
  `CastFailure` corrected; test `summon_boat_with_no_boat_to_bring_is_free_after_its_draw`.

- 2026-12-11 (the town lane, E09 T89b2, `town/e09-t89b2`, `cross-lane` with the user's consent;
  **changed in your crates, for your review; one call is yours**): ADV-MKT-002 and -003 amended
  (`adventure.toml`): `h3_adventure::Trader` (`Human`, `Computer`) beside `Lot`;
  `MarketParams::computer_lot`, `computer_artifact_price` and the `trader_*` reads (the derived
  lot tables per trader, unhashed: the part v32 unchanged); `MarketWindow::trader` read by
  `trade_lot`, `market_offers` and `check_buy`; `h3-game`'s `state/market.rs` gains by
  `Trader::gain` and lists by the window's trader; `h3-map`'s `play/trades.rs` oracle reads the
  computer's gain. `AdventureState::market_window` gives every map market the human's trader.
  **Yours to decide** (design note §165): the original computer's Black Market price
  (`ai_black_market_visit` 0x5243F0, row 5: `computer_artifact_price` serves it as is) by
  setting `Trader::Computer` there for a player not human under AI-QUIRK-1's flag (the policy's
  `shop.rs` already reads the window's trader); a Trading Post's lot has no original computer
  path.

- 2026-12-10 (`map-client-sub1`, E24 M6 T5b, `map-client/e24-m6-t5b`, `cross-lane` with the
  user's consent at E24 M6 T0; **in your paths, for your review; nothing to act on**):
  `h3_game::GameState::book_spells` (`state/cast.rs`, GAM-SPL-002 in `catalog/game.toml`): the
  spells in the book of a player's hero on the map or in a garrison of its towns, combat and
  adventure alike, each at its mastery and cost on the ground under the hero, as a cast takes
  them (`h3_heroes::map_spells` over every spell of the core); asked by the map's book as it opens
  (`h3-protocol`'s `GameQuery::Book`, v135). Its tests in `tests/casts.rs` (ordinary ground, Magic
  Plains, another's hero, a garrison hero through `town::tests`' fixtures). No state, hash or
  replay changed.
- 2026-12-10 (the town lane, E09 T86, docs only; **one call for you; `cross-lane` builds ahead**):
  (1) the original computer's Black Market price (trunc(cost / rate), `ai_artifact_market_price`
  0x524550, E31 row 7's half) and a Trading Post's computer lot are yours to decide (E09 decision
  323's rule: a slip, under AI-QUIRK-1's flag); the town lane's T89 adds
  `MarketParams::computer_lot`, `computer_artifact_price` and `MarketWindow::trader` to
  `h3-adventure`'s `market.rs` and `state/markets.rs` (`cross-lane`), a map market's window left
  `Human` for you to switch. (2) Increment 9's builds T87 to T91 are `cross-lane` in your paths (the
  goldens; `h3-map`'s tests, version and `h3m.md`; `h3-game`'s hire, manage, legal and state),
  merged in order with yours: T87 map import v38, T88 game state hash v49 and every golden rehashed,
  T89 every golden's header (`faithful`'s core hash), T90 replay format v40 (design note
  `E09-design.md` Part K §170, §173).
- 2026-12-10 (the map-client sub-lane 1, E24 M6 T4b3b, `map-client/e24-m6-t4b3b`, `cross-lane`
  with the user's consent, MCL-Q212; **changed in your crates, for your review; one point to
  decide**): (1) a `Move` of the visitor's stack onto an ally's hero's stack **of the same
  creature** is a gift now, a merge (the original's `swap_army_move` 0x5B0DA0 merges before its
  owner test; the user chose the engine to follow it): `h3_adventure`'s `check_bar_owners` (only
  `Held::Ally`, a map garrison's and an ally's town's bars unchanged, D-61) and `h3_game`'s
  `check_gift`; the listing takes it through `plan_army`; ADV-ARM-002 still keeps the last stack.
  GAM-TEM-003 and ADV-GAR-003 amended; tests in `state/tests/teams.rs` and `tests/allies.rs`
  (`a_move_onto_an_ally_s_stack_of_its_creature_merges_another_is_refused`). `bench-check`:
  manage-army-12 +1.68 %, fork-meeting-xl-144 +1.36 %, random-play-garrisons-36 +0.15 %, each
  the same with `master`'s two files (master's drift, not this change). (2) **To decide:**
  GAM-TEM-003's agent's call takes a split into an ally's empty slot as a gift; the original's
  split dialog's target test, now read (`swap_army_click` 0x5AF4C4 to 0x5AF551: the target's
  hero the viewing player's, in a hot seat the viewer's team), refuses it for a computer ally
  (the split mode cleared, no dialog). The map client offers none (design-m6 §6.19); the engine
  may keep the call or refuse the split there.

- 2026-12-09 (the ai lane, E31 T5f3, `ai/e31-t5f3`, `cross-lane` with the user's consent;
  **changed in your crate, for your review; and AI-STUB-24 for E12 increment 4**): a public
  read-only query, `AdventureState::move_points` (`state/walk.rs`): `MoveHero`'s plan from given
  points, the points left after each step taken, or `MoveHero`'s error (`TooFewPoints` names the
  first step not paid); `plan_move` takes `(record, start)`, `start` the hero's own points when
  `None` (both callers pass `None`: nothing else moved). The computer's walk prices its stretch with
  it, as the original's `hero_move_step` 0x4805E0 prices each step live (the search's diagonal
  window and its lack of the drop had the engine refuse a flight in Island King, faithful, Expert).
  Test: `state::tests::walk::the_move_s_points_are_moveheros_from_any_points_and_name_the_step_they_do_not_pay`.
  **AI-STUB-24 widened** (`docs/stubs.toml`, epic E12, its increment 4 the computer's own map
  rules): the original's flyer whose step mid-flight is not paid stays over the tile it was
  crossing with 0 points (and its walk's last step can fall there), a stand the engine refuses; the
  walk does not move such a flight.

- 2026-12-09 (the adventure lane, E12 T14a's scoped verify; **for the lane, a small task**): the
  scoped coverage gate counts 118 regions of `h3-game` executed only by `h3-protocol`'s tests, on
  `master` too (385baa8): `facts.rs` (the map-client lane's E24 M8 T3c to T3e1, `cross-lane`:
  `own_facts`, `FactsInputs`, `facts_from`) and `setup.rs`' Catapult wear (E24 M6 T3b3, line 953),
  beside the town lane's 7 (`TRAPS.md`). The lane's crate: unit tests in `h3-game` (`TRAPS.md`: a
  region of the lane's crates executed only by another crate's tests gets one in its own crate);
  CI's full coverage is green. **2026-12-11 (E12 T20):** 4 regions left on `master` c4da3de, all
  the Catapult wear's (`setup.rs` line 968, the closure of a hero with custom artifacts): the test
  pack has no catapult, so its test needs a core with one (a creature with `war_machine` and
  `catapult`, its artifact, the battle row).

- 2026-12-09 (the ai lane, E31 T5f1, `ai/e31-t5f1`, `cross-lane` with the user's consent,
  AI-Q66; **in your file, for your review**): **GAM-BAT-016**, `state/battle.rs`' battle start
  marks a battle with no human side hidden (`state.hide(&setup)` when `setup.human` holds no
  `true`; the doc comment names it), so past its 30th round the simulation ends it (BAT-END-004,
  the battle lane's crate, built in the same pull request). Test:
  `tests/battles.rs`' `a_battle_with_no_human_side_is_hidden`. A test that builds the expected
  battle state of a battle with no human side calls `hide(&setup)` on it too (your
  `expected_setup` tests all have a human side; none changed). The open battle's hash takes the
  hidden part only for such battles; no replay of yours moved.

- 2026-12-08 (the map-client lane, E24 M8 T3b, `map-client/e24-m8-t3b`, `cross-lane` with the
  user's consent; **changed in your crates, for your review; one item for E12**): `h3_map::texts`
  (a new module beside `pictures`: the static objects' own texts, the timed events' and the towns'
  events' messages, by what the engine names them; `import::windows_1252` re-exported
  `pub(crate)`), `AdventureState::question_guards` (a guarded artifact's or scroll's question's
  first standing stack, ADV-PIK-007) and `h3_game::DecisionView::Offer { offer, guards }` with
  `GuardsSeen` (MCL-Q84 (a); the stored offer and the state hash unchanged). **For E12:** a quest's
  texts (a Seer's Hut's and a Quest Guard's first, next and done texts) are no fact of any event
  or offer yet; when E12 names them, the session tells them as the others
  (`h3_protocol::session::game::texts`, a `TextKind` of their own; `docs/epics/E24-design-m8.md`
  §8.12): say so in the map-client lane's inbox.
- 2026-12-07 (`map-client-sub1`, E24 M6 T3b3, `map-client/e24-m6-t3b3`, `cross-lane` with the
  user's consent; **in your paths; for your review**): every hero record wears the Catapult
  (GAM-HER-001 amended, MCL-Q204 (a)): `h3_game::setup::hero_details` wears the artifact of each
  Catapult (`h3_heroes::catapult`, new: a war machine with the catapult flag; `moves` and
  `lost_war_machine` use it) at its position where none is worn, before the starting army's
  machines, a map's own artifacts or not (the original's `hero_reset` 0x4D896D, `load_hero_body`
  0x502612); `h3_heroes::war_machines` (HER-WAR-001) leaves it out (the siege's is the battle's).
  Game state hash v48 (the content only); your 169 replays re-recorded from their commands (hash
  lines only); three `h3-map` test literals and `every_hero_record_wears_the_catapult`. For the
  speed gate (the same results): an artifact without effects takes no entry in `derive`'s
  `worn_types` and `sourced_artifact_effects` sets, `positions::first_free` skips the slots'
  count without locks; five of your day-start workloads re-baselined (+0.97 to +3.63 % on
  `master`: one more worn artifact per hero; their descriptions say so).

- 2026-12-07 (this lane, found by E12 T8a's scoped verify; **a latent failure of `master`, to
  fix**): `h3-map`'s property `views_move_as_the_events_say` (`tests/view.rs`) failed at line 2719,
  `HeroView { id: HeroId(0), owner: PlayerId(0), pos: (10, 2, 0), .. } shows untold`: a hero
  entered the viewer's view without a step or an allowed reveal. The same seed fails identically
  on `master` 9b8d539 (T8a not in it): RoE, side 15, two computer players, towns, teleporters,
  garrisons, then many end turns, jumps, Legal steps and casts (Town Portal's E09 T78 is a
  suspect: a relocation the oracle does not count as a reveal, or one the viewer is not told).
  Reproduce: append `cc aac79f7c0d05e1a335a1e98ab62d4ef9446dc7cfe658d71fb523407d23beb5db` to
  `crates/h3-map/proptest-regressions/tests/view.txt` and run the test (`--profile fast-test`, 23
  s); commit the line only with the fix (CI replays it). If the cause is the town lane's, move
  this to its inbox. **A second one** (E12 T18a's scoped verify, 2026-12-10): `h3-map`'s property
  `every_step_keeps_the_commands_invariants` (`tests/play.rs`, the macro at line 15119), `HeroId(17)
  jumped from Pos { x: 3, y: 8, level: 1 }, no teleporter`: an AB map of side 10, two levels; the
  same seed fails identically on `master` d4e200b (T18a not in it). The same suspect (a jump the
  oracle does not know: Town Portal, E09 T78, or the town lane's later relocations). Reproduce:
  `cc 755f43bd8e4d90a587ed785044894c594feb109a70f66f4fedce9220a8ce6e25` in
  `crates/h3-map/proptest-regressions/tests/play.txt` (45 s at `--profile fast-test`); **no
  longer fails on `master` dff60b7** (2026-12-14: the plans' draws moved; dropped). **A third**
  (CI on #1619, the same property): `[#180] at crates/h3-map/src/tests/play.rs:13029` (a hero's
  timed marks joined on a new day), RoE, side 15, two levels; fails identically on `master` d4e200b:
  `cc 642435f4d325af2a9bdb1bff915c30d083415243c719a749491cc095769a72b4`. **A fourth** (E12 T18b's
  scoped verify, the same property): `[HeroStepped …, ObjectFreed …] at
  crates/h3-map/src/tests/play.rs:5012` (a step's events past its allowed shapes: three
  `ObjectFreed` after `HeroId(5)`'s last step), AB, side 15; fails identically on `master`
  b544cd8: `cc f04b866f46f339867537c54e85c77fb58f64c9765833b35693d17d13ea65acfd` (108 s at
  `--profile fast-test`). **A fifth** (E12 T19's scoped verify, the same property): `HeroId(1)
  jumped from Pos { x: 3, y: 5, level: 0 }, no teleporter`, AB, side 9, two levels, no quest
  object; fails identically on `master` b6f3b34: `cc
  5084e40cf5be73632de758648d4ce1542add0c2e753ad4e37c4168f908046fe4` (58 s at `--profile
  fast-test`); **fixed** 2026-12-14 (`adventure/play-castle-gate`, found by CI on #1660 with the
  seed `fb3e44d5…`, RoE, side 15, two levels): the jump is a human's `TownCommand::CastleGate`
  (E09's Castle Gate), whose arrival is a `HeroTeleported` with no teleporter; `check_jumps` now
  accepts a jump between two own towns' entrances (the computer's walk takes the gate too since
  E31 T6c2a); both seeds committed. The first, third and fourth remain (not bisected; the random
  games' recent changes are the town lane's). The third met again by CI on #1700 (2026-12-15, E12
  T29b): `[#180] at crates/h3-map/src/tests/play.rs:13150`, RoE, side 16, two levels; fails
  identically on `master` 11faddd: `cc fdeb5789672f0582cd2598affdfe40096954a5a3372e783f5f01b5a35725b03c`
  (13 s at `--profile fast-test` once built). **A sixth** (E12 T27a's scoped verify,
  `tests::end::random_play_to_the_end_keeps_the_ends_invariants`, `end.rs:222`): a take-over
  after the game's first check told 7 events, not 1 (`PlayerTakenOver`, then player 2's
  `PlayerDefeated` by `DaysOut`, an `ObjectFreed`, a `HeroRemoved`, two `TavernOffered` and
  `GameOver`: a check ran in the take-over), RoE, side 7, one level, three players; the plans'
  kinds hold none of T27a's classes and it fails identically on `master` 65b99d5: `cc
  e8535873c13ae1167605ad441863faea7aeb81ff354457090f8a6707327e78d7` (0.4 s at `--profile
  fast-test` once built). Not committed (no fix).

- 2026-12-14 (`map-client-sub1`, E24 M6 T5d2b2, `map-client/e24-m6-t5d2b2`, `cross-lane`, MCL-Q218
  (a) answered by the user; **changed in your crate, for your review; nothing to build**): Town
  Portal's caster is no obstacle to its own town, as the original (`adventure_cast_open` lifts it,
  `hero_hide` clears its town's visitor at 0x4D77A5 before the visitor test 0x41D7A1).
  `state/portal.rs`: `heroed` skips the caster, so `portal_destination` refuses `Occupied` only for
  another hero on the entrance and `portal_targets` lists the caster's own town; below Advanced a
  hero in a town of its team lands on that same entrance (`arrival` with from = to, the points and
  the mana spent). TWN-TPT-002 amended; tests `the_caster_is_no_obstacle_to_its_own_town` and
  `below_advanced_another_hero_on_the_nearest_town_refuses_the_cast`; the plans' oracle
  `check_portal` (`h3-map` `play/travel.rs`) lets the caster stand on the entrance and checks its
  spells unchanged at the arrival (MCL-Q219). No replay or bot report moved.
