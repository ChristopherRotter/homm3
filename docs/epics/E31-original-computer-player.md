# E31 — The original's computer player

Status: **in progress** since 2026-11-23 (T1a1a; refined 2026-11-21, AI-Q22); increment 1 closed
2026-11-24 (AI-Q31), increments 2 to 7 cut; increment 2 closed 2026-12-01 (AI-Q32 to AI-Q45);
increment 3 closed 2026-12-03 (AI-Q46 to AI-Q51); increment 4 closed 2026-12-07 (AI-Q52 to
AI-Q59); increment 5 closed 2026-12-10 (AI-Q60 to AI-Q76; the budget in ADR-0030 point 13);
increment 6 closed 2026-12-16 (AI-Q77 to AI-Q93; the fair variant); increment 7 refined 2026-12-21 (AI-Q94), T7a, T7b, T7c to T7e done, T7f open; started after E25's increment 10 (AI-Q23) · Lane: **ai** · Follows E23 (the battle AI) and E26 (the fair system actor) for battle · Prerequisite of E13 (its target and ladder opponent) ·
Consumers: the env (a computer seat), the server (a computer player in a hosted game), the shell
(a game's computer players), the adventure lane (ADV-STUB-8, ADV-STUB-9; both lifted)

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

## Increment 7 (cut at T1b, AI-Q31; refined 2026-12-21, AI-Q94)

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
- **The rules not built yet** (survey §5.3; the fog, the patrol, the free Dimension Door and an
  ally's exchange: E12 increment 4): the policy plans as a human meanwhile; a townless computer that
  ignores the fog in the original keeps to explored tiles in the port (ADV-MOV-008) until then.
