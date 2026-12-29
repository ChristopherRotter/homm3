# Quirks ledger: adventure lane

Known differences between the original game's behaviour and a clean design, in the adventure lane's rules (map, movement, fog of war, objects, towns; the game's turns and calendar). Classes, the decision guide and profiles are in `docs/04-rules-and-sources.md` §4; the entry template is in `docs/rules/quirks-ledger.md` (the battle lane's ledger). Ids are `ADV-QUIRK-<n>` (`docs/08-work-process.md`, "Lanes").

A candidate becomes an entry here only once it is confirmed for SoD (by an experiment, by original data, or by a code reading that a second look confirms). Until then it waits in its survey and the engine implements the clean behaviour. `exploit-fix` entries need no confirmation.

## Entries

### ADV-QUIRK-1 — The fog's fringe shows what is drawn on hidden tiles
- Class: fix-optional (the survey's class, E08 decision 7; Q30's rule: confirmed 2026-10-11, not objected to at the T8a checkpoint)
- Context / rules affected: adventure, ADV-FOG-005 (the observation and the steps' viewers, E08 T8b1)
- Original behavior: the hidden tiles next to explored ones (the fringe, drawn half dark) show their terrain and the objects and creatures standing on them, though the player has not explored them; no path goes onto them (ADV-MOV-008).
- Intended/expected behavior: a hidden tile shows nothing of its content; the fringe's half-dark edge shows terrain, roads and rivers only (E08 decision 7).
- Impact: information: a player learns of objects, monsters and heroes one tile beyond its explored area, and sees a hero's step there.
- Community status: known; VCMI's pathfinder notes that objects are usually visible on the fog's border.
- Sources: the user's look in SoD (2026-10-11, survey `E08-adventure-core.md` §4: terrain, objects and creatures visible, no path onto a dark tile); heroes on the fringe show as creatures do (the user's choice for E08 T8b1, 2026-10-11, not looked at).
- Flag: `quirk.adventure.fringe_shows_objects`
- Defaults: faithful = on (terrain, roads, rivers, what objects cover there and the heroes standing there), strict-fixed = off (terrain, roads and rivers only, but a wandering monster: it guards the explored tiles beside it, and the guard shapes the player's paths there, so hiding it would leak it through the legal moves; E08 decision 40, the user, 2026-10-15, after the plans' view property found the leak in T20b3b1)
- Regression test: `crates/h3-adventure/src/observe/tests.rs` (E08 T8b1)
- Decided by / date: confirmed by the user 2026-10-11 (E08 T8a checkpoint answers); class as suggested; the flag with E08 T8b1

### ADV-QUIRK-2 — The diagonal exception ignores roads in its check but not in its cost
- Class: fix-optional (the user, 2026-10-11, ADV-Q3)
- Context / rules affected: adventure, ADV-MOV-006 (T7b)
- Original behavior: a diagonal step's cost depends on the hero's points left, compared with the source tile's plain terrain cost T (with Pathfinding), not with the step's own straight cost: with T ≤ points < T × √2 the diagonal costs only its straight cost, with points ≥ T × √2 it costs trunc(straight × √2). On a road the straight cost is the road's (50–75), so a road diagonal costs the road's straight cost with 100–141 points on grass but 70–106 with more, and the points left may still pay further road steps.
- Intended/expected behavior: the check compares with the step's own straight cost (VCMI `CPathfinderHelper::getMovementCost`), so the exception only helps when a full diagonal is unaffordable.
- Impact: gameplay-altering (small): an extra cheap road step at the end of a day.
- Community status: documented on the wiki (Movement, "one notable, complex and buggy exception").
- Sources: code reading 0x4B1740 (E08 T7a; `docs/rules/surveys/E08-adventure-core.md` §1.3), confirmed by an independent second reading (a fresh agent, 2026-10-10); wiki Movement (https://heroes.thelazy.net/index.php/Movement).
- Flag: `quirk.adventure.diagonal_check_ignores_roads`
- Defaults: faithful = on, strict-fixed = off
- Regression test: `crates/h3-adventure/src/movement/tests.rs` (E08 T7b)
- Decided by / date: confirmed 2026-10-10 (E08 T7a); classified by the user 2026-10-11

### ADV-QUIRK-3 — The diagonal exception forgets a native army's missing penalty
- Class: fix-optional (the user, 2026-10-11, ADV-Q3)
- Context / rules affected: adventure, ADV-MOV-004, ADV-MOV-006 (T7b)
- Original behavior: the exception's check uses the terrain's penalised cost T even when the whole army is native and the straight step costs 100; a native army on swamp (T = 175) with 100–140 points cannot make a diagonal step, which a clean check (against 100) would allow at the straight cost.
- Intended/expected behavior: the check compares with the step's own straight cost, native terrain included (VCMI).
- Impact: gameplay-altering (small): native swamp, snow, sand and rough armies lose the last diagonal of a day.
- Community status: documented on the wiki (Movement).
- Sources: as ADV-QUIRK-2.
- Flag: `quirk.adventure.diagonal_check_ignores_native`
- Defaults: faithful = on, strict-fixed = off
- Regression test: `crates/h3-adventure/src/movement/tests.rs` (E08 T7b)
- Decided by / date: confirmed 2026-10-10 (E08 T7a); classified by the user 2026-10-11

### ADV-QUIRK-4 — Neutral stacks before the first faction stack keep the native terrain
- Class: fix-optional (the user, 2026-10-11, ADV-Q3)
- Context / rules affected: adventure, ADV-MOV-004 (and the diagonal exception's check, ADV-MOV-006)
- Original behavior: the army's native terrain (0x44C590) walks the seven slots in order; each creature's native terrain is its faction's (0x643698), and a neutral creature reads the entry before the table, -1, which is also the "none yet" marker. So neutral stacks in slots before the first faction stack are skipped, and the first faction stack sets the terrain; any later stack whose terrain differs, a neutral one included, makes it none. [Peasants, Pikemen] walks grass at the native cost, [Pikemen, Peasants] does not.
- Intended/expected behavior: the penalty goes only when every creature is native (wiki Movement); a neutral stack anywhere cancels it (VCMI 1.7.5 `CGHeroInstance::getNativeTerrain`, neutral creatures native nowhere).
- Impact: gameplay-altering (small): the order of the slots decides a whole army's movement on its native terrain.
- Community status: not on the wiki's Movement page; VCMI does the clean rule.
- Sources: code reading 0x44C590 (E08 T7b; survey §1.2), confirmed by an independent second reading (a fresh agent, 2026-10-11); wiki Movement (https://heroes.thelazy.net/index.php/Movement); VCMI 1.7.5 `lib/mapObjects/CGHeroInstance.cpp` and `config/factions/neutral.json`.
- Flag: `quirk.adventure.native_skips_leading_neutrals`
- Defaults: faithful = on, strict-fixed = off
- Regression test: `crates/h3-adventure/src/movement/tests.rs` (E08 T7b)
- Decided by / date: confirmed and classified 2026-10-11 (the user, E08 T7b)

### ADV-QUIRK-5 — A battle's obstacles follow from its tile
- Class: fix-optional (the user, 2026-10-13, ADV-Q13: exploitable, if mildly)
- Context / rules affected: game, GAM-BAT-001 (the battle's setup from the adventure map; E08 T19a)
- Original behavior: before the battlefield and its obstacles are set up, `battle_side_setup` seeds the C runtime's generator with 110 291 x + 167 801 y + 81 569 (32-bit, the battle's tile, the level not included; 0x463A08, the coordinates from the position word at 0x4AE27C), so every battle on a tile gets the same obstacles whoever fights there and however often. One draw lies between, a shown battle's opening sound (`random(1, 8)`, 0x462AEF); a hidden battle (Quick Combat, GAM-BAT-017) skips it, so a tile has one layout for its shown battles and another for its hidden ones (`installation.md` §7.66).
- Intended/expected behavior: the obstacles are not known before the battle starts: drawn from the attacking player's stream, server-only (E08 decision 9).
- Impact: exploit (mild): a defending hero can pick the tile it stands on for a layout that suits its army; an attacker, or an agent that has learned the tile's layout over many episodes, knows the battlefield before it commits. In the original the same is learnable by reloading, which the tile seed was probably meant to make useless.
- Community status: not on the wiki's pages read (Wandering creature, Diplomacy); VCMI reproduces it (`BattleInfo::setupBattle` seeds its `RandGen` with the same expression).
- Sources: code reading 0x463A08 (E08 T17a, survey `E08-battles.md` §4.2), re-read with the call site's arguments 2026-10-13 (E08 T17b), every draw from the seed to the last obstacle 2026-12-28 (`installation.md` §7.66); VCMI 1.7.5 `lib/battle/BattleInfo.cpp`.
- Flag: `quirk.adventure.obstacles_from_tile` (flag 23 in `h3_content`'s registry, E08 T19a)
- Defaults: faithful = on (from the tile; since 2026-12-28, MCL-Q49, the original's own layouts: `h3_battle::generate_original_obstacles` makes the original's draws one by one, BAT-GEO-004; not in a ruleset without the `sod` pack, BAT-STUB-25), strict-fixed = off (the attacker's stream, the engine's draws)
- Regression test: `crates/h3-game/src/tests/battles.rs` (`the_obstacles_follow_the_tile_under_adv_quirk_5`; the strict draw in `a_visit_of_another_players_hero_opens_a_battle_both_own`), E08 T19a; the original's layouts, every recorded one: `crates/h3-pack-battle/tests/original_obstacles.rs` (the battle lane's inbox, 2026-12-28)
- Decided by / date: classified by the user 2026-10-13 (ADV-Q13; the epic's decision 26)

### ADV-QUIRK-6 — A monster's split follows from its tile
- Class: fix-optional (the user, 2026-10-13, ADV-Q13; its own flag, apart from ADV-QUIRK-5)
- Context / rules affected: adventure, ADV-MON-009 (the split into stacks; E08 T20b)
- Original behavior: `monster_battle` seeds the C runtime's generator with 248 071 x + 276 589 y + 310 111 z + 155 303 (the monster's visitable tile, 0x4AC580); the first draw moves the number of stacks by one (at most 20: one fewer; at least 80: one more), the second (at most 50) upgrades the middle stack of a town's unupgraded creature. With the armies' ratio, which picks the base number from a table, the split is a function of the tile and the two armies.
- Intended/expected behavior: the two draws come from the attacking player's stream, server-only; the table by the armies' ratio stays.
- Impact: exploit (mild): a player can work out the exact stacks before it attacks and tune its army (the ratio) to get a split it likes; a re-visit always splits the same way.
- Community status: known: the wiki says the split varies but "is not random"; VCMI reproduces the first draw exactly (`hashByPosition`) and approximates the second (D-11).
- Sources: code reading 0x4AC580 (E08 T17a, survey `E08-battles.md` §4.1), confirmed by an independent second reading (a fresh agent, 2026-10-13); wiki Wandering creature (https://heroes.thelazy.net/index.php/Wandering_creature); VCMI 1.7.5 `lib/mapObjects/CGCreature.cpp`.
- Flag: `quirk.adventure.split_from_tile` (flag 24 in `h3_content`'s registry, E08 T20b2)
- Defaults: faithful = on, strict-fixed = off
- Regression test: `crates/h3-adventure/src/split/tests.rs` (the tile's generator), `crates/h3-game/src/tests/monsters.rs`, `a_monster_fights_split_by_its_tile_and_the_system_plays_its_side`
- Decided by / date: classified by the user 2026-10-13 (ADV-Q13; the epic's decision 26)

### ADV-QUIRK-7 — A monster that survives a battle loses its upgraded stack's survivors
- Class: fix, no flag (the user, 2026-10-13, ADV-Q12; the epic's decision 23: "A-6 always fixed")
- Context / rules affected: adventure, ADV-MON-010 (after a monster's battle; E08 T20b2)
- Original behavior: after the battle `monster_battle` counts the survivors of the monster's own creature only (`army_count_of_type`, 0x44ADC0, written back at 0x4AC905), so the survivors of the stack the split upgraded (ADV-MON-009) vanish when the hero loses or retreats.
- Intended/expected behavior: every survivor counts as the monster's creature (as VCMI turns upgraded survivors back into the base creature and keeps them); the next battle splits the whole count again.
- Impact: gameplay-altering (small): a lost or fled battle shrinks the monster by the upgraded stack's survivors.
- Community status: known: the wiki ("A bug removes troops equal to the upgraded stack's size from the wandering army when a hero is defeated or retreats").
- Sources: code reading 0x4AC580 (E08 T17a, survey `E08-battles.md` §4.3, A-6); observation `experiments/results/E08-batch-3b.md` E3-4, E3-4c, E3-5 (E08 T22b: 30 Pikemen split with 7 Halberdiers left 23 Pikemen after a retreat, three times; the next battle split the 23 into 12 Pikemen and 11 Halberdiers); wiki Wandering creature (https://heroes.thelazy.net/index.php/Wandering_creature); VCMI 1.7.5 `lib/mapObjects/CGCreature.cpp` `battleFinished`.
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-adventure/src/state/tests/answers.rs`, `a_monsters_battle_leaves_its_survivors_or_removes_it_with_its_treasure`
- Decided by / date: the user, 2026-10-13 (ADV-Q12; decision 23)

### ADV-QUIRK-8 — A map's tight formation reaches no hero
- Class: fix, no flag (the user, 2026-10-20, at E08 T22a3's end, decision 46: once a code reading confirms the reset for every hero; confirmed by E08 T22b's reading)
- Context / rules affected: game, GAM-BAT-001 (each side's formation in a battle's setup); the import's formation (`docs/formats/h3m.md`, "Import"); BAT-SET-001 places the armies by it
- Original behavior: the map file gives each placed hero a formation (loose or tight), but the placed hero's setup (`placed_hero_setup` 0x4D8B30; read as 0x486590, `carried_hero_setup`, a campaign's carried-over hero's, until E08 T24a2a: survey `E08-progression.md` §3.1, which found the same on the placed hero's path), which fills every placed hero from the map's record, never writes the hero's formation bit (bit 0 of +0x48), so every hero starts loose, whoever owns it, until its player changes it on the hero screen (whose buttons clear and set the bit, 0x4DD577, 0x4DD587). Observed in batch E3c (E3-9): Blue's human hero, tight in the map, defended loose (hexes 15, 49, 100, 151, 185). Besides, the battle reads the bit only for a human player's side (0x463679): a computer player's hero always fights loose.
- Intended/expected behavior: the hero keeps the map's formation and fights in it (the engine's import and battle setup, unchanged).
- Impact: gameplay-altering (small): a map maker's tight hero fights loose until its player changes it; one shipped hero is tight (survey `E08-battles.md` §6.4).
- Community status: not found on the wiki; VCMI 1.7.5 resets every hero to loose at the start (`CGHeroInstance::initHero`, `setFormation(LOOSE)`), as the original behaves.
- Sources: code reading 0x4D8B30 (survey `E08-progression.md` §3.1; first read at 0x486590), 0x463600 (0x463652 to 0x463740), 0x4DD2D0 (E08 T22b, survey `E08-battles.md` §6.4); observation `experiments/results/E08-batch-3c.md` E3-8 (E3-9's formation); VCMI 1.7.5 `lib/mapObjects/CGHeroInstance.cpp` `initHero`.
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-map/src/tests/import.rs`, `a_placed_heros_customisations_and_formation_carry_over`; `crates/h3-adventure/src/command/tests.rs`, `a_step_toward_another_players_hero_visits_it_and_starts_a_battle` (the defender's tight formation in the battle's start)
- Decided by / date: the user, 2026-10-20 (decision 46; the reading E08 T22b)
- Closed with it (E12 decision 87, ADV-Q76, 2026-12-21; A-80, design note `E12-design.md` §63): a computer's side fights loose whatever its hero's formation (0x463679) under AI-QUIRK-1's flag, built by E12 T41 (`ADV-QUIRK-92`, GAM-BAT-001); with the flag off, and for a human's side, the hero's formation as here.

### ADV-QUIRK-9 — A level's draws follow the hero's seed byte and the level
- Class: fix-optional (the user, 2026-10-20, ADV-Q15, D-14: `faithful` reseeds the original's generator per level, `strict-fixed` draws from the owner's stream; the epic's decision 55)
- Context / rules affected: game, GAM-HER-002 (the level seed and where a level's draws come from; E08 T29); heroes, HER-LVL-002 (the original's generator, E08 T27); the levels at load (GAM-SET-002) and a level-up in play (GAM-DEC-002, E08 T30)
- Original behavior: `hero_level_up` (0x4DA720) reseeds the C runtime's `rand` for every level with 214 013 L + 156 823 S + 154 079 (0x4DA801 to 0x4DA830), L the new level and S the hero's seed byte (+0x8F), which `new_game_heroes` draws once per hero with `random_between(1, 255)` (0x4BFEC2) and no code of the level-up writes. A level's primary skill and offers are a function of S, L, the class, the hero's skills and the two offer counters: reloading a game, or reaching the level by another gain, gives the same offers, and whoever knows S predicts every level.
- Intended/expected behavior: unclear; a fixed sequence per hero is how the wiki states the rule. For self-play it makes the offers predictable from a hidden byte: `strict-fixed` draws a level from the owner's stream in play and from the setup stream at load.
- Impact: gameplay-altering in what can be predicted (the offers follow S); harmless to the state. S is server-only in every profile (ADR-0017 point 5): never in an observation or event.
- Community status: known: the wiki ("The random seed for offering skills is separate for every hero and is fixed at the start of the scenario", https://heroes.thelazy.net/index.php/Secondary_skill; survey `E08-progression.md` §5.1); VCMI 1.7.5 draws from a randomizer per hero type seeded from the game's generator at its first use, which repeats on a reload but not when other draws change its order (survey §2.6).
- Sources: code reading (E08 T24a1, confirmed by T24a2b2; survey `E08-progression.md` §2.2, §9); the wiki and VCMI as above. Observed in SoD by batch E4 (E08 T33; `experiments/results/E08-batch-4a.md` and its runs, `-4b.md`): the seed bytes read from the game's memory gave every level of 66 heroes, at load and in play.
- Flag: `quirk.adventure.level_up_from_seed` (flag 27 in `h3_content`'s registry, E08 T26b), read by the game (E08 T29)
- Defaults: faithful = on (the original's draws), strict-fixed = off (the streams)
- Regression test: `crates/h3-heroes/src/tests/level.rs`, `batch_e3c_e3_6_levels_a_death_knight_from_its_seed` (the generator); `crates/h3-game/src/tests/levels.rs`, `in_faithful_the_levels_at_load_follow_the_heros_seed` and `in_strict_fixed_the_levels_at_load_draw_from_the_setup_stream` (the game's source, E08 T29)
- Decided by / date: the user 2026-10-20 (ADV-Q15; the epic's decision 55)

### ADV-QUIRK-10 — The Elementalist levels as a might class
- Class: fix-optional (the user, 2026-10-20, ADV-Q15: `faithful` keeps SoD's 6 and 4, `strict-fixed` gives the magic classes' 3 and 3; the epic's decision 55)
- Context / rules affected: heroes, HER-LVL-004 (Wisdom and a magic school due after the class's intervals; built with E08 T27); a data quirk (ADR-0007, amendment E04b T8e)
- Original behavior: `hero_secondary_offer` (0x4DAD00) takes a class's intervals from the list at 0x4DAD74: Wisdom 3 and schools 3 for the classes 1, 3, 5, 7, 9, 11, 13 and 15 (Cleric to Witch), else 6 and 4. The list stops at the RoE classes, so the Elementalist (17), a magic class, is offered Wisdom and the schools on the might classes' intervals; the Planeswalker (16) is might either way.
- Intended/expected behavior: the Elementalist levels as the magic class it is, 3 and 3 (as VCMI and HotA).
- Impact: gameplay-altering (small): an Elementalist is offered Wisdom and the schools less often; no shipped map levels an Elementalist at load (survey `E08-progression.md` §6.1).
- Community status: known: the wiki ("The only exception is the Elementalist class, to which are considered Might heroes by the levelling system"); HotA made it level as a magic class; VCMI 1.7.5 gives it 3 and 3 by its class's affinity (D-16).
- Sources: code reading 0x4DAD74 (E08 T24a1, survey `E08-progression.md` §2.4), confirmed by the second reading (§9); observed in SoD by batch E4's E4-3 (E08 T33): twelve Elementalists levelled to 3 in play, none offered Wisdom outright; wiki Secondary skill (https://heroes.thelazy.net/index.php/Secondary_skill), Hero class (https://heroes.thelazy.net/index.php/Hero_class); VCMI 1.7.5 `lib/mapObjects/CGHeroInstance.cpp` (`maxlevelsToWisdom`, `maxlevelsToMagicSchool`).
- Flag: `quirk.content.elementalist_offer_intervals` (flag 28 in `h3_content`'s registry, E08 T26b), a data quirk: the `ab` pack keeps the executable's `offer_intervals = [6, 4]` and a `[[hero_class_override]]` gated by the flag gives `[3, 3]` (the harvester's gap-fill `data_quirks.class_intervals`)
- Defaults: faithful = on (6 and 4), strict-fixed = off (3 and 3)
- Regression test: `crates/h3-pack/src/tests.rs`, `the_harvested_level_data_and_the_elementalists_intervals`; `crates/h3-harvest/src/tests.rs`, `harvests_data_quirk_fixes`; the offers that read the intervals (E08 T27): `crates/h3-heroes/src/tests/level.rs`, `wisdom_and_a_school_are_offered_after_the_class_intervals`
- Decided by / date: classified by the user 2026-10-20 (ADV-Q15; the epic's decision 55)

### ADV-QUIRK-11 — Levels past 74 wrap, and the experience overflows
- Class: exploit-fix (no flag: the user, 2026-10-20, ADV-Q15, A-7 always fixed as HotA's fix; the epic's decision 55)
- Context / rules affected: heroes, HER-EXP-002 (E08 T27)
- Original behavior: the thresholds beyond level 12 grow by a truncated × 1.2 in 32-bit sums: level 76's wraps negative, so from level 75's threshold (1 810 034 207) a hero is level 88 at once, then 100, 108, … 6 424; at 2³¹ − 1 experience no threshold exceeds it and the level loop never ends (the game hangs); the gain adds without a bound, so past 2³¹ − 1 the experience turns negative and the level-up lowers the hero to level 0.
- Intended/expected behavior: level 74 is the highest; the experience is at most level 75's threshold − 1 (1 810 034 206), where every gain saturates.
- Impact: state-corrupting (wrapped levels, a hang, negative experience); reachable only by huge experience (no shipped map's hero starts near it, survey §6.4).
- Community status: known: the wiki (Experience: level 88 after 75, "the final usable level is level 6424"); HotA fixed it at 74.
- Sources: code reading (E08 T24a1, confirmed by the second reading T24a2b2; survey `E08-progression.md` §1.2, §9); wiki Experience (https://heroes.thelazy.net/index.php/Experience).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-heroes/src/tests/level.rs`, `experience_gives_the_originals_levels_up_to_74`, `a_gain_stops_at_the_bound_and_the_scenarios_level_limit`
- Decided by / date: the user 2026-10-20 (ADV-Q15; the epic's decision 55)

### ADV-QUIRK-12 — A level limit above 75 caps at a wrapped threshold
- Class: exploit-fix (no flag: the user, 2026-10-20, ADV-Q15, A-8 always fixed; the epic's decision 55)
- Context / rules affected: heroes, HER-EXP-003 (E08 T27)
- Original behavior: `hero_gain_experience` (0x4E33B0) computes the cap of the scenario's level limit as the level loop does; for a limit above 75 the 32-bit sums wrap, so 92 of the limits 76 to 255 give a negative cap (any gain then sets the experience to that negative number and gives no level) and the others a threshold unrelated to the limit (80: level 63's).
- Intended/expected behavior: a limit of 0 or above the highest level (74) is no limit; the cap is then the bound (ADV-QUIRK-11).
- Impact: state-corrupting (negative experience); no shipped map has a level limit (survey §6.2).
- Community status: not documented (the wiki has no page on the level limit).
- Sources: code reading (E08 T24a1, confirmed by T24a2b2; survey `E08-progression.md` §1.3, §9).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-heroes/src/tests/level.rs`, `a_gain_stops_at_the_bound_and_the_scenarios_level_limit`
- Decided by / date: the user 2026-10-20 (ADV-Q15; the epic's decision 55)

### ADV-QUIRK-13 — A primary skill wraps at 128
- Class: exploit-fix (no flag: the user, 2026-10-20, ADV-Q15, A-9 always fixed; the epic's decision 55)
- Context / rules affected: heroes, HER-LVL-001 (E08 T27)
- Original behavior: a level-up adds 1 to the signed byte of the primary skill (+0x476 + skill, 0x4DA8F7), which holds the worn artifacts' bonuses too and has no upper bound: 127 + 1 becomes −128; the readers clamp to 0–99.
- Intended/expected behavior: the gain saturates at the ruleset's `primary_max` (99) on the base the engine keeps without artifacts; the effective skill (base + artifacts, clamped by its readers) is the original's at every value below the wrap.
- Impact: state-corrupting past 127 (a skill turning negative); reachable only past 99 with artifacts (no shipped map's hero starts near it, survey §6).
- Community status: known in part: the wiki (Primary skill: "The upper limit is 99. At 129 the skill value is reset to 0", which does not fit the byte's wrap at 128, survey §5.1).
- Sources: code reading (E08 T24a1, confirmed by T24a2b2; survey `E08-progression.md` §2.3, §9); wiki Primary skill (https://heroes.thelazy.net/index.php/Primary_skill).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-heroes/src/tests/level.rs`, `a_level_is_checked_and_applied`
- Decided by / date: the user 2026-10-20 (ADV-Q15; the epic's decision 55)

### ADV-QUIRK-14 — Withdrawn (was: the computer's terrain shares count only the coast)
- **Withdrawn** (the user, 2026-10-22, ADV-Q22; the epic's decision 85; removed from the rules by E08 T38b). T25 read the tile flag `0x40` (+0xC) that `ai_map_terrain_shares` (0x52B9C0) tests as the map file's coast flag, so the shares would count the coast alone (ADV-Q17, decision 60: reproduced). E08 T38 found it means "no object blocks the tile": `map_tiles_load` (0x4FE220) sets it on every tile but rock, `tile_refresh_object` (0x505610) clears it where an object blocks the tile without an entrance there (survey `E08-progression.md` §10.3's correction). The original counts every tile no object blocks but rock, water included, which is no quirk: ADV-MAP-002 counts so (`crates/h3-adventure/src/state/tests.rs`, `the_terrain_shares_count_the_tiles_no_object_blocks`). The id is not reused.

### ADV-QUIRK-15 — A flight crosses unexplored tiles
- Class: **fix-optional** (the user, 2026-11-21, ADV-Q63, E08 decision 399; before: always fixed, provisional, the user 2026-10-22, ADV-Q20, ADV-Q21, A-13: "probably fix, but gameplay impacts have to be considered (wide obstacle ranges become impassable); perhaps deserves a compromise, like allowing to route to the closest unexplored, but free hex"; the epic's decisions 75, 78)
- Context / rules affected: adventure, ADV-MOV-009 with ADV-MOV-008 (E08 T41; both amended by E08 T142b)
- Original behavior: the pathfinder treats a tile the human player has not explored as one a flight passes over, never a stop (`pathfinder_expand` 0x4B2300, the fog test at 0x4B25D4 with the blocked tiles, after rock's: survey `E08-hero-movement.md` §3.1 points 1, 3), so a flying hero's path may cross the unexplored, refused only where the hidden tile is rock or (D-46, the same point's rows as the step up off a closed top) water an object is visited from, and priced by what lies there (a hidden tree at the fly price, hidden grass at the lesser walk's). A water walk never enters one (the fog test before water's).
- Intended/expected behavior (the compromise, increment 15's design note §11.1): an unexplored tile is assumed flyable, a pass priced as over a blocked tile (`StaticTile::HIDDEN`), never a stop, whatever lies there, and the step off it reads nothing of it; so the reach, a path's acceptance and its price depend only on what the player knows (ADR-0016 point 4, ADR-0017 point 8). The move walks the path step by step, each step revealing; the first step onto or off such a tile that the revealed tile forbids (rock, a step down onto an object not visited from above, water an object is visited from, a stop past an object's top) is not made: the move ends on the last stop node before it with the points left there (the start if none), the passes after it undone and free, their reveals kept and the tile that stopped it revealed, the rest of the path dropped (`AdventureOutcome::dropped`); a guard on that node attacks, nothing is visited (decision 407). Walkers, water walkers (D-78) and boats never enter an unexplored tile in either setting.
- Impact: information (the original's flights tell a player what hidden tiles are not, and their prices tell trees from grass); gameplay: under the compromise a flyer may aim at the unknown and, stopped by hidden rock, pays only to its last stop node while keeping the passes' reveals (a free probe the original does not give; design note §21, for T145's audit).
- Community status: not documented; VCMI 1.7.5 never paths through unexplored tiles (`evaluateAccessibility`).
- Sources: code reading (E08 T34a, survey §3.1, §3.2); batch E5's E5-9 (`experiments/results/E08-batch-5b.md`: the Angel Wings hero flew 13 tiles straight through an unexplored strip and arrived; the walker had no path; survey §13); batch E15's E15-13 (`experiments/results/E08-batch-15b.md`: a Fly hero's path of 11 marks through a hidden strip, 420 left: 100 from every free tile, 140 from the hidden tree) and E15-14 (a Water Walk hero got no path over hidden water: D-78, the reading); survey `E08-spells.md` §7.3, §13, §18.
- Flag: `quirk.adventure.flight_reads_hidden` (`FLIGHT_READS_HIDDEN`, `QuirkFlag(45)`; registered and in the profiles since E08 T140, read since E08 T142b)
- Defaults: on in `faithful` (the original's reach), off in `strict-fixed` (the compromise)
- Regression test: `crates/h3-adventure/src/state/tests/flight.rs`, `a_flight_passes_over_unexplored_tiles_but_never_stops_there`, `a_flight_over_a_hidden_strip_reads_it_or_assumes_a_pass`, `a_hidden_rock_refuses_the_flight_or_stops_it_on_its_last_stop`, `a_flight_stopped_before_any_stop_stays_and_keeps_its_points`, `a_flight_off_a_hidden_closed_top_is_checked_once_revealed`, `a_flight_stopped_on_a_guarded_tile_meets_its_guard`; `state/tests/sea.rs`, `a_flight_over_a_hidden_water_tile_an_object_is_visited_from_is_refused_or_stopped`; `state/tests/events.rs`, `an_event_before_the_compromise_s_stop_ends_the_flight_first`; the hygiene property `crates/h3-map/src/tests/view.rs`, `a_viewer_learns_nothing_it_cannot_see` (under `strict-fixed` a flight's legal moves never depend on a hidden tile; under `faithful` the comparison ends while a viewer's hero flies)
- Decided by / date: the user 2026-10-22 (ADV-Q20, ADV-Q21; the epic's decisions 75, 78), fixed by E08 T41; reclassified by the user 2026-11-21 (ADV-Q63, decisions 399, 407); both sides built by E08 T142b (2026-11-24)

### ADV-QUIRK-16 — Withdrawn (was: a flight from an inland tile costs the fly price)
- **Withdrawn** (the user, 2026-10-22, ADV-Q22; the epic's decision 85). T34a read the tile bit +0xC 0x40 that `step_cost` (0x4B1740) tests as the map file's coast flag, so a flight would cost the fly price from every inland tile, roads included (D-24, the flag `quirk.adventure.flying_inland_price`). Batch E5's E5-4 refuted it and T38 found that the bit means "no object blocks the tile" (survey `E08-hero-movement.md` §2.1 point 5): the lesser of the fly and walking prices from every free land tile is the original's rule, which ADV-MOV-009 builds in every profile. The flag's registry position 30 was retired in E08 T41's shared part; the id is not reused.

### ADV-QUIRK-17 — The drop to 0 forgets the artifacts' flying and water walking
- Class: fix-optional (the user, 2026-10-22, ADV-Q20, A-12; the epic's decision 75)
- Context / rules affected: adventure, ADV-MOV-006 with ADV-MOV-009, ADV-MOV-010 (E08 T41); ADV-MOV-018 (E24 M6 T9: the same price)
- Original behavior: after each step the move drops the points left to 0 when they are below the cheapest straight step from the new tile (`hero_move_step` 0x48084E → `cheapest_step_from` 0x4B1880), which it prices with the hero's own fly and water-walk fields (+0x112, +0x116: the spells'), not the level 3 that `hero_step_cost` (0x4B18C0) forces for Angel Wings and Boots of Levitation. So the drop prices a walking step for a hero with the artifacts: on Cursed Ground's swamp an Expert flyer with 100 to 174 points left loses them, though its next step costs 100 (survey `E08-hero-movement.md` §2.5).
- Intended/expected behavior: the drop prices the cheapest step with the hero's flying and water-walking levels, as its steps are priced.
- Impact: gameplay, rare: only where the walking price is above the artifacts' (Cursed Ground; a blocked tile or water flown over, where the walking cheapest is 100 and the fly price at the spells' levels above it, comes with the spells); no shipped hero wears Angel Wings (survey §7).
- Community status: not documented; VCMI has its own last-step rule (D-3).
- Sources: code reading (E08 T34a, survey §2.5).
- Flag: `quirk.adventure.drop_ignores_artifacts`
- Defaults: faithful = on (the walking drop), strict-fixed = off (`Pricing::left_after` with the hero's fly and water-walk prices)
- Regression test: `crates/h3-adventure/src/movement/tests.rs`, `the_drop_forgets_flying_and_water_walking_under_adv_quirk_17`
- Decided by / date: the user 2026-10-22 (ADV-Q20; the epic's decision 75); built by E08 T41

### ADV-QUIRK-18 — A grown scouting radius waits for the hero's next step
- Class: fix-optional (the user, 2026-10-22, at T34b's checkpoint: the original's way as a fix-optional quirk; the epic's decision 77, ADV-Q21)
- Context / rules affected: adventure, ADV-FOG-003 (E08 T40), with ADV-FOG-001
- Original behavior: a hero's scouting radius grown in the day (a level-up's Scouting, the Speculum or the Spyglass put on) reveals nothing until the hero's next step, which reveals with the new radius; a hero that does not move shows nothing new at later days either. No turn start reveals: `new_day` (0x4C7FE0) calls `reveal_owned` (0x4C7C50, around everything a player owns) only after `cover_of_darkness_hide` (0x4C7BA0) hid tiles, and `next_player_turn` (0x4C6FE0) reaches no reveal; `hero_level_up`, `hero_learn_secondary_skill` and the artifact moves call none (survey `E08-hero-movement.md` §1.4, §4.2).
- Intended/expected behavior: a grown radius shows by the next day's start: the adventure's start-of-day step reveals around every hero to its owner with its radius (VCMI reveals at once for a skill, nothing for an artifact; the wiki is silent: D-26).
- Impact: information: a few tiles at the edge of a hero's view revealed one day earlier for a hero that waits.
- Community status: not documented.
- Sources: code reading (E08 T34a, corrected by T34b's re-read of `new_day`; survey `E08-hero-movement.md` §4.2); batch E5's E5-10 (`experiments/results/E08-batch-5e.md`: no tile revealed after the battle's Scouting nor at day 2's start, the radius 6's tile after the first step; the Spyglass the same; survey §13); VCMI 1.7.5 `CGameHandler::changeSecSkill`.
- Flag: `quirk.adventure.radius_waits_for_a_step`
- Defaults: faithful = on (no start-of-day reveal), strict-fixed = off (`AdventureState::start_day` reveals around every hero at each new day's start, after the calendar; on day 1 it adds nothing)
- Regression test: `crates/h3-adventure/src/state/tests/day.rs`, `a_gain_in_the_day_shows_at_the_next_turn_start_and_step`
- Decided by / date: the user 2026-10-22 (the epic's decision 77; confirmed by batch E5's E5-10, T38); built by E08 T40

### ADV-QUIRK-19 — A count of 32 768 or more passes through 16 bits
- Class: exploit-fix (no flag: state-corrupting, fixed in every profile as AGENTS.md requires; A-15, E08 decision 98; the user's cap, decisions 109, 114)
- Context / rules affected: adventure, ADV-ARM-005 and ADV-ARM-007 (E08 T50); the import's counts (`docs/formats/h3m.md`, "Import")
- Original behavior: `army_swap_slots` (0x44AD60) swaps two slots' creatures and counts but moves one of the two counts through a 16-bit register (`mov di, word ptr`, then `movsx`): from the hero screen (0x4DDB53) the emptied slot's 0, from the exchange (0x5B0ED5) the moved or the clicked stack's count, which arrives sign-extended at 32 768 or more (40 000 as −25 536). The map's 16-bit count of 32 768 or more loads as an empty slot (batch E6's T47a). Merges and splits keep 32 bits, so a long game can grow such a stack (Necromancy, joins).
- Intended/expected behavior: every count keeps its full width up to a stack's most (1 000 000 in the base pack, ADV-ARM-007): a move, a swap and the import keep it whole.
- Impact: state-corrupting (a negative or wrong count); no shipped map places such a stack (survey `E08-army.md` §7).
- Community status: not documented (the wiki's Troop stack: "unlimited quantity in game before overflow"); VCMI keeps 32-bit counts.
- Sources: code reading (E08 T44a, survey `E08-army.md` §3.5; T46's correction of the roles); batch E6's E6-5 dropped (decision 109) after T47a found the map's count of 40 000 loading as no creature.
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-adventure/src/army/tests.rs`, `between_two_armies_a_hero_keeps_its_last_stack_and_counts_stay_whole`
- Decided by / date: AGENTS.md (state-corrupting bugs are always fixed); the user 2026-10-23 and 2026-10-24 (decisions 98, 109, 114); built by E08 T50

### ADV-QUIRK-20 — The exchange's split keeps a creature for a single-stack hero
- Class: preserve, no flag (the user, 2026-10-23, ADV-Q24: the original's bounds in every profile; the epic's decision 98)
- Context / rules affected: adventure, ADV-ARM-003 (E08 T50)
- Original behavior: the split dialog (0x449E90) from the exchange (both flags 1) holds the target's new count to [m₂, t − m₁], m₁ = 1 when the source hero or the target hero has a single stack, m₂ = 1 when the target hero has one: so when the target hero has a single stack the source keeps one creature even if the source hero has other stacks (A-16), though a plain click moves that stack whole (survey `E08-army.md` §3.2, §3.3).
- Intended/expected behavior: as the original's outcomes: the engine's split takes the target's count from 1 to t − 1 (within a stack's most) and never empties a slot, the move covering the whole stack where the original's click allows it, so every outcome the original reaches and only those are reached. VCMI's split allows the whole stack into a single-stack target hero (D-27).
- Impact: none beyond the original's: a split never empties a slot in either.
- Community status: not documented; VCMI differs (D-27).
- Sources: code reading (E08 T44a, survey §3.3); batch E6's E6-4 (`experiments/results/E08-batch-6.md`: at the slider's maximum 1 left and 9 given, not VCMI's 10; survey §13).
- Flag: none (the original's bounds in every profile)
- Defaults: faithful = the original's, strict-fixed = the original's
- Regression test: `crates/h3-adventure/src/army/tests.rs`, `a_split_leaves_both_stacks_within_one_and_the_most`
- Decided by / date: the user 2026-10-23 (ADV-Q24; decision 98); confirmed by batch E6's E6-4 (T48); built by E08 T50

### ADV-QUIRK-21 — An RoE map's Witch Hut teaches only 14 skills
- Class: fix-optional (the user, 2026-10-26, ADV-Q28, A-21; the epic's decision 130)
- Context / rules affected: adventure, the Witch Hut's skill drawn at the build (ADV-TCH-005, increment 7's design note §8, §9; E08 T61b)
- Original behavior: an RoE map's file holds no Witch Hut mask, and the load (0x5034BD) gives every such hut the fixed mask 0xEFBF, the editor's default (every skill but Leadership and Necromancy, 0x0FFFEFBF) cut to 16 bits: the skills 0 to 15 but Leadership and Necromancy, so an RoE hut never teaches Water Magic, Earth Magic, Scholar, Tactics, Artillery, Learning, Offense, Armorer, Intelligence, Sorcery, Resistance or First Aid (survey `E08-rewards.md` §9, D-33).
- Intended/expected behavior: every skill but Leadership and Necromancy, the editor's default and VCMI's 26.
- Impact: gameplay: 191 huts on the shipped RoE maps draw from 14 skills instead of 26.
- Community status: not documented (the wiki names the editor's default; RoE not addressed); VCMI uses the default.
- Sources: code reading (E08 T55a2, the second reading T55a4; survey §9, §13); batch E7's E7-7 (`experiments/results/E08-batch-7a-roe.md`: the fixed mask on an RoE map; survey §15, T58).
- Flag: `quirk.adventure.roe_witch_hut_mask` (registry position 37, E08 T59)
- Defaults: faithful = on (the mask 0xEFBF), strict-fixed = off (every skill but Leadership and Necromancy)
- Regression test: `h3-adventure`'s `a_witch_hut_draws_from_its_mask_less_the_bans_and_an_roe_hut_by_the_profile` (`src/state/tests/draws.rs`, E08 T61b: the build's draw in both profiles, ADV-TCH-005)
- Decided by / date: the user 2026-10-26 (ADV-Q28; decision 130); confirmed by batch E7's E7-7 (T58); the flag added by E08 T59

### ADV-QUIRK-22 — A full backpack refuses an artifact whatever the free positions
- Class: fix-optional (the user, 2026-10-27, ADV-Q30, A-25: "sounds like a bug to me"; the epic's decision 145)
- Context / rules affected: `h3-heroes`' receiving an artifact (ADR-0013 point 15.4, HER-CHG-002, HER-CHG-003; E08 T60) and the adventure's visits that give one (a chest, a Corpse, a Wagon, a Tomb, a box, an event, a monster's treasure; ADR-0016 point 4; E08 T62)
- Original behavior: the visits test the backpack's count (64 or more) before `hero_give_artifact` places anything, so a hero with a full backpack receives no artifact even with a free body position: the artifact is lost, or turned into a chest's gold, a Corpse's gold or a Wagon's resources, or left in a Tomb (survey `E08-rewards.md` §2.2, §5, §6.9, §7.4, §8.2).
- Intended/expected behavior: the artifact goes to the first position that takes it, else the backpack (HER-CHG-002); only an artifact that finds no room is lost or turned into gold or resources.
- Impact: gameplay, rare: only a hero carrying 64 artifacts.
- Community status: not documented.
- Sources: code reading (E08 T55a1 to T55a4, survey §2.2, §5, §6.9, §7.4); batch E7's E7-5, E7-6, E7-10 and E7-19 (`experiments/results/E08-batch-7a.md`, `-7b.md`: heroes with free positions and a full backpack lost or converted every artifact; survey §15, T58).
- Flag: `quirk.adventure.full_backpack_refuses` (registry position 38, E08 T59)
- Defaults: faithful = on (the count first), strict-fixed = off (the placement first)
- Regression test: `h3-heroes`' `a_full_backpack_refuses_an_artifact_in_faithful_only` (`src/tests/grant.rs`, E08 T60b: `can_receive_artifact` and `grant` in both profiles); the visits' with E08 T62
- Decided by / date: the user 2026-10-27 (ADV-Q30; decision 145); the flag added by E08 T59

### ADV-QUIRK-23 — A Shrine's or a Scholar's spell of −1 reads outside the tables
- Class: exploit-fix (no flag: an out-of-bounds read, fixed in every profile as AGENTS.md requires; A-18, E08 decision 133)
- Context / rules affected: adventure, ADV-TCH-004 and ADV-TCH-006 (the draws when the game is built, E08 T61b; the visits, T62)
- Original behavior: a Shrine's random spell is drawn by `random_shrine_spell` (0x4C95A0), which gives −1 when its level has no spell left after the marks' restart; a Scholar's placed spell may be 255; neither visit (`visit_shrine` 0x4A5610, `visit_scholar` 0x4A4DC0) tests it, so the visit reads the spell tables outside their bounds (survey `E08-rewards.md` §6.5, §9).
- Intended/expected behavior: a Shrine whose level has no spell to give holds none and refuses every visit; a Scholar whose skill or spell pool is empty gives a primary skill.
- Impact: unreachable on the shipped maps (no map bans a whole level); state-corrupting where reached.
- Community status: not documented; VCMI draws only allowed spells.
- Sources: code reading (E08 T55a2, survey §6.5, §9).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-adventure/src/state/tests/draws.rs`, `random_shrines_repeat_no_spell_until_their_level_is_out` (a level without a spell) and `a_scholar_holds_its_gift_and_the_primary_skill_it_gives_instead` (every skill and spell banned); the visit's: `crates/h3-adventure/src/state/tests/rewards.rs`, `a_shrine_teaches_its_spell_to_a_hero_who_can_learn_it` (a Shrine without a spell refuses, E08 T62a)
- Decided by / date: the user 2026-10-26 (ADV-Q28; decision 133); built by E08 T61b

### ADV-QUIRK-24 — A Pyramid with every spell of its level banned reads outside its list
- Class: exploit-fix (no flag: an out-of-bounds read, fixed in every profile as AGENTS.md requires; A-20, E08 decision 133)
- Context / rules affected: adventure, ADV-TCH-008 (the draw when the game is built, E08 T61b)
- Original behavior: at a new game (`setup_map_objects` case 63, 0x4C19DE) the Pyramid draws `random_between(0, n − 1)` over the unbanned level-5 spells with a school; with all nine banned the pool is empty and the draw reads outside the list (survey `E08-rewards.md` §7.5, §9).
- Intended/expected behavior: the Pyramid holds no spell: its guards still fight, a win gives nothing but the looted mark.
- Impact: unreachable on the shipped maps (at most three of the nine banned).
- Community status: not documented.
- Sources: code reading (E08 T55a3, survey §7.5, §9).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-adventure/src/state/tests/draws.rs`, `the_pyramid_holds_an_unbanned_spell_of_its_level`
- Decided by / date: the user 2026-10-26 (ADV-Q28; decision 133); built by E08 T61b

### ADV-QUIRK-25 — A University with fewer than four unbanned skills draws from a negative range
- Class: exploit-fix (no flag: an out-of-range draw, fixed in every profile as AGENTS.md requires; A-22, E08 decision 133)
- Context / rules affected: adventure, ADV-TCH-007 (the draw when the game is built, E08 T61b)
- Original behavior: `university_setup` (0x4C06F0) draws its four distinct skills each as `random_between(0, n − 1)` among the unbanned skills left; a map that bans more than 24 skills leaves the last draws a negative range (inferred, survey `E08-rewards.md` §9, §13).
- Intended/expected behavior: the University offers every unbanned skill left, fewer than four.
- Impact: unreachable on the shipped maps (at most 13 skills banned).
- Community status: not documented.
- Sources: code reading (E08 T55a2, the second reading T55a4; survey §6.8, §13).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-adventure/src/state/tests/draws.rs`, `a_university_draws_distinct_unbanned_skills_and_all_when_fewer_are_left`
- Decided by / date: the user 2026-10-26 (ADV-Q28; decision 133); built by E08 T61b

### ADV-QUIRK-26 — A reward of more than seven creature stacks writes past its record
- Class: exploit-fix (no flag: an out-of-bounds write, state-corrupting, fixed in every profile as AGENTS.md requires; A-24, E08 decision 133)
- Context / rules affected: the map's import (`docs/formats/h3m.md`, "Import"; ADV-RWD-001, E08 T61a)
- Original behavior: the loader reads a Pandora's Box's or an event's creature list into a record of seven stacks without a bound, so a longer list writes past the record (survey `E08-rewards.md` §7.4, §13).
- Intended/expected behavior: the import refuses such a map (`Unsupported::RewardArmy`).
- Impact: unreachable on the shipped maps (none gives more than seven stacks).
- Community status: not documented.
- Sources: code reading (E08 T55a4, the second reading; survey §7.4, §13).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-map/src/tests/import.rs`, `increment_7_bodies_import_with_their_guards_and_records` (E08 T61a: `Unsupported::RewardArmy`)
- Decided by / date: the user 2026-10-26 (ADV-Q28; decision 133); built by E08 T61a, recorded by E08 T61b

### ADV-QUIRK-27 — The 33rd once-per-hero object of a class shares the first one's mark
- Class: exploit-fix (no flag: the engine keeps no bound of the original's on visits' state, E08 decision 133; A-17)
- Context / rules affected: adventure, ADV-TCH-001 to ADV-TCH-003 (the once-per-hero gifts' marks, E08 T62a)
- Original behavior: at a new game each of the ten once-per-hero classes numbers its objects from 0 in the walk's order and the hero holds one u32 of marks per class; a visit tests and sets the bit `1 << number`, and the x86 shift counts mod 32 (the Tree masks its number to 5 bits outright, 0x4C1E6D), so the 33rd object of a class shares the first one's bit: a hero who visited one is refused by the other (survey `E08-rewards.md` §6.1, §9).
- Intended/expected behavior: a mark per object, by its index in the static map (`h3_adventure::Visits`, increment 7's design note §10), with no bound on how many objects of a class a map holds or a hero marks.
- Impact: unreachable on the shipped maps (at most 30 of a class, 30 Learning Stones in Back For Revenge; the wiki reads 32 as the editor's limit); a made map with more would refuse the later ones.
- Community status: the wiki (Learning stone): "There can be up to 32 learning stones in any map"; VCMI keeps a set of visitors per object.
- Sources: code reading (E08 T55a2, survey §6.1).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-adventure/src/state/tests/rewards.rs`, `a_once_per_hero_gift_gives_once_and_marks_the_hero` (the mark per object and hero); the design's measurement of marks on every object, E08 T55b (increment 7's design note §10)
- Decided by / date: the user 2026-10-26 (ADV-Q28; decision 133); built and recorded by E08 T62a

### ADV-QUIRK-28 — A 401st box or event reads the first one's reward record
- Class: exploit-fix (no flag: the engine keeps no bound of the original's on visits' state, E08 decision 133; A-19)
- Context / rules affected: adventure, ADV-RWD-001 (the reward record), ADV-PIK-013 (Pandora's Box), ADV-OBJ-007 (events)
- Original behavior: Pandora's Boxes and events append their 228-byte reward records to one list of the map (+0x50), at most 400; a 401st is not stored and its tile's word keeps the index 0, so it gives the first record (survey `E08-rewards.md` §7.1, §9).
- Intended/expected behavior: a record per object (`Holds::Record`, `EventSetup::record` on the object, increment 7's design note §7), with no bound on how many boxes or events a map holds.
- Impact: unreachable on the shipped maps (at most 99 records, Myth and Legend); a made map with more would repeat the first record.
- Community status: not documented; VCMI keeps the rewards on each object.
- Sources: code reading (E08 T55a3, survey §7.1).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-adventure/src/state/tests/records.rs`, `every_box_holds_its_own_record`
- Decided by / date: the user 2026-10-26 (ADV-Q28; decision 133); built and recorded by E08 T62b1

### ADV-QUIRK-29 — An event on a guarded tile fires for a hero its guard beat
- Class: exploit-fix (no flag: state-corrupting, fixed in every profile; `AGENTS.md`; A-26)
- Context / rules affected: adventure, ADV-OBJ-007 (events), ADV-MOV-011 (the move), ADV-MON-006 (the guard's visit)
- Original behavior: a step onto an event's tile that a monster guards flags the event (0x4811A3), lets the guard visit first (`after_step_guard_check` 0x48169D: the join or flight offers, or the battle with its levels) and then fires the event on the step's flag alone (`event_fire` at 0x481741), whatever the guard's visit ended in: a hero beaten by the guard, or that retreated, is already in the heroes' pool with owner −1 (0x4DA2B5) and still receives the event: its guards fight the pooled hero, or its record is granted to it, the resources added to "player −1", outside the player table (`give_resource` 0x4E3612) (survey `E08-rewards.md` §8.5, §9).
- Intended/expected behavior: the guard visits first, then the event fires only for a hero still on its tile once the guard's visit is over (its offers answered, its battle and levels given), and stays otherwise (increment 7's design note §12). The wait across the guard's decisions is a rest of the visit (GAM-DEC-007, E08 T63b: `AdventureOutcome::event_after`, `AdventureState::fire_held_event`); from T62b2 to T63b an event on a tile a monster guards did not fire at all (`ADV-STUB-10`).
- Impact: state-corrupting (writes outside the player table, gives a pooled hero a record); reachable on any map with an event inside a guard's 3 × 3 block.
- Community status: not documented (survey §7.6: neither VCMI's `CGEvent` nor the wiki speaks of an event on a guarded tile).
- Sources: code reading (E08 T62b1's opening reading, survey §8.5).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-adventure/src/state/tests/events.rs`, `an_event_on_a_guarded_tile_fires_after_the_guards_visit` (gone, off its tile or another player's hero: nothing) and `a_flyer_stopped_on_a_guarded_event_meets_its_guard`; `crates/h3-game/src/tests/events.rs`, `an_event_on_a_guarded_tile_fires_once_the_guards_visit_is_over`
- Decided by / date: the agent's classification at E08 T62b1's opening reading (state-corrupting: `AGENTS.md`), recorded in decision 151's cut; recorded by E08 T62b2, the fire after the guard's visit built by E08 T63b

### ADV-QUIRK-30 — A computer player's hero leaves an Ocean Bottle on the map
- Class: harmless, not reproduced (no flag; E08 decision 166; A-27, revisited with E10's computer players)
- Context / rules affected: adventure, ADV-PIK-017 (the Ocean Bottle)
- Original behavior: `visit_object`'s cases 59 (the Ocean Bottle) and 91 (the Sign) return at once when the visit is not a human's (0x4A9AFF, 0x4A9FC5): a computer player's hero that steps toward a bottle reads nothing and the bottle stays on the map, where a human's reads it and the bottle leaves (survey `E08-sea.md` §8.5, §10).
- Intended/expected behavior: every visitor reads a bottle and takes it off the map, a computer player's hero as a human's (ADV-PIK-017; increment 8's design note §11).
- Impact: harmless (a bottle gives nothing; only who sees it go differs) and unreachable until E10's computer players move heroes.
- Community status: not documented (survey §8.6: neither the wiki nor VCMI's `CGSignBottle` as read speaks of a computer's visit).
- Sources: code reading (survey §8.5, §10).
- Flag: none (not reproduced)
- Defaults: the engine's rule in every profile
- Regression test: `crates/h3-adventure/src/state/tests/sea_pickups.rs`, `a_bottle_s_message_is_read_by_its_visitor_s_owner_alone_and_the_bottle_leaves` (red as a computer player reads and takes it as red as a human does)
- Decided by / date: the user 2026-10-28 (ADV-Q32; decision 166: not reproduced, no flag); recorded by E08 T76 (T74a built the visit and cited the id without the entry)

### ADV-QUIRK-31 — Boarding or landing without the Admiral's Hat keeps the old surface's maximum
- Class: harmless, not reproduced (no flag; E08 decision 166; A-28)
- Context / rules affected: adventure, ADV-SEA-002 (boarding), ADV-SEA-003 (landing), ADV-MOV-002 (the day's maximum)
- Original behavior: `hero_boards_boat` (0x4A1010) and `hero_lands_from_boat` (0x49E670) write the hero's day's maximum (+0x49) only with the Admiral's Hat (0x4A1088, 0x49E6C1): without it the points become 0 and the maximum of the surface left stays until the next turn start (survey `E08-sea.md` §10, §13). Only the Hat's conversion reads that maximum, so a hero that gains the Hat at sea (assembled from a pickup's part) lands with left × land ÷ land, its points unchanged, where the two surfaces' maxima give left × land ÷ sea; the movement bar shows the stale maximum.
- Intended/expected behavior: a boarding and a landing set the day's maximum of the new surface with or without the Hat (ADR-0016 point 3); the conversion reads the two surfaces' maxima.
- Impact: rare (the Hat gained between a boarding without it and the landing) and harmless (a day's maximum is never 0, so no division by 0).
- Community status: not documented; VCMI converts by the two surfaces' maxima.
- Sources: code reading (survey §13, the second reading); batch E8's E8-10 and E8-16 (the maximum kept after landings and a boarding without the Hat: 4 000 and 2 000; 1 560).
- Flag: none (not reproduced)
- Defaults: the engine's rule in every profile
- Regression test: `crates/h3-adventure/src/state/tests/sea.rs`, `a_walker_boards_an_empty_boat_and_its_walk_ends_there` and `a_boat_lands_on_a_free_coastal_tile_and_is_left_behind_facing_the_landing_s_way` (the maximum switched without the Hat)
- Decided by / date: the user 2026-10-28 (ADV-Q32; decision 166: not reproduced, no flag); recorded by E08 T73a

### ADV-QUIRK-32 — A 65th boat is dropped at load
- Class: exploit-fix (no flag: the engine keeps no bound of the original's on the map's records, E08 decision 164)
- Context / rules affected: adventure, ADV-SEA-001 (boats on the map)
- Original behavior: the game keeps at most 64 boat records (`create_boat` 0x4BB250 fails with −1 when 64 are in use; survey `E08-sea.md` §2), so a map's 65th boat is not created at load, and no boat can be built or summoned while 64 are in use.
- Intended/expected behavior: one boat per water tile at most, no bound on their number (ADR-0016 point 1: a persistent table by boat index).
- Impact: unreachable on the shipped maps (118 boats on 41 maps, at most 15 on one, Myth and Legend's); a made map with more would lose boats.
- Community status: documented on the wiki (Boat: "There is a limit of 64 boats on the map"); VCMI keeps boats as map objects without a cap.
- Sources: code reading (survey §2), the wiki.
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-adventure/src/state/tests/boats.rs`, `a_map_holds_more_boats_than_the_original_s_64`
- Decided by / date: the user 2026-10-28 (ADV-Q32; decisions 164, 166: not reproduced, no flag); recorded by E08 T72

### ADV-QUIRK-33 — An abandoned mine without a resource draws resource 8
- Class: exploit-fix (no flag: an input bound, the map refused at the import; A-31, E08 decision 199)
- Context / rules affected: adventure, ADV-MIN-003 (the abandoned mine's resources), the import (`h3_map`)
- Original behavior: `load_abandoned_mine_body` (0x501130) reads the body's first byte as the set and takes its r-th set bit, r = `random_between(1, n)` for the n bits set; with no bit set no bit is found and the resource is 8, past the seven; bit 7 gives resource 7 (mithril, not in the game). Resource 8 adds no income (`player_daily_income` counts the mines below resource 6, the gold mines' 6 alone), but the mine's message reads past its two tables (MINEEVNT, `mine_daily_income`) (survey `E08-economy.md` §3.4, §6, §8.1, §14).
- Intended/expected behavior: the import refuses a first byte of 0 or with bit 7 (`ImportError::MineResources`), the game's build refuses an empty set or a resource past the core's (`SetupError::Holds`), the experiment writer refuses both.
- Impact: unreachable on the shipped maps (every abandoned mine's set holds a resource, none bit 7; the census); a made map with an empty set is refused.
- Community status: documented on the wiki (Abandoned Mine: the editor requires "at least one resource"); VCMI logs an error for an empty set and gives gold.
- Sources: code reading (survey §3.4, §6 A-31, §8.1, §14 "A-31 corrected").
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-map/src/tests/economy.rs`, `the_import_refuses_an_owner_nobody_plays_and_an_empty_mine`; `crates/h3-adventure/src/state/tests/holds.rs`, `an_abandoned_mine_holds_its_resources_and_an_ownable_its_owner` (`SetupError::Holds` for an empty set and a resource past the core's)
- Decided by / date: the user 2026-10-30 (ADV-Q37, E08 decision 199: A-31 refused at the import); built by E08 T83a, recorded by E08 T87b

### ADV-QUIRK-35 — A Mystical Garden marks its visitor alone, not the visitor's team
- Class: not reproduced (no flag; the user, E08 decision 222: "always fix")
- Context / rules affected: adventure, ADV-VIS-006 (the weekly objects' visited marks), ADV-WEK-003 (the Mystical Garden), ADV-OWN-003 (the views)
- Original behavior: the Windmill and the Water Wheel mark every player of the visitor's team in their tile word (`tile_mark_visited_by_team` 0x4FBF90), but `visit_garden` (0x4A3BC0) sets the Garden's bit in the current player's own mask (player +0xB8) only, so a Garden an ally visited still shows to the player as not visited, where an ally's Windmill shows as visited (survey `E08-economy.md` §9.3, §9.4).
- Intended/expected behavior: the three weekly objects mark alike: a Garden's visit marks every player of the visitor's team (increment 9's design note §9 as amended by E08 T84b2). The contents stay the object's, one a week for whoever comes first (E08 decision 201); the marks are hint data no gain reads.
- Impact: information only (the hint's "visited" for an ally's Garden); unreachable until E10's teams, since a team is its player alone until then.
- Community status: not documented (VCMI's rewardable config and the wiki speak only of the weekly gift, survey §9.5).
- Sources: code reading (survey §9.3, §9.4; E08 T77a2's second reading); batch E9's E9-8 (each visitor's own Garden bit, the Windmill's and the Water Wheel's marks in the tile word; survey §19).
- Flag: none (not reproduced)
- Defaults: the engine's rule in every profile
- Regression test: `crates/h3-adventure/src/state/tests/weekly.rs`, `a_water_wheel_and_a_garden_give_their_week_s_amounts` (the Garden's mark through the same team test as the Windmill's)
- Decided by / date: the user 2026-11-02 (at E08 T84b2's start, decision 222: "always fix"); recorded by E08 T84b2

### ADV-QUIRK-36 — A random dwelling with an empty faction set becomes Castle's
- Class: exploit-fix (no flag: an input bound, the map refused at the import; A-34, as A-31's `ADV-QUIRK-33`)
- Context / rules affected: adventure, ADV-DWL-005 (the random dwellings), the import (`h3_map`)
- Original behavior: a random dwelling of class 216 or 217 without a town identifier draws its faction with `random_allowed_faction` (0x5132D0), uniform over the set's bits; over an empty set it gives faction 0, Castle (survey `E08-dwellings.md` §3.2 step 1, §11).
- Intended/expected behavior: the import refuses an empty set (`ImportError::DwellingFactions`); the game's build refuses a random dwelling without a faction (`SetupError::Holds`); the experiment writer refuses both.
- Impact: unreachable on the shipped maps (none has one: the census) and from the editor, which never writes one; a made map is refused.
- Community status: not documented; VCMI draws any faction with a town.
- Sources: code reading (survey §3.2, §11 A-34).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-map/src/tests/dwellings.rs`, `the_import_refuses_what_the_original_cannot_load`; `crates/h3-adventure/src/state/tests/holds.rs`, `a_random_dwelling_holds_its_factions_and_levels` (`SetupError::Holds`)
- Decided by / date: the survey's recommendation (§11), the design note §4 as written (the user 2026-11-03, ADV-Q43, E08 decision 241); built and recorded by E08 T93b

### ADV-QUIRK-37 — A random dwelling tied to a missing town reads before the town list
- Class: exploit-fix (no flag: an input bound, the map refused at the import; A-35)
- Context / rules affected: adventure, ADV-DWL-005 (the random dwellings), the import (`h3_map`)
- Original behavior: a random dwelling of class 216 or 217 with a town identifier takes the faction of the town with that identifier, searched from the end of the game's town list; when no town has it the search ends at index −1 and reads the entry before the list, a garbage faction (survey `E08-dwellings.md` §3.2 step 1, §11).
- Intended/expected behavior: the import refuses an identifier no town of the map has (`ImportError::DwellingTown`). An identifier a town has keeps the object a blocker until E09's random towns (ADV-STUB-13).
- Impact: unreachable on the shipped maps (every identifier names a town: the census) and from the editor; a made map is refused.
- Community status: not documented; VCMI draws any faction.
- Sources: code reading (survey §3.2, §11 A-35).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-map/src/tests/dwellings.rs`, `the_import_refuses_what_the_original_cannot_load` and `a_random_dwelling_tied_to_a_town_stays_a_blocker`
- Decided by / date: the survey's recommendation (§11), the design note §4 as written (the user 2026-11-03, ADV-Q43, E08 decision 241); built and recorded by E08 T93b

### ADV-QUIRK-38 — Dwelling classes 18 and 19 and kinds past the tables
- Class: exploit-fix (no flag: input bounds, the map refused at the import; A-36)
- Context / rules affected: adventure, ADV-DWL-001 and ADV-DWL-005 (the dwellings, the random dwellings), the import (`h3_map`)
- Original behavior: `setup_map_objects` shows a message box for classes 18 and 19 ("Invalid Generator") and goes on; a class-17 subclass of 80 or more or a class-20 one of 2 or more reads past `dwelling_creatures` (0x63D570) or `dwelling4_creatures` (0x677938) and the names' tables; a random dwelling's level outside 0 to 6, a lowest above the highest (`random_between` divides by zero or worse), a class-217 subclass past 6 or a class-218 one past 8 read past `town_creatures` (0x6747B4) (survey `E08-dwellings.md` §2.4, §3.2, §11).
- Intended/expected behavior: the import refuses classes 18 and 19 (`ImportError::DwellingClass`), the subclasses past their tables (`ImportError::Subclass`) and the levels (`ImportError::DwellingLevels`); the game's build refuses a level range outside 1 to 7 (`SetupError::Holds`).
- Impact: unreachable on the shipped maps (none has one: the census) and from the editor; a made map is refused.
- Community status: not documented; the map client's MCL-Q21 (b) asks the import to refuse a dwelling's kind past its table.
- Sources: code reading (survey §2.4, §3.2, §11 A-36).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-map/src/tests/dwellings.rs`, `the_import_refuses_what_the_original_cannot_load`; `crates/h3-adventure/src/state/tests/holds.rs`, `a_random_dwelling_holds_its_factions_and_levels` (`SetupError::Holds`)
- Decided by / date: the survey's recommendation (§11), the design note §4 as written (the user 2026-11-03, ADV-Q43, E08 decision 241); built and recorded by E08 T93b

### ADV-QUIRK-39 — A Whirlpool lands its visitor on an enemy hero
- Class: exploit-fix (no flag: state-corrupting, always fixed; E08 decision 265; A-37)
- Context / rules affected: adventure, ADV-TEL-003 (the exit's candidates), ADV-TEL-006 (the Whirlpool), GAM-BAT-004 (the battle at the exit), GAM-DEC-007 (the held jump)
- Original behavior: the exit's draw counts a tile under an enemy hero (`teleport_exit_draw` 0x4CDB80), and the Whirlpool's case (0x4A95A5) has no hero test, unlike the monoliths' and the gates' (`visit_hero` from the entrance): `hero_relocate` puts the mover onto the other hero's tile, two heroes on one tile, with no battle, meeting or message. Selecting either hero afterwards writes a stale record back: one of them is not drawn for its own player, and once both left the tile a ghost of the mover (a boat with its flag) stays there and the Whirlpool's record is gone (survey `E08-teleporters.md` §4.4, §8 A-37; batch E11's E11-16, three runs alike, survey §15).
- Intended/expected behavior: the battle, as at a monolith's or a gate's exit (the original's own pattern): the tiles within 1 of the exit explored by the mover's owner, then the battle at the exit on the two boats (both heroes in boats, the sea's terrain), the mover attacking from the entrance; won, the mover jumps after its levels with its boat, the defender having left the map with its own; lost, retreated, surrendered or drawn, the mover leaves the map and never jumps. No two heroes share a tile.
- Impact: a hero whose move ends on a Whirlpool another player's hero came out of fights it (the original lands on it, then corrupts the tile's records).
- Community status: not documented for the Whirlpool (the wiki: a battle at an exit with an enemy, survey §7); VCMI keeps the mover on the entrance, without a battle (survey §8, A-37).
- Sources: code reading (survey §4.4); observation, batch E11's E11-16 (survey §15); the wiki and VCMI (survey §7, §8).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-adventure/src/state/tests/teleporters.rs`, `a_whirlpools_exit_is_drawn_among_the_other_whirlpools_tiles_the_hero_jumping_in_its_boat` and `the_held_jump_lands_in_the_boat_once_the_defender_left_with_its_own`
- Decided by / date: the battle (the user 2026-11-06, ADV-Q45, E08 decision 265; not the tile left out of the candidates, not VCMI's stay); E11-16's consequences recorded with it (survey §15, the agent's call); built and recorded by E08 T105b1

### ADV-QUIRK-40 — A Whirlpool's weakest stack ranked below a bound
- Class: exploit-fix (no flag: state-corrupting, always fixed; E08 decision 266; A-38)
- Context / rules affected: adventure, ADV-TEL-006 (the Whirlpool's loss)
- Original behavior: `whirlpool_losses` (0x4ACAA0) seeks the weakest stack from 99 999 999 with an `i32` product of the creature's fight value and the count, strictly less. A stack at that bound or past it is never the weakest (one whose product overflows to a negative is); when no stack is below it the slot stays −1: a lone stack loses nothing (the wiki's 1 776 Azure Dragons, 56 315 × 1 776 = 100 015 440, kept whole; 1 775 keep 887) and with several stacks the seventh slot's type is halved and, at 0, the word before the types (hero +0x8D) set to −1 (survey `E08-teleporters.md` §4.4, §8 A-38; batch E11's E11-12).
- Intended/expected behavior: no bound: the weakest is the least of the occupied slots by a 64-bit product, the first slot on a tie; a lone 1 776 Azure Dragons keep 888, and several stacks past the original's bound lose from the least of them, the army never corrupted.
- Impact: armies of very strong stacks (a lone stack of the strongest creatures past about 1 776; several such stacks) lose troops the original would spare, or would corrupt.
- Community status: documented by the wiki (the Whirlpool page: the 1 776 Azure Dragons' "bug").
- Sources: code reading (survey §4.4); observation, batch E11's E11-12 (survey §15); the wiki (survey §7).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-adventure/src/state/tests/teleporters.rs`, `a_whirlpool_takes_the_weakest_stack_by_fight_value_times_count_first_slot_on_a_tie`
- Decided by / date: the survey's recommendation (§8), no bound (the user 2026-11-06, ADV-Q45, E08 decision 266); built and recorded by E08 T105a2

### ADV-QUIRK-41 — A monolith subclass past 7 writes past the channels' lists
- Class: exploit-fix (no flag: an input bound, the map refused at the import; A-39)
- Context / rules affected: adventure, ADV-TEL-001 (the teleporters' kinds), ADV-OBJ-002 (the import's classes), the import (`h3_map`)
- Original behavior: `setup_map_objects` (0x4C0CC0) appends each one-way exit (class 44) and two-way monolith (45) to the list of its subclass, eight lists of 16 bytes in the game record (+0x4E6FC and +0x4E67C + 16 × subclass) indexed without a bound, so a subclass of 8 or more writes past them into the record; the draw (`teleport_exit_draw` 0x4CDB80) takes an entrance's exits from the list of its subclass the same way (survey `E08-teleporters.md` §3.1, §4.1, §8 A-39).
- Intended/expected behavior: the import refuses a monolith of class 43, 44 or 45 whose subclass is past 7 (`ImportError::Subclass`), as a subclass past any other class's table.
- Impact: unreachable on the shipped maps (none has one: the census, every subclass 0 to 7) and from the editor (it offers 0 to 7); a made map is refused.
- Community status: not documented.
- Sources: code reading (survey §3.1, §8 A-39).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-map/src/tests/import.rs`, `the_typed_classes_import_as_their_object_types`; `crates/h3-map/src/tests/teleporters.rs`, `the_import_types_each_teleporter_class_and_subclass`
- Decided by / date: the survey's recommendation (§8), the design note §4 as written (the user 2026-11-06, ADV-Q45, E08 decision 267); built and recorded by E08 T103b

### ADV-QUIRK-42 — A computer player's hero loses nothing in a Whirlpool
- Class: harmless, not reproduced (no flag; E08 decision 267; A-40)
- Context / rules affected: adventure, ADV-TEL-006 (the Whirlpool's loss)
- Original behavior: `whirlpool_losses` (0x4ACAA0) runs only when the hero's owner is human (`player_id_is_human` 0x4CE940 at 0x4ACAB3): a computer player's hero keeps its army in a Whirlpool (survey `E08-teleporters.md` §4.4, §8 A-40; players' reports agree, the wiki is silent).
- Intended/expected behavior: every hero loses as a human's: the engine has no human or computer player (E08 decision 16), as A-27's Ocean Bottle (`ADV-QUIRK-30`, decision 166). Revisited with E10's computer players.
- Impact: a computer player's armies through Whirlpools; none in hot seat.
- Community status: players' reports; not on the wiki.
- Sources: code reading (survey §4.4).
- Flag: none (not reproduced)
- Defaults: not reproduced in every profile
- Regression test: `crates/h3-adventure/src/state/tests/teleporters.rs`, `a_whirlpool_takes_the_weakest_stack_by_fight_value_times_count_first_slot_on_a_tie` (no owner spared: the rule reads no player kind)
- Decided by / date: the survey's recommendation (§8), not reproduced (the user 2026-11-06, ADV-Q45, E08 decision 267); recorded by E08 T105a2

### ADV-QUIRK-43 — A jump's hidden exit shown to a viewer
- Class: harmless, not reproduced (no flag; E08 decision 267; A-41)
- Context / rules affected: adventure, ADV-FOG-004 (what a viewer sees of a hero), ADV-TEL-007 (the arrival), the observation and the events' projections
- Original behavior: a jump appends a record of the move (the player, the hero, the old tile and the new) to the turn's records (`hero_relocate_inner` 0x49CF50); the other players' Replay Opponent Turn plays it back and its view's corner moves to the exit, even one in the viewer's shroud, though nothing there is drawn or explored (batch E11's E11-18). The wiki: an enemy hero entering a monolith in the open has its exit "shown" in the shroud (survey `E08-teleporters.md` §8 A-41, §10).
- Intended/expected behavior: a jump is seen as a step's two ends (`HeroTeleported`), each by the players that see the hero there; a viewer that sees one end only is told that one, the other left out, so no viewer learns a hidden exit or where a channel leads.
- Impact: information only: a display's leak of a channel's exit to the players watching the entrance.
- Community status: documented by the wiki (the Monolith page).
- Sources: code reading (survey §10); observation, batch E11's E11-18 (survey §15); the wiki (survey §7).
- Flag: none (not reproduced)
- Defaults: not reproduced in every profile
- Regression test: `crates/h3-adventure/src/state/tests/teleporters.rs`, `a_viewer_is_told_the_ends_of_a_jump_it_sees_never_a_hidden_one`
- Decided by / date: the survey's recommendation (§8), not reproduced (the user 2026-11-06, ADV-Q45, E08 decision 267); recorded by E08 T105a1

### ADV-QUIRK-44 — A teleporter off its surface
- Class: exploit-fix (no flag: state-corrupting, always fixed; the map refused when the game is built; A-42)
- Context / rules affected: adventure, ADV-TEL-001 (the teleporters' kinds), ADV-TEL-002 (the channels), the game's build (`h3_adventure::StaticMap`)
- Original behavior: unread. A monolith's or a Subterranean Gate's visitable tile on water, or a Whirlpool's on land, would be a jump's exit on the other surface: a hero in a boat put on land or a walker on water. Six monolith templates of `Objects.txt` allow water, none of the 160 shipped maps places one there; every gate stands on land and every Whirlpool tile on water (survey `E08-teleporters.md` §1, §8 A-42).
- Intended/expected behavior: the game's build refuses a teleporter with a visitable tile of the map off its surface (`SetupError::TeleporterSurface`, the first in object order; the import's validation passes it on): a monolith's or a gate's on water or rock, a Whirlpool's on land or rock (rock, which nothing walks or sails, by the same reason: the agent's call at E08 T104). Not chosen (decision 272): such an exit left out of its channel's candidates, which would load every map at the cost of a test per candidate and a gate's pair to drop.
- Impact: none on the shipped maps (`h3-map`'s `original_data`: none refused); a crafted map the original may load is refused (the map client's inbox told).
- Community status: not documented.
- Sources: the census (survey §1); the design note §5 (the agent's candidate, accepted at ADV-Q46).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-adventure/src/state/tests/teleporters.rs`, `a_teleporter_off_its_surface_is_refused_when_the_game_is_built`
- Decided by / date: the design note §5 as written (the user 2026-11-06, ADV-Q46, E08 decision 272); built and recorded by E08 T104

### ADV-QUIRK-45 — A Whirlpool's tile under a map-placed boat is never listed
- Class: harmless, not reproduced (no flag; E08 decision 280; A-43)
- Context / rules affected: adventure, ADV-TEL-002 (the Whirlpools' list), ADV-TEL-006 (the Whirlpool, T105a2)
- Original behavior: the setup's walk (`setup_map_objects` 0x4C0CC0) dispatches on a tile's class, the last object placed there, and a boat (class 8) has no case, so a Whirlpool tile under a boat the map places is never appended to the Whirlpools' list, also once the boat has left: never an exit; a visit from it excludes no word of its own (−1), so its draw takes its own Whirlpool's other five tiles too (survey `E08-teleporters.md` §3.1, §15 E11-17b).
- Intended/expected behavior: every visitable tile of every Whirlpool is listed (ADV-TEL-002); the setup refuses a boat on a tile an object is visited from (ADV-SEA-001, `SetupError::Boat`), so no map-placed boat lies on one, and a jump's candidates skip a tile while an empty boat stands on it (the design note §7; `jumps.rs`' candidates since E08 T105a1, the Whirlpools' since T105a2).
- Impact: none on the shipped maps (none holds a boat on a Whirlpool, survey §1); a crafted map's boat there is refused.
- Community status: not documented.
- Sources: code reading (survey §3.1); observation, batch E11b's E11-17 and E11-17b (survey §15).
- Flag: none (not reproduced)
- Defaults: not reproduced in every profile
- Regression test: `crates/h3-adventure/src/state/tests/teleporters.rs`, `the_whirlpools_list_every_tile_with_its_whirlpool` and (an empty boat's tile no candidate) `a_whirlpools_exit_is_drawn_among_the_other_whirlpools_tiles_the_hero_jumping_in_its_boat`; `crates/h3-map/src/tests/teleporters.rs`, `the_teleporters_import_as_their_types` (the boat on a Whirlpool's tile refused)
- Decided by / date: the survey's scoring (§15), not reproduced (the user 2026-11-07, ADV-Q47, E08 decision 280); recorded by E08 T104, the candidates' line by T105a2

### ADV-QUIRK-46 — The Sirens visited again after every battle
- Class: fix-optional (E08 decision 301; A-44)
- Context / rules affected: adventure, ADV-BON-008 (the Sirens), GAM-BAT-014 (the battle's clear of the battle bonuses)
- Original behavior: the Sirens' mark is the hero's status bit 20, one of the bits `hero_battle_bonuses_clear` (from `battle_end` 0x477792) clears with the battle bonuses, so after any battle the hero visits any Sirens again and loses creatures again (survey `E08-garrisons-bonuses.md` §10.5; batch E12's E12-8: the bit cleared by a won battle, the losses and the experience again). The wiki calls it a bug, which HotA fixed; VCMI 1.7.5 does the same as the original.
- Intended/expected behavior: with `quirk.adventure.sirens_again_after_battle` on (`faithful`) the original's: the battle's end clears the Sirens' mark with the rest. Off (`strict-fixed`): the battle's end keeps every Sirens kind's once-mark, so a hero visits Sirens once (decision 308: the original's one mark for every Sirens kept, not one mark per Sirens object as HotA's rule may be, unread).
- Impact: a hero that fights between visits loses creatures at the Sirens again and gains their experience again.
- Community status: documented (the wiki's Sirens: a bug; HotA's fix).
- Sources: code reading (survey §10.5); observation, batch E12b's E12-8 (survey §15).
- Flag: `quirk.adventure.sirens_again_after_battle` (`SIRENS_AGAIN_AFTER_BATTLE`, `QuirkFlag(41)`; the shared pull request of E08 T115b)
- Defaults: on in `faithful`, off in `strict-fixed`
- Regression test: `crates/h3-adventure/src/state/tests/visitables.rs`, `the_sirens_take_their_part_once_and_again_after_a_battle_only_under_the_quirk`; `crates/h3-pack/src/tests.rs`, `the_harvested_sirens_flag`
- Decided by / date: the user 2026-11-11 (ADV-Q49, E08 decision 301: fix-optional; decision 308: the one mark kept); built by E08 T115b

### ADV-QUIRK-47 — The Sirens' survivors cut to 16 bits
- Class: exploit-fix (no flag: state-corrupting, always fixed; E08 decision 301; A-45)
- Context / rules affected: adventure, ADV-BON-008 (the Sirens)
- Original behavior: `sirens_losses` 0x527EC0 computes a stack's survivors as trunc(f32(count) × 0.7) at the x87's 53 bits, then cuts them to 16 bits signed (`movsx eax, ax`, 0x527F03), so a stack of 46 812 or more keeps −32 768 or another wrong count (survey `E08-garrisons-bonuses.md` §10.5).
- Intended/expected behavior: the survivors in full width (the double product's truncation: a stack of 46 812 keeps 32 768, of 1 000 000 keeps 700 000).
- Impact: none below 46 812 creatures in a stack; above it the original corrupts the army.
- Community status: not documented.
- Sources: code reading (survey §10.5).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-adventure/src/state/tests/visitables.rs`, `the_sirens_keep_the_double_products_survivors_in_full_width`
- Decided by / date: the user 2026-11-11 (ADV-Q49, E08 decision 301); built and recorded by E08 T115b

### ADV-QUIRK-48 — A Black Market's purchase paid and lost without room
- Class: bug-fix (no flag: always fixed; E08 decision 366; A-46)
- Context / rules affected: adventure, ADV-MKT-007 (the Black Market's purchase); the town lane's Artifact Merchants on the same window (E09's increment 6)
- Original behavior: `market_buy_artifact_proc` 0x5ED9E0 pays the price and empties the entry whatever `hero_give_artifact` 0x4E3070 did, so a hero with no body position for the artifact and a full backpack (64) pays and the artifact is lost (survey `E08-trades.md` §7.2).
- Intended/expected behavior: the purchase is refused before paying when the hero cannot receive the artifact (`MarketError::NoRoom`): `HeroChange::AddArtifact`'s check (HER-CHG-002, a position that takes it, else the backpack below its most), not the pickups' full-backpack count (A-25); the original's placement otherwise.
- Impact: only a hero with every fitting position worn and a full backpack; the original loses the price and the artifact.
- Community status: not documented (VCMI's backpack is unbounded by default, so the loss does not arise there).
- Sources: code reading (survey §7.2); no batch row (decision 366's, survey §21).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-adventure/src/state/tests/markets.rs`, `a_purchase_is_refused_before_paying_when_the_hero_cannot_receive_the_artifact`
- Decided by / date: the user 2026-11-18 (ADV-Q57 (2), E08 decision 366); built and recorded by E08 T133a2 (the game's half, the payment after the check, by T133b)

### ADV-QUIRK-49 — A special artifact sacrificed for no experience
- Class: harmless, accepted (no flag; E08 decision 367; A-47)
- Context / rules affected: adventure, ADV-ALT-002 (the Altar of Sacrifice's artifacts)
- Original behavior: `altar_artifact_entry` 0x55FC30 gives a special artifact (ARTRAITS.TXT's class S: the Grail, a Spell Scroll, the Ballista, the Ammo Cart, the First Aid Tent; the Spell Book and the Catapult never put on the altar) 0 experience, and `altar_sacrifice` 0x5646A0 destroys it with the others; alone it leaves the total at 0 and Sacrifice disabled (survey `E08-trades.md` §12.2).
- Intended/expected behavior: as the original: such an artifact goes with others for 0, alone it is refused (`AltarError::Nothing`); nothing is corrupted, and the view shows its 0 before the answer.
- Impact: the player loses an artifact for nothing only by naming it beside others; the window shows its value.
- Community status: not documented; VCMI refuses the war machines (D-72, the original's kept).
- Sources: code reading (survey §12.2); observation, batch E14's E14-9 (the Ballista, a Spell Scroll and the Grail 0 beside a treasure's 1 000; survey §21).
- Flag: none (as the original)
- Defaults: as the original in every profile
- Regression test: `crates/h3-adventure/src/state/tests/altar.rs`, `a_sacrifice_of_artifacts_names_its_places_and_takes_learning_per_artifact`
- Decided by / date: the user 2026-11-18 (ADV-Q57 (3), E08 decision 367); built and recorded by E08 T134a

### ADV-QUIRK-50 — The artifacts on the altar lost when the turn's time runs out
- Class: bug-fix (no flag: always fixed; E08 decision 366; A-48)
- Context / rules affected: adventure and game, ADV-ALT-002, GAM-DEC-012 (the Altar's decision and its default answer)
- Original behavior: when the turn's time runs out, `dialog_proc_base` 0x41B1C0 calls `altar_time_expired` 0x565430, which returns only the artifact held on the cursor and closes; the artifacts lying on the altar's places are lost for no experience (survey `E08-trades.md` §12.4; a timed game only).
- Intended/expected behavior: a sacrifice names everything it takes in one answer (`AltarAnswer::Artifacts`, `Creatures`), so nothing lies on an altar between commands; the decision's default answer (`Leave`, the system actor's at the time's end) closes it with everything kept.
- Impact: a timed game's player who left artifacts on the altar loses them in the original.
- Community status: not documented.
- Sources: code reading (survey §12.4); no batch row (decision 366's, survey §21).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `crates/h3-game/src/tests/altar.rs`, `an_altars_visit_opens_its_decision_for_its_owner_until_it_is_left`
- Decided by / date: the user 2026-11-18 (ADV-Q57 (2), E08 decision 366); built and recorded by E08 T134a

### ADV-QUIRK-51 — Dimension Door's target reads hidden tiles
- Class: fix-optional (the user, 2026-11-21, ADV-Q63, E08 decision 399; A-53)
- Context / rules affected: adventure, ADV-SPL-008 (the door's target), ADV-SPL-009, ADR-0016 point 4 (the legal moves never depend on a hidden tile)
- Original behavior: the door's target dialog (`door_target_create` 0x4916F0, `door_target_proc` 0x491900) shows its cursor over any tile of the view whose map item has neither bit 0x100 (blocked: an object's blocked tile, rock) nor 0x1000 (an entrance, a hero's tile), with no fog test: a hidden free tile is a target, a hidden blocked one is not, and the cursor tells which hidden tiles are free; a click on a hidden blocked tile is no cast and reveals nothing (survey `E08-spells.md` §8.2).
- Intended/expected behavior: the targets depend only on what the player knows: an explored free tile, or any hidden tile in the window; at the cast a hidden target is revealed to the caster's player, that tile alone, and one that is blocked, an entrance or of the wrong kind fails, charged (the points, the spell points, the cast); a hidden free one of the hero's kind is the arrival (increment 15's design note §11.2).
- Impact: information, rare: the cursor scouts the fog in a 19 × 17 window; the AI's legal moves would read hidden tiles.
- Community status: not documented as a bug; VCMI 1.7.5 accepts hidden tiles (`ignoreFow`, `exposeFow` true), as the flag's on side.
- Sources: code reading (E08 T137a, survey §8.2); observation: batch E15's E15-8 (the cursor on a hidden free tile, none on a hidden tree; the tree's click nothing; the door onto the hidden free tile and its reveal).
- Flag: `quirk.adventure.door_reads_hidden`
- Defaults: faithful = on, strict-fixed = off
- Regression test: `crates/h3-adventure/src/state/tests/door.rs`, `a_hidden_target_reads_the_truth_under_adv_quirk_51_or_is_revealed_without_it`
- Decided by / date: the user 2026-11-21 (ADV-Q63, E08 decision 399); the flag in the profiles by E08 T140; built by E08 T143b

### ADV-QUIRK-52 — Scuttle Boat's target reads hidden tiles
- Class: fix-optional (the user, 2026-11-21, ADV-Q63, E08 decision 402; A-50)
- Context / rules affected: adventure, ADV-SPL-004 (Scuttle Boat's target), ADR-0016 point 4 (the legal moves never depend on a hidden tile)
- Original behavior: Scuttle Boat's target dialog (`scuttle_target_create` 0x491AF0, `scuttle_target_proc` 0x491D00) shows its cursor over any tile of the view whose class is an empty boat's, with no fog test: a hidden empty boat is a target, and the cursor tells which hidden tiles hold one; a hidden tile without one is no target. A sunk hidden boat's tile stays unexplored (survey `E08-spells.md` §6).
- Intended/expected behavior: the targets depend only on what the player knows: an explored tile with an empty boat, or any hidden tile in the window; at the cast a hidden target is revealed to the caster's player, that tile alone, in every outcome, and one without an empty boat fails, charged (increment 15's design note §11.3).
- Impact: information, rare: the cursor scouts the fog for boats in a 19 × 17 window; the AI's legal moves would read hidden tiles.
- Community status: not documented as a bug; VCMI 1.7.5 tests the fog (`ignoreFow` false), as the flag's off side.
- Sources: code reading (E08 T137a, survey §6); observation: batch E15's E15-10 (the cursor on a hidden empty boat, none on a hidden tree; the hidden boat sunk, its tile still unexplored).
- Flag: `quirk.adventure.scuttle_reads_hidden`
- Defaults: faithful = on, strict-fixed = off
- Regression test: `crates/h3-adventure/src/state/tests/boat_spells.rs`, `a_hidden_target_reads_the_truth_under_adv_quirk_52_or_is_revealed_without_it`, `scuttle_boat_is_refused_outside_its_window_and_without_an_empty_boat`
- Decided by / date: the user 2026-11-21 (ADV-Q63, E08 decision 402); the flag in the profiles by E08 T140; built by E08 T143a

### ADV-QUIRK-53 — Summon Boat's boat by steps, levels ignored
- Class: fix-optional (the user, 2026-11-21, ADV-Q63, E08 decision 400; D-75)
- Context / rules affected: adventure, ADV-SPL-003 (Summon Boat's choice)
- Original behavior: after the hero's last boat (its captain, nobody aboard), `summon_boat_choice` (0x4E54A0) takes among the empty boats of the current player or of nobody the least |dx| + |dy| from the hero, the levels ignored (a boat underground as near as one on the surface), a tie to the later in the game's vector (`jg` at 0x4E5530) (survey `E08-spells.md` §5).
- Intended/expected behavior: the least dx² + dy² on the hero's level, a tie to the lower index (decision 400); the hero's last boat still first, from any level.
- Impact: gameplay, small: which boat comes when several are free, and whether one comes from another level.
- Community status: the manual names the hero's own boats first; VCMI 1.7.5 takes the nearest by straight distance of any owner (its owner test refuted by E15-9b).
- Sources: code reading (E24 M4 T2d3, E08 T137a, survey §5); observation: batch E15's E15-9a (the hero's last boat from the underground), E15-9b (the player's own boat over another player's nearer one; Manhattan and straight distance agreed there, levels and ties not told apart).
- Flag: `quirk.adventure.summon_boat_by_steps`
- Defaults: faithful = on, strict-fixed = off
- Regression test: `crates/h3-adventure/src/state/tests/boat_spells.rs`, `summon_boat_brings_the_nearest_own_or_nobody_s_boat_by_steps_or_by_distance`, `a_tie_goes_to_the_later_boat_by_steps_and_to_the_lower_by_distance`
- Decided by / date: the user 2026-11-21 (ADV-Q63, E08 decision 400); the flag in the profiles by E08 T140; built by E08 T143a

### ADV-QUIRK-54 — A re-cast of Fly or Water Walk is refused while it is on
- Class: fix-optional (the user, 2026-11-21, ADV-Q63, E08 decision 403; A-51)
- Context / rules affected: adventure, ADV-SPL-005, ADV-SPL-006 (the cast's own test)
- Original behavior: Fly (`adventure_spell` 0x41C490 at 0x41C6B8) does nothing at all, free and silent, while the hero's +0x112 is set or it wears Angel Wings (72); Water Walk (0x41C796) likewise on land while +0x116 is set or it wears Boots of Levitation (90). So a re-cast at a higher mastery (Air or Water Magic learned the same day, a raising ground) never raises the level (survey `E08-spells.md` §7.1). The wiki calls it a bug, fixed in HotA.
- Intended/expected behavior: a cast is refused only when its level would not exceed the hero's level now (the artifacts' 3 included); a higher one raises the day's level.
- Impact: gameplay, rare: a hero whose mastery rises during the day; with the artifacts' 3 either way nothing is cast.
- Community status: documented on the wiki's Fly page as a bug; HotA fixed it.
- Sources: code reading (E08 T137a, survey §7.1); observation: batch E15's E15-11 (the second Fly free and nothing, Angel Wings nothing), at one mastery (its raised re-cast not played).
- Flag: `quirk.adventure.spell_recast_refused`
- Defaults: faithful = on (`CastError::AlreadyOn`), strict-fixed = off (`CastError::NotHigher` when the level would not rise)
- Regression test: `crates/h3-adventure/src/state/tests/spells.rs`, `a_recast_is_refused_free_under_adv_quirk_54_and_only_a_higher_one_is_taken_off`
- Decided by / date: the user 2026-11-21 (ADV-Q63, E08 decision 403); the flag in the profiles by E08 T140; built by E08 T142a

### ADV-QUIRK-55 — Dimension Door's wrong water or land target fails, charged
- Class: fix-optional (the user, 2026-11-21, ADV-Q63, E08 decision 403; A-52)
- Context / rules affected: adventure, ADV-SPL-009 (the door's effect), ADV-SPL-008
- Original behavior: the dialog offers water and land alike; after it `adventure_spell_cast` (0x41D090) tests the kind (a hero in a boat needs water, terrain 8, one on land needs land) and on the wrong one shows GENRLTXT 71 ("failed"), then spends everything anyway: the movement points (300, 200 at Expert), the spell points and one of the day's casts (survey `E08-spells.md` §8.1 step 5).
- Intended/expected behavior: an explored target of the wrong kind is not offered (`CastError::WrongKind`, free); a hidden one, whose kind the player cannot know, stays a target and fails, charged, as the original's (increment 15's design note §10.5).
- Impact: gameplay, small: a misclick on visible water costs a cast and 300 points.
- Community status: VCMI 1.7.5 keeps the original's with `waterLandFailureTakesPoints` true (SoD's).
- Sources: code reading (E08 T137a, survey §8.1); observation: batch E15's E15-7 (the cursor over water accepted; GENRLTXT 71, the hero stays, 300 points and 25 spell points spent, the cast used; the next refused, 339).
- Flag: `quirk.adventure.door_failure_charged`
- Defaults: faithful = on (`CastFailure::Target`, the game's `CastFailed`), strict-fixed = off (`CastError::WrongKind` for an explored target)
- Regression test: `crates/h3-adventure/src/state/tests/door.rs`, `a_wrong_kind_fails_charged_under_adv_quirk_55_or_is_refused_without_it`, `a_hero_in_a_boat_takes_it_through_the_door`; `crates/h3-game/src/tests/casts.rs`, `dimension_door_s_wrong_target_is_refused_free_or_charged_under_adv_quirk_55`
- Decided by / date: the user 2026-11-21 (ADV-Q63, E08 decision 403); the flag in the profiles by E08 T140; built by E08 T143b

### ADV-QUIRK-56 — Dimension Door's pick reaches a tenth row
- Class: bug-fix (the user, 2026-11-21, ADV-Q63, E08 decision 401; A-54, D-76)
- Context / rules affected: adventure, ADV-SPL-008 (the door's window), ADV-SPL-004 (Scuttle Boat's, the same window)
- Original behavior: the dialog's view is centred on the hero (its corner the hero's tile less (9, 8)) and picks the tile at (x / 32, y / 32) of the pointer, while tiles are drawn at y 8 + 32 j: the lower 8 pixels of each drawn row pick the row below, and the area's last 8 pixel rows pick row 17, drawn nowhere, so the door reaches dy −8 to +9 (survey `E08-spells.md` §8.2).
- Intended/expected behavior: the window 9 columns and 8 rows around the caster on its level (`[params.spells]`' `target_range`, VCMI's `rangeX` 9, `rangeY` 8): no tenth row.
- Impact: gameplay, tiny: one row more below the hero, reached by a pointer in the view's last 8 pixel rows.
- Community status: not documented; VCMI 1.7.5 uses 9 × 8.
- Sources: code reading (E08 T137a, survey §8.2); observation: batch E15's E15-16 (from (17, 10) the pointer at y 548 picks (17, 19), the door's cursor, the hero there).
- Flag: none (fixed in every profile)
- Defaults: the window 9 × 8 in every profile
- Regression test: `crates/h3-adventure/src/state/tests/door.rs`, `the_door_is_refused_without_points_casts_or_a_target_in_its_window`
- Decided by / date: the user 2026-11-21 (ADV-Q63, E08 decision 401); built by E08 T143b (the window since E08 T143a, Scuttle Boat's)

### ADV-QUIRK-57 — Water Walk is cast in a boat and holds after landing
- Class: harmless, accepted (the user, 2026-11-21, ADV-Q63, E08 decision 403; A-49)
- Context / rules affected: adventure, ADV-SPL-006, ADV-SPL-002
- Original behavior: in a boat (+0x105 bit 18) Water Walk skips both of its tests (already on, Boots of Levitation) and is cast, charged: +0x116 the mastery. At sea the price and the pathfinder take −1 for a hero in a boat, so the level does nothing there, but a landing does not clear it, so the hero water-walks ashore the same day (survey `E08-spells.md` §7.1; batch E15's E15-12: 20 → 8 points aboard, Water Walk 0, after landing three steps over a strait's water at 140 each).
- Intended/expected behavior: as the original (accepted: a cast paid for, used later the same day).
- Impact: gameplay, small: a cast aboard ahead of a landing.
- Community status: not documented.
- Sources: code reading (E08 T137a, survey §7.1); observation: batch E15's E15-12.
- Flag: none (accepted)
- Defaults: the original's in every profile
- Regression test: `crates/h3-adventure/src/state/tests/spells.rs`, `aboard_fly_is_refused_and_water_walk_is_cast_without_its_tests`
- Decided by / date: the user 2026-11-21 (ADV-Q63, E08 decision 403); built by E08 T142a

### ADV-QUIRK-58 — A neutral mine's guards kept at a count of 0 after a draw
- Class: bug-fix (no flag: always fixed; the user, 2026-11-25, at E08 T144a1's start, E08 decision 419)
- Context / rules affected: adventure, ADV-MIN-002 (the guards' battle)
- Original behavior: after a **draw** at a neutral mine's single stack, `monster_battle` 0x4AC580 returns −1 and writes the count left of its creature, 0, to its count argument whatever the winner (0x4AC905 to 0x4AC913); `visit_mine` 0x4A39A0 writes it into slot 0's count and keeps the creature there (0x4A3AEB). `army_has_creatures` 0x4496A0 reads only the types, so the mine still holds guards: the next visitor is asked ADVEVENT 84 again and, accepting, fights a battle of 0 creatures (what that battle does: not read).
- Intended/expected behavior: every survivor counted, so a draw leaves no guards and the next visit flags the mine at once (`end_mine_battle`); a loss, a retreat or a surrender keeps the survivors as before.
- Impact: gameplay, tiny: only after a drawn battle at a neutral mine's single stack; the original asks once more and fights an empty battle.
- Community status: not documented.
- Sources: code reading (the map-client lane, E24 M5 T1b, `docs/epics/E24-design.md` §5.23: 0x4A3AEB, 0x4496A0), confirmed by a second reading (E08 T144a1: `monster_battle`'s tail, the count of its type written after `adventure_battle` returns; `visit_mine`'s write on any winner but the hero, 0x4A3AE3 to 0x4A3AEB); survey `E08-economy.md` §3.2.
- Flag: none (fixed in every profile)
- Defaults: no guards after a draw in every profile
- Regression test: `crates/h3-adventure/src/state/tests/mines.rs`, `a_mine_battle_s_end_keeps_the_survivors_or_flags_the_mine_after_the_levels` (since E08 T84a)
- Decided by / date: the user 2026-11-25 (E08 decision 419; the map-client lane's inbox note); recorded by E08 T144a1, no code change

### ADV-QUIRK-59 — The last town's warning only to the player in turn
- Class: harmless, accepted (no flag; E10 decision 12; A-55)
- Context / rules affected: game, GAM-END-002 (the seven days); the clients' boxes
- Original behavior: the check's GENRLTXT 7 ("…you have lost your last town. If you do not conquer another town in the next week, you will be eliminated.") is shown only when its colour is a human here and the current player (`scenario_condition_met` 0x4F2CE0, `player_id_is_human_here` 0x4CE970); a town is captured only in an enemy's turn, so only a colour that starts without a town sees it (at its first End Turn); one whose last town is captured learns of the days from its next turn start's ArrayTxt 128 ("you only have 7 days left").
- Intended/expected behavior: as the original: the engine tells the fact whenever it happens (`LastTownLost` to the player, `DaysLeft` at each of its turn starts); the clients (the shell, the map client) show GENRLTXT 7 only when the player is the one acting.
- Impact: none on play: a message's moment; the same seven turns.
- Community status: not documented.
- Sources: code reading (survey `E10-teams.md` §2); recorded by the map client lane's `game-week` (a start without a town warned at the first End Turn).
- Flag: none (the clients' rule)
- Defaults: as the original in every profile
- Regression test: `crates/h3-game/src/tests/end.rs`, `a_player_without_a_town_is_defeated_after_seven_of_its_own_turns` and `a_town_lost_sets_the_days_at_the_captures_check_and_one_taken_clears_them` (the events the clients' rule reads)
- Decided by / date: the user 2026-11-27 (ADV-Q65, E10 decision 12); built and recorded by E10 T4

### ADV-QUIRK-60 — A human banished by the days told in the third person
- Class: harmless, accepted (no flag; E10 decision 12; A-56)
- Context / rules affected: game, GAM-END-002, GAM-END-003; the clients' boxes
- Original behavior: GENRLTXT 8 ("…your heroes abandon you, and you are banished from this land.") needs the colour to be a human here and the current player, but the days reach 0 at the colour's own turn's end, after that turn's own check, and the next check is another colour's: in a single scenario or the hot seat the banished human is always told GENRLTXT 9 ("%s's heroes have abandoned him…") with its own name, as any other player.
- Intended/expected behavior: as the original: the engine tells `PlayerDefeated { why: DaysOut }` to every player; the clients show GENRLTXT 8 to the defeated player only when it is the one acting (in practice never), else GENRLTXT 9.
- Impact: none on play: the text of a box.
- Community status: not documented.
- Sources: code reading (survey `E10-teams.md` §2).
- Flag: none (the clients' rule)
- Defaults: as the original in every profile
- Regression test: `crates/h3-game/src/tests/end.rs`, `a_player_without_a_town_is_defeated_after_seven_of_its_own_turns` (the defeat at another player's check)
- Decided by / date: the user 2026-11-27 (ADV-Q65, E10 decision 12); built and recorded by E10 T4

### ADV-QUIRK-61 — No check at the game's first turn's start
- Class: harmless, accepted (no flag; E10 decision 13; A-57)
- Context / rules affected: game, GAM-END-006 (the check's moments)
- Original behavior: `play_run` 0x4EFC58 runs the first day's events, not `player_turn_start`'s check, so the game's first turn starts unchecked: a colour that starts without a town is warned (and its seven days set) at its first End Turn's check, not at the start (Knee Deep in the Dead, Pirates!, Adventures of Jared Haret).
- Intended/expected behavior: as the original: building the game checks nothing and the first turn's start runs no check; every later human turn start does.
- Impact: none on play: the same seven turns.
- Community status: not documented.
- Sources: code reading (survey `E10-teams.md` §4.1); recorded by the map client lane (E24 M4: a map's first End Turn shows the first GENRLTXT 7).
- Flag: none (as the original)
- Defaults: as the original in every profile
- Regression test: `crates/h3-game/src/tests/end.rs`, `the_games_first_turn_start_runs_no_check`
- Decided by / date: the user 2026-11-27 (ADV-Q65, E10 decision 13); built and recorded by E10 T4

### ADV-QUIRK-62 — A human defeated in its own turn keeps its map until its End Turn
- Class: harmless, accepted (no flag; E10 decision 30; A-58)
- Context / rules affected: game, GAM-END-003 (a defeated player's turn), GAM-END-001; the clients' screens
- Original behavior: a human that loses its last hero in its own turn while holding no town is told GENRLTXT 96 and is out of the game, but its turn does not pass: its map stays open (it is still the current player) until it presses End Turn; then the next player's turn starts as usual (batch GAM-1 row GAM-1-7, both runs).
- Intended/expected behavior: the engine ends the defeated player's turn at once (E10 decision 19: nothing is left for it to do but End Turn; the env and the server never wait on a defeated seat). The clients keep the original's flow: after `PlayerDefeated` told to the acting human (GENRLTXT 96), they leave its map with End Turn alone before showing the next turn.
- Impact: none on play: the same state; only who triggers the pass to the next player.
- Community status: not documented.
- Sources: observation, `experiments/results/E10-batch-GAM-1d.md` and `-run2.md`, GAM-1-7 (survey `E10-teams.md` §10.1).
- Flag: none (the clients' rule)
- Defaults: the engine's in every profile; the clients as the original
- Regression test: `crates/h3-game/src/tests/end.rs`, `a_player_whose_last_hero_leaves_in_its_own_turn_is_out_and_the_turn_passes_on`
- Decided by / date: the user 2026-12-01 (E10 decision 30); recorded by E10 T5

### ADV-QUIRK-63 — Goal 5's start drop compares a human's team with the hero's owner's colour
- Class: wrong team tested, fixed (no flag; E10 decision 39; A-59)
- Context / rules affected: game, GAM-VIC-001 (the build's settling of a special victory "defeat a hero")
- Original behavior: at the game's start `victory_standard_set` 0x4BF780 drops goal 5 (the standard victory alone) when a human colour's **team byte** equals the hero's **owner's colour number** (0x4BF98C), never looking up the owner's own team. A map without teams gives each colour the team of its own number (`map_teams_default` 0x4C47D8), so there it reads "the hero's owner is human"; on a map with teams it tests an unrelated team: the goal is dropped or kept by whichever human sits on the team numbered like the owner's colour.
- Intended/expected behavior: the engine drops goal 5 when the hero's owner's own team holds a human (one of its players human), as the original means and does on every map without teams.
- Impact: none on the shipped maps (goal 5's heroes all belong to computer-only colours; Thousand Islands (allies)' Teal has no team 5); a setup with teams (an edited map, a hosted game) keeps or drops the goal by the right team.
- Community status: not documented.
- Sources: code reading, survey `E10-conditions.md` §1.2 and §6 (A-59); VCMI checks the owner's team; confirmed by batch GAM-2's row 3 (E10 T11, `experiments/results/E10-batch-GAM-2f.md`: Red human on team 1, the hero Blue's on team 0, the goal dropped; `-2g.md`: the teams swapped, kept).
- Flag: none (a reading with no engine counterpart: the engine has no team byte to compare with a colour)
- Defaults: the engine's in every profile
- Regression test: `crates/h3-game/src/tests/conditions.rs`, `the_build_drops_the_goals_and_losses_the_original_drops` (the `crossed` seats)
- Decided by / date: the user 2026-12-02 (E10 decision 39, ADV-Q66); recorded by E10 T10a2

### ADV-QUIRK-64 — Withdrawn (was: the creatures goal counts a garrison hero's army twice)
- **Withdrawn** (E10 T11, 2026-12-03: batch GAM-2's row 1, the condition the survey's A-60 named; classed fixed by E10 decision 37, ADV-Q66). The code reading (survey `E10-conditions.md` §1.3: `scenario_condition_test` 0x5F1B10 counts the creature over the current player's hero list, then over each of its towns' shown armies, `town_garrison_army` 0x5C1460, a garrison hero's army where one stands) counted a garrison hero twice only if the hero stayed in its player's hero list. It does not: a hero moved into a town's garrison row leaves the list (the player record's heroes 0), so its army counts once, in its town's bar (`experiments/results/E10-batch-GAM-2a.md` and `-run2.md`: ten Pikemen in the garrison did not meet a goal of 15; fifteen met it at the turn's end). The original counts each army once, which is no quirk: GAM-VIC-005 counts so (`crates/h3-game/src/tests/goals.rs`, `the_creatures_goal_counts_each_army_once_a_garrison_hero_s_in_its_town`). The id is not reused.

### ADV-QUIRK-65 — Goals 3, 4, 5 and 7 ignore the computers-too flag
- Class: harmless, accepted (no flag; E10 decision 37; A-61)
- Context / rules affected: game, GAM-VIC-003 (the human test), GAM-VIC-007, GAM-VIC-008 (and goals 5 and 7, T10b2)
- Original behavior: the tests of the town's upgrade (0x5F1D40), the Grail (0x5F1EF0), a hero's defeat (0x5F2100) and a monster's (0x5F2390) never read the condition's computers-too flag: a computer meets them as a human does; the others test the current player's team for a human unless the flag is set.
- Intended/expected behavior: the original's. The editor sets the flag for goals 3, 4 and 7 on every map and never for goal 5, whose verdict is the human team's anyway (GAM-VIC-015, `ADV-QUIRK-66`).
- Impact: none on the shipped maps; a hand-made map clearing the flag for goals 3, 4 or 7 still lets a computer win by them.
- Community status: not documented; VCMI applies the flag to every goal.
- Sources: code reading, survey `E10-conditions.md` §1.3 and §6 (A-61).
- Flag: none (no shipped map differs)
- Defaults: the original's in every profile
- Regression test: `crates/h3-game/src/tests/goals.rs`, `the_upgrade_goal_is_met_by_the_towns_owner_with_its_hall_and_fort` (a computer's town meets it), `the_artifact_goal_is_met_by_a_hero_holding_it_or_every_part_of_its_set` (the human test)
- Decided by / date: the user 2026-12-02 (E10 decision 37, ADV-Q66); recorded by E10 T10b1a

### ADV-QUIRK-66 — Goal 5 counts only for the viewing player's team
- Class: wrong player tested, fixed (no flag; E10 decision 38; A-62)
- Context / rules affected: game, GAM-VIC-015 (the verdict), GAM-VIC-009 (goal 5, T10b2)
- Original behavior: `scenario_victory_test` 0x4F15E0 ends the game by a defeated goal hero only when the met colour is on the viewing player's team: in a single player game the human's, in a hot seat whichever human viewed last; a computer's or a monster's defeat of the hero ends nothing and leaves the goal unmeetable.
- Intended/expected behavior: the engine's verdict counts goal 5 for the met player's team when that team holds a human; otherwise it clears the latch and goes on (the standard victory, which goal 5 always has, decides).
- Impact: a hot seat's end no longer depends on who viewed last; the single player game is unchanged.
- Community status: the client lane's note of 2026-11-13; VCMI counts it for any human's team.
- Sources: code reading, survey `E10-conditions.md` §1.3, §1.4 and §6 (A-62); confirmed by batch GAM-2's row 4 (E10 T11, `experiments/results/E10-batch-GAM-2h.md`: Blue's computer beat Tan's goal hero, the condition met by Blue, nothing ended; the game ended later by conquest).
- Flag: none (a reading with no engine counterpart: the engine has no viewing player)
- Defaults: the engine's in every profile
- Regression test: `crates/h3-game/src/tests/goals.rs`, `a_hero_goal_counts_only_for_a_team_holding_a_human` (the latch set directly until T10b2 tests goal 5 in play)
- Decided by / date: the user 2026-12-02 (E10 decision 38, ADV-Q66); recorded by E10 T10b1a (the verdict), its test in play by T10b2

### ADV-QUIRK-67 — The score's Hard factor is below 1.3
- Class: harmless, accepted (no flag; E10 decision 39; A-63)
- Context / rules affected: game, GAM-SCO-002 (the final score)
- Original behavior: `scenario_win_screen` 0x4F3F60 multiplies the base by `difficulty_score_factors` 0x67F558's `f32` 1.3, which is 10 905 190 / 2²³, a little below 1.3; the product is exact in the x87 and `crt_ftol` truncates it, so on Hard a base that is a multiple of 10 scores one nearer zero than 13 × base / 10 (200 → 259, −130 → −168). Easy's 0.8 and Very Hard's 1.6 are a little above theirs, which truncation hides.
- Intended/expected behavior: the original's number: the engine multiplies by the `f32` factor exactly, as an integer over its power of two.
- Impact: a won game's score on Hard is one point lower for a base that is a multiple of 10; the shell shows the original's number.
- Community status: not documented (the wiki and the players' formula give 1.3 without rounding).
- Sources: code reading, survey `E10-conditions.md` §3 and §6 (A-63); the factors read from `Heroes3.exe` at E10 T10c; confirmed by batch GAM-2's row 9 (E10 T11, `experiments/results/E10-batch-GAM-2l.md`: Hard, the base 220 scored 285).
- Flag: none (the original's arithmetic, harmless)
- Defaults: the original's in every profile
- Regression test: `crates/h3-game/src/tests/score.rs`, `the_total_is_the_base_times_the_difficultys_f32_factor_truncated` and the property `the_total_equals_the_f32_product`
- Decided by / date: the user 2026-12-02 (E10 decision 39, ADV-Q66); recorded by E10 T10c

### ADV-QUIRK-68 — The new day's test of the resources goal never meets
- Class: harmless, accepted (no flag; E10 decision 46; A-64)
- Context / rules affected: game, GAM-VIC-006 (the special victory "accumulate a resource"), GAM-VIC-003 (the moments)
- Original behavior: `new_day` 0x4C8227 tests goal 2 after the day's income and runs the check only when it is met, but it runs with the current player 8 (no colour), whose "defeated" byte is the day's number (+0x1F63E, 1 to 7): the test's first condition always fails and the new day never meets the goal. A human's turn start tests it again (`player_turn_start` 0x4CC823) before the timed events, and finds the income there.
- Intended/expected behavior: the original's: the engine has no new-day moment; the goal is tested at the turn's end and a human's turn start (and, from T10b1b, at a visit's end and an event).
- Impact: none visible: a computer reaching the amount by its income meets it at its turn's end, a human at its turn start.
- Community status: not documented.
- Sources: code reading before T10b1 (design note §26's "As read", `docs/exe/map.toml` `new_day`); survey `E10-conditions.md` §6 (A-64).
- Flag: none (a test that never meets has no engine counterpart)
- Defaults: the original's in every profile
- Regression test: `crates/h3-game/src/tests/goals.rs`, `a_goal_met_at_the_turns_end_ends_the_game_its_players_team_the_winner` (the income met at the human's turn start)
- Decided by / date: the user 2026-12-02 (E10 decision 46); recorded by E10 T10b1a

### ADV-QUIRK-69 — Severe's 0.7 truncates one below 70 %
- Class: harmless, accepted (no flag; E10 decision 57; A-65)
- Context / rules affected: game, GAM-HCP-001 (the handicap's cut of the starting amounts), GAM-HCP-002 (the day's gold; E10 T15b)
- Original behavior: `new_game_heroes` 0x4C03B1 multiplies each starting amount by the double 0.7 (0x3FE6666666666666, a little below 7/10) in the x87 at 53 bits and `crt_ftol` truncates, so some amounts end one below floor(7 r / 10): 90 → 62, 170 → 118, 180 → 125, 330 → 230 … (37 443 of the first 2 000 000; gold 20 500 to 21 000, 10 500 to 11 000, 700, a computer's 5 500 to 5 800; never wood, ore or a rare resource at a start). Mild's 0.85 gives floor(85 r / 100) for every amount below 2 000 000. The day's gold (`player_gold_income` 0x4C7930) multiplies the same way: 350 → 244, 650 → 454, 700 → 489, 1 350 → 944 (a town's 500 to 4 000 and a mine's 1 000 multiples exact); the day's six resources subtract 0.3 times the amount and never fall.
- Intended/expected behavior: the original's number: the engine multiplies by the 53-bit double exactly (`h3_kernel::arith::X87`, no float).
- Impact: one gold less for some handicapped amounts, at the start and on some days; never a resource.
- Community status: not documented (the wiki gives 30 % off, rounded down).
- Sources: code reading, survey `E10-bonus.md` §1.6 (A-65; the counts by an exhaustive comparison of the 53-bit product with the exact fraction); confirmed by batch GAM-3's rows 4 and 5 (E10 T16, `experiments/results/E10-batch-GAM-3d.md`: Severe's 20 900 → 14 629 and 20 800 → 14 559 at the start, 2 850 → 1 994 a day).
- Flag: none (the original's arithmetic, harmless)
- Defaults: the original's in every profile
- Regression test: `crates/h3-game/src/tests/start.rs`, `severes_share_truncates_one_below_seventy_percent_for_some_amounts` and the property `the_handicaps_cut_equals_the_53_bit_product`; the day's: `crates/h3-game/src/tests/income.rs`, `severes_day_gold_truncates_one_below_seventy_percent_for_some_sums` and the property `the_factors_equal_the_exact_rational_products`
- Decided by / date: the user 2026-12-04 (E10 decision 57, ADV-Q67); recorded by E10 T15a, the day's gold by T15b

### ADV-QUIRK-70 — An Artifact bonus without a hero is lost
- Class: harmless, accepted (no flag; E10 decision 57; A-66)
- Context / rules affected: game, GAM-BON-004 (the starting bonus Artifact)
- Original behavior: the scenario screen keeps a colour's bonus across a change of map (CLT-Q153 (a)), so a colour can begin on Artifact without a hero; `new_game_heroes` 0x4C035F finds no first hero and no list entry, gives nothing, and still records the bonus as Artifact (game +0x1F864 + c), which the scenario information shows.
- Intended/expected behavior: the original's: the engine accepts the choice, draws nothing, gives nothing, and keeps the drawn bonus Artifact; the shell offers what the original offers (Artifact skipped for a colour with no hero, E27 §3.14).
- Impact: none for a player choosing through the original's screen; a host that sets Artifact for a colour with no hero gives it nothing.
- Community status: not documented.
- Sources: code reading, survey `E10-bonus.md` §1.2 and §4 (A-66); the census of the 159 shipped maps (§3: 28 colours start without a hero); confirmed by batch GAM-3's row 3 (E10 T16, `experiments/results/E10-batch-GAM-3c.md`: Arrogance on Artifact, then Rebellion: no hero, nothing given, the drawn bonus Artifact).
- Flag: none (nothing to give)
- Defaults: the original's in every profile
- Regression test: `crates/h3-game/src/tests/start.rs`, `an_artifact_bonus_without_a_hero_gives_nothing_and_stays_artifact`
- Decided by / date: the user 2026-12-04 (E10 decision 57, ADV-Q67); recorded by E10 T15a

### ADV-QUIRK-71 — The mouse search's slips
- Class: **fix-optional** (the user, 2026-12-05, F4's checkpoint: one flag for the route's slips)
- Context / rules affected: adventure, ADV-MOV-012 (a hero's route to a tile, past today's reach; F4, MCL-Q88)
- Original behavior: the path the original shows to a clicked tile is `pathfinder_run` 0x56B440's mode 0 (`movement_calculations_mouse` 0x4194A0), whose loop has four slips: it stops once the destination's node is first reached, so its path is not always the cheapest (0x56BC7E; E24 design §4.10, MCL-Q19); its open list, at 500 entries, drops its best entry before an insert, so a large search loses nodes it would expand next (0x4B1DE7; survey `E31-computer-player.md` §1.11, #74); a step a node's points do not pay starts a new day with the whole maximum and is not taken off it (0x4B252A, #75); the diagonal exception reads the run's start points less the cost, negative past the first day, so it never applies there (#76). Since E12 T4b two more, in the cursor's count of each step's days (0x40E98F to 0x40E9A8: `(cost - points - 1) / +0x49 + 1`): it divides by the hero's day maximum as kept since its turn's start (`+0x49`, written at the turn's start, by the objects' gains and by the Admiral's Hat's boarding or landing; the original refreshes it otherwise only when the hero screen closes, `hero_screen_day_maximum` 0x4E1A33), stale after an army, artifact or skill change in the day, while the search's own new days use the maxima as they stand; and it counts every later day with the same maximum, the Stables' points included past the week's end, where `new_day_week_events` 0x4C8780 clears the Stables' mark.
- Intended/expected behavior: the cheapest route (the destination taken when its node is expanded), no cap on the open list, the new day's first step charged, the exception read from the node's points; the days counted over the hero's day maximum on its surface as it stands (its army, details, owner's Lighthouses and week marks: the search's), to the week's end, and after it without the week marks (`DayMaxima`, E12 T4b).
- Impact: the path shown (and its days) only: a route is a query, `MoveHero` checks each step it is given; no command, hash or replay reads it. The kept maximum itself is not this flag's and stays the original's in every profile: the hero's movement bar (`OwnHeroView`'s `max_movement`), the Admiral's Hat's conversion (ADV-SEA-002, ADV-SEA-003: the points it converts were given from it) and the dig's full-day test (E09 increment 8, `dig_full_day_test` 0x40ECE7: points left equal to it) read it; the engine has no hero screen, so it never refreshes it in the day (E12 decision 31).
- Community status: the count's two slips fixed in ERA 2.200 (its `CHANGELOG.md`, `game bug fixes extended.dll`: the maximum movement points left stale in many places, several faults in the path length's computation, one wrong construction of the hero's route, the Stables' end now in the days of travel; which of the search's slips ERA's route fix meets is not read), and the Stables' in HotA 1.5.0 (its changelog, the Stables' and the Watering Place's, by E35 T1f's reading). The four slips of the search not documented.
- Sources: code reading (E31 T2i0's port of the search, #74 blind-confirmed; #75, #76 read there; the stop read at E24 M3 T6a1, the harness reading each tile's cost after a run to it; the count's divisor 0x40E9A5 and the hero screen's refresh read at E12 T4b; `hero_max_movement` 0x4E4D90 at the turn's start, survey `E08-hero-movement.md` §1.4); ERA's and HotA's changelogs (facts only, E35 decision 7; WOG-Q5 (2) (a), (b)).
- Flag: `quirk.adventure.route_slips` (`ROUTE_SLIPS`, `QuirkFlag(81)`; registered by F4's `shared/f4-route-flag`, read by the route from F4, by its day count from E12 T4b)
- Defaults: on in `faithful` (the original's path and days), off in `strict-fixed` (the cheapest, its days anew); E35's two ERA profiles off (E35 increment 3)
- Regression test: F4's route tests (`crates/h3-adventure`), both ways; the count: `crates/h3-adventure/src/search/tests.rs`, `a_route_counts_its_days_over_the_kept_maximum_or_the_day_s_own_without_adv_quirk_71`, `a_route_s_days_past_the_week_s_end_count_without_the_week_marks`
- Decided by / date: the user 2026-12-05 (F4's checkpoint); the count's two slips the user 2026-12-06 (E12 decision 31, WOG-Q5 (2) (a), (b); E12 T4b)

### ADV-QUIRK-72 — A flyer stopped on a guarded tile is not attacked
- Class: **fix-optional** (the user, 2026-12-06, F5's checkpoint, ADV-Q69: a quirk flag; A-67)
- Context / rules affected: adventure and game, ADV-MOV-013 (a walk stopped by its player; F5, MCL-Q87), ADV-MOV-016 (a flight with its stop in one command, `FlyTo`; A-75, E12 T39), GAM-DEC-014 (the walk in progress and its stop), ADV-MON-006 (a guard's visit), CPU-WLK-003 (the computer's walk)
- Original behavior: a walk's step tests its tile's guard (`after_step_guard_check` 0x480090): a walker or a sailor on any guarded tile is attacked at once, so a walk crosses no guarded tile before its last step; a flyer is tested only at its move's destination, the planned path's last tile (the hero's +0x35 to +0x3D), so a flyer whose player stops its walk (any key-down, mouse or control message read on a tile `hero_flight_tile_test` 0x4E5CE0 accepts: `hero_move_loop` 0x407B80, 0x407F22 to 0x407FFA) on a guarded tile stands there unattacked, and the guard attacks only when a later move ends next to it or a later walk steps on. The computer's walk is taken a step at a time by the same test, whoever holds the seat (A-75, E12 T36a): its flyer stands beside a monster unattacked wherever it plans again and flies on (13 flights in 160 games), but where the step leaves it no points (the last-step flag, 0x481198). On an event beside a monster a human's flyer is attacked (0x4811C0) and a computer's is not (`hero_move_step`'s fifth argument, 1 from `ai_hero_step` 0x42FDF6, skips it at 0x4811B8; E12 T39): not copied, the engine's guard attacks whoever holds the seat, no flag (a computer event under a guard on a flight's stop, met in no game).
- Intended/expected behavior: the stop is the move's end, so the guard of the tile it stops on attacks, as at the compromise's cut over the unexplored (E08 decision 407: `AdventureOutcome::dropped`'s stop).
- Impact: a flyer may be parked beside a monster between days without a battle, and a stop is a way past a guard's attack that the planned destination would meet.
- Community status: not documented as such; VCMI 1.7.5's `CGameHandler::moveHero` lets a flyer's transit step (its client sends a path a tile at a time) ignore the guards and visit nothing, so a walk the player stops leaves the flyer on the guarded tile unattacked there too.
- Sources: code reading (F5, `docs/lanes/adventure/adr-drafts/0017-f5-walk.md`, "The original": 0x407F22 to 0x407F7E read for F5, 0x480090 and the destination's fields), VCMI 1.7.5 (`server/CGameHandler.cpp`, `moveHero`'s transit steps). No dispute.
- Flag: `quirk.adventure.stopped_flight_unguarded` (`STOPPED_FLIGHT_UNGUARDED`, `QuirkFlag(82)`; registered by F5's `shared/f5-stop-flag`, read by a stopped walk's end from F5)
- Defaults: on in `faithful` (not attacked), off in `strict-fixed` (attacked at the stop)
- Regression test: F5's stop tests (`crates/h3-game`), both ways; `FlyTo`'s (E12 T39), both ways: `crates/h3-adventure/src/state/tests/flight.rs`, `a_flight_stopped_beside_a_monster_is_attacked_only_with_the_flag_off`; `crates/h3-game/src/computer/walk/tests.rs`, `a_flyer_s_walk_goes_on_past_the_tiles_a_monster_guards` and `a_flight_with_its_stop_is_any_player_s_never_listed_and_leaves_what_the_walk_s_stop_leaves`
- Decided by / date: the user 2026-12-06 (F5's checkpoint, ADV-Q69; A-67); the computer's half (A-75) the user 2026-12-21 (E12 decision 83, ADV-Q76), built by E12 T39 (ADV-Q78)

### ADV-QUIRK-73 — The Kingdom Overview dismisses a visitor's last stack
- Class: exploit-fix (no flag: a hero with no army breaks the engine's invariant that every hero on the map holds a stack; fixed in every profile; E12 decision 30, the town lane's candidate T-33)
- Context / rules affected: adventure, ADV-ARM-004 (dismissing a stack); the town's screens (ADR-0028), which reach the army commands
- Original behavior: the Kingdom Overview's Dismiss removes a town visitor's last stack, and the hero stays on the map with no army, where the hero screen and the town screen's creature dialog offer no Dismiss for a hero's single stack.
- Intended/expected behavior: a hero's last stack is never dismissed (`ArmyCommandError::LastStack`), whichever screen asks; a client's Kingdom Overview has no command that reaches it.
- Impact: a hero without an army, a state no other rule of the game expects (a battle with an empty side, a hero that cannot be met); fixed by construction.
- Community status: not documented.
- Sources: observation, batch TWN-7 row TWN-7-9 (survey `E09-hero-buildings.md` §14.1: the overview's Dismiss of a visitor's last stack left the hero on the map with no army; the town screen's creature dialog offered no Dismiss for a single stack).
- Flag: none (fixed by construction)
- Defaults: the engine's rule in every profile
- Regression test: `crates/h3-adventure/src/army/tests.rs`, `the_group_has_no_protected_stack` (a hero's last stack refused, `LastStack`)
- Decided by / date: E12 decision 30 (the agent's call at T2, 2026-12-06: a ledger row, fixed by construction); recorded by E12 T4a

### ADV-QUIRK-74 — A war machine refused for a full backpack
- Class: harmless, not reproduced (no flag; E12 decision 26, the user at ADV-Q70, MCL-Q203 (a))
- Context / rules affected: adventure, ADV-WMF-001 (the War Machine Factory), ADV-HIR-002 (the hire dialog); HER-CHG-002 (a machine's position)
- Original behavior: `recruit_dialog_proc`'s Recruit (0x550B2E to 0x550B71) adds a war machine's amount to the hero's backpack count (`hero_backpack_count` 0x4D90C0) and, above 64, shows GENRLTXT 327 ("not enough room in your backpack") and buys nothing, though the machine then goes into its own position (`hero_give_artifact`), never the backpack.
- Intended/expected behavior: the engine buys it: the purchase needs only the machine's free position (`HireError::NoRoom` for a taken one).
- Impact: none in play: the backpack is untouched; a hero with 64 artifacts in its backpack buys a machine the original refuses. No recording reaches 64.
- Community status: not documented.
- Sources: code reading (the map-client sub-lane 1, E24 M6 T2b, MCL-Q203 in `docs/OPEN-QUESTIONS.md`).
- Flag: none (not reproduced)
- Defaults: the engine's rule in every profile
- Regression test: `crates/h3-adventure/src/state/tests/factory.rs`, `a_machine_is_bought_alone_as_its_artifact_and_refused_in_order` (a backpack of 64 artifacts, the Ballista bought)
- Decided by / date: the user 2026-12-06 (E12 decision 26, ADV-Q70); recorded by E12 T4a

### ADV-QUIRK-75 — A computer's University visit is not marked
- Class: harmless, not reproduced (no flag; E12 decision 32, the user at T4b, WOG-Q5 (2) (c))
- Context / rules affected: adventure, ADV-TCH-007 (the University), ADV-BON-009 (the kind marks), ADV-VIS-006 (what a visit tells)
- Original behavior: `visit_object`'s case 104 sets the team's kind mark of the University (game `+0x4E35C`, the hint's "visited") only on a human's visit, after its dialog (0x4AA586 to 0x4AA5C6); a computer's visit (and a remote turn's, `0x691209`) calls `ai_university` 0x524ED0 alone (0x4AA5E7) and marks nothing, so a computer's allies never see its Universities as visited.
- Intended/expected behavior: every visit sets the visitor's team's kind mark (`visit_university`, the mark at the visit that opens the dialog, E08 T115b).
- Impact: hint data only: no gain, price or offer reads the kind mark; a human ally of a computer player sees a University it visited as visited.
- Community status: fixed in ERA 2.172 (its `CHANGELOG.md`, `game bug fixes extended.dll`: the players' University visits registered; a later release fixes the visited University's right-click hint).
- Sources: code reading (`visit_object` 0x4AA4DE to 0x4AA5FC, E12 T4b; E10 T3b2's reading of the mark); ERA's changelog (facts only, E35 decision 7).
- Flag: none (not reproduced)
- Defaults: the engine's rule in every profile
- Regression test: `crates/h3-adventure/src/state/tests/rewards.rs`, `a_university_opens_over_its_skills_at_its_price` (the team's kind mark set at the visit; the adventure has no player kind, so every visit alike)
- Decided by / date: the user 2026-12-06 (E12 decision 32); recorded by E12 T4b

### ADV-QUIRK-76 — Uland starts with Advanced Wisdom
- Class: **fix-optional** (a data quirk; E12 decision 33, the user at T4b, WOG-Q5 (2) (e))
- Context / rules affected: content (a hero's starting skills, the base pack's `uland`), GAM-HER-001 (a new hero's setup)
- Original behavior: the executable's hero table gives Uland, a Druid, Advanced Wisdom and Basic Ballistics (the base pack: `skills = [{ skill = "wisdom", level = 2 }, { skill = "ballistics", level = 1 }]`). Not a rule of the table broken: other heroes start with a skill above Basic (Deemer Advanced Scouting, Adrienne Expert Fire Magic; E12 T4c corrected T4b's reading that none does); the fix rests on ERA's and HotA's reading of Uland alone.
- Intended/expected behavior: Basic Wisdom and Basic Ballistics.
- Impact: gameplay-altering (small): one hero's Wisdom one level higher from the start (level 4 spells learnable at once).
- Community status: fixed in ERA 2.184 (its `CHANGELOG.md`, `game bug fixes extended.dll`) and in Horn of the Abyss (the hero wiki's Uland page shows his Wisdom as Basic in HotA and Advanced in SoD).
- Sources: original-data (the executable's hero table, harvested into `packs/base/core.toml`); ERA's changelog (facts only, E35 decision 7); the user's look (HotA fixes it, 2026-12-06); wiki, Uland (https://heroes.shoutwiki.com/wiki/Uland, retrieved 2026-12-06).
- Flag: `quirk.content.uland_advanced_wisdom` (`QuirkFlag(84)`, `ULAND_ADVANCED_WISDOM`; registered by E12 T4c, E12 decision 34), a data quirk (ADR-0007, amendment E04b T8e, point 4's `skills` since E12 T4c): the base pack keeps the executable's level and a `[[hero_override]]` gated by the flag gives Basic Wisdom and Basic Ballistics (pack format v55; the harvester's gap-fill `data_quirks.hero_skills`)
- Defaults: faithful = on (Advanced), strict-fixed = off (Basic); E35's two ERA profiles off (E35 increment 3)
- Regression test: `crates/h3-pack`'s `ulands_wisdom_is_fixed_in_strict_fixed` (the harvested packs, every expansion); the override's shape `crates/h3-content`'s `a_gated_skills_override_applies_only_where_the_profile_fixes_the_quirk`, the gap-fill's `crates/h3-harvest`'s `harvests_data_quirk_fixes`
- Decided by / date: the user 2026-12-06 (E12 decisions 33, 34); recorded by E12 T4b, the flag built by E12 T4c (2026-12-07)

### ADV-QUIRK-77 — A creatures quest takes the hero's whole army
- Class: **exploit-fix** (E12 decision 12, ADV-Q70; A-68), always fixed
- Context / rules affected: adventure, ADV-QST-002 (the creatures mission's check), ADV-QST-003 (the take)
- Original behavior: a creatures mission's check (0x570760) asks only that each listed type's count in the army reach the listed count, and its take (0x5707C0) clears every slot of that type while the count left covers it: a Seer's Hut or a Quest Guard asking for the hero's whole army takes it all, and the armyless hero moves on at the day's top land points and loses at once to any attack (GENRLTXT 309; batch MOB-1's row 2, E12 T10).
- Intended/expected behavior: the check fails when its take would leave the hero without a creature, unless a Seer's reward is creatures (which then join the emptied army): VCMI's rule with `h3BugQuestTakesEntireArmy` off. A Quest Guard has no reward, so it always needs one creature beyond the mission. The computer's search and value read the same check (E12 T18). A hero that brings all it asks and nothing more is told so (`QuestText::Refused`, `QuestRefusal::LastCreature`; E24 L9b, MCL-Q567 (b)), in the client's own words, since the original has none.
- Impact: state-corrupting (a hero on the map without a creature, which no other rule makes).
- Community status: VCMI names it a bug (`h3BugQuestTakesEntireArmy`, off by default).
- Sources: code reading (survey `docs/rules/surveys/E12-objects.md` §1.2, the checks' and takes' table: 0x570760, 0x5707C0); observation (`experiments/results/E12-batch-MOB-1c.md`, MOB-1-2); VCMI 1.7.5 `lib/mapObjects/CQuest.cpp` (`CQuest::checkQuest`); design note `E12-design.md` §20.
- Flag: none (`exploit-fix`)
- Defaults: fixed in every profile
- Regression test: `crates/h3-adventure`'s `the_nine_checks_read_the_visiting_hero_its_army_and_its_player_s_resources` (`state/tests/quests.rs`: the check, E12 T14b) and `a_creatures_mission_takes_its_stacks_in_slot_order_and_a_quest_without_reward_gives_none` (`state/tests/quest_visits.rs`: the take, E12 T15a)
- Decided by / date: the user 2026-12-06 (E12 decision 12, ADV-Q70); the check built by E12 T14b, recorded with the take by E12 T15a (2026-12-09)

### ADV-QUIRK-78 — A battle with no human side records no quest defeat
- Class: **exploit-fix** (the user, 2026-12-06, E12 decision 14, ADV-Q70; A-69: against the recommendation of `fix-optional`, faithful on), always fixed
- Context / rules affected: adventure, ADV-QST-008 (the defeat records)
- Original behavior: a battle between two computer sides, or a computer's battle with a neutral monster, goes to `ai_quick_battle` at `adventure_battle_without_human` 0x4AD5EE and returns before `adventure_battle_quest_hooks` 0x4AE45A: a hero or a monster beaten there is recorded in no "defeat a hero" or "defeat a monster" quest. A monster such a battle kills leaves its quests impossible for every player; a hero beaten only by computers is never recorded for them. The let-go and the joins record for either player kind (`monster_flee_offer` 0x4A6EDA, `monster_join_free` 0x4A70EE, `monster_join_for_gold` 0x4A7444).
- Intended/expected behavior: every battle's end records its defeats as a human's does (HotA 1.8.1's fix, VCMI's rule): the engine has one battle end for every side (`h3_game`'s `end_battle`), which records before the losers leave the map.
- Impact: a computer's own completions (its quests met only by its human opponents' battles) and the monster quests a computer's battle makes impossible for all.
- Community status: HotA 1.8.1 fixed it ("AI vs AI battles did not trigger the check for completing 'defeat a hero' and 'defeat a monster' quests"); VCMI records every removal.
- Sources: code reading (survey `docs/rules/surveys/E12-objects.md` §1.2, the records: 0x4AD5EE, 0x4AD69B, 0x4AE45A); design note `E12-design.md` §23.
- Flag: none (`exploit-fix`)
- Defaults: fixed in every profile
- Regression test: `crates/h3-game`'s `a_battle_between_heroes_records_each_beaten_type_for_the_other_side_s_owner` (`src/tests/quest_records.rs`: the same records with both sides computers)
- Decided by / date: the user 2026-12-06 (E12 decision 14, ADV-Q70); built by E12 T16 (2026-12-10)

### ADV-QUIRK-79 — The 49th Seer's Hut divides by zero at the load
- Class: **exploit-fix** (E12's increment 2 design note §25, §31; E31 §5.5 #54), always fixed
- Context / rules affected: adventure, ADV-QST-012 (the import of the Seer's Huts), ADV-QST-014 (the seers' names)
- Original behavior: `seer_hut_load` 0x574610 draws each hut's Seer's name at `seer_name_draw` 0x574A1D, the r-th of the 48 names (`seer_names_pointer` 0x69FAB8) no hut loaded before holds, r = `crt_rand()` % (the names less the huts loaded), unsigned: a map's 49th hut divides by zero and the game stops.
- Intended/expected behavior: a map of any number of huts imports and builds; once the 48 names are given they start again, so a 49th hut's seer has a name another has too (ADV-QST-014, E24 L9; until then the engine kept no name: E12's increment 2 design note §25).
- Impact: a crash on a map no shipped map is (the most huts on one shipped map are far below 48); the editor does not stop a 49th.
- Community status: not documented.
- Sources: code reading (`seer_name_draw` 0x574A1D, E31 T1a4b; survey `docs/rules/surveys/E31-computer-player.md` §4.2); design note `E12-design.md` §25.
- Flag: none (`exploit-fix`)
- Defaults: fixed in every profile
- Regression test: `crates/h3-map`'s `a_forty_ninth_hut_loads` (`src/tests/quests.rs`, E12 T19)
- Decided by / date: E12's increment 2 design note (T12, 2026-12-09); built by E12 T19 (2026-12-10)

### ADV-QUIRK-80 — A creatures quest's counts are read without a length test
- Class: **exploit-fix** (E12's increment 2 design note §28, §31; E31 §5.5 #60), always fixed
- Context / rules affected: adventure, ADV-QST-012 (the import), ADV-QST-002 (the creatures mission)
- Original behavior: a creatures mission's map load (0x5704C0) keeps the creatures and their counts in two lists and indexes the counts without testing their length, so a mission whose lists differ in length reads past the counts.
- Intended/expected behavior: the reader takes each creature with its count, pair by pair (`h3_map`'s `Stack`), and the setup holds the pairs (`Mission::Creatures`), so the lists cannot differ.
- Impact: memory read past a list on a malformed map; none of the shipped maps.
- Community status: not documented.
- Sources: code reading (E31 T1a4b, survey `docs/rules/surveys/E31-computer-player.md` §5.5 #60); design note `E12-design.md` §28.
- Flag: none (`exploit-fix`)
- Defaults: fixed in every profile
- Regression test: `crates/h3-map`'s `every_mission_imports_as_the_setup_holds_it` (`src/tests/quests.rs`, E12 T19: a creatures mission's pairs)
- Decided by / date: E12's increment 2 design note (T12, 2026-12-09); built by E12 T19 (2026-12-10)

### ADV-QUIRK-81 — A Seer's reward that cannot be given is lost with the price
- Class: **fix-optional** (the user, 2026-12-09, E12 decision 48, ADV-Q73: against the recommendation of the original in every profile)
- Context / rules affected: adventure, ADV-QST-005 (the Seer's reward; E12 T15), ADV-RWD-001 (a reward record's limits), ADV-QST-004 (the visit's order)
- Original behavior: a Seer's Hut whose quest's check passes asks its question and, accepted, takes the price first (the quest's take, vtable +0xC: artifacts, creatures or resources), then gives its reward by `seer_reward_give` 0x573C80, whose limits are the reward records' (`grant_rewards`, D-37, D-38): a spell without a Spell Book, above Wisdom + 2 or known, a secondary skill with eight known and not among them, an artifact with 64 in the backpack give nothing. The quest is completed all the same: the price is paid and the reward lost (5 of the 6 shipped spell rewards need Advanced or Expert Wisdom).
- Intended/expected behavior: a hut whose reward its record would give nothing of, tested against the details its take would leave (E12 T15a: an artifacts mission's take may free the place), asks no question: the visit ends as a failing check's, the quest kept (the take never paid), and tells the visitor why (`QuestText::Refused`, `QuestRefusal::Reward`; E24 L9b, MCL-Q567 (b)), a priced quest's once the treasury pays. A reward of nothing, or one partly given (spell points held to 999, experience past the last level, creatures through the army dialog), is no such reward.
- Impact: gameplay-altering (small): a player that accepts loses the price for nothing; the computer values such a reward 0 and its answer follows.
- Community status: not documented as a bug; the original's hut gives no hint before the question.
- Sources: code reading (`seer_hut_visit` 0x573670, its completion step: the take, then `seer_reward_give`; survey `docs/rules/surveys/E12-objects.md` §1.2, the visit's step 5 and the rewards' table; E31's reading of `seer_reward_give`, its branches re-checked at E12 T1); design note `E12-design.md` §22.
- Flag: `quirk.adventure.seer_reward_lost` (`SEER_REWARD_LOST`, `QuirkFlag(85)`; registered by E12 T13b, E12 decision 49; read by the Seer's visit since E12 T15a, `state/quests.rs`' `visit_quest`)
- Defaults: faithful = on (the price taken, the reward lost), strict-fixed = off (no question while the reward cannot be given)
- Regression test: `crates/h3-adventure`'s `a_reward_the_hero_cannot_be_given_is_lost_after_the_take_or_not_asked_by_the_flag` (`state/tests/quest_visits.rs`, both ways, E12 T15a); the registry's `registry_lookup_and_bitset` (`crates/h3-content/src/quirks.rs`) holds its position
- Decided by / date: the user 2026-12-09 (E12 decision 48, ADV-Q73); the flag registered by E12 T13b (2026-12-09)

### ADV-QUIRK-82 — Visions' answer for a monster leaves out Easy's Diplomacy raise
- Class: **fix-optional** (the user, 2026-12-06, E12 decision 17, ADV-Q70: as recommended)
- Context / rules affected: adventure, ADV-INF-006 (Visions' monster query; E12 T31), ADV-MON-007 (the visit's answer it mirrors)
- Original behavior: Visions' popup for a wandering monster (`monster_popup` 0x417150, read to 0x41733F), for the screen player's selected hero with the monster in its reach, shows the exact count and the answer by the visit's thresholds (`monster_visit_decision` 0x4A7740: join free, join for gold, flee or fight) but without the visit's Easy raise of a human's Diplomacy (+1 at 0x4A787E, at most 3). On Easy the popup may say "fight" or "for gold" where the visit then offers to join (for less).
- Intended/expected behavior: the popup's answer is the engine's visit's own (ADV-MON-007), Easy's raise of a human's Diplomacy included (D-10); VCMI's popup asks its visit's function (which lacks the raise, D-10).
- Impact: information (small): on Easy alone, the popup understates a human's chance to have a monster join.
- Community status: not documented; the popup's answer is described as the visit's.
- Sources: code reading (survey `docs/rules/surveys/E12-objects.md` §2.2, A-70); batch MOB-1's row 5 (`experiments/results/E12-batch-MOB-1e.md`, E12 T10: Easy, Diplomacy Basic, a monster at the boundary: Diplomacy counted, Easy's +1 not); VCMI (`CGCreature`'s popup asks `takenAction`); design note `E12-design.md` §44.
- Flag: `quirk.adventure.visions_popup_no_easy_raise` (`VISIONS_POPUP_NO_EASY_RAISE`, `QuirkFlag(90)`; registered by E12 T23; read by the monster query from E12 T31, `h3_game::monster_glance`)
- Defaults: faithful = on (the popup's answer without Easy's raise), strict-fixed = off (the visit's own answer)
- Regression test: `on_easy_the_answer_leaves_out_the_visits_raise_under_the_quirk` (`crates/h3-adventure/src/state/tests/glance.rs`, E12 T31: the query both ways on Easy against the visit's offer); the registry's `registry_lookup_and_bitset` (`crates/h3-content/src/quirks.rs`) holds its position
- Decided by / date: the user 2026-12-06 (E12 decision 17, ADV-Q70); confirmed by batch MOB-1 (E12 T10); the flag registered by E12 T23 (2026-12-14)

### ADV-QUIRK-83 — Disguise also hides a hero's army from its owner's allies
- Class: **fix-optional** (the user, 2026-12-06, E12 decision 16, ADV-Q70: the user's own answer, conditional on MOB-1-4, which confirmed the reading)
- Context / rules affected: adventure, ADV-INF-008 (Disguise on the quick view; E12 T33), ADV-INF-007 (the quick view), GAM-TEM-004 (the team's army by slot)
- Original behavior: the hero's displayed army (`hero_displayed_army` 0x52EAD0, from 0x52EF5C) replaces the types (the army's most valuable, at Expert the owner's faction's) and from level 2 the counts (0) whenever the hero is disguised, with no test of the viewer: the owner's allies see the disguise as its enemies do (and the owner itself, A-72, `ADV-QUIRK-85`).
- Intended/expected behavior: Disguise misleads enemies only (VCMI; the wiki: "from enemy players"); an ally sees the hero's true army, as E10's team view shows it.
- Impact: information: in team games an ally loses its view of a disguised partner's army for the day.
- Community status: the wiki and VCMI describe enemies only; the ally's view is not documented.
- Sources: code reading (survey `docs/rules/surveys/E12-objects.md` §2.2, D-97); batch MOB-1's row 4 (`experiments/results/E12-batch-MOB-1d.md`, E12 T10: hot seat, red and blue allied, red's Disguise at Advanced: blue saw every stack as the best type, counts 0); VCMI; the wiki; design note `E12-design.md` §46.
- Flag: `quirk.adventure.disguise_to_allies` (`DISGUISE_TO_ALLIES`, `QuirkFlag(91)`; registered by E12 T23; read by the quick view from E12 T33, `glance.rs`' `shown_stacks`)
- Defaults: faithful = on (allies see the disguise, the team's army by slot withheld while disguised), strict-fixed = off (enemies only)
- Regression test: `crates/h3-game/src/tests/disguise.rs`, `an_ally_sees_the_disguise_without_the_army_by_slot_under_adv_quirk_83_and_true_without_it` (both ways, E12 T33) and `an_ally_s_open_meeting_with_the_disguised_hero_shows_it_true_until_it_closes` (the meeting's true view, E12 T33's agent's call); the registry's `registry_lookup_and_bitset` (`crates/h3-content/src/quirks.rs`) holds its position
- Decided by / date: the user 2026-12-06 (E12 decision 16, ADV-Q70); confirmed by batch MOB-1 (E12 T10); the flag registered by E12 T23 (2026-12-14), read from E12 T33 (2026-12-16)

### ADV-QUIRK-84 — Disguise's best-type loop weighs an empty slot as creature −1
- Class: preserve, no flag (the survey's class, E12 increment 3's design note §46; A-71)
- Context / rules affected: adventure, ADV-INF-008 (Disguise on the quick view; E12 T33)
- Original behavior: below Expert, `hero_displayed_army` 0x52EAD0's loop over the seven slots (0x52EF91 to 0x52EFD8) tests the slot's index against −1 (0x52EF95) where it means the slot's type, so an empty slot (type −1) is compared as creature −1, whose AI value (+0x40) is a static 12; the first slot's type, empty or not, starts the best.
- Intended/expected behavior: the best type over the non-empty stacks, the first in slot order on a tie (the loop's strict comparison): the original's result while every creature is worth more than 12.
- Impact: none: every shipped creature is worth more than 12 (the least SoD's Peasant, 15), so an empty slot never wins and the result is the engine's.
- Community status: not documented.
- Sources: code reading (survey `docs/rules/surveys/E12-objects.md` §2.2, A-71; the loop read again at E12 T33); design note `E12-design.md` §46.
- Flag: none (the result is the original's for every shipped pack)
- Defaults: the original's result in every profile
- Regression test: `crates/h3-map/src/tests/disguise.rs`, `every_shipped_creature_is_worth_more_than_an_empty_slot_s_12` (the RoE and SoD rulesets; the least the Peasant's 15); `crates/h3-game/src/tests/disguise.rs`, `each_disguise_level_shows_its_stacks_at_both_view_levels` (the tie to the first slot)
- Decided by / date: the survey's class (E12 T1), kept by increment 3's design note §46 (accepted at ADV-Q75, 2026-12-11); built by E12 T33 (2026-12-16)

### ADV-QUIRK-85 — The owner sees its own hero's quick view disguised
- Class: harmless, not reproduced (no flag; E12 decision 62, ADV-Q75 (4): the user's choice, as recommended)
- Context / rules affected: adventure, ADV-INF-008 (Disguise on the quick view; E12 T33), ADV-INF-007
- Original behavior: `hero_displayed_army` 0x52EAD0 tests no viewer, so the owner's right-click popup of its own disguised hero shows the disguised types and counts too (A-72; batch MOB-1's row 4, its control: red saw its own hero disguised).
- Intended/expected behavior: the owner's views of its own heroes stay true (`OwnHeroView`, the hero screen's army, which the original shows true too); the engine builds no quick view for the owner. A faithful client may draw its own hero's quick view disguised from its army, `DaySpells::disguise` and its faction (`h3_game::shown_stacks`; the map-client lane's inbox, E12 T33), which its own view tells since E24 M6 T9 (`PlayerView::faction`); the map client does so (MCL-Q291 (a), the user, 2026-12-22).
- Impact: none: the owner learns or loses nothing either way (it knows its army from the hero screen).
- Community status: not documented (the survey's "the owner keeps its true army" was the engine's choice; A-72).
- Sources: code reading (survey `docs/rules/surveys/E12-objects.md` §2.2, §6.2); batch MOB-1's row 4 (`experiments/results/E12-batch-MOB-1d.md`, E12 T10); design note `E12-design.md` §46.
- Flag: none (not reproduced)
- Defaults: the engine's rule in every profile
- Regression test: `crates/h3-game/src/tests/disguise.rs`, `an_enemy_sees_a_disguised_hero_as_its_army_s_best_type_until_the_new_day` (the owner's own views true while an enemy's is disguised)
- Decided by / date: the user 2026-12-11 (ADV-Q75 (4), E12 decision 62); recorded by E12 T33 (2026-12-16)

### ADV-QUIRK-86 — Dimension Door takes the caster's own tile
- Class: fix-optional (the user, 2026-12-15, MCL-Q220 (a): the original's under `faithful`, refused under `strict-fixed`)
- Context / rules affected: adventure, ADV-SPL-008 (the door's target), ADV-SPL-009 (its effect), GAM-SPL-001 (the casts' targets, `legal_cast_targets`)
- Original behavior: the spell book lifts the caster off the map before the cast (`adventure_cast_open` 0x41C2F0: `hero_hide` 0x4D76E0 clears its tile's hero bits), so Dimension Door's target dialog (`door_target_proc` 0x491900) finds neither the blocked bit nor the entrance bit on the caster's own tile and shows the door's cursor there; a click lands the hero where it stands through `hero_relocate` 0x41D930 (the view dissolved) and charges it as any landing: the movement points less 300 (200 at Expert), the spell points, one of the day's casts (`adventure_spell_cast` 0x41D090's tail; design note `E24-design-m6.md` §6.27, §6.30).
- Intended/expected behavior: the caster's tile is not free (a hero stands there): the target is refused (`CastError::NotFree`), free, as another hero's tile.
- Impact: gameplay, small: a pointless cast that costs the player its points, a spell's cost and a cast of the day; no exploit.
- Community status: not documented.
- Sources: code reading (E24 M6 T5e part A, design-m6 §6.27); observation: `cast-door-lands` (the door's cursor over Luna's own tile at 600, E24 M6 T5e) and `cast-door-own` (the click there lands her in place, the points 1760 to 1460 and the mana spent: E24 M6 T5f2, design-m6 §6.30).
- Flag: `quirk.adventure.door_onto_own_tile` (`DOOR_ONTO_OWN_TILE`, `QuirkFlag(92)`; registered by E24 M6 T5f2's `shared/` change; read by the door from E24 M6 T5f2)
- Defaults: faithful = on (the caster's tile a target, its cast a landing in place), strict-fixed = off (`CastError::NotFree`)
- Regression test: `crates/h3-adventure/src/state/tests/door.rs`, `the_caster_s_own_tile_takes_the_door_under_adv_quirk_86_or_is_refused_without_it`; `crates/h3-game/src/tests/casts.rs`, `dimension_door_onto_the_caster_s_own_tile_lands_in_place_under_adv_quirk_86`; the registry's `registry_lookup_and_bitset` (`crates/h3-content/src/quirks.rs`) holds its position
- Decided by / date: the user 2026-12-15 (MCL-Q220 (a), E24 M6 T5e part A's question); the flag registered and built by E24 M6 T5f2 (2026-12-15)

### ADV-QUIRK-87 — The world view draws an abandoned mine as a wood pile
- Class: harmless, the picture reproduced by the client, not the information (no flag; E12 decision 75, the user's choice, as recommended)
- Context / rules affected: adventure, ADV-INF-010 (View Earth's world view; E12 T34a)
- Original behavior: `view_world_symbol` 0x5F80E0 draws a mine (class 53) from Advanced View Earth with `VWsymbol.def`'s frame subclass + 5 (the seven mines' 5 to 11); an abandoned mine keeps subclass 7 (`load_abandoned_mine_body` 0x501130 keeps its drawn resource in its mine record only), so it takes frame 12, the wood pile's symbol, in its owner's colour block (A-73). A neutral abandoned mine looks exactly like a wood pile there, though Basic View Earth (piles only) does not draw it.
- Intended/expected behavior: the engine's sight names the abandoned mine (`SightKind::AbandonedMine`) with its owner, never its drawn resource (hidden from other teams, ADV-OWN-003); a faithful client draws the original's picture for it, the wood pile's symbol in its owner's colour (the map-client lane's inbox, E12 T34b).
- Impact: none on play: a player who looks learns, at most, that a wood-pile symbol absent at Basic is an abandoned mine.
- Community status: not documented.
- Sources: code reading (`view_world_symbol` 0x5F80E0, the tile's subclass +0x22; `docs/exe/map.toml`), original data (`VWsymbol.def` in `H3sprite.lod`: 19 frames a colour, `VwSymWoo.pcx` at 12); design note `E12-design.md` §48.
- Flag: none (the client's picture)
- Defaults: the engine's rule in every profile
- Regression test: `crates/h3-adventure/src/state/tests/world_view.rs`, `an_abandoned_mine_is_a_sight_of_its_own_with_its_owner_never_its_resource`
- Decided by / date: the user 2026-12-16 (E12 decision 75); recorded by E12 T34a (2026-12-17)

### ADV-QUIRK-88 — A hero hides the object beneath it in the world view
- Class: fix-optional (the user, 2026-12-21, E12 decision 79: the original's under `faithful`, both shown under `strict-fixed`; chosen of three, against the recommendation of the reading alone)
- Context / rules affected: adventure, ADV-INF-010 (View Earth's world view), ADV-INF-011 (View Air's; E12 T34a)
- Original behavior: the world view's symbols read the tile's class (+0x1E) and subclass (+0x22) (`view_world_symbol` 0x5F80E0), not the object beneath (`tile_object_class` 0x4FCBD0); a hero on an object's entrance replaces the tile's class with its own (34), so the hero stands for the tile: its symbol shows from Advanced View Air, and the object it stands on (a mine, a town) is never shown, at any mastery of either spell (D-99; survey `E12-objects.md` §6.2).
- Intended/expected behavior: the tile's object's sight is kept too when its kind shows, before the hero's (two sights on that tile at most: one object a tile, one hero a tile); VCMI's `ViewMechanics` lists the objects themselves, so both are shown there.
- Impact: information, small: a mine or town a hero stands on is missing from the caster's view.
- Community status: not documented.
- Sources: code reading (`view_world_symbol` 0x5F80E0 read whole, E12 T34a; `docs/exe/map.toml`; design note `E12-design.md` §48); VCMI 1.7.5 `ViewMechanics` (`ObjectPosInfo` of each object).
- Flag: `quirk.adventure.world_view_hero_hides_object` (`WORLD_VIEW_HERO_HIDES_OBJECT`, `QuirkFlag(93)`; registered by E12 T35's `shared/` change; read by the world view from E12 T35, `AdventureState::world_view`)
- Defaults: faithful = on (a hero stands for its tile, the object beneath never shown), strict-fixed = off (the object's sight, then the hero's when shown)
- Regression test: `crates/h3-adventure/src/state/tests/world_view.rs`, `a_hero_on_a_mine_s_entrance_hides_it_under_adv_quirk_88_or_leaves_it_shown_without_it` and `a_hero_on_a_town_s_entrance_stands_for_it_under_adv_quirk_88_or_follows_it_without_it`; the registry's `registry_lookup_and_bitset` (`crates/h3-content/src/quirks.rs`) holds its position
- Decided by / date: the user 2026-12-21 (E12 decision 79, D-99 at the increment's audit); the flag registered and built by E12 T35 (2026-12-21)

### ADV-QUIRK-89 — A computer's hero moves onto an unexplored tile
- Class: **fix-optional**, a matter of fairness with a flag of its own (a computer-only ability, E09 decision 323; the user, 2026-12-21, E12 decision 82, ADV-Q76, as recommended; A-74)
- Context / rules affected: adventure, ADV-MOV-015 (a computer's move into the fog; E12 T38), ADV-MOV-008 (the explored test of every other move); the policy's walk (`Walk::stretch`, `AI-STUB-24`'s first part)
- Original behavior: the fog lives in the search alone (`pathfinder_fog_test` 0x4B25D4 to 0x4B263C: an unexplored tile is a flight's only for a human; for a computer only from an unexplored tile, its player owning a town); the step itself asks nothing (`ai_hero_step` 0x42FC50, `hero_move_step` 0x4805E0 and `hero_step_allowed` 0x481BE0 hold no test of the explored bit), so a computer's hero walks or lands wherever its search found a place, a hidden tile too.
- Intended/expected behavior: no hero stops on a tile its team has not explored, whoever plays it (ADV-MOV-008): the walk ends before it, as built for the human.
- Impact: small: 72 of 1 254 012 stretches of the original computer's walks in 160 games (56 flights, 16 walks) go on where they would stop. Information: such a move's acceptance or refusal tells the seat's player what the hidden tile holds, so it is never offered (`docs/06-security.md`).
- Community status: not documented (the wiki; VCMI 1.7.5 moves its AI by its human rules).
- Sources: code reading (E31 T5f3; read again by E12 T36a at the addresses above; design note `E12-design.md` §54, §55).
- Flag: `quirk.adventure.computer_moves_into_the_fog` (`COMPUTER_MOVES_INTO_THE_FOG`, `QuirkFlag(94)`; registered by E12 T37's `shared/` change; read by `MoveHero`'s check from E12 T38)
- Defaults: faithful = on (a `MoveHero` of a player whose seat is no human's, the server's own mark, that the explored rule refuses is checked again as if every tile were explored; terrain, objects, prices, reveals and events as ever; neither the listing nor the reachable tiles offer it, and a move they offer stays as offered), strict-fixed = off (refused as a human's; the policy's walk ends)
- Regression test: `crates/h3-adventure/src/state/tests/computer_fog.rs` (a computer's seat and a human's, under both profiles, on foot, over water, in the air and in a boat; the reachable tiles unmoved), `the_original_s_computer_alone_walks_into_the_fog` (`h3-game`'s walk tests); the registry's `registry_lookup_and_bitset` (`crates/h3-content/src/quirks.rs`) holds its position
- Decided by / date: the user 2026-12-21 (E12 decision 82, ADV-Q76); the flag registered by E12 T37 (2026-12-22)

### ADV-QUIRK-90 — A computer's hero takes an ally's hero's army and artifacts
- Class: **fix-optional**, a matter of fairness with a flag of its own (a computer-only ability, E09 decision 323; the user, 2026-12-21, E12 decision 85, ADV-Q76, as recommended; A-79)
- Context / rules affected: adventure and game, GAM-TEM-003 (the meeting with an ally's hero), ADV-GAR-003 (the one owner rule of the army commands); the policy's meeting (CPU-ANS-010; `AI-STUB-39` lifted); E12 T41
- Original behavior: `visit_hero` 0x4A2800 tests the team alone; for a computer visitor it calls `ai_meeting` 0x525DC0 whoever owns the other hero, a human ally too: the hero of the larger primary sum takes the other's army by its plan (0x525DE5; equal sums: none), then the artifacts are offered from the visitor to the other and back. A human visitor gets the exchange screen, where an ally's hero takes gifts only (D-82).
- Intended/expected behavior: gifts only, for every player (GAM-TEM-003).
- Impact: gameplay-altering where a computer and another player are allies: a computer ally may empty a human ally's hero but for one stack. Rare in the shipped maps: 1 meeting in 160 games.
- Community status: not documented; VCMI 1.7.5's AI leaves an ally's hero alone by its own choice (`AIGateway::heroExchangeStarted`).
- Sources: code reading (E31 T4b, read again by E12 T36b; design note `E12-design.md` §60, §62); VCMI 1.7.5.
- Flag: `quirk.adventure.computer_takes_from_allies` (`COMPUTER_TAKES_FROM_ALLIES`, `QuirkFlag(95)`; registered by E12 T37's `shared/` change; read by the exchange's commands, their listing and the policy from E12 T41)
- Defaults: faithful = on (while a meeting is open, for a visitor's owner whose seat is no human's, the server's own mark, the ally's hero counts as its own for the army commands and the artifact moves between the two and within each, a hero's last stack never leaving it; the ally's formation, tactics flag, dismissals and assemblies refused as ever; each change told to the ally), strict-fixed = off (gifts only; the policy leaves the meeting)
- Regression test: `crates/h3-game/src/tests/allies.rs`, `adv_quirk_90_a_computer_s_meeting_takes_from_an_ally_s_hero_a_human_s_gives_alone` (the flag on and off, the visitor's seat a computer's and a human's, the ally's either; every command of both heroes against the listing), `what_a_computer_takes_from_an_ally_s_hero_is_told_to_its_owner_as_its_own`, `a_computer_takes_from_an_ally_s_hero_only_while_its_meeting_is_open_and_the_seat_its_own` (a take-over and a hand-over in the open meeting); `crates/h3-adventure/src/state/tests/teams.rs`, `an_ally_s_hero_a_computer_s_meeting_takes_from_counts_as_its_own_but_for_a_dismissal`; the policy's `crates/h3-game/src/computer/meeting/tests.rs`, `an_allys_hero_is_met_as_an_own_one_by_a_computers_seat_with_the_flag`; the registry's `registry_lookup_and_bitset` (`crates/h3-content/src/quirks.rs`) holds its position
- Decided by / date: the user 2026-12-21 (E12 decision 85, ADV-Q76); the flag registered by E12 T37 (2026-12-22)

### ADV-QUIRK-91 — A computer's flyer that cannot pay a step stays over water or an obstacle
- Class: exploit-fix (no flag: a hero standing where no hero may stop breaks the state every other rule is built on; fixed in every profile; the user, 2026-12-21, E12 decision 84, ADV-Q76, as recommended; A-76)
- Context / rules affected: adventure, ADV-MOV-005 and -006 (the diagonal's window, the drop to 0), ADV-MOV-009 (where a flight may end); the policy's walk (CPU-WLK-003)
- Original behavior: the search prices a flight ahead and each step prices itself live; where the two differ and the hero cannot pay the step, its points go to 0 and it stays on the tile it is over (0x480864), water or an object's blocked tile; the walk's last step may fall there too (0x4302D4). It may leave on a later day onto land (`hero_step_allowed` 0x481DF3, the search 0x4B286D); only out at sea with its Fly run out it is stuck.
- Intended/expected behavior: a hero on the map stands on a stop: the flight is priced before it starts and, when a step is not paid, is not made: the points 0, the hero on its last place (as built, E31 T5f3).
- Impact: small: 5 flights in 160 games; the hero loses the same day's points either way.
- Community status: not documented.
- Sources: code reading (E31 T5f3, read again by E12 T36a; design note `E12-design.md` §54, §57).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-game/src/computer/walk/tests.rs`, `no_hero_is_ever_left_in_mid_flight` (E12 T39: a flight with a step the hero cannot pay not made, its points 0, for every count of points, a computer's seat and a human's, with `ADV-QUIRK-72` on and off)
- Decided by / date: the user 2026-12-21 (E12 decision 84, ADV-Q76)

### ADV-QUIRK-92 — The original computer's slips in the map's rules
- Class: fix-optional (slips: the original computer's own computation of a human's action, under AI-QUIRK-1's flag by E09 decision 323, as `TWN-QUIRK-38` for the town's; the user, 2026-12-21, E12 decisions 84 and 87, ADV-Q76, as recommended; A-77, A-80 and the Black Market's price, row 7; the flight over an entrance on water 2026-12-22, E12 decisions 94 and 95, ADV-Q80 and ADV-Q81, as recommended)
- Context / rules affected: adventure and game, ADV-SPL-007 (Dimension Door's points and ground; E12 T38), ADV-MOV-009 (a flight's passage; E12 T47), GAM-BAT-001 (each side's formation; E12 T41, with `ADV-QUIRK-8`), ADV-MKT-002 and -007 (the Black Market's window and price; E12 T41)
- Original behavior: (A-77) the computer's Dimension Door (`ai_walk_dimension_door` 0x430AB0) moves the hero by `hero_relocate` 0x41D930, spends the mana and counts the day's cast, but takes no movement points and asks for none, and tests Cursed Ground alone, not an anti-magic garrison's ground. (A-80) `battle_war_machine_stacks` 0x463600 takes the tight table only for a side whose hero has the bit set (0x463673) and whose player is human (0x463679): a computer's side is always loose. (Row 7) `ai_black_market_visit` 0x5243F0 buys by `ai_artifact_market_price` 0x524550 (`TWN-QUIRK-38`'s T-45): the human's price or one unit less. (E12 T47) A human's mouse path never crosses a water tile an object is visited from (D-46); the computer's search goes past any object entered from its own tile (`pathfinder_pass_through` 0x56AB40, the default 0x56AF27) and, from a tile the hero may stand on, a monster (its case 54, 0x56ACF2, from mode 4), and the step lets every flying hero through (`hero_step_allowed` 0x481C44), so a computer's flight crosses the water a Derelict Ship or a Cartographer is entered from, and off the shore a monster's.
- Intended/expected behavior: the human's Door (300 points, 200 at Expert, asked for and taken; both grounds refused), the hero's own formation, the human's price and the human's way around such a tile, for every player.
- Impact: the computer players' play: the Door also with fewer than 300 points and the points kept (76 casts in 160 games, 7 of them below 300); one shipped hero's tight side fights loose (2 of 17 029 sides; a garrison without a hero is always loose, 0x463671, for every player and in every profile: TWN-SIE-001, not this quirk); at a Black Market about a quarter more purchases (805 choices); a straight way over one tile (1 flight in 2 082 of T45's sweep, a Derelict Ship's; 4 monsters on water beside land in the shipped maps, none met), without which a computer's hero may stand before a strait for days, its search planning over the tile. Nothing for a human's seat.
- Community status: not documented (VCMI 1.7.5 plays its AI by its human rules and starts every hero loose, reading the formation whoever owns it).
- Sources: code reading (E31 T1a, T2i0, T5f3; E08 T22b; read again by E12 T36a, T36b and T39; design note `E12-design.md` §54, §58, §60, §63, §64).
- Flag: none of its own: AI-QUIRK-1's `quirk.computer.original_ai_slips` (`ORIGINAL_COMPUTER_SLIPS`), read for the Door from E12 T38, for the side's formation and the Black Market's trader from E12 T41, for the flight from E12 T47
- Defaults: faithful = on (the computer's Door, its loose side, its price, its flight, for a player whose `human` flag is false), strict-fixed = off (the human's for every player). A Trading Post's trader is the human's in both (the original's computer never trades there).
- Regression test: the Door: `the_original_computer_s_door_asks_for_no_points_and_takes_none` (`h3-adventure`'s `door.rs`), `the_original_computer_s_door_leaves_an_anti_magic_garrison_and_spends_no_movement` (`h3-game`'s `casts.rs`); the formation: `crates/h3-game/src/tests/battles.rs`, `adv_quirk_92_a_computer_s_side_stands_loose_whatever_its_hero_s_formation`; the price: `crates/h3-game/src/tests/markets.rs`, `adv_quirk_92_a_computer_buys_at_a_black_market_at_its_own_price_and_trades_as_a_human`, and the policy's `crates/h3-game/src/computer/shop/tests.rs`, `a_black_market_sells_to_a_computers_seat_at_the_original_computers_price`; the flight: `crates/h3-adventure/src/state/tests/computer_fog.rs`, `a_computer_s_flight_passes_over_the_water_an_object_is_entered_from` and `a_computer_s_flight_off_the_shore_passes_over_a_monster_on_the_water`, and the policy's `crates/h3-game/src/computer/walk/tests.rs`, `a_flight_over_a_derelict_ship_s_water_crosses_as_the_original_s_or_ends_the_walk` and `a_flight_over_a_monster_on_the_water_beside_the_shore_crosses_as_the_original_s`; each for a computer's seat and a human's, with the flag on and off
- Decided by / date: the user 2026-12-21 (E12 decisions 84, 87, ADV-Q76) and 2026-12-22 (E12 decisions 94, 95, ADV-Q80, ADV-Q81)

### ADV-QUIRK-93 — A patrolling hero keeps its patrol past a defeat and a hire
- Class: preserve, no flag (it is the map's data; the user, 2026-12-21, E12 decision 86, ADV-Q76, as recommended; A-78)
- Context / rules affected: game and adventure, GAM-HER-007 (a hero's patrol; E12 T40); the policy's planning (CPU-TRN-003, -004, CPU-PLN-002, -003, -008, -009, CPU-TWN-014, CPU-WLK-011; `AI-STUB-5`, closed by E12 T40)
- Original behavior: `placed_hero_setup` 0x4D8B30 keeps the map's patrol byte as the hero's radius (+0x46) and its tile as the centre (+0x44, +0x45); in play nothing clears them (`hero_reset` 0x4D8720 at a new game; a campaign's `carried_hero_setup` 0x486590, a load and the record copies write them too), so a patrolling hero beaten and hired again, by any computer, still keeps to its old centre, and at radius 0 stands in the town that hired it.
- Intended/expected behavior: a patrol ends with the hero's first defeat: it is the map maker's order to that hero in that place.
- Impact: small: 17 shipped heroes on 10 maps have a patrol, every one on a computer-only colour, and one prisoner has one (`h3-map`'s `original_data` example counts them); the hire's prospects read the same candidates, so such a hero is rarely hired; no sweep met the case.
- Community status: not documented (VCMI 1.7.5's `initializePatrol` bounds a non-human owner's hero's path by the map's radius; the wiki is silent).
- Sources: code reading (E31 T1a, read again whole at each site by E12 T36b; design note `E12-design.md` §60, §61).
- Flag: none (the patrol is a table of the map by hero, never state: ADR-0016 point 1)
- Defaults: the original's in every profile
- Regression test: `a_patrolling_hero_beaten_and_hired_by_another_player_keeps_its_patrol` (`crates/h3-game/src/town/tests/hire.rs`), `a_beaten_heros_prospects_lie_inside_the_patrol_it_keeps` (`crates/h3-game/src/computer/hire/tests.rs`)
- Decided by / date: the user 2026-12-21 (E12 decision 86, ADV-Q76); built by E12 T40 (2026-12-22)

### ADV-QUIRK-94 — A dismissed hero keeps its visits' morale and luck
- Class: harmless, not reproduced (no flag; the user, 2026-12-22, MCL-Q285 (a), as recommended; E08 decision 307 before it)
- Context / rules affected: adventure and game, HER-ADV-008, GAM-BAT-014 (a visit's bonus until the next battle's end), GAM-MAN-003 (the dismissal), the tavern's offered hero's screen
- Original behavior: a visit's morale and luck (+0x11A, +0x11B) and its marks (+0x105) are cleared by `hero_battle_bonuses_clear` 0x4DA510 alone, which `battle_end` and `sim_battle_result` call; `hero_leave_game` 0x4D9EC0 leaves them, so a hero dismissed with one unspent shows it on the tavern's held hero screen and has it still when any player hires it again, weeks later. One that lost or fled a battle has none.
- Intended/expected behavior: a visit's bonus ends with the hero's service, as everything else of its time on the map does.
- Impact: small: ±1 to ±3 morale or luck in the hired hero's first battle, for a hero dismissed after such a visit and hired again.
- Community status: not documented.
- Flag: none (not reproduced)
- Defaults: the engine's rule in every profile
- Regression test: `a_battles_end_clears_the_bonuses_of_its_heroes_still_on_the_map` (`crates/h3-adventure/src/state/tests/bonuses.rs`: a hero that leaves the map leaves with them)
- Decided by / date: the user 2026-12-22 (MCL-Q285)

### ADV-QUIRK-95 — The computer players' styles set in the map editor do nothing
- Class: fix, no flag (the user, 2026-12-23, AI-Q104: "Use the styles, that is clearly a bug")
- Context / rules affected: game, GAM-SET-005 (a player's kind); through it ADV-MOV-014 (the computer's movement bonus) and TWN-TAV-009 (the Thieves' Guild's line)
- Original behavior: the map editor lets a map maker set each colour's computer behaviour (Random, Warrior, Builder or Explorer; the player record's AI tactic), and the game reads it into the map's header (`map_player_read` 0x4C3EF0, +0x4), copies and saves it, but a new game draws every computer's kind (`new_game_heroes` 0x4C0214) without looking at it.
- Intended/expected behavior: a computer that plays a colour whose style the map sets has that style; only Random is drawn.
- Impact: small: on Expert and Impossible an Explorer's heroes get 50 movement points a day more than the others' (ADV-MOV-014), and the Thieves' Guild names another style than the map maker's; the original's computer player reads its kind nowhere else (E31 T5a). 43 of the 744 seats a computer may take, in 17 of the installation's 160 maps, set one.
- Community status: the community's page says the editor's setting counts (GAM-SET-005's source), so the bug is not known there; VCMI 1.7.5 shows the map's in its Thieves' Guild.
- Sources: GAM-SET-005's (the code reading of E31 T7f4, the community's page).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed. The draw is made all the same and dropped, so a game on such a map differs from the original's rules by the kind alone.
- Regression test: `crates/h3-game/src/tests/kinds.rs`, `adv_quirk_95_a_computer_seat_takes_the_kind_its_map_sets_and_the_stream_stays`; `crates/h3-map/src/tests/towns.rs`, `adv_quirk_95_a_colour_s_ai_tactic_is_its_computer_s_kind`
- Decided by / date: the user 2026-12-23 (AI-Q104); built by E31 T7f6
