# Town lane — QUEUE

Pre-refined tasks of the town lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E09-towns.md` (increment 9, the inbox's other town rules and E09's last: refined
at T85, `TWN-Q51`, decisions 314 to 319; surveyed and designed at T86, `TWN-Q52`, decisions 320 to
331, Part K of `E09-design.md`); done tasks in `E09-log.md`; increments 1 to 8 (closed by
T10, T20, T30, T41, T51, T61, T72 and T85) in `E09-archive.md`. Each task's cut confirmed at its start; every entry's acceptance includes the
Definition of Done (`docs/05-testing.md`).

**E09 T87** (queued; Part K §174, decision 331): first the `shared/` pull request moving the
drafts `adr-drafts/0028-`, `0017-`, `0015-increment-9.md` into the ADRs (and deleting them); then
the RoE Conflux start narrowed to the empty set (§163: `h3-map`'s `import/town.rs` `starts`, map
import v38, TWN-SET-001 amended, TD-49 recorded; the rmg lane told), a town's hire closed after any
purchase (§168.4: GAM-DEC-008 amended, the computer's `Step::Close`, one golden re-recorded;
MCL-Q308), `AdventureState::merged_visitor` (§168.5: `AI-STUB-40` lifted, `TWN-QUIRK-41`), GAM-1-4's
sources (§168.6: TWN-VEW-004 `verified`). `cross-lane` (adventure, ai) with the user's consent at
its start.

**E09 T88** (queued): the town's names (§162; decision 321): `h3-harvest`'s `townname.txt`, each
record's `names`, the town part v13 (with §166's `castle_gate_computer_points`), `TownName` in the
state (town state hash v6, game state hash v49), the draw last on the setup stream, the view and
the wire (protocol +1), every golden rehashed; MCL-Q67 answered. `cross-lane` (battle, adventure,
server, map-client).

**E09 T89** (queued): the original computer's town rules (§164 to §167; decisions 322, 323): the
`shared/` flags `QuirkFlag(87)` `quirk.town.computer_town_exchange` and `(88)`
`quirk.town.capture_clears_for_human` first; `TWN-QUIRK-38`'s slips under AI-QUIRK-1's flag, each
after a blind re-read (the lot, the merchants' price, T-47, the gate's 100 points and no arrival),
the exchange (`TWN-QUIRK-40`), the capture's clear by teams (`TWN-QUIRK-42`); the policy switched in
the same pull request (CPU-TRD-004, CPU-TWN-023). `cross-lane` (adventure, ai, battle).

**E09 T90** (queued): `GameQuery::TownScreen` (§168.1, §168.2; MCL-Q300, -Q303) and
`TownCommand::Switch` (§168.3; MCL-Q304); protocol +1, replay format v40. `cross-lane` (server,
adventure, map-client).

**E09 T91a to T91f** (queued): E18's town tree (§169; decisions 316, 330): T91a CT-1 `shared/`, T91b
the part's tree, T91c the import's tables by edition, T91d the counts, T91e the view and the wire,
T91f the appends, the proof and the docs; SoD's bytes equal throughout.

**E09 T92** (queued): the audit of increment 9's exit criteria (§175); increment 9 and E09 closed
(the README's row, `BACKLOG.md`, the archive).

## Inbox

- 2026-12-10 (the ai lane, E31 T5h; **for your planning**): `QuirkFlag(87)` is taken: AI-QUIRK-6's
  `quirk.adventure.computer_bonus_first_six_colours` (`shared/e31-t5h`, #1611, merged; the
  registry's 88 positions, `faithful` re-hashed `0xe52558bfc834293f`). Your planned
  `TWN-QUIRK-40` (the town exchange, E09 T86's note to us) takes the next free position.
- 2026-12-10 (the ai lane, E31 T5h, `ai/e31-t5h`, `cross-lane` with the user's consent, AI-Q74;
  **informational**): each record's `[town.puzzle]` now carries `covers`, the view's tiles each
  piece's picture covers by the tile's centre pixel (`puzzle_mask_piece` 0x52C8B0), harvested from
  the pictures into `h3_towns::Puzzle::covers` (a mask a row; TWN-HBL-002, town ruleset part v13;
  absent in a pack, each rectangle's own, `PuzzleParams::covered`). The computer's Grail target
  reads them (CPU-STA-009); TWN-PUZ-002's human view is unchanged and could use them if a
  player's view should show the pictures' tabs as the original's look does.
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

- 2026-12-04 (the map client's sub-lane `map-client-sub2`, E24 M7 T1a1, docs only; **a question
  for your view, nothing to do now**): MCL-Q300 (`docs/OPEN-QUESTIONS.md`). The original's town
  screen draws the ship (20) while the Shipyard stands and a boat or a hero is on the town's boat
  spot (`town_ship_update` 0x5BF210, read by you at E09 T12a and T52); the engine derives no 20
  (T-27) and the view tells neither the spot nor what stands there. Recommended: a flag in
  `TownBuildings` (the owner's view) that tells it, with the server lane's wire (`cross-lane`);
  the town screen draws no ship meanwhile.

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
