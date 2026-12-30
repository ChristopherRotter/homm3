# Source surveys

Research notes compiled at the start of an epic, before rules are written. A survey collects labelled facts (original data, VCMI, wiki) and the disagreements between them; it is **input**, not a rule. A fact becomes binding only when a task turns it into a catalog rule with its sources and tests (`docs/rules/catalog/`). Surveys are not updated afterwards; the catalog, the quirks ledger and OPEN-QUESTIONS are.

## E04 (E04a T1, 2026-10-03)

| File | Contents |
|---|---|
| [E04-skills.md](E04-skills.md) | the 28 secondary skills: numbers per level, scope (E04a/b/c, outcome, adventure), mechanics of the battle skills, how Archery/Offense/Armorer enter the damage formula, applicability matrix |
| [E04-artifacts.md](E04-artifacts.md) | the 144 artifacts: table layout and AB/SoD differences, membership by expansion, the full table with VCMI's effects, an effect-kind vocabulary with counts, combination artifacts, side-wide and enemy effects |
| [E04-heroes.md](E04-heroes.md) | hero classes, heroes, membership by expansion (from the executable), the eight specialty kinds with formulas and counts, precision of the specialty terms |
| [E04-battle.md](E04-battle.md) | tactics, retreat, surrender, the battle outcome (experience, Necromancy, Eagle Eye, artifact capture), hero-run war machines, the hero's presence, an outline of what E04b and E04c need, the seam inputs |
| [E04-quirks.md](E04-quirks.md) | 22 documented original bugs in the E04 scope with a suggested class each — **for the user to classify** |

The skill, artifact and battle surveys were compiled by sub-agents and reviewed by the session that committed them; the wiki was read through a summarising fetch tool, so every wiki fact that ends up in a rule must be re-checked against the page (the surveys mark facts checked against raw wikitext). The executable facts are documented in [`docs/formats/installation.md`](../../formats/installation.md) §6–§7.

## E04b (E04b T1, 2026-10-05)

| File | Contents |
|---|---|
| [E04b-magic.md](E04b-magic.md) | just-in-time survey for ADR-0014 (Q41): the spell table and its decoded flags, casting by a hero (book, once per round, mastery, cost, mana), effect kinds and targeting, durations, the resolution order (immunity, resistance, Magic Mirror, damage modifiers), stacks created in battle, hidden obstacles, creature magic, quirks by task, disputes M-1 to M-6, experiment candidates for batch 2a. Per-spell numbers are left to the tasks. |

## E04c (E04c T1, 2026-10-13)

| File | Contents |
|---|---|
| [E04c-battlefields.md](E04c-battlefields.md) | just in time for the battlefield seam (BAT-Q37): the twelve special battlefields of the original (how each arises, terrain, effects), their effects compared across the code reading, the game's texts, VCMI and the wiki, the obstacles by battlefield (the executable's tables equal VCMI's), what the setup receives and who derives it, disputes D-1 to D-4, an outline of the sieges, experiment candidates |
| [E04c-sieges.md](E04c-sieges.md) | just in time for the siege seam (E04c T4, BAT-Q40): what the original's battle takes from a town (fort level, moat, turrets, the defending hero's and the stacks' town bonuses, controls, experience) and gives back, the siege's rule areas compared across the code reading, the game's tables, VCMI and the wiki, what the setup receives and who derives it, disputes D-5 to D-7, quirk candidate S-29 (the map format's branch), experiments |

## E08 (E08 T1b, 2026-10-09; adventure lane)

| File | Contents |
|---|---|
| [E08-adventure-core.md](E08-adventure-core.md) | movement points by army speed, step costs by terrain and road, the diagonal exception and the last step of a day, where a hero may step; fog of war (scouting radius, the reveal, the fringe); the day and its order; quirk candidates A-1 to A-3; simultaneous-turn contact rules (HD, HotA, VCMI) captured for later; disputes D-1 to D-4 and F-1 with the code readings that settle them (`ADV-Q3`–`ADV-Q5`); proposed rule ids |
| [E08-objects.md](E08-objects.md) | increment 2 (E08 T11a, 2026-10-12): the object classes in the map file and their census, the two visit modes and the "not from above" rule (the original's per-class settings), pickups (resource piles, random resources, campfires) and when they are drawn, the Cartographer, the observatories, Keymaster's tents, border guards and gates, the treasury and the starting resources by difficulty; what each viewer learns; quirk candidate A-5; the two pending decisions; disputes D-5 to D-7; proposed rule ids; the wiki read the same day, agreeing wherever it speaks |
| [E08-battles.md](E08-battles.md) | increment 3 (E08 T17a, 2026-10-13): wandering monsters in the map file and their census, aggression, random creatures and counts, guarded tiles and the step that starts a battle, the monster's answer (fight, join, pay, flee), the split into stacks seeded by the tile, the battle's seed and obstacles, after the battle (A-6), guarded piles, the heroes' details and custom experience, battles between two players' heroes, applying an outcome, what each viewer learns, the pending decisions, the user's calls sized, disputes D-8 to D-13 with a batch plan, proposed rule ids |
| [E08-progression.md](E08-progression.md) | increment 4 (E08 T24a1, T24a2a, T24a2b1 and T24a2b2, 2026-10-20; complete, its checkpoint ADV-Q15): experience to levels (the table, the steps × 1.2, the 32-bit wrap past level 74, the level limit), the level-up (one level at a time, its seed from the hero's seed byte and the level, the primary draw, the two offers with Wisdom and school guarantees, the human's answer and the computer's), compared with VCMI; levels at load (the placed hero's setup `placed_hero_setup` 0x4D8B30, the computer's choice; 0x486590 is a campaign's carried hero), the battle's levels, the rules that read the level; disputes D-14 to D-21, quirk candidates A-7 to A-10; the wiki on all of it (D-20 a conflict: the left offer at load); the census of the 160 shipped maps (heroes with an experience and their levels, no level limit, banned skills, the maps that import whole without the refusal); batch E4's plan, the proposed rule ids, a fresh agent's second reading (confirms; D-20's code side) |
| [E08-hero-movement.md](E08-hero-movement.md) | increment 5 (E08 T34a, 2026-10-21; its checkpoint ADV-Q20; batch E5 scored in §13 by T38): the day's land points, the step's price with Pathfinding, Nomads, Cursed Ground, flying and water walking, the pathfinder's passage and where a move may end, the scouting radius and its reveal, the census, batch E5's plan, the rule ids |
| [E08-army.md](E08-army.md) | increment 6 (E08 T44a, 2026-10-23; its checkpoint ADV-Q24): the army dialog when a joining group finds no room (a garrison exchange, the rest lost), meetings of a player's own heroes (the step's price, Scholar, the exchange screen), a hero's army (move, swap, merge, split and its bounds, dismiss, the last stack; A-15's 16-bit count, A-16), the formation and the tactics formation flag, the artifacts (19 positions, the ordered and rotating backpack of 64, what never moves, combinations, Titan's Thunder's book), the census, batch E6's plan, the rule ids |
| [E08-rewards.md](E08-rewards.md) | increment 7 (E08 T55a, in four parts, decision 125; done 2026-10-26): the census of the classes that hand a visiting hero something (by the part that reads them); treasure chests (the draw at a new game, the gold or experience choice, the full backpack, the tutorial), placed and random artifacts (the pool, the visit, the guarded artifact's question, the unreachable pickup conditions), Spell Scrolls, the monsters' artifacts; disputes D-29 to D-32. T55a2 (§6): the objects that teach (the once-per-hero marks, 32 bits per class; the primary skill objects, the Schools, the Learning Stone and the Tree, the Shrines' draw, the Witch Hut, the Scholar, the University, the Corpse, Wagon, Warrior's Tomb and Lean To); disputes D-33 to D-36, quirk candidates A-17, A-18. T55a3 (§7, decision 127): Pandora's Box, events and the Pyramid (the shared reward record, an event's firing and its stop, the reward routine's parts and order, the Pyramid's draw, guards and spell; the banks, the Refugee Camp and the quests placed in later items); disputes D-37 to D-40, quirk candidates A-19, A-20. T55a4 (§8 to §14, decision 128): the common rules (what a visit asks and refuses, what changes when, what a player knows, the hidden event's stop and the blind `Reach`, the commands and decisions), batch E7's plan (23 rows in two runs), the proposed rule ids, a fresh agent's second reading, the checkpoint's ADV-Q28 |
| [E08-sea.md](E08-sea.md) | increment 8 (E08 T66a, in two parts, decision 160; both done 2026-10-28): the census of boats, the coast and the sea's objects; the boats' records (64 at most, the type, owner and captain, gone with a defeated hero, none for a hero placed on water), boarding and landing (the step, the visit, the Admiral's Hat's proportion after the drop to 0, landing only on a free coastal tile, the guards), sailing (the price, Favorable Winds, the diagonal between two waters, the day's points at sea, what a boat visits, events on water, scouting, what another player sees), the writer's boat; disputes D-41 to D-44 (T66a1); the battle at sea (the deck, the two boats), the four sea pickups (Flotsam, Sea Chest, Shipwreck Survivor, Ocean Bottle), the interfaces, batch E8's plan, the proposed `ADV-SEA` ids, the second reading, D-45, A-27, A-28 and the checkpoint's ADV-Q32 (T66a2) |
| [E08-economy.md](E08-economy.md) | increment 9 (E08 T77a, in two parts, decision 194): T77a1 (§0 to §6, done 2026-10-30): the census of the owned classes (owners at load, the abandoned mines' resource sets, the Shipyards' boat tiles); the mine records shared with Lighthouses, class 220 as 53.7, the owner at load, the flag (radius 3 for the team), who flags what, a player's defeat, a hero on an entrance, what a viewer sees; the mine's visit, its guards' battle and field, Leave Guards, the abandoned mine's draws, the income table; the Lighthouse's visit and bonus; the Shipyard's boat tile fixed at load, its visit, price and refusals, its use without a visit; disputes D-47, D-48, quirk candidates A-29 to A-31. T77a2 (§7 on): the day's start and the week, batch E9's plan, the ids, the second reading, the checkpoint's ADV-Q37 |
| [E08-dwellings.md](E08-dwellings.md) | increment 10 (E08 T88a, whole, 2026-11-03; its checkpoint ADV-Q42): the census of the dwellings 17 and 20, the random dwellings 216–218 and the Refugee Camp 78 (owners at load, the faction sets and levels, 206 random dwellings in scope); the dwelling record and its counts and guards at load (3 × growth of level 5+); the random dwellings' resolution (faction, level, creature, the dwelling kind, the template and the Angel Portal's move, A-34, A-35); the visit (allies, the guards unsplit and unowned, D-51; the flag; the free level-1 creatures, D-52); the hire dialog (the most a player may buy, the purchase, an ally's read-only); the week (counts set to the growth, guards renewed); the Refugee Camp; what a player sees; batch E10's plan, the proposed ids |
| [E08-teleporters.md](E08-teleporters.md) | increment 11 (E08 T98a, in two parts, 2026-11-05; its checkpoint ADV-Q45): the Subterranean Gates, Monoliths and Whirlpools: the channels, the jump and its drawn exit, the arrival, the reach and the paths, batch E11 |
| [E08-garrisons-bonuses.md](E08-garrisons-bonuses.md) | increment 12 (E08 T108a, in two parts, 2026-11-11; its checkpoint ADV-Q49; batch E12 scored in §15): the garrisons (the visit, the battle, the capture, the exchange, the passage) and the fifteen bonus visitables (the battle bonuses, movement and spell points, the Sirens), batch E12 |
| [E08-banks.md](E08-banks.md) | increment 13 (E08 T118a, whole, 2026-11-15; its checkpoint ADV-Q53): the creature banks (classes 16, 24, 25, 84, 85): the census, CrBanks.txt with the executable's creature tables, the draw at a new game, the two visit flows, the bank battle's flag and layout, the reward, what a viewer sees, D-65 to D-69, batch E13 |
| [E08-trades.md](E08-trades.md) | increment 14 (E08 T127a, in two parts, decision 363): T127a1 (§0 to §12, done 2026-11-18): the census of the seven classes (2, 7, 35, 99, 221, 106, 213), the trade window shared with the town's Marketplace and its five screens, the rates (values, binary32 factors, the rounding), the Trading Posts, the Freelancer's Guild, the Black Market's draw and purchase, D-70, D-71, A-46; T127a2 the Altar of Sacrifice, the Hill Fort, the War Machine Factory, batch E14 |
| [E08-spells.md](E08-spells.md) | increment 15 (E08 T137a, whole, 2026-11-21): the census of the Prison (62) and the Market of Time (50) and of the five spells' sources, the prisoner at load and the visit, the Market of Time's missing visit, casting on the map (the grounds, the mastery, the cost, the day's end), Summon Boat, Scuttle Boat, Fly, Water Walk, Dimension Door, the other four named, A-13's trade-off, D-75 to D-79, A-49 to A-54, batch E15 |

## E09 (E09 T1a1, 2026-11-02; town lane)

| File | Contents |
|---|---|
| [E09-towns.md](E09-towns.md) | increment 1 (towns on the map; E09 T1 in five parts, T1a, T1b and T1b2 each cut in two at its start): T1a1 (§0 to §3, done 2026-11-02): the census of towns on the 160 shipped maps (classes, factions, owners, alignment bytes, templates, main towns, allowed factions, buildings, garrisons, events, heroes in towns, the import's refusals with the town ones and random heroes cleared, random dwellings tied to towns); the players' factions at the start and a random town's faction (`load_town_body`), the random town turned into a town; disputes TD-1, TD-2, quirk candidate T-1. T1a2 (§4 to §6, done 2026-11-02): the heroes at the start (the pool, the starting-hero choice, one draw for the random hero and the main town's, the visitor, a hero in a town) and the towns' setup (garrisons, a neutral town's drawn one, the buildings); disputes TD-3 to TD-6, quirk candidates T-2 to T-4. T1b1 (§7 to §10, done 2026-11-02): the visit (a defended town visited from the neighbouring tile), the visiting hero, capture (the attacker outside after a siege), the change of owner and one Capitol per player, who defends (the garrison merged into a lone visitor's army), ADR-0023's facts from the town and the game's version; dispute TD-7, quirk candidate T-5. T1b2a (§11 to §13, done 2026-11-02; T1b2 cut in two at its start): a town's income (the highest hall, the Grail) and one Capitol per player after a capture, what another player sees (the picture, the hint, the cursor, the right-click by the viewer's taverns, team, Visions or Rogue), batch TWN-1's rows. T1b2b (§14, done 2026-11-02): the checkpoint's answers (`TWN-Q2`; the epic's decisions 8 to 16) |
| [E09-construction.md](E09-construction.md) | increment 2 (construction with the town events; E09 T12, cut in two at its start): T12a (§0 to §7, done 2026-11-07): the human's build through the hall (its slots and chains, a slot's state, the payment from the current player's treasury), the tests (buildable now, ever buildable, the computer's buy, one Capitol, the Shipyard's spot fixed at the start, the Grail's building), one a town a day (a computer-only team every other day on Easy and Normal), what a build does, the costs (`Building.txt`) and the nine factions' direct requirements, VCMI 1.7.5 and the wiki compared; disputes TD-9, TD-11. T12b (§8 to §12, done 2026-11-07): the town events (the map's one list, at the owner's turn start after the map's timed events; their buildings without requirement, forbidden, Capitol, cost or mark test; their creatures to the level's dwelling or lost), VCMI 1.7.5 and the wiki compared, the census of the 160 maps (forbidden buildings, custom sets, the town events by content, kind and day), dispute TD-12, quirk candidate T-8, the checkpoint's answers (`TWN-Q8`; the epic's decisions 41 to 44) |
| [E09-growth.md](E09-growth.md) | increment 3 (growth, recruitment and the army rows; E09 T21, kept whole at its start, done 2026-11-11): a dwelling's growth (the castle, the Statue and the Legion pieces, one horde, the external dwellings, the Grail), the week (its creature, the Deity of Fire, a neutral town's half), the month (a creature's doubling of the exact creature, the Plague), a neutral town's garrison week, the Portal of Summoning, a dwelling's first creatures and the events', recruitment into the garrison army (both creatures of an upgraded dwelling from one count), the town screen's two rows and the hero moves, what a garrison hero changes; VCMI 1.7.5 and the wiki compared, the census of the 160 maps, disputes TD-13 to TD-17, quirk candidates T-10 to T-13, batch TWN-3's rows, the army reference proposed to the adventure lane, the checkpoint's answers (`TWN-Q12`; the epic's decisions 68 to 73) |
| [E09-tavern.md](E09-tavern.md) | increment 4 (the Tavern; E09 T32, kept whole at its start, done 2026-11-15): the two offers a player and their draw (the native slot 0 by the player's faction, `HCTRAITS.TXT`'s weights, the other offer's class avoided), the week and the start, the hire in a town and at the map's Tavern (2 500 gold, 8 heroes on the map, a visitor refuses; the replacement at once with one creature), a hero that leaves the game (a retreated or surrendered hero back in its owner's tavern at once, what each keeps), the map's hero settings (customised types, masks, banned skills kept), the Thieves' Guild by taverns and the Den of Thieves; the SoD Conflux rule dead in this build; VCMI 1.7.5, the wiki and the manuals compared, the census of the 159 maps, disputes TD-18 to TD-21, quirk candidates T-14 and T-15, batch TWN-4's rows, the checkpoint's answers (`TWN-Q16`; the epic's decisions 103 to 107) |

## E10 (E10 T1a, 2026-11-27; adventure lane)

| File | Contents |
|---|---|
| [E10-teams.md](E10-teams.md) | increment 1 (E10 T1a, whole, decision 8; done 2026-11-27): the census of the 160 maps' teams, starts without a town and conditions; elimination (no hero and no town; the seven days, their count-down at each own turn's end and their boxes), a defeated player's leftovers (`player_defeated` read whole), when the game checks (the 37 calls, the turn points), the verdict (the viewing human's team, no human left), after the end; a removed player (the network's drop); what allies share (the fog, the marks, the ownables, the meeting's gifts, the towns, Town Portal, the views); the engine's 22 `allied` sites; VCMI 1.7.5 and the wiki, D-80 to D-84, A-55 to A-57, batch GAM-1's plan, the interfaces' sketch, the ids, T1b's nine questions |

## E12 (E12 T1, 2026-12-06; adventure lane)

| File | Contents |
|---|---|
| [E12-objects.md](E12-objects.md) | E12's one survey (T1, whole, decision 5: a sub-agent per family): §0 the refinement's census; §1 the quests (the record per object, the nine checks and three takes, the Seer's visit and reward, the deadline, the Quest Guard, the defeat records, the log, RoE's and AB's forms, the generated Seer); §2 the Eye and the Hut of the Magi, the Cover of Darkness, Visions, Disguise, View Earth and View Air (the views); §3 the Sign, the Sanctuary, every class of the shipped and generated maps (the scenery flag, the import's refusal); §4 the adventure inbox sorted (45 notes); §5 the four performance notes measured; §6 the synthesis (D-95 to D-97, A-68 to A-71, batch MOB-1's plan, T2's twenty questions, ADV-Q70); §7 the proposed cut |

## E16 (E16 M5 T15, 2026-11-13; server lane)

The server lane's survey lives with its epic (`docs/epics/E16*` is the lane's path); the clock is the host's policy, so it feeds no catalog rule.

| File | Contents |
|---|---|
| [E16-timer-survey.md](../../epics/E16-timer-survey.md) | the original's turn timer: the record and the eleven durations (humans only, never a campaign), when it starts, stops and pauses (every battle, a town screen's build; a load restarts the turn whole), the warnings' schedule and texts, the turn's end (a move finishes first; the screens and dialogs close, the message boxes answered by style or after 15 s, a two-picture box at random), the level-up's time (the turn's, 15 s, at once, unlimited after a battle), the "your turn" windows, VCMI compared, the comparison with SRV-Q31 and SRV-Q32 (SRV-Q33) |

## E18 (E18 T1, 2026-12-01; shared)

| File | Contents |
|---|---|
| [E18-extensions.md](E18-extensions.md) | the counts audit: HotA's and WoG's counts (towns, creatures, levels to 8, the town tree, heroes, classes, specialties, artifacts, skills, terrains, spells, war machines, map sides, formats, banks, objects, battlefields, vehicles) against every core crate; 118 findings CT-1 to CT-118 by lane (hard, soft, a port's), the town tree's shape (lines and steps), the new state seen in passing, the open points O1 to O4 (ADR-0031) and L1 to L9 (the lanes), the inbox rows per lane for T6 |

## E23 (E23 T1b, 2026-10-20; battle lane)

| File | Contents |
|---|---|
| [E23-battle-ai.md](E23-battle-ai.md) | the original's battle AI for E23's seam: the reading in one place (`installation.md` §7.34 to §7.46: two decisions per activation, the shooter, the walker, the creature casts, the difficulty's branches, the draws), the wiki and VCMI compared, 18 planned batch rows (4a the neutral side, 4b a computer hero's), the original's slips in its own estimates, the ADR draft's questions |

## E29 (E29 M1 T1, 2026-12-29; client lane)

| File | Contents |
|---|---|
| [E29-hd.md](E29-hd.md) | plain HD 5.8 on the SoD game: how it runs (its own copy of SoD 3.2, never the GOG build), its 84 features classed and placed by lane, the layouts' formulas and the 664-line threshold, what HD draws otherwise at any size, the 18 rules HD+ changes beside the quirks ledger, its art, the count; E33 has the multiplayer half |
| [E29-hd-places.tsv](E29-hd-places.tsv) | the 723 functions of the original HD changes, each with its hooks and patches by HD's module: ask it whether HD touches a function you read |

## E30 (E30 T1b, 2026-12-21; rmg lane)

| File | Contents |
|---|---|
| [E30-baseline.md](E30-baseline.md) | the original generator's layouts measured against E30's phase 1 objectives (RMG-AIM-001 to -012) over every template, size, level count and water, two players first; the ways of the connections against whether their zones meet; the original's time per map size; what the numbers say |
| [E30-look.md](E30-look.md) | how far a finished map is from the original generator's look, as one number (E30 T4a): the statistics, the distance, how well it tells damaged maps and phase 1's layouts, the critics, the integer form proposed for `h3-rmg` and what increment 4 has to decide |
| [E30-balance.md](E30-balance.md) | phase 2's strategic objectives (RMG-AIM-020 to -028, proposals) on the original's finished maps: by players, size, water and template; what is the template's nature and what the seed's luck; what moves together; the best of several maps, phase 2's bar; other judges, water, allies; the travel model against the game's pathfinding; what increment 4's refinement decides |

## E35 (E35 T1a, 2026-11-30; wog lane)

| File | Contents |
|---|---|
| [E35-wog.md](E35-wog.md) | increment 1: §1 the installed ERA 2.304 build (T1a): identity and hashes (`h3era.exe` is WoG's `H3WOG.EXE` on SoD 3.2's code), what ERA added and what was copied, the mods' order, the archives, the 14 changed and 26 new text tables with their columns, the WoGify dialog's 216 options and the 92 scripts' option numbers, the plugins and binary patches, what is not WoG, leads; §2 the sources and their licences (decision 7), WoG 3.58f's package, its installation, `h3wog.exe` (the same patched 3.2 base as `h3era.exe`, WoG's own section rebuilt), its 38 tables and 78 scripts against SoD's and ERA's, why it is not installed (T1b); §3 and §4 by T1c and T1d |
| [E35-wog-era-2.304-files.tsv](E35-wog-era-2.304-files.tsv) | the SHA-256 and size of every file copied from the installation (560) |
| [E35-wog-3.58f-files.tsv](E35-wog-3.58f-files.tsv) | the SHA-256 and size of WoG 3.58f's package (14 files) and of the 283 non-asset files inside its parts |

This index is a common path (`lanes.toml`): each lane adds its epics' sections.

## Disputes: input for experiment batch 1

*Batch 1a results (2026-10-03): `docs/epics/E04a-log.md`, "The design note at closure"; Q21, Q23, D1, S-01–S-04, OQ-4 (Ballista), H-1 and the Ballista's attack are answered there.*

*Batch 1b (2026-10-04): `experiments/specs/E04a-batch-1b.toml` stages every row marked 1b except D8 (the Cloak of the Undead King, an E08–E10 input), plus the commanded tent (T7b) and the Ballista's range penalty as the baseline for the Golden Bow. Results evaluated in `docs/epics/E04a-log.md`, "The design note at closure": D-1 (half, war machines included), D-2 (additive, single precision), D-3 (wiki), D-5 (no consent), D-6 (wiki), D-7 (per stack, rounded down), OQ-1–OQ-3, OQ-5, OQ-6, artifacts D1 (as our packs), open checks 1–2 and H-2 are answered there.*

Collected from the surveys; ids point into them. "Observable in SoD" means the user can settle it with a staged battle (E04a T2). Batch 1 is split (user, Q30): **1a** for T5–T7, **1b** for T8–T10. Reading the game's code is allowed as a last resort (Q29); the First Aid reading (installation.md §7.5) settles two rows.

| # | Question | Sources disagree | Needed by | Batch |
|---|---|---|---|---|
| Q23 + S-02 + H-3 | Damage rounding: exact integers or single-precision floats (also Armorer 94 vs 95, specialty rounding) | wiki example vs VCMI and our exact rule | T5, T6, T10 | **1a** (highest value: affects every damage number) |
| Q21 | Death stare: health of the new top creature | wiki vs VCMI | done (E03) | 1a |
| Q22 | Jousting: path length or start-to-end distance | wiki vs VCMI | done (E03) | 1a |
| Q26 | First Aid Tent without the skill: 1–25 random or fixed 10 | wiki vs VCMI; the exe code says random 1–25 (§7.5) | done (E03) | settled by code reading (§7.5) |
| skills D2, battle D-12 | First Aid with the skill: fixed 50/75/100 or random 1–50/75/100 | VCMI and the skill text vs wiki; the exe code says random 1..25 × (1 + level) (§7.5) | T7 | settled by code reading (§7.5) |
| skills D1, battle D-4 | Artillery at Basic: one or two Ballista shots | skill text vs wiki and VCMI | T7 | **1a** |
| S-01, battle D-8 | Ballista without an Ammo Cart: 24 shots or unlimited | VCMI and the creature table vs wiki | T7 | **1a** |
| battle D-1, skills D4 | Surrender cost: half or full recruitment cost | wiki vs VCMI | T9 | **1b** |
| battle D-2 | How Diplomacy and the Statesman's Medal combine | VCMI additive; others silent | T9 | 1b |
| battle D-5 | Can the opponent refuse a surrender? | wiki (yes) vs VCMI (no) | T9 (seam: offer and answer) | **1b** |
| battle D-6 | Shackles of War against a neutral stack | VCMI vs the artifact text and wiki | T9 | 1b |
| battle D-3 | Experience for killed war machines | VCMI vs wiki | T9 (outcome inputs) | 1b |
| battle D-7, skills D5 | Necromancy: per stack (rounded towards 1) or one sum | wiki vs VCMI | T9 (outcome inputs) | 1b |
| battle OQ-1, OQ-2 | Tactics: does a disabled Tactics still cancel; is placement a path or free; can war machines be moved | VCMI only | T8 | 1b |
| battle OQ-4 | May a hero-controlled Ballista or Tent wait or defend | VCMI only | T7 | 1a |
| battle OQ-5 | War machines of a defeated hero: lost or captured | VCMI only | T9 | 1b |
| battle OQ-6 | Is the +500 experience for a defeated hero raised by Learning | VCMI only | T9 | 1b (optional) |
| artifacts D1 | Angelic Alliance: which factions may mix | artifact text and wiki vs VCMI | T10 | 1b |
| artifacts D8 | Cloak of the Undead King at Basic Necromancy: Zombies or Walking Dead | artifact text vs VCMI and wiki | T10 (outcome) | 1b (optional) |
| artifacts open 1–2 | War machines get HP/speed from artifacts; Golden Bow on the Ballista | VCMI only | T7, T10 | 1a (optional) |
| H-1, S-03 | Catherine's and Roland's Swordsmen specialty | wiki vs exe table vs VCMI | T10 | 1a (optional) |
| H-2 | Xeron's +1 speed | wiki and VCMI vs the exe record layout | T10 | 1b (optional) |
| skills (open) | Hero attack in the Ballista: multiplier only, or also the attack advantage | VCMI does both | T7 | 1a |

Later batches (E04b, E04c): battle D-9 to D-11, artifacts D2 and D3, skills D6 and D7, S-07, S-13, S-21.
