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
