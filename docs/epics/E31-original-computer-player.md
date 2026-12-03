# E31 — The original's computer player

Status: **in progress** since 2026-11-23 (T1a1a; refined 2026-11-21, AI-Q22); increment 1 closed
2026-11-24 (AI-Q31), increments 2 to 7 cut; increment 2 closed 2026-12-01 (AI-Q32 to AI-Q45);
increment 3 refined 2026-12-01 (AI-Q46: seven tasks; T3a to T3g done, its checkpoint next); started after E25's increment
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

## Increment 3: the towns (refined 2026-12-01, AI-Q46)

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
