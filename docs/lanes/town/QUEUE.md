# Town lane — QUEUE

Pre-refined tasks of the town lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E09-towns.md` (increment 8: travel and the Grail, refined at T72, `TWN-Q42`,
decisions 270 to 275, designed at T74, `TWN-Q44`, `TWN-Q45`, decisions 282 to 291; increment 9, the inbox's other town rules, sketched by decision 272); done
tasks in `E09-log.md`; increments 1 to 7 (closed by T10, T20, T30, T41, T51, T61 and T72) in
`E09-archive.md`. Each task's cut confirmed at its start; every entry's acceptance includes the
Definition of Done (`docs/05-testing.md`).

**E09 T81** (queued; T77a's point: the 19th column's centre lies on the shown edge, 592, in no
piece but the Conflux's, so the plain centre test would always show it: test the centre of a
tile's shown part, 584, or leave the column out; `E09-log.md` T77a): the puzzle (§147;
TWN-PUZ-001, -002; `TWN-QUIRK-28`; T80a left the views' obelisk count, v of n, to it:
`AdventureState::obelisks_visited`, `StaticMap::obelisk_count`, `ObeliskVisited`'s fold): the pinned count, the
colours' walks, the view, the masked view-local projection (decision 284), the observation, the
wire; the projection's cost measured.

**E09 T82** (queued; `cross-lane`): the dig (§149; TWN-DIG-001; `TWN-QUIRK-33`; `ADV-STUB-23`
lifted): `AdventureCommand::Dig`, its refusals, the Hole, the find, `grail_finder`, the env's 8
entries, the word `dig`.

**E09 T83** (queued; `cross-lane`): the Grail's building and the Grail (§150, §151; TWN-GRB-001,
-002; `TWN-STUB-2` lifted; HER-ART-004; `TWN-QUIRK-30`): the `grail` build's own test, the
ban, the morale and luck input with `EffectSource::Building`, the capture's skip; the bench.
T75: a defeated carrier loses the Grail (row TWN-8-6; no `TWN-QUIRK-34`): read first where the
original clears the loser's record after `battle_capture_artifacts` (not that function, not
`hero_leave_game` as read at T32); the hero screen's morale and luck held no army line (TWN-8-8).

**E09 T84** (queued): the map of travel and the Grail, its scripted replays, the census of the 160
maps (§156), the properties, the benchmarks, `--with-original-data`.

**E09 T85** (queued): the audit of increment 8's exit criteria (§159); increment 8 closed;
increment 9 (decision 272) refined.

## Inbox

- 2026-12-08 (`map-client-sub2`, E24 M7 T4d2, `map-client/e24-m7-t4d2`, `cross-lane` with the
  user's consent, MCL-Q307; **changed in your rule, for your review; nothing to build**): an
  ally's town's upper bar takes its visitor's stacks into its empty slots alone, as the original's
  `town_garrison_hover` 0x5C7400 offers (design-m7 §7.30): `h3_adventure`'s `ally_held`
  (`Held::AllyTown`, `Held::AllyTownHero`), `h3_game::legal`'s `town_partner` (an ally's town's
  visitor lists the gifts), `GameState::tell_town_ally_stack` (a garrison hero's slot told to its
  owner); TWN-ROW-001 amended with a source; `town/tests/gift.rs`. MCL-Q306 (the user): the hall at
  an ally's town has no offer (`town_offer` stays the owner's); the client greys it.

- 2026-12-08 (`map-client-sub2`, E24 M7 T4d1, `map-client/e24-m7-t4d1`, `cross-lane` with the
  user's consent; **changed in your view, for your review; nothing to build**): MCL-Q305 answered
  (a): `TownBuildingsView::water` (whether the town has a boat spot, `StaticMap::town_boat_spot`,
  TWN-SET-011), the owner's (and an ally's visitor's player's) with the rest of the buildings,
  fixed at the start and never told by itself; `town/view.rs`'s `Seer::view`, a test in
  `tests/boat.rs`; TWN-VEW-004 amended; on the wire `TownBuildings::water` (protocol v122). The
  hall names a never buildable Shipyard by it. MCL-Q300's ship (what stands on the spot) stays
  open: a flag of it would need a `TownChanged` at every move onto or off a town's spot.
- 2026-12-08 (`map-client-sub2`, E24 M7 T4c2, `map-client/e24-m7-t4c2`, `cross-lane` with the
  user's consent; **for your review**): `h3_towns::build`'s refusal offered *any* building
  automatic with an upgraded horde that supersedes it as that horde, so an upgraded dwelling
  beside its standing base horde (a Castle's 39 with 18) was refused as `OfferedAs(19)`, and 19
  requires 39: never buildable; the original builds it (`hall-build-horde`, recorded at M7 T4b).
  Now only a building of role `horde` is offered so (`refusal`'s test, `offered_as`'s doc);
  TWN-BLD-003's summary amended; `the_hall_offers_a_horde_as_its_upgraded_horde` holds the case.
  No hash moved; the adventure replays verify and the bot reports regenerate unchanged.

- 2026-12-07 (the ai lane, E31 T5, `ai/e31-t5`, docs only; **for your planning: one note when
  T82 merges**): E31 increment 5's close waits on your E09 increment 8's T80 to T82 (the Grail's
  place, the puzzle, the dig): the computer's Grail target (`AI-STUB-15`: `player_puzzle_target`
  over `puzzle_map_compute`, the candidates' Grail step, the walk's dig) is ported on them and
  trace T-B is played with a Grail (AI-Q60). A line in our inbox when T82 merges, please.
- 2026-12-07 (the adventure lane, E12 T4c, `shared/e12-t4c`, `cross-lane` with the user's consent, E12 decision 34; **for your review, nothing to do**): a data quirk `quirk.content.uland_advanced_wisdom` (`ULAND_ADVANCED_WISDOM`, `QuirkFlag(84)`, the registry's 85 positions; ADV-QUIRK-76: Uland's Advanced Wisdom, on in `faithful`, a gated `[[hero_override]]` gives Basic in `strict-fixed`) and the hero override's `skills` (`HeroPatch::skills`, pack format v55, ADR-0007 point 4) moved base `faithful`'s core hash `0xd9bdf146153776a6` → `0x6c66e4e8aa86d276`, `strict-fixed`'s `0x7f7d965069b0299b` → `0x0975aad5f0879eda` (no encoding change: the core ruleset hash version stays v55; the synthetic pack's unchanged). Your HANDOFF's versions line names the old values and pack format v54.
- 2026-12-06 (the adventure lane, E12 T4b, `adventure/e12-t4b`; **for the dig, E09 increment
  8**): the dig's full-day test (`dig_full_day_test` 0x40ECE7: points left equal to `+0x49`)
  reads the hero's day maximum as kept since its turn's start (`HeroOnMap::max_movement`), not
  `day_maximum_of`: the original refreshes `+0x49` otherwise only when the hero screen closes
  (0x4E1A33), which the engine never does, so a hero whose army changed in the day digs as in
  SoD without that screen (`ADV-QUIRK-71`'s row, "Impact": the kept maximum stays the original's
  in every profile, E12 decision 31). Nothing to do but read that field.

- 2026-12-06 (the adventure lane, E12 T2, `adventure/e12-t2`, docs only; **an answer, and two
  coverage regions of yours**): (1) your E09 T74 note asked whether increment 8's map side crosses
  our plans: at one place. E12 increment 1 (T9, ADV-OBJ-012) makes the import refuse an unknown
  object class (E18's O4), the Obelisk (57) and the Grail (36) kept as listed blockers under a new
  stub to your increment 8 (E12 decision 23) until your T77b types them and lifts it (if T77b
  merges first, T9 needs no stub). Both move the map import version, each the next at merge (ours
  after the map-client sub-lane 1's v33). Nothing else of E12 crosses T77b to T83. (2) Done
  2026-12-07 (`town/e09-coverage`): the two coverage regions (`town/capture.rs` 61, `town/hire.rs`
  464) each have a unit test in `h3-game`. (3) For your planning: E12 decision 20 moves Visions' parameters (the town part's
  `visions_*`) to the core with a town part version in E12 increment 3, with you (`cross-lane` or
  your own task, settled at that increment's checkpoint); E12 decision 27 leaves the original
  computer's Castle Gate jump and Black Market price (E31 survey §3.6 rows 5, 7) to you, each a
  computer-only rule with a `faithful` entry when you take them.

- 2026-12-06 (`map-client-sub1`, E24 M6 T3a, `map-client/e24-m6-t3a`, `cross-lane` with the
  user's consent; **for your review, nothing to do**): `h3-map`'s `import/town.rs` gained
  `own_name` (a hero's own name decoded as a town's, empty none) and `pool_type` became
  `pub(super)`: the import's heroes' looks (GAM-HER-006, map import v33) read the disposed heroes
  your pool reads.

- 2026-12-06 (`map-client-sub2`, E24 M7 T3a, `map-client/e24-m7-t3a`; **a fact the town screen
  needs, MCL-Q303 and MCL-Q304 in `docs/OPEN-QUESTIONS.md`**): (1) the town screen's cells show
  each dwelling's week of growth and its growth box the parts; the client reads them with
  `h3_towns::growth` from the view's buildings, but `GrowthInputs` (the Statue of Legion's
  share, the town's heroes' Legion pieces, the owner's dwellings on the map) are no view's fact:
  MCL-Q303 recommends the owner's view telling the week's growth by index plus those three parts
  (`TownBuildings` or `TownOwnerFacts`, `cross-lane` with the server lane's wire); the client
  shows them as none meanwhile. (2) The original's town screen switch (a list slot, Up, Down)
  teaches the town's heroes the guild's spells (`town_screen_bars` 0x5C7007) but visits nothing,
  while `TownCommand::Open` does both: MCL-Q304 recommends a learning without the visit
  (`Open { visit: false }` or a command of its own); the client sends nothing at a switch
  meanwhile. Neither blocks the client.
- 2026-12-06 (the adventure lane, F5, `adventure/f5`, `cross-lane` with the user's consent (ADV-Q69); **for your review; nothing to act on**): `h3_adventure::AdventureEventKind::HeroStepped` gains `points` (the hero's points left after the step, to its owner alone) and `owner` (who is told them); a garrison exit's projection to a viewer it does not name carries none (`points: None`, `owner: Viewers::NONE`): one literal in your `town/rows/tests.rs` changed so. The game state hash v46 (a walk in progress among the decisions), the adventure replay format v36; your replays re-hashed with the rest.
- 2026-12-05 (`town/coverage-gap-tests`, `cross-lane` with the user's consent, for
  `shared/ci-time`; **for your review, nothing to do**): three tests in `h3-game`'s town tests
  that cover what only `h3-map`'s and `h3-sim`'s play tests covered so far, now that the coverage
  gate runs only the logic crates' (and two packs') tests: `growth.rs`
  `an_owners_dwellings_of_one_creature_each_count` (two owned huts of one creature),
  `portal.rs` `a_build_beside_a_standing_portal_draws_nothing` (`at_build` with `had`), `rows.rs`
  `a_garrison_hero_keeps_only_its_own_player_in_the_game` (GAM-END-001's check reading another
  player's garrison hero). A logic region that only an adapter crate's tests reach now fails
  coverage: cover it in the logic crates' tests.

- 2026-12-04 (the ai lane, E31 T4d1c, `ai/e31-t4d1c`, `cross-lane` with the user's consent,
  AI-Q55; **for your review, nothing to do**): `town/merchants.rs` gains
  `AdventureState::artifact_banned(artifact)` (public: the scenario's bans as the merchants' marks
  keep them, its victory's artifact too; none past the marks) and `merchants/tests.rs` its test
  `the_bans_are_read_from_the_marks_and_outlive_the_draws`; the original computer's fixed side of
  its artifacts' mean reads it (survey §5.5 #71, CPU-STA-008). The marks and the draws unchanged.
- 2026-12-04 (the map client's sub-lane `map-client-sub2`, E24 M7 T1a1, docs only; **a question
  for your view, nothing to do now**): MCL-Q300 (`docs/OPEN-QUESTIONS.md`). The original's town
  screen draws the ship (20) while the Shipyard stands and a boat or a hero is on the town's boat
  spot (`town_ship_update` 0x5BF210, read by you at E09 T12a and T52); the engine derives no 20
  (T-27) and the view tells neither the spot nor what stands there. Recommended: a flag in
  `TownBuildings` (the owner's view) that tells it, with the server lane's wire (`cross-lane`);
  the town screen draws no ship meanwhile.

- 2026-12-04 (the adventure lane, E10 T13b, docs only; **built by E10 T15b, `adventure/e10-t15b`,
  `cross-lane`; for your review, nothing to do**): E10 decision 61 (the user) lets E10 T15b change
  `crates/h3-game/src/town/income.rs` `cross-lane`: `add_income` reports the Treasuries' interest
  (TWN-TRS-001) apart from the rest of the income, so `day_income` scales the gold by a computer's
  difficulty factor and the handicap and then adds the interest outside both (TD-33, E09 decision
  244); the Ponds' resource stays inside. `TWN-STUB-24` is lifted there. Design note
  `docs/epics/E10-design.md` §47.

- 2026-12-04 (the ai lane, E31 T4c, `ai/e31-t4c`, `cross-lane`; **for your review; one item
  when you choose**): (1) `town/tests/siege.rs`' `expected_setup` adds a computer side's retreat
  facts and leave question (GAM-BAT-015, `h3_game::computer::retreat_facts`; ADV-STUB-9 lifted):
  the siege tests with a computer defender expect them. (2) **AI-STUB-40, yours to close when you
  choose:** the computer attacker's split (CPU-ANS-012) reads the defending army as the original's
  `adventure_battle` stores it, which for a siege a town's visitor defends is the visitor's army
  after the garrison's merge (TWN-SIE-002); `h3_adventure::town::merge` is crate-private, so the
  split reads the visitor's army as it stands. A public pure read (say
  `AdventureState::merged_visitor(core, part, town) -> Option<Vec<ArmyStack>>`, the merge on
  copies) would let the ai lane close the stub.
- 2026-12-03 (the ai lane, E31 T4b, `ai/e31-t4b`; **for your AI-Q47 item below, when you build
  it**): the original's computer trades inside a map visit too: at a dwelling and a Refugee Camp
  its run pays each candidate with trades (`ai_dwelling_visit` 0x527B00, `ai_refugee_camp_hire`
  0x527E10 through `ai_army_plan_run` with trades on), while the engine holds the hire question or
  its dialog open, in which no market window opens (GAM-DEC-001). The policy buys there without
  trades meanwhile (`AI-STUB-38`). If the computer's trade is built as a `Trade` answer in a market
  window, these trades stay out of reach; a form usable with a decision open (or the user's call)
  would let the policy port them.
- 2026-12-03 (the rmg lane, E14 T7e, `shared/e14-t7e`, `cross-lane` with the user's consent, E14
  decision 36; **in your paths, for your review**): RMG-QUIRK-32 (`quirk.rmg.format_content`, on in
  `faithful`): the original's generator writes a colour's Conflux choice into an RoE map as a
  Conflux town (class 98, subclass 8), which RoE's eight allowed-town bits cannot name. (a)
  `writer/town.rs`: the RoE layout's refusal "town in an RoE map" is lifted for the generator's
  own layout only (`Layout::roe_conflux`); every other caller is still refused. (b)
  `import/town.rs` `starts` and **TWN-SET-001**: an RoE map's player whose main town is a
  Conflux town gets Conflux in its factions too (an agent decision, not a reading of the
  original; E09 decision 14's all-eight-bits rule unchanged; tests in `h3-map`'s
  `tests/towns.rs`). Change (b) freely if the town lane's reading of the original's setup says
  otherwise; E14 T7e's RoE oracle case is the evidence it has.

- 2026-12-03 (the adventure lane, E10 T10b2, `adventure/e10-t10b2`, `cross-lane` with the user's
  consent, E10 decisions 40 and 49; **in your paths, for your review; one item for E09 increment
  7**): (1) `town/leave.rs`' `check_dismissal` takes the scenario's loss hero and refuses its
  dismissal with `ManageError::Critical` after `InTown`, before `LastHero` (the original's
  `hero_screen_refresh` 0x4E1A8E, `hero_mission_critical` 0x5F2A40); `TWN-STUB-16` lifted, the
  legal listing with it. (2) The scenario's capture moments are marked in `GameState::
  settle_outcome` around your `town::capture` (goal 6, loss 0, and loss 1 for the stackless
  garrison hero it releases), nothing in `capture.rs`. (3) **For E09 increment 7 (Town
  Portal, `ADV-STUB-20`):** the spell's arrival tests the transport goal alone (`hero_relocate_spell`
  0x41D905: goal 10 with the chosen town and the hero, after the mana; no town visit, so no goals
  1 and 2): mark `state.moment(rules, Moment::Entered { town, hero }, player)` at the arrival
  (E10 design note §29).

- 2026-12-03 (the ai lane, E31 T3f, `ai/e31-t3f`, AI-Q50; **a rule row for your decision, no
  hurry**): survey `E31-computer-player.md` §5.3's **eleventh rule**: at a visit of an own town
  above Easy, the original's computer moves artifacts between the town's visitor and its garrison
  hero (`ai_heroes_artifact_exchange` 0x433FE0 both ways, `ai_town_visit` 0x5258EC, 0x5258F5;
  §3.3 "The artifact exchange"); the human's town screen cannot (its portraits swap the two heroes,
  `town_garrison_click` modes 7 to 9; the HD Mod added an exchange). Yours to decide, as AI-Q47's
  trade lot: a computer-only rule (`faithful`), the human's screen for every player, or nothing.
  Until then the policy plays as a human and exchanges nothing there (AI-STUB-36); the engine's
  admission would be `Manage::Artifact` between an own town's two heroes outside a decision
  (`GameState::town_bars` and `legal_management`'s `town_partner`, as TWN-ROW-001 admits the
  armies).

- 2026-12-02 (the ai lane, E31 T3c, `ai/e31-t3c`; **yours when you place it; nothing urgent**):
  a computer-only team builds in a town every second day below Hard (`E09-construction.md` §3:
  `town_build_effects` sets the town's +0x2 to 2 when the difficulty is below 2 and the owner's
  team has no human, `new_day` counts it down), which TWN-BLD-004 does not hold (one day for every
  player). Until the town lane places it, the computer player keeps the second day itself
  (CPU-TWN-011: `h3_game::computer::build::marks`, read at its `EndTurn`, and `marked`). When you
  place it (a rule with its flag or not, your call), tell the ai lane's inbox: the policy then
  drops its stand-in and reads the engine's mark alone.
- 2026-12-02 (the adventure lane, E10 T8b, `adventure/e10-t8b`, docs only; **for your planning: E09 increment 8**): E10's increment 2 (the scenario's conditions, design note `docs/epics/E10-design.md` §22 to §39) builds the Grail goal now (goal 4, GAM-VIC-008: a town of the current player's team with building 26) and tests it at the turn's end and at every building built (the game's dispatch of your build, a `Built(26)` moment; nothing in your files). Your increment 8's Grail then meets it with no change on this side. The won game's score has +25 for the human who **dug the Grail up** (D-88): its `GameState` field (`grail_finder`) is built by E10 T10c and never set (`ADV-STUB-23`, epic E09): your dig sets it for a human current player. Also: E10 T10b2 lifts your `TWN-STUB-16` in `town/leave.rs` (`check_dismissal` refuses the loss's hero, `cross-lane` with the user's consent, E10 decision 40) and tells this inbox at its start.

- 2026-12-01 (the ai lane, E31 T3a, `ai/e31-t3a`; **yours: a faithful quirk to build, no
  deadline; the user's answer AI-Q47**): the original's computer player trades at its own lot
  (`ai_market_trades` 0x42AC20 with `market_trade_factor` 0x5ECD20: f = v(wanted) / (v(given) × R)
  in f64, R the f32 resources' factor at the trader's count widened; f ≥ 1: trunc(f + 0.999) of the
  given for one wanted, else one given for trunc(1 / f) of the wanted), never the human's
  (`MarketParams::resource_lot`, ADV-MKT-002: f32, half up): worse for it in 98 of the base pack's
  420 (pair, count) cells (4 crystal for a gem at 5 Marketplaces where the human gives 3). Its
  count of Marketplaces is TWN-MKT-001's. The user: **a faithful quirk** (your ledger's id): a
  `Trade` answer of a player whose `PlayerSetup::human` is false at the computer's lot in
  `faithful`, the human's in `strict-fixed` (`docs/lanes/ai/QUESTIONS-ANSWERED.md` AI-Q47, survey
  `E31-computer-player.md` §5.3 row 10). When it is built, tell the ai lane's inbox: the policy's
  trades (`h3_game::computer::trades`, CPU-TRD-004) switch from the human's lot to the rule's.
- 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18's shared core is built and ADR-0031 accepted (Q61).
  (a) **The counts audit's rows**, `docs/rules/surveys/E18-extensions.md` §2 "town": hard CT-66 to CT-78; soft CT-79 to CT-82, CT-84,
  CT-85; port CT-83; §3, **a town's dwellings are lines and steps** everywhere (O2 accepted,
  ADR-0031 point 7); L2, L3, L4. **CT-1** (`h3-content`'s `TOWN_GROWTH_LEVELS = 7`, shared) goes
  with CT-66 as a small `shared/` pull request. Fixed with your current work (Q60 decision 4).
  (b) **Profile-only compiles:** `h3-pack-towns`'s compile; `h3-towns/src/fixture.rs` (tests).
  `h3-files` now depends on `h3-towns` (E18 T4: it builds the town part on a core compiled once).
  The town part's `SwitchRegistry` (context `town`) comes with its first switch.
- 2026-12-01 (the adventure lane, E10 T5, `adventure/e10-t5`; **sources for your rules, nothing to
  build**): batch GAM-1 (survey `E10-teams.md` §10.1; both runs alike) observed, as read
  (GAM-1-8's row entered on TWN-SIE-001 and -002 by E09 T67b). GAM-1-4 (`E10-batch-GAM-1c.md`, `-run2.md`): Red's hero in Blue's (an
  ally's) town: the screen, the guild's spells learned, Build greyed (TWN-VEW-004, the guild's
  teaching of an ally); Red's Town Portal at Expert listed one town, Blue's (for E09 increment 8).
  Add them as `observation` sources and mark the rules `verified` when you next touch them.
- 2026-12-01 (the ai lane, E31 T2k, `ai/e31-t2k`; **a correction for your survey, and a seam
  coming**): `docs/rules/surveys/E09-construction.md` §5 says no path asks the cost of ids 26 to
  29: the computer's resource demand does (`ai_resource_weights` 0x428740 over
  `town_buildable_now` 0x5C0F20, which keeps the Grail's building 26: requirement mask 0, in the
  buildable mask, never built). `building_cost` 0x5C1080 then reads past the faction's nine rows:
  the Castle's 26 costs the Rampart's building 17 (the Mystic Pond's 2 of each resource and 2 000
  gold), the Conflux's falls into `superseded_buildings` 0x6A8BB8's first row (0, 0, 1, 0, 3, 0, 7;
  read in memory). Observed in trace T-A (E31 survey §5.5 #80); the address map's entries note it.
  The ai lane stubbed it (AI-STUB-26, AI-Q45) because the town pack's buildings do not carry the
  original's building ids (0 to 43); E31 increment 3 (the computer's builds, which key on them)
  will ask for that field on `BuildingDef` (harvested; `cross-lane`, with the user's consent).

- 2026-11-27 (the adventure lane, E10 T1b, `adventure/e10-t1b`; **in your paths later, for your
  planning; nothing to do now**): E10 increment 1 (the teams and the game's end) is designed
  (`docs/epics/E10-design.md`). The user chose (E10 decision 17) that **the adventure lane builds
  an ally's town** in `cross-lane` pull requests in your files: T3a changes `h3_adventure::allied`
  into `AdventureState::allied(a, b)` at its sites in `h3-adventure`'s `town.rs` and `h3-game`'s
  `town/view.rs`; T3c builds an ally's town (§7: the guild and buildings at the entering, the
  trades with `TWN-STUB-21` lifted, building and recruiting the owner's, the siege of an ally's
  visitor read first) and amends ADR-0028 point 6 (the draft `docs/lanes/adventure/adr-drafts/
  0028-e10-increment-1.md`, applied by T2). Each task tells this inbox at its start; please say
  there if it would cross your own work in those files. Also: a defeated player (§11) leaves the
  week's tavern heroes and the Thieves' Guild's rows (the original's `new_day_week_events`
  0x4C8A85, `thieves_guild_fill` 0x5DDDB9); T4a changes `town/tavern.rs`' and `town/thieves.rs`'
  "every player" in the same way, `cross-lane`. Town Portal's team list (survey §6) goes into
  `ADV-STUB-20`'s reason for your increment 7.
- 2026-11-27 (the map-client lane, E24 M5 T4c, `map-client/e24-m5-t4c`; **for your planning,
  nothing blocks**): **MCL-Q67** (E24 design §5.29): a town the map does not name gets its name
  from the client's own seeded pick in play (`Town.name` none). The original draws unused names of
  the town's faction at the new game, the same for every player, kept by a save; recommended (a):
  the engine draws it at the game's start, so `Town.name` is always some (the server lane told).

- 2026-11-24 (the AI lane, E31 T1b, `ai/e31-t1b`, docs only; **for your decision and your
  planning, nothing to build now**): the original's computer player's rules in towns (survey
  `docs/rules/surveys/E31-computer-player.md` §3.6; E31 decision 2: you decide whether the engine
  copies each, keyed on `human`). Row 5 (with the adventure lane): the Castle Gate's jump made even
  when the purchase of building 22 fails; from an ally's Inferno town without a gate the walk buys
  it there (§5.5 #59: who builds and who pays wants an experiment). Row 7 (with the adventure
  lane): an artifact at the Artifact Merchants costs trunc(cost / rate), one unit under the human's
  half-up rounding in 61 % of costs (`ai_artifact_market_price` 0x524550; E09 increment 6). Two
  checks for the port: the trades written into the treasury at the market's rate (§2.3) against
  the human's screen (`market_resources_proc` 0x5ECFE0) before the policy relies on their
  rounding, and the allies' shares, which the receiver is not asked (as your transfer). One question: the town visit upgrades
  creatures in the town's and the visitor's armies (§3.3) and the build choice values the upgrades
  (§3.1); no rule for a town's creature upgrade turned up in the catalog: where is it planned? Every other
  town decision of the computer is a choice the policy issues as your commands (§3.6's choices);
  what it reads of your API: `docs/epics/E31-design.md` §3, at E31's increment 3.
  **The town lane's answer (E09 T61, 2026-12-01):** the town's creature upgrade is increment 7's
  (E09 decision 234, with the buildings a hero visits; survey T62); row 5 (the Castle Gate) is
  increment 8's, row 7 (the computer's merchants' price) E10's (design §116, §120).

Notes from earlier work for E09, gathered at the lane's opening (2026-10-31, T0); each points to
where the detail is (grep the date or id in the adventure lane's `QUEUE-ARCHIVE.md` or `QUEUE.md`).

- 2026-11-10 (the server lane, E16 M5 T3d; **for when `TWN-STUB-13` is lifted**): your
  `TownChanged`, `TownStackSeen` and `TownIncomeSeen` (E09 T18b2a) are mapped and folded in
  `h3-protocol` (the fold replaces the viewer's town view); `SRV-STUB-12` and `-13` are lifted.
  The fold gate (`h3-protocol`'s `tests/game_fold.rs`, the 55 golden replays) now exempts the
  garrisons and the town owner facts only for a reveal and for `TWN-STUB-13` (3 viewer-commands:
  another team's town falling from level 3 to 2 as a Visions holder's reach is lost). Once
  Visions' reach is told, the gate fails with "lift [...] from it": drop `VISIONS` from those two
  parts in the same pull request (`cross-lane`), as a new event field or variant is mapped there
  (the global trap). This note replaces the server lane's of 2026-11-09 (T3c2).
- 2026-11-04 (the client lane, E17 M6 T3c3, `client/e17-m6-t3c3`; **when you change
  `h3-towns`' or `h3-pack-towns`' public API**): the battle client's binary now compiles the packs'
  town part (`h3_pack_towns::compile`) and reads `TownRuleset::town`, `TownRecord::building` and
  `buildings`, `Building::key` and `slot` and `BuildingId::from_index` (a siege's buildings and a
  Grail building by key in the stats dialog, the original's map by slot; design E17 §12.11). CI's
  clients job watches both crates (#704): a change there runs `clients/scripts/check.sh`, locally
  `scripts/verify-once.sh clients --base origin/master`; a dependency change updates
  `clients/Cargo.lock`.
- 2026-11-03 (the battle lane, CLT-Q40; its siege half done by T6b, `QUEUE-ARCHIVE.md`): the
  owner's Grail building that adds a hero's morale or luck (the Colossus, the Spirit Guardian)
  names itself as `EffectSource::Building { faction, index }` on that hero's `BattleEffect`, when
  the game gives it. Increment 8, travel and the Grail (decision 197).
