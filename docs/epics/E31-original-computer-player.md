# E31 — The original's computer player

Status: **in progress** since 2026-11-23 (T1a1a; refined 2026-11-21, AI-Q22); increment 1 closed
2026-11-24 (AI-Q31), increments 2 to 7 cut; increment 2 closed 2026-12-01 (AI-Q32 to AI-Q45);
increment 3 closed 2026-12-03 (AI-Q46 to AI-Q51); increment 4 closed 2026-12-07 (AI-Q52 to
AI-Q59); increment 5 closed 2026-12-10 (AI-Q60 to AI-Q76; the budget in ADR-0030 point 13);
increment 6 refined 2026-12-10 (AI-Q77), in progress; started after E25's increment 10 (AI-Q23) · Lane: **ai** · Follows E23 (the battle AI) and E26 (the fair system actor) for battle · Prerequisite of E13 (its target and ladder opponent) ·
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
| 5 | 2026-12-10 | T5a to T5i | whole games to a day limit: the scenario's conditions and the teams in the values, the victory town's hold, the host and the env's computer seats (`h3_sim::computer::Host`), the server's handed-over colours, the sweep (`h3 ai sweep`) and its fixes (the round-30 end of a hidden battle `cross-lane`, faithful's longest turns, the walk's stretch priced live), the Grail, trace T-B's days 1 to 7 equal with X1 recorded, the computer's movement bonus and kind `cross-lane`; 1 600 games to day 28 without a problem; the budget per map size in ADR-0030 point 13 (`POLICY_VERSION` 24, `Memory` v18; AI-Q76) |

## Increment 6 (refined 2026-12-10, AI-Q77)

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

## Increment 7 (cut at T1b; confirmed at the checkpoint, AI-Q31)

**The measurement and the closure** (after E10's increment 1): fair against faithful head to head
on 1v1 small maps (as E26), the turn's cost, the callers' defaults switched to the fair one by
their lanes; the closure. Refined (its tasks cut by size) at its start.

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
