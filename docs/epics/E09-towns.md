# E09 — Towns

Status: **in progress** (refined 2026-10-31 with the user, TWN-Q1; the town lane opened the same day). Increment 1 (towns on the map) closed on 2026-11-06 (T10; its scope, decisions 8–35 and tasks in `E09-archive.md`), increment 2 (construction with the town events) on 2026-11-11 (T20; decisions 36–63), increment 3 (growth, recruitment and the army rows) on 2026-11-15 (T30; decisions 64–97), increment 4 (the Tavern) on 2026-11-19 (T41; decisions 98–160), increment 5 (the mage guild) on 2026-11-24 (T51; decisions 161–195), increment 6 (the town's trades) on 2026-12-01 (T61; decisions 196–232), increment 7 (the buildings for heroes and the map, with the town's creature upgrade) on 2026-12-04 (T72; decisions 233–269), increment 8 (travel and the Grail) on 2026-12-10 (T85; decisions 270–313), all eight in `E09-archive.md`; increment 9 (the inbox's other town rules, the last) refined the same day (T85, `TWN-Q51`, decisions 314–319), its survey and design done by T86 (`TWN-Q52`, decisions 320–331); the position and the next task are in `docs/lanes/town/HANDOFF.md` and `QUEUE.md`. The record of every done task: `E09-log.md`.

## Goal

Towns as the original plays them, on the adventure map of E08: the town context in its own domain crate `h3-towns` (buildings and construction, growth and the available creatures, the mage guild, the market and the other services), the town as the adventure's map object (owner, garrison, visiting hero, entering, capture by siege), composed by `h3-game`. Built like E08: each increment is complete in structure (commands, validation, events, views, the env, replays, the gates) and grows the content; RoE, AB and SoD for what it builds (E11: the edition of the pack set). The first increment unlocks the shipped maps that wait only for towns: 128 of the 160 are refused today for a hero generated at a main town (`docs/formats/h3m.md`, "Import").

## Decisions at the refinement (2026-10-31, the user, TWN-Q1)

1. **A lane of its own, now.** E09 opens at once in a new lane `town` (code `TWN`), in parallel with the adventure lane's E08 (increment 9's rounds 6 to 8, then its sketched increments 10 to 12). Not chosen: E09 after E08's increment 9 with E08 closing (its increments 10 to 12 split between E09 and E12); after increment 9 with E08 kept open; after E08's increments 10 to 12.
2. **The crate `h3-towns`** (the user's name; ADR-level, the details in increment 1's ADR draft): a domain crate holding the town context's own state and rules (buildings, construction, growth, the available creatures, the mage guild, the market and the services). **The town as a map object stays the adventure's** (its tiles and entrance, owner and flag, garrison, visiting hero), as a mine and its guards; **`h3-game` composes** the visit, recruitment into an army, the town's part of the day and the week, and the siege's derived facts (ADR-0023). The ADR draft decides where the town's state lives in the game state (its fork and hash), its ruleset part and pack file, the seam types and the hero pool's home. Not chosen: a module inside `h3-adventure`, split out later; `h3-towns` owning the town's armies too.
3. **Ownership: town sub-paths** (`lanes.toml`). The town lane owns `h3-towns` and the town modules inside the adventure lane's crates by the longest match: `h3-adventure`'s and `h3-game`'s `src/town*`, `h3-map`'s `src/import/town*` and `src/writer/town*`; the town rules (`docs/rules/catalog/town.toml`), its quirks ledger `docs/rules/quirks-town.md`, E09's epic, surveys and experiments. Those crates' common parts (`lib.rs`, the state structs and hashes, the versions, the replays and the bot reports) stay the adventure lane's: the town lane changes them in a `cross-lane` pull request, merged in order with the adventure lane's (the second rebases and bumps again). The scoped verify `--scope town` runs the adventure lane's crates, replays and workloads too (`verify_with`). Not chosen: the town lane owning only `h3-towns` with every other change `cross-lane` by consent; the adventure lane building the map side from its inbox; increment 1 reordered to the town's own rules first.
4. **E08's sketched increments 10 to 12 stay E08's** (dwellings, random dwellings and the Refugee Camp with hiring, garrisons; creature banks; quests). The hire dialog and the weekly growth are built once, by whichever lane needs them first, and the other reuses them (a note in the other lane's inbox when they land). Not chosen: dwellings, hiring and garrisons moved to E09; E08 closing after its increment 9.
5. **Increment 1: towns on the map** (closed; `E09-archive.md`). Not chosen: the economy loop first (construction, growth, recruitment), capture and the main town's hero in increment 2; both in one increment.
6. **E09 also owns** (all four of the border topics offered): **the player's faction choice at the start and random towns** (class 77) resolved from it (otherwise E10's scenario setup); **Town Portal and Castle Gate** (the town-travel spell and the Inferno building; the other adventure spells stay unplaced, E08's "Not placed yet"); **the Grail** (obelisks, the puzzle map, digging and the Grail buildings); **the Tavern's information and the Thieves' Guild** (what a player learns of the others by taverns owned; a projection).
7. *Agent's calls (change freely):* each increment is built as E08's are: a survey (the code reading of `Heroes3.exe`, the wiki and VCMI, a census of the shipped maps), the ADR drafts with a design note and the cut, the user's acceptance before the build, an experiment batch for the readings at risk, the build in rounds, the replays and gates, an audit of the exit criteria; a user checkpoint per increment and the cut confirmed at each round, as a domain lane. The env plays a new town command in the same increment, `cross-lane` in the AI lane's paths (as E08 decision 203). Experiments are files `experiments/specs/E09-batch-<n><x>.toml`, called "batch TWN-<n>" in prose to keep them apart from E08's "batch E9". The computer player's town play is E10's and E13's.

## Increments (sketch; the order and the cut of each decided at its refinement, as E08 decision 48)

1. **Towns on the map** (closed 2026-11-06; `E09-archive.md`).
2. **Construction** (closed 2026-11-11; `E09-archive.md`).
3. **Growth, recruitment and the army rows** (closed 2026-11-15; `E09-archive.md`).
4. **The Tavern** (closed 2026-11-19; `E09-archive.md`).
5. **The mage guild** (closed 2026-11-24; `E09-archive.md`).
6. **The town's trades** (closed 2026-12-01; `E09-archive.md`).
7. **The buildings for heroes and the map, the creature upgrade** (closed 2026-12-04; `E09-archive.md`).
8. **Travel and the Grail** (closed 2026-12-10; `E09-archive.md`).
9. **The inbox's other town rules** (refined below, decisions 315 to 317; decision 272): the original computer's town rules, the client's town facts, the town's name drawn at the new game, E18's town tree last; E09 closes with it.

Citations written before decision 65 in the log, the archive, the surveys and the design note's Parts A to D: "increment 4" means today's 5 for the guild and 6 or 7 for a service, "increment 5" today's 8 (decisions 67, 162, 197). Written before decision 162 (T41): "increment 5" means 5 for the guild and 6 or 7 for a service, "increment 6" means 8. Written before decision 197 (T51): "increment 6" means 6 for a trading window and 7 for another service, "increment 7" means 8.

## Closed increments

Their scope, decisions and task lists are in `E09-archive.md` (cited as "E09 decision N"; `git grep -n 'decision 22' docs/epics/E09-archive.md`); increments 1's to 8's design notes stay in `E09-design.md` (decision 40; Parts A to J), the record of every task in `E09-log.md`. Decisions 1–7 above and those from 314 below stay here.

| Increment | Closed | Tasks | Decisions | Content |
|---|---|---|---|---|
| 1 | 2026-11-06 | T0–T10 | 8–35 | towns on the map: fixed and random towns imported and built, the players' factions and the starting-hero pick, the hero pool with the main towns' and the random heroes, the town's record and store, entering, capture and the siege with its facts from the town and the garrison's merge, the day's income with the silo, the views by the original's levels, batch TWN-1; all 160 shipped maps import and build |
| 2 | 2026-11-11 | T11–T20 | 36–63 | construction with the town events: the random dwellings tied to a town, the build command (`TownCommand::Build`: the owner in its turn, the hall's offer by the executable's closed requirement lists, the forbidden, one Capitol a player, the hordes as their upgrades, one a town a day, `Building.txt`'s costs), what a build changes of increment 1's reads, the Shipyard's water, the map's town events (their days, players and kinds, resources and buildings; their creatures `TWN-STUB-10`), the views and every viewer's changed view told, the env's build entry, the builds map and its replays, batch TWN-2 (TD-9, TD-11); all 160 shipped maps play their town events |
| 3 | 2026-11-15 | T21–T30 | 64–97 | growth, recruitment and the army rows: the part's roles `horde`, `portal`, `week_of` and `roe` with the growth's parameters, each town's fourteen counts and Portal (`TWN-QUIRK-8`), a dwelling's growth and first creatures, the week's kind from the towns' stream, the week and the month with a creature's and the Plague (`TWN-QUIRK-9`, `-10`), a neutral garrison's week, the Portal's draws, the town events' creatures, recruitment through the hire dialog, the town's two bars, the garrison hero (enter, leave, swap; its day, income and defence; `TWN-QUIRK-11`), the views, the env's `RECRUIT` and `TOWN_HEROES`, batch TWN-3; the census of the 160 maps to day 29 |
| 4 | 2026-11-19 | T31–T41 | 98–160 | the Tavern: the town part's tavern weights and the hire's price (part v7), each player's faction and two slots, the pool's offers and the records kept by type, the draw from the taverns' stream with the start's and the week's fills, the town's and the map Tavern's hire with the slot's replacement, a hero that leaves the game and a retreat's or a surrender's return (`TWN-QUIRK-12`), the tavern heroes' points and marks, the dismissal, the map's customised types, the Thieves' Guild by taverns owned and the Den of Thieves (`TWN-QUIRK-13`), classes 95 and 97, the views and the protocol, the env's `TAVERN_HIRE` and tavern answers, the taverns map and its replays, batch TWN-4; the census of the 160 maps' offers to day 29 |
| 5 | 2026-11-24 | T42–T51 | 161–195 | the mage guild: the town part's guild weights, the four roles, the slots, the book's price and the Vortex's factor (part v9), the map's town spell sets (import v28), each town's guild drawn at the build from the towns' stream (TD-25), what the guild shows with the Library, learning by the spell book and Wisdom with the Aurora set (`TWN-QUIRK-14`) at every trigger (TD-10, TD-27; `TWN-STUB-6`, `-15` lifted), the town screen's opening (`TownCommand::Open`) with the Mana Vortex, the spell book's purchase (`TownCommand::BuySpellBook`), the night's refill, the owner's guild view and the protocol, the env's `TOWN_OPEN` and `SPELL_BOOK`, the guild map and its replays, batch TWN-5; the census of the 160 maps' guilds and the start's learning |
| 6 | 2026-12-01 | T52–T61 | 196–232 | the town's trades: the town part v10 with the trade roles, the war machines and the Transformer's table, the combinations' costs (HER-ART-008), the Artifact Merchants' stock drawn at the new game and each month (`TWN-QUIRK-21`), the trader's count (`TWN-QUIRK-17`), `Market` opening E08's market decision at a town with the trades, the transfer, the creature sale, the merchants' purchase and the artifact sale (`TWN-QUIRK-15`, `-18`, `-20`), the Blacksmith and the Ballista Yard (`TWN-QUIRK-22`), the town's boat (`TWN-QUIRK-19`), the Magic University (`TWN-QUIRK-16`), the Skeleton Transformer (`TWN-QUIRK-23`), the views, the env's 42 entries and the protocol, the trades map and its replays, batch TWN-6; the census of the 160 maps' stocks, boat spots and counts |
| 7 | 2026-12-04 | T62–T72 | 233–269 | the buildings for heroes and the map, the creature upgrade: the town part v11 with increment 7's roles and the original ids, the buildings visited once and the Stables at the Vortex's triggers with E08's marks, T-29's refusal and fallback (`TWN-QUIRK-25`), the Thieves' Guild's tie, the Treasury (`TWN-QUIRK-27`), the Mystic Pond, the Lighthouse's towns (`TWN-QUIRK-24`'s flag), the Lookout's reveal at the build, the Necromancy's towns part, the Cover of Darkness's hide with `TilesHidden`, the town's creature upgrade (`TownCommand::Upgrade`, `TWN-QUIRK-26`), the views, the env's 14 `TOWN_UPGRADE` entries and the protocol, the hero buildings map and its replays, batch TWN-7; the census of the 160 maps' twelve buildings and upgradable stacks |
| 8 | 2026-12-10 | T73–T85 | 270–313 | travel and the Grail: the town part v12 (the Castle Gate's role, the owner's morale and luck, the factions' puzzles), the adventure part v29 (Town Portal bound, the Obelisk's kind and cap), the import v34 with `MapSetup::grail`, the core's `grail` flag; Town Portal's cast by mastery (`ADV-STUB-20` lifted), the Castle Gate (`TownCommand::CastleGate`, `TWN-QUIRK-29`'s flag), the Obelisks' marks and cap (`TWN-QUIRK-32`), the Grail's place drawn at the new game (`TWN-QUIRK-31`), the puzzle as a masked projection (`TWN-QUIRK-28`; the server's pictures), the dig (`AdventureCommand::Dig`, `ADV-STUB-23` lifted), the Grail's building with its ban and the owner's morale and luck (`TWN-QUIRK-36`'s flag, `TWN-STUB-2` lifted), the Grail lost by the side that did not win and sold for 1 unit (`TWN-QUIRK-30`), the Thieves' Guild's obelisks row, the views, the env's 24 entries and the protocol, the travel map and its replays, batch TWN-8; the census of the 160 maps' Grails and Obelisks |

## Increment 9 — the inbox's other town rules

Refined with the user on 2026-12-10 (T85; `TWN-Q51`, asked after the audit with a first look at the increment's ground). E09's last (decision 272): each rule built as increments 1 to 8 build theirs (commands, validation, events, views, the env, replays and the gates where it has them); most items are small and apart, so the first round is one task (decision 317). The audit of increment 8's exit criteria is in `E09-log.md` (T85).

**The ground at the refinement** (T85's first look at the inbox; detail in `E09-log.md`):

- *The original computer's town rules:* every player trades at the human's lot (`MarketParams::resource_lot`, ADV-MKT-002); the computer's lot (AI-Q47, `ai_market_trades` 0x42AC20; the user's answer a `faithful` quirk) is not built and the policy's trades (CPU-TRD-004) use the human's; no trade inside a dwelling's or a Refugee Camp's hire (E31 T4b, `AI-STUB-38`); one build a day for every player (TWN-BLD-004), a computer-only team's second day below Hard held by the policy's stand-in (E31 T3c, CPU-TWN-011); no artifact move between a town's two heroes outside a decision (AI-Q50, `AI-STUB-36`); the computer's Castle Gate jump past a failed purchase of building 22 and its Merchants' price trunc(cost / rate) not placed (E31 survey §3.6 rows 5 and 7; E12 decision 27).
- *The client's town facts:* nothing tells what stands on a town's boat spot (MCL-Q300); the growth's map parts (the Statue of Legion's share, the heroes' Legion pieces, the owner's dwellings) are in no view (MCL-Q303); `TownCommand::Open` learns and visits where the town screen's switch only learns (MCL-Q304); a town the map does not name has `Town.name` none and the client's own pick (MCL-Q67); `h3_adventure::town::merge` is crate-private (AI-STUB-40).
- *Review and sources:* E14 T7e's RoE Conflux start in TWN-SET-001 (an agent's call, not a reading); GAM-1-4's observation not entered on TWN-VEW-004 (E10 T5).
- *E18's town counts:* `MAX_CREATURE_LEVELS = 7`, `CREATURE_INDEXES = 14` and `Dwelling` / `Horde { level, upgraded }` in `h3-towns`, the import's nine factions, CT-1's `TOWN_GROWTH_LEVELS` in the core (survey `E18-extensions.md` §2 "town", CT-66 to CT-85; ADR-0031 point 7: a town's dwellings are lines and steps).
- *Waiting on it:* the ai lane's `AI-STUB-36`, `-38` and `-40` and the stand-ins of CPU-TWN-011 and CPU-TRD-004; the map client's for MCL-Q67, -Q300, -Q303 and -Q304; E34's and E35's eighth level and second upgrade.

### Decisions at the refinement (2026-12-10, the user; TWN-Q51)

314. **T85 whole** (the user at T85's start, `AskUserQuestion`; the agent recommended T85a, the audit and the closure, now and T85b, this refinement, next session): the audit with criterion 9's gap closed by a test, the closure and this refinement in one pull request, the README's row in a `shared/` pull request, as T72 (decision 270). Not chosen: T85a now and T85b later; T85a with the inbox's triage now, the refinement's decisions next session.
315. **Everything town-side** (`TWN-Q51`; recommended): decision 272's sketch (the computer's market lot, AI-Q47; a computer-only team's build every second day below Hard; the computer's artifact exchange in its own town, AI-Q50; the town's name drawn at the new game, MCL-Q67; E18's count rows; E14 T7e's RoE Conflux start for review) and the inbox's newer town items: MCL-Q300 (the ship on the boat spot), MCL-Q303 (the growth's map parts), MCL-Q304 (a switch learns without a visit), AI-STUB-40's public merged-visitor read, the computer's Castle Gate jump and Merchants' price (E31 survey §3.6 rows 5 and 7, E12 decision 27), the computer's trades inside a dwelling's or a Refugee Camp's visit (E31 T4b, the form of AI-Q47's trade), GAM-1-4's observation for TWN-VEW-004; E09 closes with only the standing notes in its inbox. Not chosen: the sketch with the client's facts alone (the computer's rows 5 and 7 and T4b's trades left to E31); the sketch alone.
316. **E18's town tree increment 9's last round** (`TWN-Q51`; recommended): the count rows CT-66 to CT-85 (a dwelling's line and step in place of its level and `upgraded`, the bounds from the town part, the import's and the writer's tables by edition), CT-1 in a small `shared/` pull request first, after the rules and the client's facts, with a design section of its own; the town state hash, the wire and the env's hire indexes move once there. Not chosen: an increment 10 of its own; out of E09, to the first extension epic that needs an eighth level or a second upgrade.
317. **The first round one task** (`TWN-Q51`; recommended): T86 the survey and the design together (the readings not made yet, VCMI and the wiki compared, the quirk calls, the design note's Part K with the ADR amendment drafts, the cut and the exit criteria) with one checkpoint before anything is built; the builds `cross-lane` with the user's consent at each task's start, as decision 274. Not chosen: the survey and the design as two tasks with two checkpoints (decision 273's shape).
318. **Criterion 9's gap closed by a test, `cross-lane`** (`TWN-Q51`; recommended): `h3-adventure`'s `state/tests/altar.rs` (the adventure lane's file) `twn_quirk_30_the_altar_takes_the_grail_for_no_experience_beside_another_artifact`, in T85's pull request labelled `cross-lane`. Not chosen: recorded as held by construction.
319. *Agent's calls (change freely):* TWN-DIG-001, TWN-GRB-002 and TWN-GRB-003 `verified` at the audit (rows TWN-8-5, -8 and -6 matched them, as an audit marked TWN-GRO-001); TWN-GRB-001, TWN-PUZ-002, TWN-HBL-002, TWN-VEW-007 and HER-ART-004 stay `implemented` (no row built the Grail's building by the hall or read the view or the part); criterion 9 read with decision 310 and row TWN-8-6 (the Grail leaves the game with the side that did not win; no record keeps it) and criterion 12's quirks as entered (`TWN-QUIRK-28` to `-33`, `-35`, `-36`; two flags; `-34` unused); the design note's Part K in `E09-design.md` from §161 (decision 40); the survey `docs/rules/surveys/E09-last-rules.md`; an experiment batch TWN-9 only for a reading at risk; the inbox's notes that increment 8 acted on or that only inform archived (`QUEUE-ARCHIVE.md`: E12 T13b, T4c, F5; E24 M8 T3b, M7 T4d2, T4d1, M6 T3a; the coverage tests; E31 T4d1c and T2k, built by the ai lane; E10 T13b, T10b2, T8b, T1b; CLT-Q40), the rest kept for increment 9; the server lane's `TWN-STUB-13` note and the client lane's API note stay standing.

### Decisions at T86's checkpoint (2026-12-10, the user; `TWN-Q52`)

Asked in three rounds after the survey `docs/rules/surveys/E09-last-rules.md` and the design note's
Part K (`E09-design.md` §161 to §176) were drafted; detail in Part K, the survey's §12 and
`docs/lanes/town/QUESTIONS-ANSWERED.md`.

320. **T86 whole, by sub-agents** (the user at T86's start; the agent had proposed T86a the survey
     and T86b the design): seven narrow jobs, two at a time, each one item's reading, its
     comparison with VCMI and the wiki and its drafts; the session merged them.
321. **The town's names in the packs** (recommended): the 144 names of `townname.txt` harvested as
     the heroes' (Q13), each record's `names`; an unnamed town's name drawn when the game is built,
     the setup stream's last draws; the state holds the list's place, the wire always a name
     (ADR-0028 point 2 amended). Not chosen: the place only, the text the client's; the client's
     pick as built.
322. **The original computer's town rules copied** (recommended): its Artifact Merchants' price,
     its Castle Gate jump's 100 points with no arrival's learning or visit, its artifact exchange in
     its own town, beside AI-Q47's market lot. Not chosen: its trades inside a hire as an engine
     rule (decision 325).
323. **Slips or fairness** (the user's rule, in place of the agent's per-rule flags): every rule for
     a computer player is either a slip, under the one flag for those (AI-QUIRK-1's
     `quirk.computer.original_ai_slips`), or a matter of fairness, a quirk with its own flag "the
     same way it was done for the battle AI" (BAT-QUIRK-27). The lot, T-47's one gold, the
     merchants' price and the gate's points are slips (`TWN-QUIRK-38`); the town exchange is
     fairness (`TWN-QUIRK-40`, `QuirkFlag(88)`).
324. **The build every second day is the computer's policy, not the engine's** (the user: "simply the
     policy of the weaker player, nothing the engine should even know about (any player may build
     once a day per town, whether they do that is their concern)"): TWN-BLD-004 unchanged;
     CPU-TWN-011 the ai lane's for good. Not chosen: the agent's draft of a count by difficulty and
     team.
325. **The computer's trades inside a hire: the policy trades first** (recommended): at a town
     window before the visit, the same amounts at the same lot; GAM-DEC-001 whole; `AI-STUB-38`
     narrowed to the order. Not chosen: a market trade taken with a hire open; `HireAnswer::Trade`.
326. **The RoE Conflux start narrowed** (recommended): an RoE player's Conflux main town adds Conflux
     only to an empty set of its eight bits (map import v38). Not chosen: E14 T7e's change kept;
     dropped.
327. **The town screen's facts by a query** (recommended): `GameQuery::TownScreen` for the ship
     (MCL-Q300) and the growth's map parts (MCL-Q303). Not chosen: view fields told by events;
     neither.
328. **`TownCommand::Switch` and a town's hire closed after any purchase** (both recommended;
     MCL-Q304, MCL-Q308, the latter added to decision 315's list).
329. **No batch TWN-9** (recommended): the slips built after a blind re-read (AI-QUIRK-1's rule),
     the exchange on E31's and T86's readings; rows TWN-9-1 to -7 kept as optional. Not chosen: the
     float row alone; rows 4 to 7.
330. **E18's town tree as planned** (recommended): lines and steps with SoD's bytes equal (no hash,
     replay, encoding or import version moves), CT-1 raising `TOWN_GROWTH_LEVELS` to 8 in one
     `shared/` pull request (`cross-lane`), `TownPatch`'s line appends proven by an 8th line on a
     synthetic pack. Not chosen: the appends left to E35; the town part re-encoded.
331. **The cut, the agent's calls and the ADR drafts accepted** (recommended): T87 to T92 (Part K
     §174), the exit criteria (§175), Part K §161's calls, the capture's same-day clear a fairness
     quirk read by teams (`TWN-QUIRK-42`, `QuirkFlag(89)`), the drafts
     `docs/lanes/town/adr-drafts/0028-`, `0017-`, `0015-increment-9.md` (moved into the ADRs by T87's
     `shared/` pull request). Not chosen: a stop for the user's review of the drafts first.

### Tasks (outline; queue entries in `docs/lanes/town/QUEUE.md`, each task's cut confirmed at its start)

- **T86** done (2026-12-10): the survey `E09-last-rules.md`, Part K §161 to §176, the ADR drafts,
  `TWN-Q52` (decisions 320 to 331); `E09-log.md`.
- **T87** done (2026-12-10): the ADRs moved (#1608, `shared/`), the RoE start narrowed (map import
  v38), a town's hire closed after its purchase, `merged_visitor` (`TWN-QUIRK-41`), GAM-1-4's
  sources; `E09-log.md`.
- **T88** done (2026-12-10): the town's names (TWN-NAM-001, `TWN-QUIRK-37`): the harvest, the
  part v14 (with `castle_gate_computer_points`), `TownName` (town state hash v6, game state hash
  v49), the draw last on the setup stream, the view, protocol v137, the map client's readers; every
  golden re-recorded; `E09-log.md`.
- **T89a** done (2026-12-10; the user cut T89 in two at its start): the `shared/` flags
  (`QuirkFlag(88)`, `(89)`, #1622), the capture's clear by teams (`TWN-QUIRK-42`, TWN-BLD-004
  amended), the town exchange (`TWN-QUIRK-40`, TWN-ROW-006, GAM-MAN-001/-002 amended); no version
  moved; `E09-log.md`.
- **T89b1** done (2026-12-10; the user cut T89b in two at its start): the gate's computer form
  (TWN-CGT-002, `TWN-QUIRK-38` entered with T-50, `TWN-QUIRK-39`), the market's three blind
  re-reads (T-45, T-46, T-47: all agree with the survey); no version moved; `E09-log.md`.
- **T89b2** done (2026-12-11; the user chose it whole): the market's slips (TWN-MKT-006,
  `TWN-QUIRK-38`: the lot, T-47's gain, the merchants' price; `Trader`, `MarketWindow::trader`),
  the policy switched (`POLICY_VERSION` 27); no golden or report moved; `E09-log.md`.
- **T90a** done (2026-12-11; the user cut T90 in two, one branch `town/e09-t90` and one pull
  request with T90b): the town screen's facts asked (TWN-VEW-008: `h3_game::town_screen`, the
  ship and the growth's parts; `GameQuery::TownScreen`, protocol v139); `E09-log.md`.
- **T90b** done (2026-12-11, on `town/e09-t90`, one pull request with T90a): the town screen's
  switch (TWN-GLD-005, -006: `TownCommand::Switch`, `guild::switch`, listed after the opening, no
  env entry), the replay format v40, the wire on v139; `E09-log.md`.
- **T91a** done (2026-12-14; the user took T91a and T91b in one session): CT-1, `TOWN_GROWTH_LEVELS`
  an engine capacity of 8 (`shared/` #1651, `cross-lane`); no version moved; `E09-log.md`.
- **T91b** done (2026-12-14): the part's tree (`CreatureLine`, `Dwelling`/`Horde { line, step }`,
  `week_of` a line, the compile, `[line, step]` in the packs, `h3-harvest`'s writer), the part's
  hash byte-equal, the interim bound `TWN-STUB-31`; CT-81 left to T91d (*agent's call*); no version
  moved; `E09-log.md`.
- **T91c** done (2026-12-14; the user took T91c and T91d1 in one session): the import's
  `TownFormat` by edition (CT-76 to -78, -80, -82; CT-83 noted), `SlotSet` a 64-slot capacity
  (`MAX_BUILDING_SLOTS`); no version moved; `E09-log.md`.
- **T91d1** done (2026-12-14): the counts' storage by line and step: the index from the part
  (`indexes()`, `index_of`, `line_step`), capacity 32 (`MAX_CREATURE_INDEXES`), the store and its
  hash (the part's first `indexes()` counts), `GrowthInputs`, CT-81 by the capacity; the interim
  bound `TWN-STUB-31` kept, the view and the wire on SoD's 14 (`TWN-STUB-30`); every SoD hash
  byte-equal, no version moved; `E09-log.md`.
- **T91d2a** done (2026-12-14; the user cut T91d2 at its start: the steps now, the lines next):
  the rules over a line's steps (growth and hire at the highest ever-built step, first creatures
  from the lower steps, the event's step, the upgrade's index set, `WeekKind::Of` a step array),
  the bound's steps half lifted (`TWN-STUB-31` the lines alone), `TWN-STUB-29`, the 3-step
  fixture; no version moved; `E09-log.md`.
- **T91d2b** done (2026-12-15; taken whole by the user): the rules over the lines (`MAX_LINES` 15
  and `TownCompileError::Capacity`, the level-keyed inputs by the level's first line under
  `TWN-STUB-28`, the events by line), `TWN-STUB-31` lifted, the 8-line and two-lines-one-level
  fixtures, a 3-step line through the game's commands; no version moved; `E09-log.md`.
- **T91e** done (2026-12-15; taken whole by the user): the view and the wire by the part
  (`h3_towns::Counts` in `TownBuildingsView` and the town screen, the wire's `TownBuildings::available`
  and `Week::Of::creatures` lists, `WeekKind::steps`, the map client's readers by the part's
  index), `TWN-STUB-30` lifted; protocol v141, no hash moved; `E09-log.md`.
- **T91f** done (2026-12-15; taken whole by the user; `cross-lane` battle): CT-75's appends
  (`TownPatch`'s lines and buildings, the record compiled again over the closures that wrote it),
  `synthetic-ext`'s level-8 line and dwelling appended to `vale` through the part's rules; the
  catalog's twelve rules by line and step, ADR-0028's amendment draft, E18's rows marked (the
  `shared/` pull request), the hota, wog and ai inboxes; no version moved; `E09-log.md`.
- **T92** the audit that closes increment 9 and E09.

## Risks

- **Two lanes in the same crates:** the town modules sit in the adventure lane's crates, and their common parts, versions and replays change in both lanes; merges in order, a rebase and a second re-recording when both bump. Check the adventure lane's open pull requests at the start of every task.
- **The size of the content:** nine factions of about forty buildings each, with requirements read from the executable; the harvest is in the battle lane's crate.
- **Editions:** the moat (ADR-0023), Conflux and the AB buildings, RoE's differences (E11).
- **The faction choice touches E10's scenario setup** (decision 6): the setup's faction per player is the seam; the rest of the scenario setup stays E10's.
- **Other lanes read the town:** the env (AI lane), the map client (E24 waits for towns), the server's wire for new commands and events; notes to their inboxes when a town change lands.
