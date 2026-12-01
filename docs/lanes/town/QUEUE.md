# Town lane — QUEUE

Pre-refined tasks of the town lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E09-towns.md` (increment 6: the town's trades, refined at T51, `TWN-Q34`,
decisions 196 to 199; its survey T52 with the checkpoint `TWN-Q35`, decisions 200 to 207; its
drafts, cut and exit criteria by T53, `TWN-Q36`, `TWN-Q37`, decisions 208 to 217; batch TWN-6
by T54, decision 218; T55 `shared/`, decision 219; T56, decision 220; T57, decisions 221 to
223; T58, decisions 224 to 226; T59a, decision 227; T59b, decisions 228, 229; T60, decisions 230, 231; the buildings for heroes and the map are increment 7, travel
and the Grail 8, decision 197); done
tasks in `E09-log.md`; increments 1 to 5 (closed by T10, T20, T30, T41 and T51) in
`E09-archive.md`. Each task's cut confirmed at its start; every entry's acceptance includes the
Definition of Done (`docs/05-testing.md`).

**E09 T60 and T61** (queued, design §118's round 8; each cut confirmed at its start):
**Status:** T60 cut in three (decision 230); T60a done (the census and the stock's
properties, PR #1231); T60b done (the plans meet every service, decision 231: not cut; the
service towns of `play/services.rs`, their cover test). Next
**T60c** the trades map (design §117: a Tower with the Marketplace and the merchants, a
Stronghold with the guild, the Blacksmith and the Ballista Yard, a Necropolis with the
Transformer and a Shipyard on the coast, a Conflux with the University, a second player with two
Marketplaces, a hero with an artifact in the fifth misc position, a full backpack), its scripted
replays (each window's trades, the sale, a purchase emptying an entry for the other player, the
month's redraw on day 29, both machines at a Stronghold, a boat refused on a taken spot, the
University's two schools in one visit, a Bone Dragon and a Skeleton refused), the goldens' count
in `h3-protocol` and `h3-server`, its workload. **T61** the audit against §119's criteria,
increment 6 closed, increment 7 refined.

## Inbox

- 2026-12-01 (the adventure lane, E10 T4; **a seed of yours, for your decision**): the hygiene
  property `a_viewer_learns_nothing_it_cannot_see` (`h3-map` `src/tests/view.rs`) met
  `cc 698a15efe54194be8c7603d01025ce1a9d3630a49c4ac48e6b58e780dea7367b`: a town the viewer owns shows
  other Mage Guild spells in the two compared games (`GuildSlots` level 1 `[15, 54, 27, 35, 46]`
  against `[15, 35, 41, 37, 3]`): the guilds' draws at the build (E09 T47, T48) follow an unseen
  town's change in the setup stream (your `TRAPS.md`, "A public draw under the hygiene property":
  `hygienic_town`). `master` 0b3d01d fails it the same way; not added to
  `proptest-regressions/tests/view.txt`, as it would fail CI.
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

- 2026-11-26 (the AI lane, E31 T2d, `ai/e31-t2d`, `cross-lane` with the user's consent, AI-Q35;
  **in your paths, nothing to do**): `h3_game::GameState::growth_inputs(rules)` is new and public
  in `src/town/growth.rs` (your `inputs`, by `TownId`): the computer's turn start adds the next
  week's growth (`h3_towns::growth`) to a town's available creatures from the week's fifth day
  (`ai_resource_weights` 0x428740 over `town_dwelling_growth` 0x5BFB60). Three of your tests'
  builders are `pub(crate)` now (`towns_core_pack`, `town_pack`, `rules_with_adventure` in
  `src/town/tests.rs`) for the computer's tests. The weights' rate counts the towns whose
  buildable mask holds the Marketplace by T56's role `marketplace` (E31 T2e; the request is
  dropped).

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
- 2026-11-23 (the adventure lane, E08 T141a, `adventure/e08-t141a`, `cross-lane` with the user's
  consent, E08 decisions 412, 413; **in your paths, for your review**): the Prison. (1) The pool:
  `GameSetup::prisoners` are `GamePrisonerSetup`s (the body read as a placed hero's): `HeroPool::new`
  takes each `hero_type` as a prisoner's (TWN-SET-005 kept), `GameSetup::validate` refuses a
  prisoner's type the ruleset lacks, a placed hero's or an earlier prisoner's
  (`GameSetupError::PrisonerType`), each prisoner is a hero of the store after the build's heroes
  with its type's record (`set_record`), and the freeing calls the new `HeroPool::free_prisoner`
  (taken, the colour's bit added); `import::town::pool` no longer reads the bodies (its third
  output gone). `town::rows::most_heroes` and `TavernHeroView::new` are `pub(crate)`. (2) **Each
  player's list of heroes** (GAM-HER-003): `HeroOnMap::listed`, kept by the adventure in your
  `town::rows` (`arrive` puts a hero last, `enter` and `swap` take the visitor out first, as the
  original's `town_garrison_to_visitor`, `town_visitor_to_garrison` and `town_swap_heroes`) and in
  `place_hired` through `arrive`; a hired hero's literal in `h3-game`'s `town/hire.rs` gives
  `listed: 0` (replaced). The Thieves' Guild's best hero row takes the first strictly greater in
  the original's list order (survey `E09-tavern.md` §3): `AdventureState::hero_list` now gives
  that order, if you want the row's tie-break to follow it (today by id). (3) Your tests:
  `town::tests` is `pub(crate)` with `towns_rules` and `towns_setup` (the game's prison tests use
  them); the tests with prisoners put a Prison on their maps (`crate::tests::imprison`, `held`);
  `custom.rs`' records moved one id up (the prisoner's record first). (4) `h3-map`'s
  `play.rs`: the town check now expects the week's start to fill every town's Vortex flag (T49a2's
  `Towns::start_week`, found by this branch's property run: the "rebuilt" check failed on it).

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
- (ADR-0013 point 13.6; E08 decision 199, A-30) The Castle's Lighthouse building (sea movement).
  Increment 7, the buildings for heroes and the map (decision 197).
- (adventure archive, 2026-10-14, T19a2b) The Necropolis buildings' +10/+20 % Necromancy
  (0x4E3CD0 with the building bits 0x66CE40, 0x66CE68). Increment 7, the buildings for heroes
  and the map (decision 197).
- (adventure archive, 2026-10-03, E04a T3b) Combination artifacts' costs (blank in the original):
  the Artifact Merchants. Increment 6, the town's trades (decision 197).
- (adventure archive, 2026-10-11, T8a; T34b) The new day's reveal around owned objects after a
  Cover of Darkness hid tiles (0x4C7BA0). Increment 7, the buildings for heroes and the map
  (decision 197).
