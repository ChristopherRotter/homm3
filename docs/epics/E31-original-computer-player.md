# E31 — The original's computer player

Status: **done** (2026-12-23, T7f; the user's word). Increments 1 to 7 are closed: the original's
computer player plays whole games of SoD's rules as a policy outside the game state,
`h3_game::computer`, in two variants: the faithful one reads what the original reads, the fair one, the
game's default, only what its player may know. Fair against faithful: 0.541 ± 0.038 on generated maps
(0.5 is parity), 0.412 ± 0.049 on the six shipped 1v1 maps (`E31-log.md` T7c8). The closed increments'
scopes, decisions and task lists, the closure's audit and the earlier status: `E31-archive.md`; the
record of every task: `E31-log.md`; the reading: `docs/rules/surveys/E31-computer-player.md`; the
design note: `E31-design.md`; the policy's contract: ADR-0030. · Lane: **ai**, its next work the user's
to name (E13, which waited for E31 alone, or E25's increment 11) · Consumers: the env (a computer
seat), the server (a computer player in a hosted game), the shell and the map client (a game's
computer players), E13 (its target and ladder opponent), E30's increment 7 (its verdict's games)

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
  host's battle seat: E23's port in the faithful variant, E26's fair actor in the fair one. A
  battle with no human side is decided at its start by the simulation, as the original's quick
  battle, in `faithful` (§3.6 row 1, GAM-BAT-018, AI-QUIRK-7, since T7d6); in `strict-fixed` it is
  fought, and past its 30th round ended by the simulation, the original's end of a hidden battle
  (§3.6 row 2, BAT-END-004, AI-Q66, since T5f1).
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
| 6 | 2026-12-16 | T6a to T6g | the fair variant: the four ready stubs (AI-STUB-40, -36, -19, -34) and the town travel (the Castle Gate and Town Portal in the search and the walk, AI-STUB-22); the player's world (`GameState::world`, survey §5.2's 46 hidden reads replaced, three properties) and `choose_fair` on it with the human's fog; every host's choice of variant (the env, the sweep, the server's offer); the world's cost cut; 1 600 games of each variant to day 28, the fair one with AI-STUB-45 alone; the budget per map size held (`POLICY_VERSION` 31, `Memory` v21; AI-Q93) |
| 7 | 2026-12-23 | T7a to T7f6 | the measurement and the closure: a variant a seat (`Host::seated`, ADR-0030 point 14), `h3 ai duel`; the fair variant's lost games read, four faults fixed and its guesses mended (the trial run 0.242 on generated maps and 0.217 on the six shipped ones, at the end 0.541 ± 0.038 and 0.412 ± 0.049), no hidden fact found in its play; its turns two to four times faster, both variants inside the budget; it pays for what the engine gives its seat; the computer's own rules left (the heroes' fight factors, the quick battle GAM-BAT-018, the defender's split) and the stubs that could be lifted; the fair variant the default (`POLICY_VERSION` 43, `Memory` v25; AI-Q94 to AI-Q104) |

## Handed on

- **The stubs that stay** (eight at the closure; AI-STUB-30 and -41 lifted 2026-12-28) (`docs/stubs.toml`) go to E13, whose target and ladder opponent this
  player is: AI-STUB-6 (a decision outside its turn answered by the default), -28 and -29 (an army
  step or a purchase the engine refuses, dropped), -37 (a combination built after the whole gain, not
  inside it), -38 (a dwelling's trades before its fight), -42 (a lost selected hero's successor), and,
  waiting for the adventure lane (its inbox), -30 (a reward's stacks joined in slot order) and -41 (a decoration's
  original class). AI-STUB-21 (RoE's campaigns) is E20's.
- **Small leftovers,** no epic: the lane's `QUEUE.md`, "Left over from E31".

## Not in E31

The learned adventure agent (E13). The game's end and setup (E10). The computer players' rules
themselves, which the owning lanes build (decision 2). RoE's and AB's differences (E11). VCMI's
or HotA's AI, but as pointers.
