# E31 — The original's computer player

Status: **in progress** since 2026-11-23 (T1a1a; refined 2026-11-21, AI-Q22); increment 1 closed
2026-11-24 (AI-Q31), increments 2 to 7 cut; increment 2 closed 2026-12-01 (AI-Q32 to AI-Q45);
increment 3 closed 2026-12-03 (AI-Q46 to AI-Q51); increment 4 refined 2026-12-03 (AI-Q52), T4a to T4c, T4d1a to T4d1c, T4d2, T4d3 and T4e1 done, T4e2 next; started after E25's increment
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
  draft's point 7, AI-Q31).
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

## Increments 4 to 7 (cut at T1b; confirmed at the checkpoint, AI-Q31)

ADR-0030 (`docs/adr/0030-original-computer-player.md`, the draft until AI-Q32; cited as "the
draft" below) and the design note (`E31-design.md`: the traces §1, the experiments §2, the seam §3, the memory §4).
Each increment is refined (its tasks cut by size) at its start.

4. **The answers and the fights.** Every answer of §3.4 and §3.5 (the visits' dialogs, the joins
   and the pursued monster, the Seer, the markets, the level-up), ADV-STUB-8 and ADV-STUB-9 lifted
   with the adventure lane, the battles through the draft's point 2 (E23's port, the retreat
   facts), the attacker's split; AI-QUIRK-1 registered with the first slip built (each slip
   blind-confirmed first). **Exit:** every open decision answered by the policy on the shipped
   maps (`default_answer` only behind a stub); trace T-A to day 7 equal, its fights included; each
   slip built tested both ways.

   **Increment 4's tasks** (refined 2026-12-03, AI-Q52; the record `E31-log.md` T4). The ported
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

   **Done:** T4a (2026-12-03): the offers' yes or no and the choices' picks (`computer/answer.rs`,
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

5. **Whole games to a day limit.** Every shipped map with computer players only to a day limit
   (28 days), the env's and the server's computer seats (their lanes' inboxes), the budget set at
   its checkpoint (the draft's point 13), T-B and experiments X1 and X2, the stubs' list current.
   **Exit:** no refusal, fallback outside the stubs, or stall on any shipped map to the limit at
   any difficulty; the budget held; the traces' and experiments' results recorded.
6. **The fair variant.** The player's world (`h3-game`'s lanes, their inboxes) and `choose_fair`
   (the draft's point 14), the hidden reads of §5.2 replaced one by one. **Exit:** on random
   states, two games with one projection give the same command; increment 5's games pass with
   the fair variant.
7. **The measurement and the closure** (after E10's increment 1): fair against faithful head to
   head on 1v1 small maps (as E26), the turn's cost, the callers' defaults switched to the fair one
   by their lanes; the closure.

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
