# E31 — log

The record of E31's tasks (`docs/epics/E31-original-computer-player.md`), one section per task,
newest last. Grep the task id (`## T1a1a`); never read whole.

## T1a1a — the turn's loop and the records (2026-11-23, increment 1)

- **The cut** (AI-Q24, the user at T1a1's start): T1a1 as queued was about 16 KB with its own
  helpers, about E23's whole battle AI; three parts of about 5 KB each (the loop and the
  records; the planning; the walk), not two or one.
- **Read** (the survey `docs/rules/surveys/E31-computer-player.md` §1): `ai_player_turn` 0x525E80
  whole (the tile buffer, the start, the turn's flag, the two passes, the middle, the end);
  `ai_next_hero` 0x526A90 (free heroes first, then the least sum of primary skills; the garrison
  hero sent out with fewer than eight on the map); `ai_hero_turn` 0x5261F0 whole (the stationary
  patrol, Easy without a human ally skips the plan, the boat marks, the garrison swap at the
  end); 0x5267B0 (the search budget and its doublings, the day-7 wait in a town, the reveal that
  wakes every hero); the start `ai_turn_start` 0x4297C0 and `ai_turn_start_values` 0x527960 (the
  difficulty weights), the middle `ai_turn_middle` 0x428DD0; inside them `ai_eyes_value` 0x429910,
  `ai_recruit_reserve` 0x429AD0, `ai_resource_weights` 0x428740 (but its dwellings' list) and the
  reach folds' frame `ai_enemy_reach_fold` 0x4280E0 with the threat counter.
- **The records:** `ai_player_record` (0x98 bytes) in `structs.toml`: the colour, the Eye value,
  the recruit reserve, the means, the demand, the f64 weights (+0x90 the gold weight,
  `ai_player_values`); recomputed at each turn's start and middle, read during other players'
  turns (the level-up's Estates, the fight estimate). Fields added to the hero (+0x41, +0x43, the
  patrol +0x44 to +0x46, +0x109, +0x11C asleep, +0x11D), the player (+0x39, +0x128, +0x160,
  +0x164), the town (+0x3), the pathfinder (+0x20, +0x6C) and the map item's +0xD bit 0x08.
- **Mapped:** 42 entries: 35 new, seven rewritten (`ai_player_turn`, `ai_hero_turn`, `ai_next_hero`,
  `ai_player_records`, `ai_player_values`, 0x429110 and the fog test 0x4B25D4);
  `message_with_pictures` 0x429110 renamed `ai_ally_resource_share` (its only caller is the
  turn's middle); `ai_player_values` 0x6929E0 sized 0x430, which uncovered the artifact effect
  table 0x692E18 (`ai_artifact_effects`, now its own entry).
- **Found on the way:** the computer's code starts at 0x423EE0 (a third range of about 24 KB:
  the epic's first-look section corrected; T1a4 maps it); the fog test 0x4B25D4 reads the other
  way round from its entry (refused only from an unexplored tile while the player owns a town;
  the fog ignored without towns): the map entry corrected; ADV-MOV-008's text ("anywhere at some
  setting") stands, and the asymmetry goes to the adventure lane with T1a3's table.
  `ai_turn_counter` 0x691684 is a vestige (stepped, never read).
- **Not read:** the planning (T1a1b), the walk (T1a1c), the values the frame calls (T1a2), the
  build loop, the artifact step and the allies' shares (T1a3).

## T1a1b — the planning (2026-11-23, increment 1)

- **Read** (the survey §1.9): `ai_danger_map` 0x42DE50 (was `ai_hero_plan`), `ai_hero_destination`
  0x42E0B0 (was `ai_hero_replan`; called by the search and mid-walk), `ai_hero_candidates`
  0x42EDD0 and `ai_hero_reach_claims` 0x42F570 (were `ai_turn_part_b` and `_c`), `ai_candidate_score`
  0x42F980 with the draw (the site renamed `ai_candidate_draw`), the five helpers after
  0x42E0B0 (two confirm H3API's `H3Pathfinder::GetPathNode` and `H3Main::GetMapItem`),
  `hero_patrol_allows` 0x4E56E0, `ai_ui_yield` 0x5242D0 (the message pump, no state),
  `ai_class_tables_init` 0x428070 and its tables; `pathfinder_reset` 0x4B1530 inferred; of
  `pathfinder_relax` the danger's fold, the box and the writer of the pathfinder's +0x20.
- **Records:** `pathfinder_node` (H3API's `H3PathNode`: the position, the flags, the from-tile,
  the key +0x10 and the danger +0x14, the two costs) and `ai_candidate` (the 16-byte candidate and
  destination: the position, the value, the cost, near, must-go) new; the pathfinder's +0x8,
  +0x28 (the box: H3API's map width and height are its right and bottom) and +0x58 (the reached
  list) new, +0x20's writer read, +0x6C's readers; the hero's +0x41 `ai_points_beyond` and +0x43
  `ai_must_go` (renamed, read), +0x35's computer use; the player's +0x39, a packed position.
- **Found:** a turn draws once per candidate scored, many times (the epic's first look counted
  the one call site; its "Draws" line corrected); the danger map reads every enemy hero, and
  without a town the computer values unexplored entrances by their objects (with a town a flat
  100, or 100 000 before the turn's first reveal), so without towns it ignores the fog in its
  values as the fog test does in its search; the kept destination's × 1.5 + 20 in f32 and the
  negative score's division in f64. Two quirk candidates for T1b's second look (the survey
  §1.9's end): the claimed classes marked by count (0 to 36 instead of the 37 listed), and the
  claims' 16-bit offset that wraps near a colleague's destination.
- **Not read:** the values the planning calls (`ai_army_fight_sim`, `ai_fight_estimate`, the
  node's key +0x10 and the expansion's sixth argument behind it, the per-class value table):
  T1a2; the walk: T1a1c; `ai_hero_candidates`' other caller `ai_town_hero_prospects` 0x431BD0
  (inferred, mapped): T1a3, T1a4.

## T1a1c — the walk (2026-11-23, increment 1)

- **Read** (the survey §1.10): `ai_hero_walk` 0x42FEE0 whole, `ai_walk_cast` 0x4309A0,
  `ai_walk_dimension_door` 0x430AB0 (the target's choice in outline), `ai_boat_create` 0x430F80
  whole; `ai_walk_path` 0x430610 and `ai_hero_step` 0x42FC50 in the parts the walk depends on.
  Done in the session of T1a1b, on its branch (the user: a couple of small tasks at a time).
- **Mapped:** 10 entries: four new functions (`ai_walk_path`, `ai_walk_cast`,
  `ai_walk_dimension_door`, `hero_summon_boat_possible` 0x4E5550 inferred), the table
  `ai_door_thresholds` 0x660500 (it follows `ai_difficulty_weight_b` 0x6604FC, read through that
  address: that entry corrected), `ai_hero_walk` and `ai_boat_create` rewritten, `ai_hero_step`
  extended, 0x40EC90 renamed `hero_dig` (was `path_rebuild`; the map-client lane's inbox told).
- **Found:** the walk's own rules for T1a3's table: the boat bought without a visit, a town's
  Shipyard and the Castle Gate (building 22) bought mid-walk, the gate's jump made even when its
  purchase fails, Town Portal and Dimension Door applied directly (Town Portal 300 points, 200 at
  expert; the door no points), Fly, Water Walk and Summon Boat cast as a human casts them; the
  dig at the puzzle target; a visit ends the walk; the Eye value zeroed after a Hut of the Magi
  (the record's +0x04 write the queue asked for).
- **Not read:** `ai_walk_path`'s branch for a Fly node not next to its from-tile, the move's flag
  that zeroes the points, how the pathfinder makes the walk's marks and reads the boat marks
  (`pathfinder_gate_exit` 0x56A730 among them): T1a3, T1a4.


## T1a2 — the values (2026-11-23, increment 1)

- **Cut** at its start (AI-Q25): as queued about 45 KB with its helpers (39 KB unread), so four
  parts by the code's seams; the user: the main session reads one and three sub-agents the
  others, each in its own worktree, the main session merging. T1a2a the object value (main
  session, about 12.6 KB), T1a2b the simulated combat (about 14 KB), T1a2c the army values (about
  7 KB), T1a2d the towns', heroes' and artifacts' values and the frame's leftovers (about 6 KB).
- **Read** (the survey §2): `ai_object_value` 0x528040 whole (renamed from `ai_fight_estimate`:
  the value of any map object, a switch on its class; `ai_fight_answer` returns it) with its 40
  per-class helpers; the simulated combat 0x423EE0 to 0x427330 but its spell values,
  `ai_army_fight_sim`, `ai_quick_battle`, `sim_battle_finish`, `ai_town_capture_sim`; the army plan
  (the seven slots, morale, speed, shooters), the dwelling's purchase, the army exchange, the
  resource weights' demand list; the town's three values (capture, visit, own), the hero's values
  (`ai_hero_effectiveness`: H3API's AI fields agree), `ai_hero_artifact_value`, the vision area
  and its per-class table, the defence functor, the puzzle target, the node's key +0x10.
- **Mapped:** 150 new entries and 23 rewritten (overlaps between parts merged into one line each,
  the fuller reading kept); `structs.toml`: `sim_combat`, `sim_combat_stack`, `sim_spell`,
  `ai_army_plan`, `ai_army_offer`, `pathfinder_node` +0x10, the hero's AI fields +0x109, +0x11D
  (now `ai_threat_value`), +0x47A to +0x48E. Renamed: 0x528040 `ai_object_value`, 0x428580
  `ai_town_defence_recruit` (was `ai_town_defence_value`: an action, not a value).
- **Found:** `ai_quick_battle` decides every battle without a human side by the simulation and
  three draws, with real casualties, experience, artifacts and captures (a rule for the battle and
  adventure lanes; the epic's battle seat to revisit at T1b); a Quick Combat battle past round 30
  is re-fought by the simulation (the battle lane's; this reading alone); the defence functor buys
  recruits into threatened towns (a rule, T1a3); the values read the true state nearly everywhere
  (§2.5); no draw in any value; 19 quirk candidates for T1b, one a possible crash (the Angelic
  Alliance's faction set at −1, §2.3).
- **Process:** a scratch merge script over the four worktrees' `map.toml` lines by address; the
  main session's compact listings hid `push esi`/`edi`/`ebx` once and so misread two call sites'
  arguments (caught against T1a2d's signature, corrected before the merge): filter only the
  prologue and epilogue. Scratch scripts not committed.
- **Not read** (each section's last list): the spell values inside the simulation, the 24
  artifact effect methods, the puzzle's pick, the quests' checks and the Seer's reward value, the
  army plan's commit (0x42C3B0, 0x42D8E0), the town builders: T1a3, T1a4.

## T1a3a — the build choice (2026-11-23, increment 1)

- **The cut** (AI-Q26, the user at T1a3's start): T1a3 as queued about 6 000 instructions in
  about 60 functions, so four parts (T1a3a the build choice, T1a3b the hires, T1a3c the town visit
  with the army plan's open pieces, T1a3d the answers, the market visits and the table); this
  session T1a3a and T1a3b, one pull request.
- **Read** (the survey §3.1): `ai_build_excluded_creatures` 0x429D50 (renamed from
  `ai_build_candidates`: a creature list, not candidates), `ai_town_build_choice` 0x42AE00 whole
  with its two switches, `ai_build_score` 0x42A150, the six value helpers 0x42B520 to 0x42B8B0,
  `town_horde_record` 0x5C1230, `ai_town_buy_hook` 0x526D20, `creature_cost_array` 0x54E7C0.
- **Found:** one building a call, the best score over all towns; the score is value × 1 000 over
  the weighted cost of the building and its unbuilt requirements, added to each of them; dwellings
  and hordes priced with the army they would buy; under threat only the Citadel, the Castle and
  three defence specials; the Mage Guilds, the Tavern, the Marketplace, the Blacksmith and most
  specials have no value of their own; on Easy a handicap (no level 7, no growth past the
  strongest human's) that reads the humans' towns. All choices (the build is `town_buy`, a
  human's tests); three quirk candidates (the ×1 000 wraps for the victory bonus, the Citadel
  valued as the Castle, the Amplifier counting Necromancers only).

## T1a3b — the hires (2026-11-23, increment 1)

- **Read** (the survey §3.2): `ai_hero_hire_choice` 0x431360 (renamed from
  `ai_turn_artifacts`: the step values the offers' artifacts but is the hire), `ai_hero_hire`
  0x431800, `ai_town_hero_prospects` 0x431BD0 whole (its army plan's calls read at their calls:
  T1a3c), `game_hero` 0x4317D0 (H3API's `H3Main::GetHero`), `pathfinder_construct` 0x4B1370 and
  `pathfinder_destroy` 0x4B13E0; the hero limits by difficulty (0x660518, 0x66052C); the player's
  tavern offers (+0x28) in `structs.toml`; `ai_army_plan_run`'s arguments corrected (the morale
  and the spare were "a mode, a word").
- **Found:** one hire a day at most, in an own town's Tavern only (bought first when missing);
  per difficulty at most 2 to 6 heroes, and 8 to 20 for all computers together; the offer by its
  artifacts' value to the player's heroes, then the primary skills; the town by the hero's worth
  plus its prospects there (the hire played out on the real state and undone: the army plan with
  the garrison and the recruits, then the candidates from the entrance, shared with the own heroes
  already reaching it), above a bar of heroes owned × gold weight × 2 500. Choices (the human's
  hire and its tests). One quirk candidate: with no second offer the first is never hired (a stale
  stack slot, 0x431745).
- **Process:** a cloud clone, `Heroes3.exe` staged from the user's repo folder; the setup's
  baseline ran in the main clone while the edits went to a `git worktree`. Scratch scripts over
  `scripts/exe.py` (a function list by range, a call tree, the game's calls into the computer's
  ranges: 43 callees, the input of T1a3d), not committed.
- **Not read:** the town visit and the army plan's open pieces (T1a3c); the answers, the market
  visits, the allies' shares and the table (T1a3d).

## T1a3c — the town visit (2026-11-23, increment 1)

- **The cut** (AI-Q27, the user at T1a3c's start): about 3 000 instructions with the nested
  helpers, so two parts along the code's seam; the user: the main session reads one, a sub-agent
  the other. T1a3c1 the visit and its buys (main session, about 1 650), T1a3c2 the army (a
  general-purpose sub-agent in its own worktree, about 1 350); its `map.toml` lines merged by
  address (no overlap), its `structs.toml` changes applied, its survey text folded into §3.3.
- **Read** (the survey §3.3): `ai_town_visit` 0x5253D0 whole (the switch of visiting-bonus
  buildings 0x5256E7), `ai_town_guild_buy` 0x42BEB0, `ai_artifact_merchants_visit` 0x5259E0,
  `ai_buy_stock_artifacts` 0x524400 (also the Black Market's), `ai_buy_war_machine` 0x525CA0 with
  `blacksmith_war_machines` 0x6AA9F8 and its initializer 0x5C2E20, the artifact arrangement
  (`ai_heroes_artifact_exchange` 0x433FE0, `ai_hero_shed_artifacts` 0x433BB0,
  `ai_hero_equipped_value` 0x433C60, `ai_artifact_offer` 0x433E20, `ai_artifact_received` 0x433B40,
  its name kept: other lanes' docs cite it), `ai_university` 0x524ED0, `victory_grail_test`
  0x5F1EF0, `hero_backpack_last` 0x4DBD90; T1a3c2: `ai_victory_town_hold` 0x525200,
  `ai_town_visit_recruit` 0x42BA60, `ai_army_exchange_apply` 0x42C3B0, `ai_army_plan_init_town`
  0x42D1B0, `ai_army_merge_types` 0x42D870 (was `ai_army_plan_setup`), `ai_army_arrange` 0x42D8E0
  (was `ai_army_plan_commit`), the library's vector and sort helpers; `ai_battle_army_split`
  0x42DB20 and `army_stack_morale`, `army_stack_luck` inferred.
- **Found:** no commit step: `ai_army_plan_run` buys for real when handed a real army and the
  player's resources, so the visit's and the defence functor's purchases are made there; the visit
  recruits with costs not weighed, builds a base dwelling directly, the next guild level, the
  faction's visiting-bonus building, the Artifact Merchants (Tower and Dungeon only) and the
  Blacksmith's machine, outside the build choice and ignoring the recruit reserve; above Easy the
  visitor and the garrison hero exchange artifacts by their equipped value; a lesser hero holds
  the town a capture victory names, emptying its garrison. All choices; seven quirk candidates
  (the garrison emptied, the formation's 16-bit count, a full garrison's stack overwritten, the
  guild's Dispel-or-Cure test, the fifth misc slot unused, the University built without its gold
  test, a skill of value 0 bought).
- **Process:** a cloud clone, `Heroes3.exe` staged from the user's repo folder; the setup's
  baseline (only the light gates: the code verified before) in the main clone, the readings in two
  `git worktree`s; a scratch merge script over `map.toml` by address, not committed.
- **Not read:** `ai_battle_army_split` 0x42DB20 past its frame and 0x42DD70 (T1a3d); whether
  `ai_artifact_market_price`'s prices are the human's (T1a3d's market visits).

## T1a3d — the answers, the Seer, the markets, the allies and the table (2026-11-24, increment 1)

- **The cut** (AI-Q28, the user at T1a3d's start): about 2 800 instructions plus the table, so two
  parts; the user: the main session reads one, a sub-agent the other, the main session writes the
  table. T1a3d1 the answers to the visits (main session, about 1 550), T1a3d2 the Seer's reward,
  the markets, the allies' shares and the battle's split (a general-purpose sub-agent in its own
  worktree, about 1 250); its `map.toml` lines merged by address, its survey text folded into §3.5.
- **Read, T1a3d1** (the survey §3.4): `ai_garrison_visit` 0x524370, `ai_war_machine_factory_visit`
  0x524FC0, `ai_meeting` 0x525DC0, `ai_dwelling_visit` 0x527B00, `ai_hill_fort_visit` 0x527BB0,
  `ai_magic_school_choice` 0x527CD0, `ai_refugee_camp_hire` 0x527E10, `ai_gold_offer_answer`
  0x527F60, `ai_join_without_room` 0x52BC60, `ai_army_plan_init_creature` 0x42CF50, the 17 call
  sites of `ai_fight_answer` 0x52BD10 with `pathfinder_entrance_guarded` 0x56A360 and the new
  `pathfinder_target_weigh` 0x56AAD0, `creature_upgrade` 0x47B1A0, `hero_owner_record` 0x4E56B0,
  and new: `army_fill_split` 0x44AAA0, `ai_boat_purchase_cost` 0x431160 (the pathfinder's boat
  price), `ai_artifact_effects_clear` 0x434590, `ai_army_plan_destroy` 0x4286E0. The game's calls
  into the computer's ranges listed again (43 callees; a scratch script, not committed).
- **Found, T1a3d1:** every answer is a choice at the human's prices: the fight answer goes ahead
  above 0 (fourteen visits), the pathfinder drops a fight at or below −500 000 000 and adds a
  smaller loss to the node's value; the garrison and the meeting run §3.3's exchange (the stronger
  hero by primary sum takes; equal sums none; an ally's hero, a human's too, moved by the
  visitor); the dwelling, the camp and a join without room run the army plan for real (a join's
  replaced stack lost, no spare); the Factory buys the three machines by their value (none on Easy),
  the Hill Fort every affordable upgrade in slot order, the School of Magic Knowledge or Spell Power
  by the hero's two gains, the gold offer when the group's value less its weighted price beats the
  fight. Fewer moves than a human's: no team-mate's garrison, no RoE campaign garrison, no ally's
  dwelling. Three quirk candidates.
- **Read, T1a3d2** (the survey §3.5; the sub-agent): `seer_reward_value` 0x573A70 with the new
  `ai_seer_skill_value` 0x524630 and `ai_seer_spell_value` 0x527AA0, `seer_hut_visit` 0x573670,
  `seer_hut_record_init` 0x573580, `seer_reward_give` 0x573C80 (was `reward_creatures_2`),
  `seer_hut_load` 0x574610 in part; the map Tavern's case (0x4AA0E7); `ai_artifact_market_price`
  0x524550 against the human's `market_buy_artifact_proc` 0x5ED9E0; `ai_ally_resource_share`
  0x429110; `ai_battle_army_split` 0x42DB20 with `ai_army_split_into_free_slots` 0x42DD70 and
  `army_stack_count` 0x44ACC0; nine sites. The main session added the quest prices the Seer's test
  calls through each quest's vtable +4: `ai_quest_artifacts_price` 0x56F5A0, `ai_quest_resources_price`
  0x571560. In all 42 map entries: 21 new, 21 rewritten (one renamed).
- **Found, T1a3d2:** the Seer's quest completed when the reward's value less the quest's price is
  above 0 (a choice; a skill valued at its next level whatever the reward gives); the computer
  hires nothing at a map Tavern and never sells; its artifact price at the Black Market and the
  Merchants is truncated where the human's is rounded half up, so it pays the same or one unit less
  (a rule); the allies' shares give a team-mate (a human too, without a question) the giver's
  surplus within four caps (a choice: the Marketplace's transfer); before a battle with a human side
  a computer attacker, and a defending hero with the better Tactics, merge and split their armies
  against the strongest enemy stack (the attacker's a choice, the defender's a rule). Three quirk
  candidates.
- **The table** (the survey §3.6): eight rules (the quick battle, the hidden battle's round-30 end,
  the map Shipyard's boat without a visit, Dimension Door without points, the Castle Gate's jump
  after a failed purchase, the patrol, the artifact price, the defender's split), every other
  `ai_*` call a choice with its human command and lane, the policy's fewer moves, the reads and the
  memory; the rows go to the lanes' inboxes at T1b.
- **Process:** a cloud clone, `Heroes3.exe` staged from the user's repo folder; the setup's
  baseline stopped (CI green on `master`), the scoped verify without original data; the sub-agent in
  a `git worktree` (only `map.toml`), its diff applied with `git apply --3way` (one conflict of
  neighbouring lines, both kept); scratch scripts over `scripts/exe.py`, not committed. The first
  scoped verify caught two survey addresses without map entries (0x56F5A0, 0x571560): read and
  added.
- **Not read:** the other quest types' price (+4) and the slot's other callers, the rest of
  `seer_hut_load`, the luck reward's unwritten fields (T1a4); the trades' rounding against the
  human's market screen (the town lane, §3.6).

## T1a4 — the rest of the code (2026-11-24, increment 1)

- **The cut** (AI-Q29, the user at T1a4's start): about 3 500 instructions plus the lists, so three
  parts; the user: the main session reads one, two sub-agents the others. T1a4a the artifact
  effects (a general-purpose sub-agent, about 1 800), T1a4b the start-up initialisers and the
  leftovers of T1a1c and T1a3d (a second one after it, about 1 300), each in its own worktree
  (only `map.toml` and `structs.toml`, its survey text to a scratch file); T1a4c the lists (the
  main session), merging both and writing §4. The 18 functions still `inferred` at the start met
  the bar and only needed a phase.
- **Read, T1a4a** (the survey §4.1): `ai_artifact_effects_build` 0x434100 and its list
  `ai_artifact_effect_list` 0x63AC7C (135 artifacts), the 24 effect codes' value methods and the
  base (`ai_artifact_effect_vtables` moved to its true start 0x63B6B0), the table's start-up and
  exit (0x432460, 0x432490); `ai_spell_offer_value` renamed `ai_artifact_effect_spell` 0x432F90
  (code 18; +4 is the spell). Found: no draw, no hidden read; the values in the hero's army value
  and its effectiveness fields; fourteen quirk candidates (the single-stat weapons one point low,
  the Thunder Helmet's and Titan's Cuirass's numbers, the Spellbinder's Hat as mana, the Spell Book
  and the Catapult worth 0, a worn and a candidate artifact valued differently).
- **Read, T1a4b** (§4.2): the twelve start-up initialisers (ten `std::bitset<10>` constants and
  two guard bits: no state), `ai_army_offer_init` 0x4286B0, the quests' price slot of every type
  (type 6 `ai_quest_creatures_price` 0x570480, the others 0) and its three callers (the Seer's plan
  and visit, the pathfinder's Quest Guard case), `seer_hut_load` 0x574610 whole (the reward's
  written bytes by kind, the load's three `crt_rand` draws), the walk's marks (where the pathfinder
  sets and reads each bit of `pathfinder_node` +4, `pathfinder_town_portal` 0x56B050 new, the
  Castle Gate's and the teleporters' nodes, the boat marks read at 0x4B2B01), `ai_walk_path`'s Fly
  branch and `hero_move_step`'s points flag (only the network's replay passes 1). Found: 0x400 is
  a place to stop, not a waypoint; the plan prices a Castle Gate at 0 points and a Dimension Door at
  300 (the walk takes 100 and none); an unvisited Quest Guard is passed with no check; seven quirk
  candidates.
- **Lists, T1a4c** (§4.3 to §4.6): every one of the 255 functions of the three ranges by phase (240
  `read`, 15 `inferred`, none unnamed: exit criterion 1); the draws (the six sites in the ranges,
  the game's draws on the computer's paths, three calls deep); the floats (86 functions, 1 097 x87
  instructions, 164 truncations, no SSE); what persists between turns. Read for it:
  `puzzle_pieces_revealed` 0x4BAF00 and `puzzle_origin` 0x4CEA70 whole, `puzzle_map_compute`'s
  gate, `hero_visit_here` 0x4ACCA0 (new). Found: **the computer's turn start re-seeds the game's
  generator** through its Grail target when the puzzle's share reaches the difficulty's threshold
  (every turn on Expert and Impossible on a map with a Grail): by the colour, then by the Grail's
  place, so the turn's later draws start from the same point each such turn (a quirk candidate);
  `ai_player_records` are set once at the program's start, never at a new game or a load (a
  quirk candidate: a level-up before the computer's first turn reads stale weights); the heroes'
  destinations carry into the computer's next turn, the record and the heroes' values into the
  other players' turns.
- **In all:** 90 new map entries (55 functions, 18 sites, 15 globals, 2 tables), 17 rewritten (one
  renamed, one table moved), the structs `ai_artifact_effect` and `seer_hut_record`; the survey §4
  and pointers in §0, §1.3, §1.6, §1.8, §2.2, §2.4, §3.4 and §3.6 brought up to date. 23 quirk
  candidates for T1b.
- **Process:** a cloud clone, `Heroes3.exe` staged from the user's repo folder; the setup's
  baseline lost to a VM restart and replaced by CI's run on `master`; three `git worktree`s (one per
  part), the sub-agents one after the other; their diffs applied with `git apply --3way` (one
  conflict of neighbouring lines, both kept); scratch scripts over `scripts/exe.py` (the phases'
  reach, the draws' scan, the float census, the globals), not committed. `scripts/exe.py cited`
  caught two survey addresses without entries (0x4ACCA0, 0x691680): read and added. The town lane's
  inbox note (E09 T51: its services now increments 6 to 8) applied to decision 6 and archived.
- **Not read:** the 15 `inferred` functions (the simulated combat's spell values, the container
  code, `ai_army_offers_add`); the callees of the artifact effects beyond their entries; the quest
  texts' builder and the Quest Guard's completion; the pathfinder's mode-4 Fly, Water Walk and leg
  starts, `pathfinder_build_path`, the writers of its +0x14 and +0x15; 0x52CF10, the puzzle's pick.

## T1b — the survey's close, the ADR draft, the checkpoint (2026-11-24, increment 1)

- **The cut** (AI-Q30, the user at T1b's start): no cut, sub-agents used efficiently. Three
  general-purpose sub-agents, each with a narrow brief and a scratch file: the 61 quirk candidates
  classified from the survey's text (by the ledger's classes and BAT-QUIRK-25's precedent), the
  hidden reads' and the gaps' tables, the wiki's and VCMI's positions on the rule rows. The main
  session checked their tables (three classes changed, four gap rows corrected, a ninth rule row
  found: ADV-MOV-008 holds every player to the human's fog rule), then wrote the rest. The user's
  computer was unreachable for `Heroes3.exe` this session; nothing needed it (the blind re-reads
  stay with each slip's port task, Q30).
- **The survey §5**: §5.1 each phase's rules (the planned `CPU-` areas and the original's rules in
  each phase), §5.2 the 28 hidden reads (the fair variant's checklist), §5.3 where the nine rule
  rows went, the sources beside the reading (the wiki agrees on the build days, Easy's level 7,
  the Grail thresholds and the prices; VCMI on the patrol; no outside source for rows 1 to 3, 5, 8
  and 9) and two rules outside the code (the daily bonus, E10's; the explorer's 50 points, none
  yet), §5.4 the 40 gaps by epic (E08 increment 15: 4, E09: 15, E10: 8, E12: 4, E20: 1, the lanes'
  undecided rows: 6), §5.5 the second look (36 slips, 6 state, 5 exploit-fix, 13 none, 2 fixed).
- **The inboxes**: the battle lane (rows 1, 2, 8), the adventure lane (rows 3 to 9 with the town
  lane, the meeting of one team, the loader's two crashes, the explorer's points, what the port
  asks of its API), the town lane (rows 5 and 7, the trades' rounding, the allies' shares, where a
  town's creature upgrade is planned).
- **The ADR draft** (`docs/lanes/ai/adr-drafts/original-computer-player.md`, 14 points): a module
  of `h3-game` for now, `h3_game::computer::choose` one command a call, its battle side by the
  host's seat, always legal with stubs, the whole state read and nothing written, the memory the
  policy's (only the destinations carried between turns), the numbers once, every battle fought
  until the battle lane decides, the caller's stream, a signed `X87`, AI-QUIRK-1 for the slips,
  `CPU-` rule ids, a turn's budget, `POLICY_VERSION`, the fair variant on the player's world.
- **The design note** (`E31-design.md`): the traces T-A to T-C on compiled maps without setup draws
  (draw-free decisions equal; a destination equal unless noise-bound), experiments X1 (the reseed)
  and X2 (the records across games), the seam by lane, the memory's fields.
- **The checkpoint** (AI-Q31): the layer: a module of `h3-game` for now, refactored later (the
  draft's `policy` layer not taken now); the memory, the battles and the slips' flag as proposed;
  #26 a slip, #36 valued as luck in every profile; increments 2 to 7 confirmed. **Increment 1
  closed** (`E31-archive.md`).
- **Checks:** the scoped verify without original data (docs only).

## T2 — increment 2's refinement: the shared pull request, the measurement, the cut (2026-11-25, increment 2)

- **The shared pull request** #1163 (`shared/e31-module`, `cross-lane`; ADR-0030 points 1 and 9):
  `h3-game`'s `src/computer/`, `computer.toml` and `quirks-ai.md` the ai lane's (`lanes.toml`), its
  scoped verify with the adventure lane's crates (`verify_with`, as the town lane's: the module's
  tests are `h3-game`'s); `pub mod computer;` in `h3-game`'s `lib.rs` (a module of docs only, so that
  later ai pull requests stay in the lane's paths); `check-rules`' context `computer` (`CPU-`).
  **The ledger** `docs/rules/quirks-ai.md`: AI-QUIRK-1 reserved for the slips (written with the first
  slip built, increment 4), the three exploit-fix entries of the computer's own code (§5.5 #12 the
  Angelic Alliance's alignment of a creature without a faction, #27 the formation's 16-bit counts,
  #38 the split's division by zero: AI-QUIRK-2 to -4, each with its planned regression test); the
  loader's two (#54, #60) the adventure lane's reader's. **`SignedX87`** in `h3_kernel::arith`: sign
  and magnitude, each operation `X87`'s with IEEE 754's signs (a zero has none), `trunc` the
  `fistp qword` of `_ftol` (the integer indefinite `i64::MIN` from 2^63 on, as `h3_battle`'s
  `aim::ftol` reads it), `ftol` the callers' low 32 bits, the f32 patterns; audited by a property
  test against IEEE doubles in `num.rs` (products, sums, differences, quotients, the order, the
  truncations, the f32 stores and patterns, bit for bit; 20 000 cases passed locally) and unit tests
  for the zeros, the order, saturation and the indefinite; `arith.rs` at 100 % (llvm-cov).
  **ADR-0030** numbered (AI-Q32): the stale `h3_game_ai::` names now `h3_game::computer::`'s.
- **The measurement**: the sizes in `docs/exe/map.toml` of the functions each part ports (§4.3's
  phases), at about 2.7 bytes an instruction (T1a4's: 9.5 KB, about 3 500 instructions): the frame
  3.7 KB, the start's values 6.2, the simulated combat 14.3 (sides and melee 7.3, spells 7.0), the
  values 33.3 (the object value 11.6, the armies and towns 9.1, the artifacts 7.9, the spells and
  skills 4.7), the planning 7.7, the walk 5.8: about 71 KB, 26 000 instructions, 63 % of the 110 KB
  read; the x87 instructions mostly in the object value (331) and the simulated combat (271).
- **The cut** (AI-Q32): T2a to T2k in the epic file, by dependency (the frame, the simulated
  combat, the start's values, the values from the leaves up, the planning, the walk, trace T-A),
  about one session each.
- **Checks:** `h3-kernel`'s and `xtask`'s tests, clippy, `cargo check --workspace --all-targets`,
  `check-rules`, `check-docs`, `check-exe-map`, `check-arch`, `check-lane --cross-lane`; the scoped
  verify not run (the shared change is the kernel's arithmetic and docs; CI's full verify is the
  record).

## T2a — the frame (2026-11-25, increment 2)

- **The size, measured at the start** (`docs/exe/map.toml`): the nine functions of §1.1 to §1.4 and
  §1.6, 3 793 bytes, about 1 400 instructions, as the cut said; done alone (not paired with T2e).
- **Blind re-reads** (`Heroes3.exe` staged from the user's repo folder; nothing printed
  committed): `ai_player_turn` 0x525E80, `ai_next_hero` 0x526A90 (and the second pass's copy at
  0x526000), `ai_hero_turn` 0x5261F0; each agrees with the survey. Details the survey did not
  spell out, now in the catalog: the alone flag is set to 1 first and cleared by a second
  qualifying hero, so a garrison hero sent out plays without it; the skills' sum reads each
  byte signed (above 99 counted 99, not above 0 counted 0 for Attack and Defense and 1 for Spell
  Power and Knowledge); a strictly smaller sum replaces; the turn's flag is set again after the
  middle (0x525FD5); `town_visitor_to_garrison` 0x4B9FC0 does nothing when `army_absorb` refuses
  (the engine's refused `Enter`); the garrison step tests the town's owner against the hero's
  (+0x1 against +0x22).
- **Built** (`h3_game::computer`, the ai lane's module): `choose` (CPU-TRN-001; `None` while
  another player's level-up holds the game and for a battle, the battle seat's; an open decision
  by `default_answer`, AI-STUB-6), `Memory` (CPU-TRN-005: the turn's day, pass, flag, the hero a
  garrison sent out, the heroes done; encoding v1 `MEMORY_ENCODING_VERSION`, a strict decoder, the
  FNV-1a hash over the encoding), `POLICY_VERSION` 1; the turn's frame (CPU-TRN-002: the start, the
  first pass, the middle, the second pass, `EndTurn`; one command a call, the frame going on from
  its memory), the order of heroes (CPU-TRN-003), a hero's turn with the garrison step
  (CPU-TRN-004: `Enter`, `Swap`, and the garrison hero sent out by `Leave`, each only where the
  engine allows it). Stubs: AI-STUB-2 the search and the walk (every hero done at once), -3 the
  start's records and the middle, -4 the town visit, -5 the patrol (not in the game state), -6
  the answers.
- **Agent decisions (change freely):** the player's town list is the engine's `TownId` order (as
  `upper_bars` and the Thieves' Guild read it); the eight heroes' bound of `ai_next_hero` is its
  constant 8 beside the engine's `most_heroes`; the hero picked while already selected (its alone
  flag dropped) and the selection itself wait for T2i and T2j, since no hero is picked twice
  while each is done at once; the walk's "no points or done" test before the garrison step
  likewise (every hero reaching it is done).
- **Tests:** `h3-game`'s `computer/tests.rs` on the town tests' game and the plain game (the
  passes and a new day, the flag, an entry and a refused one, a swap, a garrison hero sent out
  and back, eight heroes on the map, the order with its tie, the signed bytes, a battle and a
  level-up's hold, the encoding and a property test of it): the module at 100 % lines and regions
  by `h3-game`'s own tests (the adventure and town lanes' scoped verifies cover `h3-game` without
  `h3-sim`'s). `h3_sim::computer::play` hosts every player as the computer (the battles by
  `h3_battle_ai::choose`, faithful): `h3-sim`'s tests play the five generated 36-tile maps
  (`e08-duel`, `e09-towns`, `-builds`, `-taverns`, `-guild`) at every difficulty (48 cases, up to
  a week; each command asked twice on copies, each turn within its bound, every command applied),
  and a swap back by the original packs' army values (the test core's creatures are worth 0).
  `examples/original_data.rs` (`--with-original-data`): every one of the 160 shipped maps imports
  and plays at every difficulty to day 7, five of them (Arrogance, Dead and Buried, Crimson and
  Clover, The Gauntlet, War of the Mighty) to day 28: 800 games, 28 350 turns, 68 805 commands
  (Enter 21 630, Leave 18 825), the longest turn 7 commands, about 30 s in debug.
- **The benchmark:** `h3 ai computer` and the lane-only workload `computer-turns-towns-36` (4
  games of 28 days on `e09-towns-36.h3m`, inside `h3_game::computer::choose`): 4 933 409 Ir,
  about 7 400 a command; 66 % the order's primary skills (`h3_heroes::primary_skills` of every
  awake hero at each pick), 10 % the frame, 9 % the towns' owners. Left as it is: a turn costs
  about 22 000 Ir, far inside the 50 ms budget; the later tasks' values will dominate.
- **Told:** the map-client lane the entry point (its inbox, `MCL-STUB-5`).

## T2b — the simulated combat's sides and melee (2026-11-25, increment 2)

- **The size, measured at the start** (`docs/exe/map.toml`): 7.4 KB, about 2 700 instructions, of
  which 1.4 KB the stack vector's container code (a `Vec` here), so about 2 200 of logic; the user
  asked whether to cut (sides, then melee; the sides with the loss steps, then the flow; no cut):
  **no cut** (AI-Q33), done in one session.
- **Blind re-reads** (`Heroes3.exe` staged from the user's repo folder; nothing printed
  committed): `sim_combat_start` 0x423EE0, `sim_side_build` 0x424120, `sim_side_walls` 0x424790,
  `sim_apply_losses` 0x424880, `sim_side_max_speed` 0x424960, `sim_spread_losses` 0x426170,
  `sim_side_wipe` 0x4262B0, `sim_side_take_damage` 0x426300, `sim_side_damage` 0x426390,
  `sim_side_hold_value` 0x426450, `sim_combat_finish` 0x4264D0, `sim_engage_now` 0x4267C0,
  `sim_combat_run` 0x426BC0, `sim_stack_take_value` 0x423EA0, and the three hero functions the
  build calls, read whole for the first time: `hero_archery` 0x4E4160, `hero_creature_speed_bonus`
  0x4E5AA0, `hero_creature_health_bonus` 0x4E5B80 (the map's entries now `read`). Each agrees with
  the survey but four details: (a) when only the attacker engages, its losses go first to its
  stacks in contact by the round (0x426CF8; the map's summary said all over round 0); (b) a hero's
  shooters' shot share is `hero_archery` / 5, and `hero_archery` is the Archery *bonus* (0, 0.10,
  0.25, 0.50 by level, a specialist's grown, the bows only with the skill), so 0 without the skill
  against 0.2 without a hero (the survey's "0.2 × Archery"); (c) the wall halving spares creature 35
  alone, the Arch Magi, not the Magi; (d) the finish's and the lookahead's stand-off losses are a
  loss in round 0 exactly as `sim_side_take_damage` takes it. (b) and (c) are §5.5's new state
  rows #63 and #64 (the quick battle's, as #7 and #8), told to the battle lane's inbox.
- **Built** (`h3_game::computer`'s private `sim.rs`; CPU-SIM-001 to -005): `HeroReads` (what a
  side reads of a hero), `side` (the start's army and walls, the build), `Side`'s `wipe`,
  `spread`, `take_damage`, `damage`, `hold`, `survivors` (`sim_apply_losses` without the quick
  battle's hero leaving the game), `finish`, `engages`, `run`; the round's casts call `cast`,
  which does nothing (**AI-STUB-7**, T2c). Values through `X87` / `SignedX87`, 32-bit integers
  wrapping as the code's `imul`, `add` and `sub` (the build's value and strength, the losses).
  No caller outside the tests until T2c's fight estimate: the module is
  `#[cfg_attr(not(test), expect(dead_code))]` until then. No `POLICY_VERSION` bump (no choice
  changes), the workload untouched.
- **Agent decisions (change freely):** the hero's reads come from the engine's battle hero
  (`derive_battle_hero` with no visit bonuses: Tactics, the Catapult's Ballistics level, the
  ranged rate as its single-precision value or its basis points' f32, the stack statistic
  effects), its available spells (`available_spells`, a spell with the battle part's `Earthquake`)
  and the town's `fort_level`, not the original's artifact and spell ids; the speed bonus counts
  the speed changes that select every creature (the original's function takes no creature, so no
  creature specialty), the hit-point bonus the changes that select the creature (a share rounded
  down); the creature's hit points, speed, flags and abilities the battle part's, its fight value
  the core's; the Arch Magi's spared shots read the battle part's `no_wall_penalty`, which the
  Magi have too (#64: no data names creature 35 alone); a creature of speed 0 is 4 rounds away
  (the original divides by 0), a unit value of 0 leaves a count of 0, a group of 0 takes a share of
  0 (the FPU's infinity truncated); the casting inputs of `sim_combat_start` (spell points, may
  cast, the tile's ground), the value per hit point (+0x30), the creature (+0x04) and
  `sim_stack_take_value` 0x423EA0 (mass damage only) wait for T2c, their only reader.
- **Tests** (`computer/sim/tests.rs`, 20): a content of the crate's test core with fight values,
  hit points, flags, the skills, artifacts, specialties and an Earthquake spell; the builds (no
  hero, a hero against an opponent, an opponent alone, the walls' table, walls and flyers and the
  shot shares, a specialist's single-precision rate, speed 0 and a 32-bit wrap, a hero that does
  not validate); the losses, the damage, the hold, the stand-off's four cases, the lookahead, the
  run's four engagement cases and its stand-off, the cast order; a property test (a run is
  repeatable and only takes). The expected numbers come from an IEEE double model of the reading,
  which also agreed with the port on 400 random runs (not committed). `sim.rs` at 100 % lines and
  regions by `h3-game`'s own tests.

## T2c — the casts, Necromancy and the fight estimate (2026-11-25, increment 2)

- **The size, measured at the start** (`docs/exe/map.toml`): 7.6 KB, about 2 800 instructions,
  4.9 KB of it never read before (the spell values 0x4249D0 to 0x425B10, 0x423C80, 0x423D00,
  0x423DE0); the user chose **no cut** (AI-Q34).
- **The reading** (`Heroes3.exe` staged from the user's repo folder; nothing printed committed):
  `sim_cast_spell` 0x425BD0 whole, its thirteen leaves read for the first time, `sim_combat_start`'s
  casting inputs, `sim_necromancy` 0x426DF0, `ai_army_fight_sim` 0x427330, `ai_experience_value`
  0x527710, `ai_difficulty_blend` 0x428710, `hero_reset`'s aggressiveness draw, the first tests and
  the end of `creature_spell_factor` 0x44A4D0 (the Dragon Father's levels first, Dispel's
  shortcut, 1 for a positive spell). Two inferred names were swapped: 0x4249D0 is the chain's next
  stack, 0x424BF0 the area's value (renamed in the map, with 0x424FB0 and 0x425100). Two new state
  candidates (§5.5): #65, an other spell sets a stack's value per hit point to the new value over
  old value × old value per hit point; #66, an other spell and a raise leave the side's strength.
  Both the quick battle's, ported as read.
- **The shape** (AI-Q34): the casts call four of the battle's helpers on creature types and heroes,
  which `h3-battle` had only crate-private on a battle's stacks; the user: the battle should provide
  the battle estimate entirely. **Built** (`cross-lane`): `h3_battle::estimate` (public: `side`,
  `run`, `Side::strength`, `Side::survivors`, `EstimateHero`, `Ground`), T2b's `sim.rs` moved there
  on contract inputs (each side's `BattleHero` and available spells, its `ArmyStack`s, the factor,
  the town's `FortLevel`, the tile's battlefield and anti-magic garrison) and its casts on the
  battle's own rules: `magic::creature_factor` (0x44A4D0's creature part: the Dragon Father first,
  then `affects`, 1 for a positive spell, Dispel or a negation, else the creature share less the
  controller's resistance; no aura), `magic::creature_damage` (the target's part of
  `spell_damage`, extracted), `untargeted_bonus`, `specialist_bonus`, `mastery_at` (now on a hero's
  `HeroMagic`), `mana::armies_cost_change` (extracted from `cost_change`), `Guard::of_heroes`.
  `h3_game::computer::fight` (private, `expect(dead_code)` until T2d, T2h, T2i call it): the
  estimate, Necromancy into the survivors, the experience's value, the blend.
- **Agent decisions (change freely):** spells are told by their data as the original tells them by
  their numbers (the AI kinds; a chain, an area's radius for Inferno's 2; `Raise` for 38 and 39; the
  counter-casting set by `Dispel` and the Protections', Anti-Magic's and Magic Mirror's timed
  changes; Dispel as `Dispel` without `Heal`); Familiars by `mana_channel`'s percent; the
  aggressiveness 1.0 (AI-STUB-8); the conditions' bonuses none (AI-STUB-9, E10 increment 2); the
  map's version SoD's (the Cursed Ground test never refuses); a division by 0 of the original (an
  aimed stack without value, a raise's unit value 0) gives 0, and the experience's gap of 0 the
  integer indefinite; the unreachable "no target" cases are `for_each` over an `Option` (no
  uncovered region).
- **Tests**: `h3-battle`'s `estimate/tests.rs` (37, on the crate's test ruleset with Fight Values
  and AI kinds patched in): T2b's hand-built cases unchanged in their numbers, the builds redone on
  `BattleHero`s, the casts (the order, the frame's refusals, the cost changes and Familiars, the
  loss chain with resistance, immunity, vulnerability, reduction, the Orb, the Dragon Father,
  Sorcery; the chain, the area, the mass damage's carried totals, the blessing's slip, the curse,
  the ward, Dispel at each mastery, Cure, the raise, the kinds), the property test; `h3-game`'s
  `fight/tests.rs` (7: the pieces and three whole estimates on the crate's games with enemies the
  combat beats before round 1). The numbers from an IEEE double model of the reading (Python, not
  committed); four of my expectations were wrong and the port right (a loss capped at the value,
  Cure's counter-casting test, the flyer's 8 hit points, 0.7 × 60 = 42 in doubles). `estimate.rs`
  and `fight.rs` at 100 % lines and regions by their crates' own tests; `h3-battle`, `h3-game`,
  `h3-sim` all pass.

## T2d — the start's values (2026-11-26, increment 2)

- **The size, measured at the start** (`docs/exe/map.toml`): the 14 functions, 6 157 bytes, about
  2 300 instructions; the terrain shares already the engine's (`h3_heroes::TerrainShares`, E08
  T25) and the difficulty's weights `fight::blend` (T2c), so about 1 950 left. The user chose **no
  cut**, three values moved to the tasks that build what they need, four small `cross-lane`
  changes, and the vision circle to T2h (AI-Q35).
- **Blind re-reads** (`Heroes3.exe` staged from the user's repo folder; nothing printed
  committed): `ai_turn_start` 0x4297C0, `ai_turn_start_values` 0x527960, `ai_resource_weights`
  0x428740 (whole, the creature list read for the first time), `ai_recruit_reserve` 0x429AD0
  (whole), `ai_eyes_value` 0x429910, `ai_enemy_reach_fold` 0x4280E0, `ai_reach_fold_towns`
  0x4282B0, `ai_town_capture_sim` 0x428410, `ai_town_threat_clear` 0x428260,
  `ai_town_threat_count` 0x428570, the two vtables, `ai_hero_effectiveness`'s +0x109, and the
  library sort's pieces (0x434CE0, 0x435240, 0x435290, 0x435160, 0x435310). Each agrees with the
  survey but five details, now in the survey and the catalog: (a) the reserve values a stack at
  the AI value's low 16 bits times the count in 16 bits, and a town with one stack counts none
  (the bound n − 2 compared unsigned): §5.5's new slips #67 and #68; (b) a demand above means of
  1 or less is the demand itself before the cap (0x428CF1); (c) the Marketplaces are the towns
  whose buildable mask holds building 14, built or not; (d) the demand's building part is per
  resource the largest cost, each resource on its own; (e) the defence fold runs first and sets
  the same threats, each enemy hero's cleared before its search, so with its purchases stubbed
  the threat fold's result is the start's.
- **Built** (`h3_game::computer`'s `start.rs`, CPU-STA-001 to -006): the start's `Record` in the
  memory (encoding **v2**: the Eye value, the reserve, the means, the demand, the rate's row, the
  mean weight, the heroes' experience weights, the threats, the towns' counts), computed at each
  turn start (`turn::start`); the threat fold (`threats`) with the town's capture estimate
  (`fight::captures` on `h3_battle::estimate`, its first caller outside `fight`); the reserve
  (`reserve`, `two_dearest`); the weights (`weights`, `three_dearest`, `factor`,
  `Record::weights`); the experience weight (`experience_weight`, the fight's
  `experience_value`). The library's `std::sort` (`order.rs`). **Cross-lane** (AI-Q35):
  `AdventureState::reach_with` (a search with the caller's points; `reach` calls it with the
  hero's) and `day_maximum_of` (`h3-adventure`); `GameState::day_income` public (the adventure
  lane's `h3-game`); `GameState::growth_inputs` (the town lane's `h3-game`), and three of the town
  tests' builders `pub(crate)` for the start's tests. Stubs: AI-STUB-3 now the middle alone;
  AI-STUB-10 the Eye value (no Eye of the Magi; the vision circle with T2h), -11 the fold's search
  the engine's reach, -12 the defence recruits (increment 3), -13 the spell gains (T2e), -14 the
  artifacts' mean (T2f), -15 the Grail target (T2i). No `POLICY_VERSION` bump: no choice reads
  the records yet.
- **Agent decisions (change freely):** the weights are kept as their inputs (the means, the
  demand, the rate's row) and computed on read exactly as the start computes them (no f64 bit
  pattern in `X87`'s surface); the threats and the towns' counts kept only where not 0, by id; the
  creature list in the core's order and length, not the original's 145 by number (the packs'
  order differs after the base creatures), so only equal values at the third place could end
  otherwise; the Marketplace found by the town record's key `marketplace` (no role yet: the town
  lane's inbox); the buildable-now set is the hall's test of the town without its mark,
  intersected with the hall's possible set (the held Capitol); an enemy's day's maximum is
  recomputed now (`day_maximum_of`), as `hero_max_movement` reads it, not the one stored at its
  turn start; the capture estimate only for towns reached, as the original, the enemy's battle
  reads derived once per hero; the library sort copied from `h3_battle_ai`'s (`h3-game` does not
  depend on it).
- **Tests:** `computer/start/tests.rs` (8, on the town tests' game with values, wood, a
  Marketplace and the market's rates: both players' whole records, the fold's cases (two towns,
  a garrison that holds, a hero walled in by rock, a player without towns), the reserve's 16-bit
  values and its one-stack slip, the three dearest of four creatures, the buildings read now
  with the day's mark and with a held Capitol, the growth from the week's fifth day, the factor's
  nine cases and the four comparisons); `computer/order/tests.rs` (4: the median's six paths,
  the insertion sort's ties, the quicksort's ties on 35 entries both ways, a property test);
  `computer/tests.rs`' memory tests for v2 (every field, each value out of range, the lists'
  order, the property test); `h3-adventure`'s reach test for `reach_with` and `day_maximum_of`.
  The doubles from an IEEE double model of the reading, the sort's orders from an independent
  model of the library's (Python, not committed), compared exactly (doubles scaled by 2^40); all
  agreed with the port at once. `start.rs`, `order.rs`, `memory.rs`, `fight.rs` and `turn.rs` at
  100 % lines and regions by `h3-game`'s own tests.
- **The benchmark** (`computer-turns-towns-36`): 4 933 409 Ir → 207 M Ir, re-baselined: 87 % the
  threat fold's searches (one reach per enemy hero with its maximum plus 800, the original's
  pathfinder run), about 925 000 Ir a turn (about 0.3 ms), inside the 50 ms budget. Tried and
  dropped: the capture estimate before the search (253 M: on that map most enemy heroes would
  take some town, so the searches stay and the estimates add up). The battle reads derived once
  per hero change nothing measurable there (207.0 M before, 207.2 M after: an enemy reaches one
  town there), kept for the maps where it reaches several.
- **Found:** `h3-adventure`'s property test `reach::tests::the_query_and_move_hero_agree` fails on
  `master` with a new case (the query and `MoveHero` disagree on the points left, 4 against 6):
  its `cc` line in the adventure lane's inbox, not committed (it would fail every lane's CI).

## T2e — the spells' and skills' values (2026-11-26, increment 2)

- **The size, measured at the start** (`docs/exe/map.toml`): the 11 functions, 4 958 bytes, about
  1 840 instructions (the caster record, the five kinds, the best value and the spell's gain 2.5
  KB, the hero's values 0.5 KB, the skill value, the school and the University 2.0 KB), of which
  E23 had ported the caster record and the damage kind for the battle's odds (`aim.rs`,
  BAT-AI-008) and E08 T25 the skill value's setup path (`h3_heroes::choice`, HER-LVL-006). The
  user chose **no cut** (offered: the spells first, the skills next session), the spell values in
  `h3_battle::estimate` with the odds calling them, and the skill value's flag-set path in
  `h3_heroes::choice` (both `cross-lane`; AI-Q36). The PC left before the original data were
  staged; the user attached `Heroes3.exe` to the chat for the readings.
- **Readings** (the main session, the survey's lines known: not blind): `ai_caster_record`
  0x526D40, `ai_damage_spell_value` 0x5270E0, `ai_mass_damage_spell_value` 0x5271C0,
  `ai_effect_spell_value` 0x527290, `ai_spell_value` 0x5273D0, `ai_best_spell_value` 0x5275B0,
  `ai_hero_spell_gain` 0x527640, `ai_hero_effectiveness` 0x527760, `ai_secondary_skill_value`
  0x524690 (every flag-set case), `ai_takes_new_secondary_skill` 0x524DD0, `ai_school_value`
  0x524D20, `ai_university_value` 0x525BF0, `hero_spell_cost` 0x4E5240 and the entry of
  `creature_spell_factor` 0x44A4D0. Each agrees with the survey and §7.39 but four details, now
  in the catalog, the address map and the survey: (a) the record's army list values a stack at
  its count's low 16 bits as a signed word (§5.5's new slip #69); (b) with no enemy army the
  cost counts neither the Pegasi nor the own Mages (§7.39 said the Mages counted; `aim.rs` had
  it right); (c) the Knowledge point's gain is 30 more mana's over 3 (the survey's "a tenth");
  (d) the flag-set path's schools take their values whatever Wisdom. #17 (a new school at
  Expert) and #20 (the University's gold once, four skills) confirmed as read.
- **Built.** `h3_battle::estimate`'s `caster.rs` (**cross-lane**; CPU-SPL-001 to -006):
  `CasterRecord` (public: its strength, power, rounds and mana fields, `new`, `value`, `best`),
  the kinds on the battle's own helpers (`mastery_at`, `mana::cost`, `untargeted_bonus`,
  `creature_factor`, `takes_stack`), the curve moved from `aim.rs`; `aim.rs`'s `hero_value` now
  builds a borrowed `SpellCaster` and asks `best_spell_value` with the damage kind (its private
  `spell_value` and `Caster` gone; the battle's tests unchanged). `h3_heroes::choice`
  (**cross-lane**; CPU-SKL-001): one switch `original` for both paths in the original's 32-bit
  integers (the setup path's values unchanged), `ComputerReads`, `counted_worth`,
  `computer_skill_value`, `computer_takes_new_skill` (signed ranking). `h3_game::computer`'s
  `spells.rs` (the hero's record on its tile, `gain` CPU-SPL-007, `gains` CPU-STA-007) and
  `skills.rs` (`school_value` CPU-SKL-002 on a changed copy of the details, `reads`,
  `university_value` CPU-SKL-003); the start's `Record` keeps per hero `HeroValues` (the
  experience weight and the five spell gains; the memory's encoding **v3**); AI-STUB-13 lifted.
  `fight::battle_hero` now sets the hero's maximum spell points (`derive_battle_hero` leaves 0;
  the simulated combat never read it). No `POLICY_VERSION` bump: no choice reads them yet; the
  gain and the skills' values `expect(dead_code)` until T2f to T2h.
- **Agent decisions (change freely):** the record holds its numbers as public fields, the
  callers change a clone (the original raises and lowers them in place); the record's mana is the
  battle hero's maximum (`h3_heroes::max_mana`, the same getter as the original's
  `trunc(f32(10 K) × i)`); the schools' values are computed only where the switch reaches them
  (below Expert, known or a free slot), 0 elsewhere (nothing reads them); the Ballista is a worn
  war machine whose creature shoots, the Tent one with `first_aid` (the engine has no artifact
  numbers); the gold weight and the University's gold at the market's cost resource (the base
  pack's gold); the unreachable Titan's Lightning Bolt case of 0x5270E0 not written.
- **Tests:** `h3-battle`'s `estimate/caster/tests.rs` (9: the record's numbers, its list's order
  and word counts, no power without a book or with `NoCasting`, the cost and the casts, the kinds
  none and several, the free spell, the field's mastery, the damage curve both ways and without
  strength, every stack's spared and hurt parts, the effect's three branches and the positive
  spell's immunes, a value below 0, the raise's two caps, the best value's kinds and level limit;
  the estimate tests' ruleset now with AI values and a free `quake`); `h3-heroes`'
  `tests/choice.rs` (3: every flag-set value, the counted army with its wrap, the signed
  ranking); `h3-game`'s `computer/spells/tests.rs` (4, on the crate's core with the original's 28
  skill places, Air's masteries, the gust of one AI kind and the market: the record and the five
  gains, the gain's four cases, the school's next level and a new one at Expert, the reads, the
  Estates and school values through them, the University's sum, gold test and eight skills, the
  worn machines); the start's and the memory's tests for v3. Numbers from an IEEE double model
  (Python, not committed); all agreed with the port once the record had its maximum mana. `h3-battle`
  and `h3-battle-ai` pass whole (724 and 149 tests).
- **The benchmark** (`computer-turns-towns-36`): 207 152 091 → 228 988 508 Ir (+10.5 %),
  re-baselined: a caster record per hero at each turn start (`derive_battle_hero`, 7.5 % of the
  count) and seven best values on it; about 1 020 000 Ir a turn.
- **Found:** `master` did not build its tests since #1190 merged after #1189 (T2d's start test
  without T56's `war_machine` field): #1195, superseded by #1192 (the same line), closed.
- **With `master` merged** (T56's `BuildingRoles::marketplace`): the weights' rate finds the
  Marketplace by its role, not by the key `marketplace` (the start test's Marketplace keyed
  otherwise to show it); the town lane's request dropped.

## T2f — the artifacts (2026-11-26, increment 2)

- **The size, measured at the start** (`docs/exe/map.toml`): the build, the 24 codes, the four
  values, 7 013 bytes, about 2 600 instructions, every function read at T1a4a (the epic's 2 900
  counted the C++ constructors and the record's init too). Offered: T2f1 (the table, the 17 codes on
  the hero and its army, `ai_hero_artifact_value`) and T2f2 (the spell and town codes, the values
  to a hero and a player, the equipped value, the start's mean); **the user chose no cut**, the
  morale value moved into `h3_battle::estimate` (`cross-lane`), `ai_hero_equipped_value` 0x433C60
  moved to increment 3 with its callers (it reads `army_stack_morale` 0x44B100 and
  `army_stack_luck` 0x44B3C0, never read), and a bans reader in the adventure state, which the
  reading then showed unneeded (AI-Q37). A cloud clone; `Heroes3.exe`, the two bitmap LODs,
  `maps.tar` and `extracted.tar` staged from the user's repo folder at the start. The VM restarted
  once during the setup's baseline (master had moved meanwhile: CI's green run at dc70cf8 stood
  for it).
- **Readings** (the main session, the survey's table known: not blind): the build 0x434100 whole
  (its jump table, each case's vtable: the survey's code-to-method map holds; code 11's school
  then p into +8 and +4, code 12's school with p 0, codes 16 and 17 p then q); the list
  0x63AC7C (637 words, 135 artifacts, parsed by a scratch script and generated as the table, its
  artifact names from the packs); `ai_hero_artifact_value` 0x4336C0 whole (the switch 0x4339C8,
  the scroll's learned and available tests, the Ballista's clamps and integer steps, the cart's
  stack-by-stack fortieth, the tent with `hero_first_aid` 0x4E4920: 1 plus the skill's f32
  bonus, the victory test of kinds 0 and 10, the parts' loop over the combination's bit set);
  0x4339E0 (only the existence of a free position counts; the replacement loop keeps the last
  position's worn value, §5.5's new #70), 0x433AA0 (at least 10), 0x433C60 (read, not ported), the
  mean in 0x527960 (artifacts 7 to 143 with the setup's +0x1C clear: only `artifact_table_load`
  0x44CD50 sets it, for 141 to 143 from `artifacts_disabled` 0x63B98C; the map's bans are
  +0x4E2B4, not read: §5.5's new #71); every code's method (the luck pair the morale pair's shape
  exactly); `army_stack_morale` 0x44B100 (read for the decision; its ground cases and the
  Minotaurs' floor, the Spirit of Oppression's zero; ported with increment 3). The spell table's
  flag 0x200 and the AI damage kinds (0x38000) agree on spells 0 to 69 (15 to 26, 57), so the orb
  reads the kinds.
- **Built:** `h3_game::computer`'s `artifacts.rs` (CPU-ART-001 to -011, CPU-STA-008; the module's
  table, `Effect`, `Valued` (a hero's reads, once a hero: its army's value, the start record's
  spell gains, its owner's weights, its caster record, its available spells, its own morale and
  luck from its battle hero with its visit bonuses, each slot's free position for a plain
  artifact), `hero_value`, `value_to_hero`, `value_to_player`, `mean`); the record's
  `artifacts` field (+0x164, f32 bits) and the memory's encoding v4; `turn::primary_sum_of`
  (`hero_primary_sum` 0x4E5960's sum); `spells::damage_kinds`. `cross-lane`: the morale and luck
  change value 0x435850 with both factor pairs from `h3-battle-ai`'s `boosts.rs` into
  `h3_battle::estimate`'s `estimate/morale.rs` (`change_value`, `morale_values`, `luck_values`,
  `MORALE_LIMIT`), the battle AI through a thin adapter to its `Signed`; the battle lane told in
  its inbox. AI-STUB-14 lifted; AI-STUB-16 (the victory artifact, E10), AI-STUB-17 (the hero's
  reads its owner's towns would change: the Grail structures' +2, the Necromancy buildings, the
  share's cap; E09).
- **Agent decisions (change freely):** the artifacts by their handles as the original's ids (the
  packs' 141 in order, checked at T2f), the cloak's undead by the base pack's creature handles
  (56, 58, 60, 64), the schools by the base pack's school order (Earth 0, Water 1, Fire 2, Air 3),
  Titan's Thunder's bolt by the artifact's own `spells` grant (SoD appends the spell: its handle
  is not 57); the alliance's factions from the artifact's own `alignment_group` (the original's
  `alignment_join_towns` 0x44A460, the same five); the hero's own morale and luck from its battle
  hero (its effects reaching its side; the luck 0 with a luck cap there, the Hourglass); the tome's
  loop over every spell (the engine gives the creatures' abilities no school, the original's loop
  stops before them); the orb's least for a negative p not written (every orb's p is 100); the
  mean's heroes' reads built once a turn start with the start's caster records.
- **Tests** (`computer/artifacts/tests.rs`, 14, on the crate's core with AI values, 28 skill
  places with Necromancy's three shares and First Aid, the creatures to 64, 141 artifacts, a Fire
  school at its place and four of its spells; the town fixtures for the town codes): the table's
  636 canonical words and their FNV-1a against the executable's list; every code by hand-set
  reads (the counted flag, the worn one, the truncations toward 0, the slips of 0x435850 both
  ways); the hero's own morale and luck; the room of the share at three levels and the cloak's
  ratio, the FPU's indefinite for a worthless Skeleton; the spell codes against the caster record's
  own values at the powers the code sets; the machines, a combination, the value with a free
  position, with both rings worn (the last one replaced) and a combination candidate; the value to a
  player and the mean on a nine-artifact core and with none (0 / 0); the growth, the alliance and
  the statue on towns with a Castle, a Citadel and a Fort alone, the hero at the gate, in the
  garrison and away. `h3-battle`'s `estimate/morale/tests.rs` (2: the moved test, the factors as
  stored). Numbers from an IEEE double model (Python, not committed); four of my expectations were
  wrong (a worn cloak's 1 200 × 0.5, the worn badge and clover from one point lower), the port
  right. Coverage of `artifacts.rs` 100 % lines and regions.
- **The benchmark** (`computer-turns-towns-36`): 228 988 508 → 308 572 724 Ir (+34.8 %; master
  +0.02 %), re-baselined: the mean values 134 artifacts for each hero at every turn start (the
  effects' values 13 % of the count, the heroes' reads 9 %). The first build cost +64 %: a free
  position asked per artifact (`h3_heroes::first_position` re-derives the locks, 62 M Ir) and a
  second caster record per hero; now one answer a slot for the artifacts that are not combinations
  and the start's records reused, the values unchanged.

## T2g — the army and town values (2026-11-27, increment 2)

- **The size, measured at the start** (`docs/exe/map.toml`): 19 functions, 8 266 bytes, about
  3 060 instructions (the army plan 4.8 KB with the dwelling's value, the towns' 3.5 KB); the
  epic's 3 400 counted three whose callers come later (`ai_army_plan_init_creature` 0x42CF50 to
  T2h, `ai_army_plan_run` 0x42D690 and `ai_army_merge_types` 0x42D870 to increment 3). Offered two
  parts (the army plan and the dwelling now, the towns next session; recommended), the dwelling
  with the towns, or no cut; **the user chose no cut** (AI-Q38). A cloud clone; `Heroes3.exe`, the
  two bitmap LODs, `maps.tar` and `extracted.tar` staged from the user's repo folder at the start
  (SHA-256 checked); the PC left mid-session. The VM restarted during the setup's baseline;
  `master` had moved to a7b6752 (#1204) meanwhile, the branch rebased onto it before any change.
- **Readings** (the main session, the survey's text known: not blind): every function of the
  plan whole again (0x42C060, 0x42C130, 0x42C280, 0x42C4A0, 0x42C5B0, 0x42C690, 0x42C830,
  0x42CB70, 0x42D420, 0x42D780, 0x526CC0) with `army_add_stack` 0x44ACE0, `army_clear_slot`
  0x44AB60, `army_alignment_count` 0x44ABB0 and `alignment_join_towns_get` 0x44A460; the towns'
  (0x529A30, 0x529CB0, 0x52AB80, 0x52B090, 0x52B1E0). New: 0x42CE30 read first (the own town's
  plan of its available creatures, renamed `ai_army_plan_init_town_value`); `stack_base_morale`
  0x44AE60 read whole (its middle: the Alliance's join of the set's towns, the undead's −1, the
  Angels' +1, the enemy's Bone and Ghost Dragons' −1, a town's Tavern +1 and a Castle's
  Brotherhood +2), the plan's call with no hero, town or enemy; the put over a full spare replaces
  only the spare's least stack strictly below the displaced one, else the displaced is lost
  (§5.5 #13 sharpened); the shed's test before each stack repeats the test after the last move;
  the own town's plan sums the exchange's and the purchase's puts in its +0x18.
- **Built:** `h3_game::computer`'s `armies.rs` (CPU-ARM-001 to -005: `Army` as the original's
  record, `Offer`, `Plan` with `recount`, `base_morale`, `marginal`, `to_replace`, `put`, `shed`,
  `exchange_step` / `exchange_value`, `purchase_step` / `purchase_value`; `weighted_cost`,
  `creature_costs`, `alliance_factions`) and `towns.rs` (CPU-TWN-001 to -005: `Asked` (the hero's
  `artifacts::Valued` reads and its owner's start record), `dwelling_value`, `capture_value`,
  `own_army_value`, `visit_value`, `town_value`), both `expect(dead_code)` until T2h calls them.
  `artifacts::Valued`'s reads, `own_morale_and_luck` and `players_heroes` now `pub(super)`;
  `skills::university_value` takes the part's skill list (the test part offers one). AI-QUIRK-2
  fixed (a creature without a faction the neutral alignment under the Alliance). AI-STUB-18 (the
  teams and the victory and loss conditions, E10), AI-STUB-19 (the buildings a hero visits once,
  E09 increment 7). §5.5 #12 to #14, #16, #19, #21 noted.
- **Agent decisions (change freely):** the creatures by the base pack's handles where the
  original names ids (the Angels 12, 13, the Minotaurs 78, 79), the Necropolis as faction 4 (the
  base and AB packs' order); the RoE game's elementals by the enabled packs (E08 decision 378, as
  the engine's battle); the Alliance's set its own `alignment_group`, its first the lowest
  faction; the alignment counts sized by the core's factions (the original's nine towns and the
  neutral where the packs are the original's); the original's current player the hero's owner
  (the values are asked in its own turn: §5.5 #14); the ally branches left out until E10's teams
  (`allied` is the player alone, a dead branch fails coverage); the dropped fight against a
  visiting hero not run (no draw, no write); the guild's spells those the guild shows at the
  levels up to the hero's (`h3_towns::shown`, the original's counts); the University's skills
  the part's.
- **Tests** (`computer/armies/tests.rs`, 9, on the crate's test core with nine factions, the
  creatures to 79 and the Alliance at 129; `computer/towns/tests.rs`, 8, on the town fixtures with
  a second resource, a dwelling of both creatures, three guild levels and a University, no
  starting resources, the creatures' fight values their AI values): the alignments and the base
  morale with and without the Alliance, AI-QUIRK-2's regression test under two profiles; the
  worth's own slot, forced swap, free slot, the speed's loss, six stacks with a spare, morale-bad
  (the feeling stacks, a Minotaur, the Necropolis' 2, the hero's morale), the shooters' rules;
  the put into a spare, over a full one, lost, a count's word; the shed; the exchange by the
  advantage, the swap of a full army; the purchase with its cap, free offers, no gold; the
  dwelling's own, far, guarded and lost cases; the capture with and without the week's growth,
  lost with and without a town, with a garrison hero; the own town's army part near and far; the
  visit's University, guild spells by Wisdom and the book's 1 000; the town by its owner, the
  Grail, the threat, the Legion's part, the cap. Numbers with doubles from an IEEE double model
  (Python, not committed); the fight estimate, a spell's gain, the University's and an
  artifact's values asked of their tested functions. Five of my hand expectations were wrong
  (the port right): the neutral's alignment count after the purchase, the exchange's last imp, a
  replacement's slot, the spare's displaced creature, and the swap case the shed changes first
  (six stacks with a spare make a worth-1 shooter worthless). Coverage of `armies.rs` and
  `towns.rs` 100 % lines and regions (two impossible `if let` elses and three `let … else`
  returns restructured).
- **The benchmark and the verify:** `computer-turns-towns-36` 308 574 798 Ir (+0.00 %): the new
  values have no caller in a turn yet. The scoped verify `--with-original-data` passed (but
  `check-lane`, by design): coverage 31 minutes, determinism 11, bench-check 27, original-data 3.

## T2h — the object value (2026-11-27, increment 2)

- **The size, measured at the start** (`docs/exe/map.toml`): 42 functions, 12.8 KB, about
  4 300 instructions (`ai_object_value` 0x528040 5.7 KB of it, its switch 67 handlers for 73
  classes; `ai_army_plan_init_creature` 0x42CF50 0.6 KB, the vision circle 0x432220 0.6 KB);
  `ai_join_without_room` 0x52BC60 calls `ai_army_plan_run` 0x42D690 and goes with it to
  increment 3. Offered a cut along the switch's classes or none; **the user kept it whole**
  (AI-Q39). A cloud clone; `Heroes3.exe`, the two bitmap LODs, `maps.tar` and `extracted.tar`
  staged from the user's repo folder at the start; the PC's shell left after the staging.
- **Readings** (the main session, the survey's §2.1 known: not blind): the frame and every case
  of 0x528040 whole again with their helpers (the units' `hero_morale` and `hero_luck` reads, the
  luck and morale gains 0x527CF0 and 0x527D80, the resources' running `ftol` 0x526C70,
  `army_fill_split` 0x44AAA0, the Hill Fort's gold factors, the market price 0x524550, the Black
  Market's 0x529750, the War Machine Factory's 0x5297D0 with 0x525120, the Sirens' copy of the
  army, the Treasure Chest's tiers, the Tree of Knowledge's price word); `army_all_undead`
  0x44AB20 and the double 2 500.0 at 0x6405B0 named.
  New against the survey: the Temple values two morale whatever the day (0x5292E3), the Rally
  Flag adds both bare fractions to the movement part (0x52A6E2), the Black Market's backpack test
  is equality with 64 (0x528406); the Stables count the Cavaliers' stacks, not the creatures
  (§5.5 #72), the Sirens read no mark (#73). §5.5 #3 (the Fountain and Idol of Fortune always 0),
  #4 (the luck clamp) and #5 (the factory's price within 500) confirmed and ported as read; #6
  (the mines' flag-all bonus) stubbed with the conditions (AI-STUB-18).
- **Built:** `h3_game::computer`'s `objects.rs` (CPU-OBJ-001: `Class`, the original's class
  numbers, from the engine's `ObjectKind` and its parameters: the bonus visitables by their days,
  points and drain, the gifts by what they give and their price, the finds by what they leave;
  `At`, the tile's hero, empty boat or object; `Asking`, the question with the hero's kept
  destination; `value` and `fight_answer`; CPU-OBJ-002: the units), `objects/fights.rs` (the
  creature-holding classes and the exchanges, CPU-OBJ-003 to -008) and `objects/visits.rs` (the
  visits, pickups and markets, CPU-OBJ-009 to -011); `vision.rs` (CPU-OBJ-012, the 75 class
  values from 0x6605D8). The Refugee Camp's plan of one creature is `armies::Plan::new` with one
  `Offer` (the count's pointer only writes back, which the value never does). `towns::Asked`'s
  reads, `artifacts::{has, learned, skill, caster}` and `SLIP` now `pub(super)`;
  `h3_adventure::AdventureState::tile_index` public (`cross-lane`, AI-Q40). AI-STUB-20 (the Hut
  of the Magi, the Obelisk, the Seer's Hut: E12, E09 increment 8), AI-STUB-21 (a campaign's
  garrisons, E20); AI-STUB-10's and -18's reasons name their T2h sites. Every value
  `expect(dead_code)` until T2i calls it (the planning's candidates), T2g's too.
- **Agent decisions (change freely):** the class from the kind (a kind of one class is it; a
  bonus visitable with a drain the Swan Pond, with points and luck the Rally Flag, with points the
  Oasis, a changing one with luck the Idol else the Temple, a constant one by morale or luck the
  Buoy or Faerie Ring; a gift of experience the Learning Stone, of a level the Tree, of a choice
  the Arena without a price and the Schools with one, of primary skills the Library, Star Axis,
  Garden or the one-level Marletto by what it admits; a find by its question and what it leaves);
  the hero's kept destination (+0x35, the Well's and Spring's test) an input the planning sets
  (T2i), `None` meaning off the map; the original's current player the hero's owner (as T2g); a
  vision circle's unexplored tile valued by the class of the object whose entrance it is, a hero
  0, an empty boat 100; the Pyramid's guards from its kind (the original's 40 Gold and 20 Diamond
  Golems where the pack says so); the guarded mine's guards the adventure state's.
- **Tests** (`computer/objects/tests.rs`, 22, on a hand-built core: three creatures with AI and
  fight values, six artifacts, eight skills, five resources with gems at 5, a fifth-level spell,
  seven hero types, a 12 × 12 map of 56 objects): the classes of every kind; the units (a level
  500, the strength, the morale and luck gains); the tile's hero, boat and object; each class's
  value with its marks, its points test and its prices; the luck clamp at 3; the Stables'
  weekday and stack count, the Sirens on a stack of one; the finds and the flat values; the
  Black Market and the factory; the guarded pickups, Pandora's Box's record, a bank until looted;
  the monster, mine, Prison and Pyramid; the garrison and hero exchanges or fights, one's own
  hero by the stronger side; the Hill Fort, the camp, a dwelling, a town and a hero at a town's
  entrance; the vision circle; a class asked of another kind. Numbers from an IEEE model and by
  hand; my wrong expectations (the port right): a free object visited is marked (the unvisited
  value pinned before the visit), the Magic Well refuses a hero at full mana, the Black Market's
  stock is drawn at the setup, the factory's tent needs an army it would serve, Pandora's
  artifact term counts one artifact, the lost cases need an empty army, the town fixtures'
  fight values are 0 (`TRAPS.md`). Coverage of the four files 100 % lines and regions (two `?`
  and an impossible luck branch restructured, five cases added).
- **The benchmark and the verify:** `computer-turns-towns-36` 308 574 878 Ir (+0.00 %): the object
  value has no caller in a turn yet. The scoped verify `--with-original-data` passed (but
  `check-lane`, by design; `check-lane --cross-lane` and `cargo check --workspace --all-targets`
  passed): coverage 29 minutes, determinism 10, bench-check 24, original-data 3.

## T2i0 — the computer's search (2026-11-27, increment 2)

- **Inserted at T2i's start** (AI-Q41, two rounds): T2i measured 11 functions, 7.7 KB, about
  2 860 instructions, but its searches are the original's computer pathfinder (several days under
  a budget up to 32 000 points, the guards weighed, the teleporters, the danger's limit past the
  day's points, searches from a tile no hero stands on), which the engine's one-day human reach
  does not give. The user chose the pathfinder first, whole (about 4 300 instructions in ten
  functions), in `h3-adventure` beside the human reach (`cross-lane`), and the fog by the variant
  (the faithful policy the computer's test, the fair one the human's); T2i follows whole. A cloud
  clone; `Heroes3.exe`, the two bitmap LODs, `maps.tar` and `extracted.tar` staged from the user's
  repo folder at the start.
- **Readings** (three fresh readers in turn, each a few functions with a short report; the deciding
  sites checked by the main session; the five slips blind-confirmed by a fourth): `pathfinder_run`
  0x56B440, `pathfinder_reset` 0x4B1530 and `pathfinder_relax` 0x4B1A70; `pathfinder_expand`
  0x4B2300; `pathfinder_pass_through` 0x56AB40, `pathfinder_teleport_exits` 0x56A400,
  `pathfinder_gate_exit` 0x56A730, the two guard tests and `find_guarding_monster` 0x41A460; the
  survey's §1.11. New against the earlier summaries: no turn count (the order is the score S, the key
  plus the danger past the day's points, then the second cost); the open list drops its best entry
  at 500 (§5.5 #74); a new day leaves the whole maximum (#75); the diagonal window is negative past
  the first day (#76); a border gate is passed by the current player's key (#78); mode 4's levels
  come from the masteries whether castable or not (#79), the start's flying from the hero's own; the
  two node slots are by the place-to-stop bit, not land and sea; the teleporters' second cost counts
  the list's size; `docs/exe/map.toml` about 30 entries new, a dozen summaries corrected.
- **Built** (two worker sub-agents in turn on a fixed design, the main session's review):
  `h3_adventure::search` (`search.rs`: the API, the start, the loop, the relax, CPU-PTH-001,
  -002; `search/expand.rs` the step, -003; `guards.rs` -004; `through.rs` -005; `teleport.rs` -006;
  `jumps.rs` -007): `AdventureState::computer_search(core, part, heroes, &SearchStart, &asks)` with
  `SearchMode` (the original's modes 1 to 5), `SearchFog`, `SearchJumps` (mode 4's castable jumps
  and levels, the caller's: the adventure reads no spell points), `SearchWindow`, the trait
  `SearchAsks` (the danger map, `ai_fight_answer`, the walk's boat marks and their price; `NoAsks`)
  and `ComputerSearch` (the place and pass nodes, the reached list in first-reach order, the short
  flag). The cells are plain integer arrays, zeroed by allocation; the open list as the original's
  (a sorted vector, the back taken, the drop at 500, the pop's skip). The human reach, `passage`
  and the pricing are unchanged. The threat fold (`computer/start.rs`) searches with it in mode 3
  (AI-STUB-11 lifted). AI-STUB-22 (the Castle Gate and Town Portal, E09 increment 8), AI-STUB-23
  (the Sanctuary's and the Quest Guard's cases, E12).
- **Agent decisions (change freely):** a visitable tile whose visit the engine has not built counts
  as blocked; every garrison is class 33; on a tile another hero first, then an empty boat, then the
  object by its kind; "not entered" is the type's visit mode; class 3 (a landing) is a free coastal
  tile; no magic is Cursed Ground or an anti-magic garrison; the teleporters' lists are the channels'
  (the excluded word the entrance's tile or Whirlpool); Angel Wings and the Boots are the hero's own
  levels without the day's spells; two cases the engine cannot produce left out (a gate's pair
  without a gate or hero, a boat on a Whirlpool).
- **Tests** (`search/tests.rs`, 40 on `crate::testing`'s fixtures, hand-computed): the start node,
  the reached order, the pop's skip, the open list's order and its drop at 500, the bound and its
  flag, the danger and its refusal, a higher score at a higher cost, the diagonal window, the new
  day, the pass nodes, the boat's steps, the fog both ways, closed entrances both ways, the guards
  in both mode ranges, every passage case by mode, the box, the jump levels, the no-magic mark,
  each exit's costs, key, guard and order with the Whirlpool's −500 × k and the lost channel, the
  heroes on exits, the gate pair, the start's teleporter, the Door's price, limit and refusal, Fly
  against Water Walk, a summoned and a marked boat, the day's rest of a landing and a boarding.
  Coverage of the seven files 100 % lines and regions.
- **The speed** (a third worker's tuning loop, five rounds): the first build cost
  `computer-turns-towns-36` 2 484 645 912 Ir (+705 % on `master`'s 307.6 M in the same sandbox),
  the search's own loop, its relax and a tile read per neighbour step dominant; then each tile read
  once a search, the step's price reused for an identical tile, the mode-3 loop compiled apart, the
  refused relaxes cheap and plain cells: 1 236 132 835 (−50 %), every one of the workload's 564
  searches hashed equal to the first build's at each round (a throwaway harness). Dropped: a heap
  or a deque for the open list (the insert position is the 32-bit score's, the entries' copies
  16-bit: only the sorted vector keeps the original's order past 65 535), helpers out of line.
  Re-baselined (+300.6 % on the stored baseline: no fog in mode 3, objects and teleporters passed,
  the whole map); the human reach's workloads flat (`reach-xl-144` +0.01 %, `reach-lifted-xl-144`
  +0.70 %, `random-play-bonuses-36` +1.94 %, `reach-teleporters-xl-144` +0.11 %, each as `master`
  measured in the same sandbox).

- **The verify:** the scoped verify `--with-original-data` passed but `check-lane` (by design;
  `check-lane --cross-lane` and `cargo check --workspace --all-targets` passed) and
  `original-data`'s harvest check, which since E14 T4b reads `H3sprite.lod` and `H3ab_spr.lod`,
  not staged (the PC had left); every crate's `original_data` check run by hand passed (the
  computer on all 160 shipped maps, 800 games) and `exe.py check` agrees: coverage 23 minutes,
  determinism 7, bench-check 19.

## T2i — the planning (2026-11-28, increment 2)

- **Whole** (AI-Q41, after T2i0): 11 functions, about 2 900 instructions, and the search loop of
  `ai_hero_search_and_walk` 0x5267B0. A cloud clone; `Heroes3.exe`, the two bitmap LODs,
  `maps.tar` and `extracted.tar` staged from the user's repo folder at the start (the PC behind
  GitHub by #1222, nothing uncommitted). The VM restarted once and took the setup's baseline;
  CI's green run on `master` (8f023a7) stood for it.
- **Readings:** the main session read the value field and the choice of `ai_hero_destination`
  0x42E0B0 and the search loop; a fresh reader blind-confirmed §5.5's #1 (the claimed classes are
  0 to 36 by the list's count, 0x428071..0x42809E) and #2 (the claim's offset +0x41 less the
  points left when not larger, a 16-bit sum kept when unsigned-less, 0x42F82E..0x42F925); the
  worker read the rest whole. New against the survey (§1.9 corrected): the score reads the field,
  key and danger at the source's place when the cost moves (0x42FA0C..0x42FA6E); the guard's term
  is the object value at the guard's tile, for every entered class; the softened danger is written
  into the search's node (0x42FACF), so a later candidate there reads it softened; near needs both
  the node's and the candidate's cost within 21 %, or the node reached from the hero's tile on an
  entrance; the danger map's and the claims' searches read no danger (the buffer is set only at
  0x526568..0x526580); the claims use the reached list; Summon Boat's test (0x4E5550) is the cost
  against the mana without the +20; the Grail step is 0x42F35A..0x42F54E and skipped while a town
  is threatened; the candidates and the field read at most 32 768 (16-bit counters).
- **Built** (one worker sub-agent on the main session's fixed design, then the main session's
  review): `computer/plan.rs` (the search loop, `Outcome` nothing / waits / walks; one run of the
  destination with the step off an entrance; the choice; CPU-PLN-006, -008), `plan/danger.rs`
  (CPU-PLN-001), `plan/reach.rs` (the mode-4 jumps with Summon Boat's test, CPU-PLN-007; the
  hero's search with the danger and fight-answer asks, the claims and the class table, CPU-PLN-002;
  the candidates, CPU-PLN-003), `plan/field.rs` (the value field, CPU-PLN-004; the score with its
  draw 76 to 100, CPU-PLN-005). The memory keeps each hero's plan (destination, cost beyond, must-go;
  encoding v5), every must-go cleared at a turn's start and the plans of heroes the player no
  longer owns dropped. `turn.rs` builds the danger map and plans on each hero's turn; the hero is
  then done (the walk, the boat marks and the reveal: AI-STUB-2, narrowed). `SearchStart::open`
  (`cross-lane`, AI-Q42): the value field's local search starts with its tile read as no entrance.
  Every `expect(dead_code)` lifted. `POLICY_VERSION` stays 1 (no command changes; the draws are
  the computer's stream). The Grail target and step stay in AI-STUB-15 (no Grail on the map, no
  obelisks: both would be dead).
- **Agent decisions (change freely):** the claims' class numbers split the engine's merged kinds by
  their parameters (a bank deck, coast or looted; a gift of Attack; the Faerie Ring on water; an
  Oasis of 800 points or more; a border guard 9), the Watering Hole 31, any "other" class past 36;
  a plan kept only while its destination is some; Summon Boat's boat any engine boat, a free record
  the boats in use below `boats_most`; the danger map on every hero's turn (the original's for a
  newly selected hero: the same until the walk); the jump spells found by their adventure effect.
- **Tests:** `plan/tests.rs` 17 (hand-computed: the class table, the danger map's add and its
  −1 000 000 000 and the Easy skip, the jumps, the claims' offset and its wrap, each candidate case,
  the field's m and its division, the score's cases and both draws, every arm of the choice and the
  step-off, the loop's doubling, five runs, nothing and day 7), the memory's encoding both ways,
  `search/tests.rs` one new (the open start both ways); `h3-game`'s computer tests 106 in 24 s,
  `h3-sim`'s computer property tests 82 s. Coverage 100 % lines and regions of every touched file
  from its crate's own tests.
- **The speed:** `computer-turns-towns-36` 1 236 132 835 to 5 783 230 233 Ir (+368 %, re-baselined
  with its cause: the planning; about 25.8 M Ir a turn, inside the 50 ms budget); `reach-xl-144`
  +0.03 %. Searches without asks (the modes 1 to 3 with the start's threat fold) about 63 % of the
  count, the hero's mode-4 search 20 %, the danger map 12 %, the search's read-ahead 10 %, the
  explored test 7 %: tuning targets for T2j, whose walk searches again.

## T2j — the walk (2026-11-30, increment 2)

- **Whole** (AI-Q43): eight functions, about 2 300 instructions (`ai_hero_walk` 0x42FEE0,
  `ai_walk_path` 0x430610 with `pathfinder_build_path` 0x56A0D0, `ai_hero_step` 0x42FC50,
  `ai_walk_cast` 0x4309A0, `ai_walk_dimension_door` 0x430AB0, `ai_boat_create` 0x430F80,
  `ai_boat_purchase_cost` 0x431160), the boat marks of `ai_hero_turn`, the reveal, the replans, the
  selection with its kept danger map, and the exit's gates. A cloud clone; `Heroes3.exe`, the four
  LODs, `maps.tar` and `extracted.tar` staged at the start (the PC behind GitHub, nothing
  uncommitted). The VM restarted three times (the setup's baseline, then the worker twice; it
  resumed from its transcript); CI's green push run on `master` (0bb6cad) stood for the baseline,
  whose gates before coverage had passed (`deny`'s advisories fail on `master` too:
  RUSTSEC-2026-0620, #1234).
- **Readings:** the main session read `ai_hero_walk`, `ai_walk_path`, `pathfinder_build_path`,
  `ai_hero_step`, the reveal and the selection (the brief's §2); a fresh reader blind-confirmed
  §5.5's #34 (0x431160 adds the Shipyard's cost when it is not built, 0x4312F7..0x431315, with no
  test of whether it can be built; ported as read); the worker read the rest whole. New against the
  survey (§1.10 corrected here): the path is the **global** pathfinder's, the hero's own last search
  (the value field's local searches and the claims run on pathfinders of their own); the replans'
  budget is set once a walk (the eighth node's cost or the last's, at most the points, at least
  350), not after a rebuild; a replan keeping its tile keeps the old path; the last step is two
  steps against the points (node i + 1's cost less node i − 1's); a computer's visit costs one
  point (`hero_visit_here` 0x4ACCA0), the human's none; the step's two out flags are a step it
  cannot pay (0x480874: the points 0) and a guard's attack (`guard_attack` 0x481AB2): a firing
  event sets neither (0x4816A5..0x481746), so the walk goes on past it; the reveal tests the
  destination saved before the walk and wakes every hero of the player; after a walk the hero is
  not done (picked again while it has points); a hero picked again while selected keeps the turn's
  buffer (the danger map) and loses its alone flag; no hero on the map clears the selection.
- **Built** (one worker sub-agent on the main session's fixed design, `target/t2j/brief.md`, then
  the main session's review and measurement): `computer/walk.rs` with `walk/path.rs`, `door.rs`,
  `boats.rs` (CPU-WLK-001 to -011: the walk's frame, the path and its cut, the stretch and the step,
  the casts, the Door, the boats and their purchase, the boat marks and their price, the replans in
  mode 5, the reveal, the selection with its kept danger map, the points overlay). One command a
  call: the walk lives in the turn's frame (`Turn::walk`, its phase), `turn::step` resumes it first;
  a move is a `MoveHero` over a stretch from a node to the first place, the entrance the hero visits
  or the path's last (inside a stretch the original takes no decision); casts, the Door and the
  purchases are the engine's `Cast`, `TownCommand::Build`/`BuildBoat` and `AdventureCommand::
  BuildBoat`. The memory keeps the selection, the danger map (sparse) and the walk: **encoding v6**;
  `POLICY_VERSION` **2**. `h3-sim`'s `turn_bound` reasoned anew for walking heroes. Amended:
  CPU-TRN-002, -004, -005, CPU-PLN-001, -002, -003, -006, -008. AI-STUB-2 lifted; AI-STUB-10, -15,
  -20, -22 extended with the walk's dead branches (the Eye value, the Grail's dig, the Hut of the
  Magi, the Castle Gate and Town Portal nodes); new AI-STUB-24 (a stretch onto a tile the player has
  not explored, which ADV-MOV-008 refuses, taken as a step the hero cannot pay; the engine testing a
  flyer's guard at each move's end, the original only at its walk's last step) and AI-STUB-25 (the
  engine's Door takes 300 points, 200 at Expert; the original's computer none), both E08, the
  adventure lane's decisions (its inbox rows 4 and 9, and the flyer's guard told now).
- **Agent decisions (change freely):** the points overlay (the original's own writes of the
  hero's points, 0 and less 1, kept by the turn's frame since no command does them; every read of a
  hero's points by the policy reads it); the danger map kept in the memory, as the original's turn
  buffer; a stretch's end read from the state before the move and its last node (never by applying
  anything); an engine refusal of a cast, a purchase or `Revisit` ends the walk with the points 0 so
  the hero does not plan again for ever; a Door target the engine refuses is walked on to; a
  flyer's place up off an object not visited from above (the search's place, the engine's flight
  only passes it) carries the stretch on, and the walk ends with the points 0 where no engine move
  exists; the node copies keep the tile, the marks and the cost (nothing reads the source or the
  points); Fly and Water Walk cast only at a stretch's first node.
- **Tests:** `walk/tests.rs` 27 by hand (the path's slots, refusals and cut; stretches; payments;
  the visit here; guards; visits; replans keeping and changing the tile; the reveal; the casts and
  the Door; Summon Boat first and not; bought boats in towns with and without a Shipyard and at a
  map Shipyard; the marks and their price; the up-off flights; the encoding both ways; the garrison
  step after a walk); `h3-sim`'s property tests on whole turns (one regression case kept: a flyer's
  up-off place). Coverage 100 % lines and regions of every touched file from its crate's own tests;
  the scoped verify passed through determinism. The release `original_data` run green: 800 games on
  160 maps, 618 039 commands, the longest turn 126 commands, 1 112 s (about 4 minutes before T2j).
- **The speed** (exit criterion 3): `computer-turns-towns-36` 5 783 230 233 to 19 950 888 060 Ir
  (+245 %, re-baselined with its cause): heroes move (6 080 commands, the longest turn 74), a hero
  picked again after its walk plans again (the search loop 73 % inclusive), the walk's replans at
  each place with 100 points or more (23 %); the searches with asks 86 %, the read-ahead 13 %; the
  legality tests of the casts and purchases not visible. About 89 M Ir a turn; the workload's
  release run 1.8 s for 224 turns with the battles and the engine, **about 8 ms a turn, inside
  ADR-0030's 50 ms**: no tuning pass. The battle AI's four batch workloads inside their gate
  (+0.04 % to +0.15 %).

## T2k — trace T-A, days 1 to 3 (2026-12-01, increment 2's close)

- **Whole, on a neutral map** (AI-Q44). A cloud clone; the map-client lane's Wine set staged from
  the PC at the start (58 files, `sync/staged-sums-2026-11-25.txt`); `master`'s engine code was
  already verified by CI, so the setup ran only the light gates. The main session fixed the design
  (`target/e31-t2k/brief.md`, not committed); one worker built the harness and the first diff, a
  second forced the noise (`brief-noise.md`); the VM restarted four times (both workers resumed or
  were checked from their files).
- **The map** `experiments/specs/E31-trace-a.toml` (36 × 36, Normal): Tan's Castle (Village Hall
  only, no Tavern, an empty garrison) and two heroes (Tyris: 20 Pikemen, 10 Archers; Sorsha: 15
  Pikemen, 4 Griffins; level 12), eight piles of fixed amounts, five unguarded mines, two chests,
  the Stables, a Rally Flag and a Temple, no wood or ore anywhere; Red and Blue (the hot seat's
  humans) a Peasant hero each in a rock pocket. A daily event (`computer = true`) drains Tan's
  resources on both sides, so the original's middle and town visit (AI-STUB-3, -4) have nothing to
  do and the engine's human row of starting resources does not matter. Placed heroes with
  experience level up at the game's start (GAM-SET-002), drawing skills: each has eight Expert
  skills (no offer left), and the harness writes the engine's primary skills and spell points into
  the original, with each chest's word; Tan's starting bonus is chosen Gold. The spec format has
  no Mercenary Camp, Marletto Tower or Star Axis.
- **The original's side.** The computer's turn runs without the clock while no human sees its
  heroes, so its memory cannot be polled: `xdd.c` section 12 (`H3AI`) patches nine calls of the
  turn (`ai_player_turn` 0x408BD8, `ai_turn_start` 0x525F01, `ai_hero_turn` 0x525F9F and
  0x526194, `ai_turn_middle` 0x525FCA, `ai_town_visit` 0x526262, `ai_hero_destination` 0x526878
  and the walk's replan 0x430359, `ai_hero_walk` 0x5269D0) and logs the raw records before and
  after; `h3mem.py` decodes raw hero, player and computer records. `H3AINOISE` returns queued
  values at `ai_candidate_score`'s call of `random_between(1, 25)` (0x42FBE9). `h3trace.py run`
  plays the map (the generator seeded 1: unseeded runs part at the first noise-bound search),
  `parse` turns the log into the trace, `diff` compares it with the engine's. Two harness slips
  found and fixed: the hooks read stack arguments after the callee had overwritten them (a crash),
  and a mine with a hero on its entrance read as taken.
- **The engine's side.** `h3 ai trace` (`crates/h3-cli/src/ai/trace.rs`) plays Red and Blue by
  `EndTurn`, Tan by `choose` with its memory's **record** on (`computer/trace.rs`:
  `Memory::record`, `take_record`, `TraceEvent`; the record lives beside the kept plans, its
  equality always true, nothing encoded or hashed; a recorded game's commands, memory, encoding and
  hash equal an unrecorded one's, a test). The score split into `unnoised` and `noised` (CPU-PLN-005
  as before) so the record has the score before the draw and the draw itself.
- **The first diff** (`seed1a` against the engine): one difference not explained by another or by
  the noise, the turn start's **demand**: the original counts the Grail's building (26), which
  `town_buildable_now` 0x5C0F20 keeps (requirement mask 0, in the buildable mask +0x160, never
  built), at `building_cost` 0x5C1080's cost read past the faction's nine rows (the Castle's: the
  Rampart's building 17, the Mystic Pond, 2 of each resource and 2 000 gold), so its rare
  resources' weights were 1 000.0 against the engine's 50.0. The town lane's survey
  (`E09-construction.md` §5) says no path asks those ids' cost: the computer's demand does. The
  Conflux's read falls into `superseded_buildings` 0x6A8BB8's first row, read in the run as [0, 0,
  1, 0, 3, 0, 7] (1 ore, 3 crystal, 7 gold: the Castle's mage guilds' supersede masks). A slip
  (§5.5 #80); the engine's town pack does not carry the original's building ids, so the port
  cannot name the row: **stubbed** (AI-Q45, AI-STUB-26, increment 3).
- **The result** (`--no-grail-cost`, the original's Grail cost zeroed; the noise forced): days 1 to
  3 equal in every row (71, 79, 86 equal and 7, 3, 4 equal with forced noise: every search's
  destination, rate and score, every walk's end, points and visit, the start's records to the bit,
  the end state); 574 draws (270, 136, 168) on each side for the same candidates in the same order.
  Exit criterion (2) met, more strictly than written (every destination, not only those that are
  not noise-bound).
- **Gates:** the scoped verify passed in parts across the restarts (coverage 100 %, determinism,
  `computer-turns-towns-36` +0.05 % in the bench-check); the harness's check (23 steps) twice.
  The original's runs stay uncommitted (ADR-0009).

## T3 — increment 2's checkpoint and increment 3's refinement (2026-12-01, increment 3)

- **The checkpoint** (AI-Q46, the user present): increment 2 accepted as closed, its stubs as they
  stand (AI-STUB-3, -4, -12 and -26 lifted in increment 3; -24 and -25 the adventure lane's
  decisions, E08), the slips ported as read until AI-QUIRK-1 (increment 4).
- **The measurement** (`docs/exe/map.toml`'s sizes of the functions each part ports, at about 2.7
  bytes an instruction): the trades and the plan's run with the formation 3.7 KB (1 360
  instructions), the defence recruits and the join without room 0.5 (180), the build choice 4.4
  (1 620), the hires, the allies' shares and the middle 6.2 (2 310), the town visit 4.4 (1 610),
  the visit's artifacts and the merchants 2.3 (840): about 21 KB, 7 900 instructions, a third of
  increment 2's 26 000. `ai_army_purchase_step` 0x42D420 and the army plans are T2g's; their
  trades' flag is T3a's.
- **What the engine has** (2026-12-01): `TownCommand::Build`, `Recruit`, `Heroes` (the visitor
  and the garrison), `Hire`, `BuySpellBook`, `Market` (E09 increment 6: the Marketplace's and the
  Artifact Merchants' trades, the transfer), `BuyWarMachine`, `BuildBoat`, `University`;
  `Manage::Army`, `Formation`, `Artifact`, `Dismiss`. Missing: a hero's creature upgrade in a
  town and the visit-once buildings (E09 increment 7, refined; T64 to T72), the Grail (increment
  8), the victory conditions (E10 increment 2). Teams and defeated players exist (E10 T3a, T4).
- **The building ids:** the town pack's records list the buildings in their own order (the
  Castle's index 21 the Colossus, the original's 26; its dwellings from index 22, the original's
  30), and every building's `key`, `name` and `slot` are hashed in the town part, so a new field
  moves the part's hash. The user's choice (AI-Q46): a harvested field, built `cross-lane` by the
  ai lane at T3c's start; the town lane (its pack, its increment 7's planned part v11) and the
  battle lane (`h3-harvest`) told in their inboxes.
- **The cut** (AI-Q46): T3a to T3g in the epic file, by dependency (the trades and the purchases
  that every later task pays through; the defence recruits; the build choice; the hires and the
  middle; the visit; its artifacts; trace T-C), about one session each.
- **Also:** the two comments E10 T4 made stale (`computer/plan/danger.rs`, `computer/start.rs`: a
  defeated player's heroes leave the map for the pool); the inbox's absorbed and review-only notes
  moved to `QUEUE-ARCHIVE.md`; `shared/e31-i3` (#1283): a scoped verify runs only its own
  packages' `original_data` examples (the rmg and town lanes' notes: `h3-sim`'s sweep took about an
  hour in every lane's local verify), the README's row, the workload's row in `benches/README.md`,
  ADR-0030's notes on points 4 and 6.
- **The workload repaired:** the scoped verify's bench-check found `computer-turns-towns-36` failing
  on `master` (`Stalled { day: 7 }`): since E10 T4 the town map's games end on day 7 and the
  computer has nothing to play after `GameOver`; the lane-only workload never runs in CI. `h3 ai
  computer` builds its games `.endless()` as `h3-sim`'s example does (E10 decisions 26, 27): 224
  turns and 6 080 commands as at T2j, 20 187 064 388 Ir (+1.18 % on T2j's baseline, the drift of
  the merges since; not re-baselined). `TRAPS.md` says so.

## T3a — the trades, the run's real purchases, the formation, the errands (2026-12-01, increment 3)

- **Whole** (the user chose it over a split into the trades and the purchases, `AskUserQuestion` at
  the start). The main session staged the PC's engine set (`Heroes3.exe`, the four LODs, the
  tables, the maps; no Wine set), read the deciding sites and wrote a fixed brief; one worker
  built it (its report lost to a server restart after its last commit; the main session finished
  from its commits and progress note).
- **The readings.** `market_trade_factor` 0x5ECD20 read whole (main session): f = v(t) / (v(s) ×
  R) in f64, trunc(f + 0.999) for f ≥ 1, else 1 / trunc(1 / f). `ai_market_trades` 0x42AC20,
  `ai_army_plan_run` 0x42D690 and the purchase step's trades (0x42D4AB to 0x42D4CF: every candidate
  not free pays for its whole count before its affordable count) read again by the main session;
  the worker read `ai_trade_balance`, `ai_pay_with_trades`, `ai_trade_affordable_count`,
  `ai_buy_marketplaces`, `ai_army_arrange` and the library's `int_vector_insertion_sort` 0x4353F0.
  Corrections in `docs/exe/map.toml`: the balance's resource below 0 without a cost takes the
  surplus path; the affordable count interpolates only when the next breakpoint is more than one
  above (0x42AAB2); the Marketplaces' wood test reads the balance the affordable count changed.
- **The comparison** (the task's first step): the computer's lot is the human's
  (`MarketParams::resource_lot`) or worse, worse in 98 of the base pack's 420 (pair, count) cells;
  the count of Marketplaces is TWN-MKT-001's. Survey §5.3 row 10; the user (AI-Q47): a faithful
  quirk, the town lane's (its inbox). Meanwhile the policy trades as a human: the original's
  structure at the engine's lot, the lots for the shortage rounded up and those the surplus pays
  truncated, the fewer (exact in integers: the original's 0.99999 never bites on k/T).
- **Built** (`crates/h3-game/src/computer/`): `errand.rs` (CPU-TRN-006: an `Errand`, the turn's
  memory beside the walk, a short batch of `Step`s (ten kinds) computed from one state plus its
  routine's continuation; `choose` resumes it after the other players' level-up test and before an
  open decision, since its own market and hire dialogs are decisions; an army step is asked of
  `legal_management`/`legal_town_management` before it is given, one the engine would refuse ends
  the errand, AI-STUB-28); `trades.rs` (CPU-TRD-001 balance, -002 the affordable count, -003 the
  Marketplaces as `TownCommand::Build` of the town's `marketplace` building, -004 the trades as
  `TownCommand::Market` at the player's first town with one, `MarketAnswer::Trade`s and `Leave`,
  -005 the payment, the turn record's weights recomputed by `start::weights` on the state after
  its trades); `armies/run.rs` (CPU-ARM-006: the plan's two town shapes, the upper bar alone or a
  visitor with the upper bar as spare; the merges and the shed as moves; each purchase the town's
  `Recruit`, the dialog's `Buy` and `Close` when it sells several, with the moves, splits and
  dismissals that realise `Plan::put`; the plan's costs-weighed and trades flags, +0x28);
  `armies/arrange.rs` (CPU-ARM-007: the target order computed at the start, one move a call).
  Memory encoding **v7** (the errand after the walk). No caller before T3b (the defence recruits),
  so `POLICY_VERSION` stays 2 and `computer-turns-towns-36` moved +0.11 %.
- **Findings:** §5.5 #81 (a later offer's trades sell the surplus the chosen offer was counted
  from; the original's treasury goes below 0) and #82 (the formation's 16-bit counts wrap above
  32 767), both exploit-fixes, fixed in every profile; AI-STUB-29: a purchase into a visitor whose
  upper bar has no room, or one left unpaid (#81), is dropped and the run ends (T3e compares the
  first with the human's recruit).
- **Verify** (`--scope ai --with-original-data`): every step but coverage and bench-check passed.
  Coverage's run failed on `h3-map`'s `a_viewer_learns_nothing_it_cannot_see` (a random case
  failing on `master` too, reproduced from its seed on the unchanged crate: the adventure lane's
  inbox); the worker's targeted run of `h3-game` had no miss, CI's full coverage is the record.
  bench-check: `batch-random-encounters-v1` +2.10 % (lane-only; it counts inside
  `BattleBatch::step`, which T3a does not reach): the battle lane's merges since its baseline
  (#1288's fixes, POLICY_VERSION 21), re-baselined naming that cause.

## T3b — the defence recruits, the middle's start, the join without room (2026-12-02, increment 3)

- **Whole, one session** (the user: a couple of small tasks or a bigger one a session; T3b small,
  so taken without a split). A cloud clone; the PC's engine set staged at the start (the four
  LODs, the executables, the DLLs, the sounds, `maps.tar`, `extracted.tar`, the 40 MP3s; no Wine
  set), gone soon after. The main session read the deciding sites and built it itself.
- **The readings** (main session): `ai_town_defence_recruit` 0x428580 read again whole (the
  offers 0x4285E2 to 0x42862E: each of the fourteen indexes with a count above 0, its creature by
  `town_creatures` 0x6747B4, an upgraded index its upgrade alone; the run's arguments 0x428630 to
  0x42867D: the garrison army, morale 3, no spare, the player's resources, trades on, the
  Alliance's flag; +0x28 cleared at 0x428667), `ai_reach_fold_towns` 0x4282B0 (the functor's
  third method after the capture test, per town, inside each enemy's search: a later town and a
  later search are tested on the state the earlier runs made), `ai_turn_middle` 0x428DD0's start
  (the reserve less the day's income, at least 0, 0x428E11 to 0x428E32; both folds, 0x428E44 and
  0x428E59, before the build loop), `ai_join_without_room` 0x52BC60 (the plan with the group free,
  no spare, the current player's resources, trades off, the hero's morale with no arguments, the
  Alliance's flag) and its caller `grant_rewards` at 0x4A09A8 to 0x4A09D4 (the computer tries each
  stack's room, then its join without room, slot by slot). `ai_player_records_init` 0x4340E0
  sets only each record's colour: a new game's records keep the last game's values, a fresh
  process's zeros.
- **Built** (`crates/h3-game/src/computer/`): `defence.rs` (CPU-TWN-006: `Fold`, the enemies'
  searches and the defence fold's place, in the memory; each threatened town's run,
  `Run::new(Site::Upper(town), offers, (alliance, 3), (false, true))`, started as an errand, its
  offers sold by the first standing building whose recruitment sells the index); `start.rs`
  (`reaches`, the searches once for both folds, the recruits changing nothing a search reads;
  `threats` on them; `recorded` on the state the recruits made, `record` the tests'); `turn.rs`
  (`Pass::Start` and `Pass::Middle`: the defence fold, then at the start the whole records and the
  trace's start, in the middle the threats, the flag and the second pass; the middle's start
  lowering the reserve by the day's income; the record until the start's fold ends is the last
  turn's, an empty memory's the original's zeros with the rate's row 1: the runs' trades read and
  write it as the original's record); `armies/join.rs` (CPU-ARM-008: `Join`, an errand answering
  the open army dialog: per group stack in slot order the add when the army takes it, else the
  plan's merges as moves and its put as the group's stack moved onto the slot, a swap leaving a
  displaced stack in the group; then the dialog's close; `turn::join` before the default answer,
  not for a mine's Leave Guards); `errand.rs` (the routine `Join`, the bar `Group`, the step
  `CloseDialog`); `towns.rs` (`morale`, `wears_alliance` as free functions), `armies.rs`
  (`joined`). `POLICY_VERSION` 3, memory encoding v8. `h3_sim::computer::turn_bound` counts the
  folds' runs and the joins' moves.
- **Stubs:** AI-STUB-12 lifted; AI-STUB-3 narrowed to the middle's rest (the build loop, the hire,
  the weights, the shares); AI-STUB-30 new: the engine joins a reward's stacks with room before
  the dialog, the original tries each stack's room and join in turn (the adventure lane's, the
  giving being shared).
- **Bench** (`computer-turns-towns-36`, lane-only): `master` 19 975 088 930 Ir (+0.12 % on its
  baseline), the branch 13 001 312 938 (−34.9 %), same shape: the defence recruits change the
  games (5 364 commands for 6 080, 410 battle commands for 185), so fewer heroes plan
  (`Planner::destination` 18.8 G to 11.6 G); the folds' own searches, the middle's new, 0.27 G to
  0.47 G (`start::reaches` 3.6 %). Re-baselined naming that cause.

## T3c — the build choice (2026-12-02, increment 3)

- **Whole, one session**: the main session proposed a split at the values/choice seam (T3c1 the
  excluded creatures, values and score; T3c2 the choice, purchase and wiring); the user took it
  whole. A cloud clone; the PC's engine set staged at the start (the executable, the four LODs,
  `maps.tar`, `extracted.tar`; no Wine set), gone soon after. The main session read and built it.
- **The readings** (main session, `scripts/exe.py`): `ai_town_build_choice` 0x42AE00 whole (the
  per-town arrays: values i32[44], costs i32[44 × 7], scores i32[44], zeroed per town; the switch
  0x42AF23 and the faction switch 0x42B05B; the chain 0x42B203 to 0x42B2C4: pending and processed
  masks, the scan restarting at 0 after each addition, any building not allowed drops the chain;
  the costs of every chain building added to the value's creature costs; `ai_build_score`, a
  negative score skipped; the best by a strict comparison over the buildable-now set, computed
  before the town's mark is tested; the purchase: `building_cost_copy`, `ai_pay_with_trades` for
  one, the mark again, 10 to 15 `current_player_can_pay_building`, else the reserve plus the cost
  at most the stock per resource, `town_buy`, `ai_resource_weights`), `ai_build_excluded_creatures`
  0x429D50 whole (the net, the handicap's two sums, the flags over 145 creatures with stride
  0x74), `ai_build_score` 0x42A150, the six values, `town_horde_record` 0x5C1230 and
  `horde_table_init`'s records (the upgrade's record holds the upgraded creature and the base's
  growth). The three §3.1 slips (#22 to #24) re-read at their addresses before being ported.
- **Built** (`crates/h3-game/src/computer/build.rs`): `excluded` (CPU-TWN-007), `value` with
  `castle_value`, `hall_value`, `silo_value`, `horde_value`, `dwelling_value`, `upgrade_value`,
  `special_value` (CPU-TWN-008; a `Site` of the town's reads), `score` with its `Purse`
  (CPU-TWN-009), `choice` with `chain` and `by_original`, and the errand `Builds` (phases choose,
  pay, buy, weigh; CPU-TWN-010) started by `turn::fold` after the middle's threat fold; `buys`
  maps a horde the hall offers as its upgraded horde to that building (`check_build`'s
  `OfferedAs`, the same ever-built set). `buildable_now` (moved from `start.rs`) is the original's
  set: it holds the Grail's building and the OfferedAs horde, which the hall's offer lacks;
  `cost_of` gives the Grail's slip cost (the next faction's 17, past the last row 0, 0, 1, 0, 3,
  0, 7), which the demand reads now (AI-STUB-26 lifted). `marks`/`marked` (CPU-TWN-011): the
  turn's end keeps the towns built in today below Hard for a team without a human, the next
  day's turn reads them as built in; `errand::Ctx::kept` carries them to the trades'
  Marketplaces. `start::reweigh` shared with the payment. `Memory`: `Turn::marks` (today's and
  the next day's), the errand routine 4; encoding v9; `POLICY_VERSION` 4. `h3_sim::computer::
  turn_bound` counts a build and its payment per town.
- **Agent's decisions** (change freely): a building without an original id is not the
  computer's (no value, a chain through it dropped); a dwelling upgrade of a level without an
  upgrade is worth 0, a horde id without a horde role −1; a zero worth (a free chain) scores 0
  where the original divides by 0; the two-day mark is read at the policy's `EndTurn` (the
  original sets it per build and counts down at the new day: a town captured that day, or the
  conditions changing overnight, differ); the purchase's hook trades nothing (the tests leave the
  cost payable), so it is not written.
- **Stubs:** AI-STUB-26 lifted; AI-STUB-3 narrowed (the hires, the weights, the shares); AI-STUB-31
  new (the victory condition's values, E10).
- **Tests** (`build/tests.rs`, 20): a fixture with original ids on the town fixtures, the weights
  [1, 250] exactly (a record's means equal to its demand); every value, the score's lack and wrap,
  the chain, the buildable-now set, the choice over towns, ties, marks, threats and a forbidden
  requirement, the builds' errand with and without trades, the purchase's tests, the memory's
  phases and refusals, the Grail's cost, the middle's builds in a turn and the kept marks. The
  existing memory tests' offsets moved by the marks' eight bytes; h3-sim's garrison test reads the
  hero moves only (the middle builds now). Coverage 100 % of the touched computer files.
- **Bench** (`computer-turns-towns-36`, lane-only): `master` 12 999 859 566 Ir (−0.01 % on its
  baseline), the branch 17 970 048 388 (+38.2 %), same shape: the middle's builds change the
  games (7 250 commands for 5 364, the longest turn 81 for 74), so the heroes plan more
  (`Planner::destination` 11.6 G to 16.2 G, 90 % of the count in both); the builds' own code
  about 0.32 G, 1.4 M Ir a turn (`town_offer` 0.5 %, the rest below 0.2 % each). The release run
  1.42 s for 224 turns, about 6.3 ms a turn. Re-baselined naming that cause.
- **Verify:** the scoped verify (without the original data: its debug sweep takes hours) passed
  every step but coverage, which stopped on `h3-map`'s known failing view property on `master`
  (a new seed added to the adventure lane's inbox note; `h3-map` does not reach the computer);
  the touched computer files at 100 % lines and regions by `cargo llvm-cov`. The original-data
  sweep by hand in release (`h3-sim`'s example `original_data`): 800 games of the 160 shipped maps,
  difficulties 0 to 4, 28 350 turns, 642 251 commands (T3b's 618 441), the longest turn 122, no
  refusal, stall or turn past its bound.

## T3d — the hires, the gifts to the allies, the middle whole (2026-12-02, increment 3)

- **Whole, one session** (AI-Q48): the main session proposed a split at the hires (T3d1) and the
  shares with the middle (T3d2); the user took it whole, then approved two small public reads
  `cross-lane`. A cloud clone; the PC's engine set staged at the start (the executable, the four
  LODs, `maps.tar`, `extracted.tar`; no Wine set). T3c had merged (#1326) before the session. The
  setup's full baseline was stopped in its coverage step (11 GB of disk left); CI's run on
  `master` is the record. The main session read and built it.
- **The readings** (main session, `scripts/exe.py`): `ai_hero_hire_choice` 0x431360 whole (the
  tests over the player's +0x1, +0xB4, the game's +0x1F6D8 and the living computers' +0x1F636;
  each offer's 64 backpack entries from +0x1D4, then its 19 positions from +0x12D, each
  `ai_artifact_value_to_hero` with the subtype −1, at least 10; the comparison 0x43174B to
  0x4317B8; slip #25 at 0x431745 re-read), `ai_hero_hire` 0x431800 whole (the worth: the worn
  ones through `ai_artifact_value_to_player` 0x433AA0, which gives 0 for −1; the army's cost at
  the player's +0x128 copy of the weights, (cost × weight) × count + V, truncated per resource; the
  bar with +0x158; the towns' loop and the purchase), `ai_town_hero_prospects` 0x431BD0 whole
  (the saves and restores, the plan's calls, `ai_hero_candidates` with (0x7FFF, 1, 0, 0), the
  tally with the guards' node keys and reached flags, the heroes' loop by the player's list), the
  10 000 cost at 0x42F129, the search's none at the start (0x56B8CA: column, row and level all
  ones), `town_visitor_to_garrison` 0x4B9FC0 (a garrison hero leaves the player's list),
  `ai_ally_resource_share` 0x429110's shares and transfers (to 0x429380; the messages not read
  again) and `ai_turn_middle` 0x428DD0's tail (the hire, the weights, the Marketplace's bit, the
  two allies' loops, the debug box).
- **Found:** the prospects' guard test (0x431F11, again at 0x4320F5) shifts the guard's column into
  a word's top ten bits and takes 0x3FC0 or more (a column of 255 to 511) as none, so the
  search's none (column 0x3FF) passes as the tile (−1, −1, −1): a candidate whose key is below 0
  without a guard (a guarded teleporter's exit, a Castle Gate) reads and clears a reached flag and
  raises a key before the pathfinder's nodes. §5.5 #83, an exploit-fix: AI-QUIRK-5 (such a
  candidate counts whole, such a hero adds no guard's key).
- **Built** (`crates/h3-game/src/computer/`): `hire.rs` (CPU-TWN-012: `choice`, the limits and
  the offers' worth, slip #25 ported as read; CPU-TWN-013: `hire_of`, the worth, the bar and the
  towns' scores with the Tavern's weighted cost, the errand `Hire`, its Tavern's build and its
  hire after the gold's test; CPU-TWN-014: `prospects` on the policy's copies, `tally`),
  `shares.rs` (CPU-TWN-015: `given`, the shares and a computer ally's need from its fresh weights;
  `Shares`, the allies computers first, one market window at the first town with a Marketplace,
  the transfers, the leave), `turn.rs` (`Pass::Hire` after the builds' errand, `Pass::Shares`: the
  weights, the flag again, the second pass, the gifts; `begin` starts an errand), `errand.rs`
  (routines 5 and 6, steps 11 the hire and 12 the transfer), `memory.rs` (passes 5 and 6;
  encoding v10), `armies.rs` (`Plan::prospect`: the exchange, the formation, the run on copies;
  `Army::to_stacks`), `towns.rs` (`recruits`, shared with the own town's value; `Asked::treasury`
  reads the prospects' overlay), `artifacts.rs` (`Valued::paying`), `skills.rs`
  (`university_value` takes the treasury its gold test reads), `plan.rs` and `plan/reach.rs` (the
  planner's `fixed_cost`, `placed_search`), `trades.rs` (`market_town`). `POLICY_VERSION` 5.
  `h3_sim::computer::turn_bound` adds the hire (the Tavern, the hire and a hired hero's walk at
  4 000 points and 1 000 spell points) and the gifts.
- **`cross-lane`** (AI-Q48): `GameState::away_hero` in the town lane's `town/pool.rs` (a tavern
  hero's army, formation, tactics, points and day's maximum); `AdventureState::computer_search_as`
  in `h3-adventure`'s `search.rs` (the search of a hero the caller gives; `computer_search`
  delegates to it; `search/tests.rs`' three `prepare` calls follow). Both lanes told in their
  inboxes.
- **Agent's decisions** (change freely): the prospects' recruits are not overlaid (the hire's town
  is the hero's own tile, never a candidate), the treasury is (the values read it through
  `Asked::treasury`, the University's gold test too); the offer's points are its away record's
  (TWN-TAV-005, set at its owner's turn start); the formation in the prospects keeps whole counts
  (AI-QUIRK-3's fix); a computer ally's record is not written (its need is computed fresh; the
  original writes it, and the ally's next turn start computes it anew); the gifts share one
  market window (the original moves the resources without one).
- **Stubs:** AI-STUB-3 lifted.
- **Tests** (`hire/tests.rs`, 9; `shares/tests.rs`, 3): the limits by difficulty and the living
  computers' heroes; the offers by worth (a carried and a worn artifact) and primary sum, the
  missing offers; the bar, the towns' scores (a visitor, a missing Tavern, a kept mark, two
  towns); the errand's Tavern and hire and the gold's test after the Tavern; the tally on
  synthetic nodes (every guard case, AI-QUIRK-5's); the prospects against the planner's own
  candidates and the treasury's overlay; the prospect army (the forced swap, one creature left in
  the shown army, the purchase); the middle's hire after its builds in a turn; the gifts' shares
  (the keeps, the least, five times the ally's stock, a computer ally's need), their order and one
  window applied; the memory's hire and gifts and their refusals. The existing memory tests'
  version and tag refusals moved; the University's tests call `university_tested`. Coverage 100 %
  of `hire.rs`, `shares.rs`, `turn.rs` and the touched computer files by `cargo llvm-cov`
  (`plan/reach.rs`' remaining regions are `number_of`'s instantiations, unchanged).
- **Bench** (`computer-turns-towns-36`, lane-only): `master` 17 940 241 024 Ir (−0.17 % on its
  baseline), the branch 33 811 595 119 (+88.5 %), same shape: the middle's hires change the games
  (12 390 commands for 7 250, 1 375 battle commands for 301, the longest turn 109 for 81), so more
  heroes plan (`Planner::destination` 16.2 G to 27.9 G, 82 % of the count); the hire's own code
  1.82 G (`hire::choice` 5.4 %: a whole-map search from each town with a Tavern on a hire's day,
  about 8 M Ir a turn). The release run 2.73 s for 224 turns, about 12 ms a turn; on the largest
  shipped map (Myth and Legend, eight computers, seven days) 267 ms a turn for `master`'s 105 ms.
  Re-baselined naming that cause. `reach-xl-144` unchanged by `computer_search_as` (−0.00 % both).
- **The original-data sweep** by hand in release (`h3-sim`'s example `original_data`, on the code
  before `master`'s E10 T10a2a merged in): 800 games of the 160 shipped maps, difficulties 0 to 4,
  28 350 turns, 1 215 717 commands (T3c's 642 251; 23 744 battle commands), the longest turn 135,
  no refusal, stall or turn past its bound.
- **Verify:** the scoped verify after `master` (E10 T10a2a) merged in: every step passes (coverage
  2 470 s, determinism, the benches: `computer-turns-towns-36` −0.00 % on the new baseline, the
  adventure workloads within 2 %) but `check-lane`, which passes with `--cross-lane` (AI-Q48). A
  `cargo xtask` call during the run replaced the binary its determinism step starts: the last four
  steps were run again with `--only`.


## T3e — the town visit (2026-12-03, increment 3)

- **Whole, one session**: the main session proposed a split at the army (the frame, the
  triggers, the exchange, the recruits and the dwelling) and the buys (the guild, the book, the war
  machines, the University); the user took it whole. A cloud clone; the PC's engine set staged at
  the start (the executable, the four LODs, `maps.tar`, `extracted.tar`; no Wine set). T3d had
  merged (#1333) before the session. The setup's full baseline duplicated CI's run on `master`'s
  head and was stopped; the VM restarted once (files kept, nothing running lost). The main
  session read and built it.
- **The readings** (main session, `scripts/exe.py`): `ai_town_visit` 0x5253D0 whole (the six
  steps; the University's step reached from both the own and the other paths; step 6's
  `town_visit_buildings` for the garrison hero, then the town's visitor +0x10, the inline −1 test
  dead), `ai_hero_turn` 0x5261F0's start (`town_at_entrance` at every call, so every pick of a hero
  on an entrance visits), `ai_town_visit_recruit` 0x42BA60 whole (the plan's +0x28 set by the init
  and cleared before the first run; the advantage's word; `hero_morale` read again for the run and
  the dwellings; the Easy test over the current player's team; the dwellings 30 to 36, the creature
  +0x44 growth, the resources less the cost with any negative refusing; the build and the cost
  taken directly; the counts listed again for the second run; the Alliance flag stored as a byte,
  so the dword pushed with the town pointer's upper bytes reads right, checked in 0x42D690 and
  0x42D780), `ai_town_guild_buy` 0x42BEB0 whole (the payment before the mark's second test;
  `town_can_buy` reads the mark), `ai_buy_war_machine` 0x525CA0 whole (its value test is for 0:
  the survey's "above 0" corrected; `town_buy` with its computer hook's payment), `ai_university`
  0x524ED0 whole (the skill count tested once, before the loop; the best at least 0, the last on
  ties) and `hero_learn_secondary_skill` 0x4E22D0's summary (a ninth refused silently).
- **Found:** §5.5 #84 (state): the University's loop pays 2 000 gold for a ninth skill the hero
  cannot learn, until the gold falls below 2 000; the human's University refuses the purchase, so
  the port leaves (CPU-TWN-021). AI-Q49 asks the user at increment 3's checkpoint.
- **Found by the sweep:** a walk's visit-here loop (T2j's code, reached because the visits change
  the games): on Buried Treasure at difficulty 3, seed 4, hero 6 gives `Revisit` about 990 times
  on day 7, a point each (the longest turn 1 027 commands, within its bound). Left for the lane's
  inbox (before increment 5).
- **Built** (`crates/h3-game/src/computer/`): `visit.rs` (CPU-TWN-016: `Visit`, its stages in the
  original's order, the stubs; CPU-TWN-017: the recruits' runs and `dwelling`; CPU-TWN-018:
  `guild`; CPU-TWN-019: `book`; CPU-TWN-020: `Visit::smith` and the machine after a smith's
  build; CPU-TWN-021: `university`, `learned`; the opening last), `armies/exchange.rs` (CPU-ARM-009:
  `Exchange`, the merges and the shed as moves, each transfer by `transfer_steps`, the armies read
  again from the game each call), `armies.rs` (`Plan::transfer`, the exchange step's move made
  visible; `Plan::unweighed`), `turn.rs` (the visit at each pick on an own entrance, `Turn::visit`
  keeping the hero whose turn goes on; the walk's `Resumed::Visit` starting it; `visit`), `walk.rs`
  (`Phase::Visited`, `Resumed::Visit`: a stretch ending at an object that is the hero's own town's
  entrance visits before the step's bookkeeping), `errand.rs` (routine 7, steps 13 to 18: the
  book, the machine, the University, its purchase and leaving, the opening), `memory.rs` (the visit
  continuation after the hero sent out; encoding v11; `Reader`'s bytes visible to the routines'
  tests), `mod.rs` (`POLICY_VERSION` 6). `h3_sim::computer::turn_bound` counts each hero's visits
  (twice its points and two, `VISIT` commands each).
- **Agent's decisions** (change freely): step 6 is the human's opening at every visit (at a walk's
  entry the engine visited the buildings at the step already, so it changes nothing there; at a
  turn's start it gives what the original's step 6 gives, and teaches the garrison hero too); the
  visit's points are read once at its start (nothing in it spends them while the victory hold is
  stubbed); the exchange's transfer lands in the hero's first free slot before a displaced stack
  leaves (the engine refuses a hero's last stack leaving it), the original moves both at once; the
  University opens only when its first purchase would take a skill, and buys only what the engine
  lists (§5.5 #84); the war machines are read from the smiths' records (the original's 16 and 22
  with a `war_machine`), which for the shipped data are the original's table and the Stronghold's
  Ballista.
- **Stubs:** AI-STUB-4 lifted; AI-STUB-32 (the Grail at the visit, E09), AI-STUB-33 (the victory
  town's hold, E10), AI-STUB-34 (the upgrades and the building a hero visits once, E09 increment
  7), AI-STUB-35 (the Artifact Merchants and the artifact exchange, T3f). AI-STUB-29's reason: the
  purchase into a visitor with a full upper bar is dropped since T3e, its caller.
- **Tests** (`visit/tests.rs`, 5; `armies/exchange/tests.rs`, 3; one new walk test): the whole
  visit's commands worked by hand from the reading (the lone stack's swap, the split of all but one,
  the formation, the run, the gogs' dwelling and the second run, the book, the University's skill
  and leaving, the opening); the dwelling's mark, cost and Easy tests; the guild's levels, its
  payment with trades, the Wisdom limit and a higher guild elsewhere; the war machines with and
  without their smith, carried, on Easy, the smith unaffordable; each visit's errand encoded and
  every prefix refused after each call; the exchanges against `Plan::exchange_value` on copies,
  slot for slot; a walk's entry visiting before the bookkeeping; the frame's and the memory's tests
  follow the visit (the frame's tests with a hero on T0's entrance now see its formation and
  opening). Coverage of the touched files 100 % from `h3-game`'s own tests (`cargo llvm-cov`).
- **The original-data sweep** in release (`h3-sim`'s example `original_data`, on the branch before
  `master`'s E10 T10a2b merged in), in ten shards of 16 maps after a VM restart killed the whole
  run: 800 games of the 160 shipped maps, difficulties 0 to 4, the five month maps to day 28:
  28 350 turns, 1 192 413 commands (T3d's 1 215 717), 151 521 battle commands (23 744: the
  visits' recruits make the armies fight more), the longest turn 1 027 (the visit-here loop
  above; else 128), no refusal, stall or turn past its bound.
- **The workload** `computer-turns-towns-36` in release: 1.41 s for 224 turns (T3d's 2.73 s),
  7 524 commands (12 390), 252 battle commands (1 375), the longest turn 147 (109). Callgrind
  33 811 595 119 to 20 839 299 653 Ir (−38.4 %): the games changed (fewer heroes walk and plan);
  re-baselined naming that cause.
- **Verify:** the scoped verify was not run (the VM restarted twice in the session, killing long
  jobs); by hand on the merged branch: `h3-game`'s and `h3-sim`'s tests, clippy with `-D
  warnings` on both, coverage of the touched files 100 % (`cargo llvm-cov -p h3-game`),
  `check-rules`, `check-stubs`, `check-docs`, `check-exe-map`, `check-lane` (`ai` only). CI's full
  verify on the pull request is the record.



## T3f — the visit's artifacts and the Artifact Merchants (2026-12-03, increment 3)

- **Whole, one session** (AI-Q50): the main session proposed T3f1 (the equipped value, the
  one-hero arrangement, the merchants) and T3f2 (the two heroes' exchange); the user took it whole.
  The exchange's engine admission, first approved on a wrong premise (that the human's town screen
  trades artifacts between its two heroes), was asked again once the premise proved wrong: the
  user made the visit's exchange an asymmetry row for the town lane, stubbed (AI-STUB-36). A cloud
  clone; the PC's engine set staged at the start (the executable, the four LODs, `maps.tar`,
  `extracted.tar`; no Wine set); the PC's repo was 40 commits behind GitHub (T3e merged, #1339).
  The setup's baseline duplicated CI's run on `master` and was stopped in its coverage step (the
  disk at 6 GB). The main session read and built it.
- **The readings** (`scripts/exe.py`): `ai_hero_equipped_value` 0x433C60 whole again (the stacks
  in slot order, the sum truncated at each; the luck's factor stored as a double, the morale's kept
  on the FPU; the sum stored as a float for the factor; the masks 0xF8000 and 0x100000; the 19
  worn values, dl 1 and 1), `army_stack_morale` 0x44B100 and `army_stack_luck` 0x44B3C0 whole for
  the first time (the special grounds 2 to 5, the elementals' exception, the Minotaurs' and the
  Halfling's least, the Spirit of Oppression, the clamp), `stack_base_luck` 0x44B2D0 whole and
  `stack_base_morale` 0x44AE60's middle (the hero's morale, the Alliance's towns; map.toml),
  `ai_hero_shed_artifacts` 0x433BB0, `ai_artifact_offer` 0x433E20 (the giver's part read, not
  ported), `ai_heroes_artifact_exchange` 0x433FE0 (a refused artifact back at the first position
  that takes it), `ai_artifact_received` 0x433B40, `ai_artifact_merchants_visit` 0x5259E0 and
  `ai_buy_stock_artifacts` 0x524400 whole; `ai_town_visit`'s step 4 again (the merchants before the
  exchange, the garrison hero +0xC, the machines after); `hero_equip_artifact`'s −1 (the first of
  positions 0 to 18 that takes it) and the backpack's primitives' summaries.
- **Found:** the town screen trades nothing between its two heroes (the RoE manual's page 54:
  the portraits swap them; `town_garrison_click` modes 7 to 9): the visit's exchange is the
  computer's alone, survey §5.3's eleventh rule (AI-Q50; the town lane's inbox). §5.5 #85
  (exploit-fix): equipping Titan's Thunder on trial gives a book its removal leaves. Read in the
  fixture: the merchants' draw of a class without artifacts falls back to any class (the pool's
  `ANY_CLASS`), so a Major entry can be a relic.
- **Built** (`crates/h3-game/src/computer/`): `equip.rs` (CPU-ART-012: `equipped`, `stack_morale`,
  `stack_luck` by the battle part's least morale and luck, the factor; CPU-ART-013: `received`,
  `Arranger::shed`, `Arranger::offer` without a giver, on a copy of the details, the human's moves
  in the original's order; `walked`: the original's positions 0 to 16), `visit.rs` (CPU-TWN-022:
  `Visit::merchants`, the Tower and the Dungeon, the stock's worth against the weighed cost;
  CPU-TWN-023: `Visit::stock`, `price` as the human pays with the original's choice of resource,
  `nets`, `chosen`; the stages `Merchants`, `Stock`, `Received`; a purchase's `After`; `machines`
  with AI-STUB-36), `errand.rs` (the steps 19, an artifact's move asked of `legal_management`, and
  20, a stock purchase), `armies.rs` (`base_morale` and the raw alignments as functions of an
  army), `artifacts.rs` (`Valued::morale`, `luck`), `towns.rs` (`alliance_worn` but a hero),
  `memory.rs` (v12), `mod.rs` (`POLICY_VERSION` 7).
- **Agent's decisions** (change freely): the arrangement values a copy of the hero's details with a
  new caster record and reads for each value (as the original reads the hero each time); a shed
  war machine stays (the original's backpack refuses it and loses it; never, its value is at least
  0); the merchants' prices are the human's at the trader's count (survey §5.3 row 7, the town
  lane's; T3a's precedent for the trades), the original's choice of resource kept; the purchases
  open the town's market window only for a purchase and leave it after the last; after a build the
  engine refused once the original's tests passed nothing is bought (the original's purchases do
  not test the building).
- **Stubs:** AI-STUB-35 lifted; AI-STUB-36 (the visit's two-hero exchange, the asymmetry, E09);
  AI-STUB-37 (the arrangement after the other gains and a part's combination built at its gain,
  increment 4).
- **Tests** (`equip/tests.rs`, 5; `visit/tests.rs`, 3 more; the errand's and the memory's
  encodings): the stacks' morale and luck rules; the equipped value's numbers against an IEEE double
  model of the reading (morale 1: 10 173; Attack and Defense 4: 12 207; morale 2 and luck 2:
  10 703; the Spirit: 10 346) and its spells and worn values; the walk's positions with a fifth
  position; the shed, the offer into an empty and an occupied position, a full backpack, a machine
  kept, each move applied by the engine; a Tower's purchase in its window, a full backpack, an
  entry too dear, the merchants built when the stock is worth their weighed cost and not when short
  of it or of their cost; the price's resource; the arrangement after a purchase in the visit, each
  move asked of `legal_management` (two of one artifact count once in the hero's morale, so the
  test wears two different ones).
- **The original-data sweep** in release (`h3-sim`'s example `original_data`, two shards of 80
  maps): 800 games of the 160 shipped maps, difficulties 0 to 4, the five month maps to day 28:
  28 350 turns, 1 192 417 commands (T3e's 1 192 413), 151 521 battle commands, the longest turn
  1 027 (T3e's visit-here loop), no refusal, stall or turn past its bound.
- **The workload** `computer-turns-towns-36`: `master` 20 808 268 637 Ir (−0.15 % on T3e's), the
  branch 21 346 954 117 (+2.59 %), same shape: the merchants' purchases change the games (7 588
  commands for 7 524, 914 answers for 870, the longest turn 160 for 147) and the heroes plan more
  (`Planner::destination` 17.66 G to 18.13 G); the new code inlined in `Visit::next` (0.70 G to
  0.74 G). Re-baselined naming that cause; the release run 1.46 s for 224 turns.
- **Verify:** the scoped verify (without the original data: the sweep above by hand) passed every
  step but coverage, whose 16 regions (the price's market read, the arrangement's step through the
  errand, a least luck asked for morale) the next commit covered; coverage run again alone
  (`--only coverage`) passed. The benches inside 2 % (`computer-turns-towns-36` +0.00 % on the
  new baseline). CI's full verify on the pull request is the record.

## T3g — trace T-C, days 1 to 7; the property tests over the towns (2026-12-03, increment 3)

- **Whole, one session** (the user's choice over a proposed split at the first diff). A cloud
  clone; the PC's Wine set staged at the start (the 58 files of `sync/staged-sums-2026-11-25.txt`,
  every SHA-256 equal), the PC's tools gone soon after. The setup's baseline duplicated CI's run on
  `master` and was stopped; Wine and the harness built by `clients/capture/setup.sh`.
- **The map** `experiments/specs/E31-trace-c.toml` (36 × 36, Hard): Tan's Castle (a Tavern, the
  first dwelling) and Tower (a Marketplace, the Artifact Merchants, the first dwelling), empty
  garrisons, Sorsha (level 1, a custom experience of 500, Rampart creatures, no book), piles, a
  sawmill, an ore pit and a gold mine; a day-1 event takes Tan's gold to 1 000 and its wood and
  ore to 3; Red and Blue walled in, each with a Castle (a player without a town loses on day 7,
  which ended the first draft's games). Tuned on the engine's side until the seven days held
  builds, recruits, a hire, a trade, a book and the garrison steps; with two heroes or more gold
  the hires or the trades did not come. No variant bought from the merchants (the stock's nets
  below 0 for this map's heroes, up to 15 000 gold).
- **The harness** (`h3trace.py --trace c`, `TRACES`; `h3 ai trace`): the engine's start record
  prints the tavern offers with their heroes, the guilds' slots and the merchants' stock; `run`
  writes them into the original with Tan's treasury (the original's computer row at Hard and its
  starting bonus: 10 700 gold, the engine's human row 15 000) and writes Tan's offers again before
  each of its turns (the hire of day 5 drew 33 in the original, 108 in the engine). The turn's end
  prints the towns' buildings standing by original id and creatures available, the heroes' kits
  and the offers; the computer's non-move commands become `command` events (`info` rows). The
  middle's trace event carries the record's mean weight (`TraceEvent::Middle { mean }`).
- **The first diff's five harness slips, fixed:** the towns logged in the player's list order
  (+0x40), not the records' (the map's); every original hero wears a Catapult (position 16) and
  its book at 17, the engine's book at 18 and no Catapult (the kits compare the worn ids, the
  Catapult left out); the offers read at Red's day 8 came after the new week's draws (now from
  `turn-end`'s player record); a hero hired in the middle has no start weight (the start's
  experience weights from the first pass only); the original's "start: mean" was the middle's
  read of +0x160, which the day-7 visit's payment with trades had set again (506 against the
  start's 538), now the middle's row on both sides.
- **The result:** days 1 to 7 equal in every row (409 equal, 35 equal with forced noise: 46 + 4,
  47 + 3, 44 + 6, 47 + 5, 69 + 7, 80 + 4, 76 + 6), two original runs (`seed1a`, `seed1b`) agreeing
  event for event; 1 533 draws, all forced (212, 147, 140, 116, 346, 305, 267). The town decisions
  compared: the middle's builds (day 2 the Castle's Town Hall; 3 the Tower's Tavern; 4 its Town
  Hall; 6 the Castle's Marketplace and the Tower's Mage Guild), the visits' recruits (14 Pikemen
  on day 3, 16 Gremlins on day 7) and formations, the hire of day 5 (the second offer, at the
  Castle), the day-7 visit's spell book, its payment of a missing Blacksmith with two lots of gold
  for wood, no machine after, the garrison's entry and swap, the guild's spells learned at the
  opening, the treasury and the mean weight at each middle. **Exit criterion met** for the towns
  this map reaches; not reached: the merchants' purchases, the guild's levels bought at a visit,
  the University, the allies' gifts (no ally).
- **Trace T-A again** (today's engine, the original's Grail cost **not** zeroed): days 1 to 3
  equal in every row (79 + 5, 93 + 1, 89 + 1; 574 draws, 297, 193, 84): the Grail's slip cost
  ported at T3c (AI-STUB-26 lifted) holds against the original.
- **The property tests over the towns** (`h3-sim`'s `computer::tests`): the town maps with every
  town's buildings a random custom set, random garrisons and each player's treasury moved on day 1
  by a random event, every difficulty, days 1 to 7: every command legal, the same on copies, each
  turn within its bound (24 cases; 400 locally). Its eighth case found a bug, kept as a regression
  case and a test: on the guild map at Easy a Dungeon with the Academy of Battle Scholars, whose
  hero stood in it from the start, built the Harpy Loft in the middle; the build visits the town's
  buildings (TWN-ONC-001), the Academy's 1 000 experience opened a level-up, and the errand's next
  recruit was refused (`DecisionOpen`). **Fixed:** `choose` answers a level-up of its own first,
  before an errand goes on (the original answers it inside the call that gained it; the default
  answer, AI-STUB-6); `POLICY_VERSION` 8; CPU-TRN-001 and -006 amended.
- **Agent's decisions** (change freely): the trace's town comparison is of each day's end state and
  the middle's start (the original's turn cannot be polled between the hooks; the engine's commands
  shown for reading); a hired hero's replacement offer is each side's own draw, written as the
  engine's before the next turn; the kits compare artifacts by id.
- **The original-data sweep** in release (`h3-sim`'s example `original_data`, by hand: the scoped
  verify's debug run was stopped after 70 minutes): 800 games of the 160 shipped maps,
  difficulties 0 to 4, the five month maps to day 28: 28 350 turns, 1 192 515 commands (T3f's
  1 192 417: the level-ups answered inside errands), 151 543 battle commands, the longest turn
  1 027 (T3e's visit-here loop, the inbox), no refusal, stall or turn past its bound; 40 minutes.
- **Verify:** the scoped verify with the original data passed every step but coverage and
  `original-data`: coverage twice lost to the VM's restarts in its step (the touched files at
  100 % from `h3-game`'s own tests, `cargo llvm-cov -p h3-game --lib`), `original-data` its
  examples but `h3-sim`'s (above). The benches inside 2 % (`computer-turns-towns-36` −0.16 %).
  The harness's unit tests (`test_h3trace`, 7). CI's full verify on the pull request is the
  record.

## T4 — increment 4's refinement (2026-12-03, increment 4)

- **The checkpoint** was T3g's (AI-Q51: increment 3 closed). A cloud clone; the PC's Wine set
  staged at the start (the 58 files of `sync/staged-sums-2026-11-25.txt`, all equal) for the
  tasks after this one.
- **The measurement** (`docs/exe/map.toml`'s sizes, about 2.7 bytes an instruction): the yes or
  no and the picks 0.25 KB (95 instructions: `ai_fight_answer` 0x52BD10, `ai_gold_offer_answer`
  0x527F60, `ai_gold_or_experience` 0x527FE0, `ai_magic_school_choice` 0x527CD0), with the game's
  computer branches of the dialogs §3.4 does not name, read at T4a; the purchases, exchanges and
  level-up 1.4 (520); the attacker's split 0.8 (300): about 2.5 KB, 920 instructions, an eighth
  of increment 3's 7 900. Ported already and reused: the object value (T2h), the fight estimate
  (T2c), `army_fill_split`, the plan's creature and dwelling inits and the run (T2g, T3a), the
  exchange (T3e), the stock's buy (T3f), `ai_artifact_value_to_player` (T2f, the retreat facts'
  artifacts), the join without room (T3b), the pathfinder's uses of the fight answer (T2i0).
- **What the engine has** (2026-12-03): the offers (`OfferKind`: the reveal, the pass, the free
  and the gold join, the pursuit, the fight, the gift, the search, the box, the Pyramid, the boat,
  the hire, the dwelling's guards), the choices (the chest, the Arena, the Schools), the
  University, the hire dialog, the map's Tavern and markets (the Black Market's buy, ADV-MKT-006,
  -007), the Altar, the Hill Fort, the meeting, the army dialog and the garrison's exchange
  (`Together`), the level-up; each answered for a computer by `default_answer` today (AI-STUB-6:
  every offer declined), so the walk plans visits whose dialogs it then declines (likely the
  inbox's visit-here loop, checked at T4a). No Seer's Hut (E12's quests): its reward and quest
  prices stay stubbed. A computer's battles are played already by the host's seat
  (`h3_sim::computer::play`: `h3_battle_ai::choose` for an owned side, ADR-0030 point 7); missing
  are a computer hero's `RetreatFacts` (ADV-STUB-9: only `wanted` is set) and its side's
  `leave_question`, which `start_battle` never marks. The quirk registry and the profiles are
  `h3-content`'s and the packs' (`quirk.battle.original_ai_slips`, BAT-QUIRK-25, the model).
- **The slips** (survey §5.5): 49 rows of class `slip`, all ported as read; by area the values 26
  (#3 to #6, #13, #14, #17, #18, #20, #40 to #42, #44, #46 to #50, #52, #67 to #73), the towns and
  the answers 13 (#16, #19, #22 to #26, #28, #30 to #32, #35, #80), the planning and the search 10
  (#1, #2, #34, #56, #58, #74 to #76, #78, #79; the search's in `h3_adventure::search`).
- **The cut** (AI-Q52, the user present): five tasks for the answers, the fights, the slips and
  the trace, the slips' task in three by area at the user's choice of every slip in this
  increment: T4a to T4c, T4d1 to T4d3, T4e (the epic file's table). ADV-STUB-8 and ADV-STUB-9 the
  ai lane's `cross-lane` (the adventure lane told in its inbox); trace T-A's guards one-sided, so
  that the original's quick battle (§3.6 row 1, undecided) and the engine's fought battle agree.

## T4a — the yes or no and the picks (2026-12-03, increment 4)

- **Whole** (the user over a proposed split of the read answers from the five unread dialogs).
  Read first, `Heroes3.exe`: the fight answer's call sites (the visit's tile: `ai_hero_step`
  0x42FC50 hands `hero_visit_here` 0x4ACCA0 the step's tile, 0x42FE6D; `visit_object`'s switch
  reads the class from that tile, so a hero on an entrance is valued with the object under it),
  `ai_gold_or_experience` 0x527FE0 and its three callers (the chest 0x4A64E9, the Tree 0x4A687E
  and 0x4A693B), `ai_gold_offer_answer` 0x527F60 with `monster_join_for_gold` 0x4A72C8,
  `ai_magic_school_choice` 0x527CD0, the Arena's branch (0x49E884: the lower of the base Attack and
  Defense bytes, signed, held to 0 to 99, Attack on a tie), the School of War's (0x4A7B90), and
  `visit_object`'s cases for the Cartographer (13: a computer returns at once), the border guard
  (9: passed without the question), the Shipyard (87: the owner only), the Tree (102), the
  Warrior's Tomb (108: searched unless its team visited or the backpack is full) and the Altar (2:
  nothing). The survey's §3.4 has a paragraph on these branches.
- **Built** (`computer/answer.rs`, CPU-ANS-001 to -005): `choose` asks `answer::answer` after the
  join without room for an open offer or choice, with the memory's turn of the day; the visited
  tile found from the offer's type and anchor (the hero's tile, else the eight around it);
  `objects::visit_answer` (the value beneath a hero on the tile), `objects::gold_or_experience`,
  `objects::gold_offer`; a hire offer left to the default (T4b). `POLICY_VERSION` 9; AI-STUB-6
  narrowed to T4b's dialogs; the memory's `record_of`. Tests `answer/tests.rs` (six), coverage of
  the touched files at 100 % from `h3-game`'s own tests (776 passed).
- **The visit-here loop** (the inbox, T3e's sweep: `Buried Treasure.h3m`, difficulty 3, seed 4,
  1 027 commands in a turn): not the declined offers (unchanged with the answers) but a meeting:
  blue's hero 6 stands on a Subterranean Gate whose exit holds its hero 1; each `Revisit` opens
  their meeting, the default closes it with no exchange, the own hero's value stays and the
  planning picks it again, one point a visit. T4b's `ai_meeting` 0x525DC0 exchanges there.
- **The workload** `computer-turns-towns-36`: 25 185 970 793 Ir (−0.69 % on the baseline): its
  games are `master`'s (9 125 commands, 1 406 answers; the town map holds none of the answers'
  objects); not re-baselined.
- **The original-data sweep** in release (`h3-sim`'s example `original_data`, two shards of 80
  maps): 800 games of the 160 shipped maps, difficulties 0 to 4, the five month maps to day 28:
  28 350 turns, 1 223 905 commands (T3g's 1 192 515), 192 342 answers, 166 334 battle commands
  (151 543), no refusal, stall or turn past its bound; the longest turn 3 052 commands (T3e's
  1 027): `Dead and Buried.h3m` at difficulty 4 (seed 5) on day 18, red's hero 11 on a
  Subterranean Gate whose exit holds its hero 4, the same meeting loop (the game reaches it now
  that the answers change its course: 35 167 commands for `master`'s 3 175); T4b's.

## T4b — the purchases, the exchanges, the level-up (2026-12-03, increment 4)

- **Whole** (the user, over a proposed split of the purchases from the exchanges and the
  level-up). Read first, `Heroes3.exe`, whole: `ai_dwelling_visit` 0x527B00 and
  `ai_refugee_camp_hire` 0x527E10 (the plan's init, `hero_morale` with 0, 0, 1, the run with no
  spare, the resources +0x9C, trades on, the Alliance's flag), `ai_war_machine_factory_visit`
  0x524FC0 (the value with a candidate's cost of 0, so no price weighed; the order of the
  artifacts 4, 6, 5: the Ballista, the First Aid Tent, the Ammo Cart, which the address map and
  the survey had named the wrong way round, corrected), `ai_hill_fort_visit` 0x527BB0,
  `ai_black_market_visit` 0x5243F0 (row 5), `ai_garrison_visit` 0x524370, `ai_meeting` 0x525DC0
  (`cmp ax, bx`: the other's sum against the visitor's, the larger takes), `ai_level_up_choice`
  0x52BBD0, and again `ai_heroes_artifact_exchange` 0x433FE0 with the giver's part of
  `ai_artifact_offer` 0x433E20 and `hero_equip_artifact` 0x4E2A00's position −1 (the first of 0
  to 18 that places it).
- **Built** (`computer/shop.rs`, CPU-ANS-006 to -009): the hire question accepted when the routine
  buys something (the plan's first purchase at its own dwelling or a camp, a machine of value above
  0), declined at an ally's dwelling; the hire dialog's next purchase computed anew each call
  (`Plan::next_purchase`, the run without the trades: `AI-STUB-38`; a dwelling's free level not
  sold in the dialog); the Hill Fort's first affordable upgrade by slot; the Black Market's best
  net (T3f's stock purchase generalised: `visit::Buyer`, `visit::chosen`), then the window left
  and the arrangement (`shop::Arrange`, an errand); the map University (`visit::learned_of`, the
  Conflux's pick on the visit's skills); the Trading Post, the Freelancer's Guild, the Altar and the
  map Tavern left at once. `computer/meeting.rs` (CPU-ANS-010): the meeting's and the map
  garrison's exchange as an errand (the exchange of T3e generalised to a side: a town, a hero, a
  map garrison; `Bar::MapGarrison`), the formation, the artifacts both ways
  (`equip::exchanged`, CPU-ART-014), the close; an ally's hero left (`AI-STUB-39`). The level-up
  (`skills::level_up_choice`, CPU-SKL-004) on the hero with its primary raised and the memory's
  last record (`Memory::last_record`), the hero on the map or garrisoned. `choose`: the level-up,
  the errand, then for a decision the join, the meeting, the offers and choices, the shop, the
  default. `POLICY_VERSION` 10, memory encoding v13.
- **ADV-STUB-8 `cross-lane`, narrowed, not lifted**: `default_answer`'s level-up reads the hero's
  army counted (`h3_heroes::counted_worth`); the flag-set path's other reads (the values per unit,
  the gold weight, the schools) stay the flag-clear path's (for a human's hero the original reads
  `hero_reset`'s defaults and the start-up record's zeros, unread). The adventure lane's inbox.
- **Agent's calls (change freely):** the purchases stateless, one command a call (nothing a
  routine skips becomes worth buying later in the visit); the free level read as the core level 1
  (the plan's) and excluded from the dialog's offers; the Black Market's arrangement only after
  the window is left, as the original's after its loop; the garrison's campaign test dropped (no
  campaigns); a garrison hero's level-up chosen with its garrison record as `HeroOnMap`.
- **The meeting loop** (the inbox's, T3e and T4a): gone. `Buried Treasure.h3m` at difficulty 3,
  seed 4, to day 7: the longest turn 42 commands (1 027 before); `Dead and Buried.h3m` at
  difficulty 4, seed 5, to day 28: 42.
- **The original-data sweep** in release (`h3-sim`'s example `original_data`, two shards of 80
  maps): 800 games of the 160 shipped maps, difficulties 0 to 4, the five month maps to day 28:
  28 350 turns, 1 180 003 commands (T4a's 1 223 905), 61 380 answers (192 342: the meeting loop's
  closes gone), 261 422 battle commands (166 334: the purchases' armies fight more), no refusal,
  stall or turn past its bound; the longest turn 157 commands (T4a's 3 052). Its first run found
  one refusal, `The Gauntlet.h3m` at difficulty 4 on day 25: a dwelling's purchase into a slot
  the plan's copy freed by merging the hero's stacks of one creature, which the unmerged army does
  not have (`HireError::NoRoom`); the dialog's purchase is now checked against the engine's hire
  range (`AI-STUB-38`), tested, and the map and its shard played again.
- **The workload** `computer-turns-towns-36`: 25 505 994 524 Ir (+0.57 % on the baseline; the
  level-ups and meetings of its games the policy's now), not re-baselined; the other scoped
  workloads within their gates.
- **Verify** (scoped, without the original-data step: `h3-sim`'s example is the sweep above, run
  by hand in release): every step passed but `check-lane` (`cross-lane` by design: `check-lane
  --cross-lane` and `cargo check --workspace --all-targets` passed); the coverage gate's first run
  named the errands' new encodings and a garrison's whole-stack move, then tested (the touched
  files at 100 % from `h3-game`'s tests); the bench step ended in a VM restart and was run alone.
- **Tests** (coverage of the touched files from `h3-game`'s own tests): `shop/tests.rs` (eight:
  a dwelling, a camp and a two-creature dwelling with its free level; the factory with, without a
  gem and on Easy; the Hill Fort's slot order and a stack beyond the treasury; the Black Market's
  purchase, its arrangement errand and a full backpack; the other windows; the map University on
  the town fixture, whose part names the gold; what the purchases leave to the default; the
  arrangement's encoding), `meeting/tests.rs` (four), `equip/tests.rs` (three: a gain equal to the
  loss refused and put back at the first ring, the receiver's 500 gogs taking a ring and the
  backpack's, a full backpack, the swap back to the giver, the Hourglass to the receiver's
  backpack, `worn_back`'s refusal), `armies/tests.rs` (`next_purchase`'s replacement), a garrison
  hero's level-up and the default's counted worth (`computer/tests.rs`), the level-up's raised
  primary (`spells/tests.rs`: Wisdom at SP 4 beats Logistics, at SP 3 not). The object values'
  fixture gained a Trading Post, an Altar, a map Tavern and a dwelling of gogs and imps.

## T4c — the fights: the retreat facts, the leave question, the attacker's split (2026-12-04, increment 4)

- **Whole** (the user, over a proposed split of the facts from the split, AI-Q53). Read first,
  `Heroes3.exe`, whole: `ai_battle_army_split` 0x42DB20 and `ai_army_split_into_free_slots`
  0x42DD70 (the survey's §3.5 confirmed and "The port (E31 T4c)" added), `adventure_battle`'s
  human tests (0x4AD500, 0x4AD51C: the path of a battle with a human side; 0x4AE281: the split
  only for an attacker not human), and `ai_retreat_test` 0x41E570's facts (0x41E626 to 0x41E6E2:
  the hero's owner's towns and the Tavern's bit, the battle's town for a defender; 0x41E739 to
  0x41E81E: the side's player's values, the half cost, the larger, 19 worn and 64 carried).
- **Built: the facts** (`computer/battle.rs`, CPU-ANS-011): `retreat_facts`, the experience, the
  artifacts' worth (`artifacts::value_to_player` on `start::valued`, the turn start's weights and
  heroes' values computed from the state: the record is the memory's, ADR-0030 point 5), the
  Tavern towns of the hero's own owner but the battle's. **ADV-STUB-9 lifted `cross-lane`**
  (GAM-BAT-015): `start_battle` gives each side with a hero whose player is not human the facts
  (`wanted` as before for every side) and the leave question (`BattleSetup.leave_question`).
- **The env** (AI-Q53): `AdventureEnv::step_command` answers each handed automatic Ballista turn
  of a player's side after the step's command (`Automatic { ask_no_more: true }`, at most two a
  step: each side once a battle), so the agents and the encodings are as before;
  `step_journaled` tells a recorder each command applied with the state after it
  (`Replay::record_random`, the adventure lane's `replay.rs`; the server's busy agent,
  `measure.rs`); `step_decoded` unchanged.
- **Built: the split** (`computer/battle.rs`, CPU-ANS-012): `split` (the merges as
  `Army::merge_types`, the enemy values in x87 with the factors' f32 quotient, the shooters'
  parts of 5M, the others' of M with min(F, k), the 16-bit threshold as read, a crashing division
  none: AI-QUIRK-4), `split_off`, `defending` (the side as the move meets it: an enemy human's hero,
  a human's town's upper bar, map garrison or mine; a siege's visitor without the garrison's merge,
  AI-STUB-40) and `before_attack` (the errand: the merges and splits as the human's moves and
  splits, then the formation, `Formation::of`). The walk's stretch whose ending is a visit asks it
  before its move: an errand, the walk at `Phase::Armed` (`Resumed::Errand`, the turn's
  `resumed`), then the move without the split again; an errand that gives nothing lets the walk go
  on at once (the sweep's first run hung inside one `choose` on `Dead and Buried.h3m` at
  difficulty 1, day 8: the frame fell through to the next hero, whose plan replaced the walk;
  fixed, tested). `POLICY_VERSION` 11, memory encoding v14.
- **Agent's calls (change freely):** the facts' record from the state at the battle (not the
  memory's); the facts for the side's player (an ally's visitor's siege: the town owner's values,
  the hero's owner's taverns), as read; the env answers with `ask_no_more` (the side asked no
  more, one answer a battle); the split before the stretch's move rather than at its end (the
  army is the same, the stretch's points unchanged); the defending side read from the state
  (never a command applied on a copy, `TRAPS.md`); the threshold's 16-bit read kept as read, a
  slip of the attacker's split for T4d2 (survey §5.5 #37's attacker half; its defender half the
  battle and adventure lanes' rule).
- **Tests** (coverage of the touched files from `h3-game`'s and `h3-sim`'s own tests):
  `battle/tests.rs` (nine: the facts with and without a Tavern and the battle's town, the worth's
  larger of the value and the half cost at five costs, a battle's facts and questions for one and
  two computer sides; the split's merges and shooters' parts, the factor, the wrapped threshold,
  the others against enemy shooters, k of 0 and A of S or more, no free slot, the crashing
  divisions with AI-QUIRK-4's 5 × 65 536, the free slots used up; the defending side of a hero, a
  garrison, a mine, an abandoned mine, a dwelling, a plain tile, a town's garrison, an empty town,
  a visitor; the errand and a human attacker), `walk/tests.rs` (the armed phase and its encoding;
  a computer turn attacking a human's hero merges its stacks before the move), the expected
  setups of `tests/battles.rs` and `town/tests/siege.rs`; `h3-sim`'s
  `the_env_answers_a_computer_sides_handed_ballista_turn_itself` (red and blue the computer, one
  answer each, the journaled game verifies).
- **The workloads:** `computer-turns-towns-36` 25 634 325 460 Ir (+1.08 % on the baseline;
  `master` 25 505 416 451, +0.51 %: the same games, the same shape, the search's run no longer
  inlined into `computer_search_as`); `random-play-duel-36` 1 297 077 400 (`master` 1 296 479 828,
  +0.05 %; both +1 % on the baseline, `master`'s drift); `random-play-end-duel-36` +0.08 % on the
  baseline. Not re-baselined. The 155 golden adventure replays unchanged (the duel's players are
  human); the bot reports (battle sets) untouched.
- **The original-data sweep** in release (`h3-sim`'s example `original_data`, two shards of 80
  maps): 800 games of the 160 shipped maps, difficulties 0 to 4, the five month maps to day 28:
  28 350 turns, 1 180 923 commands (T4b's 1 180 003), 61 792 answers (61 380), 261 565 battle
  commands (261 422), no refusal, stall or turn past its bound; the longest turn 157 commands
  (T4b's 157). Its first run hung (the empty errand above), found by timing each game.
- **Verify** (scoped, without the original-data step: `h3-sim`'s example is the sweep above, run
  by hand in release): every step passed but `check-lane` (`cross-lane` by design: `check-lane
  --cross-lane` and `cargo check --workspace --all-targets` passed), the bench step's every ai and
  adventure workload within its gate (`siege-towns-36` +1.61 % on its baseline, `master` +1.51 %;
  `computer-turns-towns-36` +1.07 %); its first run found the memory test's version bytes (v14),
  then fixed. After `master`'s T71c merged in, `h3-game`'s tests and the golden adventure replays
  passed again. A stale first verify ran beside the
  second for a while (both wrote one log): kill a verify that failed before starting another.

## T4d1a — AI-QUIRK-1 and the object and skill values' slips (2026-12-04, increment 4)

- **The cut** (the user, AI-Q52's T4d1 being 26 slips and a `shared/` flag): three parts, T4d1a
  the flag and the object and skill values' nine (#3 to #6, #17, #18, #20, #72, #73), T4d1b the
  artifacts' 11, T4d1c the army, town and start values' 6. The fountain's luck `cross-lane` (the
  user's choice over a stub of the known case).
- **The flag** (`shared/e31-t4d1a`, #1403, `cross-lane`): `quirk.computer.original_ai_slips` at
  registry position 80 (`ORIGINAL_COMPUTER_SLIPS`), on in `packs/base`'s `faithful` and
  `h3-harvest`'s profile text (the harvest check equal), off in `strict-fixed`; `packs/synthetic`
  untouched (the battle lane's ten replays too). `base:faithful`'s core hash `0x6b2b44bcc8ee8b09`
  → `0x00de211bfe1ede6e`: the 156 faithful adventure replays re-recorded from their commands, only
  `ruleset_hash` moved (the seven strict-fixed unchanged); `h3-server`'s record test; the bot
  reports' `engine.core`. The adventure, battle and server lanes told.
- **Blind re-read** (Q30): a fresh agent on a copy of `exe.py` and of the map with every summary
  and reference blanked, the eight sites asked neutrally (what each computes), the main session
  comparing with §5.5: all eight agree. New detail: the Fountain's case (0x52894F) returns 0 on
  four of the hero's bonus bits or a cost past the points left, then by the player's tile bit (5 +
  the colour) the change by the fountain's luck (bits 13 to 16, signed) or by one; the Idol's
  (0x528B13) by the day of the week (the seventh one morale and one luck, odd luck, even morale),
  both `ftol` of the bare change; a known school's level is raised without a cap (an Expert one
  valued at 4: unreached, the switch values schools below Expert); the Ballista's `W` wraps too
  (`army × (sum + 40)`, the A × p codes' #52, T4d1b) and `W + s′ = 0` faults (the port's 0); the
  factory visit (0x524FCA) passes a cost of 0, so the price never counts there with the flag.
- **Built** (`h3_game::computer`; `slips(rules)` in `mod.rs` reads the flag): #3 and E23's slip
  12 in the computer's calls of 0x435850 (the `SLIP` constant gone: the change value's flag in
  `objects`, `artifacts`, `equip`); #3's fixed side the Fountain (its mark now in `bonus()`, the
  week's luck where the player knows it, else one) and the Idol (the day's gift, no undead test as
  read), times the strength, reachable and unmarked only; #4 the change capped; #5 the price always
  counted; #17 a new school at Basic; #18 `q s / (q + s)` in 64 bits; #20 the best skills the hero
  may learn (its free slots, with the gold's test 2 000 apiece, only above 0; `bought`, no sort);
  #72 the Cavaliers counted; #73 the Sirens 0 to a hero that holds their mark (the Sirens' mark in
  `bonus()`). #6 stays behind AI-STUB-18 (its note says it joins the flag). `cross-lane`:
  `AdventureState::fortune(index)` (`state/visitables.rs`, `visit_fortune` reads it; the adventure
  lane told). `POLICY_VERSION` 12 (strict-fixed's choices; faithful's as before).
- **Tests:** the computer's fixtures turn the flag on in their `t:faithful` and add `t:fixed`
  (`computer::tests::with_slips`), so the as-read tests stand; each slip's fixed side in
  `objects/tests.rs` (`without_ai_quirk_1_the_object_values_are_their_rules`,
  `ai_quirk_1_the_luck_clamp_and_the_sirens_mark_both_ways`), `artifacts/tests.rs` (slip 12, #18
  both ways), `spells/tests.rs` (#17, #20). The ledger's AI-QUIRK-1 entry, the catalog's CPU-OBJ-002,
  -010, -011, CPU-SKL-002, -003, CPU-ART-003, -009, the survey's §5.5 rows.
- **The workload** `computer-turns-towns-36`: first 25 901 947 353 Ir (+2.13 % on the baseline,
  past the gate; `master` 25 620 849 800, +1.02 %): per function the same shape but the computer's
  search's guard test (`entrance_guarded`) out of its loop (14.2 M calls, +261 M), its fight
  answer inlined into it. `objects::fight_answer` `#[inline(never)]` (a guard's question is rare):
  25 714 411 087 (+1.39 %, `master` +0.37 %); `fights::hero` outlined alone changed nothing. Not
  re-baselined. The other ai and adventure workloads within their gates (`siege-towns-36` +1.59 %).
- **The original-data sweep** in release (`h3-sim`'s `original_data`, two shards of 80 maps):
  800 games, 28 350 turns, 1 180 923 commands, 61 792 answers, 261 565 battle commands, the
  longest turn 157: T4c's numbers exactly (faithful unchanged). The harvest check on #1403.
- **Verify** (scoped, without the original-data step): every step passed but `check-lane`
  (`cross-lane` by design) and, before the fix above, `bench-check`.

## T4d1b — the artifacts' slips (2026-12-04, increment 4)

- **The questions** (AI-Q54, the user present): T4d1b whole over a proposed cut (the six plain
  slips, then the five that read more of the game). Three fixed sides the user's: #46 the
  asymmetry only (a worn orb valued as a candidate, the +100 % Spell Power model kept, not the
  engine's +50 % damage); #50 the terrain where the hero stands (land points on land, sea points
  in a boat), Angel Wings kept as movement; #42's mana code without any skill test (not Mysticism).
- **Blind re-read** (Q30, the T4d1a practice: a fresh agent on a copy of `exe.py` and of the map
  with every summary blanked and the references dropped, neutral questions on ten sites and two
  follow-ups): all eleven agree with §4.1 and §5.5. The list's rows 7 to 11 and 13 to 17 `(0, 1)`
  to `(0, 5)` (the bonuses +2 to +6), 24 `(2, 12), (1, −3)` and 30 `(1, 12), (2, −3)` (+10 and −2),
  124 `(9, 20)`; 0x432720 returns 0 at +0x47E = 0 or +0xD0 = 0 (skill 7, Wisdom); 0x526D40 sets
  the record's power 0 without a book (`hero_wears_artifact(0)`, slot 17) or with artifact 126,
  and neither it nor 0x432F90 sees the artifact valued; 0x432890's powers as read; 0x432A50
  subtracts only with `counted` clear and `worn` set; `hero_luck` 0x4E36C0 returns 0 with 85 worn
  (0x4E36F4, when the hero's +0x105 bit 0x400000 is clear), and 0x432BA0 reads no `worn`; 0x432D70
  counted returns 1 when the town's +0xC is not the hero's +0x1A; 0x4326E0 reads no terrain; every
  product of a value by a parameter is a 32-bit `imul` (0x4325A0, 0x432560, 0x4326E0, 0x432720,
  0x432640, 0x433130 at 0x43336C, 0x4330B0 at 0x4330F3 and 0x43310A, the Ballista's `q` at
  0x4337B1); 0x4339E0's replacement loop runs 0 to 18 without a break, the last match kept.
- **Built** (`h3_game::computer::artifacts`, the flag read once per hero, `Valued::slips`):
  `FIXED`, the 13 rows without the flag (#40, #41, and #42's hat as `LevelSpells(5)`, an effect of
  the fixed side alone: the level's spells as a tome values its school's, `SpellGrant::Level`);
  `row(artifact, slips)`; the mana code's Wisdom only with the flag (#42); code 18 without power
  values an artifact's spell on `spells::record_with_book` when the artifact gives a book (#44;
  still 0 under the Orb); a worn orb from s to 2s (#46); a candidate cloak or orb less the hero's
  own magic (#47); a worn Hourglass's own luck before the cap (`Valued::uncapped_luck`,
  `own_sides`) (#48); Legion counted on a town's gate the product for the visitor too (#49,
  TWN-GRO-001); `moves_here` by the artifact's and its parts' `LandMovementPoints` and
  `SeaMovementPoints` against `HeroOnMap::boat` (#50); `share` and `held`, the products in 64 bits
  (#52: codes 0, 6 to 9, 19, 20, the Ballista's `q`); the least valuable replaced (#70).
  `POLICY_VERSION` 13 (strict-fixed's choices; faithful's as before).
- **Tests** (`artifacts/tests.rs`, each slip both ways): `without_ai_quirk_1_the_listed_rows_are_
  the_artifacts_bonuses`, `…_the_army_codes_are_their_rules`, `…_a_worn_hourglass_loses_the_heros_
  luck`, `…_the_spell_codes_are_their_rules`, `…_the_least_valuable_is_replaced`, `the_town_codes`
  (its fixture `town_rules_in`: the flag through `with_slips`), `the_heros_own_morale_and_luck_are_
  its_own_sides` (the luck before the cap). The ledger's AI-QUIRK-1 entry, the catalog's CPU-ART-001
  and -003 to -010, the survey's §5.5 rows.
- **The workload** `computer-turns-towns-36`: 25 536 617 233 Ir, −0.62 % on `master`
  (25 696 971 021, itself +1.32 % on the baseline): the flag read once per hero rather than per
  effect. Not re-baselined.
- **The original-data sweep** in release (`h3-sim`'s `original_data`, two shards of 80 maps) on
  the branch before merging `master`: 800 games, 28 350 turns, 1 180 923 commands, 61 792 answers,
  261 565 battle commands, the longest turn 157: T4d1a's numbers exactly (faithful unchanged).
  A `strict-fixed` sweep after merging `master` (E10 T15a's start, so not comparable) as a sanity
  check of the fixed sides: 800 games, 1 185 658 commands, the longest turn 175, no failure.
- **Verify** (scoped, without the original-data step): every step passed (coverage 2 132 s,
  determinism 603 s, bench-check 1 555 s). The first run's coverage stopped at a case of `h3-map`'s
  `every_step_keeps_the_commands_invariants` that fails on `master` too (a garrison's owner changed
  untold): its seed to the adventure lane's inbox, not committed. After the verify `master` brought
  E24 M6 T1b1's `facts::hero_morale_and_luck` (the map's derivation, the computer's moved there):
  `own_sides` runs it twice, the second time on the battle hero without its luck caps, rather than
  keeping a copy; the computer's tests, clippy, `check-arch` and `check-lane` again on the merge.

## T4d1c — the army, town and start values' slips (2026-12-04, increment 4)

- **The questions** (AI-Q55, the user present): T4d1c whole (six slips). #13's fixed side the
  user's: a full spare is never written over, the displaced stack lost instead (its loss already
  in the gain), in a value and in a visit's run alike. Two reads `cross-lane` with the user's
  consent: #69 in `h3-battle`'s `estimate/caster.rs`, #71's bans in `h3-adventure`.
- **Blind re-read** (Q30, the T4d1a practice: a fresh reader on a copy of `exe.py` and of the map
  with every summary blanked and the references dropped, five neutral questions): all six agree
  with §5.5. 0x42C130's spare scan (0x42C1D3 to 0x42C228) keeps the least AI value × count
  strictly below the displaced stack's, the lowest slot on ties, the stack written over lost and
  the running value untouched by the spare; 0x529A30 reads the current player's resources (+0x9C
  of 0x69CCB0) and team bytes (0x69CCA8 against the dwelling's owner), the Alliance and the morale
  through the hero's owner, its only caller `ai_object_value` at 0x528715; 0x429AD0's key the 16-bit
  product, sign-extended, counts tested `jle` as words (0x429B98), the loop's `jb` at 0x429CC6 (n = 1
  counts none), the costs times the word count (0x429CE3); 0x526D40's entry 40 000 × 100 →
  −2 553 600, sorted highest first; 0x527960 visits 7 to 143 skipping +0x1C (only 141 to 143 set by
  0x44CFFB), and does not read the per-game ban array game +0x4E2B4, which starts from +0x1C at a
  new game (0x4C24E8 to 0x4C24FE; the map's entry for 0x527960 records it).
- **Built** (`h3_game::computer`, `h3_battle::estimate`, `h3_adventure`): #13 `Plan::put` reads the
  flag only when the spare is full without the creature (`Displaced::Lost`, the spare kept; the
  visit's run then dismisses the hero's displaced stack, not the garrison's weakest); #67 and #68
  `start::reserve` (the whole count and the AI value × count in 64 bits, `Entry`'s value an `i64`
  and its count an `i32`; `two_dearest` counts a single stack; the engine's towns hold at most
  32 767, so the counts' 16 bits never wrap); #69 `CasterRecord::new` reads
  `ORIGINAL_COMPUTER_SLIPS` as it reads `SINGLE_PRECISION_RATES` (the whole count, 32 bits as the
  record's strength; `cross-lane`); #71 `artifacts::mean` leaves out what
  `AdventureState::artifact_banned` (new, `town/merchants.rs`, over `ArtifactMarks::banned` in
  `state/pool.rs`; `cross-lane`) names: the map's bans and its victory's artifact, the original's
  game +0x4E2B4. #14 is unreachable in the port (every value asked in the acting player's own turn
  for its own heroes): nothing built, recorded in CPU-TWN-001 and the ledger. `POLICY_VERSION` 14
  (strict-fixed's choices; faithful's as before).
- **Tests** (each slip both ways): `armies/tests.rs::without_ai_quirk_1_a_full_spare_keeps_its_
  stacks` and the run's `a_purchase_into_a_visitor_is_moved_or_split_off_the_upper_bar` (its
  fixture `rules_fixed`, `computer::tests::without_slips`); `start/tests.rs::without_ai_quirk_1_
  the_reserve_values_whole_stacks_and_counts_a_single_one`; `h3-battle`'s `caster/tests.rs::
  without_ai_quirk_1_the_list_values_the_whole_count` and the positive spell's (the estimate
  tests' `rules_with_slips`, profile `t:computer_slips`); `artifacts/tests.rs::the_mean_of_the_
  artifacts_values_to_the_player` (a banned blackshard); `h3-adventure`'s `merchants/tests.rs::
  the_bans_are_read_from_the_marks_and_outlive_the_draws`. Three fixtures that tested the fixed
  side unseen now call `with_slips` (TRAPS): `start/tests.rs`' `rules_with` (`rules_in`), the town
  fixtures' `towns/tests.rs::rules_edited` and `computer/tests.rs`' `towns_rules` (the turn test's
  record differed once the reserve counted a single stack).
- **The workload** `computer-turns-towns-36`: 25 554 518 031 Ir, −0.11 % on `master`
  (25 582 656 991, itself +0.87 % on the baseline): every search function's count equal, so the
  same games (faithful unchanged, as built: each change sits behind the flag). Not re-baselined.
- **The original-data sweep** in release under `base:strict-fixed` (`h3-sim`'s example
  `original_data` with its profile changed by hand, two shards of 80 maps, after merging
  `master`), a sanity check of the fixed sides: 800 games, 28 350 turns, 1 185 078 commands,
  61 272 answers, 260 720 battle commands, the longest turn 175, no refusal, stall or failure (the
  shards' only line their share of the month maps). Faithful's sweep not run: its games are
  unchanged by construction and on the workload.

## T4d2 — the towns' and the answers' slips (2026-12-05, increment 4)

- **The questions** (AI-Q56, the user present, two rounds): T4d2 whole over a proposed cut (the
  towns' seven, then the visits' and answers' seven). #23's fixed side the user's: the growth the
  Citadel or the Castle adds (the town lane's growth with the building ever built less without,
  its requirements standing in both) times the AI value; #24's: the Amplifier per hero with the
  Necromancy skill. #28 (the defence recruit's displaced stack) and #35 (the join's): nothing to
  build, the user's, each loss already in the plan's gain and no other place legal.
- **Blind re-read** (Q30, the T4d1a practice: a fresh reader on a copy of `exe.py` and of the map
  with every summary blanked and the references dropped, 13 neutral questions on the 14 rows):
  all agree with §5.5 but #31's site. 0x52AB80 calls 0x427330 at 0x52ACDA against the town's
  +0x10 visitor and overwrites its result at 0x52ACE2, returning 0x529CB0's (#16); 0x529DEF `jl`
  against 7, the arrival day's sum of the cost's signed word less the points over the day's
  maximum and the weekday (#19); 0x42A288 to 0x42A291 value × 1 000 in 32-bit registers, `cdq`
  and `idiv` (#22); 0x42B670 one creature per index whose growth is above 0, no building read,
  8 and 9 alike (#23); 0x42B146 the hero's +0x30 against 9, 1 000 each, over the town owner's
  heroes (#24); 0x431745 the slot last written with the player record's address at 0x43138A
  (#25); 0x5253C4 `army_reset` of the town's own garrison after `garrison_merge` (#26); 0x428580
  and 0x52BC60 pass no spare to 0x42D690, the replaced stack cleared (#28, #35); 0x433C4B and
  0x434071 positions 0 to 16 (#30); 0x524ED0 tests the gold at its entry (0x524EF0) and after each
  purchase (0x524FA6) and keeps a value from 0 with `jl` at 0x524F5E (#32); 0x42DDA1 `movsx`
  of the threshold's word (#37); 26 without requirements, its cost row 0x6A83D8 + 252f (#80).
  #31: 0x524ED0 does test the gold; the slip is the visit's purchase of the Conflux's University
  (21) by `ai_university_value` without its gold test, 0x5253D0's switch at 0x5256E7 (read in the
  map, not blind), AI-STUB-34's code.
- **Built** (`h3_game::computer`, each behind `slips(rules)`): #19 `towns::captured_income` past
  the seventh day; #22 `build::score` in 64 bits, the quotient held; #23 `build::castle_value`
  over `added_growth` (`h3_towns::built_with` on the town with the building's requirements
  ever built, `Town::new`, no `cross-lane` change); #24 `special_value` by the skill (the
  original's 12, as `artifacts`' constant); #25 `hire::choice` takes a lone first offer; #30
  `equip::walked(core, slips)`, the shed and the exchange; #32 `visit::learned_of` above 0 (the
  map's University too); #37 `battle::split_off` the threshold whole (AI-QUIRK-4's division by 0
  then only at a threshold of 0); #80 `start::weights` leaves the Grail's building
  (`build::GRAIL`) out of the demand. Nothing to build: #16 (a hero on a town's entrance is valued
  as the hero, `objects::at`, so the town with a visitor only beneath the asking hero), #28, #35.
  With their stubs: #26 (AI-STUB-33's hold), #31 (AI-STUB-34's visiting building); the stubs'
  reasons say so. `POLICY_VERSION` 15 (strict-fixed's choices; faithful's as before).
- **Tests** (each slip both ways): `towns/tests.rs::without_ai_quirk_1_a_capture_counts_a_weeks_
  growth_only_past_its_seventh_day` (a `fixed()` fixture); `build/tests.rs`' score test (64 bits,
  held both ways), `without_ai_quirk_1_the_citadel_and_the_castle_count_the_growth_each_adds`
  (the imp's 15 and the gog's 8: 7 and 4, then 8 and 4, a Castle over a bare Fort the rest),
  `without_ai_quirk_1_the_amplifier_counts_the_heroes_with_necromancy`; `hire/tests.rs`
  (`rules_by`); `equip/tests.rs`' walk (the ring's fifth); `shop/tests.rs`' map University (the
  second skill, worth 0, bought only with the flag); `battle/tests.rs::without_ai_quirk_1_the_
  threshold_is_read_whole` and AI-QUIRK-4's case under both (`artifacts::tests::rules_in` made
  visible to the module); `start/tests.rs::without_ai_quirk_1_the_demand_leaves_out_the_grails_
  building` (`rules_full`: a third resource, its mine and market values, so the row past the
  table shows its 1 ore).
- **The workload** `computer-turns-towns-36`: 25 557 721 022 Ir, −0.07 % on its base
  (25 575 708 787, itself +0.85 % on the baseline after `master`'s merges): every search
  function's count equal, so the same games (faithful unchanged, as built). Not re-baselined.
- **The original-data sweep** in release under `base:strict-fixed` (`h3-sim`'s example
  `original_data` with its profile changed by hand, two shards of 80 maps, on the branch before
  merging `master`), a sanity check of the fixed sides: 800 games, 28 350 turns, 1 197 714
  commands, 62 457 answers, 262 078 battle commands, the longest turn 175, no refusal, stall or
  failure (T4d1c's 1 185 078 commands on its own `master`). Faithful's sweep not run: its games
  are unchanged by construction and on the workload.
- **Verify** (scoped, without the original-data step: `h3-sim`'s example is the sweep above), after
  merging `master` (E10 T15c, `shared/` #1430): every step passed but coverage, whose 20 lines are
  all other lanes' files (`h3-adventure`'s flags and rewards, `h3-game`'s cast, capture and town
  hire, `h3-heroes`' spells) and the same in `master`'s own scoped run: since #1430 the coverage
  runs the logic crates' tests alone, and the scope's three no longer reach what `h3-sim`'s did
  (TRAPS, Ownership); every `computer/` line covered; the bench step's every ai and adventure
  workload within its gate (`computer-turns-towns-36` +0.77 %). CI's full verify on the pull
  request.

## T4d3 — the planning's and the search's slips (2026-12-05, increment 4)

- **The questions** (AI-Q57, the user present, two rounds): T4d3 whole over a proposed cut (the
  planning's four in `computer/`, then the search's six in `h3_adventure::search` with the bench).
  The fixed sides of #2 (the offset held at 0, the claim at 0xFFFF), #34 (the marks' own test),
  #56 (every Whirlpool exit 500 lower) and #74 (the open list's worst dropped, the bound kept) the
  user's; #58 nothing to build, the user's. The other five stated as their rules: #1 the 37
  listed classes, #75 a new day's maximum less the step, #76 the node's points as the diagonal
  window, #78 the searched hero's owner's keys, #79 a castable sea spell.
- **Blind re-read** (Q30, the T4d1a practice; five neutral questions on #34, #56 and #58, the other
  seven blind-confirmed at T2i and T2i0): all three agree with §5.5. 0x431160 adds building 6's
  cost when the town's built mask lacks bit 6 (0x4312F7 to 0x431315) and never calls
  `town_can_buy` (#34); 0x56A400 lowers a running term by 500 per Whirlpool exit (0x56A6AF,
  0x56A6BC), the second cost the same for every exit (#56); `pathfinder_castle_gate` relaxes the
  gate's node at no price (0x56AA7E), a Door leg is priced 300 or 200 by mastery (0x4B298B to
  0x4B29A6) into the cost only, while the walk spends 100 for a gate (0x4304C2) and nothing for a
  Door (0x430AB0 writes no points but at its casts' limit) (#58).
- **Built** (each behind the flag; `h3_game::computer` reads `slips(rules)`, the search reads it
  once into `Search::slips`): #1 `plan::reach::claimed(class, slips)` over `LISTED` (0x660540's
  37 entries), with `number_of` parting the Dragon Utopia (25, a bank whose levels give
  artifacts), the Ocean Bottle (59, a message that leaves) and a Trading Post (99, a market that
  trades resources; AB's 221 read as it) from their merged classes (the agent's mapping; faithful's
  claims unchanged: all three past 36 or below it as before); #2 `Planner::claims`' offset
  `max(beyond − points, 0)` and the claim `saturating_add`; #34 `walk::boats::makes_boats` (the
  marks' test, now shared) choosing the town in `purchase` and `create` (the walk buys where the
  plan priced); in the search (`cross-lane`): #56 `teleport.rs`' `whirled` (cumulative or 500),
  #74 `insert`'s `open.remove(0)`, #75 and #76 `expand.rs` (the window the source's points; a new
  day's points the maximum less the price, the flight's re-price at the maximum's window, which
  cannot change a price that the source's points could not pay), #78 `through.rs`' keys,
  #79 `jumps.rs`' `sea_spell` filtering the levels by `cast.fly` and `cast.water_walk` (the
  levels themselves stay as `pathfinder_run` sets them: they also price a hero already flying
  today). Nothing to build: #58 (AI-STUB-22's and -25's reasons name it). `POLICY_VERSION` 16.
- **Tests** (each slip both ways): `h3-adventure`'s search fixture now has the flag in `t:faithful`
  (`rules_by`; `fixed()` without it), so its 41 tests stay the as-read side, and five
  `without_ai_quirk_1_` tests: the open list (the front dropped, the start still the back), a new
  day's 1 325 after a 175 step and a 16 × 2 strip's (15, 1) at cost 1 500 with 0 left (as read
  1 541 and 59), the gate by blue's key in mode 3 and the guard by red's in mode 4, the three
  Whirlpool exits at −570 each, the sea spell by castability. `h3-game`: `claimed` both ways over
  every class and `number_of`'s three new parts; the colleague's claims at 201 and 200 with a
  0xFFFF hold (the overlay's spent points); the walk's harbour fixtures now take the flag
  (`harbour_rules(price, slips)`: they had tested #34's fixed side unseen) and the fixed purchase
  test (−3 020 within the treasury, −200 000 without, the walk's Build where the price counted).
- **The workload** `computer-turns-towns-36`: 25 221 438 140 Ir against `master`'s 25 578 801 720
  (−1.40 %, `master`'s own +0.86 % on the file's baseline): `is_explored`, `Frame::load`,
  `Pricing::step`, `read_ahead` equal to the instruction, so the same searches; `Search::run`
  inlined into `computer_search_as` (9.33 G to 9.01 G), `insert` +49 M. `reach-xl-144` +0.00 %.
  Not re-baselined.
- **The original-data sweep** in release under `base:strict-fixed` (`h3-sim`'s example with its
  profile changed by hand, two shards of 80 maps): 800 games, 28 350 turns, 1 187 514 commands,
  63 694 answers, 263 800 battle commands, no refusal, stall or failure; the longest turn 486
  commands (T4d2's 175). A throwaway per-turn dump on the five month maps (the branch against
  `master`, both `strict-fixed`: the longest 486 against 175, every other game alike in size)
  found it on The Gauntlet at difficulty 4: player 5's heroes 4 and 5, side by side, meeting each
  other in turn on days 11 to 15, each meeting moving the whole army and three artifacts back
  (the meeting value's higher primary sum takes all, and the moved artifacts flip the sums). #1's
  fixed side makes it reachable: heroes (34) are not among the listed classes, so a hero may pick
  its colleague; as read a hero's tile is always claimed by itself. The user (AI-Q57): a new slip,
  §5.5 #86, its fixed side at T4e or later. Faithful's sweep not run: its games are unchanged by
  construction and on the workload.

## T4e1 — §5.5 #86, a hero's last stack, the census of the defaults (2026-12-05, increment 4)

- **The questions** (AI-Q58, the user present, two rounds): T4e cut in two (T4e1: #86 and the
  shipped maps' census of `default_answer`, both on the engine set alone; T4e2: trace T-A to day 7,
  the exit and the checkpoint) over three, the trace first, or whole. #86's fixed side the heroes'
  own skills, over a colleague's tile kept claimed and the artifacts exchanged first.
- **Blind re-read** (Q30; four neutral questions on 0x525DC0, 0x4E5960, 0x4E2A00 and the hero
  case of 0x528040 from 0x528D0C): all as the port reads them. `ai_meeting` compares the two
  `hero_primary_sum`s as signed words (0x525DE5): the larger takes the other's army
  (`ai_army_exchange_apply` 0x42C3B0, the advantage the difference over 40 per step), a tie none;
  then `ai_heroes_artifact_exchange` 0x433FE0 from the visitor to the other (0x525E5C) and back
  (0x525E65). `hero_primary_sum` sums the signed bytes +0x476 to +0x479 (each above 99 as 99, 0
  or below as 0, Spell Power and Knowledge at least 1); `hero_equip_artifact` adds the artifact's
  and a combination's parts' bonuses there unclamped (0x4E2B7C to 0x4E2B99), its removal 0x4E2BD0
  subtracts them. The value: 0 on Easy; the other's sum below, the exchange into the hero halved
  (toward 0), kept when the cost's low word is below +0x49 or the plan's gain reaches the army's
  value; above, the other's whole exchange; equal, 0.
- **The mechanism** (a throwaway probe on The Gauntlet at difficulty 4, player 5): the army goes
  to the larger sum before the artifacts move; the artifacts then follow the army (the holder takes
  the Red Dragon Flame Tongue, +2 +2, the other the Blackshard, +3, and the Dragon Wing Tabard, +2
  +2), which leaves the holder with the smaller sum, so the next meeting moves all back (about
  twelve meetings a day on days 11 to 15). **Reachable as read**: under `faithful` the same game
  has 34 meetings in 28 days (class 34 claimed; a colleague is a destination where the hero
  reaches its tile more cheaply than the colleague's claim from its kept destination), none back
  and forth; §5.5's row corrected ("unreachable as read" was T4d3's guess).
- **Built** (`turn::meeting_sum_of(details, core, slips)`): with AI-QUIRK-1 `primary_sum_of`
  (the worn artifacts counted); without, the heroes' own skills (`HeroDetails::primary`), counted
  alike; read by `Meeting::start` (the taker and the advantage) and `own_hero` (the value). The map
  garrison's advantage keeps the effective sum (no flip there).
- **A second loop, found checking the fix** (`strict-fixed`, The Gauntlet at difficulty 4, days
  24 to 28: a hero meeting its colleague about 19 times a day, each meeting closed with nothing
  moved). The value promised the colleague taking the hero's single stack whole (`several` false:
  the forced swap); `transfer_steps` realised it as the stack moved into the taker's free slot
  first, which ADV-ARM-002 refuses for a hero's last stack (a swap only), so `Errand::resume`
  dropped the errand (AI-STUB-28) and the default closed the meeting. **Fixed in both profiles**:
  the other army's last stack when that army is a hero's (`Bar::Hero`: a meeting's visitor, a
  town's garrison hero) taken whole is swapped, then the displaced stack moved within that army to
  where the plan puts it (the plan's end state, two commands). `faithful`'s games change where it
  happened: the first census counted 872 defaulted closes on the shipped maps, all of them these
  (after the fix: no errand dropped).
- **The mine's Leave Guards** (CPU-ANS-013): the census's only default left (21 under
  `faithful`, 14 under `strict-fixed`, all in the player's own turn): an own mine's Leave Guards
  dialog, which the original shows a human visitor alone (`visit_mine` 0x4A39A0 at 0x4A3A00, E08
  T77a1); the policy closes it at once (the same close the default gave, so no game changes).
- **Tests**: `objects/tests.rs::ai_quirk_1_the_meeting_value_counts_the_worn_artifacts_or_not`
  (the fixture's ring given +2 +2 by `strong_ring`, `rules_edited`: as read 8 against 4, half the
  exchange; fixed equal, 0; own skills one above, the advantage 5 or 1),
  `meeting/tests.rs::ai_quirk_1_the_meeting_counts_the_worn_artifacts_or_not` (the ringed visitor
  takes the gogs as read, nothing moves fixed), `a_visitors_last_stack_taken_whole_is_swapped`
  (two gogs in slot 3 swapped with the colleague's imp, which moves to slot 0; fails without the
  fix), `answer/tests.rs::an_own_mines_leave_guards_is_closed_at_once` (with and without a turn).
  `POLICY_VERSION` 17.
- **The census** (a throwaway copy of `examples/original_data.rs` with atomics at `choose`'s two
  `AI-STUB-6` returns and at `Errand::resume`'s drop, not committed; TRAPS.md): 160 shipped maps
  at difficulties 0 to 4, seven days (the five month maps 28), 800 games a profile. After the
  fixes: no decision left to the default in either profile, no errand dropped; meetings 1 577
  under `faithful` (at most two a hero and day), 1 772 under `strict-fixed` (at most four); the
  longest turn 157 and 158 (T4d3's `strict-fixed` 486). AI-STUB-6 narrowed to the cases none of
  these games meets (a level-up before the memory holds a turn, a decision outside its turn, the
  Seer's reward).
- **The original-data sweep** (release, `examples/original_data.rs`, `faithful`, checked, two
  shards): 800 games, 28 350 turns, 1 187 929 commands (61 669 answers, 264 565 battle commands;
  the garrison moves Enter 1 374, Leave 746, Swap 372), the longest turn 157; no refusal, stall or
  failure (each shard's exit 1 its share of the month maps).
- **The workload** `computer-turns-towns-36`: 25 220 685 455 Ir (T4d3's branch 25 221 438 140,
  −0.003 %; the file's baseline −0.55 %): its games unchanged. Not re-baselined.

## T4e2 — trace T-A to day 7 with its fights; increment 4's exit (2026-12-07, increment 4)

- **Whole** (the user's choice over a cut at the trace and the close, or at the first diff). A
  cloud clone; the PC's Wine set staged at the start (the 58 files of
  `sync/staged-sums-2026-11-25.txt`, every SHA-256 equal); `master`'s CI green, so the setup ran
  only the light gates; Wine and the harness by `clients/capture/setup.sh` (the disk check's
  ballast, 1.8 GB outside the run directory).
- **The map** (`experiments/specs/E31-trace-a.toml`, seven days): four guards, savage, never
  fleeing, not growing, each too weak to kill a Pikeman (AI-Q52's one-sided fights): 5 Peasants at
  (1, 1) guarding 1 000 gold in the corner (0, 0), 4 Gremlins at (8, 3), 4 Peasants at (30, 15),
  3 Peasants at (18, 30); Red and Blue a Castle each in larger pockets (a player without a town
  loses on day 7, which ended the engine's game: "no player acts"). Tuned on the engine's side in
  four rounds (a corner pile, so that every tile next to it is in the guard's zone).
- **The harness.** `xdd.c` section 12's eleventh hook, `adventure_battle`'s call of
  `ai_quick_battle` 0x4270C0 at 0x4AD5EE (no human side: the simulated combat and its two factor
  draws; ecx the attacker, edx the defending hero or 0, the defending army the first stack
  argument): `battle` and `battle-end` lines with the attacker's record and the army before and
  after, parsed into a `fight` event of the hero's turn; `h3 ai trace` fights its battles as
  `h3_sim::computer::play` does (`battle_command` made public) and records each the same way;
  `diff`'s `.f<n>` rows (the guards, the result, the army after, the experience gained); a beaten
  monster (class 54) taken in the end state's objects; the engine's creature ids mapped to the
  original's (AB's creatures follow the base's 123: a Peasant is the engine's 140, the original's
  139; `original_creatures`, from the core packs' `# original id` comments). Tests:
  `test_h3trace.py` (11: a quick battle a fight of its hero's turn, the fights' comparison, a
  beaten monster taken, the creature map).
- **The first diff** (days 1 to 7, the noise forced): days 1 and 2's first rows equal, then one
  root: after the fight at (1, 1) the original's Tyris starts its next turn with no plan, the
  engine's keeps (0, 0) (the guarded pile), so its next search draws no noise and the sides part
  from day 3. **Read:** `guard_attack` 0x481900 sets the attacked hero's destination (+0x35,
  +0x39) to -1 before the monster's visit, whatever it was (0x481A0E to 0x481A1D), for every
  player; `visit_from_neighbour` 0x480240 does the same whether or not the view is shown
  (0x480314; the test at 0x4802B9 skips only the centring: `map.toml` corrected), which no trace
  can tell from the engine's `hero_visit_here` bookkeeping (every Visit ending the walk's is at
  its destination). **Fixed** (`walk.rs`, `moved`: a guard's ending drops the kept plan;
  CPU-WLK-003), both profiles.
- **The second diff**: days 1 to 5 equal in every row, one root on day 6: Sorsha's walk to the
  Rally Flag (17, 24) ends with 400 points in the original, 397 in the engine. `hero_visit_here`'s
  less 1 is at least 0 and comes before `visit_object`: the step had left the original no points
  (the step's price, then 0 below the cheapest next step), the less 1 was lost and the flag's 400
  counted whole, while the engine's overlay (CPU-WLK-011) took that 1 and the day's two earlier
  visits' from the state's 400. **Fixed:** the overlay's visit is one more but at most the
  state's points before the visit's own gain (`Turn::visited`), the gain the rise of the hero's
  day maximum across the move (a bonus visitable's and the Stables' points go to both, ADV-BON-003;
  none across a boarding or a landing), kept in the walk's moved phase with the boat flag and in
  its visited phase as the points (memory encoding v15). A boarding leaves no points (no Admiral's
  Hat), so its visit's 1 is lost too (the boat test's overlay now empty; the policy read 0 before
  as now).
- **The result:** days 1 to 7 equal in every row (79 + 5, 98 + 3, 86 + 5, 70 + 11, 96 + 5, 104,
  91 + 1 equal with forced noise; 1 139 draws, all forced: 294, 216, 236, 195, 134, 42, 22), the
  two original runs (`seed1a`, `seed1b`) agreeing event for event; the four fights equal (the
  guards, won, no loss on either side, +5, +16, +4, +3 experience). **Exit criterion met**: trace
  T-A to day 7 equal, its fights included. T-C again with today's engine: days 1 to 7 equal in
  every row (1 300 draws, all forced).
- `POLICY_VERSION` 18, `MEMORY_ENCODING_VERSION` 15. Tests: `walk/tests.rs`'s guard test keeps a
  plan beyond the guard and finds it dropped; `a_visit_takes_no_point_the_hero_had_not_before_its_gain`,
  `a_visit_s_own_gain_is_the_day_maximum_s_rise_in_or_out_of_a_boat_alike`; the encoding's tests
  (the phases' new fields, three malformed bytes).
- **The census** (T4e1's throwaway again on the closing code, not committed: atomics at `choose`'s
  two `AI-STUB-6` returns and `Errand::resume`'s drop, `h3-sim`'s `original_data` in release with
  the profile from the environment): 160 shipped maps at difficulties 0 to 4, 800 games a profile,
  about 40 minutes on two CPUs. No decision left to the default and no errand dropped in either;
  `faithful` 28 350 turns, 1 183 752 commands (61 561 answers), the longest turn 151;
  `strict-fixed` 1 179 238 (61 267), 160; no refusal, stall or turn past its bound.
- **Increment 4's exit** (the epic: every open decision answered by the policy on the shipped
  maps, `default_answer` only behind a stub; trace T-A to day 7 equal, its fights included; each
  slip built tested both ways): the census above; this trace; the slips' tests of T4d1a to T4e1
  (every §5.5 row to #86 built both ways or settled). **Met.**
- `computer-turns-towns-36`: the games on its map unchanged (9 660 commands, 710 answers, on
  `master` and here: no guard fight there and no visit on 0 points before a gain); 25 701 893 734
  Ir, +1.34 % on the file's 25 361 379 803 (inside the gate; F4 had measured `master` at
  25 580 522 077). The scoped verify: every step but coverage, whose 7 regions are the town lane's
  (`town/capture.rs:61`, `town/hire.rs:464`, which the ai scope's tests do not run); CI's full
  verify is the record. The shipped-maps sweep ran in release with the census (both profiles).
- **The checkpoint** (AI-Q59, the user present): increment 4 closed; increment 5's refinement
  next (T5).

## T5 — increment 5's refinement (2026-12-07, increment 5)

- **The checkpoint** was T4e2's (AI-Q59: increment 4 closed). A cloud clone; the PC's Wine set
  staged at the start (the 58 files of `sync/staged-sums-2026-11-25.txt`, all equal) for the
  tasks after this one. `master`'s CI green after #1507 (run 47904114494).
- **The measurement** (release, the sandbox, two CPUs one game each; `h3 ai computer`, unchecked,
  the battles and the engine's steps counted): `Myth and Legend.h3m` (XL, eight computers,
  difficulty 4, seed 1) to day 7 15.0 s for 56 turns, 268 ms a turn (4 009 commands, the longest
  turn 113); to day 28 65.5 s for 224 turns, 293 ms a turn (17 121 commands, 1 448 answers,
  2 413 battle commands, the longest turn 161), so days 8 to 28 about 301 ms a turn: the cost
  grows little with the days on this map. The 36 × 36 workload about 10 ms a turn (E09 T69a's
  record); ADR-0030 point 13's placeholder 50 ms. The sweep today: 800 games to day 7 (five maps
  to day 28), about 40 minutes a profile on one CPU in checked release; all 800 to day 28 about
  three hours for both profiles on two CPUs.
- **What the engine has** (2026-12-07): E10 done (the teams, the conditions with their latches,
  the end, the bonus and handicap with the computer's difficulty factors: `day_income` the
  original's `player_daily_income` whole), so AI-STUB-9, -16, -18, -31 and -33 can be ported;
  E09 increment 8 in progress (T78 Town Portal merged; the Grail's place, the puzzle and the dig
  are T80 to T82), so AI-STUB-15 waits; E12 builds AI-STUB-10, -20, -23 to -25 and the engine
  rules of AI-STUB-5 and -39. The env plays every seat from outside; the server makes every seat a
  connection's (`whole.rs`: `human` set for all) and ends a handed-over colour's turns
  (`computer_plays`, "until E31"); the map client's hot seat ends a computer colour's turns
  (MCL-STUB-5).
- **The sizes** (`docs/exe/map.toml`): the conditions' branches about 1 KB in ten sites with
  `victory_condition_applies` 0x5F15A0 (99 bytes); `ai_victory_town_hold` 0x525200 464 bytes;
  the Grail about 3.6 KB (`puzzle_map_compute` 0x52C9B0 1 371, `puzzle_target_pick` 0x52CF10
  1 460 not read, the candidates' step about 500, the walk's dig 232).
- **The cut** (AI-Q60, the user present, two rounds): T5a the conditions in the values, T5b the
  victory town hold with F4's stand-up, T5c the host and the env's seats, T5d the server's seats
  `cross-lane`, T5e the sweep tool and its first run, T5f… its fixes, T5g the Grail and T5h trace
  T-B with X1 after E09's T82, T5i the close with the budget (the epic file's table). X2 dropped.
  AI-STUB-9, -16, -18 and -33 re-pointed from E10 to E31 in `docs/stubs.toml`. The server lane
  and the town lane told in their inboxes. Moved to `QUEUE-ARCHIVE.md`: the inbox's informational
  notices and the two E10 notices this cut absorbs.

## T5a — the scenario's conditions in the values (2026-12-07, increment 5)

- **Start.** A cloud clone; the PC's engine set staged at the start (the executable, the four
  LODs, the small DLLs, `.snd`, `maps.tar`, `extracted.tar`; their SHA-256s equal to
  `sync/staged-sums-2026-11-25.txt`). The setup's baseline stopped (`master`'s latest finished CI
  green, #1509). The user took T5a whole (AI-Q61 (1)).
- **The reading** (the ten sites re-read at their deciding bytes; `docs/exe/map.toml` updated):
  `victory_condition_applies` 0x5F15A0 has three callers only (0x4275E2, 0x529BD7, 0x52ADBB):
  the fight estimate's goal hero, the dwellings and the transport; every other value tests the
  goal's kind alone. The fight estimate halves the hero's factor (an f64 × 0.5) for the goal's
  hero whoever asks, and adds the loss's hero's must without a test of the player. The artifact's
  must is the switch's default case's start (0x4338CA), so never a part's. The Castle's reads the
  ever-built set (+0x158) at the original's building 7 + the fort's code, the hall's compares its
  id with 11 + the hall's code, both codes `movsx`. The dwelling's ally returns 0 before the fight
  (0x529AAA); its share needs a first creature with a faction (RoE's elementals excluded by the
  map's kind, here by the ruleset). `ai_town_value`'s Grail adds the must only for a goal 4 in
  this town (any town's tile is −1: none), its value to the player under any other goal; the
  strongest hero's part tests the goal's town twice (by `town_at_entrance`, then by the gate) and
  takes the later of equal sums from 0. The monster's must needs the fight above −500 000 000.
- **The computer's kind** (player +0x34): no read in the computer's code (`grep "\+ 0x34\]"`
  over its functions, the army plan's to the town values', and the search: the plan's offer
  vector and the search's box only; `+0x20B04`: `new_game_heroes`, `hero_max_land_movement`, the
  Thieves' Guild).
  Its draw (0x4C0214) and the movement bonus are untracked engine gaps: the adventure lane's inbox
  (AI-Q61 (3)).
- **§5.5 #6** blind-confirmed (a fresh reader, the summaries blanked): the mines' vector (64-byte
  elements) holds the mines, the abandoned mines and the Lighthouses (`load_mine_body` 0x5010F6,
  class 42 through 0x50324F; `load_abandoned_mine_body` 0x501226); the Lighthouse's case
  (0x528FD6 to 0x529254) is 1 000 off the team, no share. As the goal needs the Lighthouses
  (GAM-VIC-013), the slip is the Lighthouse's missing share: without AI-QUIRK-1 it gets the mine's
  (the user's, AI-Q61 (2)).
- **Built** (`computer/conditions.rs`, CPU-SIM-013: `goal`, `loss`, `counts`, the ownables' count
  and the share; each value's site; CPU-SIM-012, CPU-ART-009, CPU-TWN-001, -002, -005, -008,
  CPU-OBJ-006, -007, -011 amended): AI-STUB-9, -16, -18, -31 lifted. `POLICY_VERSION` 19, the
  memory unchanged. Tests in each value's module (the goal kept by the build first: a hero or
  town goal of a human's team, or a loss of a team without one, is dropped, `TRAPS.md`); the plan
  test of the doubled budget now has blue an enemy (an ally's hero, worth 0, is no candidate).
- **The bench** (`computer-turns-towns-36`): `master` 25 706 408 690 Ir (+1.36 % on the file's),
  the branch 25 804 787 447 (+0.38 % on `master`, +1.75 % on the file's): the same games (the
  search's loops' counts equal); `entrance_guarded` now out of line in the search's run (+312 M,
  the run −184 M), the values' new reads about 0.03 G. Not re-baselined (inside the gate).
- **Verify** (scoped, with the original data): every step passed (coverage, determinism, the
  bench-check) but `original-data`, whose debug sweep was stopped after 93 minutes, and
  `check-exe-map` (the log cited two range bounds; reworded, then passed). The sweep in release
  by hand after merging `master` (E09 T79, E12 T8a): 800 games of the 160 shipped maps
  (difficulties 0 to 4, the five month maps to day 28), 28 350 turns, 1 187 114 commands
  (60 766 answers, 263 742 battle commands), the longest turn 151, no refusal, stall or turn past
  its bound; 39 minutes. `cargo clippy -p h3-cli -p h3-game --all-targets` clean.

## T5b — the victory town's hold and F4's stand-up (2026-12-08, increment 5)

- **Start.** A cloud clone; the PC's engine set staged at the start (the executable, the four
  LODs, the five DLLs, both `.snd`, the two `.vid`, `maps.tar`, `extracted.tar`, the 40
  non-campaign MP3s; their SHA-256s equal to `sync/staged-sums-2026-11-25.txt` but `maps.tar`,
  the PC's copy of 2026-12-07, equal to the PC's). `master` at #1519 (E24 M6 T3b3, `cross-lane`:
  every hero wears the Catapult; both bot reports' `engine` lines). The setup's baseline stopped
  once `master`'s CI had its gates and replays green. T5b whole, no seam (the two parts share one
  measurement of the games).
- **The reading.** `ai_victory_town_hold` 0x525200 read again whole (464 bytes): its map entry's
  summary holds. The tests' widths: the hero count a signed byte `< 2` (0x525215); the difficulty
  byte 0 (0x52522A); the town's +0x3 unsigned, any count (0x52523D); the garrison hero's
  `hero_primary_sum` against the visitor's as signed words, `jge` (0x525280); the goal's kind 6
  and `town_at_entrance` of its tile against the town's id byte (0x525291 to 0x5252C5); the
  strongest from 0, `jl` skipping, so a tie goes to the later and every sum below 0 names none
  (0x5252FD to 0x52534B, as `ai_town_value`'s at 0x52AF97 to 0x52AFE5, now one function,
  `towns::strongest`). The exchange `ai_army_exchange_apply` 0x42C3B0 takes the recruits' own
  arguments (the town's shown army, the garrison hero or 0, the Alliance flag); the merge and the
  reset only without a garrison hero (0x5253A4). `garrison_merge` 0x44B820 read again (320 bytes):
  its values 32-bit `imul`s, the weakest the last of equal ones, a room any slot of the creature
  or empty (no stack's most: the engine's TWN-SIE-002 merge holds ADV-ARM-007's), a gain above
  the best (from 0, the first of equal ones), the join `army_add_stack` (its creature's slot,
  else the first empty), else the swap with the weakest; its locals reset at each round.
- **Built** (`computer/visit/hold.rs`, `armies::Army::merge`, CPU-TWN-024; CPU-TWN-016 and
  CPU-WLK-003 amended): the test in `turn::visit` before the visit's errand (an errand's `Ctx`
  has no points overlay), the points `ZEROED`, the `Visit`'s hold flag; the stages: the exchange
  and the formation as the recruits', then `Merge` (each round the human's move of the garrison
  stack onto the army's slot) and `Reset` (with AI-QUIRK-1 each stack left dismissed, without it
  none: §5.5 #26). A walk into the victory town: its visit's zero, then `visited`'s less 1 capped
  at the points before the step's gain, so the hero keeps only a building's gain (the Stables),
  as the original whose `town_visit_buildings` comes after the zero. F4: `Walk::stretch`'s
  `up_off` loop and `closed_above` gone, a flight's stretch ends at every place of the search
  (the walk's test now applies the move). AI-STUB-33 lifted; `POLICY_VERSION` 20, `Memory` v16
  (the visit's hold flag, its stages 20 and 21).
- **Tests:** the merge on the army plan's fixture (room and order, the swaps over the last of
  equal weakest, the first of equal gains, nothing to gain); the hold's tests each failing alone
  (`visit::tests::holding`: a second hero, the goal kept by the build, a keeper entered); the held
  visit's commands (the exchange, the formation, the merge's move, the book, the University, the
  opening; no recruits); §5.5 #26 both ways (elves worth 0 left by the merge, dismissed or kept);
  the frame's zero above Easy and not on Easy.
- **The bench** (`computer-turns-towns-36`): `master` 25 390 841 146 Ir, the branch
  25 290 562 692 (−0.39 % on `master`, −0.28 % on the file's): the same games (the search's
  loops' counts equal; the workload has no capture goal and no flight up off a closed top);
  `entrance_guarded` back inside the search's run (−312 M, the run +184 M), T5a's codegen shift
  undone. After merging `master` (E12 T8b's Sanctuary in the search, #1522): 25 351 703 977
  (−0.04 % on the file's), the tests and `clippy` clean. Not re-baselined.
- **Verify** (scoped, with the original data): every step passed but `coverage`, whose four
  misses are `master`'s (`setup.rs:953`, #1519's Catapult, reached only by other crates' tests;
  `master`'s CI green), and `original-data`, whose debug sweep was stopped; a first `clippy` miss
  (`unreachable!` in a test) fixed, then `cargo clippy` of the scope's crates and `h3-cli` clean.
  The sweep in release by hand: 800 games of the 160 shipped maps (difficulties 0 to 4, the five
  month maps to day 28), 28 350 turns, 1 186 358 commands (60 851 answers, 264 228 battle
  commands; T5a's 1 187 114: the games moved), the longest turn 151, no refusal, stall or turn
  past its bound; 39 minutes.

## T5c — the host and the env's computer seats (2026-12-08, increment 5)

- **Start.** A cloud clone; the PC's engine set staged at the start (the executable, the four
  LODs, the five DLLs, both `.snd`, the two `.vid`, `maps.tar`, `extracted.tar`, the 40
  non-campaign MP3s). `master` at #1526 (T5b). The VM restarted during the setup's baseline;
  `master`'s CI after #1526 was red on `bench-check` alone (`day-start-builds-36` +3.46 %,
  `legal-heroes-36`, `-towns-36`, `-trades-36` −13 to −26 %: #1523's h3-towns fix and #1524's
  Obelisks, merged within two minutes of #1526; #1527 re-baselines them), its gates, coverage and
  replays green.
- **The cut** (AI-Q62, the user present): the row's "C ABI and `h3env`" has no adventure env to
  extend (`h3-ffi` and `h3env` are the battle env's and batch's, and there is no adventure
  observation encoding): moved to E13's increment 1, whose adventure batch takes the computer
  seats from its start. The neutral seat nameable among the env's seats.
- **Built.** `h3_sim::computer::Host`: by player index each hosted player's `Memory` and its
  seat stream (`StreamId::seat` of its index under the game's seed), the neutral seat's system
  stream (`AGENT`) when named; `next` (a hosted battle side to act first, the players in id order
  then the unowned side, then each hosted player's `choose` in id order), `battle`, `restarted`,
  `seats`, `hosts`, `memory`. `play` on `Host::every` (its `checked` loop reads the host's
  computers in place); `battle_command` (for `h3 ai trace`) shares `owned_side` and `unowned`
  with it. `AdventureEnv::with_computers(seats, seed)`: the named players `human` false, the game
  built again with the seed (a reset's: the env keeps no seed), the seats played at once;
  `settle` after each step and at each start: the env's answer of an outside player's handed
  Ballista turn (a computer seat's is its battle AI's), then the host's `next`, until neither has
  a command; each command applied goes to the step's sink and journal. `to_move` never names a
  hosted seat, its step is `StepError::Hosted`; a refusal of the env's own command or a game that
  goes on with no outside seat to move is the env's `Fault` (`StepError::Computer`, the one error
  after which the env changed; the episode over). `reset_journaled` journals a start. `host()`,
  `fault()`.
- **The fork's cost.** The first build cost the `fork-*` workloads +2.9 % to +5.2 % (three fields:
  the seed, the host, the fault): the env built in a temporary and copied (`memcpy` +101 Ir a
  fork). Boxed, the same; one `Option<Arc<Computers>>` (a fork's copy cannot allocate or fail)
  +1.6 % (`fork-boxes-xl-144`); the field first +0.7 % (the env's drop no longer inlined into the
  workload's loop), still over the gate on `fork-xl-144` (+2.06 % on its file, `master` itself
  +1.59 % since #1519). The rules and the setup behind one `Arc<Shared>` (one count for a fork in
  place of five): `fork-xl-144` 386.9 M Ir (`master` 389.2 M, −0.6 %), `fork-boxes-xl-144`
  261.6 M (263.9 M), `fork-towns-36` 471.6 M (473.9 M). Not re-baselined.
- **The same games.** `h3 ai computer` on the workload's arguments (four games of 28 days on the
  town map, release): `master` and the branch print the same counts (224 turns, 9 604 commands,
  708 answers, 543 battle commands, the longest turn 163); `computer-turns-towns-36`
  25 252 860 487 Ir (−0.43 % on its file).
- **Tests** (`computer/tests.rs`, `adventure/tests/computers.rs`): a host's seats and restart, its
  `next` playing `play`'s game; every seat hosted plays `play`'s game at the env's build (the
  same hash); a computer Blue between a random Red's steps to day 4, only Red to move, both
  ending four turns, the journal replaying the game; a fork plays on alike, the host copied; a
  hosted seat's step refused with the env unchanged, a player the game lacks refused, no seats
  as before; a reset playing a computer Red's day 1, journaled, as a fresh env of its seed.
- **Verify** (scoped): every step passed but `coverage`, whose four misses are `master`'s
  (`setup.rs:953`, #1519's Catapult), and `bench-check`, whose four are `master`'s (#1527
  re-baselined them; merged in before the pull request); every `fork-*`, `random-play-*` and the
  ai lane's workloads inside the gate. `cargo clippy` of `h3-cli` and `h3-game` clean. The
  `original-data` step's debug sweep stopped; the sweep in release by hand: 800 games of the 160
  shipped maps (difficulties 0 to 4, the five month maps to day 28), 28 350 turns, 1 186 595
  commands (61 020 answers, 264 583 battle commands; T5b's 1 186 358 before #1523 and #1524), the
  longest turn 146, no refusal, stall or turn past its bound. After merging `master` (E12 T8c,
  E24 M6 T3c1b): `h3-sim`'s computer and adventure tests, `fmt`, `clippy`, `check-docs`,
  `check-lane`, `check-stubs`, `check-rules` again, clean.

## T5d1 — the server's handed-over colours (2026-12-08, increment 5)

- **Start.** A cloud clone; the PC's engine set staged at the start (all equal to
  `staged-sums-2026-11-25.txt` but `maps.tar`, equal to the PC's newer copy). The PC's clone was
  behind GitHub (T5c #1534 merged there): the task was T5d. The VM restarted while the user
  answered; the setup's baseline lost, `master`'s CI (#1532) the baseline.
- **The cut** (AI-Q63, the user present): T5d1 the handed-over colour played and the memory
  journaled, no protocol bump; T5d2 the configured computer colours, the offer and the lobby
  (`PROTOCOL_VERSION`). A computer colour's battle sides are the offer's battle computer's (fair
  by default), as the wandering monsters' and the handed-over colours' before.
- **Built** (`h3-protocol`'s `session::game`, `cross-lane`). Each player has a `Mind` (its
  `Memory`, whether it is kept, its seat's stream): `GameSession::computer(bot, seed, out)` takes
  the host's secret seed and gives each colour `Rng::for_stream(seed, StreamId::seat(index))`
  (the env's host draws the same streams from the game's seed). `due` returns `(Actor, command)`
  candidates: in step 1 (a level-up hold) and step 4 (a turn) a handed-over colour's
  (`computer_plays`) first candidate is `choose` on its `Mind` as `Actor::Player`, whatever its
  timers, then the system's `Answer` or `EndTurn` (taken only if the computer has none or the
  engine refuses it; ADR-0030 point 3); without the host's seed the old system steps. Each
  computer command is journaled as `GameEntry::Command(Actor::Player(_), _)`, so a restore re-runs
  it and asks no computer. `GameEntry::Memory(player, bytes)` (the canonical encoding): `keep`
  journals each `Mind` asked since its last entry at the end of a `drive` that left nothing due
  (`!more`: a turn's end, an answer), at a pause (`halt`) and at the host's stop (`flush_time`);
  `rerun` takes it (one that does not decode: a fresh memory; a player the game does not have:
  `Diverged`). In `h3-server`: `whole.rs` passes `computer_seed`; the whole game's journal line
  `Memory { player, memory }` (hex digits), additive (format 2 still, as T16's `Elapsed`);
  `whole/end.rs` drops it from the replay. No version moved.
- **Agent calls (change freely).** The keep's moments: first after every `drive`; measured then
  (a scratch example, release, every seat hosted, Impossible, days 1 to 7): the memory at a turn's
  end is small (War of the Mighty, five players: mean 248 B, at most 276 B; Myth and Legend,
  eight: mean 274 B, at most 347 B), mid-turn up to 19 KB and 35 KB (the selection's danger map),
  and 40 of Myth and Legend's 56 turns run past `DRIVE_STEPS` (64; 44 cuts): kept at every
  `drive`, those mid-turn lines would outweigh the journal's commands. So a cut `drive` keeps
  nothing (the next call goes on at once), a pause and a stop keep what is left; a crash inside a
  cut turn restores the last kept (ADR-0030 point 5: one turn's destinations). A test's bound
  `drive_steps` (`#[cfg(test)]`) cuts a turn. The memory travels as bytes, decoded at the
  restore, so a journal never fails to read on a policy's new version.
- **Tests** (`h3-protocol`'s `tests/game_players.rs`): on the duel map with the original packs,
  player 1 handed over at the start, player 0 playing its seat to day 4: player 1's commands are
  its own (its `EndTurn`s, its heroes' moves; no system `EndTurn`) and each equals
  `h3_sim::computer::Host::next` (player 1 hosted, the same seed) on the same state, the states'
  hashes equal; a memory entry after each of its turns, the last equal to the host's; a reopen
  takes the last memory and plays on with a fresh stream; a memory of another encoding restores
  fresh, one of player 9 diverges; a turn cut at one step keeps nothing, then once at the stop,
  again at a pause (before `Paused`), and the paused journal restores it mid-turn.
  `game_leave`'s level-up hold of a handed-over owner: the computer player's answer.
  `h3-server`: the journal line both ways and its bad digits (`journal/whole.rs`'s tests);
  `whole_leave`'s restart: player 1's own `EndTurn`s and a memory line read back, no system
  `EndTurn`. The other call sites pass a seed.
- **Docs.** `docs/06-security.md`'s leaving seat (`shared/e31-t5d1-security`, #1536); the server
  lane's trap on `drive` and its inbox note.

## T5e1 — the sweep's tool (2026-12-08, increment 5)

- **Start.** A cloud clone; the PC's engine set staged at the start (`maps.tar` the PC's
  `fb1dd29c…`). T5d1's PRs (#1537, #1536) merged. At T5d2's start the agent asked its two design
  points; the user asked why the task is the ai lane's (AI-Q64): T5d2 moved to the server lane's
  inbox with the design points found (the map's computer-only colours and a `[[map]]`'s list, the
  offer's and the listed game's marks, the seats, the start's `drive`, the journal's players),
  the exit's server part now the handed-over colours; T5e cut into its tool (T5e1) and its first
  full run (T5e2). The VM restarted during the setup's baseline (the tools installed); `master`'s
  CI the baseline.
- **The census** (`h3_game::computer::Census`, re-exported): the level-ups and the other
  decisions `choose` answers by `default_answer` (its two `AI-STUB-6` returns) and the errands
  `Errand::resume` drops at a refused step (`AI-STUB-28`). The defaults are counted in the
  memory's `Trace` beside the record (`Memory::defaulted`), the drops in the turn's `Record`
  (`trace::Dropped`, the errand's `Ctx` writes only the record), carried over the turn start's new
  record; `Memory::take_census` takes both. Like the record: counted always, never a choice's
  input, never encoded, hashed or compared (`Dropped`'s and `Trace`'s equality always true), so
  no version moved. `h3_sim::computer::Host::take_census` per hosted player.
- **The tool** (`h3-cli`'s `src/ai/sweep.rs`, `h3 ai sweep <maps>… [--days 28] [--profiles
  base:faithful,base:strict-fixed] [--difficulties 0,1,2,3,4] [--seed 1] [--threads <cores>]
  [--out target/sweep] [--checked] [--hang-s 1800]`; `--summary true` for the summary alone): one
  `Host::every` game per map, profile and difficulty (seed `--seed` + the difficulty: the verify's
  `original_data` example's games at seed 1), on worker threads; each result its own TOML file
  (`<out>/<profile>/d<n>/<map>.toml`, written whole by a rename), a run skipping the games with
  one. A marker (`….started`, the starts counted) before each game: started twice without a
  result, `lost`; a game past `--hang-s` is written `hung` and ends the run (its thread cannot be
  stopped). A panic is `panicked`, a map that does not read or import `unplayable`. Counted per
  game: refusals, stalls, turns past `turn_bound`, with `--checked` the commands that differ on a
  copy of the host, the census (the decisions' kinds by `h3_game::decision`'s variant), and each
  computer turn's wall time (from its player's acting to its turn's end: its battles and answers
  in it): the sum, the count, the worst with its day and player. Where `play` stops the tool falls
  back as the server's `drive` (the system's default answer, else the turn's end) and plays on, a
  turn past its bound ended so; a refused battle command or system step is `stuck`. The summary
  (`<out>/summary.md`, printed): the totals, the decisions' kinds, the games with a problem, the
  turns by map size (mean and worst, the budget's input), every map's row.
- **Checked.** The test (`h3-cli`'s `tests.rs`): its game on the town map equals `play`'s (the
  hash, turns and commands), `--checked` finds nothing, a second run skips it, a marker of two
  starts is `lost`, a file that is no map `unplayable` (both difficulties), the summary's lines
  and the command line's refusals. `h3-game`: the level-up default counted once (no turn in the
  memory), a refused army step's drop counted once with the memory unchanged; `h3-sim`: the
  host's census per seat. A first run (release, two threads): Arrogance, Dead and Buried and Myth
  and Legend at Easy and Impossible to day 3, 6 games in 5 s, no problem, no default, no drop;
  Myth and Legend's computer turns 125 ms (Easy) and 192 ms (Impossible) on average, the worst
  295 ms. The scoped verify with the original data: every step passes but coverage and
  `original-data`, whose debug sweep was stopped after 75 minutes; coverage's only gap of the
  branch (the level-up default's `?`, never `None` with a level-up open) closed, `setup.rs` 953 is
  `master`'s own (the adventure lane's note); the sweep in release by hand: 800 games of the 160
  shipped maps (difficulties 0 to 4, the five month maps to day 28), 28 350 turns, 1 187 727
  commands (61 417 answers, 264 549 battle commands), the longest turn 170, no refusal, stall or
  turn past its bound. `cargo clippy` of `h3-cli` clean. Bench: `computer-turns-towns-36`
  −0.35 % against its baseline file, the rest inside their gates.

## T5e2 — the sweep's first full run (2026-12-08, increment 5)

- **Start.** A cloud clone; the PC's engine set staged at the start (`maps.tar` the PC's
  `fb1dd29c…`, as T5e1's). T5e1's PR (#1548) merged. The VM restarted during the setup's
  baseline (the tools installed; `master`'s CI the baseline). The user (AI-Q65): T5e2 cut by
  profile at first (about three hours each, as estimated at T5), then taken whole once the
  faithful run had taken 52 minutes. No code changed; the tool as T5e1 built it, in release.
- **The runs.** `h3 ai sweep original-data/install/Maps --days 28 --profiles <one> --difficulties
  0,1,2,3,4 --threads 2` (no `--checked`), each profile on its own with nothing else running,
  rerun by a driver script until every game had a result. Faithful: 800 games in 52 minutes
  (21:29 to 22:22), of which 30 minutes one hung game held a thread (`--hang-s 1800`), then a
  second run of 13 minutes for the 267 games left; the games themselves 4 448 s, about 37
  minutes on two CPUs. Strict-fixed: 800 games in 36 minutes in one run (`--hang-s 300`; the
  faithful run's longest game 63 s, Myth and Legend at Impossible), 4 285 s. So a profile to day 28 takes
  about 40 minutes, not three hours.
- **Counts.** 1 599 games played to the end of day 28, one hung. No refusal, stall, turn past
  its bound, defaulted level-up or decision, or dropped errand in either profile. Faithful:
  103 964 computer turns, 4 950 220 commands (346 243 answers, 1 095 919 battle commands);
  strict-fixed: 104 160 turns, 4 912 244 commands (343 439 answers, 1 088 251 battle commands).
  The longest turn 503 frame commands (Battle of the Sexes Allied, faithful, Hard), the next
  265 (Myth and Legend, strict-fixed, Expert), each within its bound.
- **Finding 1: an endless battle** (faithful, Island King Allied, Normal, seed 2; reproduced
  with `h3 ai sweep "…/Island King Allied.h3m" --profiles base:faithful --difficulties 1`).
  On day 25 player 2's hero 54 (Pyre) attacks neutral Wights at (45, 87, 0). After 5 000 battle
  commands the battle is at round 1 661: the hero's last stack, one Psychic Elemental (44 of 75
  hit points), stands on hex 73 and attacks each round; the Wights left, two stacks of 2 and 4
  on hexes 57 and 74, Defend every turn. The elemental's damage is halved against them
  (BAT-DMG-010, mind-immune: at most 14, 20 × 1.45 halved, under a Wight's 18 hit points) and the top Wight regenerates at its turn, so neither side ever loses a creature.
  Nothing bounds a battle's rounds (the engine, `Host::battle`, the sweep's turn bound counts
  frame commands only), so the game hangs. Found by attaching `gdb` to the hung game
  (`Host::battle` called about 4 000 times a second) and a throwaway diagnostic in the sweep
  (never committed). The strict-fixed game at the same seed differs before day 25 and plays
  through. Open: whether the original's battle ends there (a round guard, the computer's
  retreat, the neutral side's stand read in `h3-battle-ai`, the battle lane's); T5f1.
- **Finding 2: a hang costs the run.** A game that never ends holds its thread for `--hang-s`
  and then ends the run; a battle's own bound in the sweep would record it as a problem and go
  on (T5f1).
- **Finding 3: the times** (wall time per computer turn, two games at once on two CPUs; ADR-0030
  point 13's interim budget 50 ms):

  | size | faithful mean | worst | strict-fixed mean | worst |
  |---|---|---|---|---|
  | S (36) | 10.0 ms | 319 ms (Good to Go, Hard, day 17) | 9.6 ms | 161 ms |
  | M (72) | 31.5 ms | 411 ms (Wings of War, Impossible, day 9) | 29.7 ms | 599 ms (And One for All, Expert, day 28) |
  | L (108) | 52.4 ms | 439 ms (Peaceful Ending, Easy, day 16) | 50.1 ms | 441 ms |
  | XL (144) | 92.9 ms | 611 ms (Myth and Legend, Impossible, day 23) | 91.5 ms | 516 ms |

  41 maps average over 50 ms over both profiles (every XL map but two, most L maps, five M
  maps); Myth and Legend 211 ms, Race for Ardintinny 131 ms, War of the Mighty 111 ms. The
  budget per map size is T5i's (its sweep on the final code).
- **Cut** (the user's checkpoint is T5i's): T5f1 the endless battle and the sweep's battle
  bound; T5f2 the 503-command turn read (a loop inside its bound, or a long legitimate turn).

## T5f1 — the endless battle (2026-12-09, increment 5)

- **Start.** A cloud clone; the PC's engine set staged at the start (`maps.tar` as T5e2's); the
  PC's clone was behind GitHub (T5e2 merged), so the task was read from the clone. The VM
  restarted while the user answered the second question (8 hours; files kept, the branch pushed
  after it). The user (AI-Q66, two rounds): the round-30 rule for every battle with no human
  side, built `cross-lane` this session; the sweep's colours all computers.
- **The battle reproduced** (a throwaway example, never committed): on Island King Allied
  (faithful, Normal, seed 2) player 2's hero 54 attacks five stacks of five Wights on day 25; from
  round 3 its last stack, one Psychic Elemental on hex 73, attacks each round and strikes both
  adjacent Wight stacks (2 and 4) for at most 14 (BAT-DMG-010's halving against the undead) under
  a Wight's 18 hit points, the top Wight regenerates, and both Wight stacks defend every turn
  (the battle AI's walker scores the attack below 0). The hero casts once (round 1) and has no
  retreat to make. One Psychic Elemental against Wights 2 and 4 without heroes stalls past round
  200 on every seed (1 to 5), two elementals win by round 5: the regression test's setup.
- **The original** (read whole: `battle_winner` 0x4762F0, `battle_sim_finish_stacks` 0x476200,
  `sim_battle_finish` 0x427210; the battle loop's call 0x4743B8): it fights no battle with no
  human side (`ai_quick_battle`, survey §3.6 row 1), and a hidden (Quick Combat) battle is tested
  at each `battle_winner` call: hidden and the round counter above 30 (the counter is 1 in the
  first round; the loop calls `battle_winner` after `round_start`, so the first test past 30 is at
  round 31's start), both armies as they stood at the start (+0x54C4) are fought again by the
  simulation (two draws, side 0 first; side 0 with the town and the tile, side 1 with the tile and
  no town; the copies' survivors; each hero's spell points from its side's), then every battle
  stack with a count above 0, not a war machine, from an army slot takes its slot's count, a 0
  the dead flag, no death routine; then `battle_is_over`. The map entry of 0x427210 said the
  tile was side 0's only: corrected. The wiki is silent; Gus Smedstad's posts of January 2000
  confirm the computer's simplified battles (row 1), nothing on round 30; VCMI not compared.
- **Built.** BAT-END-004 (`h3-battle`'s `hidden.rs`): `BattleState::hide(setup)` keeps the
  setup's armies, heroes and the siege's fort (`hidden: Option<Arc<Hidden>>`, one pointer a
  clone; hashed only when set, so no battle's hash moved and the state hash version stays);
  `combat::check_end` takes the ruleset and runs `hidden::finish` first when `hidden::due` (hidden,
  round above `HIDDEN_ROUNDS`, not over): two draws of the battle's stream (`range_inclusive(75,
  125)`, the factor `X87::ratio(n, 100, SINGLE_BITS)`), `estimate::side` for each side (the
  attacker against the fort, both on the battle's battlefield and anti-magic garrison; each hero a
  copy of the setup's with the battle's spell points; its book's spells), `estimate::run`, the
  heroes' spell points (`Side::mana`, new), the living army stacks' counts, an emptied one through
  `created::died`. No event for the counts. GAM-BAT-016 (`h3-game`'s `state/battle.rs`): a battle
  from the map with no human side is hidden at its start. The engine's differences, recorded in
  the rule: a hero's available spells are its book's; a retreat in such a battle past round 30
  ends it without the simulation. Agent's call (change freely): the inputs kept from the setup
  rather than read from the map at the end (the battle reads no adventure state; equal but for a
  bookless hero's Earthquake).
- **The sweep** (`h3 ai sweep`): `--battle-rounds` (default 100): a battle command past it ends
  its game, `endless`, `long_battles` counted (T5e2's finding 2); its sink counts the battles that
  ended past round 30 (`simulated`); every colour a computer (`sweep::computers`, AI-Q66: the
  import counts a colour a human may play as human, GAM-BAT-010, so T5e2's endless battle, player
  2's on Island King Allied, had a "human" side and stayed fought until then). New result fields
  default to 0 in older files.
- **Tests.** `h3-battle`'s `tests/hidden.rs` (the simulation's counts and spell points against
  `estimate`'s on the start's armies, a dead stack and the Ballista kept, round 30 untouched, a
  battle not hidden untouched and its hash as before, a played-out stalemate ended at round 31);
  `h3-game`'s `a_battle_with_no_human_side_is_hidden`; `h3-sim`'s
  `the_endless_battle_of_the_sweep_ends_at_round_31_when_hidden` (the original battle AI on both
  sides: round 101 fought, 31 hidden, seeds 1 to 3); `h3-cli`'s
  `a_battle_past_the_sweeps_bound_ends_its_game`. The tests of `h3-battle`, `h3-battle-ai`,
  `h3-game`, `h3-sim`, `h3-cli`, `h3-server` and `h3-protocol` pass; clippy clean on the four
  touched crates. Bench: `computer-turns-towns-36` −0.35 %, `random-rollouts-full` +0.15 %
  (inside their gates; the fixture map's colours keep their flags, so its battles are not hidden).
- **The sweep on the final code** (`h3 ai sweep original-data/install/Maps --days 28 --threads 2
  --hang-s 900`, both profiles, every difficulty, every colour a computer; one run of about 95
  minutes, a benchmark and clippy beside it for about 25 of them): 1 600 games played to day 28;
  no refusal, stall, turn past its bound, battle past its bound, default or drop. Two battles
  ended by the simulation (faithful: Search for the Grail at Hard, Elbow Room (Allies) at
  Impossible). Faithful 104 160 turns, 4 402 133 commands (297 043 answers, 784 867 battle
  commands), the games 6 782 s; strict-fixed 104 160 turns, 4 372 823 commands (299 274
  answers, 766 587 battle commands), 6 258 s. The longest turns 377 frame commands (Merchant
  Princes Allied, faithful, Expert), 373 (Back For Revenge, strict-fixed, Impossible), 324, 281;
  T5e2's 503 (Battle of the Sexes Allied, faithful, Hard) is 71 now. The mean computer turn by
  map size 18.3, 50.6, 73.3 and 125.5 ms (worst 445, 892, 1 042 and 1 092 ms; Pandora's Box,
  strict-fixed, Impossible, the worst): above T5e2's (10.0, 31.5, 52.4, 92.9), the games all
  computers' now (fewer commands, longer turns) and the run shared its CPUs for a quarter of its
  time; T5i measures the budget's times on a quiet machine.
- **Next:** T5f2 reads the longest turn of this sweep (377, Merchant Princes Allied, faithful,
  Expert) in place of T5e2's 503: a loop inside its bound or a long legitimate turn.

## T5f2 — the sweep's longest turns (2026-12-09, increment 5)

- **Start.** A cloud clone; the PC's engine set staged at the start (`maps.tar` as T5f1's); the
  PC's clone was behind GitHub (T5f1, #1572, merged), so the task was read from the clone. The
  setup's baseline stopped for `master`'s CI (green on T5f1's merge). The user (AI-Q67, one round):
  §5.5 #87 a slip, its fixed side the exchange's value netting the shed.
- **The turns read** (a throwaway dump in `h3 ai sweep`, never committed: with an environment
  variable, each turn of at least n frame commands printed at its end with each command, the
  mover's points and both armies of an army move). 377 (faithful, Merchant Princes Allied,
  Expert, seed 4): day 22, player 1's hero 5 meets hero 12 at (43, 14) 18 times; each meeting
  moves the whole army to the larger sum and the artifacts after it, which turns the sums, so the
  next moves all back: §5.5 #86, kept in faithful (its row: "not seen in faithful" corrected).
  373 (strict-fixed, Back For Revenge, Impossible, seed 5): day 24, player 1's hero 33 (Walking
  Dead, Troglodytes, Harpies) and hero 34 (a Castle army and 17 Skeletons) visit each other 57
  times (hero 33 28 times, 65 points each from 1 900; hero 34 29 times): five moves a meeting that
  leave both armies as they were. The taker (hero 34, the larger sum) sheds the Skeletons (morale-bad in the Castle army,
  no stack alone in its alignment to replace: worth 0), takes the Harpies (924), then the
  Skeletons back over the Harpies, now alone in theirs (1 020 − 924); the value
  (`ai_army_exchange_value`, the visitor's "above, the other's whole exchange") sums the steps'
  gains, the Skeletons' 1 020 times the advantage over 40, and nothing for the shed: §5.5 #87, new.
- **Blind re-read** (Q30; a fresh agent, four neutral questions on 0x42C4A0, 0x42C5B0 and
  0x42C280): the value is the steps' gains alone (accumulated at 0x42C594; the shed's result
  unused, 0x42C576); the shed puts a stack whose marginal value is not above 0 into the other army
  (0x42C63C), its stop tests equalities; the step scans the other army whole with no stack
  excluded (0x42C2A9) and values each on the army as it stands; so a shed stack can come back and
  its gain is counted. All as the port reads them.
- **Built** (`computer/armies.rs`, CPU-ARM-004): `Plan::exchange_value` keeps the army before the
  shed; without AI-QUIRK-1 its sum starts at minus `Plan::shed_loss` (each shed stack's AI value
  times its count's low 16 bits, times the advantage over 40, rounded up, so the steps' gains,
  each rounded down and never above the value they put in, net no more than the army's change)
  and ends at least 0. The exchange carried out (`Exchange`) unchanged: a meeting the value no
  longer seeks does not happen. Its four callers (a meeting, a map garrison, a town's exchange
  value, a hired hero's prospects, whose value is unused) all read the fixed side.
  `POLICY_VERSION` 21; `Memory` unchanged.
- **Tests.** `armies/tests.rs::ai_quirk_1_an_exchange_that_takes_a_shed_stack_back_counts_it_or_nets_it`
  (the test core: three shooters of one town and an undead meet a lone stack of another town: 60
  with the flag, 0 without, the armies as they began; the advantage 7: 10 against 10 − 11, so 0;
  with an Angel first, 560 against 500, the Angel). `h3-game`'s computer tests and `h3-sim`'s
  pass. Scoped verify (`--scope ai --with-original-data`): every step passes but coverage, 118
  lines and regions of `master`'s own (`facts.rs` 191 to 281, the map-client lane's
  `FactsInputs`, reached only by `h3-protocol`'s tests: its inbox; `setup.rs` 953 as at T5e1);
  bench inside its gate (the workload plays faithful); the original-data step stopped after an
  hour in debug beside the sweep (its example's games are the sweep below, in release).
- **The sweep on the final code** (`h3 ai sweep original-data/install/Maps --days 28 --threads 2
  --hang-s 900`, both profiles, every difficulty; with the dump at 200; faithful's games of
  difficulties 0 to 2 from a run on `master`'s code, which plays faithful alike; the scoped verify
  beside it the whole time, so its times are not the budget's): 1 600 games to day 28, no
  problem, default or drop. Faithful as T5f1's to the command (104 160 turns, 4 402 133
  commands, 297 043 answers, 784 867 battle commands, two simulated ends); strict-fixed 104 160
  turns, 4 359 479 commands (T5f1's 4 372 823), 297 719 answers, 769 645 battle commands, none
  simulated, the longest turn 164 (T5f1's 373; Back For Revenge at Impossible 114). Every turn of
  200 commands or more is faithful's, and a slip: 377 and 271 (Knight of Darkness, Impossible, day
  14) and 233 (Wings of War, Impossible, day 25) #86; 210 twice (Realm of Chaos and Realm of
  ChaosA, Impossible, day 9: a Tower army shedding 18 Zombies, taking 34 Troglodytes, the Zombies
  back over them, 22 meetings) #87.
- **Next:** T5g (the Grail), ready since E09's T82 merged.

## T5g — the Grail (2026-12-09, increment 5)

- **Start.** A cloud clone; the PC's engine set staged at the start (the four LODs, the
  executable, `maps.tar`, `extracted.tar`); the PC's clone was in step with GitHub. The VM
  restarted during the setup's baseline: `master`'s CI (green on T5f2's merge) the baseline.
  AI-Q68 had settled T5g whole; the reading raised three points, asked at once (AI-Q69, two
  rounds): the Obelisk's value ported here (AI-STUB-20 narrowed), the pick's cell from the
  engine's reads with a stub (AI-STUB-41), §5.5 #88 a slip (its bounds part after the re-read).
- **Read whole:** `puzzle_map_compute` 0x52C9B0 (the gate; the 19 × 17 mask cleared under each
  covered piece's picture by `puzzle_mask_piece` 0x52C8B0, a tile's centre pixel; the grid of
  16-byte cells, column-major, placed by `puzzle_origin` from the Grail's true tile and filled by
  `puzzle_cell_build` 0x52C770: the tile's object class and offset to its anchor, terrain, river,
  road, the dig's test, the Grail's mark; the pick; the 5 × 5 refinement), `puzzle_target_pick`
  0x52CF10 (the placements matched against the explored map: a mismatch drops one, the most
  matches win, more than two near-ties none), the candidates' Grail step 0x42F35A..0x42F54E, the
  walk's dig 0x42FF14..0x42FFFC, `hero_dig`'s three computer refusals (each clears +0x39), the
  refresh `player_puzzle_target_refresh` 0x4BAED0 (after a computer's first Obelisk visit, after
  any dig). The pick is no hidden read beyond the view's own placement: it infers where the view
  lies from the tiles it shows, as a human does; the refinement reads the grid as if the pick
  were the view's (9, 8), so a wrong pick reads wrong cells (ported as read).
- **Blind re-read** (Q30; a fresh agent on a copy of the map with every summary blanked, five
  neutral questions on 0x52CF10): as read, the rows from r0 in every column confirmed (#88), and
  two finds of its own: the right and bottom bounds one tile short (a placement whose cells reach
  the last column or row never tried: part of #88, AI-Q69) and the bottom bound using the map's
  width (0x52D0B3; every map square, ported as read).
- **Built** (`computer/grail.rs`, CPU-STA-009): the gate as percents of the part's pieces
  (exact for the original's f64s), the grid from the engine's view (`crate::puzzle`, its
  rectangles standing in for the pictures' pixels, TWN-PUZ-002) and `puzzle_origin`, the cells
  (`Cells`: 0x505610's walks over the objects still on the map, the topmost the last in order,
  a typed object's type or a decoration's scenery for its class, AI-STUB-41), `pick` and `refine`
  as pure functions; no reseed (ADR-0030 points 5, 8; X1 at T5h). The record keeps `Grail
  { target, visited }` (memory v17): the turn start computes it; `walk::visit` refreshes it when
  the team's Obelisk count is not the record's (within the computer's turn only its own first
  visits raise it). The candidates' Grail step (`Planner::grail`, CPU-PLN-009), the walk's dig
  (`Phase::Dig`, `Phase::Dug`, CPU-WLK-012: the engine's `Dig` where it accepts it, else the
  target cleared; fewer points, the points 0), the Obelisk's value (`Class::Obelisk`,
  `visits::obelisk`, CPU-OBJ-013). `POLICY_VERSION` 22. AI-STUB-15 lifted; AI-STUB-32 (the town
  visit's Grail build) is buildable since E09 T83 and left for its own task.
- **Tests.** `grail/tests.rs` (the pick and refinement on maps of digits: the unique placement,
  none in sight or explored, the ties, #88 both ways for the rows and the last column; the target
  on a 10 × 10 game of the town fixture with a puzzle of 5 × 5: none without a mark, on Easy or
  without the Grail, the Grail's tile after one of two Obelisks at Normal; the cells' walks and
  offsets), the planner's (`the_grail_target_is_a_candidate_reached_free_and_not_claimed_more_cheaply`),
  the walk's (the dig, its refusal, fewer points; the refresh after a first Obelisk visit), the
  Obelisk's value; the memory's encoding (v17, the edits' offsets).
- **Verify** (`--scope ai --with-original-data`): every step passes but coverage (the Obelisk's
  arm of the object value's switch, then covered by a test through it; the rest `master`'s own:
  `facts.rs`, `setup.rs` 953, as at T5f2) and the bench: `computer-turns-towns-36` -7.64 %, which
  is `master`'s own drift (`master` at T5g's base 23 446 431 928 Ir, the same games: the map has no
  Obelisk; T5g -0.10 % against it; E09 T83's Grail building in the computer's morale is the merge
  since T5f2's measure that touches this map's values): re-baselined, the reason in the workload.
- **The sweep on the final code** (`h3 ai sweep original-data/install/Maps --days 28
  --difficulties 3,4 --threads 2 --hang-s 900`, both profiles: Expert and Impossible, where the
  target is computed from the first piece; Normal and Hard need a half and a quarter of the
  pieces, Easy never; the Obelisk's value moves every difficulty's games, left to T5i's sweep):
  640 games to day 28, no stall, default or drop; one battle ended by the simulation; 83 328
  computer turns; the mean turn 14.1 ms (36), 41.7 (72), 65.3 (108), 116.7 (144), the worst
  608.2 ms (Divided LoyaltiesA, faithful, Impossible). **One refusal** (T5f3 cut): Island King,
  faithful, Expert, day 25, player 6: hero 20 from (23, 9) with 318 points walks a stretch of
  three steps toward an unexplored tile (value 100; its Grail target none), (22, 9), (21, 8) and
  (20, 8), which the search priced 100 each (the fogged tiles' assumption); (21, 8) is Cursed
  Ground on dearer terrain, and the engine leaves the hero 0 points there, so it refuses the
  move (`TooFewPoints { step: 2 }`). `master` at the branch's base plays that game without it (the
  game differs from day 1 on: the Obelisks' value). A latent mismatch between the walk's
  stretches and the engine's price of a step into the fog, reached by T5g's games, not by its
  code (found with a throwaway dump in `h3 ai sweep` and the walk, never committed).
- **Next:** T5f3 (the stretch into the fog), then T5h (trace T-B with X1).

## T5f3 — the walk's stretch priced as the engine moves it (2026-12-09, increment 5)

- **Start.** A cloud clone; the PC's engine set staged at the start (the four LODs, the
  executables and DLLs, both `.snd`, the videos but `VIDEO.VID`, `maps.tar`, `extracted.tar`, the
  40 MP3s); the PC's clone was in step with GitHub. The setup's baseline stopped for `master`'s
  CI (green at T5g's merge and after).
- **The finding read again.** T5g's refusal reproduced in 10 s (`h3 ai sweep "Island King.h3m"
  --days 28 --profiles base:faithful --difficulties 3`) and dumped (a throwaway print in
  `Walk::stretch`, never committed): hero 20 from (23, 9), 318 points by the overlay (the state's
  320), **flying** (Angel Wings: the nodes marked Fly, the walk's cast already had); its stretch
  (22, 9), (21, 8), (20, 8): two blocked tiles crossed (no place), then a place; the search's
  costs 490, 590, 690 from 390. **Every tile was explored** (T5g's record said fog: the
  destination beyond, (19, 8), was the only one not). The engine's price from 320: 100 to
  (22, 9); the diagonal to (21, 8) 141 (the search priced it 100: its diagonal window is the
  points it had left when it searched, ADV-MOV-005); (21, 8) is Cursed Ground, so the drop after
  the step (ADV-MOV-006, under `ADV-QUIRK-17` without the wings' price) takes the 79 left to 0;
  the third step refused (`TooFewPoints { step: 2, cost: 100, points: 0 }`). The search never
  drops (0x4B2300, ported as read).
- **The original** (the map's readings at T1a1c and T2j, `ai_hero_walk` 0x4302B9..0x4302E5
  re-read): the walk's last-step test compares the search's costs (the next node's less the one
  stood on) with the hero's **live** points (+0x4D, 0x4302C4); `ai_hero_step` then calls
  `hero_move_step`, which prices the step live (0x4B18C0 at the points left) and refuses one it
  cannot pay (0x480864: the points 0, the walk's end). So the original's flyer crosses (22, 9),
  stops over (21, 8) with 0 points, and its next step is refused there: it stays over the blocked
  tile, a stand the engine refuses (a move ends on no pass).
- **The user (AI-Q70):** the live price from the engine, a public read-only query `cross-lane`.
  **Built:** `h3_adventure::AdventureState::move_points` (`state/walk.rs`): `MoveHero`'s plan from
  given points, the points after each step taken, or `MoveHero`'s error (`TooFewPoints` the first
  step not paid); `plan_move` takes `(record, start)` (its callers `None`). `Walk::stretch`
  (CPU-WLK-003): the stretch priced from the original's points (the overlay's, CPU-WLK-011) and,
  when they differ, from the state's own as the engine takes the move; a step not paid: the points
  0, the walk's end, nothing moved (a walker's stretch is its one step, so exactly the original; a
  flyer's crosses tiles it cannot stand on: `AI-STUB-24` widened, its lift E12's increment 4);
  another error goes to the engine as before (none expected, so a bug shows in the sweep). The
  last-step test at each node of the stretch on the live points (inside a flight it ends the walk
  at the stretch's end: `AI-STUB-24`). `POLICY_VERSION` 23; the memory unchanged.
- **Tests.** `h3-adventure`: the query's points equal `MoveHero`'s, a short start names the
  unpaid step (the drop), the diagonal priced at the given points (141 from 241, 100 from 141),
  the other errors, nothing written. `h3-game`: T5f3's shape (a winged hero's diagonal over a
  blocker the search priced 100: from 200 the walk ends with the points 0, from 241 the flight),
  another refusal given as is; the last-step test at a node crossed; the replan test's step of 50
  below 100 points now a trail's 70 (the computer fixture's adventure part gains the trail, on no
  map of its).
- **Bench:** `computer-turns-towns-36` 23 459 465 628 Ir against `master`'s 23 457 589 751 at the
  branch's base (+0.008 %; both +0.15 % on the file's baseline, `master`'s own drift): not
  re-baselined.
- **The sweep on the final code** (`h3 ai sweep original-data/install/Maps --days 28
  --difficulties 3,4 --threads 2 --hang-s 900`, both profiles, as T5g's): 640 games to day 28,
  **no problem** (no refusal, stall, turn past its bound or battle past its rounds), no default or
  drop; one battle ended by the simulation; 83 328 computer turns (T5g's count). Island King
  (faithful, Expert) plays to day 28. Its turn times are not comparable: the scoped verify ran on
  the same two CPUs beside it (mean 152 ms; T5i's sweep measures them).
- **Verify** (`--scope ai`; the original data's step replaced by the sweep, as at T5g: its
  release run by hand was cut by the VM's restart after 45 minutes): every step passes but
  `check-lane` (`cross-lane` by design; `--cross-lane` passes), coverage (51 regions, all
  `master`'s own: `facts.rs`, `setup.rs` 953, as at T5f2 and T5g) and the bench:
  `legal-towns-36` (the adventure lane's) +2.08 %, of which `master` at the base +1.94 % (its own
  drift) and the branch +0.13 % on it, an inlining shift in the town market's answers with no code
  of the branch in the count. The adventure lane re-baselined it for the same drift (E12 T15a,
  #1596); after `master` merged in, the branch +0.00 % on it, `computer-turns-towns-36` +0.15 %
  (`master`'s drift): nothing re-baselined.

## T5h — trace T-B with X1, the Grail's build, the computer's movement bonus (2026-12-10, increment 5)

- **Start.** A cloud clone; the PC's engine set staged at the start (the PC left within the hour);
  the Wine harness set up (`clients/capture/setup.sh`); the setup's baseline lost to a VM restart,
  `master`'s CI (green at #1601) the baseline. The VM restarted four times in the session (files
  kept). AI-Q73 (the user): T5h whole, with sub-agents, AI-STUB-32 inside it.
- **AI-STUB-32 lifted** (CPU-TWN-025): `ai_town_visit` 0x5253D0 at 0x5253DD..0x525447 read again:
  the visitor alone carrying the Grail (`hero_has_artifact` 2 at 0x5253E5), building 26 not built
  (0x5253EE..0x52540C), `town_building_allowed` 0x5C12A0 (0x525412): the building at once, then
  `victory_grail_test` 0x5F1EF0. The port: the visit's first stage queues the human's
  `TownCommand::Build` when the hall offers it; the owner's test a stage of its own after it
  (memory v18). The original also builds in an ally's town (no owner test); the engine's computer
  visits only its own (the asymmetry in CPU-TWN-025's text). `POLICY_VERSION` 24.
- **Trace T-B** (`experiments/specs/E31-trace-b.toml`): T-A's map at Expert with a Grail (3, 10)
  (radius 0) and Obelisks (4, 5) and (30, 2) (Red's pocket: one visit uncovers 18 of 48 pieces).
  `h3 ai trace` prints the record's Grail (the start's target and Obelisk count, each refresh, each
  dig; read through `Memory::grail`, a read for tools) and each player's kind. The harness
  (`xdd.c` section 12, 15 hooks): `player_puzzle_target` at 0x4298FE with X1's seeds (the C
  runtime's per-thread seed through the TLS index 0x6900C0, `set_random_seed`'s 0x67FB94), its
  refresh at 0x4A9930 and 0x40F153, `hero_dig` at 0x42FFF2; `h3trace.py run --trace b` (Expert
  checked, the Grail's place read and checked, the engine's kind and the day's points it gives
  written with the other setup draws), `diff` rows for the target, the refreshes, the dig, the
  building and X1; `--no-ai-bonus` a diagnostic. Seven days since the build stands on day 6.
- **X1** (design §2): on every day, both seeds and the diagnostic run the seed after the turn
  start's `player_puzzle_target` is the reading's: colour × 424 909 + 423 869 = 1 273 687 for Tan
  while no piece is uncovered (0x4BB072), after the Obelisk the Grail tile's 10 × 81 901 + 3 ×
  67 843 + 79 451 = 1 101 990 and its two draws, 3 974 779 984 (0x4CEAEF), and no reseed once the
  Grail is dug. AI-Q71 (the user): recorded, not reproduced (survey §5.5 #61).
- **The differences, in order.** (1) Day 1: the original's computer heroes walk 75 points more at
  Expert (`hero_max_land_movement` 0x4E4990), the adventure lane's inbox since T5a. AI-Q72 (the
  user, two rounds): built here `cross-lane`, the colour limit a fix-optional quirk (below). (2)
  With `--no-ai-bonus`, day 3: a hero standing on its Grail target dug though its search rated
  another tile higher: the original's planning lifts the hero off its tile (`hero_select` 0x417B20
  from `ai_hero_turn` 0x52634C), so the target is not near and its field reads what lies under it;
  ported (CPU-PLN-006, CPU-PLN-009), `AI-STUB-42` (the selected hero shown again after a stop).
  (3) With the bonus, day 3's turn start: no target in the engine, (3, 10) in the original. The
  engine's grid was the human puzzle view's (TWN-PUZ-002: each covered piece a rectangle, 65
  tiles in sight); the original's `puzzle_map_compute` 0x52C9B0 starts with every tile in sight
  and `puzzle_mask_piece` 0x52C8B0 clears the tiles whose centre pixel lies on a covered piece's
  drawn pixels (111 in sight): its pick found (3, 10) alone, the engine's three near-ties. AI-Q74
  (the user): the masks harvested here `cross-lane`.
- **The movement bonus** (AI-Q72): the kind drawn at the new game, `random_between(0, 2)` for a
  computer colour before its starting row, a human's 3 (`new_game_heroes` 0x4C01C4..0x4C0223, no
  map byte read; GAM-SET-005, `h3-game`'s `start.rs`), kept in the adventure state's static map
  (`AdventureState::kind`); the bonus last on land and at sea wherever the original reads 0x4E4990
  (`AdventureState::computer_points`, the difficulty row's `computer_movement` in the adventure
  pack; ADV-MOV-014, ADV-MOV-001 amended); a colour handed to the computer later has kind 3 (the
  seats' human flag follows the hand-over and take-over; GAM-END-008, -009 amended). AI-QUIRK-6
  (`quirk.adventure.computer_bonus_first_six_colours`, `QuirkFlag(87)`, #1611 merged): Teal and
  Pink without it in `faithful`. Adventure state hash v35, adventure part v33.
- **The masks** (AI-Q74): `h3-harvest` reads each `puz*.pcx`'s pixels and writes, per faction and
  piece, `covers`: the 19 × 17 view tiles whose centre pixel lands on a drawn pixel at the piece's
  place (row bitmasks, in `[town.puzzle]` of `packs/base` and `packs/ab`; TWN-HBL-002); the pack's
  field optional (else the rectangles); town ruleset part v13. `grail.rs`'s grid the original's
  (CPU-STA-009). The human view (TWN-PUZ-002) unchanged; the town lane told.
- **T-B at the end:** days 1 to 7 equal on every row (0 different; the two original runs agree
  event for event). The Grail on both sides: the Obelisk on day 2 (target (3, 10)), the target at
  the starts of days 3 and 4, hero 5's dig on day 4, the Grail's building on day 6. Rule sources:
  CPU-STA-009, CPU-PLN-009, CPU-WLK-012, CPU-TWN-025 and ADV-MOV-014 gain the trace as an
  `observation`. The outputs stay in `target/e31-t5h/` (never git).
- **Bench** (the ai and adventure lanes' 50 workloads against `master` 9dd5e56): every one inside
  the gate, none re-baselined; the bonus is read once per search (reach-* −0.02 to +0.04 %
  against `master`), `computer-turns-towns-36` +0.11 % against `master`; the fork-* workloads and
  `manage-army-12` sit 1.2 to 1.7 % above their files on `master` itself (its drift, the adventure
  lane's files).
- **The sweep on the final code** (`h3 ai sweep original-data/install/Maps --days 28
  --difficulties 3,4 --threads 2 --hang-s 900`, both profiles, as T5g's): 640 games to day 28,
  **no problem** (no refusal, stall, turn past its bound or battle past its rounds), no default or
  drop, no battle ended by the simulation; 83 328 computer turns (T5g's count). Its times ran beside
  the bench's callgrind and the re-record on two CPUs, so they are not the budget's: the means
  30.3 ms (36), 91.9 (72), 134.8 (108), 244.7 (144), about twice T5g's, the worst 1 642.6 ms
  (Peaceful Ending - Allied, faithful, Impossible, day 26). T5i's sweep measures them alone.
- **Re-recorded** (after the bench): the 177 adventure goldens from their own commands (only the
  part hashes, the state hash version, the checkpoints and the final hashes moved; none rejected,
  no game changed beyond them: the 26 with computer colours play scripted commands),
  `h3-server`'s `army-dialog-s1` pins, both bot records (only the `engine` line's adventure part
  hash). The server lane's `QUEUE.md` still quotes the old `army-dialog-s1` hashes (its file).

## T5i — the close: the sweep, the budget per map size, the stubs' list, the exit (2026-12-10, increment 5)

- **Start.** A cloud clone at `master` b544cd8 (T5h's #1620 merged, E09 T88 after it); the PC's
  engine set staged at the start (`maps.tar` the PC's `fb1dd29c…`); the setup's baseline stopped
  once its tools were installed (`master`'s CI the baseline), so the sweep ran alone. The user
  (AI-Q75): T5i whole, one pull request (`cross-lane`: ADR-0030 and the README are shared), with
  sub-agents used efficiently (one, for the stubs' audit, read-only beside the sweep). No code
  changed. Merged in after the sweep: `master`'s #1622 (two town flags nothing reads yet) and
  #1623 (E12 T18b, the Seer's Hut's value and answer `cross-lane`, CPU-OBJ-015; no shipped map
  types a Seer's Hut before E12 T19, `POLICY_VERSION` still 24), so the sweep's games stand.
- **The sweep.** `h3 ai sweep original-data/install/Maps --days 28 --profiles
  base:faithful,base:strict-fixed --difficulties 0,1,2,3,4 --threads 2 --hang-s 300` in release,
  nothing else running but the sub-agent's greps for its first five minutes: 1 600 games in one
  run of 83 minutes (4 968 s; the games 4 946 s faithful and 4 972 s strict-fixed, the longest
  57 s). Every colour a computer (since T5f1), so the times are not T5e2's.
- **Counts.** 1 600 games played to the end of day 28; no refusal, stall, turn past its bound,
  battle past `--battle-rounds`, battle ended by the simulation, defaulted level-up or decision,
  dropped errand. Faithful 104 160 computer turns, 4 457 469 commands (291 592 answers, 793 108
  battle commands), the longest turn 395 frame commands (Hoard, Impossible: faithful's slips,
  T5f2); strict-fixed 104 160 turns, 4 439 520 commands (290 077 answers, 780 771 battle
  commands), the longest 239 (The Great Race, Hard).
- **The times** (wall time per computer turn, two games at once on two CPUs):

  | size | maps | faithful mean | strict-fixed mean | slowest game's mean | worst turn |
  |---|---|---|---|---|---|
  | S (36) | 32 | 12.4 ms | 12.4 ms | 36.7 ms (Good to Go, strict-fixed, Impossible) | 358 ms (the same game, day 19) |
  | M (72) | 71 | 37.6 ms | 37.1 ms | 138.4 ms (Divided LoyaltiesA, faithful, Impossible) | 601 ms (the same map, strict-fixed, day 26) |
  | L (108) | 38 | 56.1 ms | 58.3 ms | 179.4 ms (Noahs Ark, strict-fixed, Impossible) | 759 ms (Peaceful Ending - Allied, faithful, Impossible, day 26) |
  | XL (144) | 19 | 98.2 ms | 97.0 ms | 256.1 ms (Myth and Legend, strict-fixed, Impossible) | 831 ms (Pandora's Box, strict-fixed, Expert, day 27) |

  The cost grows with the difficulty, Impossible about 2.5 times Easy (XL 54 to 145 ms, S 7 to 18 ms). The
  slowest maps by their mean over ten games: Myth and Legend 173 ms, Race for Ardintinny 147,
  Pandora's Box 141 (XL); Peaceful Ending - Allied 94, Noahs Ark 93 (L); Hoard 78, Divided
  LoyaltiesA 76 (M); Good to Go 23 (S). Over the interim 50 ms a game's mean: 96 maps; over a
  flat 100 ms: 34 (17 XL, 13 L, 4 M).
- **The stubs' list** (a sub-agent, read-only: each entry's `where`, its code marks, its lifting
  condition on `master`): 24 open; AI-STUB-10's `where` `start.rs::recorded` (`record` is a test
  helper); nine reasons made current (-5 and -39 E12's increment 4 by its decision 27, their epic
  E12; -6 the Seer's Hut the computer's own since E12 T15a; -20 the hut typed since E12 T14a;
  -36 decided by the town lane, TWN-QUIRK-40; -37 increment 4 closed without them; -19, -22 and
  -34 met by E09's increments 7 and 8, their epic E31). Ready to port: AI-STUB-40 (`merged_visitor`
  since E09 T87), -19, -34 and -22 (AI-Q76: increment 6's first tasks). Lifted ids left in
  comments only (11, 12, 15, 23, 26, 32: "lifted" notes, no marks). Stale comments in other
  lanes' paths, left to them: `h3-adventure/src/search.rs:28` (the gate), `h3-map-view`'s
  `creature.rs:28` (the Grail structure).
- **The checkpoint** (AI-Q76, the user): the budget per map size with every game held: each
  game's mean turn at most 50 ms (S), 160 ms (M), 200 ms (L), 300 ms (XL), no turn over 1 s, on
  every shipped map to day 28 at any difficulty in either profile, as the sweep measures it;
  held by this sweep, no optimisation due; the gated workload `computer-turns-towns-36` the
  regression guard of each change (unchanged here), the sweep checks the budget at each later
  increment's close (ADR-0030 point 13 amended). Increment 5 closed; the four ready stubs first
  in increment 6.
- **Increment 5's exit** (no refusal, fallback outside the stubs, stall or turn past its bound
  on any shipped map to day 28 at any difficulty in either profile; the budget held per map
  size; the env's computer seats and the server's handed-over colours built; T-B's and X1's
  results recorded): this sweep and its census; the budget above; T5c and T5d1 (the server's
  configured colours the server lane's, AI-Q64); T5h. **Met.**

## T6a — increment 6 refined; the siege's merged visitor and the town exchange (2026-12-10, increment 6)

- **Start.** A cloud clone at `master` b6f3b34 (T5i's #1628 merged); the PC's engine set staged at
  the start (`maps.tar` the PC's `fb1dd29c…`); the setup's baseline stopped once `master`'s CI ran
  on the same code (its coverage and replays green, the rest running). **AI-Q77** (the user):
  increment 6 cut T6a to T6g (the epic file's "Increment 6": the four ready stubs and the inbox's
  AI-STUB-36 first, then the world's design with its checkpoint, the world, `choose_fair`, the
  close); T6a this session, one pull request.
- **AI-STUB-40 lifted** (CPU-ANS-012 amended): `computer::battle::defending` reads a siege's
  visitor's army as `adventure_battle` stores it, after the garrison's merge (`garrison_merge`
  0x44B820 in `town_visit`, TWN-SIE-002), through the engine's own read
  `AdventureState::merged_visitor` (E09 T87, design note `E09-design.md` §168.5; not the policy's
  `armies::Army::merge`, whose 32-bit values and slots differ past the bounds, `TWN-QUIRK-41`);
  none beside a garrison hero (no siege), so the visitor's army as it stands there. Computed only
  for a battle with a human side. Test: `battle/tests.rs`' visited town, the garrison's seven
  joining the visitor's three of the creature.
- **AI-STUB-36 lifted** (CPU-TWN-026, new): after the Artifact Merchants, above Easy
  (`ai_town_visit` 0x5258D1) with a garrison hero (read at the visit's start, 0x52544C), the
  visitor's artifacts offered to the garrison hero (0x5258EC), then back (0x5258F5), each
  `ai_heroes_artifact_exchange` 0x433FE0 as at a meeting (`equip::exchanged`, CPU-ART-014: its hero
  copy now takes a town's garrison hero too); then the war machines. The visit's stages `Given`
  and `Returned` (tags 23, 24, the garrison hero u16; memory v19), the steps asked of
  `legal_management` as every artifact move. Asked only where the engine admits the pair
  (`town::exchange::admits`, TWN-ROW-006: a player not human, `TWN-QUIRK-40`'s flag, above Easy,
  the visitor's points), so in `strict-fixed` (the flag off) the policy plays as a human, and no
  errand is dropped. Test: `visit/tests.rs` (the +1 ring passes to the garrison hero's 500 gogs
  from the visitor's 250 and does not come back; nothing at Easy, without points or with the flag
  off; every prefix of the errand's encoding read back).
- **Versions:** `POLICY_VERSION` 25, `MEMORY_ENCODING_VERSION` 19. No state, part, encoding or
  replay version; the goldens are commands, the bot reports battle-only.
- **Bench:** `computer-turns-towns-36` 23 479 011 198 Ir against the file's 23 423 363 811
  (+0.24 %, inside the gate; `master`'s own drift since the baseline +0.08 %, E12 T18a and T18b);
  not re-baselined.
- **The sweep** (`h3 ai sweep original-data/install/Maps --days 28 --profiles base:faithful
  --difficulties 1,4 --threads 2 --hang-s 300`, release; the exchange's flag is `faithful`'s and
  needs a difficulty above Easy, and the split runs only against a human side, which the sweep's
  all-computer games never meet): 320 games played to day 28; no refusal, stall, turn past its
  bound, battle past its bound or ended by the simulation, defaulted level-up or decision, dropped
  errand. Its times ran beside the scoped verify on the same two CPUs, so they are not the budget's
  measure (T6g's sweep is).
- **Verify** (`--scope ai`, without the original data: its `h3-sim` check runs in debug past 75
  minutes, the release sweep above stands in): every step passes but coverage, whose 51 regions
  are other lanes' (`h3-game`'s `facts.rs` 239 to 320 and `setup.rs` 953, which the ai scope's
  tests do not reach; CI's full run covers them); the new code covered (the visit's stages through
  the encoding test). The benches inside their gates.

## T6b — the buildings a hero visits once valued and bought, the upgrades (2026-12-11, increment 6)

- **Start.** A cloud clone at `master` 6db9bff (T6a's #1634 merged); the PC's engine set staged at
  the start; the setup's baseline stopped once `master`'s CI ran on the same code (188f826 green,
  the head running). The user offered a cut of T6b into the value and purchase (T6b1) and the
  upgrades (T6b2): **T6b whole**, one pull request.
- **Read again** (`scripts/exe.py`, with the map): `ai_town_building_value` 0x52B1E0's mark test
  (0x52B331 to 0x52B33F: the hero's +0x121 bit of the town's index) and the switch 0x52B355 (the
  faction less 2, six cases): the Tower's and the Inferno's 23 add +0x486 and +0x47E in 32 bits;
  the Dungeon's 23 `fld` +0x109, `fmul` the f32 constant 1 000.0 (0x63E4F0), the value `fild`ed and
  stored to an f32, `fadd`, `crt_ftol`; the Stronghold's 23 and the Fortress's 17
  `experience_to_next_level` 0x4DA420 stored to an f32, times +0x109, then the same sum. In
  `ai_town_visit` 0x5253D0 the upgrades (0x52555C to 0x5256A2) walk the levels' bits outside, the
  hero's seven slots inside, each difference times the count (`imul`, 32 bits) compared with the
  current player's resource by `jg`, all seven before any is paid; the visiting building's switch
  0x5256E7 (table 0x5259C0: factions 2 to 8, the Necropolis none) after the owner and the town's
  day mark: `town_can_buy` and `building_cost` first, the Tower and the Inferno `jle` against
  `ai_resources_value`, the Dungeon, the Stronghold and the Fortress `fcomp` against it stored as
  an f32 (`test ah, 0x41`: strictly above), the Conflux's 21 `ai_university_value` with the flag 0
  above 0 and no cost test; `town_buy` 0x5BF3C0 for all.
- **AI-STUB-19 lifted** (CPU-TWN-004 amended): `towns::visit_of` adds, unless the hero holds the
  town's mark (`AdventureState::holds_town_mark`, TWN-ONC-001), the worth of the record's building
  a hero visits once ever built (`towns::once_worth`, `OnceWorth::added`). The port keys it on the
  building's role (`BuildingRoles::visited_once`: Knowledge and Spell Power their gains, Attack
  and Defense a level's experience, experience its amount at the weight), the original on the
  faction: the same buildings in the original packs (the base pack's five, with the original's ids
  23 and 17); a primary skill's amount is not read (the original's 1).
- **AI-STUB-34 lifted** (CPU-TWN-027, CPU-TWN-028 new; CPU-TWN-016 amended): after the book, with
  points left in an own town, the stage `Upgrades(position)` gives one `TownCommand::Upgrade` of
  the visitor's stack at a time (`Step::Upgrade`), the positions the levels times seven plus the
  slots, from where the last stopped; the original's test on the treasury, then the engine's price
  (a 32-bit wrap below the stock is not upgraded). The stage `Bonus` finds the record's building a
  hero visits once, else its University (by role), and buys it as the visit's other purchases
  (`paid`, the purchase's new after `Merchants`) when `can_buy` allows it and
  `OnceWorth::above` the cost's worth (`weighed`, now shared with the merchants), the University
  when its value is above 0. **§5.5 #31 both ways:** as read the value without its gold test;
  without AI-QUIRK-1 with it on the treasury the University's cost leaves (the reading AI-STUB-34
  recorded at T4d2: the 2 000 gold a skill costs tested too).
- **Versions:** `POLICY_VERSION` 26; `MEMORY_ENCODING_VERSION` 20 (the stages' tags 25 with the
  position u8 and 26, the purchase's after 0xFD, the step's tag 21: the town u16, the slot u8, the
  creature u16). No state, part, encoding or replay version.
- **Tests:** `towns/tests.rs` (each role's worth at the weight 0.5 on level 1, nothing with the
  mark; `OnceWorth`'s f32 store at 2^24 + 1), `visit/tests.rs` (the upgrades' order, the treasury
  stopping the second, none without the upgraded dwelling or off the map, a visit's upgrade after
  the book and none without points; the Knowledge building at 1 001 against 1 000 and not at
  1 000, without points or in a town built today; Attack and Defense at the weight 1.0 not, the
  next f32 above; the University as read at 3 499 gold, without the flag not until 3 500), the
  encodings (every stage and step read back, every prefix refused).
- **Bench:** `computer-turns-towns-36` 23 554 981 863 Ir against `master`'s 23 464 227 510 (+0.39 %;
  the file's 23 423 363 811, +0.56 %; inside the gate, not re-baselined): the same shape, the games
  changed (8 362 commands for 8 795, 519 answers for 625, the longest turn 133 for 136).
- **The sweep** (`h3 ai sweep original-data/install/Maps --days 28 --difficulties 1,4 --threads 2
  --hang-s 300`, release, both profiles; resumed once after a VM restart): 640 games played to day
  28; no refusal, stall, turn past its bound, battle past its bound or ended by the simulation,
  defaulted level-up or decision, dropped errand. Its times ran beside the scoped verify on the
  same two CPUs (the worst turn 1 626 ms, Good to Go at Impossible, strict-fixed), so they are not
  the budget's measure (T6g's sweep is).
- **Verify** (`--scope ai`, without the original data, the release sweep above standing in for its
  `h3-sim` check; determinism, ffi-smoke, bench-check and doc-drift run again with `--only` after a
  VM restart): every step passes but coverage, whose 4 regions are another lane's (`h3-game`'s
  `setup.rs` 953, which the ai scope's tests do not reach; CI's full run covers it); the new code
  covered. The benches inside their gates.

## T6c1 — the search's Castle Gate and Town Portal (2026-12-11, increment 6)

- **Start.** A cloud clone at `master` 5d15561 (T6b's #1639 merged); the PC's engine set staged at
  the start; the setup's baseline lost to a VM restart (`master`'s CI, running on the same code,
  stands in). **AI-Q78:** T6c cut by layer (offered: by layer, recommended; by feature, the gate
  then the portal end to end; whole): T6c1 the search with the callers' asks by default none, T6c2
  the computer's side.
- **Read again whole** (`scripts/exe.py`, with the map): `pathfinder_castle_gate` 0x56A850, its two
  callers (`pathfinder_run` at 0x56B936..0x56B951: `town_at_entrance` 0x4BB870 by the towns' gate
  tiles, town `+5` to `+7`, then the call instead of the teleporter's copy; `pathfinder_town_case`
  at 0x56AF05..0x56AF17), `pathfinder_town_portal` 0x56B050 and its call (0x56B9F0..0x56BA01, mode
  4 only), `town_at_entrance` whole. Two facts the survey had not pinned: a destination that lacks
  the gate and is refused by `town_can_buy`, or finds no cover left, gets no copy (0x56AA1C..0x56AA2E
  jump past the relax); the source's lowering (`[ebp-0x10]`, the value negated) is added to each
  copy's key at the relax, never to the node. The relax arguments: the gate's (node, copy, 0, 0,
  the bound, the copy's key plus the source's lowering, the copy's guard, 0); the portal's (start,
  copy, 0, the price, the bound, 0, the start's guard, 0); the portal's price `mastery == 3 ? 200 :
  300` (0x56B2CB..0x56B2D5); the nearest town's visitor tested after the loop, so a nearest with a
  visitor gives none. The survey's §4.2 bullet and the map's two summaries amended.
- **Built** (`h3_adventure::search`, `cross-lane`; CPU-PTH-008, CPU-PTH-009 new): `search/gate.rs`
  (`town_at`, `castle_gate`, `gate_bought`, `town_portal`, `portal_to`); `begin` takes the start's
  town by its entrance before the teleporter test and, in mode 4, the portal from the start node;
  `pass_through`'s town case passes the node through the gate after its yes; `Class::Town` carries
  its object index. The caller's: `SearchAsks::castle_gate` (`GateTown`: Built, Buyable, Closed;
  none for a town without a gate, the original's faction test), `SearchAsks::gate_purse`
  (`GatePurse`: the covers, counted by the caller as the original's loop, and the cost's value),
  `SearchJumps::portal` (`SearchPortal`: the mastery and the price). The adventure reads the
  towns' owners, entrances and visitors itself (`AdventureState::town_visitor`), the towns of a
  player in `TownId` order (the engine's convention for player `+0x40`). The computer gives none
  yet (`reach.rs::jumps`' `portal: None`, the asks' defaults): **AI-STUB-22 narrowed** to the
  computer's answers and the walk (T6c2).
- **Tests** (`search/tests/gate.rs`, six): the start's gate to each own town with a gate and no
  visitor (the copy's node whole), the source's team (an enemy's, an ally's, a neutral town), the
  purse in mode 4 (a cover used by the source, tested by the destinations, the value off the keys;
  none outside mode 4), a town on the path (the copy of its node, the mark cleared at the pop,
  below mode 3 and behind a guard no gate), the portal from Advanced (each free own town, the
  price, the boat, mode 5) and below it (the nearest on the level, the first on ties, none when it
  has a visitor, the level below at |dz| × (width + height) / 2). The first fixture had the tile
  past the gate under another town's entrance: entered from above, refused by its closed top (the
  search right, the fixture changed). Coverage of `gate.rs` and `through.rs` 100 %, `search.rs`'s
  default `gate_purse` asserted.
- **The bench and the hash check** (`master` 5d15561 measured in the same sandbox):
  `computer-turns-towns-36` 23 576 360 458 Ir against 23 530 858 571 (+0.19 %; the stored baseline
  +0.65 %, `master` +0.46 % on it), the same shape: `Search::run` +16.7 M (about 1 160 Ir a
  search: the town case's gate test in the loop), the rest equal; `reach-xl-144` 371 241 715
  against 371 217 194 (+0.007 %). Not re-baselined. Every search hashed equal on both trees (a
  throwaway harness folding each `ComputerSearch`'s cells, reached list and short flag, not
  committed): 14 382 searches of the workload (4 games, 28 days, seed 1) and 4 356, 4 644 and
  3 168 of 2 games of 14 days at seed 7 on difficulties 2 to 4, the games' counts equal.
- **No version moved** (no state, encoding, replay or policy change; `POLICY_VERSION` 26, 27 after
  merging `master` c4da3de: the town lane's E09 T89b2).
- **Verify** (`--scope ai` after merging `master` c4da3de, without the original data: every search
  hash-equal to `master`'s, so its `h3-sim` check is `master`'s): every step passes but
  `check-lane` (by design; `--cross-lane` passes: adventure 6 files, ai 8, common 3), coverage's 4
  regions of another lane's `h3-game` `setup.rs` 968, and bench-check's `manage-army-12` (+2.03 %
  on its baseline): `master` c4da3de 415 164 519 Ir in the same sandbox (+1.68 %, its own drift),
  the branch 416 570 519, the same counted code but `h3_game::legal::legal_management`'s artifact
  places (+1.4 M, an inlining reshuffle in code the change does not touch): re-baselined, as the
  precedents (`week-start-taverns-36`, `legal-towns-36`). `reach-towns-36` +1.56 % is `master`'s
  (859 109 448 against the branch's 859 110 654).

## T6c2a — the Castle Gate: the computer's answers and the walk's jump (2026-12-14, increment 6)

- **Start.** A cloud clone at `master` 1a3b0f1 (T6c1's #1644 merged); the PC's engine set staged
  at the start; the setup's baseline reduced to the light gates (the code verified on CI; `master`'s
  CI green). **AI-Q79:** T6c2 cut by feature (offered: the gate now and the portal next,
  recommended; by layer again; whole): T6c2a the Castle Gate end to end, T6c2b Town Portal after a
  question on the engine's cast against the original computer's walk (its points minimum, its
  nearest town across levels, its learning: TWN-TPT-001 to -003 are the human's).
- **Read again** (`scripts/exe.py`): `ai_hero_walk` 0x42FEE0 from 0x430170 to its end (the gate's
  test at every node, 0x4301B1, before the portal's at the first, 0x4301BA; the source's purchase
  0x4303C3..0x430433 by `town_at_entrance` of the hero's tile, the target's 0x430438..0x43049E,
  each `town_has_building` 22 with the flag then `town_buy` untested; the points less 100 at least
  0, `hero_relocate` (0, 0, 1, 0), the end; the portal's 0x4304DD..0x430537 for T6c2b);
  `pathfinder_castle_gate`'s covers loop 0x56A8C5..0x56A944 and its source test to 0x56A995;
  `town_can_buy` 0x5C0D20's summary (E09 T12a: the day's mark, the buildable mask, the
  requirements, no price).
- **Built** (`h3_game::computer`, the lane's paths alone; CPU-PLN-010, CPU-WLK-013 new):
  `plan/gates.rs`: `Gates::of` (the planning: built by the role's ever-built set, else buyable by
  the policy's buy test as the visit reads `town_can_buy`, `build::marked` and
  `build::buildable_now`, else closed; an ally's never buyable, TWN-QUIRK-39), `Gates::built` (the
  threat fold: built or closed, mode 3 covering no purchase), `Gates::purse` (the covers loop as
  read and `objects::resources_value` of `build::cost_of`), `Threat` (the mode-3 searches' asks:
  `start::reaches` and `plan::danger_map`, no longer `NoAsks`); `reach.rs`' `Asks` reads one table
  per search at its first ask (`OnceCell`), the `Planner`'s new `kept` (the turn's
  `marks.kept`; the search loop's planner, the walk's replans and a hire's prospects).
  `walk/gate.rs`: at a node marked `CASTLE_GATE` (before the Door) a missing gate's
  `TownCommand::Build`, the source's first, one a call at the same node, then
  `TownCommand::CastleGate` and the walk's end; a refused purchase or jump ends the walk with the
  points 0, the hero not moved (the original jumps through a gate it failed to buy; the engine
  refuses). §5.5 #58's fixed side is the engine's (TWN-CGT-002: 100 points under AI-QUIRK-1's
  flag, else the human's free jump, as the plan prices it). `POLICY_VERSION` 28; memory v20 (no
  field or phase added: the walk re-derives the missing gates at each call). AI-STUB-22 narrowed
  to Town Portal (T6c2b). Survey §5.2 gains row 29 (the threat fold's gate answers read the enemy
  team's towns' gates and visitors: T6d's checklist), §5.5 #58 built.
- **Tests** (`plan/gates/tests.rs`, four; `walk/tests.rs`, three): the threat fold's built or
  closed gates and none without a gate; the planning's buyable own gate, closed under the policy's
  kept mark, after a build today and at an ally's or enemy's town; the purse's covers (0 to 2 by
  the treasury, a free gate's 2) and value; the planner's search through the gate (both built: the
  key unchanged; one bought: −100; none without a cover or under the kept mark; both missing: two
  covers, −200; unwalled, the dearer key loses to the walk); the walk's jump (100 points with the
  slips, none without), its two purchases one a call then the jump, and its refusals (an unpaid
  purchase, another player's town, a node off any entrance: the points 0, the hero not moved).
- **The bench** (`master` 1a3b0f1 measured in the same sandbox): `computer-turns-towns-36`
  23 625 198 438 Ir against 23 536 975 621 (+0.37 %; the stored baseline +0.86 %, `master` +0.49 %
  on it), the games equal (8 362 commands, 519 answers, the same counts: the map has no gated
  town), so the cost is the code's: the threat searches' town test (`Search<Threat>::run` +47 M
  over `Search<NoAsks>::run`, whose `None` let the compiler drop the team test before the ask),
  `Gates::of`'s table (12 M) and its allocations; `reach-xl-144` 371 219 172 against 371 212 227
  (+0.002 %). Not re-baselined.
- **The gate in play** (a throwaway count of `TownCommand::CastleGate`, not committed): 47 shipped
  maps, one game each at Impossible under `faithful` to day 28: two jumps, both on Caught in the
  Middle; the other maps' games gave none (the gate is rarely built by day 28).
- **The sweep** (`h3 ai sweep original-data/install/Maps --days 28 --difficulties 1,4 --threads 2
  --hang-s 300`, release, both profiles): 640 games played to day 28; no refusal, stall, turn past
  its bound, battle past its bound or ended by the simulation, defaulted level-up or decision;
  **11 errands dropped**, all in one game (Caught in the Middle, `faithful`, Impossible; `master`'s
  game on that map drops none: the gate changed it). The dropped step, read with a throwaway
  diagnostic: at day 24 the town visit's exchange (CPU-TWN-026, stage `Given`) offers the
  visitor's war machine to the garrison hero, whose own Ballista at that position goes "to the end
  of the backpack first" (`Arranger::offer`, CPU-ART-013, -014), which the engine refuses
  (`CannotPlace(Backpack(0))`: HER-ART-005, the war machines between machine positions): the
  offer's displacement lacks the backpack test that the shed has (`carried`). A gap of T4b's and
  T6a's port that the new games reach, AI-STUB-28's class (the errand ends, counted); into the
  lane's inbox (read `ai_artifact_offer` 0x433E20's displacement of a war machine). Its times ran
  beside the scoped verify on the same two CPUs (83 328 turns, mean 129 ms, the worst 1 844 ms),
  not the budget's measure (T6g's sweep is).
- **Verify** (`--scope ai`, without the original data, the release sweep standing in for its
  `h3-sim` check): every step passes but coverage, whose 4 regions are another lane's (`h3-game`'s
  `setup.rs` 968, as at T6b and T6c1; CI's full run covers it); every new region covered;
  `check-lane` passes (the lane's paths alone, no `cross-lane`); bench-check passes.

## T6c2b — Town Portal by the engine's cast; the exchange's war machine (2026-12-14, increment 6)

- **Start.** A cloud clone at `master` dff60b7 (T6c2a's #1656 merged); the PC's engine set staged
  at the start; the setup's baseline lost to a VM restart (`master`'s CI green the baseline).
  **Read again** (`scripts/exe.py`): `ai_hero_walk` 0x4304DD..0x430539 (`hero_relocate` 0x41D930
  with (0, 0, 1, 0), `hero_spell_cost` of spell 9 on `hero_tile_spell_field`, `hero_spend_mana`,
  the points less 300 or 200 at Expert at least 0: no test of the points, the ground or
  anti-magic; the learning `town_heroes_learn_spells` 0x5BE030 is called from
  `hero_relocate_spell` 0x41D360 at 0x41D867, the human's cast, not from `hero_relocate`);
  `pathfinder_town_portal` 0x56B050..0x56B0E4 (the spell's test, no ground test, the mastery).
- **AI-Q80** (the four differences from TWN-TPT-001 to -003: the points minimum, the nearest town
  below Advanced, the arrival's learning and goal 10, the ground): the engine's cast now, the
  computer's form to the town lane's inbox (as the Castle Gate's TWN-CGT-002); survey §3.6 gains
  rules row 9 (Town Portal no longer a choice), §5.2 row 30 (the narrowing's destination reads the
  team's towns: T6d's checklist).
- **Built** (`h3_game::computer`, the lane's paths alone; CPU-PLN-011, CPU-WLK-014 new):
  `plan/portal.rs`: `answer` (`reach::jumps`' `portal`, the spell castable as the search tests
  it, its mastery on the tile and the adventure part's `portal_points` at it; the points not
  tested), narrowed (`AI-STUB-43`) by `refused`: Cursed Ground (the field's highest spell level
  below the spell's) or an anti-magic garrison's tile, and below Advanced where `destination` (the
  engine's: the team's nearest town, dx² + dy², the level ignored, the first in town order) is not
  the search's (the owner's nearest on the hero's level). `walk/portal.rs`: at the path's first
  node marked `TOWN_PORTAL` (after the gate's test), the engine's `Cast`: from Advanced the node's
  entrance as its target where `legal_cast_targets` lists it, below it without a target where
  `destination` is the node's and the game accepts it; a refusal ends the walk with the points 0,
  the hero not moved (below 300 points: the original jumps with them, the port the next day).
  AI-STUB-22 lifted (`walk.rs`, `reach.rs`); the adventure crate's `search.rs` module doc still
  names it (the adventure lane's file: left for its next change there).
- **The inbox's war machine** (T6c2a's 11 dropped errands; AI-Q81): `ai_artifact_offer` removes
  the receiver's displaced artifact (0x433F8E) and gives it to the backpack untested (0x433FBC),
  which refuses war machines 3 to 6 (`hero_give_backpack_artifact` 0x4E2FA7): the machine is lost.
  Reached when the giver's machine lowers its value (the shed keeps machines; the bar below 0) and
  the receiver wears the same one (a gain of 0). Fixed in every profile (§5.5 #89, class `fixed`):
  `Arranger::offer` passes a position whose own artifact the backpack does not carry unless the
  giver takes it back; both heroes keep their machines. `POLICY_VERSION` 29 for both.
- **Tests** (`plan/portal/tests.rs`, two; `walk/tests.rs`, two; `equip/tests.rs`, one): the
  answer on the jumps' fixture (not known; its cost plus 20; 300 and Expert's 200; none on Cursed
  Ground at any mastery) and the town fixture (red's nearest; an enemy's nearer town not the
  engine's; an ally's nearer: none below Advanced, from Advanced the target; a town on the other
  level nearer: none below Advanced; both own); the walk's casts (below Advanced without a target,
  from Advanced the named non-nearest town, Expert's 200, the hero the town's visitor; a marked
  node past the first walked) and its refusals (an ally's nearer town, no spell points, below 300
  points after casts back and forth, a node off any entrance: the points 0, not moved); the
  exchange's machine onto the receiver's own not taken (the engine's refusal without the fix), and
  taken by a receiver without one. `jump_rules` gains `t:portal` and Cursed Ground.
- **The bench** (`master` dff60b7 measured in the same sandbox): `computer-turns-towns-36`
  23 631 700 671 Ir against 23 633 417 801 (−0.007 %; the stored baseline +0.89 %, `master` +0.90 %
  on it), the searches' cost equal to the instruction (the map's heroes learn no Town Portal):
  `reach::jumps` now 7.7 M Ir (no longer inlined), the code's only change. Not re-baselined.
- **The sweep** (`h3 ai sweep original-data/install/Maps --days 28 --difficulties 1,4 --threads 2
  --hang-s 300`, release, both profiles, built at the Town Portal commit with a throwaway count of
  the applied casts, not committed; resumed once after a VM restart): 640 games played to day 28;
  no refusal, stall, turn past its bound, battle past its bound or ended by the simulation,
  defaulted level-up or decision; 31 Town Portal casts applied (27 below Advanced, 4 with a
  target), none refused; 11 errands dropped, all in Caught in the Middle (`faithful`, Impossible:
  T6c2a's war machine, the binary before its fix). Caught in the Middle's four games again with the
  fix: no errand dropped. Its times ran beside the scoped verify (83 328 turns, mean 114 ms, the
  worst 2 076 ms), not the budget's measure (T6g's sweep is).
- **Verify** (`--scope ai --with-original-data`, beside the sweep): every step passes but coverage,
  whose 4 regions are another lane's (`h3-game`'s `setup.rs` 968, as at T6b to T6c2a; CI's full
  run covers it; the answer's `?` on the spells' parameters, never `None` where Town Portal is
  bound, replaced by a default and the coverage step run again), and the original-data step,
  stopped after 40 minutes in debug beside the sweep (`h3-sim`'s example: its games are the sweep
  above, in release; `h3-map`'s and `h3-pack-adventure`'s passed); `check-lane` passes (the lane's
  paths and the inboxes alone); bench-check passes (`computer-turns-towns-36` +0.85 % on its
  baseline).

## T6d — the player's world designed; the checkpoint (2026-12-15, increment 6)

- **Start.** A cloud clone at `master` 4bf2c5b (T6c2b's #1666 merged); the PC's engine set staged
  at the start; docs only, so no baseline run. **AI-Q82 (0):** T6d whole (the user: no cut, the
  checks on sub-agents).
- **The check.** Five narrow read-only sub-agents, one group of §5.2's rows each (the enemy
  heroes; the fog; the objects' contents; the towns; the players and the Grail with a sweep of the
  module's reads of others' things), each row given the port's read sites, the projection's rule
  and field (`docs/06-security.md`, `h3_game::observe`, `h3_adventure`'s) and a replacement. Found:
  - **Ten reads the table lacked** (survey §5.2 rows 31 to 40): an enemy hero's day of points
    (`day_maximum_of`: its details, army speed, week marks, its towns' Lighthouses); the amounts and
    draws of piles, campfires, scrolls and random artifacts; a Refugee Camp; an abandoned mine's
    production; a Black Market's stock; another team's emptied marks; a Seer's Hut's defeat record;
    an ally's town's buildings and guild (its visit value); a tavern hero's backpack past five, its
    points and spells (`hire`); empty boats under the fog (`vision`).
  - **Corrections:** row 10's 0x428410 is `ai_town_capture_sim` (rows 2, 17; the map garrison's
    read is `objects::fights::garrison`); row 12's event is valued 0 (no read); row 17's visitor is
    read as row 11 (0x52ACDA's fight dropped as a slip, CPU-TWN-005); row 22's stock is read before
    the window even with the merchants standing; row 29's gate is never public to another team (a
    building), its destinations the searching hero's owner's towns only. The "scouting estimate" of
    a hero's army the first reading named does not exist: another team's hero shows its type and
    tile only (ADV-FOG-006) until E12's quick view (ADV-Q75, decided, not built).
  - **The fog:** every search of the port passes `SearchFog::Computer` and reads the true static map
    under the fog (terrain, objects, guard flags, exits); ADV-MOV-008 is met only by the walk's cut.
    AI-Q41 had set the fair one's fog to the human's (`SearchFog::Human`, built at T2i0): the one
    switch of the port.
  - **The ids:** `TownId`s are dense (the store and the static map's town list; `Gates::read`'s
    `map_while`), so an unseen town needs a slot; the memory holds tiles, `HeroId`s and `TownId`s,
    never an object index; the port reads none of the game's streams (its draws are the caller's).
  - **Details kept:** `fighter`, `reaches` and the danger map skip a hero without details, so the
    world keeps (guessed) details for every hero it keeps.
- **The design** (`E31-design.md` §5): `GameState::world(rules, viewer, seed)` in three parts
  (the adventure map's, the towns', the game's own) beside their `observe`; `choose_fair` the port on
  it with the human's fog; the projection's ids kept, the objects numbered anew, the `TownId`s up to
  the highest seen (placeholders without a place below it), the deep fog `StaticTile::HIDDEN`, the
  streams from a seed drawn by the policy; the 40 rows' replacements (fact, plain guess, none); the
  properties (invisible, one projection one world, idempotent; with the engine's refusals telling
  nothing hidden, every fair command accepted); the cost measured at T6e4, a host's cache only if
  T6g's sweep needs it.
- **The checkpoint (AI-Q82 (1) to (4)):** the ai lane builds all three parts `cross-lane`, each lane
  told and owning its part afterwards; plain guesses first, measured, better later; the towns up to
  the highest seen id; T6e in four tasks (T6e1 the adventure map, T6e2 the objects' contents, T6e3
  the towns, T6e4 the game's part, the assembly and the properties). ADR-0030 point 14 amended in
  `shared/e31-t6d` (#1669).
- **Verify:** docs only (`check-docs` passes; CI runs no verify for docs).

## T6e1 — the adventure map's world (2026-12-15, increment 6)

- **Start.** A cloud clone at `master` 65b99d5 (T6d's #1669 and #1670 merged); the PC's engine set
  staged at the start; the setup's baseline lost to a VM restart (`master`'s CI stands in).
  **AI-Q83:** T6e1 whole (offered the static map and the state apart); the objects' true contents
  until T6e2, the property of one projection, one world tested on what T6e1 covers.
- **Built** (`crates/h3-adventure/src/state/world.rs`, `cross-lane` under AI-Q82 (1); its module
  documentation is the record of what the world keeps and leaves):
  - `AdventureState::world(core, part, viewer, hero_type)`: the viewer's world of the adventure
    map. `hero_type` gives a hero's type (public); the game passes it at T6e4.
  - **The static map:** the explored tiles and the fringe keep their terrain, road, river and coast,
    every other tile `StaticTile::HIDDEN`; the objects the viewer sees (`observe`'s test:
    explored, the fringe under `ADV-QUIRK-1`, a monster's on the fringe in either profile), each
    typed one whole, a blocker cut to the tiles shown whole; none that left the map, no event; the
    added objects folded into the static list after the map's; numbered anew in map order. The
    tiles' marks, the visit lists, the guard flags, the economy's lists, the Obelisks' numbers, the
    quests, the channels, the shares and the content hash follow from them, as in a build.
  - **The towns' slots:** a placeholder (the part's first town type, no tile, `Holds::Town`, no
    owner) for each unseen `TownId` below the highest seen, pushed right before the next seen town
    so that `TownId`s keep their order; none past it.
  - **The state:** the viewer's heroes whole; another's it sees with its tile, owner, identity and
    boat, its army its type's starting stacks at their low ends (`guessed_army`), loose, no tactics,
    listed in id order among its owner's; their boats (another's on its hero's tile) and the empty
    boats shown, numbered anew, an empty boat's owner and captain kept only if the viewer's; the
    viewer's team's explored layer, the others empty; the per-object tables moved by the new
    indices (`army_left`, `fractions`, owners, the weekly, dwelling, camp, fountain and quest
    blocks, the dwellings' kept in their normal form); the per-hero blocks (marks, day spells,
    once-per-hero marks) of the viewer's heroes alone, its garrison heroes included; `Flags::world`
    (its bits alone, the Obelisks' marks by the new numbers) and `Visits::world` (its knowledge
    alone); every block none when nothing is left (their normal form, so property 2 holds).
  - **Left to later tasks** (the game's own until then): the objects' contents and guards, the
    weekly marks, the emptied and sold entries, the springs, the merchants, the boat tiles (T6e2);
    the seen towns' garrisons and garrison heroes (T6e3); another hero's points (its army's speed
    moves them: row 31) and the Grail's tile (T6e4).
- **The split** (no behaviour change, every test and hash equal): `StaticMap::new`'s map record
  `bare`, `place` through `put` (an object as built), the lists `list_objects` and the rest
  `finish`; `channels::build::<CHECKED>` (the world's without the surfaces' check: a kept
  teleporter's visitable tile may lie under the deep fog). The check first stood in a function
  apart: `build-gates-xl-144` (the pairing's worst case, 89 % in `channels::build`) measured
  +1.67 % against `master` 65b99d5 (999.1 M against 982.7 M Ir), all of it in `channels::build`;
  the constant kept the build's loop as it was: +0.01 % (982.8 M). `fork-xl-144` equals `master`
  (its +1.36 % against the stored file is `master`'s).
- **Tests** (`state/tests/world.rs`, both profiles): the world's observation is the game's and its
  world is itself (red, blue, a non-player; after a walk and a removal); pairs with one observation
  give one world (terrain and a hut under the deep fog, an unseen hero moved, a seen hero's army of
  the same speed, blue's town owner, purchases, keys, knowledge, marks and day spells, a blocker's
  fringe tile without the quirk); the tiles and objects kept (the placeholder, the Obelisk seen in
  part, the cut blocker, the moved garrison and quest, the guard flags); another's guessed army;
  the tables and the viewer's knowledge; the boats renumbered. `world.rs`, `flags.rs`, `visits.rs`,
  `channels.rs` at 100 % of regions.
- **Agent's calls** (change freely): the placeholder's place (right before the next seen town; a
  placeholder's anchor (0, 0, 0)); an aboard boat of another's on its hero's tile; the per-hero
  blocks the viewer's alone (another's marks and day spells are row 11's details, none); an empty
  boat's flag kept only for the viewer; formation loose and no tactics for another's hero (row 11).


## T6e2 — the objects' contents and guards (2026-12-15, increment 6)

- **Start.** A cloud clone at `master` 628a551 (T6e1's #1676 merged); the PC's engine set staged
  at the start; the setup's baseline found the code verified on 628a551 (light gates only).
  **AI-Q84:** T6e2 whole (offered T6e2a what a hero fights, T6e2b what it takes), sub-agents as
  needed; what the game shows beside the map passed by the caller; row 27 to T6e4.
- **Built** (`crates/h3-adventure/src/state/world/contents.rs`, `cross-lane` under AI-Q82 (1);
  its module documentation is the record of each replacement):
  - **`WorldShown`** (exported; `world`'s `hero_type` folded in): the heroes' types, a map
    garrison's level by object index (`h3_game::MapGarrisonView`'s: TWN-VEW-002, -003), the open
    window (a dwelling's or a camp's hire window, a Black Market's) and the merchants' window.
    `GameState::world` passes the game's at T6e4; the tests pass their own.
  - **Each object the world keeps** (`world_object`): a monster at its count word's least count
    (`MonsterParams::count_floor`, new; survivors folded in, no fraction), a month's monster's least
    aggression, free to flee and grow, no treasure; every guard none but a mine's (its owner's
    team's as they stand, else the guards its hint shows: `hinted`, one stack of the named
    creature, two of the template's first two creatures for a mixed hint) and a bank's (unknown:
    the first level; known: the first level whose unsplit, not upgraded guards give its team's
    hint, else the first whose word it is with the hint's guards left on it; looted kept where
    known; its artifacts as many placeholders as the level's); a map garrison at the viewer's
    level (as it stands to its owner's team; slots by place and counts at 3, the word's least at 2,
    one at 1, none at 0; removable but to its owner's team); a pile's, a campfire's and a chest's
    least amount, a find, Pandora's Box, an artifact, a scroll and a Prison holding nothing; a
    Shrine's spell, a Witch Hut's skill, a gift's price and a University's skills their viewer's
    knowledge (ADV-VIS-006), a Scholar's gift and the Pyramid's spell none; an abandoned mine's
    resource its owner's team's, else the part's first mine's (its set that one); a Shipyard's tile
    its owner's team's; a Black Market's stock while its window is open, else empty; a quest of
    the viewer's log whole (a monster mission's target renumbered, none where the world drops
    it), any other none. A town's garrison (`army_left`), formation and spot stay the game's
    (T6e3).
  - **The blocks:** the weekly objects' contents their kind's least (`least_weekly`), the marks the
    viewer's bit; the dwellings as their week begins, the viewer's team's without guards
    (`DwellingWeek::without_guards`), the open window's as it stands; a camp its levels' first
    creature with none left, the open window's as it stands; a Fountain of Fortune its kind's first
    value (`first_fortune`); every Magic Spring full; no fraction; the quests at their start's
    state, the viewer's log's visited by the viewer alone; `Visits::world` the emptied objects the
    viewer knows and the open market's sold entries; `Merchants::world` (the town lane's
    `town/merchants.rs`) the stock while their window is open, else each entry empty, the random
    artifacts' marks the bans (`ArtifactMarks::world`).
  - **Found by the tests** (the worker sub-agent): the observation names an object the viewer
    knows or one of its heroes marked whether it sees it or not (`known_by`, `marks_of`; a Cover of
    Darkness hides an explored tile again, TWN-COV-001), so the world dropped their knowledge
    (property 1). The world now keeps such an object unseen. An object that left the map stays
    dropped (its knowledge leaves the observation with it; no once-per-hero object leaves the map,
    so no mark is lost).
  - **Survey §5.2 rows 41 to 45** (the port's reads the list lacked): a Shrine's spell and a
    University's skills before a visit; a weekly object's contents; a Fountain of Fortune's value
    once visited; the Magic Springs; a placed artifact's identity (the observation names none, the
    original draws its picture: the adventure lane told).
  - **AI-STUB-44:** the fair player never buys at a market whose window it has not opened (the
    world's stock empty; CPU-TWN-022, CPU-OBJ-011).
- **Tests** (`state/tests/world_contents.rs`, 13 tests; eleven by one worker sub-agent, two by
  the session): each replacement with states of one observation for red giving one world,
  properties 1 and 3 for red, blue and a non-player, and the guess asserted; the open windows and
  the merchants' flag; known objects hidden again. T6e1's tests moved to `WorldShown` (`SHOWN`);
  its fraction and sold entry assertions follow the new replacements.
- **Agent's calls** (change freely): every guess's detail (the least amounts, the first resource,
  gift, value and creature, a month's monster's least aggression, a garrison removable, the
  placeholder artifacts, the mixed hint's two stacks, a camp deserted, the Water Wheel's later
  amount, a Prison empty rather than a prisoner with an empty army); a dwelling of the viewer's
  team without guards (design §5's "N for its owner's team"); a mine's guards by their hint where
  design §5 had none for a mixed hint (none would show no guards: property 1).

## T6e3 — the towns' part of the world (2026-12-15, increment 6)

- **Start.** A cloud clone at `master` c1c6093 (T6e2's #1682 merged); the PC's engine set staged
  at the start; the setup's baseline found the code verified on c1c6093 (light gates only).
  **AI-Q85:** T6e3 whole (offered the town store first or the adventure map's towns first).
- **Built** (`cross-lane` under AI-Q82 (1); each module's documentation the record):
  - **`h3_towns`' `world.rs`:** `Towns::world(part, shown)` and `TownShown` (`Object`, `Seen`,
    `Top`, each with the public `owned`; `Buildings`), the caller's (`GameState::world` passes its
    town views' levels at T6e4, as `WorldShown`). The slots up to the highest town shown, a
    placeholder below it (the part's first record's faction, the standard set of a neutral town
    without a fort, no static part). A town shown its buildings (TWN-VEW-004) as its view shows it:
    the sets, the day's mark, the view's fourteen counts (`TWN-STUB-30`; the rest none), the
    Portal, the guild's shown slots (`shown_slots`: nothing above the guild level, no spare without
    a Library), the Vortex's flag, the Pond; the record shared when it is so already. Every other
    shown town a guessed record: the faction's standard set (`town_buildings_setup`'s without the
    draw: the Village Hall; an owned town's Tavern and, with a fort, its level-1 dwelling; a neutral
    one's level-1 and level-2 dwellings) with the chains of the facts shown, so that they read the
    same: from its view (`Seen`) the fort level's building and a Capitol, from the top level
    (`Top`) the hall's building and the Grail building and Silo its day's income implies (the first
    of the four sets that reads the same income: a part's Silo may pay gold); nothing forbidden,
    available or in the guild, no Portal or Pond, the Vortex set; the day's mark from its view. A
    town shown by its object alone (`Object`: the fringe under `ADV-QUIRK-1`, or known and hidden
    again) the standard set with no fort. The static parts: a name from its view, the Aurora set
    where its buildings show, no events. `setup.rs`' `first` and `tavern` and `store.rs`' `parts`
    made `pub(crate)`, `Towns::of_parts` new.
  - **The adventure map's towns** (`state/world.rs`, `world/contents.rs`): the viewer's own town
    as it stands; another's garrison its upper bar (its garrison hero's army where one stands) as
    the viewer's level shows it (`garrison_seen`, a map garrison's; `WorldShown::garrison_level`
    now a town's too), none where that is empty; no garrison hero but the viewer's own (the
    observation names none, so property 2 forbids keeping another's id); a formation loose but the
    viewer's own; a boat spot its owner's team's, as a Shipyard's tile (before, every seen
    town's); the merchants' block's towns' sea points the viewer's own, every other player's 0
    (`Merchants::world(open, viewer)`, the town lane's file).
  - **Property 1's one gap** (recorded in `E31-design.md` §5 and T6e4's row): the popup's top-level
    mark of another player's garrison hero (`TownOwnerView::garrison_hero`, TWN-VEW-001) reads
    false in a world, the hero dropped with no id to keep it by.
  - Rows 17, 18, 24, 29 and 38 built (the survey's last column unchanged; no new row: the towns'
    events and Aurora sets, which no view shows, are read by no row of the port).
- **Tests:** `h3-towns`' `world/tests.rs` (5, the session's): each level's facts read the same in
  the world as in the game (`fort_level`, the Capitol, the day's mark; the hall and the income;
  the buildings' view's fields) and the world of a world is that world, over the Keep's towns of
  every fact and the Marsh's gold-paying Silo; pairs of one view per level give one world (the
  guild's unshown slots, the counts past the view's, other events and Aurora sets); the slots,
  placeholders, static parts and the shared record; the guessed sets asserted. `h3-adventure`'s
  `state/tests/world_towns.rs` (4, by one worker sub-agent, which found no gap): properties 1 and 3
  for red, blue and a non-player with garrison heroes, formations, boat spots and sea points
  (allies or not, levels 0 to 3, both profiles); pairs of one projection for red (another's
  garrison by slot, by count within its word, any at level 0; a garrison hero swapped for another
  with its army or for none; formation, boat spot, sea points); what the world keeps by level and
  team. A level is given by the indices of the state the world is built from (the ai lane's
  `TRAPS.md`).
- **Agent's calls** (change freely): the guessed standard set (no level-2 dwelling for an owned
  town, the draw's chance never taken); an `Object` town's name none and no fort; the Aurora set
  only where the buildings show (the town's map bans, which no view shows, decide it); the Vortex
  flag set in a guessed town; a placeholder shared by every slot; the boat spot by team, as a
  Shipyard's tile (the spot reads tiles the viewer may not see); the sea points the viewer's own,
  an ally's 0.

## T6e4a — the game's part of the world, the assembly (2026-12-15, increment 6)

- **Start.** A cloud clone at `master` 16902f4 (T6e3's #1686 merged); the PC's engine set staged
  at the start; the setup's baseline lost to a VM restart (`master`'s CI green on 16902f4 stands
  in). **AI-Q86:** T6e4 cut in two (T6e4a the assembly and the game's own fields, T6e4b the
  guesses of their own and the cost); `cross-lane` again (adventure, town).
- **Built** (`cross-lane` under AI-Q82 (1); the module's documentation the record):
  - **`h3_game`'s `state/world.rs`:** `GameState::world(rules, viewer, seed)`. What the parts are
    given comes from the game's own observation of the viewer (`observe`): the heroes' types and
    shown armies (`WorldShown::army`, new in `h3-adventure`: an ally's, GAM-TEM-004, and a
    meeting's, GAM-TEM-003, kept; T6e1 had guessed them, which the adventure part's own
    properties could not see), each map garrison's and town's level by its object index, the
    open window (a hire window or a market on the map), the merchants' (a town's market with
    its Buy screen), each town's `TownShown` from its view's parts or, without a view, its object.
  - **The game's own fields:** the master seed and every stream from `seed`; another player's
    treasury empty (row 25) and its turns without a town none; another player's decisions and
    every rest none; the viewer's decisions with the objects they name by index (a mine's army
    dialog, a Hill Fort's or an Altar's visit, a garrison's exchange, a hire window or a market
    on the map) renumbered by type and anchor, its battle `BattleState::determinized` for its side
    (`OpenBattle::world`); the hero store up to the highest id kept (the heroes on the world's map
    and in garrisons, the viewer's tavern heroes, the heroes the conditions and the quest log
    name), the shown details kept, every other its type's starting record (`guessed`: rows 11's
    and 28's details), an id between them the first type's; the viewer's tavern heroes as their
    view shows them (row 39; the hidden backpack places, which the view counts, the last shown
    again); `Progression::world` (the level seeds drawn anew); `HeroPool::world` (the town lane's
    file); the calendar (the conditions, the timed events firing for the viewer today, its build's
    town events).
  - **Deviations from the design's table** (recorded in `E31-design.md` §5): the starting record
    keeps the book its type starts with and the Catapult (GAM-HER-001's defaults); a tavern hero's
    spell points are its view's and its hidden backpack places filled, so that property 1 holds.
  - **Property 1's gaps** now three: T6e3's garrison-hero mark; an open garrison exchange's view,
    which names its garrison by object index (`DecisionView::Exchange::garrison`: a leak of an
    index, the adventure lane's inbox); row 27's guards until T6e4b.
- **Tests:** `h3-game`'s `tests/world.rs` (`holds`: properties 1 and 3 for every player; the pair
  of property 2 over another's treasury, spell points, spells and backpack; an open decision's
  renumbered object; a logged quest's unseen hero) and `holds` called about 30 times in 19 feature
  test files at the moment their decision or window is open (a worker sub-agent: every line and
  region of the new code covered by `h3-game`'s own tests). It found one bug: the viewer's build
  town events were dropped from a world whose calendar kept nothing else (fixed). `h3-sim`'s
  `every_players_world_of_the_played_maps_shows_it_the_game_and_is_its_own`: the five fixture
  maps played a week by the computers, properties 1 and 3 for both players at every answer and
  every 11th command (a throwaway run: every command of two weeks, about 4 600, all held).
- **Verify:** the adventure scope with original data (it covers `h3-game` and `h3-adventure`): all
  pass but `check-lane` (`--cross-lane` passes) and `master`'s 4 coverage regions
  (`setup.rs:968`); bench-check passes (no hot path changed; each workload within +0.2 %);
  `h3-sim`'s and `h3-towns`' tests and the workspace's clippy pass.
- No version moved; no rule's behaviour changed. The adventure and town lanes told (inbox).

## T6e4b1 — another hero's points, the kinds and an open question in the world (2026-12-15, increment 6)

- **Start.** A cloud clone at `master` 8f35677 (T6e4a's #1693 merged); the PC's engine set
  staged at the start; the setup's baseline verified at once (CI's fingerprint on `master`'s
  code, the light gates). **AI-Q87:** T6e4b cut in two (T6e4b1 rows 31 and 27, T6e4b2 the Grail
  and the cost); `cross-lane` again (adventure).
- **Built** (`cross-lane` under AI-Q82 (1); the modules' documentation the record):
  - **Row 31, `h3_game`'s `state/world.rs`:** every other player's heroes' `movement` and
    `max_movement` (never shown, ADV-FOG-006; the world had kept the game's) are their world's day
    maximum, none spent: `AdventureState::start_turn` on the world for each other player, after
    the hero store is built (their world's details and army; no week marks, the world keeping only
    the viewer's heroes' since T6e1; the towns' sea points 0 since T6e3, the seen Lighthouses'
    flags public). The port reads an enemy's points anew (`day_maximum_of`), so its reads and the
    stored fields agree.
  - **Row 46, new** (survey §5.2): another computer's kind (the player record's +0x34,
    GAM-SET-005's draw from the setup stream, never shown) gives its heroes the computer's
    movement bonus (`computer_points`: 75, 75 or 125 by kind at the bonus's difficulties), which
    row 31's points and every enemy reach read. The adventure part's world keeps the viewer's own
    kind and a human's (`HUMAN_KIND`, public), every other computer's its seat's start, 0.
  - **Row 27, `h3_adventure`'s `world/contents.rs`:** `WorldShown::offer` (new, the caller's:
    `GameState::world` passes the viewer's open offer). At the object it names: a `Fight` at an
    artifact or a scroll, the guards' first stack it names alone in slot 0 at its word's least
    count (`question: true`); a `JoinForGold`, the monster's count its price over the creature's
    cost in the price resource (`monsters::join_count`, `join_price`'s converse); a dwelling's
    `Guarded`, its week's guards the named creature alone at the word's least
    (`DwellingWeek::with_guards`). A free join, a flight, a pile's, a mine's, a bank's, a box's
    or the Pyramid's question tells nothing the world hides.
  - **`AdventureState::question_guards(part, offer)`** (ADV-PIK-007's view, the adventure lane's)
    tells an artifact or a scroll by its object kind instead of by what it carries: the world's
    artifacts carry none (rows 32, 45), so the world of a world lost the question's guards
    (property 3 failed on the first test). Equivalent in every game: `visit_artifact` takes an
    artifact that carries none off the map without a question. Its one caller outside the crate,
    `h3_game::observe`, passes the part.
  - **Property 1's row-27 gap closed** (`comparable` in `h3-game`'s and `h3-sim`'s tests); two
    remain (T6e3's garrison-hero mark, the open exchange's index).
- **Tests:** `h3-adventure`: `a_monsters_price_to_join_tells_its_count_in_a_world`,
  `a_guarded_artifacts_question_names_the_guards_a_world_keeps`,
  `a_dwellings_guards_question_names_the_guards_a_world_keeps` (each a pair of property 2 and
  properties 1 and 3; the questions that tell nothing), `another_computers_kind_is_its_seats_start_in_a_world`;
  `h3-game`: `another_players_heroes_have_their_worlds_day_maximum_left` (blue's hero walked out
  and back: one world for red, its points the world's maximum), `holds` and the world's guards or
  count at the three questions' feature tests (`monsters.rs`, `dwellings.rs`, `rewards.rs`);
  `h3-sim`'s played maps hold properties 1 and 3 without the row-27 gap.
- **Verify:** the adventure scope with original data (it covers `h3-game` and `h3-adventure`): all
  pass but `check-lane` (`--cross-lane` passes) and `master`'s 4 coverage regions
  (`setup.rs:968`; `join_count`'s three early returns found and covered by
  `a_join_count_needs_the_monsters_parameters_and_a_creature_that_costs_their_resource`);
  bench-check passes (no hot path changed; every workload within ±1.7 % of the stored baselines,
  the fork workloads +1.4 % alike, which this change does not reach); `h3-sim`'s tests and
  `cargo check --workspace --all-targets` pass.
- No version moved; no rule's behaviour in a game changed. The adventure lane told (inbox).

## T6e4b2 — the Grail in the world; the world's cost (2026-12-15, increment 6)

- **Start.** A cloud clone at `master` 11faddd (T6e4b1's #1698 merged); the PC's engine set
  staged at the start; the setup's baseline verified at once (CI's fingerprint on `master`'s
  code, the light gates). **AI-Q88:** T6e4b2 whole; the design's "else its target" (it read the
  hidden Grail) replaced by a fit whose view shows nothing the viewer knows; the presence from
  what the viewer is shown as its own.
- **Built** (`cross-lane` under AI-Q82 (1), AI-Q87; the modules' documentation the record):
  - **Rows 4 and 19, `h3_game`'s `state/world/grail.rs` (new):** the world's Grail from the
    viewer's puzzle (`puzzle`) and observation. Each tile of the map fits when the view it would
    lay (`PuzzleParams::origin`) agrees with the tiles shown: off the map where shown off it, on it
    with the shown terrain where the viewer knows the terrain (`TileView::Ground`, `Seen`). One
    placement among the fits: its first tile; several: the first fitting tile whose view shows no
    known tile, else the first fitting tile; the scan stops once several placements and such a tile
    are found. No view (no Obelisk numbered, no place): no Grail. The world of a world picks the
    same (its view shows the known terrain and the deep fog, so its fits are among the game's). The
    presence: buried, but where a hero whose details the viewer is shown carries the Grail's
    artifact or a town of its own has a building of the Grail's role. The finder (GAM-SCO-001, the
    observation's score at the end) the viewer's alone.
  - **`h3_adventure`:** `WorldShown::grail: Option<(Pos, bool)>` (the caller's), kept as the
    static map's place and the merchants' block's presence (`Merchants::world`, the town lane's
    file, takes it).
  - **Found: property 1 broke on any map with an unseen Obelisk.** The world's static map numbers
    the Obelisks it keeps (T6e1), so `obelisk_count` (the observation's `ObeliskCount::numbered`,
    the puzzle's n, public) fell to the seen ones. `StaticMap::unseen_obelisks` (0 in a game) now
    counts the others after the kept ones' numbers; `obelisks()` lists the kept ones. No fixture of
    T6e1 to T6e4b1 had an unseen Obelisk.
  - **The cost, `h3 ai computer --worlds true`:** `h3_sim::computer::play_with` (`play` with a
    hook before each computer's command) builds the acting player's world there, timed apart
    (`ComputerReport::worlds`, `world_secs`). Measured (`E31-design.md` §5, "The cost"): 0.84 M Ir
    and 0.075 ms a world on `computer-turns-towns-36`'s games (about 28 % of `choose`'s own count a
    command); 46 M Ir and 3.3 ms on Myth and Legend (XL, Impossible), a mean turn of about 450 ms
    for the faithful's 220 ms, past ADR-0030 point 13's 300 ms; 61 % of the XL world the fringe
    test per tile (`fog::on_fringe`), the Grail's scan below 1 %. Recorded for T6g: a fringe plane
    built once a world first, then the host's cache.
- **Tests:** `h3-game`'s `tests/world_grail.rs`: the one placement's first tile on the
  computer's Grail map (10 × 10) and the pairs of the Grail moved to another tile of that
  placement, a Grail whose view reaches past the map's edge; before a piece the first tile, a pair of another placement, no Grail without an
  Obelisk; on grass 16 × 16 the unknown fit (its view on hidden tiles) and a pair; on grass 7 × 7
  every fit known, the first; the presence by a carried Grail and by a town's building, the finder
  the viewer's; [`holds`] (properties 1 and 3) on each. `h3-adventure`: the world's Grail the
  caller's, never the game's; the unseen Obelisk counted in the world and its world. `h3-cli`: the
  games the same with `--worlds`, a world a computer's command.
- **Verify:** the adventure scope with original data (it covers `h3-game` and `h3-adventure`): all
  pass but `check-lane` (`--cross-lane` passes) and `master`'s 4 coverage regions (`setup.rs:968`;
  the first run found the fit's arms for a tile shown off the map uncovered, then covered by a
  Grail whose view reaches past the map's edge); bench-check passes (no workload's count moved past
  its gate: `choose` reads nothing new); `h3-sim`'s tests, `h3-cli`'s computer test and `cargo
  check --workspace --all-targets` pass.
- No version moved; no rule's behaviour in a game changed. The adventure and town lanes told
  (inboxes).

## T6f1 — `choose_fair`: the port on the player's world (2026-12-15, increment 6)

- **Start.** A cloud clone at `master` 5f78f3b (T6e4b2's #1701 merged); the PC's engine set
  staged at the start; the setup's baseline stopped once `master` moved to 2dc8704 (the town
  lane's E09 close, #1705: `POLICY_VERSION` 30, the computer's Town Portal under AI-QUIRK-1), the
  branch cut from it. **AI-Q89:** T6f cut in two, T6f1 `choose_fair` and its property, T6f2 every
  host's choice (the ai lane's and the server's, one `cross-lane` session).
- **Built** (the ai lane's `h3_game::computer` alone; CPU-TRN-007 new):
  - **`choose_fair`** (`mod.rs`), `choose`'s signature: `choose`'s body is now `play`, taking the
    variant's fog; `choose` plays the game with `SearchFog::Computer`, `choose_fair` the player's
    world (`GameState::world`) with `SearchFog::Human`, the world's seed from a copy of the stream
    (`rng.clone().next_u64()`, as `h3_battle_ai::choose_fair`: the policy's draws in `choose`'s
    order). **No world for a player that does not play:** `plays` repeats `play`'s gates on the
    game (no other player's level-up holds it; the player acts, has a decision or a level-up, or
    its memory holds an errand of the day, `Memory::errand_on`), facts the player knows, so a host
    that asks each player in turn builds one world a command.
  - **The fog** is the planner's (`Planner::fog`, the faithful's in `Planner::new`), passed from
    `play` through `turn::step`, the hire's `Hiring` (the prospects' search), the walk's `Ctx` (the
    replans) and `hero_turn`, `search_and_walk`, `planning` to the three planning searches
    (`plan/reach.rs`' hero search and claims, `plan/field.rs`). The threat searches
    (`plan/danger.rs`, `start.rs`) run mode 3, which has no fog test (`h3_adventure`'s
    `SearchFog`), and keep `Computer` for both variants (commented). No choice of `choose`
    changed: `POLICY_VERSION` stays 30, the memory's encoding v20 (a `Memory` carries no variant;
    T6f2's hosts keep them apart).
- **Tests:** `h3-game`'s `computer/tests/fair.rs` (new): the planning fixture's 12 × 12 town game
  (`plan::tests::wide_town`'s) played three days by red and blue fair, every command applied, each
  call equal on the game's own world and on a pair with the other's treasury moved (command,
  memory, stream); red's hero walks on day 1; in blue's turn red's call gives none and draws
  nothing. The level-up test: while blue's level-up holds the game red's fair call gives none and
  draws nothing, blue's answers as the faithful's; in a battle none. `plan/tests.rs`: with the
  human's fog no unexplored tile is a candidate, where the computer's fog lists some. `h3-sim`'s
  `computer/tests.rs`: `fair_days` (every player fair, the host's battle seat, the game's own world
  at each answer and every 7th command giving the same command, memory and stream, every command
  applied) on the five played maps for a week, and a proptest on random towns (12 cases, as the
  faithful's: buildings, garrisons, treasuries, difficulty).
- **Verify:** the ai scope with original data: all pass but `master`'s 4 coverage regions
  (`setup.rs:968`; every line of the change covered by `h3-game`'s own tests) and the original-data
  step, its debug example (`h3-sim`'s `original_data`, the faithful's play of the shipped maps)
  stopped after 20 minutes as at T6c2b and T6e1; `check-rules` failed on its first run only
  (CPU-TRN-007's markers before its catalog entry). bench-check passes, `computer-turns-towns-36`
  +0.79 % (inside the sandbox's drift; `choose`'s games unchanged). `master` 0692fda merged in
  (clients only).

## T6f2 — every host's choice of variant (2026-12-16, increment 6)

- **Start.** A cloud clone at `master` dddaeaf (T6f1's #1708 merged); the PC's engine set staged
  at the start; the setup's baseline ran only the light gates (the code verified on CI).
  **AI-Q90:** T6f2 whole, one `cross-lane` pull request (server); the server's handed-over colours
  in the offer's `Computer` variant (`Fair` the fair, `AllSeeing` the faithful; no wire change); a
  fair host's neutral seat fair too.
- **Built:**
  - **`h3_game::computer::Variant`** (`mod.rs`, the ai lane's): `Faithful` (the default) or
    `Fair`; `Variant::choose` is `choose`'s or `choose_fair`'s. One variant a host for a game's
    life: a `Memory` carries no variant, so no memory passes between them.
  - **`h3_sim::computer`**: `Host::new` and `every` take the variant, `restarted` keeps it,
    `variant()` reads it; `next` asks `Variant::choose`; its battle seat and its neutral seat are
    the variant's, `fight` (public: `h3_battle_ai::choose` or `choose_fair`). `play` and
    `play_with` take the variant; `battle_command` (`h3 ai trace`) stays faithful. The env's seats:
    `AdventureEnv::with_computers(seats, variant, seed)`. The original-data example plays the
    faithful.
  - **`h3 ai computer --variant faithful|fair`** (the gated workload stays faithful: its count is
    `choose`'s) and **`h3 ai sweep --variant`**: each result names its variant (`variant`, a
    result before T6f2 the faithful's), a run refuses a folder that holds the other's, the
    summary's title names them.
  - **The server** (`cross-lane`): `GameSession::computer(computer, seed, variant, out)` keeps the
    variant (every colour's; the faithful before a host names one), `choose` asks it;
    `h3-server`'s `whole::variant` maps the offer's `Computer` (`Fair` the fair, `AllSeeing` the
    faithful) beside its battle bot, at each hosting (a restore's memories are its last
    hosting's; the offer is the operator's). The lobby's `Computer` and the configuration's docs
    say so; the wire is unchanged (no protocol version). `docs/06-security.md`'s whole-game line
    and ADR-0030 point 14 amended in `shared/e31-t6f2`.
- **Tests:** `h3-game`'s `fair.rs`: each variant chooses as its entry (command, memory, stream).
  `h3-sim`: the host test's fair arm (a restart keeps the variant; a fair host's game on the town
  map is `play`'s fair game); `fair_days` on a fair host (the fair battle seats; the first map's
  game equal to the fair `play`'s); the env's every-seat test in both variants. `h3-cli`: the
  computer's fair games to day 4 and `--variant`'s words; the sweep's fair game into another
  folder is the fair `play`'s, the faithful's folder refused. `h3-protocol`'s `game_players.rs`:
  the handed-over colour is played as the env's host of the same variant in both variants (the
  other tests the faithful's). `h3-server`: the offer's setting's variants.
- **Verify:** the ai scope with original data: all pass but `check-lane` (`--cross-lane` passes),
  `master`'s 4 coverage regions (`setup.rs:968`) and the original-data step, its debug example (the
  faithful play of the shipped maps, unchanged) stopped after 17 minutes as at T6f1; bench-check
  passes, `computer-turns-towns-36` +0.79 % (as T6f1's: `choose`'s games unchanged). Beside it:
  `h3-protocol`'s 286 and `h3-server`'s 206 tests, `cargo clippy --workspace --all-targets`, the
  clients' clippy of `h3-map-client` (SDL's build packages installed first) and its 18 remote
  tests. #1715 (`shared/e31-t6f2`) merged before; `master` 883af02 merged in.

## T6g — the close: the world's cost, the sweeps, the budget, the exit (2026-12-16, increment 6)

- **Start.** A cloud clone at `master` d1d5849 (T6f2's #1716 merged); the PC's engine set staged at
  the start; the setup's baseline ran only the light gates (the code verified on CI). **AI-Q91:**
  T6g whole, sub-agents used efficiently (two, read-only or throwaway: the exit's audit and the
  loop's diagnosis); the world's cost cut `cross-lane` in `h3-adventure` (the adventure lane told).
  `master` 3cb54e8 (#1717, E12 T32's quick view, which touched both world builders) merged in
  before the sweeps.
- **The world's cost** (`E31-design.md` §5, "Cut at T6g"; no world changed): `h3-adventure`'s
  `state/world.rs` `Sight` is two planes built once a world from `fog::Sight::of` (the tiles seen
  whole; the tiles near, explored or on the fringe) in place of `on_fringe` read at each tile and
  each object's tile; `Sight::sees(object, monster)` reads a footprint's window a row of eight
  columns at a time up to its last row (a blocker's `cut` and a typed object's test from the
  bits, in place of 48 offsets an object); the deep fog's tile loop reads the near plane row by
  row; `Visits::remembered(player, heroes)` looks the player's and its heroes' bits up once for
  every object the world does not see. Measured on Myth and Legend (XL, Impossible, days 1 to 7,
  `h3 ai computer --worlds true`, 3 557 worlds, the games equal): 3.30 ms a world (`master`) →
  1.82 (the planes) → 1.62 (the set bits) → 1.39 ms. What is left (callgrind on days 1 and 2,
  884 worlds, before the windows: about 13.9 M Ir a world) is the game's observation, about half
  (its objects' test through `MapObject::tiles`' 48 offsets 27 %, the heroes' views), and
  `StaticMap::finish`'s hash about a tenth: neither the world's own code, and a faster
  `TileMask::offsets` would move a dozen other lanes' workloads past their 2 % gates. The slowest
  game (Myth and Legend, faithful profile, Impossible, fair) 307 ms a turn → 286 ms in a sweep of
  its two profiles; the fair games equal to `master`'s (`h3 ai computer --variant fair`, the same
  command counts).
- **The first fair sweep** (on the cost cut alone, every shipped map, both profiles, five
  difficulties, to day 28): 1 600 games played; problems in 45: (1) **44 refused a map garrison's
  army command** (`DecisionOpen`; Manifest Destiny and Unholy Quest from day 1, hundreds a game,
  each dropping its errand): the world numbers its objects anew, and the fair player named the
  open exchange's garrison by the world's index. Fixed: `choose_fair` maps the command to the
  game's (`in_game`: `ArmyRef::MapGarrison`, the only object index a command holds, by the
  object's type and anchor, `GameState::index_from_world`, the inverse of the world's
  `renumbered`); an errand's steps keep the world's index, stable while its exchange is open. (2)
  **One turn of 2 358 commands** (Sangraal's Thief Allied, strict-fixed, Expert, player 1 on days
  16, 20, 23 and 26; 11.6 s, the game's mean 214 ms, over M's 160): a sub-agent's diagnosis (a
  throwaway harness, the game's hash reproduced): the world paired the Subterranean Gates it keeps
  anew (`channels::build`'s nearest pairing over the kept ones), so its search sent hero 12
  through the gate at (45, 28, 1) toward a pair the game does not have; the engine took it to the
  game's pair and the next world said the same, 771 round trips of `Revisit`, bounded only by the
  port's own count of points (`choose` on the same states goes through once). Fixed:
  `Channels::with_gate_pairs`, a kept gate's pair the game's where the world keeps it, else none
  (as an unseen monolith's exit). (3) **One refused landing** (Myth and Legend, faithful profile,
  Impossible, day 20, hero 4 onto (80, 86), `Landing`): an event lies there (class 26), which no
  world keeps; **AI-Q92:** AI-STUB-45, the world marking the tiles a landing refuses in increment
  7. A second, bounded cycle seen in the diagnosis (a hero stepping off and back onto a dwelling to
  hire, 8 times, 32 commands: the world shows an emptied dwelling's week start again) joins the
  design note's guesses that change the play. Its times ran beside the session's builds, so they
  are not the budget's.
- **Tests:** `h3-adventure`'s `state/tests/world_sight.rs`: the property (96 cases) that the
  sight's planes and windows read what the tile-by-tile reads read, on maps 1 to 140 wide on two
  levels and anchors past every edge, in either profile, a monster or not (two mutations of the
  window caught); a viewer of no tiles sees nothing; a kept gate leads where the game's does or
  nowhere (ADV-TEL-002; fails without the fix). `h3-game`'s `computer/tests/fair.rs`: a fair
  command names a map garrison by the game's index (each army command's slots; fails without the
  translation); `plan/gates/tests.rs`: a town the hero left by a free jump is closed to its
  planning, either end of the jump, another hero's leaving nothing; the walk's gate test records
  the town on the fixed side alone; the memory's encodings with the new list (its order refused).
- **The sweeps** (AI-Q92: both variants; `h3 ai sweep original-data/install/Maps --days 28
  --profiles base:faithful,base:strict-fixed --difficulties 0,1,2,3,4 --threads 2 --hang-s 300
  --variant <v>` in release on the final code, each alone on the two CPUs): **The fair variant:** 1 600 games (a run of 57 minutes, 3 424 s, the longest game 63 s;
  its strict-fixed 800 played again on the final code, the faithful profile's standing, their
  hashes equal on the final binary), every game played to the end of day 28; **one problem**, AI-STUB-45's
  landing (Myth and Legend, faithful profile, Impossible, day 20, as in the first sweep); no
  other refusal, stall, turn past its bound, battle past `--battle-rounds`, battle ended by the
  simulation, defaulted level-up or decision, dropped errand. Faithful profile 104 160 computer
  turns, 3 609 902 commands (664 429 answers, 261 274 battle commands), the longest turn 280
  frame commands (Back For Revenge, Expert); strict-fixed 104 160 turns, 3 525 578 commands
  (675 027 answers, 238 433 battle commands), the longest 167 (Caught in the Middle, Expert).

  | size | maps | faithful mean | strict-fixed mean | slowest game's mean | worst turn |
  |---|---|---|---|---|---|
  | S (36) | 32 | 12.6 ms | 11.7 ms | 39.7 ms (Dungeon Keeper, faithful, Hard) | 178 ms (Good to Go, strict-fixed, Impossible, day 5) |
  | M (72) | 71 | 29.5 ms | 27.0 ms | 153.9 ms (Hoard(Allies), faithful, Impossible) | 407 ms (the same game, day 20) |
  | L (108) | 38 | 34.9 ms | 32.8 ms | 110.7 ms (The Gauntlet, faithful, Impossible) | 313 ms (Meeting in Muzgob(Allies), strict-fixed, Impossible, day 27) |
  | XL (144) | 19 | 68.6 ms | 64.8 ms | 280.0 ms (Myth and Legend, faithful, Impossible) | 722 ms (the same game, day 16) |

  The fair player's turns cost less than the faithful's of increment 5 on the larger maps (M 37.6,
  L 56.1, XL 98.2 ms at T5i): it plans over the objects it knows; its slowest games are the ones
  with the most worlds a turn.
  **The faithful variant:** 1 600 games, every one played to the end of day 28 without a
  problem on the final code (its first run, before the gate fix, had one hang, below; the faithful
  profile's 800 games stand from it, their hashes equal on the final binary; the strict-fixed
  800 played again; the longest game 52 s). Faithful profile 104 160 turns, 4 489 488 commands
  (294 717 answers, 794 066 battle commands), the longest turn 314 (Merchant Princes, Expert);
  strict-fixed 104 160 turns, 4 453 910 commands (293 136 answers, 777 791 battle commands), the
  longest 204 (A Viking We Shall Go Allied, Impossible).

  | size | maps | faithful mean | strict-fixed mean | slowest game's mean | worst turn |
  |---|---|---|---|---|---|
  | S (36) | 32 | 10.8 ms | 10.2 ms | 47.6 ms (Good to Go, strict-fixed, Impossible) | 656 ms (the same game, day 9) |
  | M (72) | 71 | 32.3 ms | 30.4 ms | 112.9 ms (Hoard, faithful, Impossible) | 460 ms (Hold the middle, faithful, Impossible, day 28) |
  | L (108) | 38 | 48.4 ms | 46.9 ms | 150.2 ms (Noahs Ark, strict-fixed, Impossible) | 701 ms (Peaceful Ending - Allied, faithful, Impossible, day 27) |
  | XL (144) | 19 | 85.8 ms | 83.3 ms | 232.0 ms (Myth and Legend, strict-fixed, Impossible) | 647 ms (War of the Mighty, faithful, Impossible, day 25) |

  The faithful's turns cost less than at T5i on M to XL (37.6, 56.1 and 98.2 ms there) and more
  on Good to Go: 36.7 ms at T5i, 50.7 ms in the first run (in the sweep's pairing with another
  map's game), 49.2 and 49.5 again beside its faithful twin, 48.6 on `master` d1d5849's binary,
  47.6 in the final run: at S's 50 ms since increment 6's town travel (AI-Q93: held, watched).
- **The faithful's hang** (the first run: A Warm and Familiar Place, strict-fixed, Expert, still
  playing after 300 s; on `master` d1d5849's binary too): a sub-agent's diagnosis (an instrumented
  throwaway build and a first-parent bisect): `choose` returns, but red's turn on day 19 never
  ends: hero 2 (1 952 points) jumps between its towns 1 and 0 through the Castle Gate, about
  19 600 jumps in 20 s, the points unchanged, since without AI-QUIRK-1 the engine's jump is free
  (TWN-CGT-002's fixed side, priced 0 by the search, CPU-PTH-008). At town 0, threatened by one
  enemy hero, the candidates are the enemy heroes within the points (`plan/reach.rs`), the one
  at (21, 18, 1) reached through the gate; at town 1 the threatened town 0 is a candidate at cost
  0 worth MUST/2 (`towns.rs`), so it jumps back; the host's turn bound (30 846 599 commands) would
  end it after about four hours. In since T6c2a (0024f52d, the walk's jump), shown from E12
  T27a (0919a50a, the import typing the Eye, Hut and Cover of the Magi changed the game's course);
  under AI-QUIRK-1 each jump costs 100 points and it stops after about 19. **AI-Q93:** fixed
  narrowly: `Turn::gated` (memory v21), the walk records the town a free jump leaves
  (`walk/gate.rs`, without AI-QUIRK-1 alone), the hero's planning reads that town's gate closed
  for the rest of the turn (`Gates::closing`, `Planner::gated`); `POLICY_VERSION` 31; the faithful
  profile's games unchanged. The game now plays to day 28 in both variants and profiles.
- **The budget** (ADR-0030 point 13): **held**: every game's mean turn within its size's budget in both variants, no turn over 1 s
  (the fair one's slowest 39.7, 153.9, 110.7 and 280.0 ms, the worst turn 722 ms; the faithful
  one's 47.6, 112.9, 150.2 and 232.0 ms, the worst 701 ms). No optimisation due; the next close's
  sweep reads Good to Go (S) and Hoard(Allies) (M, fair, 96 % of its budget) first.
- **The exit's audit** (a sub-agent, read-only, beside the first sweep): survey §5.2's 46 rows
  each with its replacement in `E31-design.md` §5 and its sign in the code; none missing. The 18
  registered AI stubs each with its `where` and marker; the five lifted in increment 6 (-40, -36,
  -19, -34, -22) neither registered nor marked; no lifting condition met (AI-STUB-44's waits on
  increment 7's head-to-head, the market guess's measure). Fixed: `h3-adventure`'s `search.rs`
  still said the computer answers neither town jump (`AI-STUB-22`); survey row 30 still named
  AI-STUB-43 open (lifted at E09 T92c); the AI stubs listed under the town's and the rmg's blocks
  of `docs/stubs.toml` now under their own. The exit's three conditions: one projection, one
  command (T6f1's property on the fixture, the played maps and random towns); increment 5's games pass with the fair variant (its sweep's one problem AI-STUB-45's, AI-Q92); the
  budget per size held.
- **Verify** (in pieces: the cloud environment restarted twice during it): the ai scope: fmt,
  clippy, the checks, test (520 s), determinism (448 s), ffi-smoke, doc-drift pass; coverage
  only `master`'s 4 regions (`setup.rs:968`; the first run also found `Gates::closing`'s branch
  for a town with no gate, covered since); `check-lane` passes with `--cross-lane`; bench-check
  `computer-turns-towns-36` +0.79 % (as T6f1's and T6f2's: `choose`'s games unchanged; the four
  `batch-*` workloads measure the battle crates, unchanged). The adventure scope with original
  data: test (454 s), original-data (133 s), determinism pass, coverage only `master`'s 4 regions
  (the world's new code covered); its bench workloads build no world (CI runs them).
  `cargo clippy --workspace --all-targets` and `h3-cli`'s tests pass. `master` 033b30f merged in
  before the strict-fixed halves were played again.

## T7a — increment 7 refined; the world's landing refusal (2026-12-21, increment 7)

- **The refinement** (AI-Q94, the user at the session's start): increment 7 cut in six, T7a the
  world's landing refusal, T7b the head-to-head harness, T7c the measurement (its checkpoint cuts
  T7d), T7d the guesses, T7e the callers' defaults, T7f the closure; one task a session or two
  small ones. The head to head: the original generator's S maps for two players for the bulk and
  the installation's six (A Warm and Familiar Place, Dungeon Keeper, Fort Noxis, Key to Victory,
  Knee Deep in the Dead, Twins; counted from the maps' headers: 160 maps, six S for two players
  beside the tutorial) reported apart, each map twice with the colours swapped; both profiles and
  the five difficulties spread evenly; a battle's unowned side by the variant of the hero it
  fights (so that each variant meets the neutrals as in its own games; ADR-0030 point 14 is
  amended at T7b, whose host gives each seat its variant); a game not over by the day limit (a
  pilot's) a draw, half a point each. The exit in the epic file.
- **Built** (`cross-lane`: `h3_adventure`'s `state/world.rs`, the adventure lane's since T6d;
  told in its inbox): `landing_mark` keeps an event lying on a coast tile the viewer's team
  explored as an event on those of its tiles alone (its blocked and drawn masks cut to them) that
  fires for nobody (colours 0, not for computers), gives nothing (an empty record), has no guards,
  contents or monster and is never removed; an event on no such tile stays out of the world, as
  before. `world_map` puts each kept event among the static map's events (`StaticMap::put`'s
  `event` flag), so `free_coast` refuses the landing there (ADV-SEA-003) and nothing else of it
  acts: `firing_event` never picks it, a path never stops on it, no view holds it (ADV-FOG-007).
  AI-STUB-45 lifted (its registry entry and marker gone; `E31-design.md` §5's guess pruned).
  `POLICY_VERSION` 32 (the fair variant's landings; CPU-TRN-007 amended); the faithful variant's
  choices, every hash, replay and encoding unchanged.
- **Agent decisions** (change freely): *explored, not the fringe*: a human's path never ends on
  an unexplored tile (`SearchFog::Human`, the fair planner's), and the refusal is told only by a
  path to the tile, so the team's explored layer bounds what the player may know (property 2
  then holds with the path's fact counted public: two games that differ by an event on the
  explored coast are told apart by a boat's legal moves, ADV-SEA-003's last sentence). *An event
  as the mark, not a new field:* the static map already refuses a landing on any event's tile
  whatever it fires for, so a blank event carries the fact without a new state field, hash or
  encoding. *Inland events stay out:* their one public trace is a dig's refusal on their tile
  (TWN-DIG-001, `TWN-QUIRK-35`), met only by a hero standing there; the fair computer digs only
  where its world's Grail lies (T6e4b2's guess), so a refused dig there would show in a sweep as
  a refused command, none seen in T6g's 1 600 fair games.
- **Tests:** `h3-adventure`'s `state/tests/world.rs`,
  `a_world_keeps_the_landings_its_viewers_explored_coast_refuses` (both profiles: on a coast map
  with events on the explored coast, the unexplored coast and explored land, red's world keeps
  the first alone, blank, refusing the landing as the game does and firing for nobody; the three
  properties for red, blue and a viewer not of the game; one world for red across the events'
  contents and the unexplored and inland ones; blue's world keeping those on the coast it
  explored); the world tests' rules gained `t:event` (last).
- **Verify:** the adventure scope with original data: all pass but `check-lane` (`--cross-lane`
  ok) and `master`'s 4 coverage regions (`h3-game`'s `setup.rs:972`); test 501 s, determinism
  636 s, bench-check 828 s (passes), original-data 96 s. The ai scope (no original data): all
  pass but `check-lane` and the same 4 regions; test 459 s, determinism 60 s, ffi-smoke,
  bench-check 1 183 s (passes). `cargo clippy --workspace --all-targets -- -D warnings` clean. No
  sweep: the change touches only a fair world's events on the explored coast (T6g's one AI-STUB-45
  game); T7c's runs play the fair variant again.

## T7b1 — the host with a variant per seat (2026-12-21, increment 7)

- **The cut** (AI-Q95, the user at the session's start): T7b in two, T7b1 the host now, T7b2
  `h3 ai duel` next session.
- **ADR-0030 point 14 amended** (`shared/e31-t7b1-host-seats`, #1740, merged first): a host plays
  each seat in a variant fixed for its life, a player's commands and battle sides by its own
  (so no memory passes between variants); a battle's unowned side by the variant of the hosted
  player whose side it fights, else (an outside seat's or nobody's) by the neutral seat's own
  (AI-Q94 (3)); a real game's hosts one variant for every seat, the head to head one each player.
- **Built** (`h3-sim`'s `computer.rs`): `Host::seated(seed, players, &[(Seat, Variant)])` (a
  seat named twice takes its first variant), `Host::new` and `every` through it with one variant;
  each `Computer` keeps its variant, the neutral seat its own beside the system's stream;
  `Host::variant_of(seat)` replaces `variant()`; `restarted` keeps each seat's; `next` and
  `battle` play each player by its variant, an unowned side by `unowned_variant` (its foe's,
  else the neutral's) from the system's stream as before. `battle_command` (`h3 ai trace`'s,
  faithful) inlines the old `unowned`. `h3_game::computer::Variant`'s doc amended. No choice of a
  one-variant host moved: no `POLICY_VERSION`, memory, hash, replay or encoding change.
- **Agent decisions** (change freely): *the neutral seat keeps a variant of its own*, used only
  when its unowned side fights an outside seat (the env's agent) or nobody, so the env's and the
  server's one-variant hosts play exactly as before. *A seat named twice takes its first
  variant* (a plain rule; the duel names each seat once). *`variant_of` replaces `variant()`*: a
  mixed host has no one variant; only tests read it.
- **Tests** (`h3-sim`'s `computer/tests.rs`): `a_seated_host_keeps_each_seats_variant` (one
  variant for every seat equals `Host::every` and `Host::new`; the duel's seats, a repeated seat,
  a player the game lacks; a restart keeps the variants; the unowned side's variant: the hosted
  foe's, else the neutral's, none without the neutral seat) and
  `a_duel_host_plays_each_player_and_its_neutrals_in_its_variant` (the E08 duel to day 3, red fair
  and blue faithful: each player's commands its variant's entry on its own memory and stream,
  red's differing from the faithful entry's at least once; each unowned side the battle seat of
  its foe's variant from the system's stream; the swapped seats give another game; one variant
  for both gives `play`'s hash). The existing host tests read `variant_of`. On the E08 duel and
  the town maps the two battle seats chose alike for every neutral command (a probe over five
  maps, three seeds, 14 days): the neutral routing is checked by its unit test, not by a game.
- **Verify:** the ai scope with original data: all pass but `master`'s 4 coverage regions
  (`h3-game`'s `setup.rs:972`); the original-data step's `h3-sim` example (every shipped map
  checked, one variant) stopped after 19 minutes in debug, then run by hand in release: passed in
  1 968 s (800 games of 160 maps, 1 197 902 commands); `h3-map`'s and `h3-pack-adventure`'s
  examples passed in the step; test 458 s, determinism 571 s, bench-check 1 241 s
  (passes: `ai/batch-system-neutral-v1` +0.83 %, the largest move). `cargo check --workspace
  --all-targets` and `cargo clippy -p h3-cli -p h3-game -p h3-sim --all-targets -- -D warnings`
  clean; `h3-sim`'s 170 tests pass. #1740 merged before the pull request (#1746).

## T7b2 — the head-to-head harness, `h3 ai duel` (2026-12-21, increment 7)

- **Built** (`h3-cli`'s `src/ai/`): `duel.rs`, `h3 ai duel [<maps folder or file>...] [--maps 20]
  [--seed 0] [--days 112] [--out target/duel]`: each map twice with the colours swapped, one
  player the fair variant and the other the faithful one (`Host::seated`), to the game's verdict
  (no `.endless()`) or the day limit (a draw). `games.rs`, new: the sweep's resumable runner
  (result files, markers, `lost`, `hung`, panics) behind a trait, both commands' now; the sweep's
  game driver is `sweep::play_out`, which also stops at a game's end and times each player's
  turns. The sweep's games, files and summary are unchanged (its tests).
- **The generated maps:** `crate::rmg::generate`, `base:faithful`, S, two players, no other
  computers, towns, water and monsters the generator's draw. The map seed names the whole game:
  its last digit the profile (parity) and difficulty (half), its tens one or two levels, and it
  is the game's seed; so twenty in a row are even over the settings and a longer run adds to a
  shorter one. **The shipped maps:** the `.h3m` files among those named that are S and import for
  two players of two teams (the installation's folder gives the six of AI-Q94), each at all ten
  settings.
- **The score:** the mean over *pairs* (a map at a setting, both colours) with a normal 95 %
  interval over the pairs' means; a pair with a game not played out is left out and listed. The
  summary also has the shipped maps one by one, wins, draws and losses by seat, the ends' kinds,
  the games over by every fourth week, both variants' turn times against ADR-0030 point 13's S
  budget, the games with a problem.
- **Agent decisions** (change freely): *pairs, not games, are the interval's unit* (the colour a
  map favours gives a win and a loss, not two independent results). *Every shipped map at all ten
  settings* (six maps cannot be spread evenly otherwise). *Water and monsters drawn at random,
  islands among them* (the generator's own spread; island maps tend to draws). *The neutral
  seat's own variant is the faithful one*: never read, every unowned side fights one of the two.
  *A folder holds one day limit and one `POLICY_VERSION`*. *`--days` 112 until T7c's pilot*. The
  tutorial (`.tut`, S for two) is left out.
- **Found:** the generator gives a colour no town on 3 of the first 1 000 seeds (94, 364, 499),
  so one player is alone: recorded `unplayable` and listed.
- **A trial run** (the harness's check, not T7c's measurement; 320 games to day 112, policy 32,
  about 5 minutes on two CPUs; no refusal, stall, hang or endless battle):

  | | generated (99 pairs) | shipped (60 pairs) |
  |---|---|---|
  | the fair variant's score | 0.242 ± 0.046 | 0.217 ± 0.047 |
  | won, drawn, lost | 19, 58, 121 | 0, 52, 68 |
  | over by day 28, 56, 84, 112 | 65, 120, 133, 140 of 198 | 25, 42, 65, 68 of 120 |

  Both profiles and all five difficulties lie between 0.17 and 0.29. The six maps: A Warm and
  Familiar Place 0.5 (every game a draw), Key to Victory 0.25, Dungeon Keeper, Fort Noxis and
  Twins 0.15, Knee Deep in the Dead 0.1. The seats and winners were checked by a separate loop
  (the test below), so the gap is the players', not the harness's. **For T7c:** it is large
  enough to ask first whether it is the hidden information alone or a fault of the fair variant
  (read a few lost games). Some games' mean turns are over S's 50 ms, for both variants, on maps
  and days the budget's sweep does not cover (to day 28 on shipped maps).
- **Tests** (`ai/tests.rs`): `the_duel_plays_swapped_pairs_to_the_games_end` (the banks fixture,
  whose players hold no town, so every game is over within eight days: ten pairs, four of the
  games again by a plain loop with the same winner, day and hash; a generated pair; resuming, the
  refusals, the command line), `the_duels_summary_scores_pairs` (the interval by hand, a pair
  without a score, the ends, the budget's counts).
- **Verify:** the ai scope (without the original-data step: nothing under `h3-sim`, `h3-map` or
  the packs changed, and the trial run played the shipped maps): all pass but `master`'s 4 coverage
  regions (`h3-game`'s `setup.rs:972`); test 505 s, determinism 442 s, bench-check 1 272 s
  (passes). The scope's clippy leaves `h3-cli` out, so by hand: `cargo clippy -p h3-cli
  --all-targets -- -D warnings` clean (it found two), `h3-cli`'s 39 library tests pass, `cargo
  check --workspace --all-targets` clean after merging `master` 26e30ee.

## T7c1 — the fair player's lost games: four faults, fixed (2026-12-22, increment 7)

- **Commits** (the ai lane's paths alone, not `cross-lane`): `84e7c51`, `1be973f`, `13c81e0`,
  `ca86121`, `42f6e52`, merged at `227d763`; the duel's second mean `5a90c5d`, merged at `156d3e2`.
  T7c's guesses are T7c2 and T7c3, its final measurement T7c5.
- **The answer:** about half of the gap was the variant's fault, not the hidden information's. Four
  faults, one cause behind them: the original plans on a map it sees whole, and the port under the
  human's fog (`SearchFog::Human`, AI-Q41) kept its values while what they rest on was gone.
  Generated maps **0.242 ± 0.046 to 0.369 ± 0.056** (paired by map +0.126 ± 0.062, 99 pairs),
  shipped **0.217 ± 0.047 to 0.354 ± 0.060** (+0.138 ± 0.064, 60 pairs). Parity is 0.5: the rest
  is lost fights (below). The faithful variant did not move (24 games of 6 maps to day 28, policy
  32 against the fixes: same hash, commands and days). No fault shared by both was found.
- **How it was read:** a throwaway dump (never merged) of every hero turn, search, walk and fight.
  The dump is inert: all 320 games of policy 32 again with it, equal to the reference but for
  timings. Slices of about ten games were read, the rest counted by script over all 320, before and
  after.
- **The faults,** each with its commit:
  1. **It visits again what it emptied** (`84e7c51`). The world has no history, so a windmill, water
     wheel, mystical garden, dwelling, magic spring or Seer's Hut looks full each command; the hero
     stands on it and "visits" until its points are gone. (Below, `p0` is the fair player's seat.)
     Windmill, seed 4, `faithful` d2, p0, days 5 and 6; garden, seed 12, `faithful` d1, p0, day 4;
     Dungeon Keeper, `faithful` d0, p0, from day 11. Place: `objects/visits.rs`, `objects/seer.rs`,
     `towns.rs` (`dwelling_value`). Now the turn's record keeps what the player's own visits left
     (`computer/left.rs`), cleared when the week turns.
  2. **It never explores** (`1be973f`). The original values a reached *unexplored* tile
     (CPU-PLN-003); the human's search reaches none. Unexplored places chosen a turn: 0.00 against
     0.66. Now an explored tile that uncovers one stands for it (`plan::frontier`, `plan/reach.rs`).
  3. **It never leaves its starting level** (`13c81e0`). A gate or monolith whose exit it has not
     seen has no exit in its world, so no value. It had heroes on both levels in 13 of 187 games on
     maps of two levels, the faithful one in 175. Now such an entrance is worth an unexplored tile,
     until a visit that week led nowhere; a Whirlpool never (it takes creatures).
  4. **Without a town it stands still** (`ca86121`). The original without a town ignores the fog, so
     it values exploring only with one. Knee Deep in the Dead's first player starts without a town.
     Now exploring is worth 100 000 to it then.
  - `42f6e52`: the untested branches of the first fix's `shop::left` removed, a camp's dialog
    tested.
- **Measured** (the duel's 100 generated maps, 99 pairs; paired to policy 32):

  | | score | won, drawn, lost | against policy 32 |
  |---|---|---|---|
  | policy 32 | 0.242 ± 0.046 | 19, 58, 121 | |
  | faults 1 and 2 | 0.290 ± 0.053 | 40, 35, 123 | +0.048 ± 0.057 |
  | and 3 | 0.369 ± 0.056 | 65, 16, 117 | +0.126 ± 0.062 |
  | and 4 | 0.369 ± 0.056 | 65, 16, 117 | +0.126 ± 0.062 |

  Fault 3's step alone: +0.078 ± 0.053. **Faults 1 and 2 were measured together, not each alone**,
  and their step's interval includes 0. **Fault 4's fix changed no result of the 200 generated
  games** (24 ended in another state). On Knee Deep in the Dead the townless player finds a town in
  1 of its 10 games (0 before) and still loses all ten, nine on day 7. It is kept as a fault
  removed, not as a gain shown.
- **Shipped maps** (10 pairs each, before to after): Dungeon Keeper 0.15 to 0.40, Key to Victory
  0.25 to 0.475, Knee Deep in the Dead 0.10 to 0.30, Twins 0.15 to 0.40, A Warm and Familiar Place
  0.50 to 0.50 (see the scoring), **Fort Noxis 0.15 to 0.05**: worse. There it used to stay home and
  draw; now it goes out and loses its army to guards it takes for weak (6.2 fights lost to neutrals
  per 100 turns, 0.3 before).
- **What it does now** (the 318 games with two foes, fair / faithful):

  | | before | after |
  |---|---|---|
  | hero days without a move | 0.56 / 0.31 | 0.21 / 0.22 |
  | walks that did not move | 0.54 / 0.14 | 0.09 / 0.11 |
  | explored on day 28, % | 29 / 64 | 62 / 64 |
  | mines on day 28 | 3.5 / 10.0 | 8.4 / 9.4 |
  | games with heroes on both levels | 13 / 175 of 187 | 168 / 164 of 193 |
  | fights lost to neutrals per 100 turns | 0.37 / 0.22 | 1.93 / 0.19 |
  | attacks on enemy heroes lost | 21 % / 9 % | 36 % / 10 % |
  | attacks on enemy towns lost | 29 % / 10 % | 37 % / 17 % |

- **The rest of the gap is lost fights.** It moves, explores, builds and hires as the faithful one
  now; it loses 8.0 % of its fights with placed monsters (the faithful 1.0 %), 14 % at neutral towns
  (3.5 %) and the attacks above. The likely cause is the guesses (a monster at its word's least
  count: 48 taken for 20 on seed 0, `faithful` d0, p1, day 2; armies in towns it cannot see).
  That is read from single games, not proven by an experiment: an ablation of the guesses (T7c)
  decides it. Going out more made these losses more frequent, so a better guess should be worth more
  now than on policy 32.
- **The duel's score hides eliminations.** A Warm and Familiar Place's victory condition excludes
  the ordinary conquest (GAM-VIC-015), so a player wiped out by day 41 still "draws" on day 113. 19
  of the reference's 52 shipped draws are the fair player's elimination; scored as losses the
  shipped reference is 0.138, not 0.217. After the fixes the map's 20 draws are 10 eliminations
  each, so 0.354 stands. The score is not changed (its definition is the epic's, AI-Q94); the
  summary shows a second mean beside it since (the last part of this section).
- **Turn time.** Yes, a turn on XL costs more, because the player does more, not because a search is
  dearer. CPU time to day 28 on eight XL maps (`faithful`, d2, one thread, old and new in turn): 202
  to 258 ms a turn (+28 %; the faithful 174), commands +51 %, so 4.8 to 4.1 ms a command. By map
  from 0.87 times (Myth and Legend) to 3.9 times (The Mandate of Heaven, 73 to 285 ms). Wall means
  on a less loaded machine (load rising to 10): Myth and Legend 356 to 346 ms, Race for Ardintinny
  223 to 325, A Viking We Shall Go 39 to 127; worst turns 1 190, 631 and 440 ms. Two means are over
  ADR-0030 point 13's 300 ms and one turn over its 1 s, but policy 32's Myth and Legend, 280 ms at
  most when the budget was set, read 356 here, so the machine inflates them. **The budget is not
  confirmed: it is to be measured on a quiet machine before a turn time is quoted.** The duel's 274
  ms against 195 is wall time under different loads and over different games (6 423 turns against 11
  278) and says little.
- **Agent decisions** (change freely): *the human's fog stays* (AI-Q41, ADR-0030 point 14). Giving
  the fair searches the computer's fog, with fault 1's memory, scored 0.331 ± 0.077 on 40 maps
  (+0.087 ± 0.062) but had moves refused at unexplored tiles, and contradicts AI-Q41's letter.
  *An exploring tile is worth the original's own values* (100, or 100 000 under the turn's flag).
  *100 000 without a town* is mine: the original has no value there. *A Whirlpool is not tried.*
- **Next, by expected worth** (estimates, none measured):
  1. The guesses behind attacks (T7c's ablation): placed monsters, then armies in towns, then enemy
     heroes. Most of the remaining 0.13.
  2. Ground hidden again by a Cover of Darkness counts as new: without a town the hero walks to and
     fro (Knee Deep in the Dead, `faithful` d2, p0, days 2 to 5). The explored count fell at
     some turn in 34 of the 318 dumped games. Remembering what was once seen: the record grows by a
     bit a tile, so an encoding change; small, within its knowledge.
  3. What a lost battle showed is forgotten: 40 of 324 lost targets lost to again. The faithful
     one's rate is the same (10 of 77), so little by itself; less still after 1.
  4. The world's building: system time 13.5 s against the faithful's 2.7 s on Myth and Legend.
     Speed, not strength.
- **Tests:** `computer/left/tests.rs` (new), `plan/tests.rs`, `walk/tests.rs`, `shop/tests.rs`,
  `tests/fair.rs`: each fault on a small map, the encoding, the frontier's cases. CPU-TRN-007
  extended (no new id), survey §5.2's note, the lane's TRAPS.
- **Encoding:** the record gained the list `left` (the versions with the batch's, T7d8).
- **Checked:** `h3-game` 1 106 tests; `h3-sim`'s `computer` 18; `h3-cli`'s `ai::` 26; clippy on the
  three with `-D warnings`; `check-arch`, `-rules`, `-stubs`, `-docs`, `-exe-map`, `-lane --lane
  ai`, `doc-drift`, fmt; `h3-game`'s coverage: no changed line missed, `setup.rs:972`'s 4 regions of
  `master` remain. The final duel: 320 games, no refusal, stall or endless battle. **Not checked:**
  the scoped `cargo xtask verify` as a whole, determinism and bench-check, M and L maps' turn times.
  The duel's binary is `ca86121` with the inert dump; `42f6e52` after it is a refactor by its tests,
  not duelled.

**The duel's second mean: draws with a player already out** (`5a90c5d`)

- **What.** `h3 ai duel`'s summary has a section "Draws with a player already out" under the score:
  the same mean and 95 % interval with a draw counted as lost by the one player out of the game,
  the draws, and how many had the fair and how many the faithful player out, by map set. The score
  itself (a draw is half a point each, AI-Q94) and its tables are unchanged; the module's
  documentation and the section say that it is the agreed one.
- **How.** `DuelResult::standing: Option<[bool; 2]>`, by player index: not defeated at the game's
  end, by the game's own `GameState::defeated` (GAM-END-001 to -003: no town and no hero, or seven
  days without a town). Recorded for every game played out, not only at the limit. Any draw with
  exactly one player out counts, so also one ended by a map's own time limit; both out stays a draw.
- **Older results.** The files carry no format number, only `POLICY_VERSION` and the day limit; the
  field is `#[serde(default)]` as the sweep's later fields are. A result without it reads, counts
  as half a point in the second mean too, and shows in an extra row "not recorded" (policy 32's
  reference: 58 generated and 52 shipped draws; its other lines are unchanged). So its 19
  eliminations cannot be seen from its files: that needs a new run.
- **Tests** (`ai/tests.rs`): `the_duel_records_a_player_out_at_the_limit` (a map written with a
  victory that excludes the conquest, blue with nothing: 20 games, each a draw with blue out, 10
  with the fair player out and 10 with the faithful); the summary's by hand (0.375 ± 0.735 beside
  0.500 ± 0.000, both out, an older file); the swapped pairs' winner stands and loser does not.
- **Checked on** A Warm and Familiar Place, all ten settings, and four generated maps, policy 33,
  day 112: shipped 0.500 ± 0.000 (10), such draws as losses 0.500 ± 0.146 (10); 20 draws, the fair
  player out of 10 and the faithful out of 10. Generated 0.375 ± 0.245 (4) both ways, 4 draws,
  nobody out.

## T7d1 — the fair player opens the merchants' window; AI-STUB-44 closed (2026-12-22, increment 7)

- **Commits** (`cross-lane`: adventure, `h3-adventure`'s `state/world/contents.rs` and
  `state/tests/world_contents.rs`; town, its `town/merchants.rs`): `78dda4d`, `2d0ad0a`, `2cd1e60`,
  `aa9fb04`, merged at `9bb4c49`.
- **Built.** A stock the player is not shown is now an *empty list* in its world (the Artifact
  Merchants' was one empty entry per class; a Black Market's was a list without entries already),
  so the port tells hidden from sold out without a flag, and the faithful variant, whose state
  holds every stock, never reaches the new branches. New module `h3_game::computer::stock`.
  - **CPU-TWN-029, the merchants:** at a visit with room in the backpack the town's market window is
    opened alone when some artifact that may be there passes the purchase's test (CPU-TWN-023); the
    next call's world holds the stock and the purchases are planned from it as before. For the
    building (CPU-TWN-022) the stock is worth what was last seen left, never seen its mean, and 0
    while another own town's merchants stand.
  - **CPU-OBJ-017, a Black Market:** before the first look each entry's mean value over its class's
    artifacts the scenario does not ban; afterwards what its window last showed unsold.
  - **The memory (`stock::Seen`):** what the player last saw left in each Black Market and at the
    merchants, for the whole game (no stock is ever drawn anew). The engine keeps no such knowledge,
    so the policy does, as a human would. The encoding gains it after the towns' counts.
- **A defect found by the duel and fixed (aa9fb04).** The first version remembered the Black Markets
  but not the merchants. One visit opened the window once, as its tests asked, but *every later
  visit* opened it again on a stock already turned down: 41 windows in one day on map 98, 61 of 102
  windows on map 18 (both colours) left with nothing done. No gate saw it: refusals, stalls and
  "turn past its bound" were all 0, and the bound was 24 to 40 million commands in the turns looked
  at, so **"no turn over the bound" says nothing about a loop of this kind**. Now a window that
  sells nothing shows at least one artifact fewer than the player knew of, so none is opened twice
  for the same. After the fix: 5 such windows in 198 games, at most 1 a day.
- **Measured** (`h3 ai duel --maps 100`, seeds 0 to 99, day limit 112; the final code against policy
  32's reference, the unmodified code; map 94 unplayable in both, one town only):

  | | without | with |
  |---|---|---|
  | the fair variant's score, 99 pairs | 0.2424 ± 0.0458 | 0.2374 ± 0.0463 |
  | paired difference by map | | **-0.0051**, 95 % interval -0.0120 to 0.0019 |
  | maps better, worse, equal | | 0, 2, 97 |
  | games with another end state | | 14 of 200 |
  | refusals, stalls, turns past the bound | 0, 0, 0 | 0, 0, 0 |

  **No gain in strength is shown.** The two maps that moved both moved against the change, each one
  game from a draw at the limit to a loss: 57 (fair second) and 78 (fair first). Two maps cannot
  separate that from chance (a sign test gives p = 0.5; the normal interval is rough with 97 zeros),
  and why those two games turned was not looked into.

  | purchases, per 100 games (198 played) | fair | faithful |
  |---|---|---|
  | games with one | 7.1 | 12.1 |
  | artifacts (merchants + Black Market) | 36.4 (64 + 8 in all) | 76.8 (140 + 12) |
  | gold | 430 725 | 564 119 |

  The fair variant built the merchants 13 times, the faithful one 25. Its purchases without the
  change were not counted (the stub says none). Turn times are not comparable: the machine's load
  was 17 to 53 throughout. The counts come from a temporary print in `ai/sweep.rs`, not committed.
- **Not run: the shipped maps** (`ai sweep --variant fair`), to leave the CPUs free. The duel is of
  generated S maps only, where the fair variant bought at a Black Market in 2 games.
- **Lifted or guess kept:** the stub allowed either. Built and kept in here, on fidelity (the
  original buys there, and the fair variant is the same port), not on strength.
- **Tests:** window opened and bought (the faithful visit's very commands), nothing worth buying,
  too poor, backpack full, no merchants standing, the building by guess, by what was seen and with a
  second town; repeated visits after a refused stock and after another's purchase; the guess's mean;
  a Black Market's memory through its purchases and over the next turn's start; both encodings.
- **Beside T7c1's `left`, two memories on purpose:** `left` lives a week (cleared when the week
  turns), holds creature counts and is keyed by the entrance a hero stood on; `stock::Seen` lives
  the whole game, holds artifact ids, is keyed by the object's anchor and also has the merchants,
  which have no tile. One record cleared weekly would bring back the repeated windows every Monday,
  one never cleared would keep windmills empty. `turn::fold` carries both over the start's new
  record. The two were never played together before the merge (T7d8).

## T7d2 — what follows a hero's gain of an artifact: AI-STUB-37 narrowed (2026-12-22, increment 7)

- **Commits** (the ai lane's paths and common ones, not `cross-lane`): `ca04619`, `eac024f`,
  `fda7dd9`, `0294430`, merged at `ffe8cd0`.
- **Read** (survey §3.3, `docs/exe/map.toml`): `hero_give_artifact` 0x4E3070 whole again,
  `hero_build_combination` 0x4DBF30, `ai_artifact_received` 0x433B40 and each call site of both.
  The give equips the artifact at its first position; in SoD, when what it equipped is a part whose
  combination now has every part worn, a player not human has it built at once (its first flag set;
  0x4E30A6 to 0x4E323C), one copy of each part taken from the last position down. Only the artifact
  given is tested: a set the arrangement or an exchange completes stays. The arrangement has 19
  call sites, each right after a give and for a visitor not human: the map's artifacts (six) and
  scrolls (three), sea chest, survivor, corpse, treasure chest, wagon, a monster's treasure, tomb,
  the rewards of a Pandora's Box and an event (per artifact), a Seer's Hut's, the stock's purchases
  (once, after the last). A battle's captures, a bank's artifacts, a war machine, a book and the
  Grail dug build only: the stub's old text ("after each gain") was too wide there.
- **The design: comparison** (CPU-ART-015, `equip::Held`). The engine's step result does not say
  what a visit gave across a question, a battle or a level-up; the hero's artifacts before and after
  do. `Walk::held` is taken before each `MoveHero` and dealt with at the walk's next call, before
  the step's bookkeeping (the original's moment is inside the visit): an errand of the assemblies
  (`Manage::Assemble` at the highest position of a part, so the parts leave as the original takes
  them), then the arrangement where `walk::arranges` says the original arranges. A step onto a hero
  of the team keeps no snapshot (the meeting's exchange is its own). The Artifact Merchants'
  purchase builds before the next one (window left, assembly, window opened again); a Black
  Market's once its window is left, then the arrangement unless the backpack is full. `Turn::held`
  (all own heroes at the turn's end) finds what another player's turn gave; the next turn's first
  step builds it and, as the original, arranges nothing. Both variants share the code; it reads the
  player's own heroes alone, and the object's class as the variant's own state shows it. RoE and AB
  have no combinations in the ruleset, so nothing is built there; the arrangement runs.
- **Where the moment differs, the stub's rest** (AI-STUB-37 narrowed, `equip.rs::Held::builds`; it
  needs a game rule, the engine building at the gain for a player not human): several artifacts of
  one step (captures, a bank, a box) all lie in place before the first build and the one
  arrangement; a Black Market's later purchases are valued with the parts still worn; a defender's
  captures are built only at its next turn's start; a level-up of the same step is answered first.
- **Encoding:** the walk's snapshot, the turn's snapshots, the step `Assemble` (tag 22); the
  versions with the batch's (T7d8).
- **Tests:** `walk/tests/gains.rs` (artifact, random artifact, scroll, sea chest, survivor, box; a
  monster's treasure and a guarded artifact by battles fought; an enemy hero's captures; each
  object class of the shared fixture; a gain with nothing to arrange gives no command and the walk
  ends at the same call; both variants through `choose`, one command more than the plain turn; a
  capture in another player's turn; a Black Market with room and full), `equip/tests.rs` (builds and
  errand by comparison, no combination in the ruleset), `visit/tests.rs` (the merchants' part built
  and the window opened again), the encodings. By class only, not by a visit played: corpse, wagon,
  tomb, treasure chest. No test: the Seer's Hut, the event, the bank's artifacts (its class only).
- **Sweeps** (`h3 ai sweep`, a throwaway counter, days to 28, difficulties 1 and 3, both profiles;
  4 S, 4 M and 2 L shipped maps: Dead and Buried, Chasing a Dream, Time's Up, Adventures of Jared
  Haret; When Dragons Clash, Merchant Princes, Sangraal's Thief, Unexpected Inheritance; Pestilence
  Lake, Peaceful Ending); no refusal, stall, long turn or dropped errand in any:

  | | games | gains | arrangements run | of them with a move | builds |
  |---|---|---|---|---|---|
  | faithful, S | 16 | 124 | 114 | 1 | 0 |
  | faithful, M and L | 24 | 498 | 445 | 9 | 0 |
  | fair, all ten | 40 | 239 | 223 | 2 | 0 |
  | faithful, 16 more maps (15 of SoD, M), `base:faithful`, d3, to day 84 | 16 | 639 | 430 | 21 | 0 |

  So most arrangements change nothing (a first artifact of its slot is worn by the give), and **no
  combination was completed in any of the 96 games**: the builds are shown by tests alone.
- **Duel** (`h3 ai duel original-data/install/Maps --maps 100 --threads 2`, against policy 32's
  reference, 320 games, the same seeds): 58 games end in another state. Generated 0.242 to 0.242
  (6 of 198 moved, no result changed); shipped 0.217 to 0.208 (the paired difference -0.008 ±
  0.016; 52 of 120 moved, 4 results changed: 1 up, 3 down). Dungeon Keeper 0.150 to 0.125, Knee
  Deep in the Dead 0.100 to 0.075, the other four maps equal. No refusal, stall or dropped errand.
- **Nothing to re-record:** the golden replays hold commands, no policy call. The bench map's games
  are the same (8 362 commands, 4 games), one game of it under callgrind 6 984 258 561 to
  6 986 588 933 Ir (+0.03 %): `computer-turns-towns-36` keeps its baseline.
- **Verify:** `h3-game`'s 1 106 tests, `h3-sim`'s 18 `computer` tests, `cargo llvm-cov -p h3-game`
  (no region of the change missed; `master`'s 4 in `setup.rs:972` stay), clippy of the three
  crates, check-arch, -rules, -stubs, -docs, -exe-map, -lane. The duel and the sweeps ran the first
  commit's code and `h3-sim`'s tests the third's; the later code commits are a sort through
  `kernel::order` and early returns rewritten, meant to change no behaviour. Not run: the
  workspace's tests, determinism, bench-check, anything against the running original.

## T7d3 — the selected hero on its tile, a map purchase prepared: AI-STUB-42, -38 narrowed (2026-12-22, increment 7)

- **Commits** (`cross-lane`: adventure, `h3-adventure`'s `search.rs` and `search/tests.rs`):
  `831863d`, `9077a48`, `8fbc705`, `e1c4a47`, merged at `2cb39fb`.
- **Built, AI-STUB-42** (CPU-WLK-015; `memory.rs`, `turn.rs`, `walk.rs`, `plan.rs` and
  `plan/{danger,gates,reach,field}.rs`, `start.rs`; `h3_adventure::search`): the turn's selection
  says whether its hero is shown on its tile (`Selection::shown`, `Turn::show`). **Lifted** by a
  new selection (0x52634C), each step of a walk (0x480914), a visit where it stands (0x430095), a
  dig (0x40EDBB) and a battle's end (0x4AD62E, 0x4AE8F3, 0x4AC917, 0x4ABEEA). **Shown** until the
  next step after a town's visit (`ai_town_visit`'s end 0x52596B), a Hut of the Magi (0x4A92B4)
  and a meeting with a hero of its team (0x4A280C). A jump, a cast and a boat's purchase leave it
  as it is; a hero picked again (0x526320) is not lifted; one without points after its town's
  visit (0x5262B0) is not selected.
- **Who reads it:** the planning's own tile (the Grail target there, CPU-PLN-006; its object and
  monsters), the colleagues' claims searches (they meet the planning hero as a stop only when it is
  shown), the reveal's Eyes of the Magi. The danger map's searches always see it lifted.
  `pathfinder_run` hides only its own hero, so the port was wrong there: the planning hero stood in
  the claims and danger searches' way at every planning. `SearchAsks::lifted` (default none) tells
  the search which hero its caller has off the map.
- **Built, AI-STUB-38** (CPU-ARM-010; `shop/ahead.rs`, `Plan::bought`): before the walk's step onto
  a map dwelling (not an ally's) or a Refugee Camp with creatures left, an errand
  (`Routine::Ahead`, `Phase::Armed` as the attacker's split) does what `ai_army_plan_run`
  0x42D690 does inside the visit: the hero's later stacks of one creature merged; each paid
  offer's payment with trades for its whole count, bought or not after it, as the run's first
  purchase step pays it (0x42D4AB; the trades at a town's window, E09 decision 325); the stacks
  the purchases displace dismissed. An errand with nothing to give lets the walk go on in the
  same call.
- **A stack is dismissed only for a certain purchase:** the dialog's own plan, run on the army
  without the lost stacks, must displace none and end in the same army, every free creature in
  it. A property test plays the visit after every dismissal: the slot is always bought into.
- **Left in the stubs.** *AI-STUB-38, narrowed:* a guarded dwelling's merges and replaced stack at
  the visit that beats its guards (the army is kept for the fight; the next visit does them), its
  trades made before the fight; the payments of the run's later purchases at a dwelling of several
  creatures (two shipped object types, elementals and golems); the fair variant's trades and
  replacement. *AI-STUB-42, narrowed to the lost hero's successor* (survey section 5.5 number 90):
  when the selected hero is lost in its own attack, the original selects the next hero that can
  move without clearing the turn's tile buffer; picked next, it plans with the lost hero's danger
  map. A slip of AI-QUIRK-1's kind, so built only after a blind re-read (Q30), which this session
  could not do itself. The port does the fixed side.
- **Agent decisions** (change freely): *the fair variant prepares the merges alone* (its world
  shows a dwelling's full week whatever was bought, a camp 0: no purchase is certain). *A guarded
  dwelling's trades come before its fight* (the original's after: the resources are changed even
  if the fight is lost). *`SearchAsks::lifted` is a trait method with a default*, so no other
  caller of the search changes.
- **Sweeps** (`h3 ai sweep`, ten shipped maps: S A Warm and Familiar Place, Dead and Buried,
  Deluge, Elbow Room; M Buried Treasure, Caught in the Middle, Dawn of War; L Good Witch Bad
  Witch, Islands and Caves, Land of Titans; `--days 28 --difficulties 2 --seed 1`, both profiles,
  20 games and 2 296 turns a variant). After each stub, both variants: 20 of 20 played, no
  refusal, stall, dropped errand or default. The counters are a throwaway patch, never committed:

  | | faithful | fair |
  |---|---|---|
  | 42: plannings with the hero shown | 808 of 14 125 | 464 of 24 497 |
  | 42: the selected hero lost in its own attack | 21 | 24 |
  | 38: preparations started: dwellings, guarded ones, camps | 308, 38, 22 | 6 655, 21, 0 |
  | 38: merges, trades, stacks dismissed | 4, 6, 6 | 0, 0, 0 |
  | 38: purchases in the dialog | 179 | 80 |
  | 38: ended because a stack would be replaced | 1 | 0 |

  The six dismissals were read one by one in a second run of seven of the maps: five are followed
  by the purchase of the whole count into the slot, one by the accepted question of a free level.
  The one visit still ended by a replacement is a guarded dwelling's; the next visit bought it.
- **Duels** (`h3 ai duel --maps 100 --threads 2`, to day 112, against policy 32's 320 games, per
  map; the score is the fair variant's):

  | | generated (99 pairs) | shipped (60 pairs) | games with another end, day or winner |
  |---|---|---|---|
  | policy 32 | 0.242 ± 0.046 | 0.217 ± 0.047 | |
  | AI-STUB-42 | 0.235 ± 0.044 | 0.217 ± 0.047 | 44 of 318 (89 of 320 another final hash) |

  AI-STUB-42 changes the score by -0.008 ± 0.029 (generated) and 0.000 ± 0.016 (shipped): nothing
  measurable. No refusal, stall, dropped errand or endless battle. With AI-STUB-38 on top the duel
  was stopped at 118 of 320 games (generated maps 0 to 58, 58 whole pairs): against AI-STUB-42 alone
  every game has the same winner, one another day, four another final hash; no problem. The shipped
  maps were not played with AI-STUB-38. The turn times say nothing (load 25 to 50 on 4 CPUs).
- **Found:** *the fair variant walked onto dwellings again and again*: 6 676 steps onto one in the
  fair sweep against 346 in the faithful one, for 80 purchases against 179 (Dawn of War: about 7 a
  turn), as many plannings before AI-STUB-38 as after. Solved by T7c1 (`84e7c51`, not part of these
  measurements). Not changed: *a won siege* (`town_visit` at 0x4AB338 to 0x4AB3BF) does not call
  `ai_town_visit`; the port visits every own town entered (it differs only without points left). *A
  hero picked on an ally's town* gets `ai_town_visit` in the original; the port visits own towns
  alone.
- **Tests:** `h3-game`'s `computer::` 356 pass (the trace fixtures and the memory's property tests
  among them, none parted), every region of `crates/h3-game/src/computer/` covered by them;
  `h3-adventure`'s `search::` 63 pass, every region of `search.rs` covered; `h3-sim`'s `computer`
  18 pass (at 9077a48; two rewordings after it). New: the lift and the show at each stop, the Grail
  and a hero on the planning's own tile, the danger map past a shown hero, the selection's three
  tags; the merges and trades before an own, a guarded and a fair dwelling, what is prepared at
  all, the certain and the uncertain replacement, the property test, the encoding in each stage,
  the walk's errand before a camp. Clippy over `h3-game`, `h3-sim`, `h3-cli`, `h3-adventure`
  (`--all-targets -D warnings`), `cargo fmt --check`, `check-arch`, `-rules`, `-stubs`, `-docs`,
  `-exe-map` clean.
- **Encoding:** the selection's tag 2, the errand's routine tag 10 (the versions with the batch's,
  T7d8). The workload `computer-turns-towns-36` moves; `h3-adventure`'s `reach-*` benches were not
  run after the change of `search.rs`.

## T7d4 — the heroes' fight factors: AI-STUB-8 lifted (2026-12-22, increment 7)

**Commit** (`cross-lane`: adventure, `h3-adventure`'s and `h3-pack-adventure`'s rulesets and tests,
`packs/base/adventure.toml` and `packs/ab/adventure.toml`; the user, AI-Q96): `e5c3670`, merged at
`de5061d`.

**What.** The fight estimate (`ai_army_fight_sim` 0x427330, CPU-SIM-012) multiplies the asking
hero's side by the hero's +0x47A (H3API's `aiAggressiveness`). It was 1.0 (AI-Q34). It is now the
original's number: the class's aggression times two draws, 0.6 to 1.0 of the class's, on average
0.78 of it. Rule **CPU-SIM-014**.

**The reading** (0x4D890A to 0x4D8967 in `hero_reset` 0x4D8720, read again from the listing):

| Step | Code | Port (`Factors::of`) |
|---|---|---|
| first draw | `random_between(75, 100)`, `fild`, stored as an f32 | `X87::int` (exact in an f32) |
| × the class | the class record's +0x8, an f32; the product stored as an f32 | `times(ratio(hundredths, 100, SINGLE_BITS)).round(SINGLE_BITS)` |
| second draw | `random_between(100, 125)` | drawn second, in the same order |
| ÷ | the quotient stored as an f32 | `over(int).round(SINGLE_BITS)` |

The class's value is `HCTRAITS.TXT`'s column Aggression, read by 0x4E6920 (`atof`, stored as an f32
at 0x4E6A13). `hero_reset` alone writes +0x47A; 0x427353 alone reads it. Its callers are
`game_reset` 0x4BF1A0 (0x4BF2C5: all 156 records in order, hired or not) and `campaign_hero_place`
0x487020 (0x48709A). `hero_write` 0x4D80C0 does not touch +0x47A, so a saved game does not carry it.

**Decided from the reading.**

1. *Whose heroes have a value.* Every hero type has its pair, because the original draws for every
   record. But no estimate ever asks for another player's: the estimate reads the **asking** hero's
   factor, its five callers ask with the computer's own hero, and the enemy side fights at
   `enemy_factor` (1.25, or by the difficulty). So the fair variant needs neither another
   player's factor nor a guess of it, and a class's mean would have no reader. The pairs
   a computer holds for heroes that are not its own are its own memory's draws and say nothing
   about the game.
2. *A hero hired later* has its pair already; a dismissed one keeps it.
3. *When.* Each computer's memory draws two numbers a hero type, in the types' order, at its first
   turn's start and before anything else, from the policy's stream (`turn::start`). The pairs stay
   in the memory's record for the game.
4. *The default.* Exactly 1.0 for a memory without pairs (no turn started: no estimate of a turn
   asks then). A class no pack names counts 1.00, with its draws.

**Differences from the original, on purpose.** Each computer player draws its own pairs (the
original has one value a hero for all). A saved game keeps them; the original seems to draw new ones
at a load (inferred: `game_load` resets the records first; `hero_write` skips the field, read).
The campaign's second call (0x48709A) has no counterpart: the engine has no campaign.

**The data.** `[class_aggression]` in `packs/base/adventure.toml` (16 classes) and
`packs/ab/adventure.toml` (Planeswalker 90, Elementalist 100), in hundredths, beside T5h's
`computer_movement`. The adventure part compiles it (`compile_class_aggression`: a class of the
core, once, 1 to 1000), hashes it (part v38) and gives `AdventureRuleset::class_aggression`. The
original-data gate of `h3-pack-adventure` compares all 18 with `HCTRAITS.TXT`: equal.

**The memory.** The pairs follow the towns' counts in the record: a u32 count, then two bytes a hero
type (316 bytes more for the original's 156). `Memory::decode` refuses a pair outside the draws'
bounds.

**Tests.** `fight/tests.rs`: the factor's value bit for bit against the f32 steps, the draws two a
type in order, a fight at 1.0, 0.75 and 0.6 of a class at 1.20 (9 Imps against 2 Gogs: worth -29,
-69, and lost). `computer/tests.rs`: drawn at the first turn, the same on day 2; the encoding, and
pairs past each bound refused. `defence/tests.rs`: kept through the start's fold. h3-adventure: the
class entries compile, are checked and hashed. h3-pack-adventure: the original packs' values.

**Checks** (`e5c3670`): `h3-game --lib` 1101 passed; `h3-adventure --lib` 854; `h3-pack-adventure`
41; `h3-sim --lib computer` 18 (its random towns, its generated maps and "one projection gives one
command" for the fair variant among them); the original-data gate of `h3-pack-adventure`; clippy `-D
warnings --all-targets` on the three crates; `fmt`; `check-rules`, `check-stubs` (34 stubs),
`check-docs`, `check-arch`; `scripts/exe.py check`.

**The sweep** (`h3 ai sweep`, ten shipped maps of 36 to 108 squares and 2 to 8 players, both
profiles, difficulties 1 and 4, 28 days):

| variant | games | refusals | stalls | turns past the bound | battles past theirs | turns | commands |
|---|---|---|---|---|---|---|---|
| faithful | 40 of 40 played | 0 | 0 | 0 | 0 | 4032 | 178 900 |
| fair | 40 of 40 played | 0 | 0 | 0 | 0 | 4032 | 118 225 |

**The duel, partial** (`h3 ai duel original-data/install/Maps --maps 100 --threads 2 --hang-s 300`,
stopped at 301 of 320 games; the missing ones are the map Twins', all but one). Against policy 32's
reference (its commit 8a3bfd0 and this work's base differ in tests only), the same maps and seeds,
pairs of games with the colours swapped:

| set | pairs | fair's score before | after | after - before |
|---|---|---|---|---|
| generated | 99 | 0.242 ± 0.046 | 0.230 ± 0.048 | -0.013 ± 0.043 |
| shipped (5 of 6 maps) | 50 | 0.230 ± 0.050 | 0.265 ± 0.047 | +0.035 ± 0.040 |
| all | 149 | 0.238 ± 0.035 | 0.242 ± 0.036 | +0.003 ± 0.032 |

So no change of the gap is measurable: both sides became careful alike. What did change, over the
299 scored games both runs have:

| | before | after |
|---|---|---|
| games decided by day 28 | 94 | 73 |
| games decided at all | 194 | 196 |
| mean last day | 62.9 | 66.1 |
| battle commands per player's turn | 4.30 | 3.63 |

Refusals, stalls and turns past their bound: 0.

**Battles after the change** (293 of the duel's games, counted by a throwaway sink that is not
committed; the attacker's view). **Before was not counted**: the run that would have given it was
cancelled with the duel, so the table does not show the factor's effect.

| the attacker | against | fought | lost |
|---|---|---|---|
| faithful | neutrals on the map | 3397 | 21 (0.6 %) |
| faithful | neutral towns | 273 | 1 (0.4 %) |
| faithful | the other player's hero | 383 | 4 (1.0 %) |
| faithful | the other player's town | 412 | 46 (11.2 %) |
| fair | neutrals on the map | 1206 | 28 (2.3 %) |
| fair | neutral towns | 53 | 7 (13.2 %) |
| fair | the other player's hero | 396 | 28 (7.1 %) |
| fair | the other player's town | 356 | 138 (38.8 %) |

**The workload.** `computer-turns-towns-36` (the faithful variant) plays other games: 9 918 commands
for policy 32's 8 362, the longest turn 149 for 133. With the draws taken but the factor held at 1.0
the count was 7 329, so on this map the shifted stream moves it as much as the factor does. Its
instructions were not measured. By reading, the factor itself costs four x87 operations a fight
estimate and 312 draws once per computer and game.

**What a trace needs** (not built; the lane's TRAPS say so): `h3 ai trace`'s start event giving each
hero's factor (the f32's bits), and `sync` in `clients/capture/h3trace.py` writing it into each hero
record's +0x47A before the first computer turn; once is enough, nothing else in the original writes
it. Without it a guard's or a danger's value on the two sides differs by up to the factor's range.

**Not checked:** line coverage of `h3-game` (not run); the replay, `h3-protocol`, `h3-server` and
`h3-cli` tests; the bench's instructions; VCMI and the wiki on the class aggression (the sources are
the code and `HCTRAITS.TXT`); that `game_load` resets the hero records (inferred); a trace against
the original.

## T7d5 — the computer defender's army split (2026-12-22, increment 7)

**Commits** (`cross-lane`: adventure, `h3-game`'s `state/battle.rs`, `tests/battles.rs` and
`game.toml`; town, `town/tests/siege.rs` and its `held.rs` and `split.rs`, tests only; the user,
AI-Q96): `156f743`, `33b7070`, merged at `20d668c`.

**What** (CPU-ANS-012; survey §3.6 row 8, §5.3; the user, 2026-11-30: the merge and split are the
adventure AI's, not the battle's). A computer's defending hero whose Tactics is above the attacking
human's hero's now enters the battle with its army merged, split and in formation, and keeps it so.

**The reading** (`adventure_battle` 0x4AD470, its callers and the routine read whole again, one
reader). A battle with no human on either side leaves for `ai_quick_battle` at 0x4AD5EE, before
the split. After `battle_side_setup` (0x4AE27C) come the attacker's split (0x4AE290) and the
defender's: 0x4AE298 the defending player human: none; 0x4AE29E no defending hero: none; 0x4AE2A0
to 0x4AE2AE its Tactics level (+0xDC, signed byte) not above the attacker's: none; 0x4AE2B8 the
split against the attacking hero's army as it stands.
- Which defenders: a hero on the map (`visit_hero` 0x4A2918), a siege's visitor, its army after
  `garrison_merge` 0x44B820 (`town_visit` 0x4AB2DB), a garrison hero's own army
  (`town_garrison_army` 0x5C1460, 0x4AB314), a visitor beside a garrison hero (0x4AB296, no
  siege). A siege's player is the town's owner (0x4AB319): an ally's visitor splits by whether the
  *town's* owner is a computer. Never: a town's army without a hero, a map garrison, a mine's
  guard, monsters, a bank.
- What it reads of the attacker: its stacks (creature, count), its hero's attack and defence
  factor (`hero_attack_defense_factor` 0x4E5400), its Tactics level. No spells, artifacts or
  other skills.
- No test of the tactics flag nor of `battle_is_hidden`: a denied tactics phase and a hidden
  (Quick Combat) battle split alike.
- It writes the hero's own record (+0x91). The battle keeps pointers to it and
  `rebuild_armies_after_battle` 0x4641F0 writes the survivors back by army slot: the army **stays
  split** after the battle.
- The siege's raise of its defender (`battle_start_setup` 0x463C60) comes after it, so the factor
  is the hero's own.

**The design.** `GameState::start_battle` asks `h3_game::computer::defending_split` where the
attacker counts as human, the defender does not (GAM-BAT-010's two flags, a siege's the town
owner's) and the defending hero's Tactics is higher, before the tactics flag; the answer is the
setup's defending army. It is CPU-ANS-012's `split` and CPU-ARM-007's `arranged`, no second copy.
The outcome's survivors stand in the battle's slots already (GAM-BAT-002), so the aftermath needed
nothing. No contract, seam, encoding or signature changed; no random draw.

**The variants.** One computation for both. What it reads of the attacker the battle's observation
shows the defender from its start: every stack and count, the other hero's attack and defence
(`HeroView`), and the higher Tactics as its own tactics phase. (The phase is missing only when the
hero's *own* tactics flag is off, GAM-BAT-009; the policy never turns it off.) So no variant
reaches the rule, and nothing new is told: at the start of the battle the attacker sees the split
stacks as any defender's.

**Bounds** (the original's record cannot hold what the engine's rulesets can): an army of other
than seven slots, or of more creatures than one stack may hold (ADV-ARM-007), fights as it stands.
#37 (the threshold's 16-bit wrap) stays behind AI-QUIRK-1, now for both halves; #38 (its division
by zero) stays AI-QUIRK-4's fix.

**Tests** (h3-game): `tests/battles.rs`
`a_computers_defending_hero_with_the_better_tactics_splits_its_army_for_good` (setup, observation of
both sides, slots kept after the battle),
`only_a_computers_better_tactics_against_a_human_splits_the_defender` (equal and lower Tactics, both
human, a computer attacker, the flag, hidden),
`a_defending_army_past_a_stacks_bound_or_the_seven_slots_is_not_split`; `town/tests/siege/split.rs`
`a_computers_towns_hero_splits_its_army_in_the_siege` (visitor with the merged garrison; garrison
hero), `a_towns_army_without_a_hero_is_not_split`, `an_allys_visitor_splits_by_the_towns_owner`.

**Measured.**
- `h3-game`'s tests: 1 104 passed (`cargo test -p h3-game --lib`); again after the doc-only commit:
  1 104 passed. `h3-sim`'s: 178 passed (`cargo test -p h3-sim --lib`). Clippy `-p h3-game
  --all-targets -- -D warnings` clean; `xtask check-arch`, `check-rules`, `check-stubs`,
  `check-docs` ok.
- The duel did not move: `h3 ai duel --maps 20 --seed 0 --threads 2`, all 40 result files equal to
  policy 32's reference in every field but the times (state hashes included).
- A human seat against computer heroes: a temporary example (not committed) played
  `AdventureEnv::with_computers` on the 32 shipped small maps of two or more players, 28 days or to
  the end, one seed and difficulty a map, the computer seats faithful and fair in turn, the outside
  human seat by the faithful policy; then the same with a *reckless* human (any legal move onto a
  computer's hero first) and with every computer's placed hero given Expert Tactics (*boosted*). No
  refusal, fault or stall:

  | run | games | human attacks on computer heroes | better Tactics | army reshaped | reshaped without it |
  |---|---|---|---|---|---|
  | plain | 32 | 48 | 7 | 1 | 0 |
  | boosted | 32 | 60 | 16 | 0 | 0 |
  | reckless | 32 | 158 | 11 | 1 | 0 |
  | reckless, boosted | 32 | 134 | 50 | 12 | 0 |

  So the rule is rare in play: a human who attacks with the larger army leaves the parts below the
  threshold, and a computer's army is usually merged and in formation already. The plain run's one
  is a siege, where the garrison's merge alone may explain it. The plain reckless run's one cuts a
  stack of 7 (creature 89) into 3 and 4; in a boosted one 15 of creature 101 become parts of 4, 4, 3
  and 4 over the seven slots, and an army attacked twice meets the second attack in its split shape.
- The golden replays: all 186 adventure replays and the battle replays of `fixtures/replays`
  verify with its binary (`h3 adventure verify`, `h3 verify`).

**Nothing to re-record** for this change alone: the replays reproduce their hashes (above); the bot
reports are battles of `h3-sim`'s battle env, which does not start them through `start_battle`;
`computer-turns-towns-36` and the other adventure workloads play maps whose colours all count as
human (the town map's two checked in its replay; the workloads not run).

**Versions**: none of its own. No command of the policy changes for a given state; a game of a human
colour against computers goes otherwise, by a rule. The memory's encoding, the game state's hash
version, the action and observation encodings: untouched.

**A seat counts by its `human` flag, not by who plays it** (GAM-BAT-010, as the retreat facts): in
the env an outside agent on a computer-only colour of an imported map has its defending heroes split
too when a human colour attacks. Every training and bench map of the repo has human colours alone.

**For the user's review** (built as recommended).
1. #37's class for the defender's half: the survey had it as a *state* quirk, the battle's or
   adventure lane's; since the split is the adventure AI's (the user, 2026-11-30) it is built behind
   AI-QUIRK-1 with the attacker's half (a deterministic wrap that changes only how the computer
   cuts its army). Not chosen: a quirk entry and flag of its own.
2. One computation for the faithful and the fair computer (above).

**Not checked.** The reading is one reader's (no blind re-read), and neither the wiki nor VCMI was
compared for this rule here (survey §3.6: neither describes row 8). No observation in the running
original. The retreat facts (CPU-ANS-011) are taken from the map's army, before the split; their
artifact values sum over the stacks, so a cut can only move their per-stack truncation.
`h3-map`, `h3-protocol`, `h3-server` and the clients were not tested here, coverage was not measured
(every branch of the new code has a test), callgrind was not run (a battle's start with both sides
human gains two comparisons).

## T7d6 — the quick battle: a battle with no human side is decided at its start (2026-12-22, increment 7)

- **Commits** (`cross-lane`: battle, `h3-battle`'s `hidden.rs` and `estimate.rs`, `h3-harvest`,
  `packs/base/core.toml`; adventure, `h3-game`'s `state/battle.rs`, `state/quick.rs`, `tests/` and
  `game.toml`; town, `town/tests/siege.rs` and its `held.rs`, `quick.rs`, `split.rs`; and the shared
  path `h3-content`, the flag; the user, AI-Q96): `62e7b44`, `3b2dbd2`, `131caa7`, merged at
  `37561e0`, where the quirk was renamed AI-QUIRK-7 (the commits before it say ADV-QUIRK-89, an id
  the adventure lane's plan holds).
- **What.** `adventure_battle` 0x4AD470 fights no battle whose two sides' players both do not count
  as human: `ai_quick_battle` 0x4270C0 decides it by the simulated combat and `sim_battle_result`
  0x426EE0 writes the outcome. Built as GAM-BAT-018 behind the new fix-optional flag
  `quirk.adventure.computer_quick_battle` (AI-QUIRK-7, `QuirkFlag(96)`), on in `faithful`, off in
  `strict-fixed` (there every battle is fought as before, GAM-BAT-016). The user's words:
  2026-11-30 "copied as a configuration entry, a faithful quirk", 2026-12-21 built now.
- **Read again** (the routine, its 14 callers, its callees): the test is `player_id_is_human` of
  the defending owner (0x4AD500) and of the attacker's (0x4AD51C), no ally asked; every kind of
  battle goes there (monsters, guards, banks, mines, garrisons, heroes, towns; a siege's defending
  owner is the town's). New against the survey: `hero_artifacts_to_winner` 0x4E23D0, read whole,
  is called with its two heroes exchanged (0x426FA4; survey §5.5 #91, below).
- **How.** One branch in `start_battle`, after the defending army is split and before a setup is
  built: `GameState::quick_battle` (`crates/h3-game/src/state/quick.rs`) runs
  `h3_battle::simulate` (new; BAT-END-004's two draws, sides and run taken out of `hidden.rs`, no
  behaviour change) and makes a `BattleOutcome`, which `GameState::apply_outcome`, the body of the
  old `end_battle`, applies: there is no second aftermath. `Decided::{Fought, Quick}` tells that
  code apart in exactly three places: Necromancy raises 1, a siege gives no 500 experience, a
  retreated hero leaves the game as a defeated one does (its type free, not in the tavern).
- **Draws.** The battle's seed is the attacker's stream's next draw, as for any battle; from the
  battle's own stream: the attacker's factor, the defender's, then the retreat (0 to 99, below 60)
  only with two heroes and a winner. Nothing of the policy's.
- **The outcome.** The attacker wins with strength left, else the defender; both at 0: a draw and
  both heroes leave. Survivors by the simulation; the beaten side's army is gone. Experience,
  Grail, artifacts, capture, levels, the visit's continuation and the computer's walk go by the
  shared code. Spell points from the simulation. Eagle Eye: the lowest spell of the beaten hero
  the winner may learn, no chance. War machines: none lost.
- **The events: `BattleStarted` (hidden) and `BattleEnded`, nothing between**, no `Battle` event,
  no `Sink::battle_ended`, no decision opened. Smallest set that keeps observers right: a client,
  a journal and `h3-protocol`'s mapping already pair these two; the end alone would name a battle
  nobody saw start; dropping both would lose why heroes and armies vanish. No new event, contract
  type or protocol version.
- **The simulation's slips.** #7, #8, #63, #64, #65 (class "state", harmless) come with the
  simulation, already built at T1b/T2c; #9 (one creature raised) is behind the flag; #66 (a side
  with strength but no creature) would leave a hero without an army: corrupted, not reproduced,
  that side has not won.

**Decisions to review** (reversible, each marked in the code or the ledger)

1. **The spoils' direction (#91), the user's call: AI-Q97** (answered 2026-12-22: the winner takes them, as built). Where the beaten hero
   does not retreat (four of ten) the original gives the *winner's* artifacts to the *beaten* hero,
   who then leaves the game with them. One reading, no other source; HotA 1.8.1 patches both
   routines. Meanwhile the winner takes the loser's (GAM-BAT-004). Options: (a) keep that in every
   profile; (b) copy the exchange behind AI-QUIRK-7. Recommendation: (a): it destroys items the
   winner owns, which is nearer to a state-corrupting bug than to a harmless one.
2. **RL seats on a computer-only colour.** `AdventureEnv::new` keeps the setup's `human` flags. A
   pure RL game on human-playable colours does not change (tested); an outside agent seated on a
   colour the map marks computer-only has, under `faithful`, its battles with monsters and other
   non-human seats decided without it. Options: (a) leave it, ADV-Q27 ("an agent counts as what the
   setup says"); (b) the env marks outside seats human. Recommendation: (a) now, (b) if such maps
   are trained on. The battle batches, encounters and the arena are human on both sides: unchanged.
3. #9 behind the same flag, and a retreated hero out of the tavern: both as read.

**Tests.** `crates/h3-game/src/tests/quick_battles.rs` (heroes, monster, guards, bank, garrison,
mine, levels before a visit, draw, artifacts, Necromancy, Eagle Eye, human side or no flag: fought;
a property test: same state and seed same result, no side grows, the next commands legal),
`crates/h3-game/src/town/tests/siege/quick.rs` (garrison, walls, visitor, garrison hero),
`state/quick.rs`'s own (`winner`), `h3-sim`'s
`hosted_seats_battles_are_decided_in_faithful_and_an_outside_seat_s_fought`.

**Numbers**

- *Suites* (`cargo test -p ...`): `h3-game` 1114, with the `computer` property tests; `h3-battle`
  751; `h3-content` 91; `h3-harvest` 68; `h3-sim` 179: all pass.
- *Clippy* `-p h3-content -p h3-harvest -p h3-battle -p h3-game -p h3-sim --all-targets -- -D
  warnings` clean. `cargo xtask check-rules`, `check-arch`, `check-docs`, `check-exe-map`,
  `check-stubs` pass.
- *Coverage* (`cargo llvm-cov -p h3-game -p h3-battle --lib`): no missed line or region in
  `state/quick.rs`, `state/battle.rs`, `computer/fight.rs`, `hidden.rs`, `estimate.rs`.
- *Sweep* (`h3 ai sweep`, ten shipped maps, 4 S, 4 M, 2 L; difficulty 2, seed 1, to day 28, both
  profiles, `--threads 2`): 40 games, every one to its day limit, no refusal, stall, too long turn
  or dropped errand. `strict-fixed`: all 20 end with policy 32's state hash. `faithful`: no
  battle command (policy 32 gave 83 to 1911 a game to the faithful variant). Turn times, mean
  over all turns / worst turn, ms, other workers' jobs beside it (rough):

  | variant, profile | with it | policy 32 |
  |---|---|---|
  | faithful, `base:faithful` | 85 / 639 | 105 / 568 |
  | faithful, `base:strict-fixed` | 97 / 592 | 99 / 505 |
  | fair, `base:faithful` | 71 / 461 | 81 / 688 |
  | fair, `base:strict-fixed` | 72 / 458 | 70 / 403 |

- *Duel* (`h3 ai duel original-data/install/Maps --maps 100 --threads 2`, 320 games to day 112)
  against policy 32's reference, paired by map; the fair variant's score:

  | | before | now | paired difference |
  |---|---|---|---|
  | `strict-fixed`, 160 games | | | every game identical but for its times, state hash included |
  | `faithful`, generated (49 pairs) | 0.240 ± 0.070 | 0.230 ± 0.067 | -0.010 ± 0.071 |
  | `faithful`, shipped (30 pairs) | 0.233 ± 0.062 | 0.283 ± 0.069 | +0.050 ± 0.064 |

  No refusal, stall or hang; 86 657 battle commands became 0. The rule moves no strength between
  the variants that this duel can show. Its times are not comparable (the baseline's machine was
  loaded).

**Not checked:** the full verify and the bench workloads (`computer-turns-towns-36` holds no such
battle: both its map's colours count as human; the random-play and siege workloads play outside
seats); sizes XL and other difficulties in the sweep; the rule against the running original (one
executable read twice, no trace of a quick battle).

**The fix, after the merge** (`cross-lane`: adventure, `h3-adventure`'s `command.rs`, `observe.rs`,
`state.rs`, `state/jumps.rs` and tests, `h3-game`'s `state/quick.rs` and tests, `game.toml`,
`h3-map`'s `tests/{play,view}.rs`; town, a line of `h3-game`'s `town/tests/siege.rs`): `a8eed07`,
`e73e407`, merged at `130baae`. Ten of `h3-map`'s random-plan tests failed under the quick battle.
Nine assumed that a battle opens in the command that begins it; one had found a fault.

- **The fault:** a jump explores the exit it leads to and tells no event of the enemy hero that
  stands there. A battle decided at its start may take that hero off the map in the same command, so
  its viewers were told the removal of a hero they had never been shown. `BattleStart::newly` now
  names the players that see the defender only since that jump, and the quick battle tells them
  `HeroSighted` before it (`AdventureState::tell_seen`; GAM-BAT-018, ADV-FOG-004). A *fought*
  battle's events are unchanged: there too the start names a hero no view has shown until the
  command ends (on `master` as well; read, not met in a test). A `HeroSighted` there would change
  human games' events, so it is left to the lanes that own them (their inboxes).
- **The tests:** the plans' oracles follow a battle decided in its command (`decided_battles`), the
  fought ones keep theirs, and five tests count decided battles of their kind, won and lost:
  `the_plans_play_battles_to_a_victory`, `the_plans_capture_and_besiege_towns`,
  `the_plans_jump_through_teleporters`, `the_plans_cross_fight_and_exchange_at_garrisons`,
  `the_plans_visit_and_fight_the_banks`. `the_plans_capture_and_besiege_towns` plays 1 344 cases for
  768: its games changed, and its rarest case (a market's window at a count of two or more) comes
  first after the 1 280th.

## T7d7 — the town map's test without a rare seed: AI-STUB-27 lifted, tests only (2026-12-22, increment 7)

**Commit** (the ai lane's paths and `docs/stubs.toml`, not `cross-lane`): `39abc6b`.

**What.** `h3-sim`'s `adventure::tests::towns::the_env_plays_the_town_map_to_its_end_of_days` was
disabled (user, 2026-12-01, #1292): it needed one random 21-day game that met every feature of a
town at once. It is split into scripts, one per feature, and one random game; the `#[ignore]`, the
marker and the registry entry are gone.

**What the old test asserted, and where it is now.**

| Old assertion (random seed 128) | Now |
|---|---|
| each action legal by the masks and accepted; `done`/`truncated` only at the day limit | `Watched::step`, every step of every script and of the random game |
| the masks equal the game's (`check_masks`, `check_battle_masks`) | scripts: every seat's at the start and after every step; random game: battle masks at every step, map masks of the acting seat every 16th, of all every 48th |
| an undefended capture; the new owner sees its town at once | `an_undefended_town_is_captured_by_the_move_onto_its_entrance` |
| a siege against a garrison alone; a siege won, one lost | `a_siege_against_a_garrison_alone_is_won_or_lost` (the neutral seat defends) |
| a siege with the garrison merged into the visitor | `a_siege_against_a_visitor_merges_the_garrison_and_is_won_or_lost` (blue defends) |
| builds, each town's only one of its day | `a_town_builds_once_a_day_and_again_the_next` |
| town hire dialogs, purchases into a garrison | `a_towns_hire_dialog_buys_into_its_garrison` |
| tavern heroes hired | `a_tavern_hero_is_hired_at_a_town` |
| spell books, war machines, market windows opened and traded in | `a_visitor_is_served_at_its_town_and_the_market_window_trades` |
| won + lost = sieges, no boat, day 22, no seat to move, `EpisodeOver` | the random game, seed 1, 21 days |

**How.** `Watched` holds an env and the tally `Played`. A script edits the town map's setup for its
feature (a hero beside an entrance, ten Archangels against one Pikeman, red's random town a Castle
with the buildings it needs), plays it by `Watched::act` and compares the **whole** tally, so an
extra or a missing count fails too. No seed is searched at test time.

**Found on the way.** The old tally called a capture undefended when its step ended no battle. A
siege won by a hero who gains a level captures the town only with the answer to the level-up
(TWN-CAP-003), so such a capture was counted as undefended. The tally now has `taken` (captures
after a siege won) beside `undefended`, and the visitor's siege asserts the order: level-up open,
nothing captured; skill chosen, the Tower red's. The env and the rules behaved as the catalog says.

**Numbers (debug build, load about 20 on 4 CPUs).** The group of 17 tests: 25 to 27 s CPU, 58 to 69
s wall with 2 threads on that load; the random game is 18 s CPU of it. With the old mask schedule it
was about 60 s CPU on the same seed (its share of an 83 s probe). The scripts passed on seeds 1 to
12 and 4242 (a temporary switch, removed; before a last tidying of their stacks into `sides`, after
which they ran on seed 1 alone); the random game's three assertions of its tally held on seeds 1 to
24 (a temporary probe, removed). Clippy on `h3-sim`'s targets, `fmt`, `check-arch`, `check-stubs`
pass.

## T7f1 — the audit's one fix: AI-QUIRK-3's test (2026-12-22, increment 7)

- **Commit** (the ai lane's paths alone, not `cross-lane`): `8b8487a`. The rest of the closure's
  audit (T7f) waits for the closure.
- AI-QUIRK-3's entry named a regression test "when the formation is ported", which T3a ported
  without it: `armies/arrange/tests.rs`' `a_formation_keeps_counts_past_16_bits` (40 000 and
  65 536 creatures arranged and moved into their order, the counts whole). The ledger's header
  counted T1b's 62 candidates: now §5.5's 89 rows (52 slips, 11 state, 9 exploit-fixes, 3 fixed,
  14 none).

## T7d8 — the batch merged (2026-12-22, increment 7)

- **What.** T7c1's four fixes, T7d1 to T7d7 and T7f1, each made in a worktree of its own, merged
  with `master`. Where two of them met: the turn's record carries the factors, the stocks seen and
  the week's visits side by side (`turn::fold`), and the split's and the quick battle's helpers of
  the siege tests are one, `siege_rules_edited` (a profile, a core edit, an adventure edit). The
  quick battle's quirk is AI-QUIRK-7 (`QuirkFlag(96)`, 94 before the next merge).
- **Versions** (`a971ecc`, `cross-lane`: adventure, the replays; server, a pinned hash in its
  `tests/record.rs`): `POLICY_VERSION` 39 (33 before the next merges; both variants' choices of T7d2 to T7d4, the fair one's of
  T7c1 and T7d1, and T7d6's rule in their games), `MEMORY_ENCODING_VERSION` 23 (22 before; the record's
  factors, stocks seen and week's visits, the selection shown, the artifacts held before a move and
  at the turn's end, the steps' assembly, the purchase's preparation),
  `ADVENTURE_RULESET_HASH_VERSION` 38 (T7d4's `[class_aggression]`). An older memory is refused by
  its version.
- **`master` again** (22eb535e, 2026-12-22: E12 T37, T38 and T41 published `QuirkFlag(94)` and
  `(95)` and `POLICY_VERSION` 33 and 34 first): the numbers above are the merged ones. The
  measurements of T7c1 to T7c5 name policy 33 of this branch, the binary they measured; all of it is
  part of v39, which plays by E12 T38's to T47's rules too, not measured here. (v35 to v37 and
  `Memory` v22 are E12 T39's, T40's and T44's: e17d9bbdd; v38 is T47's: 316bfb75; both merged the
  same day. AI-Q101's is v40.)
- **What the second merge settled** (e17d9bbdd): a `FlyTo` lifts the hero as any step (CPU-WLK-015);
  a patrolling hero of the fair variant explores inside its patrol alone, no blind teleporter tried
  (CPU-TRN-007, GAM-HER-007); `AI-STUB-5` and `-24` lifted. One turn of `master`'s tests moved by
  T7d4: on `e12-moves-36` Blue's Adela flew past her Gnolls at the factor 1.0 (40 streams of 40),
  with the drawn one on the 2 of 40 that give her 0.75 or more, else she goes round;
  `moves_map.rs` plays one of each. The golden games did not move.
- **What the third merge settled** (316bfb75, E12 T47): `Walk::passing` prices the next stretch by the
  hero's own points (AI-Q101's account) and by the state's only where those pay. A flight that only
  the original's computer may make (ADV-MOV-009) and cannot pay is refused with every other player's
  reason (the closed water), not as too dear: read as a price it would have passed for paid. The
  fair variant asks for no such flight; its walk ends before that water.
- **The replays:** the headers of the 186 adventure replays moved, nothing else: the adventure hash
  0x37cafd4eb7bf5ecf to 0x34d5601679d5445b in all of them, `faithful`'s core hash 0xa9a25bc40a5d6548
  to 0x87cb52b5668c7788 (T7d6's flag; with `master`'s two 0x65618d9da75fd099) in the 179 of that
  profile; `strict-fixed`'s core hash
  (0xaadc57c6b5f4bd81) is unchanged. Every checkpoint and final hash reproduces.
- **The bot reports** (`bots-report-v1.json`, `bots-neutral-v1.json`): the `engine` line's `core`
  and `adventure` alone.
- **Tests that the merge moved:** the empty memory's pinned bytes (`776a9ca`); `h3-sim`'s outside
  seats' battles over four games, not one, and GAM-BAT-018's `numeric` a float (`d28c6ad`,
  `cross-lane`: adventure, `game.toml`); `h3-cli`'s
  `a_battle_past_the_sweeps_bound_ends_its_game` under `strict-fixed`, since `faithful` fights no
  battle between computers any more (`2e88805`).
- **Not in this section:** a duel of the changes together (T7c2) and the turn times (T7c5), the new
  baseline of `computer-turns-towns-36`, whose games move with T7d3 and T7d4 (T7d2's are the same
  games; both its colours count as human, so T7d5 and T7d6 do not meet it).

## T7c2 — where the gap comes from, the two guesses changed (2026-12-22, increment 7)

- **Commit** (`cross-lane`: adventure, `h3-adventure`'s `ruleset.rs`, `state/world.rs` (a comment),
  `state/world/contents.rs`, `state/tests/{world,world_contents,world_towns}.rs`; `h3-game`'s
  `state/world.rs`, `tests/{dwellings,glance,monsters,rewards}.rs`): `ccd92e9`.
- **The answer.** After T7c1's four faults the gap left on generated maps was one bad guess. A count
  the game shows only as a word ("lots", 20 to 49) stood in the fair player's world at the word's
  *least*, 20. It read as caution and was the opposite: the port attacks what it takes for weak. At
  the word's *middle* no gap is left there that can be measured; knowing the true counts gains no
  more than that.
- **The figure to quote for generated maps is 0.500 ± 0.057** (maps 100 to 199, 100 pairs, never
  used while building; `faithful` and `strict-fixed`, 112 days, policy 33, before T7c3's guess,
  which changed no game of generated maps 0 to 99). The 0.578 below is biased: the guess was chosen
  on those same maps among about a dozen variants (T7c4).
- **The duel** (100 generated maps, 6 shipped, 112 days, policy 33; 0.5 is parity):

  | | generated, maps 0 to 99 (99 pairs) | shipped (60 pairs) |
  |---|---|---|
  | policy 32 | 0.242 ± 0.046 | 0.217 ± 0.047 |
  | T7c1's four faults fixed | 0.369 ± 0.056 | 0.354 ± 0.060 |
  | the merged batch (T7d8) and the two guesses | 0.578 ± 0.058 | **0.388 ± 0.060** |
  | paired by map to the row above | +0.210 ± 0.083 | +0.033 ± 0.072 |

  No refusal, stall or endless battle in 320 games. The last row is not the guesses' gain alone: the
  batch also holds the fight factors, the quick battle and the splits, which move both seats, and it
  was not duelled without the guesses. On the shipped maps the gap stayed, about 0.11: T7c3.

**The ablation**

- **How.** A throwaway switch (never merged) shows the fair player's world the truth for one group
  of facts, or tries another guess. 100 maps, seed 0, both colours, each run paired by map with the
  unchanged variant. The **day-28 score** is the winner if the game is over by day 28, else the fair
  side's share of both sides' army value; it correlates 0.73 to 0.95 with the final score. It leaves
  out mines and towns. An effect under about 0.05 is noise here.
- **Sound:** no refusal, stall or endless battle in any run. With everything shown, the two colours
  of a game end in the same state (20 of 20 maps on the fixed variant, 19 of 20 on policy 32). The
  census itself changes no play. Map 94 gives one player no town and is left out.

  **With the four faults fixed** (unchanged: 0.364 ± 0.047; to day 112 on 200 maps 0.387 ± 0.042):

  | the fair world | day-28 score | paired difference |
  |---|---|---|
  | *the truth of* | | |
  | all contents (monsters, banks, guards, dwellings, what objects give) | 0.514 | **+0.150 ± 0.062** |
  | monsters' counts alone | 0.508 | **+0.144 ± 0.062** |
  | the fog, for the searches | 0.374 | +0.011 ± 0.059 |
  | the fog and all contents | 0.495 | +0.131 ± 0.058 |
  | the other towns | 0.397 | +0.034 ± 0.046 |
  | the other heroes, their armies and details | 0.347 | -0.016 ± 0.046 |
  | *another guess* | | |
  | the word's middle, everywhere | 0.543 | **+0.179 ± 0.067** |
  | the word's middle, monsters and named guards only | 0.544 | **+0.180 ± 0.064** |
  | the word's middle, garrisons' and heroes' armies only | 0.348 | -0.015 ± 0.044 |
  | a week's growth for a garrison known by its creatures | 0.372 | +0.009 ± 0.036 |
  | both of the built ones (middle everywhere, week's growth) | 0.539 | **+0.175 ± 0.072** |
  | two small stacks in a town that shows nothing | 0.361 | -0.003 ± 0.010 |
  | an unknown artifact at the mean artifact's value | 0.357 | -0.007 ± 0.011 |

  **Policy 32, before the fixes** (unchanged: 0.376 ± 0.038):

  | the fair world | day-28 score | paired difference |
  |---|---|---|
  | the truth of all contents | 0.466 | +0.090 ± 0.050 |
  | the fog, for the searches | 0.375 | -0.002 ± 0.052 (to day 112: +0.038 ± 0.059) |
  | the fog and all contents | 0.495 | +0.118 ± 0.057 |
  | the fog and monsters' counts | 0.440 | +0.064 ± 0.056 |
  | everything but the contents | 0.366 | -0.011 ± 0.048 |

- **Not measured alone:** the battle seat (the fair battle AI against the all-seeing one), the
  treasuries, the Grail, the merchants' stock, unseen land. On policy 32 all of them together gained
  nothing. Not run on the fixed variant: a bank guessed at a higher level, Pandora's Box, the word's
  top instead of its middle.
- **The causes, ranked** (generated maps):
  1. *The variant's faults:* the four of T7c1, +0.126 ± 0.062 of the final score.
  2. *A guess worse than what the player knows:* the monsters' word, +0.18 by day 28.
  3. *The honest price of the fog:* none measurable once those two are gone.
- **By day 28** (means, fair / faithful; all but the last row over the games still running, 79 and
  105 of 198):

  | | unchanged | middle everywhere |
  |---|---|---|
  | army value | 18.9k / 25.7k | 25.1k / 25.0k |
  | towns | 1.8 / 2.2 | 2.1 / 1.9 |
  | mines | 6.0 / 6.0 | 6.3 / 6.0 |
  | explored tiles | 1147 / 1111 | 1212 / 1156 |
  | fights with neutrals lost | 0.9 / 0.1 | 0.2 / 0.1 |
  | fights with monsters, won and lost | 1034, 103 / 893, 11 | 908, 14 / 1051, 14 |

  So it was neither the economy nor the scouting: the fair player walked its armies into monsters.

**The lost attacks on the other player's towns**

- **The rate with the four faults fixed,** to day 28: fair 107 of 231 lost (46 %), faithful 31 of
  210 (15 %). Attacks on a town with nobody in it are no battle and are not counted.
- **Which guess:** mostly not "an empty town". What the game shows of a garrison depends on how many
  Taverns the player owns, and the world followed each:

  | the player's Taverns | the game shows | the world held | fair attacks won, lost | believed / true value (median) |
  |---|---|---|---|---|
  | 0 | nothing | no garrison | 4, 14 | 0 |
  | 1 | the creatures | **one of each** | 55, **61** | 0.17 without a hero inside, 0.12 with |
  | 2 or more | creatures and words | the word's least | 65, 32 | 0.65, 0.67 |

  In 77 of the 107 lost attacks a hero stood inside; the game shows his army as the town's garrison.
- **What the public facts say.** To day 29 of the 100 games the median stack was one week's growth
  of its creature in a neutral town (quartiles 0.7 and 1.1), under a hero inside (0.8 and 2.0) and
  in a player's garrison without one (0.3 and 1.3). The median stayed near one from the third week
  on (the first two weeks 0.5 to 1.2), so days since the start add little.
- **After** (share of attacks lost):

  | | unchanged | middle | middle and week's growth | the faithful one |
  |---|---|---|---|---|
  | the other player's towns | 46 % | 24 % | **13 %** | 15 to 20 % |
  | neutral towns | 15 % | 11 % | **2 %** | 4 % |
  | the other player's heroes in the field | 17 % | 10 % | 8 % | 2 to 6 % |

**What was built** (CPU-TRN-007)

- **The middle.** `MonsterParams::count_middle(word)` replaces `count_floor`: the mean of the word's
  least and most counts, **rounded up**; the last word has no most, so twice its least stands for
  it. Base pack: 3, 7, 15, 35, 75, 175, 375, 750, 1 500. It is always a count of its own word, so
  the player's view of the world stays its view of the game, and the world of a world is itself.
- **Where:** a wandering monster; the guards of a mine or bank named by a word; the guards a
  question names (an artifact's, a scroll's, a dwelling's); a garrison's stacks at two Taverns;
  another hero's army in its quick view.
- **Armies too, though they gained nothing alone** (-0.015 ± 0.044). With the monsters' middle they
  cost nothing (0.543 against 0.544) and fewer attacks are lost (towns 24 % against 28 %, heroes in
  the field 10 % against 18 %). One rule for every word also needs no second function.
- **One Tavern:** each stack is a week's growth of its creature, at least one. Growth is public and
  is the median above. It gained nothing in the score; it is built because one of each is plainly
  wrong and it cut the lost attacks as shown.
- **Not in `computer/`:** the world hands out the counts, and a correction afterwards would have to
  tell a guessed count from a known one. So the change is in the world.
- **Versions:** none. No memory byte changed; the batch's policy (v39 since the merges, T7d8) covers it.

**Checked:** `h3-adventure` 855 and `h3-game` 1 160 lib tests; `h3-sim`'s `computer` 19; clippy on
`h3-adventure` and `h3-game` with `-D warnings`; the four changed source files at 100 % of lines and
regions. **Not checked:** determinism, the benches, the server's tests, turn times on a quiet
machine (the duel ran at a load of 7 to 10).

**Dropped:** the artifact's mean value and a garrison for a town that shows nothing: neither gained
anything (above).

## T7c3 — the six shipped maps: one more fault, and what is left (2026-12-22, increment 7)

- **Commit** (`cross-lane`: adventure, `h3-adventure`'s `state/world/contents.rs`,
  `state/tests/{garrisons,world_contents}.rs`): `3c55bd5`, merged at `677c7e8`.
- **The answer.** More than a third of the gap on the shipped maps was one bad guess. **Fort Noxis**
  has three manned map garrisons, and while a player owns no Tavern the game shows nothing of them.
  The fair player's world held them *empty*, so it walked its first army into them: 33 of its 111
  attacks on garrisons were lost, the median one on day 4, against 1 of 92 of the faithful one's.
  With the garrisons shown true, Fort Noxis goes from 0.225 to 0.537: they were the whole gap there.
- **Built:** a garrison nobody owns stands in the world as maps man them. **Fort Noxis 0.450 ±
  0.088, +0.225 ± 0.111 paired.** Every other game of the duel, the 200 on generated maps included,
  is the same to the state hash.
- **The rest is mostly the price of the fog,** left alone: 0.442 ± 0.028 over the six maps.

  | score, 0.5 is parity | before | after | paired |
  |---|---|---|---|
  | the agreed duel, shipped (60 pairs) | 0.388 ± 0.060 | 0.417 ± 0.057 | +0.029 ± 0.029 |
  | the same with four seeds a setting (240 pairs) | 0.404 ± 0.028 | **0.442 ± 0.028** | +0.037 ± 0.018 |
  | the same, the maps taken as a sample | ± 0.099 | ± 0.037 | ± 0.096 |
  | the agreed duel, generated maps 0 to 99 (99 pairs) | 0.578 ± 0.058 | 0.578 ± 0.058 | 0 (200 of 200 games equal) |

- **How the intervals are computed.** The first row is the duel's own (all pairs as independent).
  *Maps fixed* (row 2, and every per-map figure below): the mean of the six maps' means, its
  variance the sum of each map's variance over its pairs, over 36: what other seeds on these maps
  would give. *Maps as a sample* (row 3): a t interval on the six means, what other maps would give.
  By that one the gain is **not** established beyond Fort Noxis, since it is one map in six. It is
  relevant elsewhere: 40 of the installed maps have garrisons nobody owns, and 30 of them man them.
- **Seeds.** The harness gives a shipped map one seed a setting. The throwaway instrument adds three
  (seed = setting + 10, 20, 30); its first seed repeats the agreed duel's games exactly (100 of
  100). A Warm and Familiar Place always draws, so it was not replayed and counts as 0.5.

**Map by map** (40 pairs each, before the fix)

| map | fair | as first / second | usually over | what decides |
|---|---|---|---|---|
| Fort Noxis | 0.225 ± 0.086 | 0.14 / 0.31 | day 42 | **the fault above** |
| Dungeon Keeper | 0.406 ± 0.091 | 0.15 / 0.66 | day 43 | sieges; the first seat is the weaker one for both |
| Knee Deep in the Dead | 0.406 ± 0.055 | 0.00 / 0.81 | day 7 | the first seat starts without a town |
| Key to Victory | 0.438 ± 0.049 | 0.85 / 0.03 | day 32 | the seat |
| Twins | 0.450 ± 0.083 | 0.53 / 0.38 | day 98 | even |
| A Warm and Familiar Place | 0.5 | | day 113 | always a draw (GAM-VIC-015) |

The 0.33 and 0.35 of Dungeon Keeper and Knee Deep in the Dead in T7c2's duel were ten pairs each,
partly noise.

**The switches** (paired with the unchanged variant, 40 pairs a map)

| shown true | Fort Noxis | Dungeon Keeper | Key to Victory | Knee Deep |
|---|---|---|---|---|
| the map garrisons | **+0.312 ± 0.122** | | | |
| the map garrisons and the towns | +0.319 ± 0.107 | | | |
| the towns | | +0.044 ± 0.063 | | |
| the towns, enemy heroes and their armies | | +0.062 ± 0.105 | | |
| all contents and guards | | **+0.150 ± 0.117** | **+0.081 ± 0.067** | +0.006 ± 0.059 |
| of these, monsters' counts alone | | +0.069 ± 0.123 | +0.062 ± 0.078 | |
| of these, what objects give, dwellings | | +0.062 ± 0.124 | 0.000 ± 0.050 | |
| of these, banks, mines' and other guards | | +0.013 ± 0.072 | 0.000 ± 0.000 | |
| the map under the fog, heroes and towns on it | | -0.225 ± 0.108 | -0.081 ± 0.073 | -0.025 ± 0.063 |

| another guess | Fort Noxis | Dungeon Keeper |
|---|---|---|
| three weeks' growth where the creatures are shown | +0.081 ± 0.090 | |
| that, and a usual army where nothing is shown (**built**) | **+0.225 ± 0.111** | |
| a town's stacks growing with the weeks | -0.019 (on top) | +0.019 ± 0.032 |

No stall or endless battle in any run; the one game with refusals is below. The last row of the
first table shows more and scores less: the port walks to what it now sees with contents still
guessed. So the price is not the scouting; the row says no more than that.

**The honest price, left alone**

- **Contents, Dungeon Keeper and Key to Victory** (about 0.1). No single group carries it. The
  counts already stand at their word's middle; what remains is not knowing them exactly.
- **The townless start, Knee Deep in the Dead** (0.09 of that map's score). The original without a
  town searches the whole map through the fog, and the faithful player had a town in time in 16 of
  40 games. The fair one has to find one and never did (0 of 40). Two small faults show there, not
  fixed: in 9 of the 40 its hero stood still all week, shut in by monsters it thought too strong;
  and an enemy Cover of Darkness hides ground again each night, which it then explores again. Of the
  31 that did move none found the town, so neither fix would have moved the score.
- **Sieges, Dungeon Keeper.** With one Tavern and a hero inside, the fair player lost 16 of 50
  attacks, the faithful one 1 of 45. A guess that grows with the weeks lost 12 of 46 and gained
  nothing.

**What was built** (CPU-TRN-007)

- **A map garrison nobody owns:** nothing shown (no Tavern): three stacks of three weeks' growth of
  the core's first creature of level 3; its creatures shown (one Tavern): three weeks' growth of
  each. At two Taverns the word's middle, as before.
- **Why these numbers:** the medians of the manned ones on the installed maps: three stacks, level
  3, 2.8 weeks' growth. They were not fitted to Fort Noxis, whose garrisons hold two stacks and
  about 60 % of that value. An agent decision, cheap to change (`POSTED`, `POSTED_WEEKS` in
  `contents.rs`).
- **A garrison a player owns** stays as a town's: none, then one week. In play whoever took it beat
  its army and leaves little (nothing in six of ten, on Fort Noxis). A first version gave it three
  weeks too; it changed ten games on Twins and Knee Deep in the Dead without a gain, so it was taken
  back.
- **The cost:** an empty garrison now looks manned until the first Tavern. On Twins, whose two are
  empty, no game of 80 changed. Larger maps with empty ones (Warlords has 16) were not played.
- **On Fort Noxis after it:** no garrison attack lost (43 of 43 won); by day 29 the first seat's
  armies are level (83 200 fair, 83 800 faithful; before 61 000 and 105 600).
- **Versions:** none; the batch's policy (v39 since the merges, T7d8) covers it.

**Checked:** `h3-adventure` 856 and `h3-game` 1 160 lib tests; clippy on both with `-D warnings`;
`contents.rs` at 100 % of lines and regions. `h3-sim`'s `computer` 19 on the first version; on the
final one only the test of the played maps' worlds. The production binary plays the instrument's
games exactly on the three maps with garrisons (60 of 60 by state hash), so the 40-pair figures hold
for it. **Not checked:** determinism, the benches, turn times, the server's tests. The fight counts
come from `strict-fixed` games only: under `faithful` the quick battle decides them and the census
does not see it. The scores use both.

**Found on the way, not fixed: the fair player can give a refused command** (**AI-Q98**). Twins,
`strict-fixed`, difficulty 2, seed 32, day 55: its hero digs for the Grail at (22, 26) underground,
where an event lies that no player is shown. The world has no event there, so it takes the dig; the
game refuses it (`NotDiggable`), twice. One game in 400.

## T7c4 — the audit: does the fair player see what it should not? (2026-12-22, increment 7)

- **Commit** (the ai lane's paths alone, not `cross-lane`): `0d61e2a` (one test), merged at
  `f5d1f2b`. Audited: T7d8's batch with T7c2's guesses, before T7c3's.
- **Verdict.** *No leak found:* hidden facts changed at random in played games never changed a fair
  command, its memory or its stream. *The harness is even:* one variant in both seats scores exactly
  0.500, and the neutral sides favour nobody. *0.578 does not hold up:* on maps 100 to 199 the score
  is 0.500 ± 0.057; the reading that fits is chance and the choice of the guess on maps 0 to 99. How
  sure: high for the harness and for every fact listed below; for leaks, as far as the observation
  itself is right.

**Leaks**

- **By reading.** `choose_fair` reads the real state in three places: `plays` (whose turn, open
  decision, own errand), `GameState::world`, and `in_game` (a map garrison's index renumbered).
  `Memory` is filled from worlds only. The world's seed is a draw of the seat's own policy stream;
  the engine's streams have other ids. So a leak could sit only in `world()`.
- **What the older tests did not cover.** `world.rs` checks that the world shows the same and that
  the world of a world is itself. Neither sees a leak: a true count left in the world passes both.
  Only "two games, one world" does, and it ran on small fixtures; `fair.rs` moved only the other
  player's gold.
- **The end-to-end test** (throwaway, never merged). In played games, every seat fair but one
  faithful control:
  1. *Everything hidden changed at once*, 20 groups, each undone if the player's observation or
     puzzle showed it; then the fair seat is asked again with the same memory. 22 123 fair commands
     asked again (generated maps 0 to 79 to day 56 and 210 to 217 to day 42, the 70 smallest shipped
     maps to day 21; in generated 40 to 79 the battles too): no other command, no other memory or
     stream. The faithful control gave another command 783 times in 14 538.
  2. *Turns side by side* on both games while the player sees the same: 1 647 turns, 21 878
     commands, 525 turns to their end, none parted. One had at first: the comparison left out the
     puzzle, and an Obelisk's visit had shown the moved Grail's ground.
  3. *Single changes:* one random thing changed, only the observation and the puzzle deciding
     whether it shows. 32 975 of 43 740 changes were not shown. The world differed in 397, the
     command or memory in none. The 397: the player's own sea points (the merchants' record holds
     them), 335; its own visit marks and knowledge set by hand, 59; an emptied mark on an object of
     a kind the engine never empties, 1; an object moved, 2: one an event on or to a coast tile, the
     landing it refuses kept on purpose (AI-Q94), the other from a run that did not record the kind
     of object (in the run that did, 2 304 hidden moves of other objects and 8 of other events gave
     none).
- **The test's own control: planted leaks.** A monster's true count left in the world: found at
  1 155 of 1 158 positions. Every seen town's buildings: *missed* by the first test, which asked the
  world's own `town_shown` what is hidden; the third was written for that and finds it. So for towns
  the third proves something, the first nothing.
- **Kept:** `a_fair_player_plays_alike_in_two_games_it_cannot_tell_apart`
  (`computer/tests/fair.rs`): two fixture games with other monster counts and natures, piles, army,
  town and treasury, played side by side until one shows. With the true count planted it fails and
  the four older tests of the file pass. It covers part of one turn, not whole turns.

**The harness**

- *One variant in both seats* (maps 200 to 219, 112 days): fair 0.500 ± 0.000, faithful 0.500 ±
  0.000, 20 pairs each; the two games of a pair end in the same hash, 20 of 20 for both.
- *Neutral sides.* Each player's neutral foes fight as its own variant does; this matters under
  `strict-fixed` only. 811 such battles, each played out four times a pairing: the army value kept
  is 0.8665 against faithful neutrals, 0.8663 against fair ones (-0.0003 ± 0.0002).
- *Faults:* 518 generated-map and shipped games, no refusal, no stall. *Scoring* recomputed from the
  result files: 0.578 (99 pairs), 0.388 (60), 0.500 (100), as the summaries say.

**The two sets of generated maps.** Maps 0 to 99: 0.578 ± 0.058. Maps 100 to 199: 0.500 ± 0.057.
Difference 0.078 ± 0.081 (z 1.9), so chance alone could nearly do it; and the first set is not
neutral, since the word's middle was chosen on it. The fresh set is the number to quote; the pooled
0.539 ± 0.041 carries that bias. T7c2's ablation fits parity: the true counts and the lifted fog
gain the fair player nothing measurable over its guesses.

**Not checked:** whether the observation shows more than the original's windows do (it is the
yardstick of every test here; compared with the survey's list by reading only); a battle's hidden
part beyond book, funds, pits and stream (changed in 303 fair battle commands; masteries, damage
bonuses and defences were not); terrain under the fog, the Grail and allies' heroes, which could
often not be changed without showing; shipped maps in fresh duels, games over 56 days in the leak
test, XL maps. Two known small facts in the world, judged harmless and not measured: the towns
numbered below the highest seen one exist as placeholders (AI-Q82), another town's build mark of the
day where its view shows it.

## T7c5 — the final measurement

- **The score** (`h3 ai duel`, policy 33, day 112, two threads, nothing else on the machine; 0.5 is
  parity):

  | | generated, maps 100 to 199 | generated, maps 0 to 99 | the six shipped maps |
  |---|---|---|---|
  | all | **0.500 ± 0.057** (100 pairs) | 0.578 ± 0.058 (99) | **0.417 ± 0.057** (60) |
  | `base:faithful` | 0.520 ± 0.073 | 0.592 ± 0.083 | 0.483 ± 0.057 |
  | `base:strict-fixed` | 0.480 ± 0.087 | 0.565 ± 0.081 | 0.350 ± 0.093 |

  Quote maps 100 to 199: the guesses were chosen on maps 0 to 99 (T7c2). With a draw counted as lost
  by a player already out, the shipped score is 0.392 ± 0.061 (32 draws; the fair player out in 13,
  the faithful in 7); no player was out in a generated draw. No refusal, stall or endless battle in
  the 518 scored games; map 94 has one player and is left out.
- **By shipped map** (10 pairs each): A Warm and Familiar Place 0.500 (always a draw), Dungeon Keeper
  0.325 ± 0.147, Fort Noxis 0.325 ± 0.180, Key to Victory 0.450 ± 0.098, Knee Deep in the Dead
  0.350 ± 0.131, Twins 0.550 ± 0.160. T7c3's four seeds a setting are the better reading of a map.
- **The turn times** (point 13's budget, `h3 ai sweep` to day 28): over it, 20 games of 1 600 and 5
  turns past 1 s: T7c6. Policy 40's score and times: T7c7.

## T7c6 — the speed: what the fair player's turns cost, cut (2026-12-22, increment 7)

- **Why.** Policy 33's fair sweep of the shipped maps (1 600 games to day 28) broke ADR-0030 point
  13's budget: 20 games over their size's mean (S 8: Fort Noxis and Good to Go; M 6; L 2; XL 4) and
  5 turns over 1 s, the longest 1 679 ms. Its faithful sweep was stopped at 131 games.
- **The wall clock was no measure that day:** the same binary on the same games read up to 40 % apart,
  and the build of policy 32, from before this increment's work, was over it too (10 of 36 on the nine
  worst maps). So the work went by instruction counts (callgrind), and every step had to give the old
  state hashes.
- **Commits.** The planning: `82866ecdd`, `818bef859`, `94ed7f13d` (`computer/` alone). The world:
  `d8daecfec`, `478bcbe68`, `08c125f4d` (`cross-lane`: adventure; AI-Q99) and `d569fa806`
  (`h3-adventure`'s `state.rs`, asked apart; it reverts alone). Merged at `f59965e80`, `6af3af62c`.

**Where the time went, and what was done**

| Waste | Now |
|---|---|
| `GameState::world` was 51 % (S) to 58 % (XL) of `choose_fair`; it built the whole observation to read a few facts | it asks the parts' own functions (`views_of`, `garrison_views`, `quick_view`, `tavern::views`, `AdventureState::ground_known`) |
| each object tested against the sight, tile by tile | two more planes in `Sight`: one bit an anchor tells an object wholly out of sight or wholly in it |
| the world's static map hashed for nobody | `StaticMap`'s hash is an `Option`, computed when asked |
| a search weighed the same monsters again from every neighbouring tile, in up to five runs | the fights kept a planning, by ground and army (`fight::Once`, `Fights`), a search's by kept destination and tile (`Valued::answers`) |
| each run searched the whole map for every colleague's claims | only where a claimed class is met, once a planning (`Valued::reaches`), in a box as wide as the bound lets plain ground go, the whole map only if the search reaches the box's edge |

**Instructions, before and after** (the two halves each on its own branch, not counted together):

| The planning (whole process) | before | after | |
|---|---|---|---|
| Good to Go, a fair game under `faithful`, d3 | 53.79 G | 18.51 G | -65.6 % |
| Fort Noxis, a fair game under `faithful`, d3 | 25.22 G | 20.56 G | -18.5 % |
| Hold the middle, its longest turn | 10.79 G | 2.64 G | -75.6 % |
| War of the Mighty (Allies), its longest turn | 8.27 G | 6.24 G | -24.5 % |
| Dragon Orb, its longest turn | 14.29 G | 11.02 G | -22.9 % |
| `computer-turns-towns-36` (`choose` alone) | 24.58 G | 19.97 G | -18.7 % |

| The world (inside `choose_fair`) | before | after | |
|---|---|---|---|
| S, Fort Noxis, 4 days: `choose_fair` | 1.63 G | 1.05 G | -35.8 % |
| XL, Myth and Legend, 2 days: `choose_fair` | 20.98 G | 10.78 G | -48.6 % |
| one world, S / XL | 2.08 M / 12.48 M | 0.63 M / 1.96 M | |

**The wall clock, on one machine** (release, two threads):

| | policy 33 | policy 39's code, both halves |
|---|---|---|
| the nine worst maps, d3 and d4, both profiles (36 games), hours apart | 3.17 ms a command, 23 games over, 5 turns over 1 s | 1.08 ms, **none over**, the longest turn 551 ms |
| five of them, `faithful`, d3 and d4 (10 games), one run right after the other | 2.08 ms a command, 7 over | 0.86 ms, none over |

In the second row each game's mean turn is 1.9 to 3.7 times shorter. The policies differ (17 of the
36 games end in the same state), so the figures by the command are the ones to compare.

- **No choice changed:** 32 games of 28 days (the world), 20 games and the five long turns (the
  planning) end in the old hashes; 2 643 worlds equal the old ones. No version moved.
- **A long turn that is a fault, not a cost:** Dragon Orb, `faithful`, d3, day 22: hero 4 goes 581
  times through one monolith and back. AI-Q102, T7d13.
- **The gated workload** is past its threshold by improvement (19.97 G for the recorded 23.42 G; the
  world is not in it). Not re-baselined: once, after T7d13.
- **Left, not built:** the search's read-ahead over the whole map (12 to 21 % of these runs, the hero's
  own searches alone; `h3-adventure`'s `search.rs`: needs consent); the fights kept from one command
  to the next (8 to 14 %); the world's buffers or its static part kept by the host. For a host to set:
  glibc's `MALLOC_TRIM_THRESHOLD_=67108864 MALLOC_MMAP_THRESHOLD_=33554432` take 15 to 21 % of the
  fair variant's CPU time off on XL, the page faults of freed buffers, for memory kept by the process.

## T7c7 — the final measurement of policy 40 (2026-12-22, increment 7)

- **The score** (`h3 ai duel`, day 112, two threads, built at `ac368b2c8`; 720 games, 718 scored: map 94's
  two are not playable, since the generator made it for one player; 0.5 is parity, pairs in brackets):

  | | generated, maps 100 to 199 | generated, maps 200 to 299 | **both, 100 to 299** | generated, maps 0 to 99 | the six shipped maps |
  |---|---|---|---|---|---|
  | all | 0.512 ± 0.056 (100) | 0.565 ± 0.055 (100) | **0.539 ± 0.039** (200) | 0.586 ± 0.058 (99) | **0.412 ± 0.053** (60) |
  | `base:faithful` | 0.535 ± 0.074 | 0.570 ± 0.074 | 0.552 ± 0.052 | 0.607 ± 0.082 | 0.467 ± 0.065 |
  | `base:strict-fixed` | 0.490 ± 0.085 | 0.560 ± 0.081 | 0.525 ± 0.059 | 0.565 ± 0.081 | 0.358 ± 0.080 |
  | difficulty 0 | 0.450 ± 0.091 | 0.512 ± 0.056 | 0.481 ± 0.054 | 0.500 ± 0.112 | 0.458 ± 0.133 |
  | difficulty 1 | 0.450 ± 0.104 | 0.412 ± 0.130 | 0.431 ± 0.082 | 0.625 ± 0.144 | 0.417 ± 0.152 |
  | difficulty 2 | 0.487 ± 0.144 | 0.688 ± 0.106 | 0.588 ± 0.094 | 0.461 ± 0.126 | 0.375 ± 0.113 |
  | difficulty 3 | 0.600 ± 0.115 | 0.613 ± 0.126 | 0.606 ± 0.084 | 0.650 ± 0.140 | 0.375 ± 0.113 |
  | difficulty 4 | 0.575 ± 0.159 | 0.600 ± 0.148 | 0.588 ± 0.108 | 0.688 ± 0.100 | 0.438 ± 0.088 |

- **What to quote:** generated maps **0.539 ± 0.039** (maps 100 to 299, computed from the 200 pairs), at
  parity or a little above it: the interval begins at 0.499. Maps 200 to 299 were played here for the
  first time, 100 to 199 by policy 33 at T7c5; no guess was chosen on either. The two sets differ by
  0.053 ± 0.078, which chance explains. Never quote maps 0 to 99, where the guesses were chosen (T7c2, T7c4). On
  the six shipped maps the fair player stays below the faithful one, **0.412 ± 0.053** (T7c3 says why).
- **Against policy 33** (T7c5), paired by map: +0.013 ± 0.013 (100 to 199), +0.008 ± 0.013 (0 to 99),
  -0.004 ± 0.032 (shipped). 438 of the 518 games end in the same state. So the fair player's own
  account (T7d12) and `master`'s rules merged since cost it nothing that shows.
- **By shipped map** (10 pairs each): A Warm and Familiar Place and Key to Victory 0.500 (every pair
  even), Dungeon Keeper 0.325 ± 0.147, Fort Noxis 0.375 ± 0.167, Knee Deep in the Dead 0.350 ± 0.131,
  Twins 0.425 ± 0.180. With a draw counted as lost by a player already out: 0.388 ± 0.058 (35 draws;
  the fair player out in 13, the faithful in 7). No player was out in a generated draw (83 draws).
- **Sound:** no refusal, stall or endless battle in the 718 games.
- **The turn times:** measured on the later code, T7c8. The duel's own times are no measure of the
  budget: they run to day 112.

## T7d12 — the fair player pays for what the engine gives its seat (AI-Q101; 2026-12-22, increment 7)

- **Why.** The engine gives a computer's seat abilities no human has: the free Dimension Door
  (ADV-SPL-007, since E12 T38), Town Portal's own form (TWN-TPT-004), the exchange in a town
  (TWN-ROW-006). The fair player sits on such a seat and asked for all three, though ADR-0030 point 11
  said it asks for none. The user: AI-Q101.
- **Commits:** `47bf7c32b` (the Door), `9796f21a1` (Portal, exchange, the texts), merged at `a86e74927`;
  `computer/`, `computer.toml` and `TRAPS.md` alone. `POLICY_VERSION` 40 (39 on its branch); no
  encoding, hash or protocol.
- **The Door** (CPU-WLK-005, -011): where the engine takes no points, the walk puts its price (at most
  the points left) on the policy's own account, `Turn::spent`. The planner, the walk, the order of heroes
  and the dig read the points through `Turn::points`. No cast at 0 points of the account.
- **Town Portal** (CPU-PLN-011, CPU-WLK-014): cast only where a human's cast would be taken and lead to
  the same town, and only with the price on the account; else the hero waits a day.
- **The town exchange** (CPU-TWN-026): none between a town's visitor and its garrison hero, so an own
  town's value leaves out the Statue of Legion parts it would hand over (CPU-TWN-005).
- **What stays, since the engine does it without asking:** the merchants' and the Black Market's price, at
  most one unit lower (TWN-MKT-006, ADV-MKT-007); the bad morale let off (BAT-MOR-004); the defending
  hero's split army (CPU-ANS-012). The quick battle (GAM-BAT-018) favours neither variant.
- **Limits.** The state still shows the points paid away; a memory lost, or a seat handed to a human,
  in mid-turn forgets the debt; boarding and landing convert the state's points only. A human reaches
  the town exchange for about a step's points by a meeting outside; the fair player does not try.
- **Not taken:** a mark on the seat that the engine reads (`PlayerSetup`, the replay format, 14 files of
  literals), a paying flag on the command (a payload naming its own price), a host's flag outside the
  state (a replay would differ).
- **Measured** (40 shipped maps, difficulties 1 to 4, 28 days, before and after): the fair variant's
  Doors 2 and 2, Portals 0 and 0, artifacts moved in towns 51 and 0; 15 of 40 games end in another
  state; the faithful variant's 80 games are unchanged. The score: T7c7. No game cast Town Portal, so
  that part rests on its tests.
- **Tests:** `h3-game` 1 229 at the branch, coverage without a gap. One mutation no test catches:
  `.under(hiring.fog)` in `hire.rs`, the prospects' value of a hero for hire.
- **Found, left:** the Legion term under `strict-fixed` in the faithful variant (the lane's inbox).

## T7d13 — a gate closed to a hero that came back through it (AI-Q102; 2026-12-22, increment 7)

- **Built** (`plan/ways.rs`, CPU-PLN-012; `POLICY_VERSION` 41, `MEMORY_ENCODING_VERSION` 24): the turn keeps
  the tiles each hero came out at from a teleporter with one possible exit (`Turn::crossed`, beside
  AI-Q93's `gated`): a Subterranean Gate's pair, the other member of a two-way channel of two. Told by
  the hero's tile after its visit (`walk.rs`, `came_through`), so a hero kept off the exit keeps
  nothing. At both ends of one, the way is closed in its searches, the plan's and the walk's replans
  (`SearchAsks::teleporter_closed`, `h3-adventure`, `cross-lane`). One trip each way stays open. The
  fair variant in every profile; the faithful one only without AI-QUIRK-1.
- **A limit kept:** on the fair player's world a channel of which it knows two members counts as one
  of two until it sees a third. One-way monoliths and Whirlpools stay open.
- **The Dragon Orb's turn** (T7c6): 669 commands with 581 passages before, 76 with one trip up and
  back now.
- **What it moves:** 211 of 416 fair games on the 104 shipped maps with an underground level (d3 and
  d4, both profiles). Of 329 plannings that met a closed way (`base:faithful`, d3) 176 came out the
  same, 129 took the same goal with other draws (each candidate draws once, CPU-PLN-005), 3 another
  goal, and 21 would have gone through once more: most games drift by the draws. The faithful variant
  under `faithful`: 13 of 13 games equal. The seven `reach-*` workloads are equal to the instruction.
- **The scores do not move:** T7c8.

## T7c8 — the score of policy 41 (2026-12-22, increment 7)

- **The score** (`h3 ai duel`, as T7c7; 720 games, 718 scored), with policy 40's beside it:

  | | generated, **100 to 299** | 100 to 199 | 200 to 299 | 0 to 99 | the six shipped maps |
  |---|---|---|---|---|---|
  | all | **0.541 ± 0.038** (200) | 0.530 ± 0.053 | 0.552 ± 0.056 | 0.566 ± 0.060 | **0.412 ± 0.049** (60) |
  | `base:faithful` | 0.552 ± 0.051 | 0.530 ± 0.065 | 0.575 ± 0.080 | 0.577 ± 0.085 | 0.475 ± 0.054 |
  | `base:strict-fixed` | 0.530 ± 0.058 | 0.530 ± 0.084 | 0.530 ± 0.080 | 0.555 ± 0.084 | 0.350 ± 0.076 |
  | policy 40 (T7c7) | 0.539 ± 0.039 | 0.512 ± 0.056 | 0.565 ± 0.055 | 0.586 ± 0.058 | 0.412 ± 0.053 |
  | the difference, by pair | +0.003 ± 0.031 | +0.018 ± 0.051 | -0.013 ± 0.037 | -0.020 ± 0.043 | 0.000 ± 0.031 |

- **What to quote:** generated maps **0.541 ± 0.038** (a little above parity), shipped **0.412 ± 0.049**.
  446 of the 718 games end as policy 40's. No refusal, stall or endless battle.
- **The turn times** (ADR-0030 point 13): T7c9.

## T7c9 — the single turns over one second, and the turn times (2026-12-22, increment 7)

- **What was over:** a first scan of the fair variant at policy 41 (1600 games, builds and tests running
  beside it) had three games with a turn over 1 s and twelve over 0.7 s, on five maps. Alone: South of
  Hell (L) 1.0 to 1.3 s, War of the Mighty (Allies) (XL) 0.7 to 1.2 s (`base:faithful`, d4), at
  policy 40 as at 41.
- **Why:** not many commands, nor the planning: the world's Grail scan, 86 % and 61 % of the two turns. It
  is dear where a team has part of the puzzle and the view fits many places, and it ran for every
  command's world.
- **Built, no choice changed, no version moved:**
  - `state/world/grail.rs` (`cross-lane`; the user's consent of 2026-12-22, by AI-Q99's entry): once the
    fits lay the view at several places, only a fit that shows nothing known can change the place, so any
    other tile is left at its first known one. South 10.12 to 1.67 G instructions, War 6.40 to 2.66 G.
  - `computer/plan/boxed.rs`: the danger maps' and the turn start's threat searches read a box around
    their start, as a colleague's claims do since T7c6, and the whole map only where they touch the
    box's edge or pass a teleporter or a built Castle Gate. War a further -16 %, other turns up to -31 %.
- **After:** the two turns 0.36 to 0.40 s and 0.54 to 0.59 s (three runs, two games at once, nothing else
  running); the scan's other games over 0.7 s now 0.15 to 0.39 s.
- **The turn times of the fair variant, alone on the machine** (ADR-0030 point 13; all 160 shipped maps, both
  profiles, five difficulties, to day 28: 1600 games, 208 320 turns, two games at once): **inside the
  budget in every game.** No refusal or stall; all 1600 end as in the first scan.

  | size | budget, a game's mean | turns | mean | the slowest game's mean | the longest turn |
  |---|---|---|---|---|---|
  | S | 50 ms | 34 160 | 8.6 ms | 36 ms (Fort Noxis) | 148 ms (Good to Go) |
  | M | 160 ms | 85 680 | 21.9 ms | 81 ms (Hoard(Allies)) | 261 ms (Dwarven Tunnels(Allies)) |
  | L | 200 ms | 57 960 | 29.3 ms | 88 ms (The Gauntlet) | 361 ms (Meeting in Muzgob) |
  | XL | 300 ms | 30 520 | 46.7 ms | 114 ms (Serpents Treasure) | 356 ms (Race for Ardintinny) |

  Policy 33 (T7c5): mean 65.4 ms, 20 games over, the longest turn 1.68 s.
- **The faithful variant's, the same way** (1600 games): inside the budget in every game too, no refusal or
  stall. Mean 31.2 ms; the slowest games' means 32 (The Newcomers), 132 (Hoard), 131 (Noahs Ark) and
  180 ms (Race for Ardintinny) on S, M, L and XL; the longest turn 526 ms (War of the Mighty).
- **What is left** in such turns: the worlds (38 % of War's), the read-ahead of the hero's own searches
  (`h3-adventure`'s), the turn start's Grail target (0.16 G a turn on South).

## T7e — the callers' defaults, the ai lane's part (2026-12-22, increment 7)

- **Built** (AI-Q22, decision 3; AI-Q100, after the measured gap, T7c5): `h3_game::computer::Variant`'s default is `Fair` (it was
  `Faithful`), and `h3 ai computer` and `h3 ai sweep` take it without `--variant`
  (`ai/mod.rs`, `Args::variant`: `Variant::default()` in place of a named one). The help texts,
  the module documentation of `computer.rs` and `sweep.rs`, `AdventureEnv::with_computers`'
  and three traps say so.
- **What keeps the faithful variant by name:** `benches/ai/computer-turns-towns-36.toml`
  (`--variant faithful`: it counts inside `h3_game::computer::choose`, which `choose_fair` never
  enters, so without the name the count would be 0); `h3-sim`'s original-data gate
  (`examples/original_data.rs`, named before); `h3 ai trace`, which has no option (the
  original's trace, compared by `clients/capture/h3trace.py`). A sweep's result without a
  `variant` key (before T6f2) still reads as the faithful one's.
- **For whoever repeats an old command:** a sweep's folder holds one variant, so resuming a
  faithful folder from before T7e without `--variant faithful` is refused, not mixed. Every `h3
  ai sweep` and `h3 ai computer` line of this log before T7e that names no variant means the
  faithful one.
- **No choice changed:** no `POLICY_VERSION`, no memory encoding, no hash.
- **The other lanes:** the server's default is the fair one already (T6f2, its offers' and its
  host rules' `Computer`); the clients' own host plays no computer turn yet (`MCL-STUB-5`), so
  their default is a note for when it does. Inbox entries: the server's, the map-client's, the
  client's.
- **Tests:** `ai/tests.rs`' `the_commands_play_the_fair_variant_unless_the_faithful_one_is_named`
  (no name, both names, a sweep's result file, the workload's arguments and its counted function);
  `computer/tests/fair.rs`' `a_variant_chooses_as_its_entry` (the default).
- **Verify** (by hand, not the scoped verify): `cargo fmt --check`; `h3-game`'s
  `computer::tests::fair` and `computer::armies::arrange` (6 tests); `h3-cli`'s `ai::tests` (15);
  `cargo clippy -p h3-cli -p h3-game -p h3-sim --all-targets -- -D warnings`; `check-rules`,
  `check-stubs`, `check-docs`, `check-arch`: all pass. The workload's own arguments in a debug
  build, without callgrind: 8 362 commands, 519 answers, the longest turn 133, the games T6b
  recorded; the same line without a name (the fair variant): 6 897 commands, 537 answers, 115.
- **On the merged code** (policy 40, `master`'s E12 T47 in it): `h3-game`'s `computer::` (440), `h3-sim`
  (179), `h3-cli`'s `ai::` (28) and its golden replays, clippy of the three, fmt, `check-arch`,
  `check-rules`, `check-stubs`, `check-docs` and `check-exe-map` pass. What is measured by name kept the
  faithful player, compared with the build before the switch: the workload's arguments play the same
  games (9 737 commands, 673 answers, the longest turn 184; without a name now 8 691, 531 and 117, what
  `--variant fair` gave), and `h3 ai trace` prints the same bytes (Fort Noxis, seven days). No golden
  replay takes a command from the computer player: they hold recorded commands. `bench-check` was not
  run: its baseline is past the threshold anyway (T7c6).

## T7f2 — the full checks on the merged branch, the baselines (2026-12-22, increment 7)

- **On `b1dcfe04c`** (every task to T7e, `master` 52abbe834): 5 706 tests, clippy over the workspace,
  coverage, determinism, `ffi-smoke`, `check-packaging`, `clients-lock` and the document checks pass.
  Not run here: `deny` (CI's) and the original-data step (no LOD archives in the sandbox).
- **After `master` 1563941** (E24 M8's fixes, protocol 160): the tests of `h3-protocol`, `h3-server`,
  `h3-cli` and `h3-ffi`, clippy over the workspace and over every client crate pass.
- **Two gaps in `h3-map`'s step property**, met by #1805's CI and by further rounds here (one round in
  ten): the Whirlpool's and the garrisons' checks took a command to hold one battle at most, its last;
  since GAM-BAT-018 a guard's battle is decided first and what waited for it follows. The checks
  read each decided battle by its place; both seeds kept. The engine was right in both.
- **Three baselines set anew**, every other workload inside its threshold, the lane-only ones too:

  | workload | before | now | why |
  |---|---|---|---|
  | `computer-turns-towns-36` | 23 423 363 811 | 19 973 219 355 (-14.7 %) | the games moved (T7d), the searches boxed (T7c6, T7c9) |
  | `build-banks-xl-144` | 8 063 621 | 7 892 716 (-2.1 %) | the compiler's layout of `StaticMap::finish` and `::put`; `master` 8 058 792 |
  | `build-trades-xl-144` | 14 644 448 | 14 281 454 (-2.5 %) | the same; `master` 14 643 660 |

## T7f3 — the fair player's refused dig, remembered (AI-Q98; 2026-12-22, increment 7)

- **The fault** (found at T7c3): the player's world holds no event, so the fair player took a tile with
  one for its Grail target, gave the dig there and was refused (`NotDiggable`, TWN-DIG-001), then came
  back to it.
- **Built** (the user, (c)): when its hero stands on the target with its day's points and the world
  accepts the dig, the walk asks whether its player's listing gives it (`walk::Ctx::digs`, a yes or no
  for one hero that `choose_fair` answers from the game by `AdventureState::check_dig`, the listing's
  own test). Where it does not, no dig is given: the tile goes into the memory beside what the visits
  left (`left::Left::refuse`), the target is computed again without it (`grail::target`'s last step)
  and the hero goes on the same day. The week's turn clears both lists.
- **Why it is no leak:** the question is asked only of a hero that could dig but for the tile, and the
  world's own tests have passed, so its answer is the one bit the listing shows that player at that
  moment (`docs/06-security.md`, "Events"). The Grail pick compares the world's cells unchanged:
  the refusal says nothing of where the view lies.
- **The host's report not used:** a dropped step reaches no policy (`choose_fair` sees a state and its
  memory), and it would have come after an illegal command; asked before, every command is legal again
  (ADR-0030 point 3).
- **Versions:** `POLICY_VERSION` 42, `MEMORY_ENCODING_VERSION` 25 (the tiles after what the visits left).
  The faithful variant's answer is always yes: no choice of its changes.
- **Tests** (`computer/left/tests.rs`): two weeks on a puzzle's map with events on the two tiles it
  leads to (no dig on either, each tried once a week), one event alone, none, and the faithful player;
  two games side by side, one with the event, alike in listing, command, memory and stream until the
  hero stands on it with its day's points.
- **Checked:** `h3-game` 1 266 lib tests, `h3-sim`'s `computer` 19 and env computers 6, `h3-cli`'s `ai` 28;
  clippy on the workspace; fmt and the `check-*` steps; the seven touched files of `computer/` at 100 % of
  lines by `h3-game`'s own lib tests. **Not checked:** the scoped verify, determinism, turn times.
- **The effect.** T7c3's game (Twins, seed 32) goes another way since policy 33: version 41 is refused
  nothing there. So Twins at seeds 100 to 119, all ten settings and both colours (400 games, `h3 ai duel`
  with the shipped maps' seed set by hand), versions 41 and 42: **5 games with 53 refused digs before, none
  after**. These five are the only games that end differently, none with another winner. One seed (119)
  holds four of the five games and 52 of the 53 digs (up to 22 in a game), so the count is no rate.
- **The measured games: none changed.** By state hash the same as version 41's: 720 of 720 duel games
  (generated maps 0 to 299, the six shipped) and 1 600 of 1 600 of the fair sweep. Version 41's scores
  (T7c8) stand for 42.

## T7f4 — the Thieves' Guild shows each player's kind, `TWN-STUB-18` lifted (2026-12-23, increment 7)

- **What** (the user's MCL-Q310, "as the original's"; `cross-lane` in the town lane's code and the
  server's protocol, AI-Q103): from level 3, and so at a Den of Thieves, every player the guild shows
  has its kind (GAM-SET-005): a computer's Warrior, Builder or Explorer, a human's Human; none below.
- **Read again** (`thieves_guild_fill`, 0x5DE1AC to 0x5DE79F): the line stands for a player without a
  best hero too, and it is the record's +0x34, not the seat's human flag: a colour handed over keeps
  its line. Batch TWN-4's row TWN-4-7 saw it from three taverns, both players human.
- **Built:** `town::thieves`' `PlayerKind` and `GuildPlayer::kind`; `wire::game::PlayerKind` and
  `GuildPlayer::kind`, `PROTOCOL_VERSION` 164. The client's line is the map-client lane's
  (`sub2/QUEUE.md` item 13). No state, hash or replay moved.
- **The map's AI tactic is not the kind** (read after the build; GAM-SET-005's open point closed): the
  map's byte stays in the header's record, copied and saved but not used, so every computer's kind is
  drawn. 43 seats in 17 of the installation's maps set one; the addresses are in the rule's source.
  *Since T7f6 (AI-Q104) the engine takes it.*
- **The fair player's world is unchanged** (survey §5.2 row 46): another computer's kind stays 0 there
  whatever its guild shows. `computer/` names no kind, but takes its movement bonus (ADV-MOV-014) with
  an enemy hero's points and search (`plan/danger.rs`, `start.rs`: `day_maximum_of`).
- **Tests:** `each_players_kind_is_shown_from_level_3` (every kind as drawn, every level, a player
  without a hero, a seat a human took over); `each_player_kind_of_the_guild_is_the_engines_and_no_other_is_read`
  (the mapping, the round trip, bad input) and the Den's events in the protocol.

## T7f5 — AI-STUB-17 and ADV-STUB-8 lifted (AI-Q103; 2026-12-23, increment 7)

- **The Necromancy artifacts (AI-STUB-17; CPU-ART-005, HER-NEC-001):** `hero_necromancy_power` 0x4E3CD0
  holds the share to 1.0 only with its argument set (0x4E3F14). The computer's artifact codes 6 and 21
  pass 0 (0x432661, 0x4333BA, 0x43348A); `sim_necromancy` and `battle_end` pass 1, so the quick fights'
  share stays the capped one. `h3_heroes::necromancy_share` is the sum before the cap, `necromancy` that
  sum capped. Above 1.0 the room h is below 0: a worn artifact counts `p + h`, what the share would lose
  of its first 1.0 without it, and nothing where the rest gives 1.0 alone; a candidate's `min(p, h)` is
  not above 0, as it was with the cap. So only what such a hero already wears is worth less.
- **The default answer to a level-up (ADV-STUB-8, `cross-lane`; HER-LVL-006, GAM-DEC-002, CPU-SKL-004):**
  a human's dialog out of time (`hero_level_up`, result 9999) makes the computer's call, its flag set
  (0x4DAC5F). `default_answer` calls the port (`computer::unvalued_level_up`) on an empty record. Against
  the setup's inputs it took before: Wisdom, Mysticism, Eagle Eye, Scholar, Sorcery, Intelligence and
  Estates are worth 0, First Aid and Artillery by the worn machines, a school by the hero's own spells.
- **Whose values are 0 (read, against the stub's words):** `hero_reset` 0x4D8720, read whole, sets
  +0x47A alone, no default of +0x47E or +0x486, and `hero_construct` 0x4D85F0 neither.
  `ai_hero_effectiveness` 0x527760 alone computes them, for a computer's own heroes; the other writers
  copy whole records; `hero_read` and `hero_write` pass them by. A human's hero keeps what the program's
  memory began with: 0 in its first game (inferred: a heap block without the zero flag, on fresh
  pages), as survey §5.5 #62 takes `ai_player_records`. **What stays different:** a hero a computer
  valued before it changed hands, and a colour a computer played earlier in the same program, keep those
  values in the original; the engine's state holds none (ADR-0030 point 5).
- **A computer's own level-up before its first turn** reads the same zeros, the original's start-up
  record, so its default is the original's there too: AI-STUB-6 is narrowed to the decisions outside its
  turn. The census still counts such a default (none in the sweeps).
- **Recorded games:** a default answer is recorded as such and answered anew when replayed
  (`SystemCommand::Answer`), so a server's journal that holds one for a level-up may take the other
  offer; no golden replay holds one, and none moved.
- **Tests:** `computer/artifacts/tests.rs` and `h3-heroes`' `tests/outcome.rs` (a hero over 100 %);
  `computer/spells/tests.rs` (`the_default_answer_to_a_level_up_values_the_hero_as_the_computer_does`:
  Estates and Wisdom lose against the setup's pick, Air at Expert with AI-QUIRK-1 and at Basic without);
  `computer/tests.rs` (a computer without a turn's record answers as the default).
- **Versions:** `POLICY_VERSION` 43; no encoding, hash or replay format moved.
- **The computer's games:** the 160 shipped maps to day 28 at difficulties 2 and 4 under `faithful` and
  `strict-fixed`, 640 games a variant: every final state hash as before (the fair variant against policy
  42, the faithful against 41, whose choices 42 left alone). So these games do not reach the change (no
  level-up before a first turn; no hash moved by an artifact's value); the tests above alone show it.

## T7f6 — the map's AI tactic sets a computer's kind (AI-Q104; 2026-12-23, increment 7)

- **What** (`cross-lane`, the adventure lane's code): a computer's kind is the one its map's editor
  sets, else drawn as before (GAM-SET-005). The original reads the setting and never uses it (T7f4):
  a bug to the user, fixed in every profile without a flag (`ADV-QUIRK-95`).
- **Built:** `h3_game`'s `PlayerStart::kind` (`ComputerKind`, none the default), set by the import for
  every playing colour, a human's too, so that a seat given to the computer before the build has it
  (the env, the sweep, the server's computers); a seat human at the build keeps `HUMAN_KIND`.
  `start::run` makes the draw all the same and drops it: no later draw of the setup stream moves, and a
  game differs by the kind alone.
- **Where a setup is recorded or restored** nothing carries the kind: a replay, a server's journal and a
  client's save name the map by its hash and the import's version, and the import gives it again. So
  **map import v43**, and a recording of v42 is refused as at every import version. No hash encoding,
  replay format, protocol, C ABI or `POLICY_VERSION` moved (the policy plays the same in the same
  state). The generated and the compiled maps' writers write tactic 0.
- **The traces** T-A to T-C run on compiled maps, tactic 0: their kinds stay drawn. On any map
  `h3trace.py` writes the engine's kind into the original's record, so a map with a tactic would compare too.
- **What is told:** nothing new. The fair player's world gives another computer's kind as 0 whatever
  its map sets; the guild shows it from level 3 as before. No summary, offer or manifest names it.
- **Tests:** `adv_quirk_95_a_computer_seat_takes_the_kind_its_map_sets_and_the_stream_stays` (each kind;
  the stream after the step, the other seat's kind and the whole game's hash but for the kind),
  `a_human_seat_keeps_its_kind_and_draws_nothing_whatever_the_map_sets`,
  `an_explorer_set_by_the_map_has_its_bonus_and_keeps_its_kind_over_a_hand_over` (`tests/kinds.rs`); the
  guild's line in `each_players_kind_is_shown_from_level_3`; `h3-map`'s
  `adv_quirk_95_a_colour_s_ai_tactic_is_its_computer_s_kind` (every tactic and four other bytes, the
  three formats, human and computer seats).
- **Golden replays:** of 189 the header's `import_version` alone, but
  `original/adventures-of-jared-haret-s1` (its map makes Tan's computer a Builder): its two checkpoints
  and its final hash, re-recorded from its own commands.
- **The computer's games** on the 17 maps to day 28 (`h3 ai sweep`, every seat a computer's,
  difficulties 0 to 4, both profiles, 170 games a variant) against version 43's: 144 end in another
  state hash, exactly those whose draw had given another kind; in 38 of them, all at difficulty 3 or 4,
  a computer's movement bonus differs (an Explorer's given or taken), and 37 of those play otherwise by
  their counts of commands, the same 37 for both variants. No refused command, stall or stuck game. The
  fair variant alone on the machine over the three largest (Myth and Legend, Race for Ardintinny, The
  Five Rings): no turn over 1 s (the longest 718 ms), each game's mean within its size's budget (at
  most 263 of 300 ms). These times are the machine's, not the change's: the same day T7c9's own binary,
  playing the same games to the same hashes, took 2 to 4 times its recorded times (Race for Ardintinny in
  `faithful` on Impossible 1 090 and 1 167 ms at worst for 356), and in turns with it, twice round, this
  version was no slower (612 to 727 ms at worst over the two largest maps for 757 to 1 167 in `faithful`). None of the duel's six shipped maps sets a tactic, so version 41's scores stand.
