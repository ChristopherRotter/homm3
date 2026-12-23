# E31 — archive: closed increments

Moved out of `E31-original-computer-player.md` verbatim when an increment closes (increment 1 on
2026-11-24, at its checkpoint AI-Q31; increment 2 on 2026-12-01), so that the epic file holds only what is open and the
decisions that apply to the whole epic. Each task's full record is in `E31-log.md` (grep its id).

## Increment 1 (closed 2026-11-24)

### What the first look found (2026-11-21, the refinement; `scripts/exe.py`'s `Code`)

**Corrected by T1a1a** (`E31-log.md`; the survey's §0): the code starts at 0x423EE0, not
0x42A000: a third range, 0x423EE0–0x42A000 (about 24 KB: a simulated combat and the turn's start
and middle), so about 95 KB in all. The fog test reads the other way round (the survey's §1.7).

- **Entry:** `ai_player_turn` 0x525E80 (from `adventure_manager_procedure` 0x408BD8): its heroes
  one by one through `ai_hero_turn` 0x5261F0 (the order by `ai_next_hero` 0x526A90, not read),
  then a second pass over those with points left; the planning 0x42DE50 and `ai_hero_replan`
  0x42E0B0, the walk `ai_hero_walk` 0x42FEE0 and `ai_hero_step` 0x42FC50; the town's choice
  `ai_town_build_choice` 0x42AE00. Read so far only around these calls (E08, E09, E24 M4 T1b1).
- **Size:** two ranges hold the AI: **0x42A000–0x434620** (103 functions, about 41 KB: the
  planning, the walk, the artifact values) and **0x524370–0x52BD50** (87 functions, about 31
  KB: the visits' answers, the skill, spell and building values, `ai_object_value` 0x528040 at
  5.7 KB). About **72 KB in 190 functions**, about four times E23's battle AI range; 22 of them
  read, 24 inferred. The part every direct caller of which is the AI's own: 135 functions, about
  61 KB. Some valuations are shared with the battle AI (`ai_caster_record` 0x526D40, the spell
  values 0x5270E0 to 0x5275B0, read by E23) and some are reached through a function table
  (0x432F90).
- **Draws:** one `random_between` call site (0x42FBE9: 76 to 100, in `ai_candidate_score`, not
  in `ai_hero_step`; E25 T43), no direct `crt_rand`; but it draws once per candidate scored, so a
  turn draws many times (T1a1b, the survey §1.9). About 750 x87 instructions, most in the values.
- **Hidden state, a first case:** the adventure pathfinder lets a computer player step from an
  explored tile into an unexplored one, or anywhere while its player record's +0x3E is above 0
  (`pathfinder_fog_test` 0x4B25D4, ADV-MOV-008): the fog of war is partly ignored.
- **The computer's own rules:** several `ai_*` calls sit inside the game's visits and buys, not
  in a choice: the 500-gold spell book bought at a town without a question (`ai_town_visit`
  0x5253D0), the computer's boat (`ai_boat_create` 0x430F80), `ai_artifact_received` 0x433B40,
  `ai_town_buy_hook` 0x526D20, the starting resources by difficulty (`starting_resources_computer`
  0x6781FC, already a rule).
- **Memory between turns:** per-player records at 0x692950 + 0x98 × player (`ai_player_values`
  0x6929E0 among them, which the level-up's default answer reads: ADV-STUB-8).

### Increment 1 — the reading's map and the survey

| Task | What | Out |
|---|---|---|
| T1a1a | The turn's loop (AI-Q24): `ai_player_turn`, `ai_next_hero`'s order, `ai_hero_turn` and its dispatch 0x5267B0, the turn's end, the turn-start and middle calls at their top level; the per-player records' layout (0x692950) into `structs.toml` | `map.toml`; the survey's §1 (done) |
| T1a1b | The planning: `ai_hero_plan` 0x42DE50 and `ai_hero_replan` 0x42E0B0 with their own helpers (the values T1a2's) | `map.toml`; the survey's §1 |
| T1a1c | The walk: `ai_hero_walk` 0x42FEE0, its step's points, the path, the spells cast on the way, the boat marks' use | `map.toml`; the survey's §1 |
| T1a2a | The object value (AI-Q25): `ai_object_value` 0x528040 (was `ai_fight_estimate`), a switch on the object's class, and its per-class helpers | `map.toml`; the survey's §2.1 (done) |
| T1a2b | The simulated combat 0x423EE0–0x427C30 under `ai_army_fight_sim` 0x427330, and its other users (`ai_quick_battle`) | `map.toml`, `structs.toml`; the survey's §2.2 (done) |
| T1a2c | The army values: the dwellings, the army plan and its seven slots, the exchanges, the resource weights' demand | `map.toml`, `structs.toml`; the survey's §2.3 (done) |
| T1a2d | The towns', heroes' and artifacts' values and the frame's leftovers (the vision area, the defence functor, the hero's values, the puzzle target, the node's key) | `map.toml`; the survey's §2.4, §2.5 (done) |
| T1a3a | The build choice (AI-Q26): `ai_town_build_choice` 0x42AE00, the excluded creatures, the score and the six value helpers | `map.toml`; the survey's §3.1 (done) |
| T1a3b | The hires: `ai_hero_hire_choice` 0x431360, `ai_hero_hire` 0x431800, `ai_town_hero_prospects` 0x431BD0 | `map.toml`, `structs.toml`; the survey's §3.2 (done) |
| T1a3c | The town visit (AI-Q27, in two): `ai_town_visit` 0x5253D0 (the garrison, the recruits, the buys, the artifacts, the University) and the army plan's open pieces (0x42C3B0, 0x42D1B0, 0x42D870, 0x42D8E0) | `map.toml`, `structs.toml`; the survey's §3.3 (done) |
| T1a3d | The answers: every `ai_*` call the game's visits make (about 25 entry points), `ai_fight_answer`'s 17 callers, the Seer's reward (0x573A70), the market visits, the allies' shares; each classified a choice or a rule (AI-Q28, in two) | `map.toml`; the survey's §3.4 to §3.6 (the table of choices and rules for the owning lanes) (done) |
| T1a4 | The rest of both ranges named at least `inferred` and placed in a phase; every draw and float site listed; the fields that persist between turns and their readers (AI-Q29, in three) | `map.toml`, `structs.toml`; the survey's §4 (done) |
| T1b | The survey `docs/rules/surveys/E31-computer-player.md` finished (each phase's rules, the hidden reads, the asymmetries, the engine's gaps per epic); the ADR draft (the crate, the seam, the memory, the commands, the battles, the floats under `kernel::num`, the fair variant's line); the asymmetries into the owning lanes' inboxes; the trace's plan (maps, days, the harness); the cut of increments 2 to 7 with exit criteria; the checkpoint AI-Q23 | survey, ADR draft, this file |

T1a's cut may change at its start, by size (E23's T1a ran in five parts); T1a1 ran in three
(AI-Q24), T1a2 in four, three of them read by sub-agents (AI-Q25), T1a3 in four (AI-Q26), T1a3c
in two, one read by a sub-agent (AI-Q27), T1a3d in two, one read by a sub-agent (AI-Q28), T1a4 in three, two read by sub-agents (AI-Q29); T1a4 also mapped the third range (0x423EE0–0x42A000).

**Exit criteria:** (1) every function of both ranges in the map, at least `inferred`, with its
phase; (2) every hidden read, draw and float site listed; (3) every asymmetry classified and
handed to its lane; (4) the survey and the ADR draft written; (5) increments 2 to 7 cut with
exit criteria and confirmed at the checkpoint.

### Tasks done

- **T1a1a** (2026-11-23): the turn's loop, the hero order, the start and middle, the records
  (`ai_player_record`); 42 map entries (35 new); the survey `docs/rules/surveys/E31-computer-player.md`
  §0, §1 (`E31-log.md` T1a1a).
- **T1a1b** (2026-11-23): the planning: the danger map, the candidates and the colleagues' claims,
  the value field, the score with its draw, the choice; 21 map entries (13 new, 5 rewritten, 3 renamed in),
  `pathfinder_node` and `ai_candidate` in `structs.toml`; the survey §1.9; two quirk candidates
  for T1b (`E31-log.md` T1a1b).
- **T1a1c** (2026-11-23): the walk: the dig, the jumps (Castle Gate, Town Portal, Dimension
  Door), the spells on the way, the boat bought, the step's visit, the replan; 10 map entries; the
  survey §1.10 (`E31-log.md` T1a1c). **T1a1 done.**
- **T1a2** (2026-11-23, AI-Q25: four parts, T1a2b to T1a2d by sub-agents): the values; 150 new map
  entries and 23 rewritten, `sim_combat`, `sim_combat_stack`, `sim_spell`, `ai_army_plan` and
  `ai_army_offer` in `structs.toml`; the survey §2. Found: `ai_quick_battle` decides every battle
  without a human side by the simulated combat and three draws (a rule for the battle and
  adventure lanes); the values read the true state nearly everywhere; 19 quirk candidates for T1b
  (`E31-log.md` T1a2).
- **T1a3a** (2026-11-23, AI-Q26: T1a3 in four): the build choice; 12 map entries (8 new, 1 renamed), the
  survey §3.1; all choices, three quirk candidates (`E31-log.md` T1a3a).
- **T1a3b** (2026-11-23): the hires; 11 map entries (7 new, 1 renamed) and the player's tavern offers,
  the survey §3.2; choices, one quirk candidate (`E31-log.md` T1a3b).
- **T1a3c** (2026-11-23, AI-Q27: in two, T1a3c2 by a sub-agent): the town visit and the army plan's
  open pieces; 36 map entries (25 new, 11 rewritten, 2 renamed), four plan fields; the survey §3.3.
  Found: the plan's runs buy for real (no commit; 0x42D8E0 is the formation); the visit recruits,
  builds a dwelling, the guild, a visiting-bonus building, the merchants and the Blacksmith outside
  the build choice, ignoring the recruit reserve; the victory town held by a lesser hero; all
  choices, seven quirk candidates (`E31-log.md` T1a3c).
- **T1a3d** (2026-11-24, AI-Q28: in two, T1a3d2 by a sub-agent): the answers to the visits, the
  Seer's reward, the markets, the allies' shares, the battle's split and the table; 42 map entries
  (21 new, 21 rewritten, 1 renamed); the survey §3.4 to §3.6. Found: every answer a choice at the
  human's prices (fewer moves than a human's); eight rules for the lanes (the quick battle, the
  hidden battle's end, the map Shipyard's boat, Dimension Door without points, the Castle Gate's
  jump, the patrol, the artifact price one unit lower, the defender's split); six quirk candidates
  (`E31-log.md` T1a3d). **T1a3 done.**
- **T1a4** (2026-11-24, AI-Q29: in three, T1a4a and T1a4b by sub-agents): the artifact effects,
  the start-up initialisers, the quests' price, the Seer's loader, the walk's marks; every function
  of the three ranges in a phase (255: 240 read, 15 inferred), the draws, the floats, what persists
  between turns; 90 new map entries, 17 rewritten (1 renamed), `ai_artifact_effect` and
  `seer_hut_record` in `structs.toml`; the survey §4. Found: the turn start re-seeds the game's
  generator through the Grail target (every turn on Expert and Impossible with a Grail); the
  computer's records are set only at the program's start; 23 quirk candidates (`E31-log.md` T1a4).
  Exit criterion 1 met. **T1a done; next T1b.**
- **T1b** (2026-11-24, AI-Q30: one part, sub-agents for the consolidations; the checkpoint AI-Q31):
  the survey's close §5 (each phase's rules, 28 hidden reads, a ninth rule row, 40 gaps by epic, the
  61 quirk candidates classified: 36 slips, 6 state, 5 exploit-fix, 13 none, one fixed without a
  flag), the nine rule rows and the checks in the battle, adventure and town lanes' inboxes, the ADR
  draft, the design note (the traces, two experiments, the seam, the memory), increments 2 to 7 cut
  (`E31-log.md` T1b). **Increment 1 closed.**

## Increment 2 (closed 2026-12-01)

### Its scope (cut at T1b, AI-Q31)

2. **The module and the frame.** Before its code, one `shared/` pull request: `h3-game`'s
   `src/computer/` the ai lane's by path, `computer.toml` and `quirks-ai.md` (the draft's point 1) and
   the signed `X87` (point 9). Then `choose` and `Memory` (points 2, 5); the turn's loop (§1.1 to §1.6:
   the start's records and weights, the heroes' order, both passes, the done marks, the end); the
   planning (§1.9) over the object values of the classes the engine has (§2.1, §2.3 to §2.5; the
   rest `AI-STUB`s by epic, survey §5.4); the simulated combat (§2.2) for the fight estimates; the
   walk (§1.10) as `MoveHero` on the engine's pathfinder with the marks' overlay (the adventure
   lane's API), the spells and jumps stubbed until E08 increment 15. **Exit:** (1) the draft's
   point 3 property tests on random maps and five shipped maps at all five difficulties; (2) trace
   T-A's days 1 to 3: every destination that is not noise-bound and every walk equal; (3) the
   benchmark gated and the turn's cost recorded; (4) every routine's `CPU-` rule id, coverage 100 %;
   (5) the stubs listed in `docs/stubs.toml`.

### Increment 2's tasks (refined 2026-11-25, AI-Q32)

**Done first:** the `shared/` pull request #1163 (`shared/e31-module`): the module's paths for the
ai lane (`h3-game`'s `src/computer/`, `computer.toml`, `quirks-ai.md`, the scoped verify with the
adventure lane's crates), the context `computer` in `check-rules`, the ledger with AI-QUIRK-1
reserved and the exploit-fix entries AI-QUIRK-2 to -4, `h3_kernel::arith::SignedX87` with its
audit, ADR-0030 numbered.

**The measurement** (the address map's sizes of the functions each part ports, at about 2.7 bytes
an instruction as T1a4 measured): about 71 KB, 26 000 instructions, 63 % of the reading. **The cut**
(the user, AI-Q32): eleven tasks by dependency, the leaves first, about one session each (T2a and T2e
small enough to pair). Each task ports with its `CPU-` rule ids, its tests and coverage at 100 %,
its gaps as `AI-STUB`s by epic (survey §5.4) in `docs/stubs.toml`, its values in `X87` /
`SignedX87`; a slip is ported as the rule until AI-QUIRK-1 (increment 4). The instruction counts
are the original's, from `docs/exe/map.toml`'s sizes.

| Task | Content | Functions (survey §) | ≈ instructions |
|---|---|---|---|
| T2a | **The frame**: `choose` and `Memory` (its canonical encoding and hash, ADR-0030 points 2, 5), `POLICY_VERSION`; the turn's loop (`ai_player_turn` 0x525E80: the phases, the heroes' order `ai_next_hero` 0x526A90, both passes, the done marks, the end), each hero's turn stubbed until T2i and T2j (done at once, then `EndTurn`); the property-test harness (random maps and five shipped maps at all five difficulties: legal, ends within a bound, a function of state, memory and stream); the benchmark's workload (`benches/ai/`); the map-client lane told the entry point (`MCL-STUB-5`) | 9 (§1.1 to §1.4, §1.6) | 1 400 |
| T2b | **The simulated combat, the sides and the melee**: `sim_combat_start` 0x423EE0, `sim_side_build` 0x424120, the walls, the speed, the damage taken and spread, the wipe, the hold, the finish, the engagement, the run, the stack lists, `sim_apply_losses` | 18 (§2.2) | 2 700 |
| T2c | **The simulated combat's spells and Necromancy**, `ai_army_fight_sim` 0x427330 (the fight estimate the values call) | 13 (§2.2) | 2 600 |
| T2d | **The start's values**: `ai_turn_start` 0x4297C0, `ai_turn_start_values` 0x527960, the resource weights (`ai_resource_weights` 0x428740), the recruit reserve, the eyes, the heroes' effectiveness, the vision's value, the threat fold over the enemies' reach (`ai_enemy_reach_fold` 0x4280E0, `ai_town_capture_sim`), the difficulty's blend, the terrain shares | 14 (§1.5, §1.6, §2.5) | 2 300 |
| T2e | **The spells' and skills' values**: `ai_spell_value` 0x5273D0 and its kinds, the caster's record, `ai_secondary_skill_value` 0x524690, the schools, the University's; since T2d (AI-Q35) the start's spell gains of `ai_hero_effectiveness` 0x527760 (AI-STUB-13) | 11 (§2) | 1 700 |
| T2f | **The artifacts**: the effects' table (`ai_artifact_effects_build` 0x434100, the effects of §4.1), `ai_hero_artifact_value` 0x4336C0, the values to a hero and to a player; since T2d the start's artifacts' mean (+0x164, AI-STUB-14); `ai_hero_equipped_value` 0x433C60 moved to increment 3 (AI-Q37) | 37 (§4.1, §2.4) | 2 900 |
| T2g | **The army and town values**: the army plans (`ai_army_plan_*`, `ai_stack_marginal_value` 0x42C830, the exchange and purchase values; AI-QUIRK-2), the dwelling's, the town's and its buildings', the weighted cost | 22 (§2.3, §2.4) | 3 400 |
| T2h | **The object value** `ai_object_value` 0x528040 over the classes the engine has (§2.1's 36 value functions, the guarded object's fight), the rest `AI-STUB`s by epic; since T2d the vision circle `ai_vision_area_value` 0x432220 with its 75 class values (the start's Eye value, AI-STUB-10); since T2g (AI-Q38) the plan of one creature's offer `ai_army_plan_init_creature` 0x42CF50 with its callers (the Refugee Camp, the joining creatures), the callers of T2g's values (classes 17, 20, 98, the garrison and hero cases' exchange) and their `expect(dead_code)` lifted | 39 (§2.1) | 4 300 less the gaps |
| T2i0 | **The computer's search** (inserted at T2i's start, AI-Q41: the planning's searches are the original's computer pathfinder, which the engine's one-day human reach does not give): `pathfinder_run` 0x56B440's modes 1 to 5 whole in `h3-adventure` (`h3_adventure::search`, `cross-lane`), beside the human reach: the score order and its open list, the relax, the steps over several days, the tiles and the fog by the variant (the faithful policy the computer's test, the fair one the human's), the guards by the caller's fight answer, the passage past an entrance, the teleporters, mode 4's jumps; AI-STUB-11 lifted (the threat fold on it) | 10 (§1.11) | 4 300 |
| T2i | **The planning**: the danger map `ai_danger_map` 0x42DE50, the candidates `ai_hero_candidates` 0x42EDD0, the claims, the candidate's score, the destination `ai_hero_destination` 0x42E0B0 with its noise (76 to 100, the caller's stream), the class tables; since T2d the start's Grail target (+0x39, AI-STUB-15); since T2h the object value's and the vision circle's callers (`objects::value` with the hero's kept destination, `objects::Asking::destination`, which the Magic Well and Spring read) and the `expect(dead_code)` of `fight`, `skills`, `armies`, `towns`, `objects` and `vision` lifted | 11 (§1.9) | 2 900 |
| T2j | **The walk**: `ai_hero_walk` 0x42FEE0 and its steps as `MoveHero` on the engine's pathfinder (the boat marks' overlay the adventure lane's API, stubbed until it lands; the spells and jumps stubbed until E08 increment 15), the boat's purchase; exit criteria (1), (3) to (5): the property tests over whole turns, the benchmark gated and the turn's cost recorded, the stubs listed | 8 (§1.10) | 2 200 |
| T2k | **Trace T-A's harness and days 1 to 3** (`E31-design.md` §1: the map compiled by `h3-experiment`, the original under Wine through the capture harness with `h3mem.py`'s readers, `h3 ai trace`, the diff); exit criterion (2) | the harness | — |

### Tasks done

Increment 2's.

- **T2a** (2026-11-25): the frame: `h3_game::computer::choose`, `Memory` (encoding v1),
  `POLICY_VERSION` 1, the turn's passes, the order of heroes, a hero's turn with its garrison step
  (CPU-TRN-001 to -005; AI-STUB-2 to -6); `h3_sim::computer::play` and its property tests on the
  generated maps at every difficulty, every shipped map in the original-data check; `h3 ai
  computer`, the workload `computer-turns-towns-36`. Record: `E31-log.md` T2a.
- **T2b** (2026-11-25): the simulated combat's sides and melee in `h3_game::computer`'s
  `sim.rs` (CPU-SIM-001 to -005): a side and its hero's reads, the losses, the damage and the
  stand-off, the lookahead, the run; the casts AI-STUB-7 (T2c, which also takes
  `sim_combat_start`'s casting inputs and `sim_stack_take_value`); §5.5's #63 and #64 from the
  blind re-read. Record: `E31-log.md` T2b.
- **T2c** (2026-11-25, not cut, AI-Q34): the simulated combat moved to a public
  `h3_battle::estimate` (`cross-lane`; the battle lane's module, on contract inputs) with its casts
  (CPU-SIM-006 to -010: the choice, the damage spells with their chains and areas, the mass damage,
  the other spells, the raises, on the battle's own spell helpers); the fight estimate and
  Necromancy in `h3_game::computer`'s `fight.rs` (CPU-SIM-011, -012); AI-STUB-7 lifted, AI-STUB-8
  (the aggressiveness, 1.0) and AI-STUB-9 (the conditions, E10) registered; §5.5's #65 and #66.
  Record: `E31-log.md` T2c.
- **T2d** (2026-11-26, not cut, AI-Q35): the start's records in `h3_game::computer`'s `start.rs`
  (CPU-STA-001 to -006), kept in the memory (encoding v2): the threat fold with the town's
  capture estimate (the first caller of `h3_battle::estimate` outside the fight estimate), the
  recruit reserve, the resource weights (with the library's `std::sort`), the heroes' experience
  weight; `cross-lane`: `AdventureState::reach_with` and `day_maximum_of`, `GameState::day_income`
  and `growth_inputs` public; AI-STUB-10 to -15 (the Eye value, the fold's search, the defence
  recruits, and the three values moved to T2e, T2f, T2i); §5.5's #67 and #68. Record: `E31-log.md`
  T2d.
- **T2e** (2026-11-26, not cut, AI-Q36): the spell values in `h3_battle::estimate`'s `caster.rs`
  (`cross-lane`; CPU-SPL-001 to -006: the caster record, a spell's value and its kinds, the best
  value), the battle AI's odds on the same code (BAT-AI-008 unchanged); a spell's gain and the
  heroes' spell values per unit in `computer/spells.rs` (CPU-SPL-007, CPU-STA-007; the memory's
  encoding v3, AI-STUB-13 lifted); the skill value's flag-set path in `h3_heroes::choice`
  (`cross-lane`, one switch with the setup's; CPU-SKL-001), the schools' and the University's
  values in `computer/skills.rs` (CPU-SKL-002, -003); §5.5's #17 and #20 read, #69 new.
  Record: `E31-log.md` T2e.
- **T2f** (2026-11-26, not cut, AI-Q37): the artifacts' values in `computer/artifacts.rs`: the
  effects' table as data (CPU-ART-001, its words checked against the executable's list), the 24
  codes (CPU-ART-002 to -008), an artifact's value to a hero (CPU-ART-009), as it would wear it
  (CPU-ART-010) and to a player (CPU-ART-011), the turn start's mean (CPU-STA-008; the memory's
  encoding v4, AI-STUB-14 lifted); the morale and luck change value moved into
  `h3_battle::estimate` (`cross-lane`, BAT-AI-016 unchanged); the equipped value 0x433C60 to
  increment 3; AI-STUB-16 (the victory artifact, E10), AI-STUB-17 (the hero's reads of its
  owner's towns, E09); §5.5's #70 and #71 new. Record: `E31-log.md` T2f.
- **T2g** (2026-11-27, not cut, AI-Q38): the army plan's values in `computer/armies.rs` (the
  alignments and the base morale with the Alliance, CPU-ARM-001, AI-QUIRK-2 fixed; a stack's worth
  and its slot, -002; the put and the shed, -003; the exchange, -004; the purchase and the
  weighted cost, -005) and the values on them in `computer/towns.rs` (the dwelling's, CPU-TWN-001;
  the capture's, -002; the own town's army part, -003; the visit value, -004; the town's, -005),
  `expect(dead_code)` until T2h; 0x42CE30 read; AI-STUB-18 (the teams and the conditions, E10),
  AI-STUB-19 (the buildings a hero visits once, E09). Record: `E31-log.md` T2g.
- **T2h** (2026-11-27, not cut, AI-Q39): the object value in `computer/objects.rs` with its
  `fights.rs` and `visits.rs` (CPU-OBJ-001 to -011: the class from the engine's kind; the units;
  the guarded pickups; Pandora's Box; the banks; the monster, mine, Prison and Pyramid; the
  garrison and hero exchanges; the Hill Fort, the Refugee Camp's plan of one creature, the
  dwelling and town; the experience and skill objects; the morale, luck and movement objects; the
  finds, weekly objects and markets) and the vision circle in
  `computer/vision.rs` (CPU-OBJ-012, its 75 class values); `AdventureState::tile_index` public
  (`cross-lane`, AI-Q40); `expect(dead_code)` until T2i; `ai_join_without_room` 0x52BC60 to
  increment 3; AI-STUB-20 (the Hut of the Magi, the Obelisk, the Seer, E12, E09), AI-STUB-21 (a
  campaign's garrisons, E20); §5.5's #72 and #73 new. Record: `E31-log.md` T2h.
- **T2i0** (2026-11-27, inserted and whole, AI-Q41): the original's computer pathfinder in
  `h3-adventure` (`h3_adventure::search`, `cross-lane`; CPU-PTH-001 to -007: the frame and its open
  list, the relax, the step over several days with the fog by the variant, the guards by the
  caller's fight answer, the passage past an entrance, the teleporters, mode 4's jumps), the
  threat fold on it (AI-STUB-11 lifted); AI-STUB-22 (Castle Gate, Town Portal, E09), AI-STUB-23
  (the Sanctuary, the Quest Guard, E12); §5.5's #74 to #79 new. Record: `E31-log.md` T2i0.
- **T2i** (2026-11-28, whole, AI-Q41): the planning in `computer/plan.rs` with `plan/danger.rs`,
  `reach.rs` and `field.rs` (CPU-PLN-001 to -008: the danger map, the hero's search with its
  colleagues' claims and the claimed classes 0 to 36, the candidates, the value field, the score
  with its draw, the choice, the mode-4 jumps, the search loop with its five runs); the memory's
  kept plans (encoding v5); `SearchStart::open` (`cross-lane`, AI-Q42); every `expect(dead_code)`
  lifted; each hero still done after planning (the walk, AI-STUB-2 narrowed); the Grail step kept
  in AI-STUB-15; §5.5's #1 and #2 blind-confirmed. Record: `E31-log.md` T2i.
- **T2j** (2026-11-30, whole, AI-Q43): the walk in `computer/walk.rs` with `walk/path.rs`,
  `door.rs` and `boats.rs` (CPU-WLK-001 to -011: the walk's frame a command a call, the path and
  its cut, stretches as `MoveHero`, the casts, the Door, the boats and their marks, the replans in
  mode 5, the reveal, the selection with its kept danger map, the points overlay); memory encoding
  v6, `POLICY_VERSION` 2; AI-STUB-2 lifted, AI-STUB-24 and -25 new (the adventure lane's gaps);
  §5.5's #34 blind-confirmed; exit criteria (1), (3) to (5) met (`computer-turns-towns-36`
  re-baselined +245 %, about 8 ms a turn). Record: `E31-log.md` T2j.
- **T2k** (2026-12-01, whole, AI-Q44): trace T-A on the neutral map
  `experiments/specs/E31-trace-a.toml` (the original's middle and town visit given nothing to do, a
  daily event draining the computer's resources on both sides); the original under Wine with
  `xdd.c` section 12's hooks of the computer's turn and the engine's noise draws forced at
  0x42FBE9 (`clients/capture/h3trace.py`: `run`, `parse`, `diff`; `h3mem.py`'s raw-record
  decoders); `h3 ai trace` with the memory's opt-in record (`computer/trace.rs`, nothing encoded,
  hashed or compared). Days 1 to 3 equal (every search, its draws, walk, visit, start record and
  end state) but for one slip, the Grail's building in the demand (§5.5 #80; AI-Q45: stubbed,
  AI-STUB-26, the run with its cost zeroed in the original equal throughout). Exit criterion (2)
  met. Record: `E31-log.md` T2k.

## Increment 3 (closed 2026-12-03, AI-Q51)

Refined 2026-12-01 (AI-Q46); closed at its checkpoint with the user (AI-Q51; AI-Q49 answered: the
University's ninth skill not reproduced).

### Its scope (cut at T1b, AI-Q31)

**The towns.** The middle (§1.5, §3.1, §3.2: the build choice, the trades and Marketplaces, the
hires, the allies' shares) and the town visit (§3.3: the garrison and the swap, the recruits,
the guild, the stock, the Blacksmith, the University, the book, the Grail), the artifact
exchange with `ai_hero_equipped_value` 0x433C60 (moved from T2f, AI-Q37: it reads
`army_stack_morale` 0x44B100 and `army_stack_luck` 0x44B3C0, never read, and
`stack_base_morale` 0x44AE60's middle), the defence recruits of the start and the middle; the
join without room `ai_join_without_room` 0x52BC60 with `ai_army_plan_run` 0x42D690 (moved from T2h). **Exit:** trace T-C's days 1 to 7 equal in every town
decision; the property tests over the towns; E09's increments 6 to 8 stubbed where unbuilt.

### Increment 3's tasks (refined 2026-12-01, AI-Q46)

**At the checkpoint** (the user, AI-Q46): increment 2 accepted as closed; the cut below; the
original's building ids (0 to 43) arrive as a **harvested field on the town pack's buildings**,
built by the ai lane `cross-lane` at T3c's start (`h3-harvest`, the battle lane's; `h3-pack-towns`,
`h3-towns` and the three packs, the town lane's; the town part's hash moves and the goldens are
rehashed; both lanes told in their inboxes). Not chosen: the town lane first; a table in the
computer module.

**The measurement** (the address map's sizes, about 2.7 bytes an instruction as in increment 2):
about 21 KB, 7 900 instructions, a third of increment 2's. **The cut:** seven tasks by
dependency, about one session each, T3a and T3b small enough to pair. Each task as increment 2's
(its `CPU-` rule ids, tests, coverage at 100 %, its gaps as `AI-STUB`s by epic, its values in
`X87`); every purchase, build, trade and move a validated command of the human's (the survey
§3.1 to §3.3's "choice or rule"), so a sequence the original runs inside one call becomes a
command queue spanning calls, as the walk does. Stubbed meanwhile: a hero's creature upgrade in
a town and the visit-once buildings (E09 increment 7), the Grail at the visit (E09 increment 8),
the victory town's hold and the victory values (E10 increment 2).

| Task | Content | Functions (survey §) | ≈ instructions |
|---|---|---|---|
| T3a | **The trades and the purchases**: `ai_pay_with_trades` 0x42A470 with `ai_trade_balance` 0x42A2B0, `ai_trade_affordable_count` 0x42A580, `ai_buy_marketplaces` 0x42AB40 (`TownCommand::Build`) and `ai_market_trades` 0x42AC20 (the Marketplace's `TownCommand::Market`; first the computer's rounding, written straight into its treasury, compared with the human's trade: a difference is a rule row for the town lane and the user, survey §5.3); `ai_army_plan_run` 0x42D690 with real purchases (`ai_army_purchase_step` 0x42D420's trades) as recruits and army moves; the formation `ai_army_arrange` 0x42D8E0; the frame's command queue | 7 (§2.3, §3.3) | 1 360 |
| T3b | **The defence recruits** `ai_town_defence_recruit` 0x428580 with `ai_army_offer_init` 0x4286B0 in the start's and the middle's defence fold (AI-STUB-12 lifted; no spare: a replaced garrison stack dismissed); **the join without room** `ai_join_without_room` 0x52BC60 (moved from T2h) | 3 (§1.5, §3.3, §3.4) | 180 |
| T3c | **The build choice**: first the building ids (above); `ai_build_excluded_creatures` 0x429D50 (with the Easy handicap over the humans' towns), the six values (`ai_build_castle_value` 0x42B670 to `ai_build_hall_value` 0x42B8B0) and the faction specials, `ai_build_score` 0x42A150, `ai_town_build_choice` 0x42AE00 and its purchase (`ai_town_buy_hook` 0x526D20) as `TownCommand::Build`; the computer-only team's build every second day on Easy and Normal kept by the policy until the town lane places it (survey §5.4); AI-STUB-26 lifted | 11 (§3.1) | 1 620 |
| T3d | **The hires and the middle**: `ai_hero_hire_choice` 0x431360, `ai_hero_hire` 0x431800 and `ai_town_hero_prospects` 0x431BD0 (played on the policy's own values, ADR-0030 point 4) as `TownCommand::Hire` (a missing Tavern built first); `ai_ally_resource_share` 0x429110 (a computer ally's demand, a human ally's transfer); `ai_turn_middle` 0x428DD0 whole (AI-STUB-3 lifted) | 5 (§1.5, §3.2, §3.5) | 2 310 |
| T3e | **The town visit**: `ai_town_visit` 0x5253D0's order (at a visit of an own, an ally's or a captured town and at a turn's start on an own entrance; AI-STUB-4 lifted), the exchange `ai_army_exchange_apply` 0x42C3B0, the recruits and the visit's dwelling `ai_town_visit_recruit` 0x42BA60, the guild `ai_town_guild_buy` 0x42BEB0, the spell book, the war machines `ai_buy_war_machine` 0x525CA0, the University `ai_university` 0x524ED0; `ai_victory_town_hold` 0x525200 stubbed (E10) | 8 (§3.3) | 1 610 |
| T3f | **The visit's artifacts**: `ai_hero_equipped_value` 0x433C60 read whole first (`army_stack_morale` 0x44B100, `army_stack_luck` 0x44B3C0, `stack_base_morale` 0x44AE60's middle; AI-Q37), `ai_hero_shed_artifacts` 0x433BB0, `ai_artifact_offer` 0x433E20, `ai_heroes_artifact_exchange` 0x433FE0 and `ai_artifact_received` 0x433B40 as artifact moves; the Artifact Merchants `ai_artifact_merchants_visit` 0x5259E0 with `ai_buy_stock_artifacts` 0x524400 as the market's buys | 7 (§3.3, §4.1) | 840 and the reading |
| T3g | **Trace T-C, days 1 to 7** (`E31-design.md` §1: two computer towns, a Tavern, a Marketplace, the gold short, Hard; the harness of T2k), E09 increment 7's upgrades and visit-once buildings kept idle on the map; the property tests over the towns; the exit | the harness | — |

### Tasks done

- **T3a** (2026-12-01, whole, AI-Q47): the frame's errands (`computer/errand.rs`, CPU-TRN-006: a
  routine the original runs in one call as the human's commands, one a call, resumed before an
  open decision; memory encoding v7), the trades (`computer/trades.rs`, CPU-TRD-001 to -005: the
  balance, the affordable count, the Marketplaces as `TownCommand::Build`, the trades as the human's
  market at the engine's lot, the payment with the weights recomputed after its trades), the run
  with real purchases (`computer/armies/run.rs`, CPU-ARM-006: recruits into the upper bar with the
  moves, splits and dismissals that realise the plan's puts) and the formation
  (`computer/armies/arrange.rs`, CPU-ARM-007); no caller before T3b, so `POLICY_VERSION` 2;
  `market_trade_factor` 0x5ECD20 read; the computer's trade at its own lot a faithful quirk for the
  town lane (AI-Q47, survey §5.3 row 10); §5.5 #81 and #82 exploit-fixes; AI-STUB-28 and -29
  (-27 is the battle lane's #1292's).
  Record: `E31-log.md` T3a.
- **T3b** (2026-12-02): the defence recruits (`computer/defence.rs`, CPU-TWN-006: the start's and
  the middle's defence fold, each threatened town's run on its upper bar an errand, the enemies'
  searches kept for the threat fold after it; the start's records on the state the recruits made,
  the last turn's record meanwhile; the middle's reserve less the day's income, its threat fold;
  AI-STUB-12 lifted, AI-STUB-3 narrowed to the middle's rest) and the join without room
  (`computer/armies/join.rs`, CPU-ARM-008: an open army dialog answered with the plan's merges and
  put as moves, then its close; AI-STUB-30 the reward stacks' order); `POLICY_VERSION` 3, memory
  encoding v8 (the passes of the start and the middle, the fold). Record: `E31-log.md` T3b.
- **T3c** (2026-12-02, whole, the user's choice over a proposed split): the build choice
  (`computer/build.rs`): the excluded creatures with Easy's handicap (CPU-TWN-007), the buildings'
  values by the town pack's `original_id` with the faction specials (CPU-TWN-008), the score
  (CPU-TWN-009), the day's builds over all towns paid with trades and bought as
  `TownCommand::Build`, an errand after the middle's threat fold (CPU-TWN-010), a computer-only
  team's second day of the mark below Hard kept by the policy (CPU-TWN-011); the original's
  buildable-now set for the demand and the choice, the Grail's slip cost (§5.5 #80, AI-STUB-26
  lifted); slips #22 to #24 ported as read; AI-STUB-31 the victory values (E10);
  `POLICY_VERSION` 4, memory encoding v9. Record: `E31-log.md` T3c.
- **T3d** (2026-12-02, whole, the user's choice over a proposed split, AI-Q48): the hires
  (`computer/hire.rs`, CPU-TWN-012 to -014: the limits, the offers' worth, the bar, the towns'
  scores with the Tavern's cost, the prospects on the policy's copies with the search of a hero off
  the map, the Tavern's build and the hire as an errand) and the allies' gifts
  (`computer/shares.rs`, CPU-TWN-015: the shares as the market window's transfers); the middle
  whole (AI-STUB-3 lifted); two reads `cross-lane` (AI-Q48: `GameState::away_hero`,
  `AdventureState::computer_search_as`); §5.5 #25 ported as read, #83 an exploit-fix
  (AI-QUIRK-5); `POLICY_VERSION` 5, memory encoding v10. Record: `E31-log.md` T3d.
- **T3e** (2026-12-03, whole, the user's choice over a proposed split at the army and the buys):
  the town visit (`computer/visit.rs`, CPU-TWN-016: at each pick of a hero on its own town's
  entrance, the hero's turn going on after it, and at a walk's entry into its own town before the
  step's bookkeeping; AI-STUB-4 lifted), the exchange carried out (`computer/armies/exchange.rs`,
  CPU-ARM-009: the human's moves, a transfer landing in a free slot first), the recruits' runs and
  the visit's dwelling (CPU-TWN-017), the guild (CPU-TWN-018), the book (CPU-TWN-019), the war
  machines (CPU-TWN-020), the Conflux's University (CPU-TWN-021) and the opening as step 6;
  AI-STUB-32 to -35 (the Grail E09, the victory hold E10, the upgrades and the visit-once
  buildings E09, the artifacts T3f); §5.5 #84 (state: the University's ninth skill paid for, not
  reproduced; AI-Q49); `turn_bound` counts the visits; `POLICY_VERSION` 6, memory encoding v11.
  Record: `E31-log.md` T3e.
- **T3f** (2026-12-03, whole, the user's choice over a proposed split, AI-Q50): the stacks' morale
  and luck read whole (`army_stack_morale` 0x44B100, `army_stack_luck` 0x44B3C0); a hero's value
  as equipped (`computer/equip.rs`, CPU-ART-012) and the arrangement after a gain, the shed and
  the offer as the human's artifact moves (CPU-ART-013); the visit's Artifact Merchants, their
  building and their purchases at the human's prices (`computer/visit.rs`, CPU-TWN-022, -023;
  AI-STUB-35 lifted); the visit's two-hero exchange an asymmetry, the town lane's (survey §5.3's
  eleventh rule, AI-STUB-36; ported with `ai_meeting` in increment 4); the other gains'
  arrangement and a part's combination AI-STUB-37; §5.5 #85 (Titan's Thunder's book on trial, an
  exploit-fix); `POLICY_VERSION` 7, memory encoding v12. Record: `E31-log.md` T3f.
- **T3g** (2026-12-03, whole, the user's choice over a proposed split at the first diff): trace
  T-C (`experiments/specs/E31-trace-c.toml`, Hard, two towns, one hero, the gold short; the
  harness's `--trace c`: the tavern offers, the guilds' slots, the merchants' stock and the
  treasury written as the engine's, the towns' buildings and recruits, the kits, the offers and
  the middle's mean compared): **days 1 to 7 equal in every row**, two original runs agreeing
  (the builds, the recruits, the hire, a payment with trades, the book, the garrison steps; not
  reached: the merchants' purchases, the guild's levels, the University, the gifts); trace T-A
  equal again without the Grail cost zeroed. The property tests over the towns (random buildings,
  garrisons and treasuries); their bug fixed: a level-up an errand's build opened is answered
  before the errand goes on (`POLICY_VERSION` 8). Record: `E31-log.md` T3g.

## Increment 4 (closed 2026-12-07, AI-Q59)

Refined 2026-12-03 (AI-Q52); closed at its checkpoint with the user (AI-Q59) after T4e2's trace.

### Its scope (cut at T1b, AI-Q31)

**The answers and the fights.** Every answer of §3.4 and §3.5 (the visits' dialogs, the joins
and the pursued monster, the Seer, the markets, the level-up), ADV-STUB-8 and ADV-STUB-9 lifted
with the adventure lane, the battles through the draft's point 2 (E23's port, the retreat
facts), the attacker's split; AI-QUIRK-1 registered with the first slip built (each slip
blind-confirmed first). **Exit:** every open decision answered by the policy on the shipped
maps (`default_answer` only behind a stub); trace T-A to day 7 equal, its fights included; each
slip built tested both ways.

### Increment 4's tasks (refined 2026-12-03, AI-Q52)

The record `E31-log.md` T4. The ported
code is small, about 2.5 KB, 920 instructions (an eighth of increment 3's), with the game's
computer branches of the dialogs §3.4 does not name; the weight is in the two seams, the slips
and the trace. **The user:** every slip in this increment (49 rows of §5.5, each blind re-read
first, Q30, its fixed side and a test of each side); ADV-STUB-8 and ADV-STUB-9 built by the ai
lane `cross-lane`, the adventure lane told; the trace's guards one-sided. The Seer stays
stubbed (no quests before E12), the defender's split is §3.6 row 8's (the battle and adventure
lanes'). Each task as increment 3's (its `CPU-` ids, tests, coverage at 100 %, gaps as
`AI-STUB`s, values in `X87`, every answer a validated command of the human's).

| Task | Content | Functions (§) | ≈ instructions |
|---|---|---|---|
| T4a | **The yes or no and the picks**: the offers and choices of a computer by their object: `ai_fight_answer` 0x52BD10 (the object value above 0: the guarded piles, artifact and scroll, Pandora's Box, the banks, the Pyramid, a dwelling's and a mine's guards, the fleeing monster pursued), the free join accepted, `ai_gold_offer_answer` 0x527F60, `ai_gold_or_experience` 0x527FE0 (a chest, the Tree, the School of War), `ai_magic_school_choice` 0x527CD0, the Arena's lower of the two; the game's computer branches read where unread (the Cartographer, the border guard, the Warrior's Tomb, the Tree's price, a Shipyard's boat; the map's Tavern, Trading Post, Freelancer's Guild and Altar left); the inbox's visit-here loop | 4 and the branches (§3.4) | 95 and the reading |
| T4b | **The purchases, the exchanges, the level-up**: `ai_dwelling_visit` 0x527B00 and `ai_refugee_camp_hire` 0x527E10 over T3a's run, `ai_war_machine_factory_visit` 0x524FC0, `ai_hill_fort_visit` 0x527BB0, `ai_black_market_visit` 0x5243F0 over T3f's buy (row 5); `ai_garrison_visit` 0x524370 and `ai_meeting` 0x525DC0 over T3e's exchange (an ally's hero too); `ai_level_up_choice` 0x52BBD0; ADV-STUB-8 lifted `cross-lane` (`default_answer`'s level-up reads the computer's army worth) | 8 (§3.4, §3.5) | 520 |
| T4c | **The fights** (ADR-0030 point 7): ADV-STUB-9 lifted `cross-lane` (`start_battle`: a computer hero's `RetreatFacts`, its side marked for the leave question, BAT-Q65 (b)); the attacker's split `ai_battle_army_split` 0x42DB20 with `ai_army_split_into_free_slots` 0x42DD70 as the hero's splits and merges before the attacking move, against a human side only, as read | 2 and the facts (§3.5) | 300 |
| T4d1a | **AI-QUIRK-1 and the object and skill values' slips** (T4d1 cut in three at the user's choice, 2026-12-04): `quirk.computer.original_ai_slips` registered (`h3-content`'s registry and the packs' profiles: a `shared/` pull request first), its ledger entry, the policy reading it; §5.5 #3 to #6, #17, #18, #20, #72, #73 | 9 slips | — |
| T4d1b | **The artifacts' slips**: §5.5 #40 to #42, #44, #46 to #50, #52, #70 | 11 slips | — |
| T4d1c | **The army, town and start values' slips**: §5.5 #13, #14, #67 to #69, #71 | 6 slips | — |
| T4d2 | **The towns' and the answers' slips**: #16, #19, #22 to #26, #28, #30 to #32, #35, #80, and those T4a to T4c find (T4c: #37's attacker half, the split's 16-bit threshold, CPU-ANS-012) | 13 slips and the new | — |
| T4d3 | **The planning's and the search's slips**: #1, #2, #34, #56, #58, #74 to #76, #78, #79 (the search's in `h3_adventure::search`, `cross-lane`) | 10 slips | — |
| T4e1 | **§5.5 #86** (T4d3's sweep, AI-Q57) blind-read, its fixed side asked, built both ways; **the shipped maps' census of `default_answer`** (AI-STUB-6 narrowed to what it answers) (T4e cut in two at the user's choice, AI-Q58) | 0x525DC0, 0x528D0C | — |
| T4e2 | **Trace T-A to day 7** with its fights (the guards one-sided: the heroes win without losses in both, AI-Q52), the exit and the checkpoint | the harness | — |

### Tasks done

T4a (2026-12-03): the offers' yes or no and the choices' picks (`computer/answer.rs`,
CPU-ANS-001 to -005, `POLICY_VERSION` 9; AI-STUB-6 narrowed to T4b's dialogs); the inbox's
visit-here loop is a meeting through a Subterranean Gate, T4b's (record `E31-log.md` T4a).
T4b (2026-12-03, whole): the visits' purchases (`computer/shop.rs`, CPU-ANS-006 to -009: a
dwelling's and a camp's hire without the trades, AI-STUB-38; the factory; the Hill Fort; the
Black Market with the arrangement after; the map University; the other windows left), the
meeting's and the map garrison's exchanges (`computer/meeting.rs`, CPU-ANS-010; the artifacts
both ways, CPU-ART-014; an ally's hero left, AI-STUB-39), the level-up's own choice
(CPU-SKL-004); ADV-STUB-8 narrowed `cross-lane` (the default's counted army); the meeting loop
gone; `POLICY_VERSION` 10, memory v13 (record `E31-log.md` T4b).
T4c (2026-12-04, whole): a computer side's hero's retreat facts (`computer/battle.rs`,
CPU-ANS-011: its experience, its artifacts' worth with the record's values computed from the
state, a Tavern town) and its leave question in `start_battle` (GAM-BAT-015, ADV-STUB-9 lifted
`cross-lane`); the adventure env answers its agents' handed Ballista turns itself (AI-Q53); the
attacker's split before a battle with a human side as an errand of merges, splits and the
formation before the move (CPU-ANS-012, the walk's armed phase; AI-QUIRK-4's crash fixed, the
siege's merged visitor AI-STUB-40); `POLICY_VERSION` 11, memory v14 (record `E31-log.md` T4c).
T4d1a (2026-12-04): AI-QUIRK-1 registered (`shared/e31-t4d1a`: registry position 80, on in
`faithful`; the faithful core hash moved, the replays' headers) and read by the policy; its
ledger entry; the object, skill and Ballista values' slips blind-confirmed and built both ways
(#3 with E23's slip 12 in the computer's calls, #4, #5, #17, #18, #20, #72, #73; #6 behind
AI-STUB-18); the Fountain's week's luck read `cross-lane` (`AdventureState::fortune`);
`POLICY_VERSION` 12 (record `E31-log.md` T4d1a).
T4d1b (2026-12-04, whole, AI-Q54): the artifacts' 11 slips blind-confirmed and built both ways
(#40 to #42 the list's rows and the mana code's Wisdom, #44 the bolt with the book its artifact
gives, #46 the worn orb, #47 a candidate's own magic, #48 the worn Hourglass's own luck, #49 the
visitor's Legion, #50 the movement's terrain, #52 the 64-bit products, #70 the least valuable
replaced; the user's fixed sides for #42, #46 and #50); `POLICY_VERSION` 13 (record
`E31-log.md` T4d1b).
T4d1c (2026-12-04, whole, AI-Q55): the army, town and start values' slips blind-confirmed and
built both ways (#13 a full spare kept whole, the displaced stack lost, the user's; #67 a town's
single stack in the reserve; #68 its whole values; #69 the caster record's whole counts,
`h3_battle::estimate` `cross-lane`; #71 the scenario's bans out of the artifacts' mean,
`AdventureState::artifact_banned` `cross-lane`); #14 unreachable in the port (every value asked
in the player's own turn); `POLICY_VERSION` 14 (record `E31-log.md` T4d1c).
T4d2 (2026-12-05, whole, AI-Q56): the towns' and the answers' slips blind-confirmed and built
both ways (#19 the growth past the seventh day; #22 the 64-bit score; #23 the Citadel and the
Castle by the growth each adds and #24 the Amplifier by the heroes with Necromancy, the user's;
#25 a lone offer hired; #30 the fifth misc; #32 a skill worth 0 left; #37's attacker half the
threshold whole; #80 the Grail's building out of the demand); #16 unreachable in the port;
#28 and #35 nothing to build (the user's); #26 and #31 with AI-STUB-33 and -34 (#31's site the
visit's University purchase, 0x5256E7); `POLICY_VERSION` 15 (record `E31-log.md` T4d2).
T4d3 (2026-12-05, whole, AI-Q57): the planning's and the search's slips built both ways (#1 the
listed classes claimed; #2 a colleague's offset held at 0 and its claims at 0xFFFF; #34 a boat
priced and bought at a town that makes boats; in `h3_adventure::search`, `cross-lane`: #56
every Whirlpool exit 500 lower, #74 the open list's worst dropped, #75 a new day's points less
the step, #76 the diagonal window the node's points, #78 the searched hero's owner's keys, #79
a castable sea spell; the user's fixed sides of #2, #34, #56, #74); #34, #56 and #58
blind-confirmed; #58 nothing to build (AI-STUB-22, -25); every §5.5 slip to #85 built or
settled; the `strict-fixed` sweep found #86 (colleagues meeting back and forth, reachable
through #1's fixed side: a new slip for T4e or later, the user's); `POLICY_VERSION` 16 (record
`E31-log.md` T4d3).
T4e1 (2026-12-05; T4e cut in two, AI-Q58): #86 blind-confirmed and built both ways (the
meeting and its value compare the sums with the worn artifacts; without AI-QUIRK-1 the heroes'
own skills, the user's; reachable as read, not seen in `faithful`'s games); an exchange's
swap of a hero's last stack (its errand had been dropped, AI-STUB-28: 872 defaulted closes on
the shipped maps); an own mine's Leave Guards closed by the policy (CPU-ANS-013); the shipped
maps' census of `default_answer`: none left, AI-STUB-6 narrowed to the unreached cases;
`POLICY_VERSION` 17 (record `E31-log.md` T4e1).
T4e2 (2026-12-07, whole): trace T-A to day 7 with four one-sided fights (the quick battle's hook
at 0x4AD5EE, the fights' rows, the engine's battles in `h3 ai trace`), equal in every row and
two original runs agreeing; on the way two original rules ported in both profiles: a guard's
attack drops the hero's kept plan (`guard_attack` 0x481900) and the visit's less 1 is lost where
the hero had no points before the visit's gain (CPU-WLK-011; memory v15); T-C still equal; the
census of the defaults again: none left. `POLICY_VERSION` 18 (record `E31-log.md` T4e2).

## Increment 5 (closed 2026-12-10, AI-Q76)

Refined 2026-12-07 (AI-Q60); closed at its checkpoint with the user (AI-Q76) after T5i's sweep.

### Its scope (cut at T1b, AI-Q31; as refined)

**Whole games to a day limit.** Every shipped map with computer players only to 28 days, both
profiles, the five difficulties; the computer seats of the env and of the server; the budget set
at its checkpoint (the draft's point 13); trace T-B with experiment X1; the stubs' list current.
**Exit:** no refusal, fallback outside the stubs, stall or turn past its bound on any shipped map
to day 28 at any difficulty in either profile; the budget held per map size; the env's computer
seats and the server's handed-over colours built (its configured colours the server lane's since
AI-Q64); T-B's and X1's results recorded.

**The user (AI-Q60):** E10's stubs ported first (E10 closed 2026-12-05), so that the sweep checks
the games with them; the server's seats built by the ai lane `cross-lane` (a handed-over colour,
and the colours a game's config gives the computer from the start), the map client's hot seat
(MCL-STUB-5) the map-client lane's by its inbox; the budget per map size at the checkpoint from
the sweep's times, the gated workload its regression guard, an optimisation only where a map is
over; trace T-B whole, with its Grail, after E09 increment 8 (T80 to T82: the Grail's place, the
puzzle, the dig) and AI-STUB-15's port, so the close waits on the town lane; X2 dropped (the port
starts its records empty either way; the reading stays its source). **Agent calls:** the sweep a
committed, resumable release tool, the verify's `original-data` step staying at day 7 with the
five month maps (all 800 games to day 28 take about three hours in release on two CPUs); the env's
and the server's computer the faithful one (the fair one is increment 6's), an env seat for
evaluation only, never training (decision 3).

**The ground** (2026-12-07): the sweep plays every map to day 7 and five to day 28 (800 games, no
refusal, stall or default; about 40 minutes a profile); Myth and Legend (XL, eight computers,
Impossible) 268 ms a computer turn on days 1 to 7 and 293 ms to day 28 in release, the 36 × 36
workload about 10 ms. The env plays every seat from outside (the neutral seat too); the server
makes every seat a connection's and ends a handed-over colour's turns (`computer_plays`). Each
task as increment 4's (its `CPU-` ids, tests, coverage at 100 %, gaps as `AI-STUB`s, values in
`X87`, every command a validated one of the human's).

| Task | Content | Reads (≈ bytes) |
|---|---|---|
| T5a | **The scenario's conditions in the values** (AI-STUB-9, -16, -18, -31): `victory_condition_applies` 0x5F15A0; the fight estimate's halved factor and its two 5 000 000s, the victory artifact, the dwellings to flag, the capture town's loss, the town value's Grail, artifact and capture kinds, the mines' share (§5.5 #6 both ways), the monster target, the Citadel's, Castle's and hall's 5 000 000; the teams' reads the stubs name (an ally's dwelling, town and hero); whether the policy reads the computer's kind (P +0x34, E10 design §41) | about 1 000 in ten sites |
| T5b | **The victory town hold** (AI-STUB-33, `ai_victory_town_hold` 0x525200, §5.5 #26 both ways) and **F4's stand-up** (`Walk::stretch`'s `up_off` workaround and its part of AI-STUB-24 gone, the inbox); both move the games (the workload, the reports) | 464 |
| T5c | **The host and the env's seats**: one host type in `h3_sim::computer` (each computer player's memory, stream and battle seat; `play` on it); `AdventureEnv`'s computer seats (its setup names them, `human` false; `step` and `reset` play them until an outside seat is to move; their commands journaled); the map-client lane's (MCL-STUB-5) and the client lane's inbox notes. The C ABI and `h3env` moved to E13's increment 1 (AI-Q62: the adventure env has neither yet) | — |
| T5d1 | **The server's handed-over colours** (`cross-lane`, AI-Q60; cut at its start, AI-Q63): a handed-over colour played by the server's computer player instead of its turns ended, each command journaled as the colour's player's; its battle sides the offer's computer's; each computer player's memory journaled and taken at a restore (ADR-0030 point 5) | — |
| T5d2 | **Moved to the server lane** (AI-Q64; its inbox, with the design points found at its start): the server's configured computer colours (no seat; the game starts when the human seats are held), marked in the offer and the lobby (`PROTOCOL_VERSION`). T5d1's `Mind`s play them as a handed-over colour | — |
| T5e1 | **The sweep's tool** (AI-Q64: the tool and its first full run apart): `h3 ai sweep`, a committed, resumable release tool over the shipped maps, difficulties and profiles to a day limit, one result file per game, counting refusals, stalls, turns past the bound, the decisions left to the default (by kind), the dropped errands (`h3_game::computer::Census`) and the times per computer turn (mean and worst per map); a game that hangs or panics recorded, the others going on; its summary | — |
| T5e2 | **The sweep's first full run** (every shipped map, the five difficulties, both profiles, to day 28; about three hours a profile on two CPUs), the findings listed; T5f… cut from them | — |
| T5f1 | **The endless battle** (T5e2's finding 1: a Psychic Elemental's halved damage against regenerating Wights that Defend every turn, faithful, Island King Allied, Normal, day 25): a test from its setup; whether the original ends it (a round guard in its battle loop, the computer's retreat, the neutral side's choice in `h3-battle-ai`, compared with VCMI); the fix in its owner's code (the battle lane's by its inbox, or `cross-lane` with consent); and the sweep's own battle bound (a battle past it recorded as a problem, the game ended, the run going on) | the battle loop's guard, if any |
| T5f2 | **The longest turn** (T5e2's 503, after T5f1 377: Merchant Princes Allied, faithful, Expert; the next 373): which day and player, what the commands repeat; a fix if it is a loop inside its bound | — |
| T5f3 | **The stretch into the fog** (done: not the fog but the search's prices; T5g's sweep's one refusal: Island King, faithful, Expert, day 25: a stretch the search priced on fogged tiles at 100 a step, one of them Cursed Ground on dearer terrain, refused by the engine): what the original's step does when a node costs more than priced, a test, the fix in the walk | `ai_hero_step` 0x42FC50's step test |
| T5g | **The Grail** (AI-STUB-15; after E09's T80 to T82; whole, one pull request, AI-Q68): `player_puzzle_target` 0x4BAE50 over `puzzle_map_compute` 0x52C9B0 and `puzzle_target_pick` 0x52CF10 (not read yet), the player's target at the turn start and its refresh after an Obelisk visit and a dig, the candidates' Grail step (0x42F35A to 0x42F54E), the walk's dig (0x42FF14 to 0x42FFFC) | about 3 600 |
| T5h | **Trace T-B** (T-A's map, a Grail, Expert, days 1 to 4) with **X1** (the C runtime's seed after `player_puzzle_target` returns on days 2 to 4) | the harness |
| T5i | **The close**: the sweep again on the final code, the times by map size, the budget set at the checkpoint (ADR-0030 point 13 amended, `shared/`), the stubs' list current, the exit's audit | — |

Order: T5a to T5f now (T5d2 the server lane's); T5g and T5h once E09's T82 merges; T5i last.

### Tasks done

T5a (2026-12-07, whole, AI-Q61): the scenario's conditions and the teams in the values
(`computer/conditions.rs`, CPU-SIM-013: `victory_condition_applies`, the goals' and the losses'
5 000 000s in the fight estimate, the artifact, the build, the dwelling, the capture, the town,
the monster and the mine, the goal's hero at half its factor; an ally's dwelling, town and hero);
§5.5 #6 built both ways (without AI-QUIRK-1 a Lighthouse gets the mines' share); the computer's
kind never read by the policy, its draw and movement bonus in the adventure lane's inbox;
AI-STUB-9, -16, -18, -31 lifted; `POLICY_VERSION` 19 (record `E31-log.md` T5a).

T5b (2026-12-08, whole): the victory town's hold (`computer/visit/hold.rs`, CPU-TWN-024:
`ai_victory_town_hold` 0x525200 read again whole, its test at the visit's start where the points
overlay is, the points 0, the recruits' exchange and formation, `garrison_merge` 0x44B820 as the
human's moves, `army_reset` as the human's dismissals with AI-QUIRK-1: §5.5 #26 both ways) and
F4's stand-up (`Walk::stretch`'s `up_off` workaround gone: a flight's stretch ends up off a closed
top as the engine now stands the hero); AI-STUB-33 lifted; `POLICY_VERSION` 20, `Memory` v16
(record `E31-log.md` T5b).

T5c (2026-12-08, AI-Q62: Rust only, the C ABI and `h3env` to E13's increment 1; the neutral seat
nameable): `h3_sim::computer::Host` (each hosted player's memory and seat stream, its battle sides
by `h3_battle_ai::choose`, the neutral seat by the same as the system actor; `next`, `battle`,
`restarted`), `play` on it with the same games; `AdventureEnv::with_computers` (its players
`human` false, the game built again; `step`, `reset` and `reset_journaled` play them until an
outside seat is to move, their commands the step's events and journal; `to_move` never names them,
their step `StepError::Hosted`; a refusal or a stall `StepError::Computer` and `fault`, the episode
over); the map-client (MCL-STUB-5) and client lanes told (record `E31-log.md` T5c).

T5d1 (2026-12-08, AI-Q63: T5d cut in two, the offer's computer for a computer colour's battles;
`cross-lane` in `h3-protocol` and `h3-server`): a game of connections' handed-over colour played
by the original's computer player (`GameSession::computer` takes the host's secret seed, each
colour's seat stream under it; `drive`'s steps 1 and 4 ask `choose` first, the system's answer or
turn's end only when it has none or the engine refuses it), each command journaled as the
colour's player's (`GameEntry::Command`) and the same as `h3_sim::computer::Host`'s on the same
state; each memory asked journaled at the end of every `drive` (`GameEntry::Memory`, the canonical
encoding; the whole game's journal a hex line, format 2 still: additive), a restore taking the
last (another encoding version a fresh memory, so a policy's new version voids no game); no
version moved (record `E31-log.md` T5d1).

T5e1 (2026-12-08, AI-Q64: T5d2 to the server lane, T5e cut in two): the census of the stubs'
fallbacks (`h3_game::computer::Census`: `AI-STUB-6`'s defaults, `AI-STUB-28`'s drops; never a
choice's input, no version moved) and `h3 ai sweep` (resumable, one result file per game, the
refusals, stalls, turns past the bound, defaults by kind, drops and turn times; the summary by map
and map size; its games `play`'s) (record `E31-log.md` T5e1).

T5e2 (2026-12-08, AI-Q65: both profiles in one session once a profile took 40 minutes, not three
hours): 1 600 games, every shipped map, difficulty and profile to day 28; no refusal, stall, turn
past its bound, default or drop; one hung game, an endless battle (faithful, Island King Allied,
Normal); the times per map size (means 10, 31, 52 and 93 ms, the worst 611 ms; 41 maps over the
interim 50 ms); T5f1 and T5f2 cut from them (record `E31-log.md` T5e2).

T5f1 (2026-12-09, AI-Q66: the round-30 rule for every battle with no human side, built
`cross-lane`; the sweep every colour a computer): a hidden battle past its 30th round ended by the
simulation (`h3-battle`'s `hidden.rs`, BAT-END-004: `battle_sim_finish_stacks` 0x476200 and
`sim_battle_finish` 0x427210 read whole; `BattleState::hide`, `HIDDEN_ROUNDS`), a battle on the map
with no human side hidden (`h3-game`, GAM-BAT-016); the sweep's `--battle-rounds` (`endless`),
its count of the simulated ends, its colours all computers (`sweep::computers`); no version moved
(record `E31-log.md` T5f1).

T5f2 (2026-12-09, AI-Q67): the sweep's longest turns read (a throwaway dump of a turn's frame
commands, never committed): 377 (faithful, Merchant Princes Allied, Expert) §5.5 #86, kept in
faithful; 373 (strict-fixed, Back For Revenge, Impossible) a new slip, §5.5 #87 (an exchange's
value counts a shed stack taken back, so a colleague is met again while the points last;
blind-confirmed), built behind AI-QUIRK-1 (without it the value nets the shed, `Plan::shed_loss`,
CPU-ARM-004; that turn 114 now); `POLICY_VERSION` 21 (record `E31-log.md` T5f2).

T5g (2026-12-09, AI-Q68, AI-Q69): the Grail (AI-STUB-15 lifted): `puzzle_map_compute` 0x52C9B0
and `puzzle_target_pick` 0x52CF10 read whole (the pick infers where the view lies from the
explored tiles in sight), ported in `computer/grail.rs` on the engine's puzzle (CPU-STA-009: the
target at the turn start, refreshed after a first Obelisk visit and a dig), the candidates' Grail
step (CPU-PLN-009), the walk's dig (CPU-WLK-012) and the Obelisk's value (CPU-OBJ-013, AI-STUB-20
narrowed); a new slip §5.5 #88 (the pick's skipped rows and one-short bounds; blind-confirmed),
built behind AI-QUIRK-1; a cell's class stands as a type or a scenery (AI-STUB-41);
`POLICY_VERSION` 22, memory encoding v17; its sweep at Expert and Impossible one refusal, T5f3
cut (record `E31-log.md` T5g).

T5f3 (2026-12-09, AI-Q70): T5g's refusal was not the fog: a winged hero's flight the search
priced by its own diagonal window and without the drop to 0 (ADV-MOV-005, -006), which the
engine, as the original's `hero_move_step` 0x4805E0, prices live (Cursed Ground took the rest).
The walk's stretch priced as the engine moves it, from the original's points, by a public query
built `cross-lane` (`h3_adventure::AdventureState::move_points`); a step not paid ends the walk
with the points 0, the last-step test at each node on the live points (CPU-WLK-003); the
original's flyer left over a tile it crosses joins `AI-STUB-24`; `POLICY_VERSION` 23; its sweep
at Expert and Impossible clean (record `E31-log.md` T5f3).

T5h (2026-12-10, AI-Q71 to AI-Q74): trace T-B (T-A's map at Expert with a Grail and two
Obelisks) equal on every row of days 1 to 7, the Grail's whole course (the target, the dig, the
building) among them; X1 confirmed, recorded and not reproduced (AI-Q71). Built on the way: the
town visit's Grail build (CPU-TWN-025, AI-STUB-32 lifted), the planning with its hero lifted off
its tile (`AI-STUB-42`), the computer's movement bonus and kind `cross-lane` (ADV-MOV-014,
GAM-SET-005; AI-QUIRK-6 the colours 0 to 5, a fix-optional flag), the puzzle pieces' masks
harvested `cross-lane` for the computer's grid (TWN-HBL-002, CPU-STA-009); `POLICY_VERSION` 24,
memory v18 (record `E31-log.md` T5h).

T5i (2026-12-10, whole, AI-Q75; the checkpoint AI-Q76): the sweep again on `master`'s final code
(b544cd8, every colour a computer): 1 600 games, every shipped map, difficulty and profile to day
28, alone on two CPUs in 83 minutes; no refusal, stall, turn past its bound, battle past its bound
or ended by the simulation, defaulted decision or dropped errand. The mean computer turn S 12,
M 37, L 57, XL 98 ms; the slowest game's mean 37, 138, 179 and 256 ms, the worst turn 831 ms.
The budget set (ADR-0030 point 13 amended): each game's mean at most 50, 160, 200 and 300 ms by
size, no turn over 1 s; held. The stubs' list current (24 open: AI-STUB-10's place, nine reasons,
five epics; -19, -22, -34 and -40 ready to port, increment 6's first tasks); the exit met;
increment 5 closed (record `E31-log.md` T5i).

## Increment 6 (closed 2026-12-16, AI-Q93)

Refined 2026-12-10 (AI-Q77); closed at its checkpoint with the user (AI-Q93) after T6g's sweeps.


**The fair variant** (cut at T1b, AI-Q31; AI-Q76). First the four stubs whose conditions other
lanes' work now meets (AI-STUB-40, -19, -34, -22), with the inbox's AI-STUB-36 (TWN-ROW-006, E09
T89a); then the player's world (ADR-0030 point 14, `docs/adr/0030-original-computer-player.md`: a
copy of the game with everything the player may not know replaced, `docs/06-security.md`; survey
§5.2's hidden reads its checklist (46 since T6e4b1); its design `E31-design.md` §5, AI-Q82) and
`choose_fair`, the hidden reads replaced one by one. **Exit:** on random states, two games with
one projection give the same command; increment 5's games (the sweep) pass with the
fair variant; the budget per map size held (ADR-0030 point 13).

**The user (AI-Q77):** the stubs first, then the world's design and its checkpoint (who builds
which part: the adventure and town lanes' inboxes, as point 14 says, or the ai lane
`cross-lane`), then the world, `choose_fair` and the close; one task a session. **At T6d
(AI-Q82):** the ai lane builds the world `cross-lane`, each part then its lane's; plain guesses
first; the towns up to the highest seen id; T6e in four tasks (T6e4 in two, AI-Q86; T6e4b in
two, AI-Q87). **At T6e4b2 (AI-Q88):** the Grail where the puzzle does not single out a placement
on a fit whose view shows nothing the player knows; dug only where the player is shown it as its
own. **At T6f (AI-Q89):** T6f cut in two: T6f1 `choose_fair` and its property, T6f2 every host's
choice (the ai lane's and the server's, `cross-lane`). **At T6f2 (AI-Q90):** whole; one variant a
host, its battle and neutral seats too; the server's by the offer's `Computer` (`Fair` the fair
variant, `AllSeeing` the faithful), no wire change.

| Task | Content |
|---|---|
| T6a | AI-STUB-40 and AI-STUB-36: the attacker's split reads a siege's visitor after the garrison's merge (`AdventureState::merged_visitor`, TWN-SIE-002); the visit's two heroes' artifact exchange above Easy where the engine admits it (TWN-ROW-006, CPU-TWN-026) |
| T6b | AI-STUB-19 and AI-STUB-34: the buildings a hero visits once valued at the visit (`towns.rs::visit_of`, the switch 0x52B355) and bought (0x5256E7; §5.5 #31's slip both ways); the upgrades of the hero's stacks (0x52555C to 0x5256A2, `TownCommand::Upgrade`) |
| T6c1 | AI-STUB-22's search (AI-Q78: T6c cut by layer): the Castle Gate from mode 3 and mode 4's Town Portal in `h3_adventure::search` (`cross-lane`), the callers' asks defaulting to none; the search's tests, its bench and the hash of every search of the workload unchanged |
| T6c2a | The Castle Gate end to end (AI-Q79: T6c2 cut by feature): the computer's answers (each town's gate, the purse; the threat fold's built gates), the walk's node (0x4303C3: the missing gates bought, `TownCommand::CastleGate`), §5.5 #58's fixed side, the policy's version, the bench and the sweep |
| T6c2b | AI-STUB-22 lifted: Town Portal (the jumps' answer, the walk's first node 0x4304DD), after a question on the engine's cast against the original computer's walk (its points minimum, its nearest town across levels, its learning) |
| T6d | The world's design: each of §5.2's reads checked against the projection and given its replacement (the projection's fact, a plain guess, or nothing); what the player sees keeps its ids and indices; the world's seed from what the player may know; who builds which part; ADR-0030 point 14 amended if its shape moves; the checkpoint |
| T6e1 | The world's adventure map (AI-Q82: the ai lane `cross-lane`): the fog (the deep fog `HIDDEN`), the objects numbered anew with their per-object state, the towns' slots up to the highest seen id, the heroes' places, armies and boats (`E31-design.md` §5's rows 1 to 3, 5 to 8, 20, 21, 23, 40, 11's army); the adventure lane told |
| T6e2 | The objects' contents and guards, plain guesses (rows 9, 10, 12 to 16, 22, 32 to 37, 41 to 45; AI-Q84: whole, the game's inputs passed by the caller, row 27 to T6e4) |
| T6e3 | The towns' part (rows 17, 18, 24, 29, 38): the `built` set made to give the public values, the garrisons at the viewer's level; the town lane told |
| T6e4a | The game's part, the assembly (AI-Q86: T6e4 cut in two): `GameState::world` from the three parts, the adventure part's `WorldShown` and the town store's `TownShown` from the game's own observation (the heroes' types and shown armies, the garrisons' and towns' levels, the open window, each town's view level), the game's own fields replaced (the streams and seeds, another's treasury empty, another's decisions and every rest none, the viewer's decisions' objects renumbered and its battle as its side knows it, the hero store up to the highest id kept with another's heroes their type's start and the viewer's tavern heroes as their view, the pool, the calendar); the three properties (rows 11's and 28's details, 25, 39) |
| T6e4b2 | The Grail (AI-Q87; rows 4, 19: the puzzle's placement, the presence, the finder) with the properties' pairs over it, then the cost of the whole world measured on `computer-turns-towns-36` |
| T6f1 | `choose_fair`: the port on the world with the human's fog, the world built only for the player that plays; the property (two games with one projection, one command; every fair command applied) |
| T6f2 | The hosts' choice of variant (AI-Q89: one `cross-lane` session): `h3_sim::computer::Host` (the fair battle seat `h3_battle_ai::choose_fair`), the env, `h3 ai sweep` and `computer`, the server's |
| T6g | The close: the sweep with the fair variant, the budget per size, the exit's audit, the checkpoint |

### Tasks done

- **T6a** (2026-12-10): AI-STUB-40 and AI-STUB-36 lifted: `computer::battle::defending` reads
  `merged_visitor` (CPU-ANS-012); the visit's stages `Given` and `Returned` before the machines,
  `equip::exchanged` with the garrison hero copied from its town (CPU-TWN-026); `POLICY_VERSION`
  25, memory v19 (`E31-log.md` T6a).
- **T6b** (2026-12-11, whole, the user's choice): AI-STUB-19 and AI-STUB-34 lifted: the visit
  value's building a hero visits once behind its mark (`towns::once_worth`, CPU-TWN-004), the
  visit's upgrades (CPU-TWN-027) and its purchase of that building or the University for its worth
  (CPU-TWN-028; §5.5 #31 both ways); `POLICY_VERSION` 26, memory v20 (`E31-log.md` T6b).
- **T6c1** (2026-12-11, AI-Q78: T6c cut by layer): the search's town travel, `cross-lane`:
  `pathfinder_castle_gate` 0x56A850 from mode 3 (CPU-PTH-008) and `pathfinder_town_portal`
  0x56B050 in mode 4 (CPU-PTH-009) ported in `h3_adventure::search::gate`, by the caller's new
  asks (`SearchAsks::castle_gate`, `gate_purse`, `SearchJumps::portal`), which the computer does
  not give yet; every search of the workload unchanged (`E31-log.md` T6c1).
- **T6c2a** (2026-12-14, AI-Q79: T6c2 cut by feature): the Castle Gate end to end: the searches'
  answers (CPU-PLN-010: each town's gate built, buyable by the policy's buy test or closed, an
  ally's never buyable; the purse; the threat fold's built gates), the walk's purchases and jump
  (CPU-WLK-013, TWN-CGT-002; §5.5 #58's fixed side the engine's free jump), `POLICY_VERSION` 28;
  AI-STUB-22 narrowed to Town Portal; #1656 (`E31-log.md` T6c2a).
- **T6c2b** (2026-12-14, AI-Q80: the engine's cast now, the computer's form to the town lane's
  inbox): Town Portal end to end on the human's cast (CPU-PLN-011: the answer, narrowed where
  that cast always refuses or sends the jump elsewhere, AI-STUB-43; CPU-WLK-014: the walk's first
  node, a walk short of points waiting a day); AI-STUB-22 lifted; survey §3.6 rules row 9, §5.2
  row 30; with the inbox's war machine (AI-Q81: §5.5 #89 fixed, the original losing it);
  `POLICY_VERSION` 29 (`E31-log.md` T6c2b).
- **T6d** (2026-12-15, whole, AI-Q82): the world's design (`E31-design.md` §5): the 30 reads
  checked against the projection and the port's read sites, 10 more found (survey §5.2 rows 31 to
  40), each given its replacement; `GameState::world` in one part per context, `choose_fair` the
  port on it with the human's fog (AI-Q41); the projection's ids kept, the `TownId`s up to the
  highest seen, the objects numbered anew; three properties; the ai lane builds it `cross-lane`,
  plain guesses first; T6e cut in four; ADR-0030 point 14 amended (#1669) (`E31-log.md` T6d).
- **T6e1** (2026-12-15, whole, AI-Q83): the adventure map's world, `cross-lane` in `h3-adventure`
  (`AdventureState::world`, `state/world.rs`): the fog, the seen objects numbered anew with their
  tables (their contents the game's until T6e2), the towns' slots, the heroes with another's army
  guessed from its type, the boats, the explored layers, the viewer's flags and knowledge;
  `StaticMap::new`'s lists split from its draws; the three properties on the part's pairs
  (`E31-log.md` T6e1).
- **T6e2** (2026-12-15, whole, AI-Q84): the objects' contents and guards, `cross-lane` in
  `h3-adventure` (`state/world/contents.rs`; the merchants' block in the town lane's
  `town/merchants.rs`): every hidden part of a seen object and every per-object block its
  observation's fact or a plain guess; `WorldShown` carries what the game shows beside the map (a
  map garrison's level, an open window), the caller's; survey §5.2 rows 41 to 45 new; row 27 to
  T6e4 (`E31-log.md` T6e2).
- **T6e3** (2026-12-15, whole, AI-Q85): the towns' part, `cross-lane` in `h3-towns`
  (`Towns::world`, `TownShown`, `world.rs`) and `h3-adventure` (the towns' arms of `state/world.rs`
  and `world/contents.rs`, the merchants' block's sea points): a town shown its buildings as its
  view shows it, every other its faction's standard set with the chains of the facts shown (fort,
  Capitol, hall, Grail, Silo), placeholders below the highest shown; another's garrison its upper
  bar at the viewer's level, no other player's garrison hero, formation loose, a boat spot its
  owner's team's, the sea points the viewer's own; rows 17, 18, 24, 29, 38 built (`E31-log.md`
  T6e3).
- **T6e4a** (2026-12-15, AI-Q86: T6e4 cut in two, `cross-lane`): `GameState::world` in `h3-game`'s
  `state/world.rs`, the parts given what the game's observation shows (`WorldShown::army` new:
  an ally's and a meeting's armies kept); the game's fields replaced (the streams, the treasuries,
  the decisions, the hero store to the highest id kept, `HeroPool::world`, the calendar); the
  properties on the game's pairs and on five played fixture maps; #1693 (`E31-log.md` T6e4a).
- **T6e4b1** (2026-12-15, AI-Q87: T6e4b cut in two, `cross-lane`): every other player's heroes'
  points their world's day maximum (row 31); another computer's kind its seat's start (row 46,
  new); the viewer's open question's facts kept at its object (row 27, `WorldShown::offer`), the
  question's guards told by the object's kind; property 1's row-27 gap closed #1698 (`E31-log.md`
  T6e4b1).
- **T6e4b2** (2026-12-15, AI-Q88: whole, `cross-lane`): the Grail (rows 4, 19): its place where the
  viewer's puzzle lays the view (one placement: its first tile; several: the first whose view shows
  nothing known, else the first), buried but where the viewer is shown it as its own, the finder
  the viewer's alone; the world's static map counts the Obelisks it does not keep; the world's
  cost measured (`h3 ai computer --worlds`); #1701 (`E31-log.md` T6e4b2).
- **T6f1** (2026-12-15, AI-Q89: T6f cut in two): `choose_fair` (CPU-TRN-007), the port on the
  player's world with the human's fog (the planner's `fog`), the world built only when the port
  would play, its seed from a copy of the stream; the property on a fixture's turns, the five
  played maps and random towns, every fair command applied (`E31-log.md` T6f1).
- **T6f2** (2026-12-16, AI-Q90: whole, `cross-lane` with the server lane): every host's choice,
  `h3_game::computer::Variant` (faithful or fair, `Variant::choose`): `h3_sim::computer::Host`
  (one variant a host, its battle and neutral seats by `fight`), `play`, the env's seats, `h3 ai
  computer` and `sweep` (`--variant`, one variant a results folder), the server's handed-over
  colours in the offer's `Computer`'s variant (`GameSession::computer`) (`E31-log.md` T6f2).
- **T6g** (2026-12-16, AI-Q91: whole, `cross-lane` with the adventure lane; AI-Q92, AI-Q93): the
  close. The world's cost cut (the sight's planes once a world, a footprint's window a row at a
  time; an XL world 3.30 → 1.39 ms, no world changed); the first fair sweep's world bugs fixed (a
  map garrison named by the game's index, `in_game`; a kept gate's pair the game's or none); the
  faithful's free Castle Gate ping-pong without AI-QUIRK-1 fixed (`POLICY_VERSION` 31, memory
  v21); AI-STUB-45 (a landing on an event's tile); both variants swept (1 600 games each, every
  shipped map, both profiles, five difficulties, to day 28): the fair one with AI-STUB-45's
  landing alone, the faithful one without a problem; the budget per map size held (Good to Go at
  S's 50 ms, watched); the exit's audit (`E31-log.md` T6g).

## Increment 7 (closed 2026-12-23)

Cut at T1b (AI-Q31), refined 2026-12-21 (AI-Q94); closed with the epic at T7f, the user's word of
2026-12-23. T7f6 (AI-Q104, the map's AI tactic) was built beside the closure and is part of it.

**The measurement and the closure** (after E10's increment 1; E10 done 2026-12-05): fair against
faithful head to head on 1v1 small maps (as E26), the turn's cost, the callers' defaults switched to
the fair one by their lanes; the closure. **Carried from increment 6** (AI-Q92, AI-Q93): AI-STUB-45
(the world marks the coast tiles a landing refuses), AI-STUB-44's market guess (closed at T7d1) and
the other guesses that change the play (`E31-design.md` §5) measured head to head, Good to Go's
turns at S's budget (strict-fixed, Impossible: 49 to 51 ms) watched, the host's cache of the world's
static part if a game goes over. **Exit:** the head to head run and recorded (the fair variant's
score against the faithful one with its interval, by profile, difficulty and map set); both variants
within ADR-0030 point 13's budget; every carried item built or settled; the callers' defaults in
their lanes' inboxes; the epic closed with the user.

**The user (AI-Q94):** the cut below, one task a session or two small ones; this session the
refinement and T7a. **The head to head:** S maps for two players, the original's generator's
(`h3-rmg`, `faithful`, as many as the measure needs) for the bulk and the six shipped ones (A Warm
and Familiar Place, Dungeon Keeper, Fort Noxis, Key to Victory, Knee Deep in the Dead, Twins)
reported apart, each map played twice with the colours swapped; both profiles and the five
difficulties spread evenly over the games, both players under the game's; a battle's unowned side
(a wandering monster's, a bank's guards) played by the variant of the hero it fights, so that
each variant meets the neutrals as in its own games; a game not over by the day limit (set from
a pilot) a draw, half a point each.

| Task | Content |
|---|---|
| T7a | AI-STUB-45 lifted: the player's world keeps the landing an event refuses on a coast tile its team explored (ADV-SEA-003, the path's fact), as an event that fires for nobody and gives nothing (`cross-lane`, `h3_adventure`'s `state/world.rs`; the adventure lane told) |
| T7b1 | The host with a variant per seat (AI-Q95): ADR-0030 point 14 amended in a `shared/` pull request (the neutral side by the variant of the hero it fights; no memory passes between variants), `h3_sim::computer::Host::seated`; tests |
| T7b2 | The head-to-head harness: `h3 ai duel` (or a sweep mode) on the 1v1 maps above (the generated ones made in-process), each game to its end (E10's verdict) or the day limit, resumable as the sweep, its summary the score with its interval by profile, difficulty and map set, both variants' turn times; tests |
| T7c | **Done** (2026-12-22). The measurement: a pilot for the day limit and the number of generated maps, the full run, both variants' turn costs against point 13 (Good to Go watched, the host's cache only if a game is over); the checkpoint on the gap. Done: T7c1, the fair variant's faults read from its lost games; T7c2 and T7c3, three guesses of its world changed; T7c4, the audit; T7c5, T7c7 and T7c8, the scores (policy 33, 40, 41); T7c6 and T7c9, the turns' cost cut |
| T7d | The guesses: AI-STUB-44's market window (opened before the fair variant decides, or the guess kept and the stub closed, by a measure of fair against fair) and the guesses T7c's games single out; cut at T7c's checkpoint. Built so far, before the full run, as T7d1 to T7d8: AI-STUB-44, -37, -42 and -38; the hero fight factors (AI-STUB-8), the defender's split and the quick battle (AI-Q96); AI-STUB-27; the merge. The guesses T7c's games singled out were built with T7c (T7c2, T7c3). Added on the way: T7d12, the fair player pays for what the engine gives its seat (AI-Q101); T7d13, a gate closed to a hero that came back through it (AI-Q102) |
| T7e | The callers' defaults switched to the fair variant by their lanes (the server's offer, the shell, the env's seats; the ai lane's own `h3 ai` defaults), each lane's inbox told. The ai lane's part is built (AI-Q100) |
| T7f | The closure: the exit's audit, the archive, the README and BACKLOG (`shared/`), ADR-0030's last amendments, the checkpoint |

### Tasks done

- **T7a** (2026-12-21, AI-Q94): AI-STUB-45 lifted: `h3_adventure`'s world (`state/world.rs`,
  `landing_mark`) keeps an event on a coast tile the viewer's team explored as an event on those
  tiles that fires for nobody, gives nothing and has no guards (the landing refused there as in
  the game, ADV-SEA-003; nothing else of an event kept); `POLICY_VERSION` 32 (CPU-TRN-007); the
  three properties on a coast with events (`a_world_keeps_the_landings_its_viewers_explored_coast_refuses`).
  `E31-log.md` T7a.
- **T7b1** (2026-12-21, AI-Q95): ADR-0030 point 14 amended (`shared/` #1740): a host plays each
  seat in its own variant for its life, a battle's unowned side by its foe's (the hosted player
  owning the other side; else the neutral seat's own). `h3_sim::computer::Host::seated` (a
  variant each seat), `Host::variant_of`; `Host::new` and `every` give every seat one, as before;
  no choice, hash or version moved. `E31-log.md` T7b1.
- **T7b2** (2026-12-21): `h3 ai duel` (`crates/h3-cli/src/ai/duel.rs`), the head to head on
  generated S maps and the six shipped ones, resumable, its summary by set, profile and
  difficulty; the sweep's resumable runner shared (`ai/games.rs`). A trial run of 320 games: the
  fair variant 0.242 ± 0.046 on 99 generated maps, 0.217 ± 0.047 on the shipped ones (no win in
  120 games): T7c's to confirm and explain. `E31-log.md` T7b2.
- **T7c** (2026-12-22, AI-Q99, AI-Q100): the measurement, in nine parts.
  - **T7c1** (2026-12-22): the fair variant's lost games read, four faults fixed (CPU-TRN-007): it
    came back to what its own visits had emptied, never explored, never took a gate or monolith
    whose exit it had not seen, and stood still without a town. Generated maps 0.242 ± 0.046 to
    0.369 ± 0.056, shipped 0.217 ± 0.047 to 0.354 ± 0.060; the rest is lost fights. The duel's
    summary shows beside the score its mean with a draw lost by a player already out. `E31-log.md`
    T7c1.
  - **T7c2** (2026-12-22, `cross-lane`): the gap left on generated maps was one guess of the
    player's world, a count known by its word taken at the word's least: now its middle, and a
    week's growth for a garrison known by its creatures (CPU-TRN-007). On fresh generated maps 0.500
    ± 0.057, parity; shipped 0.388 ± 0.060 (the merged batch included). `E31-log.md` T7c2.
  - **T7c3** (2026-12-22, `cross-lane`): a map garrison nobody owns stands manned in the player's
    world where the game shows nothing of it: Fort Noxis 0.225 to 0.450, the six shipped maps 0.442
    ± 0.028 on four seeds a setting; the rest is mostly the price of the fog, left alone. The fair
    player's refused dig: AI-Q98, fixed at T7f3. `E31-log.md` T7c3.
  - **T7c4** (2026-12-22): the audit found no leak of a hidden fact into the fair player's play, and
    an even harness; one test kept. `E31-log.md` T7c4.
  - **T7c5** (2026-12-22): policy 33 measured: 0.500 ± 0.057 on fresh generated maps, 0.417 ± 0.057 on
    the six shipped ones; its turns over the budget in 20 of 1 600 games. `E31-log.md` T7c5.
  - **T7c6** (2026-12-22, `cross-lane`): the fair player's turns two to four times faster, no choice
    changed: the world asks only what it keeps, a planning weighs each fight once and searches a
    colleague's claims in a box. The nine worst maps: 23 of 36 games over the budget, now none.
    `E31-log.md` T7c6.
  - **T7c7** (2026-12-22): policy 40 measured: **0.539 ± 0.039** on 200 generated maps, parity or a
    little above, **0.412 ± 0.053** on the shipped ones. `E31-log.md` T7c7.
  - **T7c8** (2026-12-22): policy 41 measured: **0.541 ± 0.038** on 200 generated maps, **0.412 ± 0.049** on
    the shipped ones. `E31-log.md` T7c8.
  - **T7c9** (2026-12-22, `cross-lane`): the last single turns over one second cut to 0.4 and 0.6 s, no
    choice changed: the world's Grail scan stops early, the threat searches read a box first.
    Both variants inside the budget in all 3200 games over the shipped maps.
    `E31-log.md` T7c9.
- **T7d1** (2026-12-22, `cross-lane`): AI-STUB-44 closed: the fair variant opens the merchants'
  window before it buys (CPU-TWN-029), values a stock it never saw at its mean and one it saw at
  what was left (CPU-OBJ-017); built on fidelity, no gain in strength shown. `E31-log.md` T7d1.
- **T7d2** (2026-12-22): AI-STUB-37 narrowed: after a gain the policy builds the combinations it
  completes and arranges the hero where the original does (CPU-ART-015), found by comparing the
  hero's artifacts before and after. `E31-log.md` T7d2.
- **T7d3** (2026-12-22, `cross-lane`): AI-STUB-42 narrowed to a lost hero's successor (the selected
  hero on or off its tile, CPU-WLK-015) and AI-STUB-38 to a guarded dwelling, a run's later
  purchases and the fair variant's (a map purchase's merges, trades and displaced stack before the
  visit, CPU-ARM-010). `E31-log.md` T7d3.
- **T7d4** (2026-12-22, `cross-lane`, AI-Q96): AI-STUB-8 lifted: each hero's own factor in the fight
  estimate, the class's aggression (`[class_aggression]` in the packs) times two draws
  (CPU-SIM-014). `E31-log.md` T7d4.
- **T7d5** (2026-12-22, `cross-lane`, AI-Q96): a computer's defending hero with the better Tactics
  enters a human's attack with its army merged and split, and keeps it so (CPU-ANS-012, survey §3.6
  row 8). `E31-log.md` T7d5.
- **T7d6** (2026-12-22, `cross-lane`, AI-Q96): the quick battle: in `faithful` a battle with no
  human side is decided at its start by the simulation (GAM-BAT-018, AI-QUIRK-7, survey §3.6 row 1);
  the winner takes the spoils (AI-Q97). `E31-log.md` T7d6 (its fix after the merge there too).
- **T7d7** (2026-12-22): AI-STUB-27 lifted: the env's town map test in scripts, one a feature, and
  one random game, resting on no rare seed (tests only). `E31-log.md` T7d7.
- **T7d8** (2026-12-22, `cross-lane`): the batch merged: `POLICY_VERSION` 39, `Memory` v23, the
  adventure ruleset part v38, the replays' and bot reports' hashes. `E31-log.md` T7d8.
- **T7d12** (2026-12-22, AI-Q101): the fair player pays its Dimension Door on its own account of the
  hero's points, casts Town Portal only as a human could and exchanges nothing between a town's two
  heroes; `POLICY_VERSION` 40. `E31-log.md` T7d12.
- **T7d13** (2026-12-22, `cross-lane`, AI-Q102): a gate or monolith with one exit is closed to a hero
  that came back through it, for its turn (CPU-PLN-012); `POLICY_VERSION` 41, `Memory` v24.
  `E31-log.md` T7d13.
- **T7e, the ai lane's part** (2026-12-22, AI-Q100): the fair variant the default of `Variant`, `h3 ai
  computer` and `h3 ai sweep`; the gated workload, the trace and the original-data gate name the
  faithful one; the server, map-client and client lanes told. No choice, version or hash moved.
  `E31-log.md` T7e.
- **T7f1** (2026-12-22): the closure's audit found AI-QUIRK-3 without its regression test: written.
  `E31-log.md` T7f1.
- **T7f2** (2026-12-22): the full checks on the merged branch, three baselines set anew. The rest of
  T7f waits for the user. `E31-log.md` T7f2.
- **T7f3** (2026-12-22, AI-Q98): the fair player gives no dig its listing does not show (an event on the
  tile), and remembers the tile until the week turns (CPU-TRN-007). `E31-log.md` T7f3.
- **T7f4** (2026-12-23, `cross-lane`): `TWN-STUB-18` lifted: the Thieves' Guild shows each player's kind
  from level 3 (TWN-TAV-009); protocol v164. `E31-log.md` T7f4.
- **T7f5** (2026-12-23, AI-Q103, `cross-lane`): the computer's Necromancy artifacts valued without the
  share's cap (AI-STUB-17 lifted), the default answer to a level-up the original's (ADV-STUB-8
  lifted). `POLICY_VERSION` 43. `E31-log.md` T7f5.
- **T7f6** (2026-12-23, AI-Q104, `cross-lane`): a computer's kind is the one its map's editor sets
  (GAM-SET-005, `ADV-QUIRK-95`); map import v43. `E31-log.md` T7f6.
- **T7f, the closure** (2026-12-23, the user's word): the audit below, the stubs that stay handed on, the
  survey's rows marked, this archive, the README, `BACKLOG.md` and the lane index (`shared/`).

### The audit at the closure (T7f, 2026-12-23)

Task ids name their sections of `E31-log.md`; the numbers are those sections'.

**Increment 7's exit:**

| Exit | Holds | Where |
|---|---|---|
| The head to head run and recorded, the score with its interval, by profile, difficulty and map set | yes; by difficulty for policy 40 only | T7c8 (policy 41: 0.541 ± 0.038 on 200 generated maps, 0.412 ± 0.049 on the six shipped ones, each by profile and map set); by difficulty T7c7 (policy 40; the two policies differ by +0.003 ± 0.031 and 0.000 ± 0.031, by pair). The changes since moved no measured game (T7f3 for 42, T7f5 for 43) |
| Both variants within ADR-0030 point 13's budget | yes, at policy 41 | T7c9: every game of the 3 200 inside its size's mean, the longest turn 361 ms (fair) and 526 ms (faithful). Not timed again since |
| Every carried item built or settled | yes; five parts of the fair variant never measured alone | AI-STUB-45 T7a; AI-STUB-44 T7d1 (built on fidelity, no gain in strength shown); the guesses that moved the play T7c2 and T7c3; Good to Go T7c9 (its longest turn 148 ms); the host's cache not needed (T7c6, T7c9). Not measured alone (T7c2): its battle seat, the treasuries, the Grail, the merchants' stock, unseen land; with the truth of all of them together policy 32 gained nothing |
| The callers' defaults in their lanes' inboxes | yes | T7e (the server's, the map-client's and the client's; AI-Q100) |
| The epic closed with the user | yes | the user, 2026-12-23 |

**The epic's goal and decisions:**

| Claim | Holds | Where |
|---|---|---|
| Goal: the adventure turns read from `Heroes3.exe` and ported as a policy outside the game state | yes | the survey §1 to §5 (255 functions, each in a phase); `h3_game::computer`, 166 `CPU-` rules |
| Goal: faithful first, then fair; every step a validated command | yes | `choose`, `choose_fair` (T6f1); no refusal in T7c9's 3 200 games; the last known one, a dig on an event's tile, gone since T7f3 |
| Decision 1: reading first, spot checks, a few short traces | yes | T-A, T-B and T-C equal over days 1 to 7 (T4e2, T5h, T3g), X1 recorded (T5h, AI-Q71), X2 dropped (AI-Q60). At policy 37 the engine's side was still byte-equal (`E12-log.md`, "T45"). Not compared since the heroes' fight factors (T7d4, policy 39): the harness has to write them into the original first (the lane's `QUEUE.md`) |
| Decision 2: the computer's own rules built by the lanes that own them | yes | every row of survey §5.3 built or closed (its "Where the rows stand"): E09's increment 9, E12's increment 4, T5f1, T7d5, T7d6 |
| Decision 3: the faithful one trains no agent; the fair one the default, the faithful one an option | yes in the engine and the server | T6f2, T7e. The clients' own host plays no computer turn yet (`MCL-STUB-5`, E24's; told) |
| Decision 4: after E25's increment 10 | yes | AI-Q23 |
| Decision 5: the memory decided after the reading | yes | ADR-0030 point 5: the policy's own, outside the game state |
| Decision 6: port now, stub the gaps | yes | survey §5.4: every gap ported but RoE's campaigns (AI-STUB-21, E20); the eight stubs that stay are fine points, handed on to E13 (the epic file) |
| Decision 7: whole games to a day limit first, the strength last | yes | T5i, T6g; T7c |

### The epic file's status and risks as they stood at the closure

Status: **in progress** since 2026-11-23 (T1a1a; refined 2026-11-21, AI-Q22); increment 1 closed
2026-11-24 (AI-Q31), increments 2 to 7 cut; increment 2 closed 2026-12-01 (AI-Q32 to AI-Q45);
increment 3 closed 2026-12-03 (AI-Q46 to AI-Q51); increment 4 closed 2026-12-07 (AI-Q52 to
AI-Q59); increment 5 closed 2026-12-10 (AI-Q60 to AI-Q76; the budget in ADR-0030 point 13);
increment 6 closed 2026-12-16 (AI-Q77 to AI-Q93; the fair variant); increment 7 refined 2026-12-21 (AI-Q94), T7a, T7b, T7c to T7e done, T7f open; started after E25's increment 10 (AI-Q23) · Lane: **ai** · Follows E23 (the battle AI) and E26 (the fair system actor) for battle · Prerequisite of E13 (its target and ladder opponent) ·
Consumers: the env (a computer seat), the server (a computer player in a hosted game), the shell
(a game's computer players), the adventure lane (ADV-STUB-8, ADV-STUB-9; both lifted)

**Risks**

- **Size:** about 95 KB read in 255 functions (increment 1); the port is cut by phase, and each
  increment's tasks by size at its refinement.
- **State to match for traces:** the engine's state must equal the original's at the trace's
  start. The traces run on compiled maps without setup draws and without battles between
  computers (`E31-design.md` §1); since T2k the original's destination noise is forced to the
  engine's draws, so every destination compares in full.
- **The engine's gaps:** much of what the AI values is not yet a rule (decision 6; the survey §5.4:
  40, most of them E09's increments 6 to 8 and E10's). The stubs keep the port honest; the
  measurement waits for E10.
- **The rules not built yet** (survey §5.3; the fog, the patrol, the free Dimension Door and an
  ally's exchange: E12 increment 4): the policy plans as a human meanwhile; a townless computer that
  ignores the fog in the original keeps to explored tiles in the port (ADV-MOV-008) until then.
