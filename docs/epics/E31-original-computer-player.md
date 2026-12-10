# E31 — The original's computer player

Status: **in progress** since 2026-11-23 (T1a1a; refined 2026-11-21, AI-Q22); increment 1 closed
2026-11-24 (AI-Q31), increments 2 to 7 cut; increment 2 closed 2026-12-01 (AI-Q32 to AI-Q45);
increment 3 closed 2026-12-03 (AI-Q46 to AI-Q51); increment 4 closed 2026-12-07 (AI-Q52 to
AI-Q59); increment 5 refined 2026-12-07 (AI-Q60), T5a (AI-Q61), T5b, T5c (AI-Q62) and T5d1 (AI-Q63) and T5e1 done, T5d2 the server lane's (AI-Q64), T5e2 next; started after E25's increment
10 (AI-Q23) · Lane: **ai** · Follows E23 (the battle AI) and E26 (the fair system actor) for battle · Prerequisite of E13 (its target and ladder opponent) ·
Consumers: the env (a computer seat), the server (a computer player in a hosted game), the shell
(a game's computer players), the adventure lane (ADV-STUB-8, ADV-STUB-9)

## Goal

The adventure turns of a player that the original's computer plays, read from `Heroes3.exe`
(GOG Complete, SoD's code) and ported as a policy outside the game state, as E23 did for battle:
which hero moves where, what it visits and how it answers, what each town builds and recruits,
which heroes are hired, when a turn ends. **Faithful first**: it reads what the original reads,
hidden state included where the original reads it. **Then fair**: a variant that decides only on
its player's projection (`docs/06-security.md`, "Information hiding"), as E26 did for battle.
Every step it takes is one of the game's validated commands.

## Decisions at the refinement (the user, 2026-11-21, AI-Q22)

1. **Reading first, spot checks** (E23's way). The code reading is the main source. An
   experiment row (the original under Wine, `experiments/agent/`) confirms only a reading at
   risk (`docs/04-rules-and-sources.md` §2). Beside them a few **short traces**: a computer
   player's first days on two or three maps compared decision by decision, where the engine's
   state can be made to match the original's. No trace corpus as a gate. Not chosen: reading
   and spot checks without traces; a trace oracle gating every increment (E14's way).
2. **The computer's own rules are engine rules, built by the lanes that own them.** The survey
   lists every asymmetry. A rule (keyed on the player's `human` flag, `GameSetup`'s, which the
   engine already has) goes to the owning lane's inbox and is built there; a choice becomes the
   policy's legal command. The policy issues only validated `GameCommand`s. Not chosen: the ai
   lane building them `cross-lane`; dropping what no command can express.
3. **Faithful, then fair** (E13 decision 4's reading confirmed). The faithful port is a target
   and a ladder opponent only and trains no agent (ADR-0026 point 8, as amended for battle). The
   fair variant may train and becomes the game's default computer player; the faithful one stays
   a game option, as E26's all-seeing battle actor did.
4. **The order:** after E25's increment 10 (T43's measurement and T44), as AI-Q21 set; no
   interleaving within the lane.
5. **The AI's memory is decided after the reading.** T1 lists the fields that persist between
   turns and who reads them; T1b's ADR draft decides, leaning toward the policy's own memory
   outside the game state (kept by its host beside the journal, rebuilt by replaying it), with any
   field that a rule reads moved into the state.
6. **Port now, stub the gaps.** Everything is read; what the engine can play is ported; a part
   whose rules are missing (E09's increments 6 to 8, E08's increment 15, E10, E12's quests)
   stays an `AI-STUB-<n>` naming the epic that lifts it, and the ai lane's inbox takes the port
   when that lane delivers. E31 does not wait for them.
7. **Strength waits for games that end.** Before E10's increment 1, E31 checks whole games to a
   day limit: legal commands only, no stall, a time budget per turn. The fair-versus-faithful
   head-to-head (as E26's) is the last increment, once a game can end. Not chosen: a day-limit
   score as a proxy; no strength measurement.

**Agent decisions** (change freely):

- **SoD's code only.** What RoE's and AB's executables do differently is E11's.
- **All five difficulties**, as the original reads `[game]`'s difficulty.
- **A module of `h3-game` for now** (`h3_game::computer`, the ai lane's by path; the user at the
  checkpoint, AI-Q31), refactored into a crate of its own later; its surface, the policy's
  signature and the memory are ADR-0030's (accepted at increment 2's start, AI-Q32). A computer player's battles are played by the
  host's battle seat: E23's port in the faithful variant, E26's fair actor in the fair one. Every
  battle is fought until the battle lane decides the original's quick battle (§3.6 row 1; the
  draft's point 7, AI-Q31); since T5f1 a battle with no human side past its 30th round is ended
  by the simulation, the original's end of a hidden battle (§3.6 row 2, BAT-END-004, AI-Q66).
- **Sources:** the code reading (primary); the original under Wine (observation); H3API's names
  and record layouts (pointers only); VCMI's adventure AI is a different design and is not
  ported (a pointer for what an object is worth at most).
- A code reading is insight only; nothing printed by `exe.py` is committed (Q29).

## Closed increments

Their scope, task lists and the first look are in `E31-archive.md`; each task's record in
`E31-log.md`.

| Increment | Closed | Tasks | Content |
|---|---|---|---|
| 1 | 2026-11-24 | T1a1a to T1a4, T1b | the reading's map (255 functions of three ranges, each in a phase) and the survey `docs/rules/surveys/E31-computer-player.md` (§0 to §5); the ADR draft (ADR-0030 since AI-Q32); the design note `E31-design.md`; increments 2 to 7 cut (AI-Q31) |
| 2 | 2026-12-01 | T2a to T2k, T2i0 | the module and the frame: `h3_game::computer` (`choose`, `Memory` v6, `POLICY_VERSION` 2), the start's records, the values (spells, skills, artifacts, armies, towns, objects, the vision circle), the simulated combat (`h3_battle::estimate`), the computer's search (`h3_adventure::search`), the planning and the walk; trace T-A's days 1 to 3 equal but for the stubbed Grail demand (AI-STUB-26) |
| 3 | 2026-12-03 | T3a to T3g | the towns: the trades and the frame's errands, the defence recruits and the join without room, the build choice on the original's building ids, the hires, the gifts and the middle whole, the town visit, the equipped value, the arrangement and the Artifact Merchants (`POLICY_VERSION` 8, `Memory` v12); trace T-C's days 1 to 7 equal in every row, T-A's days 1 to 3 again with the Grail's slip ported; the property tests over the towns (AI-Q51) |
| 4 | 2026-12-07 | T4a to T4e2 | the answers and the fights: the offers' yes or no and the choices' picks, the visits' purchases, the exchanges and the level-up (ADV-STUB-8 narrowed), a computer side's retreat facts and leave question (ADV-STUB-9 lifted) and the attacker's split; AI-QUIRK-1 with every §5.5 slip to #86 built both ways or settled; no open decision left to the default on the shipped maps; trace T-A's days 1 to 7 equal with four fights (`POLICY_VERSION` 18, `Memory` v15; AI-Q59) |

## Increments 5 to 7 (cut at T1b; confirmed at the checkpoint, AI-Q31)

ADR-0030 (`docs/adr/0030-original-computer-player.md`, the draft until AI-Q32; cited as "the
draft" below) and the design note (`E31-design.md`: the traces §1, the experiments §2, the seam §3, the memory §4).
Each increment is refined (its tasks cut by size) at its start.

5. **Whole games to a day limit** (refined below, AI-Q60).
6. **The fair variant.** The player's world (`h3-game`'s lanes, their inboxes) and `choose_fair`
   (the draft's point 14), the hidden reads of §5.2 replaced one by one. **Exit:** on random
   states, two games with one projection give the same command; increment 5's games pass with
   the fair variant.
7. **The measurement and the closure** (after E10's increment 1): fair against faithful head to
   head on 1v1 small maps (as E26), the turn's cost, the callers' defaults switched to the fair one
   by their lanes; the closure.

## Increment 5 (refined 2026-12-07, AI-Q60)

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

## Not in E31

The learned adventure agent (E13). The game's end and setup (E10). The computer players' rules
themselves, which the owning lanes build (decision 2). RoE's and AB's differences (E11). VCMI's
or HotA's AI, but as pointers.

## Risks

- **Size:** about 95 KB read in 255 functions (increment 1); the port is cut by phase, and each
  increment's tasks by size at its refinement.
- **State to match for traces:** the engine's state must equal the original's at the trace's
  start. The traces run on compiled maps without setup draws and without battles between
  computers (`E31-design.md` §1); since T2k the original's destination noise is forced to the
  engine's draws, so every destination compares in full.
- **The engine's gaps:** much of what the AI values is not yet a rule (decision 6; the survey §5.4:
  40, most of them E09's increments 6 to 8 and E10's). The stubs keep the port honest; the
  measurement waits for E10.
- **The rules the lanes have not decided** (the survey §5.3's nine rows): the policy plans as a
  human meanwhile; a townless computer that ignores the fog in the original keeps to explored
  tiles in the port (ADV-MOV-008) until the adventure lane decides row 9.
