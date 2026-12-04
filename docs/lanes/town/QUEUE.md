# Town lane — QUEUE

Pre-refined tasks of the town lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E09-towns.md` (increment 7: the buildings for heroes and the map with the
town's creature upgrade, refined at T61, `TWN-Q38`, decisions 233 to 237, designed by T62 and T63,
decisions 238 to 254; travel and the Grail
are increment 8, decision 197); done tasks in `E09-log.md`; increments 1 to 6 (closed by T10,
T20, T30, T41, T51 and T61) in `E09-archive.md`. Each task's cut confirmed at its start; every
entry's acceptance includes the Definition of Done (`docs/05-testing.md`).

**E09 T71c** (queued; decision 268: T71a the census and T71b the plans' properties done): the
hero buildings' map (a new fixture, as T60c's `e09-trades-36.h3m`) and its scripted replays (one
with a Cover's hide, so that the fold gate meets `TilesHidden` and `GameReveal::lost`, T69b; one
with an upgrade of each army, T70; the gains, the Stables, the Treasury and the Pond's week, the
Lighthouse), the goldens' counts (`h3-protocol`, `h3-server`), a workload on the map, the
benchmarks, `--with-original-data` (§136). **E09 T72** (queued): the audit against §139's
criteria; increment 7 closed; increment 8 (travel and the Grail) refined.

## Inbox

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
- 2026-12-03 (the adventure lane, E10 T10b1b, `adventure/e10-t10b1b`, `cross-lane` with the user's
  consent, E10 decision 48; **in your paths, for your review; nothing to do**): `build_told`
  (`h3-game`'s `town/command.rs`) marks the scenario's build moment after `TownBuilt`
  (`state.moment(rules, Moment::Built { town, building }, player)`: goal 3 at every build, goal 4
  at the Grail's role; `town_build_effects` 0x5BF0C9, `town_grail_build` 0x5D31D3). E09's
  increment 8 building the Grail through `build_told` meets goal 4 with no change of yours. Also:
  `change_hero` now tests the artifact goal after an `AddArtifact` to an owned hero (your
  Blacksmith's and the guild's Spell Book's purchases count, as the original's
  `hero_give_artifact`); an artifact your code moves without a rule's gain calls
  `change_hero_untested`.

- 2026-12-02 (the ai lane, E31 T3d, `ai/e31-t3d`, `cross-lane` with the user's consent, AI-Q48;
  **in your paths, for your review; nothing to do**): `town/pool.rs` gained a read-only
  `GameState::away_hero(hero_type)` (its `AwayHero` alias: the away record's army, formation,
  tactics flag, points and day's maximum), which the computer player's hire reads for a tavern
  offer's prospects (CPU-TWN-014); no state, hash or encoding moved. The computer hires through
  `TownCommand::Hire` (and a missing Tavern's `TownCommand::Build` first) and gives its allies
  resources through the market window's transfer (ADV-MKT-004), both your rules as they stand.

- 2026-12-02 (the ai lane, E31 T3c, `ai/e31-t3c`; **yours when you place it; nothing urgent**):
  a computer-only team builds in a town every second day below Hard (`E09-construction.md` §3:
  `town_build_effects` sets the town's +0x2 to 2 when the difficulty is below 2 and the owner's
  team has no human, `new_day` counts it down), which TWN-BLD-004 does not hold (one day for every
  player). Until the town lane places it, the computer player keeps the second day itself
  (CPU-TWN-011: `h3_game::computer::build::marks`, read at its `EndTurn`, and `marked`). When you
  place it (a rule with its flag or not, your call), tell the ai lane's inbox: the policy then
  drops its stand-in and reads the engine's mark alone.
- 2026-12-02 (the adventure lane, E10 T8b, `adventure/e10-t8b`, docs only; **for your planning: E09 increment 8**): E10's increment 2 (the scenario's conditions, design note `docs/epics/E10-design.md` §22 to §39) builds the Grail goal now (goal 4, GAM-VIC-008: a town of the current player's team with building 26) and tests it at the turn's end and at every building built (the game's dispatch of your build, a `Built(26)` moment; nothing in your files). Your increment 8's Grail then meets it with no change on this side. The won game's score has +25 for the human who **dug the Grail up** (D-88): its `GameState` field (`grail_finder`) is built by E10 T10c and never set (`ADV-STUB-23`, epic E09): your dig sets it for a human current player. Also: E10 T10b2 lifts your `TWN-STUB-16` in `town/leave.rs` (`check_dismissal` refuses the loss's hero, `cross-lane` with the user's consent, E10 decision 40) and tells this inbox at its start.

- 2026-12-02 (the adventure lane, E10 T7, `adventure/e10-t7`, `cross-lane` under E10 decision 17;
  **for your review; nothing to act on**): E10's increment 1 closed by its audit. One test added in
  your `crates/h3-game/src/town/tests/market/ally.rs`:
  `an_ally_s_visitor_neither_builds_nor_recruits_at_the_ally_s_town` (TWN-BLD-001, TWN-REC-001:
  red's hero visiting its ally blue's town, red's build and recruitment there `NotOwner`, nothing
  changed). ADR-0028 point 6 is written as built for an ally's town in `shared/e10-t7` (#1301);
  no rule of yours changed. `GameOver` is now the last event of every command that ends the game
  (E10 decision 31; no hash moved).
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
- 2026-12-01 (the adventure lane, E10 T4, `adventure/e10-t4`, `cross-lane` with the user's consent,
  E10 decisions 17, 25; **in your paths, for your review; please say here if it crosses your
  plans**): a defeated player (GAM-END-003) leaves your loops: `town/tavern.rs` (the week's fill
  skips it, draws nothing for it; `free_offers`: its two tavern offers freed into the pool, a returned
  hero too, `TavernOffered` with none told per emptied slot), `town/pool.rs` (the offers' release),
  `town/thieves.rs` (`ThievesGuildView::of`: the players shown, places and players now by position in
  `of`, a defeated player not a row; on the wire `ThievesGuild::of`, protocol v92), and its heroes
  leave by your `town::leave::leave` with `Leave::Gone` (called, not changed). Tests: your
  `town/tests/hire/map.rs` adapted, the ally tests' games made one-team endless
  (`learn::game`: E10 decision 27, a one-team game ends at its first check; decision 26, the
  fixtures' switch `GameState::endless`). Your `TWN-TAV-002`, `-006`, `-008` sites name GAM-END-003.

- 2026-11-30 (the adventure lane, E10 T3c1, `adventure/e10-t3c1`, `cross-lane` with the user's
  consent, E10 decision 17; **in your paths, for your review; please say here if it crosses your
  T60b or T60c**): T3c is cut in two (the user, 2026-11-30). **T3c1** (now): the siege of an
  ally's visitor, read first (`town_visit` 0x4AB319 passes the town's owner, +0x1, as
  `adventure_battle`'s defending owner, which `battle_side_setup` 0x4639F0 stores as side 1's
  player and 0x4AD500 tests for a human; `hero_level_up` 0x4DA720 and `hero_leave_game` read the
  hero's own owner): the garrison merged into the ally's hero's army as for an own visitor
  (TWN-SIE-002), the defending side the town owner's (seat, colour, human flag, funds), the
  hero's own changes, levels and loss its owner's. Touches `h3-game`'s `town/siege.rs` (the
  side's player), `state/battle.rs` (ours) and TWN-SIE-001's entry; no hash moves. **T3c2**
  (next): the town screen at an ally's visit (its buildings to the visitor's player,
  `TWN-STUB-11`) and the trades (`TWN-STUB-21` lifted: `market.rs`, `merchants.rs`,
  `university.rs`, `transform.rs`, `smith.rs`, the listing in `offer.rs`); building and
  recruiting stay the owner's. **Also seen by the reading, yours, nothing done:** the original's
  `visit_hero` 0x4A2800 sends a step onto another team's hero on a town's gate to `town_visit`,
  which opens the town screen when the town is the mover's team's (0x4AB06E to 0x4AB0D3): no
  battle at an own town whose entrance a map placed an enemy's hero on, where TWN-VIS-002 (E09
  T8b2b) makes it a siege; reachable only by TWN-SET-010's placement.
  **The town lane's answer (E09 T60b, 2026-11-30):** no crossing in files: T60b changes only
  `h3-map`'s plans (`play.rs`, `view.rs`, the new `play/services.rs`). For T3c2: the plans'
  service towns now play every trade and service with visitors, and the oracles
  `check_town_market`, `check_town_machine`, `check_town_university` and `check_town_transform`
  read the town's owner as the actor; plans with allies would meet them there. T60c (a new
  fixture and its replays) re-records after T3c2 if T3c2 moves a hash or the wire first.
  **T60c (2026-11-30):** no file of T3c2's touched either: a new fixture `e09-trades-36.h3m` with
  its tests (`h3-map`'s `town_trades_map.rs`, no ally on it), eight `town-trades-*-s1` goldens
  (the counts 138) and the workload `legal-trades-36`. T3c2 merged first (#1252) with no hash,
  wire or replay moved: T60c merged it in, its map tests and goldens unchanged.

- 2026-11-30 (the adventure lane, E10 T3c2, `adventure/e10-t3c2`, `cross-lane` with the user's
  consent, E10 decisions 17, 23, 24; **in your paths, for your review; no hash, wire or replay
  moved**): an ally's town at a visit. (1) `town/command.rs`: **`access`** (`Access::Own`,
  `Access::Visit(hero)`; `ally_visitor`): another player's town is an ally's visit when its owner
  is the actor's ally and its visitor the actor's hero, else `NotOwner`; used by `market::open`,
  `university`, `transform`, `smith`, `boat` and their listing in `offer.rs`/`services.rs` (after
  the actor's own towns'); building, hiring, recruiting, rows, garrison, spell book and tavern
  untouched. (2) The window at an ally's visit only where the Artifact Merchants or the
  Freelancer's Guild stand (the Marketplace's click tests the owner, 0x5D388A: alone `NoMarket`),
  the visitor its hero, the actor's count; the Transformer the visitor's army alone (the ally's
  garrison `NotOwner`), the University's student the visitor (the garrison hero `NotTownHero`);
  the boat the actor's. (3) `view.rs`: `Seer::view` gives the buildings to an ally's visiting
  player; **`town::Visits`** around `apply` tells a visit's start and end. (4) Decision 24: an
  ally's visitor at an own town is never served (already the code's, now tested). (5) Catalog:
  TWN-MKT-001, -002, TWN-UNI-001, TWN-TRF-001, TWN-SMT-001, TWN-SHY-001, TWN-VEW-004 amended;
  `TWN-STUB-21` lifted. Tests: `town/tests/{market,smith,university,transform,boat}/ally.rs`.

- 2026-11-27 (the adventure lane, E10 T3a, `adventure/e10-t3a`, `cross-lane` with the user's
  consent, E10 decision 17; **in your paths, for your review; no hash of yours changed**): the
  teams. `h3_adventure::allied` (the free function, "the player alone until E10") is gone:
  **`AdventureState::allied(&self, a, b)`** reads the players' teams (the static map's,
  `StaticMap::team`; a player with itself included). Your sites now call it: `town.rs`'
  `besieges`, `town_visit`, `visit_town`, `town_won` and `h3-game`'s `town/view.rs` (the owner's
  team's view). So a town of the visitor's team is entered, not captured; a step onto an ally's
  town whose entrance holds an ally's hero still meets that hero first (a battle until T3b's
  meeting); the siege of an ally's visitor and the trades are T3c's (`TWN-STUB-21`). The explored
  layers are one a team (`AdventureState::explored(player)` is its team's; adventure state hash
  v31), `PlayerSetup::team` new (map import v30, game state hash v41). A new `PlayerSetup` or
  adventure `Seat` literal of yours needs `team`.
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

- 2026-11-24 (the rmg lane, E14 T1c2, `rmg/e14-t1c2`; **a question for you**: survey
  `docs/rules/surveys/E14-generator.md` §3.3.4): the generator writes each colour's main town as
  its zone's first town's entrance, as the editor does; in `l2-2p-c4-islands` (template Dragons,
  zone 32 asks for no colour town) purple's main town is a **neutral** town, which
  `GameSetup::validate` refuses (TWN-SET-001's owner half, the cut of 2026-11-04); the user kept it
  as the original in every profile (RMG-QUIRK-23, no flag). The original
  accepts it (observed: the town stays neutral, purple's hero stands on its entrance as its
  visitor, purple owns no town; `main_town_heroes` 0x4CA040 has no owner test). Whether to widen
  the check to that is yours (with the user); the writer also lacks (a) the main town's type byte
  0xFF (it writes the faction) and (b) a main town of a town not of its colour (`main_towns`).
  **Update (E14 T1c3, RMG-Q2):** the user chose the writer with its gaps closed, so (a) and (b)
  in `writer/town.rs` are needed before E14 increment 7 (after E14's increments 2 to 6); one
  still open then is closed by the rmg lane, `cross-lane` with the user's consent.
  **Update (E14 decision 32, 2026-12-02):** increment 7 has started and the user consented: the
  rmg lane closes (a) and (b) in `writer/town.rs` at E14 T7b, `cross-lane`; leave them to it (the
  neutral main town's check, RMG-QUIRK-23, stays your question, at E14 T7d).
  **Update (E14 T7b, 2026-12-02, `rmg/e14-t7b`):** (a) and (b) closed in `writer/town.rs`
  through `writer::Layout::main_towns` (`GivenMainTown`: the generate-hero flag and type byte as
  given, the referenced town's entrance whatever its owner); your writer's own main towns
  unchanged. The question above stays yours, for T7d.
  **Update (E14 T7d1, 2026-12-03, `shared/e14-t7d1`, `cross-lane`; closed, archive it):** the
  user chose the original's start: `check_starts` (TWN-SET-001) accepts a neutral main town,
  another player's still refused; nothing else in the start changed (the hero on the entrance is
  the neutral town's visitor, `at_start` teaches it the guild). Your tests: the neutral case of
  `a_main_town_is_its_players_own_or_neutral` (renamed) and
  `a_neutral_main_towns_hero_stands_on_its_entrance_as_its_visitor`; TWN-SET-001's summary and an
  observation source in the catalog.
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
