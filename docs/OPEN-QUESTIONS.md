# Open questions

Questions waiting for the user. Agents add new ones here (context, options, recommendation, what is blocked). When answered, record the decision (ADR or doc) and move the entry to the top of its lane's `QUESTIONS-ANSWERED.md` (table at the end of this file).

Since Phase 0 (2026-10-07) every lane adds its questions here with a lane id that counts per lane: `BAT-Q1`, `ADV-Q1`, `SRV-Q1`, `CLT-Q1`, `MCL-Q1`, `TWN-Q1`, `AI-Q1` (`lanes.toml`); the numbered ids (`Q55`) stay. A new entry goes under its lane's block at the end of the "Open" section, as `#### <CODE>-Q<n> — title` (blocks keep concurrent lanes from editing the same lines).

## Open

### Q2 — Project name and crate prefix

The repo is `homm3`; crates use the provisional prefix `h3-`. "Heroes of Might and Magic" is a trademark of its owner; a public project name should probably avoid implying endorsement. Decide before first public release; renaming later is cheap but not free.

**2026-10-24 (Q59):** asked before the repository goes public, the user had no preference: it goes public as `homm3` with the prefix `h3-`, and the README says the project is not affiliated. A later rename stays possible (it then also moves links and forks).

**2026-12-21 (SRV-Q42):** `homm3` and `h3` stay for the 0.x releases; the name is decided before 1.0 or before clients are published. What hangs on it in the client: CLT-Q190.

**2026-12-22 (E22 M4 T7):** the first release now holds the client, so this question **stops it, the server's part too** (`packaging/release/names.sh`), together with CLT-Q190. "The working names stay for every 0.x, the client's too" is an answer.

### Q4 — Confirm local compute

Is the CPU a Ryzen 9 3900X (12 cores/24 threads) or the non-X 3900? How much RAM? Used to set initial benchmark and self-play expectations; not blocking.

### Q7 — Supported platforms for the core

Proposed: native Windows, Linux, macOS and WASM compile targets for the logic crates; CI initially Linux + Windows. Confirm.

### Q10 — Multiplayer model confirmation

Design assumes **authoritative server with per-viewer projections** (`06-security.md`); lockstep with full state is excluded because it leaks hidden info. Confirm this matches intent for any future multiplayer.

### Q22 — Jousting: path length or start-to-end distance (E03 T5)

Wiki (Cavalier page): the bonus is "calculated based on the distance between starting and ending positions". VCMI passes the length of the path actually walked. They differ when obstacles or stacks force a detour. **Implemented: path length (VCMI)** (BAT-DMG-005). **Experiment:** place a Cavalier so that its shortest path to the target detours around an obstacle (e.g. 5 steps for a straight distance of 4); compare its damage on a fixed target with a 4-step straight charge (+25 % vs +20 % of base).

**Not in batch 1a** (2026-10-03): the experiment needs a controlled detour and, because Champion damage is random, many repetitions. If a task needs the answer, reading the game's code is the cheaper last resort (Q29); otherwise VCMI's path length stays.

### Q43 — Chain Lightning: the sprite offset in the jump distance (E04b T2d)

The original picks Chain Lightning's next target by screen distance; the y position of each stack is lifted by half of `267 − the top offset of its creature's sprite frame` (`docs/formats/installation.md` §7.8). The offset comes from the creature's DEF file (`H3sprite.lod`), a graphics value the packs do not hold. **Implemented (user, 2026-10-06):** hex-centre geometry with the two-hex shift and the original's tie order, without the offset (BAT-MAG-006); batch 2a checks the geometry. **Options later:** harvest the offset per creature (stage `H3sprite.lod`, a minimal DEF reader in `h3-harvest`, a creature field), or keep the approximation. Matters only when two candidates are nearly equally far; decide after batch 2a. **Batch 2a** (R1, R2) confirmed the screen geometry and the tie order with stacks of one creature type, where the offset cancels; it says nothing about mixed types. Still the agent's recommendation: keep the approximation until a task needs the sprite data anyway. **Client lane (E17 M1 T4, 2026-10-13):** the offset is the top offset of frame 0 of group 2 (standing) of the creature's DEF: 0x43D9F0 stores 267 minus it at stack +0x16C (`docs/epics/E17-design.md` §5); the client's asset tables name each creature's DEF (`clients/assets/`), so a harvest of the value needs no new reading.

### Battle lane (`BAT-Q<n>`)

#### BAT-Q28 — The review's readings against VCMI or the wiki (E04b T11b)

The independent review re-read the executable for every E04b rule. On these rows its reading differs from the engine, and VCMI or the wiki contradicts it or was not compared (the review had no wiki access): conflicts of sources (`docs/04-rules-and-sources.md` §2). The engine is unchanged but for row 2. Readings: `docs/formats/installation.md` §7 ("Review re-read"); experiments and the wiki's quotes: `docs/experiments/README.md` ("From the E04b review", "The wiki checks"). Bracketed ids: the review's findings. **Consolidated 2026-10-19:** row 2 (built) and row 13's record (the points where the engine follows the reading and only VCMI differs, with the wiki's verdicts on them) moved to the experiments README ("BAT-Q28's record"); the wiki's verdicts on the rows below are in their third column.

| # | The reading (deciding address) | VCMI; the wiki | The engine today | The reading in play; the experiment |
|---|---|---|---|---|
| 1 (r1 F-1) | Chain Lightning searches the attacker's stacks first for its next target; of two equally near, the earlier wins (0x5A61F0) | a tie-break by position; "randomly chosen" | the defender's first (BAT-MAG-006) | stacks of both sides equally near swap places in the chain; such a tie, one creature type |
| 3 (r2a F-4, r4b F-4) | The Defend bonus is fixed when the stack defends and sits inside its defense: later spells do not move it, and Acid Breath tests and lowers the defense with it (0x47974A, 0x4407F8) | +20 % of the current defense, as the engine; fits both | recomputed at each strike, outside that test (BAT-TRN-004, BAT-MAG-046); a fix needs a state field | 1 or 2 defense points on a defending stack; defense 12, Defend, Expert Stone Skin: 20 (reading) or 21 |
| 5 (r3 F-5) | A two-hex walker with its front hex on a Quicksand pit that is ordered forward along its row is stopped again after one step: the hex it keeps covering is the pit's (0x442266); the other way it is free | the hexes a stack starts on never stop it; not checked | as VCMI (BAT-MAG-032) | a pit holds cavalry two turns, not one; Cavaliers with their front hex on a pit, ordered forward |
| 6 (r4a F-2) | A dead stack's round state is frozen: the round start skips it, a raise clears only "dead" (0x44712D) | every stack is reset, dead or alive; not checked | as VCMI (BAT-MAG-035) | ordinary play: a stack that acted, died and is raised a round later gets no turn in it; that sequence, with a control |
| 11 (r1 F-6, r6 F-2) | Orb of Vulnerability. (a) A chain tests each later candidate as cast by the side opposite to the candidate's, so either hero's Orb counts (0x5A6269). (b) The Unicorns' aura has no Orb test (0x5A8592; a second reading) | (a) not compared, the wiki silent on chains (its Orb page fits the engine on casting); (b) both lift the aura, as the Orb page; batch 2e: 12 of 12 slowed (6.9 % under the reading, no control); the user decided, BAT-Q27 | (a) at the caster's own stacks only the caster's Orb counts; (b) lifted (BAT-MAG-066) | (a) under the other hero's Orb a chain strikes the caster's own Black Dragons; (b) batch 2e's row again, with a control and 30 rolls |
| 12 (r2a F-6) | Dispel below Expert cannot be aimed at a stack whose only effect is Acid Breath: the aim wants an effect with a duration (0x5A81A2) | neither was compared | legal, a useless cast (BAT-MAG-016); a fix needs a spell flag in the pack format | rare (Rust Dragons): one legal cast fewer; the cursor |

**Batch 2g (2026-10-24, played by an agent; `experiments/results/E04b-batch-2g.md`, `-2h.md`):** rows 4, 7, 8, 9 and 10 as the reading, out of the table: row 7 (the surrender price leaves the temporary creatures out), 8 (the wait phase orders every stack alike and offers no Wait) and 9 (a freeze is no activation) are the engine's rules now (BAT-FLE-002, BAT-TRN-002, BAT-TRN-001); rows 4 and 10 are fix-optional quirks (the user: BAT-QUIRK-29, S-23; BAT-QUIRK-30, S-24; on in `faithful`). **User (2026-10-13, #156's checkpoint):** row 2 follows the reading (built: a stack's area spell or chain takes its controller's hero's bonuses, BAT-MAG-048); rows 4 and 10 (S-23, S-24) are noted and investigated later, no quirk yet; row 13's knights keep the code's 25 % and mastery 0 until batch 2g (the wiki says 20 % and Advanced, as VCMI). The other rows stay; the wiki is silent on rows 1, 3, 5 to 9 and 12.

**Batch 2i** (written 2026-12-01, `docs/experiments/README.md`) stages rows 1, 3, 5, 6, 11, 12 and 13's knights (CH-1, DB-1, QS-1, RT-1, OV-1, OV-2, DA-1, KC-1). **Options:** (a) today's behaviour on every row until one experiment batch (2g, then 2i) settles it; (b) the reading now on chosen rows. **Recommendation:** (a): by §2 a reading's side is never implemented alone; rows 4 and 10 would be quirks and wait for a confirmation anyway (§4). **Blocked:** nothing.

#### BAT-Q32 — The Faerie Dragon's F-key path (E04b T11b; r5a F-2, F-4)

The original casts a Faerie Dragon's drawn spell in two ways: the mouse cursor on a stack, and the F key (the log says "press F to cast"; 0x475C17 → 0x59EC50; `installation.md` §7.21). The engine's rule (BAT-MAG-049) comes from the cursor alone. **Open, (1) the review's reading of the F path:** the spell is aimed as a hero's: an area spell (41 of 100 draws) at any hex outside the two side columns, an empty one included; VCMI aims at a location too; the engine allows only hexes of stacks the spell can affect (no Fireball between two stacks). Two corners: the path returns at once when the side's hero has cast this round, and for a side without a hero it reads a hero that is not there (unsettled); under the Orb of Inhibition the key path refuses a Chain Lightning at the caster's side's stacks (`installation.md` §7.66), which the engine follows since 2026-12-01 (it only narrows the targets: under a magic block a drawn Chain Lightning is not aimed at the side's own stacks; BAT-MAG-049, the inbox readings' fix D-7). **The wiki (2026-10-13)** is silent on (1) for SoD: "Area-of-effect spells can be targeted at any hex of the battlefield" stands under the HotA heading with the HotA key G, and HotA 1.5.4 "Faerie dragons now cannot aim Chain Lightning at allied stacks" (SoD could, as the engine allows). **Done:** (2), the path passes no "magic allowed" test (0x41F890): the Orb of Inhibition does not stop the dragons, as the wiki says (the user, 2026-10-13, #156's checkpoint; built: the Faerie Dragon's `ignores_magic_block`, BAT-MAG-061; BAT-Q21 point 1, §7.23).

**The computer's dragon (E23 T4a, `installation.md` §7.43, §7.50):** its cast (0x420F00) values every hex outside the side columns, a free one included, and casts at the best, so the original's computer aims area spells as (1) reads. The policy takes only the engine's targets (the user, 2026-10-21; BAT-STUB-8, BAT-AI-013): with (b) it follows the wider targets at once. **Options:** (a) today's behaviour until one Faerie Dragon session settles (1) (batch 2i's FD-1 to FD-3); (b) widen the area spells' targets now (the reading and VCMI agree). **Recommendation:** (a): the session is short, and the corners decide when the wider targets hold. **The computer's dragon observed (E23 T7, batch 4a C2, 2026-10-23):** neutral dragons cast Fireball and Frost Ring at the free hex between two of Red's stacks four times of four, as 0x420F00 reads; the policy's BAT-STUB-8 (the engine's targets only) is a gap of the computer's side either way; (1) for a human's F key stays unplayed. **Blocked:** nothing.

#### BAT-Q35 — An expired created stack's record and the observation (E04b T11b; r4a F-4, the check of the fixes)

The review's fix C3 follows the reading of 0x47A100: a created stack whose rounds ran out keeps its record, so no later created stack takes its id and it counts towards the side's stack limit (BAT-MAG-037, BAT-MAG-052; the wiki and VCMI are silent). The rule now reads the engine's mark of such a stack (`Created::vanished`), which the observation does not show: a killed clone and an expired one look alike but differ in whether a Pit Lord may raise at the limit and in the next created stack's id. Nothing hidden leaks (both ends are public events) and the legal mask stays exact, but the observation is no longer complete in ADR-0014 point 8's sense. Registered as BAT-STUB-1. **Options:** (a) keep the fix and add a per-stack public mark to the observation at the next observation-encoding bump (the flat encoding and the C ABI change, and the server's wire maps the observation: a `cross-lane` change); (b) take the fix out until then (one commit; the engine again reuses an expired stack's record, unlike the reading). **Recommendation:** (a) with E05's batch API or E04c, whichever bumps the encoding first. **Blocked:** nothing.

#### BAT-Q58 — A hypnotized walker or shooter that values itself (E23 T4b2, E26; low priority)

**Context.** The computer's walker (0x421680) values every record of the other side as a candidate (`installation.md` §7.52); a hypnotized walker, controlled by the side that hypnotized it, sits among those records and tests none against itself. One whose strikes meet no retaliation (a Harpy) finds its strike on itself worth taking and plans a move and attack on its own position, which the engine refuses (`NotAnEnemy`); E23 T4b2's property over random battles found it. **Built (the user, 2026-10-21):** the walker leaves itself out and takes its best other candidate (BAT-STUB-10, ADR-0027 point 3). The shooter's side (0x41EB80's loop over the side its controller fights, found by E26 T3's property: a hypnotized Lich's area shot aimed at its own hex) is cut alike (the user, E26's checkpoint, 2026-11-30; BAT-STUB-18 closed). **Open:** what the original does with that move and attack (after the walk, its old position may hold no stack: perhaps a plain move), and with the shot at itself. **Options:** (a) keep the port's choice; (b) once a batch row shows the original's outcome, model it where the engine can (a move to the plan's hex). **Recommendation:** (a) until the AI batches (T7) play a row: a computer's hypnotized Harpy next to its owner's stacks, and a hypnotized shooter (an Archer) with its owner's other stacks dead. Not staged in batches 4a to 4c (E23 T7, 2026-10-23): it needs a computer hero that hypnotizes the Harpies first (Tan's hero, batch 4b's set-up, with Hypnotize as its best cast). **Blocked:** nothing.

#### BAT-Q66 — The Angelic Alliance worn by another hero of the side's player (CLT-Q40's request; the battle lane's inbox, 2026-11-15)

**Context.** The original's side setup sets each side's flag +0x54B2 from `player_hero_wears_artifact` 0x4BACB0 with artifact 129: whether **any** hero of the side's player wears the Angelic Alliance, on the map or in one of its towns; `stack_morale` 0x43E000 reads the flag of the stack's controller's side (0x4697F2). So a player's army joins the good and neutral alignments in every battle once one of its heroes wears it, a heroless town garrison of that player included (`installation.md` §7.32, "The Angelic Alliance's join", read 2026-11-15). VCMI 1.7.5 gives `NONEVIL_ALIGNMENT_MIX` to the wearer alone (`config/artifacts.json`: no propagator, so the wearer's army), and the wiki's alignment page says it allows "a hero" who has it to mix good and neutral creatures. The engine follows VCMI and the wiki (BAT-HER-007: the battle's hero's alignment groups, derived in `h3-heroes`). Gameplay impact: real, wherever a player has the Alliance on one hero and fights with another, or defends a town without a hero. **Options.** (a) Keep the engine (VCMI, the wiki); record the reading as a quirk candidate. (b) The original's: a per-side input "the side's player has a hero who wears it" in the battle's setup (`BattleSetup` or the side's hero effects), derived by the game for every battle of a player (`cross-lane`: `h3-heroes`/`h3-game`, the adventure lane's; the wire). (c) An experiment first: a batch row in the original (a player's two heroes, the Alliance on the one who does not fight; the fighting hero's mixed Castle, Rampart and Tower army; the stats dialog's morale, and the same with a heroless garrison: batch 2i's AA-1, AA-2), then (a) or (b) by its result. **Recommendation:** (c), the engine unchanged meanwhile: by `docs/04-rules-and-sources.md` §2 a reading alone does not overturn the wiki and VCMI. **Blocked:** nothing.

#### BAT-Q67 — A hypnotized shooter's bows: the controller's hero or the owner's (§7.63; the battle lane's inbox, 2026-11-30)

**Context.** The original looks for the Golden Bow (91) and the Bow of the Sharpshooter (137) on the hero of the shooter's controller (+0x288): the walls' halving (0x46751A, BAT-SIE-008), the distance's (0x46760C, BAT-RNG-002), the shot beside an enemy (0x44292E, BAT-RNG-001); the Elixir of Life takes the owner's (0x446EE4), as the engine (`installation.md` §7.63). The engine sets `NO_DISTANCE_PENALTY`, `NO_WALL_PENALTY` and `SHOOTS_WHEN_ADJACENT` once from the owner's hero (`hero::trait_effects`, BAT-HER-006), as VCMI 1.7.5 (a stack's bonuses hang on its army); the wiki is silent on the bows (its Hypnotize page gives the controller's immunity artifacts). The engine already takes the controller's hero for Archery, Offense, Armorer, resistance, morale and luck (BAT-HER-004, BAT-MAG-026). Impact: when one hero alone wears a bow, a hypnotized shooter's shot is halved or not. **Options.** (a) Keep the owner's (VCMI). (b) The controller's: `HeroRecord` gets the bows' two selectors, the three bits set from the controller's hero where Hypnotize begins and ends (`effects::recompute`); state hash 56 → 57, replays rehashed, `POLICY_VERSION`; about 80 lines, 3 tests. (c) (a) until batch 2i's CO-1 (`docs/experiments/README.md`) is played, then follow it. **Recommendation.** (c): three sites agree, and the wiki's artifact sentence and BAT-HER-004 lean to (b), but VCMI contradicts and one row settles it. **Blocked:** nothing.

#### BAT-Q68 — Hypnotize ending in the active stack's turn: who commands the rest of it (§7.63; the battle lane's inbox, 2026-11-30)

**Context.** The original sets the acting side (+0x132C0) to the active stack's controller only at its activation (0x465389); a hero's cast keeps the turn of a living stack (0x47905B). So when the controller's Advanced or Expert Dispel ends the active stack's Hypnotize, the controller still commands that action, its cursor (0x476490) lets the freed stack strike its own side, and the owner's hero cannot cast in that turn (`installation.md` §7.63). The engine recomputes the side to act from the stack's controller at every command (`BattleState::side_to_act`, `command::plan`): the owner commands at once and may cast, retreat or surrender; VCMI 1.7.5 likewise (`battleGetOwner(active)` per action); the wiki is silent. **Options.** (a) Keep the engine (VCMI). (b) The reading: a `BattleState` acting side set at every activation, read by `side_to_act`, `command::plan`, `Stack::may_attack` and the hero's casts; state hash +1, `observe_as` and the AI lane's encoding (`cross-lane`); about 60 lines, 2 tests. (c) (a) until batch 2i's CO-2 is played. **Recommendation.** (c): rare (the controller dispels its own hypnotized stack in its turn), VCMI contradicts, and the freed stack's cursor is worth one look. **Blocked:** nothing.

#### BAT-Q69 — A commanded war machine's Defend: no bonus (the reading) or the bonus (VCMI, the engine) (§7.64; the battle lane's inbox, 2026-11-30)

**Context.** The original's Defend (0x479706) stores a bonus of 0, leaves the defending bit clear and writes no log line for a war machine (flag 0x40) and in the tactics phase (0x479722 to 0x479735; `installation.md` §7.64). The tactics phase agrees and an automatic machine never defends (BAT-WAR-003), but the engine offers a commanded Ballista or First Aid Tent Defend (BAT-WAR-006, -007) and `Plan::Defend` sets `DEFENDING`, worth `max(1, 20 %)` defense (BAT-TRN-004), as VCMI 1.7.5 (`doDefendAction`); the wiki is silent. Impact: small. **Options.** (a) Keep the engine. (b) The reading: no `DEFENDING` for `StackTraits::WAR_MACHINE` (the turn ends, `Defended` stays); no hash version; about 5 lines, 1 test. (c) (a) until batch 2i's WM-1 is played. **Recommendation.** (c), decided with BAT-Q70 (one routine, one test). **Blocked:** nothing.

#### BAT-Q70 — A reborn active stack's Defend: no bonus (the reading) or the bonus (VCMI, the engine) (§7.65; the battle lane's inbox, 2026-11-30)

**Context.** An active Phoenix its own hero's spell kills is reborn inside the cast with the acted bit 0x4000000 (0x46950A) and keeps the turn (0x47905B); the original's Defend gives a stack with the acted or defending bit no bonus, no bit and no log line, and ends the turn (0x47970C; `installation.md` §7.65). The engine agrees on the turn (`raise::rebirths` sets `ACTED`, BAT-MAG-059) but `Plan::Defend` sets `DEFENDING` whatever the marks (BAT-TRN-004); VCMI 1.7.5 has no such test; the wiki's Combat page gives 20 %. Impact: one stack's 20 % for a round, rarely. **Options.** (a) Keep the engine. (b) The reading: no `DEFENDING` on a stack marked `ACTED` (only a reborn active stack carries it in its turn); with BAT-Q69's (b) one test (`|| WAR_MACHINE`); about 3 lines, 1 test. (c) (a) until batch 2i's TU-1 is played. **Recommendation.** (c), decided with BAT-Q69: TU-1 and WM-1 are in one session. **Blocked:** nothing.

#### BAT-Q71 — A Blind on the active stack in its own turn: it acts (the reading, the engine) or its turn ends (VCMI) (§7.65; the battle lane's inbox, 2026-11-30)

**Context.** The Magic Mirror's redirect draws among the acting side's records (0x59EEE8), so the active stack may get its own hero's Blind, and a controller's hero may blind the hypnotized stack it commands. The hero's cast ends the turn only at a count of 0 (0x47905B) and the battle loop tests only Berserk (0x4745DF): the blinded stack acts in that turn and passes from its next pick (`installation.md` §7.65), as the engine (`Plan::Cast`, BAT-MAG-024; no test). VCMI 1.7.5 ends the turn of an active unit a hero's cast left unable to move (`BattleFlowProcessor.cpp` L816-L831, naming a reflected Blind); the wiki was not consulted. Impact: one stack's action, rarely. **Options.** (a) Keep the engine. (b) VCMI: an active stack left with `Status::NO_TURNS` by a hero's cast ends its turn; about 5 lines, 1 test. (c) (a) until batch 2i's TU-2 is played. **Recommendation.** (c): the reading is plain and the engine has it; one row confirms it. **Blocked:** nothing.

#### BAT-Q72 — The breath's and the Cerberi's direction: by the striker's facing (the reading) or by side (VCMI, the engine) (§7.65; the battle lane's inbox, 2026-11-30)

**Context.** The original's strike (0x445A60) takes the first direction 0 to 7 that names a target hex on the striker's current front side, else above or below its middle, else on its back side; the breath is the hex one further, the Cerberi's heads the places beside it (0x441610; `installation.md` §7.65). The facing is the side's but inside a move and attack, whose move does not turn back before the strike (0x47896C): a walker faces its last step, a flyer its landing column's side. The engine's `combat::pattern_hexes` aims from the front hex by side (VCMI's geometry, BAT-ATK-003). A brute force over every touching placement: equal at the side's facing against the other side's stacks; different against a two-hex stack of the striker's own side (a berserk or hypnotized striker) and with the facing turned (the breath on 504 of 2 212 one-hex and 972 of 2 608 two-hex placements). VCMI has no facing; the wiki gives no geometry. Impact: which third stack a breath or a head strikes, in a minority of strikes after a move. **Options.** (a) Keep VCMI's geometry. (b) The reading: `pattern_hexes` takes the striker's facing (the move's for `Plan::Attack` after a move) and the original's direction order; no state field; about 80 lines, 3 tests; replays and `POLICY_VERSION` only if they move. (c) (a) until batch 2i's TU-3 is played. **Recommendation.** (c): the reading and the brute force are exact, but VCMI contradicts and a two-hex walker's last-step facing rests on the walk's turn (§7.25); BAT-Q36 is the precedent if the user prefers (b) at once. **Blocked:** nothing.

#### BAT-Q73 — A berserk shooter's nearest stacks: between the positions (the reading) or the front hexes (VCMI, the engine) (§7.65; the battle lane's inbox, 2026-11-30)

**Context.** berserk_candidates 0x445490 measures between the two positions +0x38 (0x4455E5), a two-hex stack's rear hex at its side's facing, keeps the nearest and draws one (`installation.md` §7.65). The engine's `control::searched` measures between the front hexes (BAT-MAG-025), as VCMI 1.7.5's `getBerserkForcedAction`; the wiki was not consulted; #150's call 2 kept the front hex until this point was read. Impact: with a two-hex stack among the nearest, which stack a berserk shooter shoots. **Options.** (a) Keep the front hexes. (b) The reading: `control::searched` measures between the positions; the computer's Berserk value reads the same list (`POLICY_VERSION`, the bot reports); about 3 lines, 1 test. (c) (a) until batch 2i's TU-4 is played. **Recommendation.** (c): two plain loads of +0x38, but VCMI contradicts and TU-4 is a few rounds of one battle. **Blocked:** nothing.

#### BAT-Q74 — The corpse limit of 14 per hex: model the original's capacity, or keep every corpse (§7.66; the battle lane's inbox, 2026-11-30)

**Context.** stack_death 0x444120 puts a dead stack on its hex's corpse list (a two-hex stack's other hex's too) only when both hold fewer than 14 (0x4442FA, 0x44430E), else on neither: it lies nowhere, and Resurrection, Animate Dead, Sacrifice and the Pit Lord never find it (`installation.md` §7.66, §7.18). The engine keeps every corpse (`raise::mark_corpses`; BAT-MAG-035, -036, -052), as VCMI; the wiki is silent. It takes 15 stacks dead on one hex at once (at most 42 records; a raised stack leaves the lists); no batch or replay came near. Modelling it costs a per-stack state, a hash version and every replay's header. **Options.** (a) Treat the limit as fixed in every profile (a ledger entry, harmless, no flag; a line in BAT-MAG-035). (b) A fix-optional quirk, faithful on. **Recommendation.** (a): a capacity of the original's record with no gameplay seen, at a state cost for every battle. No batch row. **Blocked:** nothing.

#### BAT-Q75 — A berserk stack whose walk finds no path: handed to its side's control (the reading) or its turn passes (the engine) (§7.67; the battle lane's inbox, 2026-11-30)

**Context.** Beyond its speed a berserk walker is walked by 0x41F580, whose own search ends only on a hex it does not pass over (0x4B3ACA). It finds no path for a flyer whose berserk search ended on a hex it passes over, and at a town for a weak automatic berserk defender whose walk avoids the moat when every way crosses it (fix candidate E-2). 0x41F580 then sets no action; the battle loop (0x474477) gives the stack the computer's action 0x477EE0 when 0x474BF0 calls it automatic (what that does with a berserk stack is not read), else the human's input: a human commands the berserk stack for that turn (`installation.md` §7.67). The engine passes the turn (`control::walk_and_attack`, BAT-MAG-025). VCMI 1.7.5 walks towards the closest attackable hex and does nothing for an unreachable target; the wiki is silent. Impact: one stack's turn, rarely; for a human an exploit. **Options.** (a) Keep the engine (the exploit fixed). (b) The computer's action for an automatic stack (once 0x477EE0 is read), the pass for a human's: a fix-optional quirk. (c) The original in full, a fix-optional quirk. (d) Batch 2i's BE-1 first, then (a), (b) or (c). **Recommendation.** (a), with BE-1 and the reading of 0x477EE0 to settle whether (b) is worth a quirk. **Blocked:** nothing (the engine stays).

#### BAT-Q76 — The moat avoidance of a human's stacks that act on their own (a hidden battle, Auto Combat) (§7.67; the battle lane's inbox, 2026-11-30)

**Context.** At a town the original's pathfinder keeps a weak walker out of its stops when 0x474BF0 calls it automatic (BAT-SIE-022): in a hidden battle (the Quick Combat option), under Auto Combat with Combat Auto Creatures, on a remote turn, else when the controlling side's player is not human (0x474CDF to 0x474D60; `installation.md` §7.67). The engine keys it on `BattleSetup.human` (`aim::avoids_stops`; BAT-Q33's answer, ADR-0023 point 7), so in a human's battle the computer plays (a quick combat, a client's Auto Combat) the original's turret records, the computer's reach maps and the berserk searches of the human's stacks avoid the moat, the engine's do not. Clearing `human` would change the rules that read the player (BAT-QUIRK-27's let-off, Hard's branches); the remote turn is out of scope (ADR-0004, ADR-0018). Impact: small. **Options.** (a) Keep `human` alone; BAT-SIE-022 names the hidden battle and Auto Combat as not modelled. (b) A per-side setup flag "the side's stacks act on their own" (default off), set by the game or server for a quick combat; `avoids_stops` reads `!human || automatic`; one flag with BAT-Q65's (b) if taken (`cross-lane`: the wire, replays, scenarios). (c) As (b), plus a state bit an Auto Combat command sets (a `Command` variant, a protocol version, the hash). **Recommendation.** (a) until BAT-Q65 is decided, then (b) if BAT-Q65 takes its (b); not (c). No batch row. **Blocked:** BAT-Q65.

#### BAT-Q77 — A computer side's arrow towers under a hero with Artillery (the reading for BAT-Q65, 2026-11-30)

**Context.** The original's `stack_automatic` 0x474BF0 serves the arrow tower (149) by the Ballista's case: with the controlling hero's Artillery it gives the player's test, which a computer side passes, so a computer side's towers always shoot on their own: `turret_automatic_shot` 0x465F20 with `ai_turret_target` 0x41E190's target (BAT-SIE-020), in the battle loop's handler before the computer's action, without a retreat test (`installation.md` §7.68). The engine hands the towers to a side whose hero has Artillery (BAT-SIE-016, as the Ballista), whatever its player; `h3-battle-ai` then asks its retreat test (with its draws) and its shooter (0x41F060, BAT-WAR-008's target) at each tower's turn. Gameplay impact: a computer hero with Artillery defending a Citadel or Castle: its towers' targets and its retreat timing (up to three tests more a round). The wiki and VCMI say nothing of the computer's towers with Artillery. **Options.** (a) The policy answers a computer side's commanded turret as the original: the automatic turret's shot (`aim::turret_target`, BAT-SIE-020) without the retreat test (an `h3-battle-ai` change, `POLICY_VERSION` 21, the AI lane's bot reports); (b) keep the policy's shooter; (c) an experiment row first (a computer hero with Artillery defending a Castle against a human: which stack the towers shoot). **Recommendation:** (a): a code reading of the same routine the engine already ports for the unmarked towers, with no other source against it; (c) if the user wants a row before. **Blocked:** nothing.

### Adventure lane (`ADV-Q<n>`)

(no open questions; next ADV-Q82)

### Server lane (`SRV-Q<n>`)

SRV-Q43 to Q47 are E22's (packaging and hosting, built 2026-12-21/22); with Q2 and CLT-Q190 they can be answered in one sitting, SRV-Q47 (when) first. **Three stop the first release, server and client alike: Q2 and CLT-Q190 (the names) and SRV-Q43 (a licence)**; the release's workflow refuses to publish until they are answered. The lists of everything an agent decided: the epic's "Review list for the checkpoint" of each milestone (`docs/epics/E22-packaging-hosting.md`).

#### SRV-Q43 — The licences in what a release passes on (E22 M1 T4; blocks the first release)

**(1) A file under Apache-2.0 alone in the x86_64 programs.** The TLS library graviola holds one source file, the SHA-3 of its post-quantum key exchange (`sha3_keccak_f1600.rs`), under Apache-2.0 alone, which GPL version 2 does not go with (ADR-0009 point 3); its manifest does not say so. It is in the server's and the client's programs for x86_64, Linux and Windows; not in aarch64's. TLS here is only what these programs **dial**: peers' cards at `wss://`, a client's server; TLS served to players is the reverse proxy's.

- **(a) Leave the post-quantum key exchange out** (*recommended*): X25519, P-256 and P-384 alone, three lines in the server's `peers.rs` and the client's `net.rs`. Tried on x86_64 Linux: the file's code is gone, the 22 peers' tests pass. The price: a connection recorded today could be read by a future quantum computer; no password crosses it (ADR-0019), a game does.
- (b) Pass the programs on under GPL version 3, which our "or later" and the ported code's (VCMI, FFmpeg) allow: no technical change; ADR-0009 point 3 amended, GPL 3's text in the archives.
- (c) Patch graviola with a portable SHA-3: a fork to maintain. (d) Ask its authors for a second licence: slow, and the text is OpenSSL's.

*Built meanwhile:* the entry is `open` in `packaging/notices.toml`: trial archives are built, `--release` refuses.

**(2) GCC's runtime (libgcc) in the Windows program.** Its exception lets us pass the program on under our terms and asks for no source. Read strictly, GPL version 2 section 3 still wants the source of "all modules it contains", and VCMI's and FFmpeg's code is not ours to except. (a) Leave it out of the release's source archive and name gcc.gnu.org, as is common practice (*recommended; built so*: `SOURCE.txt` names it). (b) Add GCC 13's source to the archive. Unverified: that the FSF's FAQ accepts the source beside the binary, or behind a clear link as the image has it; that is from memory (www.gnu.org is not reachable from the sandbox) and worth a look before the first image.

**(3) The Khronos headers of EGL and Vulkan in the client.** SDL is compiled against its copies of them, most under Apache-2.0 alone too. Unlike (1) no code of theirs is in the programs: the two headers with functions in them are included by no file, what is used are constants, types and declarations. (a) Accept it, as no code of theirs is included (*recommended; built so*: `NOTICES.txt` names them, `--release` does not stop at it). (b) An SDL built without its EGL and Vulkan parts: a build of our own to keep, untried, and on Linux perhaps slower drawing.

#### SRV-Q44 — The rules around a release (E22 M3; before the first release)

1. **Which releases get fixes?** (a) The newest only, and until 1.0 a fix may come in a release that ends the games in progress (*recommended*; `SECURITY.md`'s new sentence is ready in the epic, M3 "The user's steps"); (b) the last `0.x` too, for a while: a branch per release to keep.
2. **Release immutability** (GitHub, Settings → General → Releases)? (a) On (*recommended*): a published release's files and tag can never be changed, also not by a stolen token; a mistake needs a new version. (b) Off. The workflow works either way.
3. **Who approves changes to `.github/workflows/` and `packaging/`?** `master` takes a pull request without an approval (its ruleset asks for 0), and the agents' sessions merge as your account: a workflow merged there passes the check a download's user runs. (a) An approval by a code owner for these two folders (*recommended*); GitHub does not let anyone approve their own pull request, so the agents would need an account of their own, or you a bypass. (b) As it is, and you read these two folders' changes before each release.

*Built meanwhile:* nothing depends on the answers.

#### SRV-Q45 — E22 M1's checkpoint: a server from an archive

Built, and tried on GitHub's Linux (x86_64, aarch64) and Windows machines; two agents that knew nothing of the project, one after the other, ran a server from the download and its page alone, and the page's service commands pass on GitHub's own systemd. The Windows start on your computer (M1 T6: unpack, `h3-server.exe example.toml`, Ctrl-C) belongs to it. Each point is built as the recommendation says:

1. **What a stop does.** (a) SIGTERM (`systemctl stop`, `docker stop`) stops at once, every player told, the games kept for the next start; SIGINT (Ctrl-C) lets the running battles end first, a second signal stops at once; on Windows Ctrl-C drains, closing the window stops (*recommended*: a service manager sends one SIGTERM and kills after a while). (b) Both drain, as before.
2. **`h3-server check`'s exit code 3** for "it starts, but a game would end", beside 0 and 1 (*recommended*: a script can stop an upgrade there), or 0 with the games named only. With it the server's own **78** for a start that fails until somebody repairs something, at which the service stays down instead of trying again (*recommended*).
3. **The shipped `server.toml` lets players start whole games on map files of their own** (`[[host_rules]]`), the only way a download hosts a whole game, since no map can be shipped; on an uploaded file's risk see `docs/06-security.md`, "A host's map". (a) On (*recommended*; loopback until the operator changes the address); (b) there, commented out.
4. **Four invented scenarios and a ladder** on the original's creatures (a field, a siege, two mirror battles; the numbers ours): as they are (*recommended*), or other battles you name.
5. **The Linux service**: a fixed user `h3-server`, the program in `/opt/h3-server`, the data in `/var/lib/h3-server` (*recommended*), or systemd's dynamic user (the operator's commands could then not write beside it).
6. **One static program for every Linux** costs about 1.3 times the processor time per command, up to 2.2 times for the session alone (`E22-log.md`, "M1 T1"). (a) Accept it (*recommended*: a core still carries about 2 600 commands a second); (b) about 60 lines of unsafe code of our own for the copies, most of the difference; (c) an allocator in C besides (a heavy dependency).
7. **The ADR draft** `docs/lanes/server/adr-drafts/releases-and-engine-identity.md` (what a version number promises, which build may go on with whose games): accepted, it gets the next number.

#### SRV-Q46 — E22 M2's checkpoint: backup, restore, upgrade

The way of working is in the server's README ("Backup, restore, upgrade"): a backup is a plain directory taken while the server runs, as secret as the server; a restore fills an empty directory only; back to an older version only by the backup. Recommended: as built. The one choice that was in it, the manifest's SHA-256 by 70 lines of our own or by `sha2`, is settled: `master` took `sha2` as a direct dependency of `h3-server` (E24 M8 T9, #1765, merged on 2026-12-22), so the backup uses it too and our own lines are gone.

#### SRV-Q47 — When is the first public release? (E22 M3, M4)

The release is built whole: the server's archives and image, the client for Windows and Linux. But **the packaged client cannot join a server yet** (`CLT-STUB-6`: its TCP/IP and Online are not built; E24 M8 T7c to T7e and E28): it plays on one machine, against the computer or in turns. Only the viewers, built from the source, play on a server.

- **(a) Wait until the client can join a server** (*recommended*): a server nobody can join with the client beside it helps no outsider, and the first impression is made once. Meanwhile the packages are built and tried every week, and the dry run (M3 T4) needs no release.
- (b) Server and client now, the limit stated as it is today on the page, in the changelog and in both READMEs. Gains real hosts' and players' reports early. Needs Q2, CLT-Q190 and SRV-Q43 answered and your Windows look first.
- (c) A server alone as 0.1.0 now. Needs SRV-Q43 and a change: the client's jobs and files out of `package.yml` and `collect.sh` for that release, and with them the names' check.

*Built meanwhile:* (b)'s form, unpublished; the texts that state the limit are tied to the stub by a test. Blocks: M3 T5 and T6, nothing else.

### AI lane (`AI-Q<n>`)

(no open questions)

### Client lane (`CLT-Q<n>`)

#### CLT-Q158 — After Reset's OK the creatures show frame 0, then their counter's next frame (E27 M4 T1b, a reading)

High Scores' Reset (`high_scores_proc`'s OK, 0x4EA4B3 and 0x4EA535; `docs/epics/E27-design.md`
§35.1) gives every creature item its DEF again and frame 0, but leaves the dialog's frame
counters (+0xA4) as they are; the next step (at most 200 ms later, at once when one is due at
the close) shows each counter's next frame. So a creature that was at frame 5 shows frame 0 for
up to a step, then frame 6: its animation skips. In `scores-reset` it does not show (the step
follows the close before the next shot). Options: (a) the original's everywhere; (b) the
client's profile also sets the counters to 0 (the creatures start over from frame 0, then 1),
the original's for the comparisons; (c) the client's profile keeps each frame (no frame 0) where
the creature's DEF does not change. **Recommended (a)** (it lasts at most one step after a rare
action; either fix changes the look as much as it cures). Built as (a). Blocks nothing.

#### CLT-Q159 — Delete's OK takes the save off the list whether its file was deleted or not (E27 M4 T4b2, a reading)

The load mode's Delete (`saved_game_delete` 0x58E08B; `docs/epics/E27-design.md` §40.1) calls
`DeleteFileA` on the save and does not look at its result: the entry leaves the list either way,
and a file that could not be deleted (read-only, in use) shows again at the next opening, with no
word of the failure. Options: (a) the original's: the entry removed, the failure told only on the
client's standard error (built); (b) the client's profile keeps the entry and shows a message
(the client's own words) when the file does not delete, the original's for the comparisons;
(c) (b) without the message. **Recommended (a)** (a failure is rare, and the next opening shows
the truth; (b) adds a box of the client's own). Built as (a). Blocks nothing.

#### CLT-Q190 — The names the player's client leaves on a machine (E22 M4; with Q2; stops the first release)

Three names are built and *provisional*; the first two are hard to change after a release (a renamed folder strands settings, saves and account keys, a renamed scheme every link).

1. **The links' scheme**, `h3` (`h3://…`, E21's and E28's links; one constant, `link::SCHEME`). It has a digit: `xdg-open` in its generic mode (a desktop it does not know) takes only letters in a scheme and refuses `h3://`; GNOME's own opener works (GLib tried), KDE's was not tried. Options: (a) decide it with the project's name (Q2), letters only (*recommended*); (b) `h3` for good; (c) `homm3`, which has the digit too.
2. **The player's folder**, `homm3` (`%APPDATA%\homm3`, `~/.local/share/homm3`; `folder.rs`): the project's name, whatever Q2 makes of it (*recommended*), or a name for good now.
3. **GOG's registry number**, 1207658787, by which the client finds GOG's installation on Windows: from GOG's shop, never seen on a machine. The Windows start (the epic, M4 T6) shows whether it is right; without it the default folders and the first start's question still work.

*Built meanwhile:* the names above, in the package and its README; nothing is published. Blocks: **the first release, the server's part too**, since the two go out together (SRV-Q42's point 1; `packaging/release/names.sh`; a server alone: SRV-Q47 (c)).

### Map client lane (`MCL-Q<n>`)

#### MCL-Q29 — The Deity's week names the Imp's growth for the Familiar (E24 M4 T1a, a reading)

`player_turn_start` 0x4CC7D0 writes the Deity's week (week kind 2, ArrayTxt 135) with the Imp's
(42) name twice, its growth (the creature table's +0x44), the Familiar's (43) name and the Imp's
growth again (0x4CCC8A to 0x4CCCB2: both growth arguments are +0x134C), so the Familiar's line
shows the Imp's number. With the shipped data both are 15, so nothing shows; a pack whose numbers
differ would show it. Built as the original's (design §5.1); no recording has a Deity's week.
Options: (a) the original's everywhere; (b) the client shows the Familiar's own growth, the
original's behind `--bugs original` for the comparisons. **Recommended (b)** (one argument, no
difference with the shipped data). Blocks nothing.

#### MCL-Q30 — The new day's sound started twice (E24 M4 T1a, a recording; sound run at T1b2)

At a turn's start the date's status window is built twice in the same millisecond (the chooser
after `status_window_set_kind` and again at the next view draw, design §5.1 and §4.9), and each
build starts `newday.wav` (`play_sound_async`, category 3). **The sound run (T1b2,
`turn-day` with `sound = true`):** two samples start at End Turn's millisecond on two channels
(Miles' sample handles 7 and 8), each 3 739 ms (`newday.wav`'s 82 432 frames at 22 050 Hz), so the
same waveform plays twice in phase: the new day sounds at double amplitude (about +6 dB louder
than one start), unless Miles' mix clips it. The viewer starts it twice too (built as the original's).
Options: (a) the original's; (b) the client starts it once, the original's behind `--bugs
original` for the comparisons. **Recommended (b)** (the doubling is an accident of the two
builds; one start sounds as the sample was made). Play's player (E24 M5 T9b, design §5.42) plays one
sound's starts of one millisecond as one (its single stream did so before), the view's cues the
original's. Blocks nothing.

#### MCL-Q31 — The view follows a computer's hero still under the fog (E24 M4 T1b1, a recording)

A computer hero's step counts as seen when the viewer has explored its start or its destination
or any neighbour of either (`step_seen` 0x480000, `tile_or_neighbour_seen` 0x41A750; E24 design
§5.2), so the view centres on a hero whose step ends on an unexplored tile next to the explored
land: the screen shows the fog with the hero drawn under it, and the hero comes out only at its
next step (`ai-walk-fog` at 160 and 260). It tells the viewer where an enemy hero stands under the
fog one step early. Options: (a) the original's (the view moves one step before the hero shows);
(b) the client moves the view only at a step whose start or end tile the viewer explored, the
original's behind `--bugs original`. **Recommended (a)**: one tile of lead at the fog's edge,
and the computer's walk then reads as one movement. Built as the original's meanwhile (T1b2).
Blocks nothing.

#### MCL-Q32 — Two spells in a reward's first box replace the map's own text (E24 M4 T2a2, a reading)

`grant_rewards` 0x49FA90 (an event's or a Pandora's Box's rewards, E24 design §5.3 "The rewards'
boxes") shows the map's text in its first box and each part's own line in the later ones. For
the spells it sets the box's text to ADVEVENT 188 ("%s learns spells.") whenever the box already
holds a picture (0x4A05C4), without the test the other parts make (only when the text is empty).
So an event or a box whose rewards are two or more spells and nothing before them (no experience,
skills, spell points, morale, luck, resources or artifacts) shows "<hero> learns spells." instead
of the map maker's text, which is lost. No recording shows it; the shipped maps were not searched.
Options: (a) the original's; (b) the client keeps the map's text there (188 only over a part's
own line), the original's behind `--bugs original` for the comparisons. **Recommended (b)**: the
map's text is the map maker's message, and the other parts never overwrite it. Built as the
original's meanwhile (T2a2). Blocks nothing.

#### MCL-Q33 — The Arena's Cancel button gives +2 Attack (E24 M4 T2b1, a reading and a recording)

The Arena's choice (`visit_arena` 0x49E7D0, E24 design §5.4) is a box of style 10: its two
pictures, +2 Attack and +2 Defense, an OK enabled once one is chosen, and a Cancel. Every answer
but Defense's frame (0x780A) gives Attack, the Cancel's too (recorded: `choose-arena-cancel`, the
status window's Attack 1 to 3), so the Cancel cancels nothing; the Schools' box of the same style
lets the Cancel leave without paying. The engine has the Arena's choice without a way to leave
(`h3_adventure::ChoiceKind::Primary`, `leave` false), so a record never holds it; it matters when
the client plays (M5). Options: (a) the original's: a Cancel that gives Attack; (b) the client's
Arena box has no Cancel (the OK alone, enabled once a picture is chosen), the original's behind
`--bugs original` for the comparisons; (c) the Cancel shown but disabled. **Recommended (b)**: a
button that says Cancel and grants a skill misleads, and the engine offers no leaving. The viewer
plays the original's meanwhile (T2b2). Blocks nothing.

#### MCL-Q34 — The level-up dialog's sentence naming the offers never shows (E24 M4 T2c, a reading and a recording)

The level-up dialog (`level_up_dialog` 0x4F8880, E24 design §5.5) builds a text item under the
primary skill's bar (23, 270, 339 × 52, `medfont.fnt`) with GENRLTXT 205 ("Your hero may learn
either Advanced Armorer or Basic Eagle Eye.") for two offers, 204 ("Your hero has learned
Advanced Mysticism.") for one. Both records start with two line breaks, so at medfont's 20 pixels
the sentence's first line would start at 40 and end below the box: the text drawer draws none of
it (recorded: `level-up`, `level-up-one`; the dialog's texts in memory hold it). The captions under
the offers' pictures name the same skills and levels. Options: (a) the original's: nothing shown;
(b) the client shows the sentence (its leading line breaks dropped, in the box's 52 pixels: two
lines), the original's behind `--bugs original` for the comparisons. **Recommended (a)**: the
dialog's layout was made without it and the captions already tell it; (b) adds text no player of
the original saw. The viewer draws the original's meanwhile. Blocks nothing.

#### MCL-Q35 — A boarded boat drawn turned (E24 M4 T2d2, a reading and a recording)

A hero who boards a boat (`hero_boards_boat` 0x4A1010, E24 design §5.7) is drawn as the boat in
the group of the boat's own facing (`boat_map_group`), but the view mirrors it by the hero's
facing, the step's direction (`view_moving_hero_piece` 0x47F860). A boat whose facing lies on the
other side of the step's draws turned until the hero's next step: recorded, `board`'s boat facing
down-left, boarded by a step east, shows down-right (neither the boat's facing nor the step's); a
boat facing right boarded by a step west would show left. The empty boat a landing leaves faces
the step (the boat record's facing set from the hero's), so the turn shows only at a boarding.
Options: (a) the original's: the boat's group, the hero's mirror; (b) the client keeps the boat
as it lay, its own group and mirror, until the next step, the original's behind `--bugs original`
for the comparisons; (c) the client turns the boat to the step's facing at once (group and
mirror by the hero's, as the next step draws it). **Recommended (b)**: nothing should turn on its
own, and the boat seen before the step is the one the hero boards. The viewer draws the
original's meanwhile. Blocks nothing.

#### MCL-Q37 — A record's start lacks the cursor's facts and a visited bank's guards (E24 M4 T3b2, a comparison)

The mouse-over drawn from a whole game's record (E24 design §5.11) needs facts its observation does
not hold: the selected hero's path costs over several days (the cursor's day groups, 0x40E98F: the
pathfinder's node cost of the tile under the mouse; a `Moves` query answers today's reach only and
a record holds no answer), the tiles a monster guards (the attack cursor, the vision word's bit 8;
the engine's reach knows them, ADV-MON-006, the view does not), whether another team's town or map
garrison holds an army when the viewer's level is 0 (TWN-VEW-002 shows nothing; the attack cursor,
`town_defended` 0x5BDFE0), and a visited creature bank's guards (the hint's "(guards)" after a
visit, 0x40D3F0; the view shows a mine's guards only). The hints are exact without them (every
explored tile of the six starts compared); the cursor differs only over a tile whose cost a
capture read, none of the starts' stills. Options: (a) the engine carries them: the adventure
lane a multi-day reach of the selected hero and the guarded tiles in the view (or a `Moves` answer
extended to days and attacks), the server lane its record of the answers a viewer's client would
ask (the cursor's), a bank's guards in the view to the visitor's team as a mine's; (b) the client
derives them from the view and the rules (copied: not wanted, the user at T3b1's start);
(c) a record viewed without them: the cursor over a reachable tile the arrow. **Recommended (a)**,
as MCL-Q36's (notes in the adventure and server lanes' inboxes, 2026-11-19). Meanwhile none is
written (no reach, no guarded tile, no army, no guards: `stub: MCL-Q37` in `h3_map_view::engine`'s
hover). Blocks nothing until M4 T4 plays a record's walks.

**Partly answered** (the user, 2026-12-04, at E24 M5 T11d: the third hand test's missing attack
cursor beside the Royal Griffins): **(a) for the guarded tiles in play**, `cross-lane` in the server
lane's `h3-protocol`: the `Moves` answer names the reachable tiles a monster guards by their nodes
(`Moves::guarded`, protocol v109, from the engine's `AdventureState::guard_of`; h3-adventure
unchanged), play's reach carries them (`h3_map_view::reach::Reach::guarded`) and the cursor reads
them there in place of the start's facts. Still open: the costs over several days, another team's
army at level 0, a visited bank's guards, and a whole record's guarded tiles (a record holds no
answer).

#### MCL-Q38 — A shipped map's town list at a new game is not in the map's order (E24 M4 T3b2, a capture)

At a new game the original lists a player's towns in the map's order on every writer's map
(`lists-towns`, `status-kingdom`: indices 0 to 6), but Hoard's Red lists its Fortress (the game's
town 9) before its Castle (3) (`shipped-hoard`, `start-hoard`: `town_list = [9, 3]`), and Hoard
names no main town for Red; the engine's view lists them in its towns' order (3, then 9), as the
viewer does. Not read: how `setup_towns` 0x4CAA70 or the turn's start builds the list (the player
record's +0x40). Options: (a) read it in the original (the list's build at a new game and the
starting hero's town), then the client orders a record's list as the original does if the rule
needs only the map, else the engine's view gives the order; (b) keep the view's order and list the
difference where a comparison meets it. **Recommended (a)** at the task that first compares a start
with several towns of the viewer's (M4 T4's scripted games or M5). Meanwhile the view's order
(`stub: MCL-Q38`). Blocks nothing: the starts compared hold one town of Red's.

#### MCL-Q39 — A record's walk lacks each step's points and reveal (E24 M4 T4a1, a reading and a recording)

The original takes each step's points off after the step's animation and reveals the tiles
around the step's destination before it (`hero_move_step` 0x4805E0: `reveal_disk` 0x49D160 at
0x48106B, the animation at 0x48117A, the points at 0x481182; E24 design §5.12): the hero list's
movement bar falls at each step's end (`game-walk`: 1560, 1460, 1360, 1260, 1160) and the shroud
lifts at each step's first frame. A whole game's record holds one `MovementChanged` after the walk
(the points it left) and one `GameReveal` after the command's events (every tile the walk
explored), so a viewer playing it knows neither a step's points nor the tiles a step revealed.
Options: (a) the engine tells them per step: the adventure lane's `HeroStepped` (or a
`MovementChanged` after each step) with the points left, and the server lane's reveal folded per
step (the tiles each step explored, in the step's order); (b) the client derives them (the step
costs and the scouting radius: rules copied, not wanted, the user at T3b1's start); (c) a record
viewed without them: the walk's points shown at its last step and its whole reveal at its first,
the difference listed where a comparison meets it. **Recommended (a)**, as MCL-Q36's (notes in the
adventure and server lanes' inboxes, 2026-11-19). Meanwhile (c), played so since T4a2 (`stub:
MCL-Q39`; its gaps listed in `clients/map/timelines/game-walk-gaps.txt` and `game-day-gaps.txt`,
E24 design §5.13). Blocks nothing.

#### MCL-Q40 — A record's normal week and month carry no name (E24 M4 T4a1, a recording)

A normal week's message names the week and a normal month's the month (ArrayTxt 133 and 130 with
a name the original draws, `week_name` and `month_name` among the harness's forced rolls; E24
design §5.1), but the engine's `WeekStarted` and `MonthStarted` say only `Normal` (the wire's
`Week::Normal`, `Month::Normal`): a record holds no name to show. Options: (a) the engine draws the
name with the week's kind and tells it (the adventure lane: an index into the name list, no text;
its own stream, so the golden replays' other draws stay); (b) the client draws it, deterministic
from the game and the week (the viewer's own choice, never the original's); (c) a fixed name (the
list's first). **Recommended (a)**: the name is a draw of the original's game (its `week_creature` 0x6983FC
holds a normal week's number) and every client of one game must show the same; a note in the adventure lane's inbox
(2026-11-19). Meanwhile (b), played so since T4a2 (`stub: MCL-Q40`: the week's number less one
modulo the 15 names, the month's modulo the 10); `game-week` forces the original's draw to a name
and its frames list the difference (E24 design §5.13). Blocks nothing.

#### MCL-Q41 — A record's choice and offer carry no parts (E24 M4 T4b1, a record and a recording)

A treasure chest's choice shows both its parts before the answer (`chest_gold_or_experience`
0x4A6440: ADVEVENT 146 with the gold's and the experience's pictures, each with its amount; E24
design §5.4), but a whole game's record opens the decision without its view (`ChoiceOpened` and
`OfferOpened` name only the object; the server lane's `SRV-STUB-5`: the views of an offer, a
choice, a University and a hire dialog are not folded): the viewer learns the part taken from the
answer's gain and nothing of the other. Options: (a) the engine's events carry the decision's
view (a chest's gold and experience, the Arena's and a School's skills and price, an offer's
kind and price: what the observation's `Decision` holds), so the fold keeps it (the server lane,
SRV-STUB-5, with the adventure lane's events); (b) the client derives the other part (the
chest's experience the gold less 500 by the hero's Learning: a rule copied, not wanted); (c) the
part not taken shown without its amount. **Recommended (a)**; notes in the server and adventure
lanes' inboxes (2026-11-20). Meanwhile (c), played so since T4b1 (`stub: MCL-Q41`: `game-asks`'s
chest box shows the experience's picture with no amount; its frames list the difference, E24
design §5.14). The Arena's gain and Pandora's Box's rewards come from the answer's gains, which
the record holds. Since E24 M8 T3a (protocol v123, design-m8 §8.11) a record holds every
decision's view whole (the session's `GameDecision`, `SRV-STUB-5` lifted), the chest's untaken
part among them: the record player's use of it is what is left. Blocks nothing.

#### MCL-Q42 — A record's visit again to a once-per-hero object tells nothing (E24 M4 T4b1, a record)

A Learning Stone's or a Star Axis's second visit by the same hero shows its visited box
(ADVEVENT 144, 101; E24 design §5.3), and a Temple's, a bonus visitable's, comes as
`NothingGained { why: Visited }` in the record; but the once-per-hero objects (the hero's
`marks`, ADV-VIS-006: the Learning Stone, the Star Axis, the Tree of Knowledge, …) give no event
at a visit the mark refuses (the engine's `revisit` of both: an empty event list), and the fold
keeps no hero's marks after the snapshot: the viewer cannot tell such a visit from one that
gives nothing. Options: (a) the engine tells it as the bonus visitables' (`NothingGained {
Visited }`, the adventure lane), and the fold keeps the hero's marks; (b) the client tells a
visit with no event as visited (an inference from silence); (c) no box (the difference listed
where a comparison meets it). **Recommended (a)**; a note in the adventure lane's inbox
(2026-11-20). Meanwhile (c) (`engine::visits` tells the visited box once the event comes; no
scripted game visits one twice yet). Blocks nothing. **Widened by E24 M5 T9c1** (2026-12-03,
design §5.43): the Mercenary Camp, the Marletto Tower, the Garden of Revelation and the Library
of Enlightenment are such objects too (their visited boxes ADVEVENT 81, 40, 60, 67 wait for the
event), and the Library's refusal of a hero below level 10 (its level plus twice its
Diplomacy's, `h3_heroes::library_admits`; ADVEVENT 68) gives no event either: (a) would need a
reason of its own (say `NothingWhy::Refused`); the adventure lane's inbox told.

#### MCL-Q43 — A record does not tell another player's heroes' points: kind 5's hourglass (E24 M4 T4c, a record)

The original's status window of another player's turn (kind 5, `status_other_turn_step`
0x4536F0, E24 design §5.2) fills its glass by the computer's heroes' points: its value is 1 000
plus the sum of their maximum movement points, and each step raises the glass towards (value −
the points left) × 9 / value, so every player watches a computer's turn's progress. A viewer's
record holds no other player's heroes' points (`MovementChanged` goes to the owner alone), so the
viewer cannot fill the glass as the original does. Options: (a) the engine tells every viewer
the two numbers kind 5 shows (a computer's heroes' maximum points summed at its turn's start, its
points left at each of its commands' ends: what the original's hourglass already shows every
player), a protocol change (the adventure and server lanes); (b) the client fills the glass by
its own measure (the turn's seen steps); (c) the value 1 000 and no points left: the glass rises
one frame a step to its last (the comparisons list the difference). **Recommended (a)**; a note
in the adventure and server lanes' inboxes (2026-11-20). Meanwhile (c) (`stub: MCL-Q43` in
`h3_map_view::engine`'s played). Blocks nothing.

#### MCL-Q44 — A record does not tell a seen step's end the viewer does not see (E24 M4 T4c, a record)

The original draws another player's step when the viewer sees its start or its end tile or a
neighbour of either (`step_seen` 0x480000, design §5.2): a hero walking into sight is drawn
stepping out of the fog, one walking out of sight stepping into it. The engine's projection
(ADR-0016 point 6) leaves out a step's tile the viewer does not see (`HeroStepped`'s `from` or
`to` none), so the viewer has neither the step's direction nor its other tile. Options: (a) the
engine tells both tiles of a step the viewer sees by either end (the hidden tile is a neighbour
of one the viewer sees, and the original draws the hero there), amending ADR-0016 point 6 (the
adventure lane); (b) the client shows a step into sight as the hero appearing on its tile (no
animation, no time) and a step out of sight not at all, the hero left where it was last seen;
(c) a guessed direction. **Recommended (a)**; a note in the adventure lane's inbox (2026-11-20).
Meanwhile (b) (`stub: MCL-Q44` in `h3_map_view::turn::record_walks`). Blocks nothing.

#### MCL-Q45 — A record does not tell which of another player's heroes take a turn (E24 M4 T4c, a record)

A computer's turn selects each of its heroes in turn (`ai_hero_turn` 0x5261F0: the view centred
and drawn on one the viewer sees, even when it does not move, then its walk), and a second pass
over those with points left (design §5.2). A record holds the steps the viewer sees and nothing of
a hero that does not move or moves out of sight: the viewer cannot select those as the original
does (the view centred on a seen hero standing still). Options: (a) the engine tells each hero's
turn's start to the viewers that see the hero (an event of the AI's turn, the adventure lane; a
scripted game's heroes would need a command for it); (b) the client selects only the heroes the
record shows stepping, in the order they first step; (c) the client selects every seen hero of
that player in the kingdom's order. **Recommended (b)** for scripted games and records (a
script's turn has no AI order to tell); the difference listed where a comparison meets it. Built
as (b). Blocks nothing.

#### MCL-Q46 — A record does not tell which of another player's heroes takes an object without a step (E24 M4 T4c2, a record)

A computer's hero takes a pile or an artifact from beside without stepping when it already stands
next to it (`game-ai-boat`'s day 3: Blue's hero on (19, 12) takes the pile on (19, 11)): the
original selects the hero (the view centred on it, standing, turned to the object) and dissolves
the object off with the pickup's sound, as at a walk's end (design §5.16, §5.18). The viewer's
record holds only the command's `ObjectRemoved` (the type and the anchor): no step, no hero, so the
viewer cannot choose the hero, centre the view or turn it. Options: (a) the engine tells the visit
to the viewers who see it (the hero in `ObjectRemoved`, or an event of the visit with the hero and
the object; the adventure lane, a protocol change); (b) the client takes the player's one hero
standing beside the anchor (an inference; two beside it ambiguous); (c) the object taken off the
map as the next turn the record shows starts, the turn not shown (no time, nothing drawn; the
comparisons list the difference). **Recommended (a)**; a note in the adventure lane's inbox
(2026-11-21). Meanwhile (c) (`stub: MCL-Q46` in `h3_map_view::engine`'s played). Blocks nothing.

#### MCL-Q48 — A record does not tell an abandoned mine's resource (E24 M4 T5b2, a record)

An abandoned mine's flag box after its guards' battle is MINEEVNT's record by the mine's resource
(`visit_mine` 0x4A39A0, §5.6), which the original draws at the load (`battle-mine`: crystal, its
record 4). The engine imports an abandoned mine with the resource it draws, but the record tells
the viewer neither that resource (`ObjectFlagged` has the owner only) nor the mine's income. The
viewer shows the mine's subclass's record (7, "Abandoned Mine"), so `battle-mine`'s two frames with
MINEEVNT's box differ from the original's (design §5.21). Options: (a) the record tells a flagged
mine's resource (`ObjectFlagged` or the object's view; the adventure lane's, then the server
lane's wire); (b) the viewer reads it from the map file (impossible: the draw is the import's); (c)
leave the gap. **Recommended (a)**; the adventure lane's inbox told. Meanwhile the subclass's
record, *provisional*. Blocks nothing.

*Added at E24 M5 T6e3 (2026-12-01, play under Xvfb):* the meanwhile's box shows record 7's text
("an Abandoned Gold Mine … 1000 gold per day") over a wood picture: its picture type is the
resource, 7, which `message_box_picture` 0x4F4EB0 gives as `resour82.def`'s frame 7 (MCL-Q56);
the DEF holds 7 frames, and the DEF item's draw falls back to frame 0 (0x456940), as the
original's would. The original never passes 7 there (the load's draw: `battle-mine`'s record 4
and its crystal), so (a) removes it. Options meanwhile: (i) keep (as built); (ii) the gold picture
and its income, as record 7's text names (a guess at a resource; `battle-mine`'s two MINEEVNT
frames change, to be recorded again under Wine). **Recommended (i)** until (a).

#### MCL-Q49 — A record's battle on the map is not laid out as the original's (E24 M4 T5b2, a recording)

The battle the engine plays for a wandering monster or a mine's guards starts with the original's
stacks on the original's hexes (`battle-won`, `battle-mine`: the harness's `[[battle]]` `start`
equals the record's), but its obstacles are the engine's own draw: the original's `monster_battle`
0x4AC580 seeds the battle from the tile (248071 x + 276589 y + 310111 z + 155303), and on
`battle-won`'s grass it laid a pond, rocks and a stump where the engine's battle has a ridge and
rocks. So the switch's three frames of the battle's fade in differ (about 45 000 pixels each;
design §5.21). Options: (a) the engine draws a map battle's obstacles as the original does (the
battle lane's: the obstacle draw under the tile's seed); (b) leave the gap (the battle client's
comparisons start from its own situations). **Recommended (a)**; the battle lane's inbox told.
Blocks nothing.

#### MCL-Q58 — The view names no hero's facing (E24 M5 T3b, the hot seat's live start)

The hot seat sets each human's view up again at its turn from a snapshot of its view (design
§5.25). `GameObservation`'s `MapHero` names a hero's tile and boat but not the way it faces (the
original's hero +0x47, drawn by the map), so a view set up from a snapshot cannot draw a hero as
it last faced: a record's start assumes the new game's facing right, and the record player takes
later facings from the steps it sees. T3b keeps, per human, what its own window last drew of each
hero (`hot_seat::Left::facings`) and faces every other hero right; a hero that turned out of the
viewer's sight, or one first seen standing, is drawn facing right where the original draws its
facing. Options: (a) the engine keeps each hero's facing and the view shows it where it shows the
hero (`MapHero::facing`, the adventure lane's, protocol and import versions moved); (b) the host's
facings as built. **Recommended (a)** (facts first, the user at M5 T0); the adventure lane's
inbox told. Blocks nothing (no hero turns before T4's input).

#### MCL-Q59 — Play's boxes still take facts from the client (E24 M5 T4b, facts first)

In play (design §5.27) a visit's question and its answer come from the engine's decision and the
record, but some replies are still built from the client's tables or the map file, as M4's
recordings had them: the Warrior's Tomb's artifact's primary skills (`artifact_skills`),
Pandora's Box's text (read from the map file), the free creatures' count a dwelling's question
names. Some facts no event carries: a visit that changes only a once-per-hero mark tells nothing
(a visited Learning Stone, by a walk or by Space's revisit: no box where the original says it was
visited, `SRV-STUB-4`), where an added artifact lands (`SRV-STUB-7`). (Corrected at T4c: the
Tomb's morale lost is told, `OnceMarkChanged { bonus.morale: −3, held }`; the Redwood
Observatory's visit is told, `TilesRevealed { object_type, count }` with the command's
`GameReveal`.) Options: (a) take each from the record where an event carries it (a price paid,
the tiles revealed, a morale or a skill changed) and ask the engine lanes for the rest (a visit's
mark told, an object's text in its question's or find's event); (b) keep the client's tables and
the map's text for these replies. **Recommended (a)** (facts first, the user at M5 T0); the
adventure lane's inbox told. T4c's facts audit (design §5.29) built the client's part of (a): the
Tomb's morale, a Cartographer's price and tiles, the prices paid and losses, the objects taken,
the joined creatures' slots, the observatories' find and the Deity's week from the record; the
rest asked (MCL-Q61 to MCL-Q67). Blocks nothing.

#### MCL-Q63 — A monster's offer names no count (E24 M5 T4c, the facts audit)

`OfferKind::Join {}` and `JoinForGold { price }` name neither the creature nor the count the
original's box names to the visitor ("N ... for X gold", one's singular); the view gives the
monster's count word (ADV-FOG-006), so play's question names the word's first count
(`engine::visits::opened`, the client's thresholds `hover::SIZES`). Options: (a) the offer's view
carries the stack offered (creature, count), as the original tells the visitor; (b) the word's
first count (built). **Recommended (a)**; the adventure (the offer's view) and server lanes'
inboxes told. Blocks nothing.

#### MCL-Q64 — The view names no teams (E24 M5 T4c, the facts audit)

`GameObservation.players` holds each player's colour and whether it acts, so the kingdom window's
allies and enemies and the hint's teams come from the map file (`raw.teams`) in play. Options: (a)
a team per player in the view (`Player.team`: `h3-game` holds the teams); (b) the map file's teams
(built). **Recommended (a)**; the server lane's inbox told. Blocks nothing.

#### MCL-Q68 — The map client's own texts beside the common catalogue (E24 M5 T4c)

The screens' notices (design §5.28, `MCL-STUB-7`) are the client's own words: keys with no
original form whose messages a pack of the client's gives. The common catalogue's own texts
(`clients/text/keys.toml`, `en.json`) are pinned by the battle client's test
(`h3-battle-client`'s `text::tests::the_client_s_own_pack_gives_its_keys` lists every one), so a
`map.stub.*` key there fails it: a change to the client lane's crate. T4c put them beside it in a
folder of their own (`clients/text/map/keys.toml`, `map/en.json`, read by the map client alone;
*provisional*). Options: (a) keep the folder; (b) fold them into the common files, the battle
client's test widened (one line, a `cross-lane` change with the user's consent, or the client
lane's own). **Recommended (b)** at M5's review (one catalogue for translators); the client
lane's inbox told. Blocks nothing.

#### MCL-Q69 — A join names no slot (E24 M5 T4c, the facts audit)

A wandering monster's or a dwelling's creatures joined are told as `CreaturesJoined { hero,
creature, count }` with no `StackChanged`, so play puts them in the slot of their kind, else the
first empty one, by the client's rule (`timeline::joined`), the engine's own (ADV-MON-008) told
twice. Play takes the slots from `StackChanged` wherever the record tells it (`Gain::slotted`,
design §5.29). Options: (a) the engine tells the slot a join fills (`StackChanged` after
`CreaturesJoined`, or a slot in the event); (b) the client's rule (built). **Recommended (a)**
(minor); the adventure lane's inbox told. Blocks nothing.

#### MCL-Q70 — The last turn's warnings over the next human's cover (E24 M5 T5, a reading)

The turn's warnings are screen chat lines that live 20 s from their first draw and leave one per
view draw (`chat_expire` 0x553DF0); no view is drawn while a box is up, so the expiry box (up to
15 s) ages none of them, and the hand-over's cover draws the view, the chat's lines with it
(`view_draw_chat` 0x40F833): the expired player's last "<SYSTEM>:You have n seconds remaining in
your turn." lines (up to nine) stand over the next human's covered view and its "%s's turn." box
and into its turn (design §5.31, §5.32). Built as the original's meanwhile. Options: (a) the
original's; (b) the client empties the chat's system lines at a hot seat's hand-over, the
original's behind `--bugs original` for the comparisons. **Recommended (b)** (the lines tell the
next human of a clock that is not its own; a carry-over the cover's draw makes by accident).
Blocks nothing; T5's recordings show it (part four: `seat-clock`, eight lines on the cover after
the box's own close, four of them leaving in Blue's start's millisecond, its four view draws;
`seat-clock-ok`, all nine after an OK at once, each leaving at its own 20 s in Blue's turn).

#### MCL-Q71 — The start's boxes over the covered picture, on the clock (E24 M5 T5, a reading)

After the hand-over's box `player_turn_start` 0x4CC7D0 runs the scenario's tests and the timed
events (0x4CC816 to 0x4CC83F) before it redraws the screen (0x4CC899), so their boxes open over
the covered picture still on the screen (the minimap and the buttons drawn since, the resource
bar blank until 0x4CC87F), and with the week's box and the days-left box on the new turn's clock
(`turn_timer_start` 0x4C78F0 comes first; the cover's box itself is outside it, survey
`E16-timer-survey.md` §8) (design §5.31). Built as the original's meanwhile. Options: (a) the
original's; (b) the client redraws the screen uncovered before the start's boxes, the original's
behind `--bugs original` for the comparisons. The clock's part is the host's (`GameClock`, the
server lane's), not asked here. **Recommended (a)** (the map stays hidden until the player has
read its events: harmless, arguably as meant). Blocks nothing. Recorded (T5 part two,
`seat-timed-event`): the event's box opens in the start's millisecond after the cover's wait,
over the covered view with the minimap and the buttons drawn and the lists empty, but the
resource bar already shows the amounts with the event's gold added (not blank: its resources
redraw the bar); the clock's part not recorded (an unlimited turn).

#### MCL-Q72 — The hand-over's sounds (E24 M5 T5, a reading)

`covered_view_new_week` 0x4CA840 fades the music and plays `NewWeek.wav` at every hand-over, on
any day; its covered draw builds the date's window (`status_window_date`, kind 1), whose build
starts `newday.wav` in the same millisecond (not on a week's first day), and the start builds it
twice more (MCL-Q30); on a week's first day `NewWeek.wav` at the cover and `newweek.wav` or
`newmonth.wav` again with the week's box; after OK `wait_for_sample` holds the start until
`NewWeek.wav` (5 758 ms) ends or 4 s pass, cutting it (design §5.31). Built as the original's
meanwhile. Options: (a) the original's; (b) the client plays `NewWeek.wav` alone at the cover (no
`newday.wav` under it; the wait kept), the original's behind `--bugs original` for the
comparisons. **Recommended (b)** (as MCL-Q30: the date's window under the cover is an accident of
the view's draw calling the chooser). Blocks nothing. Recorded (T5 part two): on an ordinary day
`newday.wav` four times a hand-over, once with `NewWeek.wav` (5 759 ms) under the cover and three
times in the start's millisecond (not twice); on a week's first day none, the week's box sounding
`NewWeek.wav` again (`newweek.wav` is the same sample) or `newmonth.wav` (4 784 ms); an OK in
`NewWeek.wav`'s first 1 759 ms starts the turn 4 000 ms after its release, a later one at once.

#### MCL-Q73 — The cover with one human left (E24 M5 T5, a reading)

The hand-over's test is `begin_humans` 0x699274 above 1: the humans the game was begun or loaded
with, written at a game's begin and load only (its 18 references), never at a defeat. So a hot
seat down to one human (the other defeated) still covers its view and asks "%s's turn." at each
of its turns (design §5.31). Built as the original's meanwhile. Options: (a) the original's; (b)
the client covers only while two humans or more are in the game, the original's behind `--bugs
original` for the comparisons. **Recommended (a)** (harmless, rare, one box a turn; the host knows
its seats either way). Blocks nothing; no recording planned (a defeat in a hot seat to stage).

#### MCL-Q74 — The previous day's date window under a quick hand-over's cover (E24 M5 T5, a recording)

A human's start asks the date's window for 3 000 ms; the hand-over's covered draw builds that
window only when another kind shows (`status_window_date` 0x415FD2). So a human who ends the turn
within those 3 s (a hot seat's player with nothing to do) hands over a cover that keeps the
previous start's window, stepping on: `seat-new-day-quick` shows "Day 1" over a resource bar dated
day 2, and no `newday.wav` under the cover; the next start builds it with the new day (design
§5.31). Built as the original's meanwhile. Options: (a) the original's; (b) the client builds the
date's window afresh at every cover (the new date, its first frame, its sound as MCL-Q72 decides),
the original's behind `--bugs original` for the comparisons. **Recommended (b)** (the window names
the wrong day on a screen whose bar names the right one; an accident of the chooser's test, as
MCL-Q72's). Blocks nothing; recorded (`seat-new-day-quick`).

#### MCL-Q76 — The hot seat's turn timer: from the turn's passing or from the cover's start (E24 M5 T5 part five, a build)

The original starts a hot seat's human's turn timer after its cover's box and the wait
(`turn_timer_start` 0x4C78F0, design §5.31, §5.32): the expiry's box (up to 15 s), the cover and
its box take none of the next human's time. The session's clock starts the next human's timer at
the turn's passing (`crates/h3-protocol/src/session/game/clock.rs`: End Turn accepted, or the
system actor's end of a turn out of time), so in play the expiry's box and the cover counted
against the next human. Built (*provisional*, the lane's adapters only): play's host holds the
clock it feeds the session (`HotSeat::elapse`) from the turn's passing to the next view's timer
start on the screen (`play::Kept`), so the session and the view agree. Options: (a) as built, the
host's hold; (b) a session option of the server lane's, a hot seat's timer started at the seat's
acknowledgement of its turn (a request in its inbox), the hold dropped; (c) the session's as it is
(no hold: the cover's time is the next human's). **Recommended (a)** while play is in-process (the
host owns the clock it reads in), (b) once a network game's hot seat or a server-hosted one needs
the same. Blocks nothing.

#### MCL-Q77 — A turn's warning silent while a hero walks (E24 M5 T5 part five, a recording)

`chat_system_message` 0x553960 plays `timeover.wav` unless the chat's last sample still plays
(`sample_query` with 4); the step sound loops on the same sample (category 0's: a step's start
stops what played there), so a warning given while the selected hero walks is silent once an
earlier warning's sound played (recorded, `seat-clock-walk`: 58 199's "1 second" shown, no sound,
the walk's `horse02.wav` looping since 57 300) (design §5.32). Built as the original's meanwhile
(`Sound::stepping`). Options: (a) the original's; (b) the client plays every warning's sound, the
original's behind `--bugs original` for the comparisons. **Recommended (b)** (the last seconds'
warnings are the ones a walking player needs; the silence is an accident of the shared sample).
Blocks nothing.

#### MCL-Q78 — A looping track's kept place: does the original ever resume it? (E24 M5 T6a, a reading)

`music_thread` 0x59A830 keeps a looping track's place under its name when it fades out
(`music_positions` 0x69FEC0) and, opening that name again, sets the stream there
(`AIL_set_stream_position` at 0x59AAF7) before `AIL_start_stream` (0x59AB2F); E24 M2 T6a2 built the
viewer's music so (a track asked for again resumes where its last fade began: `h3_map_client::audio`,
E17 design §8.2's common model too). T6a's reading of MCL-Q47 (design §5.33) found the terrain's track
opened again after a battle with the place kept when the combat music began, yet the user heard it
start from its start (the M4 hand test's part 4). Miles' `AIL_start_stream` likely rewinds the stream
(inferred: Panda3D's Miles wrapper starts a stream normally, then skips to a place), so the kept place
may never take effect anywhere (a town's screen left, a terrain crossed and crossed back, the focus
regained through `music_resume` 0x59AC00). Options: (a) as heard: every looping track the thread opens
starts from its start (the client's kept places dropped, the map's and the common model's, the latter
with the client lane); (b) as read: the place kept and resumed, only a battle's return from the start
as heard; (c) (b) until the user listens once more in the original (a town left after half a minute;
a terrain crossed and crossed back within its track), then (a) or (b). **Recommended (c)**: one
listening settles it. At T6a the return from a battle asks for the terrain's track again (`Cue::Again`), but
it still comes back at its kept place: (b)'s "from its start" needs a request that forgets the place,
additive in `h3_ui::music` and the battle client's `HostSound` (the client lane's; `MCL-STUB-11`).
Blocks nothing.

#### MCL-Q79 — A defended battle's result window in another human's colours (E24 M5 T6b, a recording)

When a computer attacks a human's hero in a hot seat, the cover's box carries the defender's crest
and the battle's panel the defender's colours, but the result window (a victory or a defeat, the
defender's) is framed in the colours of `viewing_player`, the highest human colour, and the screen
behind it after the return is that player's view (recorded, `seat-defend-hero`, `seat-defend-level`:
Red defends, the window's frame Blue's; design §5.34). The level-up after it takes the defender's
colours again. The same cause shows the defender the viewing player's view after the return, so a town or a garrison the computer takes is seen changed only on the defender's next turn (`seat-defend-town`, `seat-defend-garrison`). Options: (a) the original's (the window matches the computer's turn's screen behind
it, drawn for the viewing player); (b) the defender's colours for the result window, the original's
behind `--bugs original` for the comparisons. **Recommended (a)** (cosmetic: the window's text names
the defender's hero and outcome; the frame follows the screen it is drawn on, as every window in a
computer's turn does). Blocks nothing; T6c built (a) meanwhile (`Ground::view_as`). T6c also draws the cover's box framed in the viewing player's colours (Blue's), inferred from this reading and not yet checked against a kept frame of the box.

#### MCL-Q80 — A human's guarded mine announced as a "garrison" (E24 M5 T6b, a reading)

A computer attacking a human's mine that holds guards fights the mine's owner and army
(`visit_mine` 0x4A3B52), and `adventure_battle`'s cover names the defender by its kind: a town 49,
a hero 50, else 430 "garrison" (0x4AE1ED): so the box reads "Red's garrison is under attack!" for a
mine (design §5.34). Options: (a) the original's word; (b) a mine's own word (none in the original's
texts: a new text). **Recommended (a)** (the mine's guards are its garrison; a new text is not the
original's). Blocks nothing.

#### MCL-Q81 — The palette's first step after a battle's return (E24 M5 T6c, a comparison)

After a battle's return to the map, the first animated-palette step (the water) comes 20 ms after
the return in the `battle-*` sequences, but 30 ms (`seat-human-hero`) and 50 ms (`seat-human-town`)
after it in a hot seat's (and the water's frames after a defended battle's return depend on the
palette's phase at 0, varying run to run: `seat-defend-town`, `-garrison` at 16 860 and 17 040).
The viewer keeps one rule. Options: (a) keep the differences as listed gaps until a reading of how
the battle and the harness's write-back advance `palette_tick_time`; (b) fit a per-kind offset to
the recordings now. **Recommended (a)** (a fitted offset without the reading may be the harness's
timing, not the original's). Blocks nothing.

#### MCL-Q82 — The timeline's `walk` group at a hot seat's start and after unseen moves (E24 M5 T6c, a comparison)

At a hot seat's turn start the original's walking-hero group differs from ours: Blue's first start
keeps it, Red's day 2 sets it; and after a computer's moves following a defended battle (which no
human sees) it differs again. (Narrowed at E24 M5 T8, F4, R4-3: the End Turn button under Red's
hand-over cover, greyed in the original and enabled in ours, 479 px in every `seat-defend-*`, was
our bug, a computer's turn in sight not told to the cover: fixed, `paint::computers_told`; the
frame check against the kept screens confirms it where they exist.) Options: (a) list them as gaps
until `next_player_turn`'s start selection (0x4CCAB4) is read; (b) copy the recorded groups per
case now. **Recommended (a)** (one reading settles the cases). Blocks nothing.

#### MCL-Q83 — A scripted game's computer recorded as a human (E24 M5 T6c, a comparison)

A sequence's engine game is scripted (`h3 adventure run`, `h3-server record`), and every player of
it is recorded as human, so the battle record of `seat-defend-*` says both sides are human and our
panel greys Auto Combat for Red's battle, while the original (Tan a computer) leaves it enabled
(the remaining 1 476 px of `seat-defend-town`'s battle frames). Setting Tan's `human = false` in
the replay is ignored by `h3-server record`. Options: (a) an option of the server's (or the
adventure CLI's) record that keeps a scripted player a computer, asked of that lane, then the four
sequences' frames again; (b) keep it a listed difference until E31's computers take their turns
(MCL-STUB-5) and play's defended battle is recorded from a real computer. **Recommended (a)** (small,
additive, and the comparison is then exact). Blocks nothing.

#### MCL-Q85 — A bank's win names its strongest guard (E24 M5 T6e2, play)

A creature bank's, Dragon Utopia's or a search kind's win tells ADVEVENT 34 ("Having defeated the
%s, you discover %s.", `bank_battle_reward` 0x4ABDC0, the banks' survey §6) with the name of the
guard of the highest AI value (creature +0x40; singular when the guards counted one) and the reward
listed; play has the reward from the record's events, but nothing the view holds names the guards
beaten (no rules table in play: the creatures' AI values are one), and the list's four helpers are
not read (built as the hints' lists: ", ", GENRLTXT 142, a quest's "%d %s"). Options: (a) the
engine's event of the bank's reward (or the battle's end) names the strongest guard and whether
they counted one; (b) the client names them by the battle's first defending stack; (c) the word
for creatures (GENRLTXT 44), built meanwhile (`finds::bank_won`, *provisional*). **Recommended (a)**,
and the list helpers read at the record player's recording of a bank (T6e3 or later); the adventure
lane's inbox told. Blocks nothing.

#### MCL-Q86 — A timed event's negative amount at 0 or below (E24 M5 T8, F4, R4-8; recordings)

A hot seat's cover shows the map's timed events' boxes over the covered picture (MCL-Q71), each
adding its resources as it opens (`Loop::hand_events`, `saturating_add`): an event that takes more
than the player holds leaves a negative amount in the resource bar. `map_timed_events` 0x4CD910 is
not read for a floor (recordings only: play shows no timed event yet, `MCL-STUB-8`). Options: (a) as
built (no floor); (b) a floor at 0. **Recommended:** read the floor first, then (b) if it is there;
(a) meanwhile. Blocks nothing.

#### MCL-Q87 — A walk stopped by the player mid-way (E24 M5 T8's checkpoint, the user's hand test)

In the original a key or a click during a hero's walk stops it after the current step, and only
the tiles walked are revealed (the user, part 5 of the M5 kit). The engine takes a walk as one
command (`AdventureCommand::MoveHero` with the whole path) and applies it whole before the client
draws a step, so play cannot stop it, and a walk's reveal is the whole path's at once. Options: (a)
play sends a walk a tile at a time (each step a command; the user: stutters under network latency);
(b) **the user's direction (2026-12-02):** a walk stays one command, carrying a tick rate (the
hero's walking speed); the server streams each step's result to the client as it is due, and the
client may cancel the remaining steps at any time (the engine's state then the walked steps': the
steps and the cancel recorded so that a replay is the same), each step's points and reveal told
as it comes (MCL-Q39 (a), so the reveal no longer comes whole at the walk's first step, the user's
other finding); (c) input ignored during a walk (the walk always finishes). **Recommended:** (b),
designed by the adventure lane (the command, the steps' and the cancel's place in the state and
the replay; a headless game keeping today's whole walk) and the server lane (the streaming and its
clock), asked in their inboxes; (c) in play meanwhile (`MCL-STUB-24`). Blocks nothing in M5.

#### MCL-Q88 — A path past today's reach (E24 M5 T8's checkpoint, the user's hand test)

The original shows a path to any tile the hero can reach, its steps past today's movement points
in red, and keeps it as the hero's destination for the next days. Play asks the engine for today's
reach only (`GameQuery::Moves`, `h3_adventure::Reach`: the tiles with points left), so a click
beyond it shows the arrow and nothing else (`h3_map_view::reach`). Options: (a) the engine answers
a path to any reachable tile with the day each step falls on (the adventure lane's search, its
inbox); (b) the client searches itself (the costs a rules table: not wanted, M5 T0). **The user
(2026-12-02): (a), asked of the adventure lane.** Meanwhile today's reach only. Blocks nothing.
**Built** (the adventure lane's F4, 2026-12-05): `GameQuery::Route`, protocol v111 (ADV-MOV-012;
the destination the client's, kept through a save, the user); for the map client lane to use and close.

#### MCL-Q92 — The Swan Pond's points during its box (E24 M5 T9c2, a recording)

The Swan Pond (`visit_object`'s case 14, inline at 0x4A8BB1) sets the hero's points left to 0
before its box and calls no `hero_list_update`: the hero list the step's end drew keeps the
points the step left (the movement bar of 1 600 in `find-swan-pond`) while the box shows; only
after it `visit_and_update`'s redraw (0x4AAB15) and the step's end's test (0x40913E) show 0,
Move Hero and Next Hero off. The other movement objects add their points after their box and
redraw the list (`hero_list_update` with −1, 1, 1): nothing stale there (design §5.44).
Options: (a) the original's: the bar during the box the step's points; Part A cannot build it yet
(its facts at 0 lack the step's cost: the live part's reach is empty until a path is made), play
would need the engine's points before the visit (MCL-Q39); (b) the client's: the drained points
shown at the step's end, the original's behind `--bugs original` for the comparisons once (a)
can be built. **Built (b)'s drawing** for want of (a)'s facts: the bar 0 from the step's end
(the recording's points there, after the visit), then 0 and both buttons off at the box's close
as the original; `find-swan-pond`'s two frames under the box differ by the bar alone (134
pixels, recorded). **Recommended (b)**: the stale bar shows points the hero no longer has, a
redraw the handler leaves out, no rule. Blocks nothing.

#### MCL-Q93 — The Sirens' experience under a level limit (E24 M5 T9c3, a reading)

The Sirens' box (ADVEVENT 132, `visit_sirens` 0x4A59F0) prints what `sirens_losses` returns,
before `hero_gain_experience` gives it; under a scenario's level limit that call lowers the
experience to the cap (`hero_gain_experience` 0x4E33B0), so the box can tell more experience
than the hero gets. The engine tells the experience given (`GainExperience`, under the limit),
which play's box prints. Options: (a) the original's: the box tells the losses' worth, which
needs it from the engine (an event field, the adventure lane's); (b) the client's: the box
tells what was given. **Built (b)** (the engine's number; Part A's recordings have no limit).
**Recommended (b)**: the box's number is the gain it announces. Blocks nothing.

#### MCL-Q95 — A focus regained replaces the track asked for (E24 M5 T11c, a reading and a model)

`music_resume` 0x59AC00, at a regained focus, asks for the track the music's thread opened last
again, the pending one replaced. A focus lost and regained between a request and its opening (the
0.9-second fade-out of the track playing) so brings the old track back for good: the combat
track asked after a battle's start sound gives way to the map's for the whole battle (the third
hand test heard the map's track through a battle; this is the one way the model reproduces it,
design §5.51), as the menu's track stayed under play's first cover after the shell's focus blip
(§5.48). Options: (a) the client's profile keeps a pending track the one to come (a sound slip,
fixed as MCL-Q90's answer says), the original's as read; (b) both as the original. **Built (a)**
(`h3_ui::music::Music::focus`). **Recommended (a)**. Blocks nothing.

#### MCL-Q96 — Every battle of play opens alike (E24 M5 T11c, a reading)

`battle_start` draws its start sound (`battle%02d.wav`, `random(1, 8) - 1`) and its combat track
(`combat%02d`, `random(1, 4)`) for each battle (E17's reading). Play's battles and a record's take
`Source::seed` 0 (`battles::Battles::of`), so `h3_view::sound::opening` gives every one the same
sample and `COMBAT04`. Options: (a) a seed per battle (the battle's own from the engine, or the
battles hosted so far), the opening then varied as the original's, the tracks asked ahead from it;
(b) as now. **Built (b)**. **Recommended (a)**. Blocks nothing.

#### MCL-Q100 — A map's computer-only colour is a human's seat on the server (E24 M8 T4b, a reading)

A map names for each colour whether a human may play it (the import's `PlayerSetup::human`,
ADV-Q27's answer); the original's scenario screen never lets a human take a computer-only colour.
The server's whole game makes every colour of the map a human's seat (`whole::MapOffer::build`, E16
M5 2a, before computer players existed); since T4b its creator may name colours the computer's
(protocol v132), any colour. Options: (a) the server builds a computer-only colour as the
computer's whatever the creator names (no seat), and refuses naming a colour only a human may
play; (b) as now: the creator's choice alone. **Built (b)**. **Recommended (a)**, with T7's
network scenario screen, which shows the original's choices. Blocks nothing (Judgement Day's
Purple: named by the runner).

#### MCL-Q105 — The hall's marks on another player's turn are the current player's treasury's (E24 M8 T5b2c3b, a reading)

On another player's turn the original's hall (`town_hall_run` 0x5D27B0, no test of the turn) marks
each slot paid or not by the **current** player's treasury (`hall_dialog_fill` 0x461190,
`current_player` at 0x46175D: the player whose turn it is, not the town's owner), so a viewer
watching another human's turn sees that player's means against its own town's buildings; Build
stays greyed (`build_dialog_owner_test` 0x5D5AE2). The client's view holds only the viewer's
treasury (another's is no fact of its view, `docs/06-security.md`), and the engine's offer
(`GameQuery::TownOffer`) answers by the asking player's own. Options: (a) as built: the viewer's
own treasury (a harmless deviation: nothing can be built then); (b) the original's, the server
answering with the current player's treasury (a leak of another player's means). **Built (a)**
(design-m8 §8.27). **Recommended (a)**. Blocks nothing.

#### MCL-Q108 — Enter on the map with nothing open moves the view (E24 M8 T5b2c4b, a recording)

The first recording of `chat-typing` pressed Enter on the adventure map with no box open and the
chat edit closed: the view moved from (14, 0, 0) to (−5, −4, 0), the whole view drawn again (not
read: `adventure_key_down` 0x408C40's Enter, scan code 0x1C; the selected hero at (4, 4) would put
the view's middle on it). The viewer does nothing there (`Action::BoxKey` with no box open,
*provisional* since E24 M4 T1a); the sequence was recorded again without that Enter. Options: (a)
read and build it, a task of its own (a reading and a recording; the window's Enter then the map's
too); (b) leave it as the viewer's own. **Recommended (a)**. Blocks nothing.

#### MCL-Q109 — The wait for another's level-up reseeds the game's generator from the clock (E24 M8 T6b3, a reading)

A network game's attacker waiting for the defender's level-up (`adventure_battle` 0x4AE3DA, design-m8
§8.38) shows GENRLTXT 472 over a creature walking in place, drawn by `network_wait_run` 0x556BA0
from the game's own generator after `set_random_seed(clock_ms)`: `random_between(0, 111)`, again
while it is 54 or 55 (the Devils). It reseeds the generator the game's draws use on that machine
alone (the defender's is not), an original oddity of no effect here (the server owns every game
draw); the creature is the client's own pick. Options: (a) as built: drawn from the window's own
clock among the same 110 creatures, a different one each run (the window's check keeps it); (b) a
pick from the client's seeded picks (`Hosted::picks`: the same creature for the same game); (c) one
fixed creature. **Built (a)**, as the original's meanwhile. **Recommended (a)**. Blocks nothing.

#### MCL-Q122 — The address's line says "your" address (E24 M8 T7c, a mapping)

Stage 2's line under TCP/IP is GENRLTXT 460, "Your IP Address:" and the machine's own address, for
the other players to type into Search. With our server the address to pass on is the server's, so
the line names the server it dialed under the original's words. Options: (a) the original's text
with the server's address; (b) the client's own words ("Server:" and the address); (c) no line.
**Recommended (b)**. Built (a) meanwhile.

#### MCL-Q123 — The address's line only at the first TCP/IP (E24 M8 T7c, a reading and a recording)

The original makes the line's item once a dialog (`multiplayer_tcp_start` 0x5113F0) and hides it
with stage 1; nothing shows it again, so after Cancel and TCP/IP again there is no address
(`net-stages`, `second`). Options: (a) as the original's; (b) shown each time (fixed).
**Recommended (b)**: a slip with no effect on play. Built (a) meanwhile (`Multiplayer::address_line`).

#### MCL-Q124 — The connection types disabled without a name, but not at the opening (E24 M8 T7c, a reading and a recording)

`multiplayer_session_list_draw` 0x50F0F0 disables Hot Seat, IPX, TCP/IP, Modem and Direct Connect
while the name's edit is empty; it runs at each key the edit takes and at a stage's change, not at
the opening. So the dialog opens with them enabled and an empty name, and they go once a name was
typed and removed, or after a stage 2 left without one (`net-stages`, `unnamed`; E27 §6.2 took it
for Wine's DirectPlay). Options: (a) as the original's; (b) enabled always; (c) disabled at the
opening too. **Recommended (a)**: harmless, and a name is a character away. Built (a), in both
profiles (E27's client kept them enabled).

#### MCL-Q125 — The last session of a list longer than twelve is never shown (E24 M8 T7c, a reading)

The list shows twelve rows and its bar gets the sessions less twelve as its ticks (0x50F9DE, 0x511632),
one short of the shell's other lists (the rows less the shown ones, plus one), so the last session
cannot be scrolled to. Options: (a) as the original's; (b) one tick more (fixed). **Recommended (b)**:
a server can hold more than twelve games, and the hidden one can be the one looked for. Built (a)
meanwhile (one constant: `sessions::UNREACHED`).

#### MCL-Q126 — What Search does with a server's games (E24 M8 T7c, a mapping)

The original joins the first session it finds at the typed address, at once. A host's machine has
one; a server has many, or none yet. Options: (a) Search opens that server's list in stage 2, for
this run, and the player picks, or hosts there; (b) the first open game joined at once, GENRLTXT 463
without one. **Recommended (a)**: with (b) nobody could host on a server they searched. Built (a).

#### MCL-Q127 — A game that cannot be opened closes the dialog with no word (E24 M8 T7c, a reading and a recording)

After the Host dialog's OK a failure to open the session ends the whole Multiplayer dialog with no
box (`multiplayer_dialog_click`'s Host; `net-host`, `open-refused`). On our server that is a refusal
(too many games, a drain, no rules for hosts' maps). Options: (a) as the original's, the reason on
standard error; (b) Join's failure box (GENRLTXT 456, an error connecting) with stage 2 staying.
**Recommended (b)**. Built (a) meanwhile.

#### MCL-Q128 — No connection: the dialog closed, or Search left (E24 M8 T7c, a mapping)

GENRLTXT 459 means the machine's own network layer failed, and the original then closes the dialog.
Ours means the configured server is down. Options: (a) the box, then stage 2 stays with Host and
Join disabled, so that Search can name another server; (b) the dialog closed as the original's (a
player whose configured server is down could never search another). **Recommended (a)**. Built (a).

#### MCL-Q130 — A newcomer re-seats everyone while the host's options are closed (E24 M8 T7d, a reading)

In the original an arrival gives the newcomer the first free colour only while the host has the
advanced options open; with them closed every player is seated anew by the slots' order
(0x58A1AC, `scenario_players_init` 0x584C40), so the colours the host gave by the flags are lost,
the towns and heroes chosen with them. The server does so (protocol v152). Options: (a) as the
original's; (b) the newcomer alone seated, always. **Recommended (b)**: a slip that undoes the
players' choices without a word; one condition on the server. Built (a) meanwhile.

#### MCL-Q131 — Who answers the ping typed in the chat (E24 M8 T7d, a mapping)

GENRLTXT 73 typed alone asks the other machines for the time; each that answers shows a line with
its player's name and the round trip. Our clients talk to the server alone, so one answer comes.
Options: (a) one line under this player's own name with the round trip to the server; (b) the same
under a word for the server; (c) the server passes the ping to the others and each answers.
**Recommended (b)**: it says what was measured; the word is the client's. Built (a) meanwhile.

#### MCL-Q140 — Where the lines of the wait at Begin show once the game began (E24 M8 T7e, a reading)

MCL-Q117 (a) keeps the chat lines that come while the guests wait at Begin and shows them once the
wait ends. A refused Begin ends it on the scenario screen, whose chat shows them. A game begun ends it
on the map, and the original empties the chat as the scenario screen closes (0x587C0C), so its map
starts with none. Options: (a) the wait's lines alone open the map's chat; (b) the whole setup's
chat goes on there; (c) none, as the original's. **Recommended (a)**: nobody has seen these lines
yet, everyone has seen the others. Built (a).

#### MCL-Q146 — How a seat's own lost connection shows (E24 M8 T8, a design)

The original's machine that loses the session shows GENRLTXT 329 and ends (design-m8 §8.49). Over a
server the seat can come back within the grace, so the client dials again by itself. Options: (a)
one line in the chat (in a battle, its log) at the loss and one at the return, the view living on
with its commands refused meanwhile, tried until the server refuses or the player leaves; (b) a
modal box with a Cancel over the map while it tries; (c) the original's: the box, the game left.
**Recommended (a)**, a deviation (texts of the client's own). Built so meanwhile (T8a, §8.50).

#### MCL-Q147 — A new host's and a lost session's messages are thrown away in a battle (E24 M8 T8, a reading)

The original's battle loop (0x474427) frees every network message but five: 1015 (this machine the
new host) and 1076 (the session lost) that come in a battle do nothing. A machine cut off there
fights on against nobody; a host gone from its own turn is never repaired when the new host was
fighting. Options: (a) not reproduced: our client dials again inside a battle as on the map, and
the server is the host; (b) the original's: nothing done in a battle. **Recommended (a)**: a
hang, state-corrupting in effect, which the project always fixes.
Built so (T8a).

#### MCL-Q152 — A battle whose other human leaves (E24 M8 T8, a reading)

The original: the attacker gone, GENRLTXT 416 and the whole turn undone and played again by the
computer; the defender gone, GENRLTXT 417 and the battle won by its "retreat". The server plays the
leaver's side on by its battle computer (after its battle clock or the hand-over), nothing undone:
its journal only grows, and a leaving cannot take a won turn back. Options: (a) the server's as it
is, the leaving told in the battle's log (470); (b) the defender's hand-over ends the battle as its
retreat (417); (c) (b) and the attacker's turn undone (416). **Recommended (a)**: no one gains or
loses by a leaving but the leaver. Built so.

#### MCL-Q171 — A hero with many spells waits for its turn over a server (E24 M8 T8a)

The aims need each castable spell's targets from the server's rules, a query each; a server closes a
connection past twenty messages a second, so the client sends ten a second. A hero with twenty
castable spells can act two seconds after its turn began (the same in the battle client, E17). In the
original no such wait exists. Options: (a) as it is; (b) one message that asks a turn's targets whole
(a protocol change: a new query and its answer), no wait; (c) the client's pace raised near the
server's limit, which an operator may lower. **Recommended (b)**, small, with the next protocol
version of the server lane. Built meanwhile: (a).

#### MCL-Q174 — Three winners' names in a network game's lost box (E24 M8 T8b, a reading)

`team_names_text` 0x4F1460 joins the winning team's names (its players not defeated) for the lost
box of a special goal in a network game (GENRLTXT 633, 635, …): two as "A & B"; from three on ", "
while the names joined are fewer than their count less two, then ", & " for the last **two** joints:
"A, & B, & C" where "A, B, & C" was meant (an off-by-one). Options: (a) the original's; (b) the last
joint alone ", & ". **Recommended (b)** (a text's slip, no rule). Built (a) meanwhile
(`h3_map_view::ending::Words::team`).

#### MCL-Q177 — A seat that drops and joins again and again (E24 M8 T8b7)

Each drop and each return of a seat is told to the others (`SeatAway`, `SeatBack`: a chat line
each). A player who does it on purpose is held only by the join's own limits: about twenty rounds a
second from one address (two of its 40 messages a second each), where its typed lines are held to
three a second. Options: (a) as it is, every change told at once; (b) the server tells one seat's
changes at most once a second, the last state told late if it changed meanwhile; (c) the client
shows a seat's lines at most once in some seconds. **Recommended (a)** until somebody meets it, then
(b): it costs the session a deadline of its own. Built (a).

#### MCL-Q172 — A choice open when a seat comes back to another view (E24 M8 T8a)

After a server's restart, or with a client that kept only its seat's token, the map opens anew. A
question the game holds open then (a level-up's two skills, a chest, a School) has no box, because
the view lays one out only at the visit it saw. The original has no such case: its lost machine never
comes back. Options: (a) as built: answered at once with its closing answer, the level-up with its
first offer, so the player loses the choice; (b) the box laid out at the view's start, the choice the
player's (the timeline takes a question with no visit before it). **Recommended (b)**, with the
closure or after it: rare, but a skill chosen by nobody is felt for the whole game. Built meanwhile:
(a) (`MCL-STUB-58`). Blocks nothing.

#### MCL-Q167 — The expiry's box stands over the viewer's next turn (E24 M8 T9, the review list's item 14)

"Your time has expired." stands until its OK, at most 15 s (the original's: `dialog_default_proc`
0x4F0FC0), and holds the view's End Turn. On a server the turn is over already: with quick opponents
(the computers) the viewer's next turn comes in the same second and its minute runs under the box, 45
of 60 s left in the runs to a player who does not press OK. The original has no such case: its next
player's turn begins only at the box's close. Options: (a) as the original's: its OK or 15 s, the
time the player's to lose; (b) the viewer's next turn, a battle or the game's end closes it, as they
close every other open screen (MCL-Q104 (b)), but not before it stood 3 s: at once it would only
flash; (c) as (b), at once. **Recommended (b)**. Built: (a). Blocks nothing.

#### MCL-Q168 — A turn's time runs while the view still shows what came before it (E24 M8 T9, the review list's item 14)

A server starts a turn's timer as the turn before ends. The viewer's screen may still show the
others' walks (the server's computers move all at once, the view plays them step by step at Enemy
speed), or the result window of a battle between two players (the original's pause holds through
it): that time comes off the player's turn, and a long enough queue of walks takes all of it (the
expiry's box then opens as the turn begins). Options: (a) as built: the time runs; (b) the server
waits for the seat's word that its view began the turn (the walks shown, the result window closed),
at most 15 s: a small message on the wire and a bound in the server's rules (`cross-lane`, a new
protocol version); (c) the client alone: once the viewer's turn came the walks left are shown at
once, the heroes at their ends; the result window's time still counts. **Recommended (b)**: nothing
of the others' moves is lost to the eye, and the bound keeps a slow or hostile seat from holding the
game; (c) until then if walks are felt to cost much in the hand test. Built: (a). Blocks nothing.

### Map client sub-lane 1, E24 M6 (`MCL-Q200` to `MCL-Q299`)

The sub-lane `map-client-sub1`'s questions (`docs/08-work-process.md`, "Sub-lanes"), counted
from MCL-Q200.

#### MCL-Q200 — The map's creature dialog names a stack of one by the plural (E24 M6 T1b1, a recording)

The map's creature dialog takes the creature record's plural (+0x18) for its name whatever the
stack's count (`creature_dialog_create` 0x5F3D44; recorded at T1b1 part two, `army`: a lone
Beholder shown "Beholders"), where the battle's names its stack by the count (the singular for
one, E17 design §12). Built as the original's (`h3_map_view::creature::of`, in both profiles).
Options: (a) the original's everywhere; (b) the client names the stack by its count as the
battle's dialog does, the original's behind `--bugs original` for the comparisons. **Recommended
(b)** (the same dialog names by the count in battle; one creature named in the plural reads as a
slip). Blocks nothing.

#### MCL-Q201 — The army dialog's status line over the portrait and the OK (E24 M6 T1c1, a reading and recordings)

`garrison_dialog_hover` 0x5D05F0 (design §6.3) writes no status text over the hero's portrait
(only the hero screen's mode): the line shows the town manager's buffer (+0x144) again, the last
text any garrison logic wrote, so a stack's text stays (recorded: `hover-portrait`), and a first
hover over the portrait would show a text left from an earlier town screen or exchange. Over the
OK it tests the town screen's Exit (0x7800), never this dialog's OK (0x7802): the text is emptied
as over the background (recorded: `hover-ok`). Built as the original's within the dialog, the
buffer starting empty at each opening (`h3_map_view::army`). Options: (a) as built; (b) the
portrait's own text (TCOMMAND 13, "View Hero", the town screen's) and the OK's none, the
original's behind `--bugs original` for the comparisons. **Recommended (a)**: both are harmless,
and the buffer kept across screens is no fact the client holds. Blocks nothing.

#### MCL-Q202 — The split dialog's bound on the source by the target's last stack (E24 M6 T1c2, a reading)

`split_dialog` 0x449E90 (design §6.3, the army dialog's mode 5) sets m₁, the least the source
keeps, to 1 when the keep-source flag is set and the source's army holds one stack, **or when the
keep-target flag is set and the target's army holds one stack** (0x449F99 to 0x449FB8); m₂, the
least the target takes, to 1 by the second test alone. The army dialog passes the hero's bar's
flag 1 and the group's 0, so a split from the group into a hero who holds a single stack must
leave at least one creature in the group: the group's whole stack cannot be split into an empty
slot of such a hero (a move does it: the group has no protected stack). Built as the original's
(`h3_map_view::split::bounds`; the engine's `Split` keeps a creature on each side anyway, so the
bound only narrows the bar). Options: (a) as built; (b) m₁ by the source's test alone, the
original's behind `--bugs original` for the comparisons. **Recommended (a)**: harmless (a move
does what the bound forbids) and the meeting (M6 T4) passes the same flags. Blocks nothing.

#### MCL-Q205 — A held artifact dropped past the backpack's end leaves a gap (E24 M6 T3c2a, a reading and a recording)

`hero_give_backpack_artifact` 0x4E2F90 (design §6.12), given the place pressed, writes the artifact
into that entry when it is empty, without moving it down: a helm dropped on the third place of an
empty backpack sits at index 2 with two empty entries before it (recorded: `worn-to-backpack-gap`,
the original's third place shown, the first two empty). The array keeps the gap: the next
artifact given with −1 fills its first empty entry, the arrows rotate it along, the shown places
follow the array. The engine's backpack keeps no gaps (HER-ART-002, a list), so ours puts the
artifact at the backpack's end (`Manage::Artifact` to the index past the last): the same artifacts
in the same order, drawn at the first free place. Options: (a) as built, the recording's
difference listed; (b) the engine keeps the original's array with its gaps (the adventure lane's
hero model; every reader of the backpack); (c) the client draws the gap it saw made until the
screen closes (a client's memory of a place the engine does not hold, lost at the next opening).
**Recommended (a)**: a slip of the original that changes no rule (the same artifacts carried),
and the engine is the authority on the backpack. Blocks nothing.

#### MCL-Q206 — The spell points' most is not drawn again after an artifact's move (E24 M6 T3c2a, a reading and recordings)

An artifact picked up, dropped or swapped on the hero screen draws the primary skills, morale and
luck again (`hero_screen_redraw_stats` 0x4E16D0) but not the spell points' text, which only
`hero_screen_refresh` 0x4E1A50 draws (at the opening, a formation's or the tactics' click, the
creature dialog's close, another hero's screen): picking up a Knowledge artifact leaves "20/20"
where the hero's most is 10 (recorded: `held-worn`, `held-hover`). Built as the original's (the
text kept across the moves until a refresh, `h3_map_view::hero::Open::refresh`). Options: (a) as
built in every profile; (b) the text drawn again after each move, the original's behind `--bugs
original` for the comparisons. **Recommended (b)**: a stale number misinforms the player, and
the engine's facts hold the right one. Blocks nothing.

#### MCL-Q207 — The meeting's backpacks are not drawn again after a portrait's hero screen (E24 M6 T4b2a, a reading and recordings)

A portrait pressed in the meeting opens that hero's screen (`hero_screen_show` from 0x5B00DB,
design §6.17); at its close the meeting draws morale and luck again and, after the left button's
press, the primary skills, the armies and the worn positions (`swap_screen_refresh`), but never
the backpacks and their arrows (`swap_backpack_refresh` 0x5AF150 is not called): an artifact moved
into or out of the backpack in the hero screen leaves the meeting's backpack as drawn before
(recorded: `portrait-stale`, the ring put into the backpack shown gone from the hand and absent
from the backpack). After the right button's press (which opens the screen too, MCL-Q208) the
primary skills, armies and worn positions stay as they were as well (`portrait-stale-right`).
Built as the original's (`h3_map_view::meeting::Open::refresh`, in every profile). Options: (a) as
built; (b) the whole screen given again at the return, the original's behind `--bugs original`
for the comparisons. **Recommended (b)**: a stale backpack hides an artifact the hero carries, and
a press on its place then shows or moves another than the one drawn. Blocks nothing.

#### MCL-Q208 — Two harmless turns of the meeting's presses (E24 M6 T4b2a, a reading and recordings)

(1) The four primary skills' pictures in the middle of the meeting are shared by both heroes, but
their box (`hero_primary_skill_box`, 0x5B05BC) is the visited hero's: its picture's caption shows
the visited hero's value, not the visitor's (recorded: `rpress-primary-icon`); the numbers beside
them give each side's own. (2) A portrait takes either button: the right button's press opens the
hero's screen too, not a held box (recorded: `rclick-portrait`; the hero screen's own portrait
shows the biography). Both built as the original's (`h3_map_view::meeting::pressed`). Options: (a)
as built; (b) the pictures' box the visitor's or none, the right press on a portrait nothing (or
its biography held), the original's behind `--bugs original` for the comparisons. **Recommended
(a)**: neither misinforms (the numbers are beside the pictures, the screen opened is the hero's
own). Blocks nothing.

#### MCL-Q209 — The meeting's selection frame lost at an arrow's click (E24 M6 T4b2b, a reading and a recording)

The meeting's army selection frame (`TradeSel.pcx`) is no item: `swap_army_frames` 0x5AEDC0
draws it over the window after a left press and at Split's click. A backpack arrow's click
(`swap_button_click` 0x5B10D0) and a right press's question's yes (`swap_worn_click` 0x5AF689)
draw the window whole without it, so the stack stays selected (Split enabled, the next press its
move) with no frame (recorded: `select-arrow`). Related: a carried artifact's pick-up does not
reset the selection (`swap_backpack_click`), a worn one's does, so a stack may stay selected while
an artifact is held (the army's presses take nothing until it is dropped). Both built as the
original's (`h3_map_view::meeting::Open`, design §6.18). Options: (a) as built; (b) the frames
drawn again after each whole redraw and the selection reset at every pick-up, the original's
behind `--bugs original` for the comparisons. **Recommended (a)**: the selection still works and
the next press shows what it did; nothing misinforms for long. Blocks nothing.

#### MCL-Q210 — The meeting's status line hidden after every press (E24 M6 T4b2b, recordings)

The meeting's status line (items 122, 123) lies under the chat's edit 300 (`swap_screen_create`:
the last item, the line's picture `TStatBar.pcx`, empty outside a network game's chat). Every
left press's end draws the window whole (`swap_manager_proc` 0x5B0611), as do Split's and the
arrows' clicks, a right press's yes and the modal creature dialog's run: the edit then covers the
line's text until a mouse move over another item draws items 122 and 123 again
(`swap_screen_hover`); a move within the pressed item writes nothing (the window manager's last
item). So after a press the line shows empty (recorded: `pick-worn`, `held-hover-same`,
`view-keep`; eleven recordings first differed there). Built as the original's (`Open`'s cover).
Options: (a) as built; (b) the line's text kept after a press (the edit not drawn over it), the
original's behind `--bugs original`. **Recommended (a)**: harmless, the next move writes it.
Blocks nothing.

#### MCL-Q211 — OK gives a held artifact to the visitor, whoever it was taken from (E24 M6 T4b2b, a reading and recordings)

`swap_manager_close` 0x5AED20 gives an artifact still on the cursor at OK to the visitor
(`hero_give_artifact`: its first worn position that takes it, else its backpack's end), whichever
hero it was picked up from: one of the visited hero's carried artifacts held at OK changes hands
(recorded: `close-held`). Between two of the player's heroes this is a move the screen allows
anyway; in a hot seat the pick-up's owner test passes for a team-mate's hero
(`swap_worn_click`, `swap_backpack_click`: the viewer's team), so a team-mate's artifact held at OK
would go to the visitor (the engine refuses a take from an ally's hero, GAM-TEM-003: T4b3's to
show). Built as the original's for the player's own heroes (`h3-map-view meeting`, play's T4b4).
Options: (a) as built, an ally's artifact (T4b3) given back to its own hero instead; (b) every
held artifact given back to the hero it was taken from. **Recommended (a)**: the original's
outcome for the player's heroes, no exploit through the engine. Blocks nothing. Since T4b3b
(design-m6 §6.19) nothing is taken from an ally's hero, so a held artifact is always one of the
player's own and (a) and (b) agree but for a hot seat's team-mate (MCL-Q214).

#### MCL-Q214 — A hot seat's team-mate's hero at a meeting: the original lets its things be taken (E24 M6 T4b3b, a reading)

The meeting's owner tests (`swap_army_click` 0x5AF31F, `swap_army_move` 0x5B0E4F,
`swap_worn_click` 0x5AF711 and 0x5AF8AC, `swap_backpack_click` 0x5AF9E6) take in a hot seat
(`game_type` 3) the viewing player's **team** in place of the viewing player: there a human
team-mate's stacks are selected and moved, swapped or split onto, and its artifacts picked up and
swapped, as one's own. The engine refuses every take from an ally's hero (GAM-TEM-003,
`AllyHero`), so play treats every ally's hero as a computer ally's: gifts alone (design-m6 §6.19;
recorded against a computer ally only). Options: (a) as built, gifts alone for every ally (the
engine's rule, one for all games); (b) the engine lets a hot seat's team-mates take from each
other's heroes at a meeting (`cross-lane`, a rule the engine would need to know the game's kind
for); (c) (b) behind an option. **Recommended (a)**: a hot seat's team-mates share one screen and
can each give, and the engine knows no game kind. Blocks nothing.

#### MCL-Q215 — The meeting's background keeps `trade2.pcx`'s own colours with an ally (E24 M6 T4b3b, a recording)

At a meeting with an ally's hero the original sends the viewing player's colours to the dialog
(0x5AE7E9); `dialog_send_to_items` 0x5FEDE0 stops at the first item of id 0 that takes the
message, and the arrow `trarrowr.pcx` (added after the background, design-m6 §6.16; its
picture's subtype 13 answers 1 at 0x4505B6) is that item and has no player colours, so the
background shows `trade2.pcx`'s own (blue) whoever views it (recorded: `ally`). Between two own
heroes no arrow stands in the way and the background takes the viewer's colours. Not read:
whether a cached `trade2.pcx` keeps the colours an earlier screen gave it. Options: (a) copy, as
built (`meeting::of` leaves the background uncoloured with an ally, design-m6 §6.19); (b) fix:
the viewer's colours always; (c) an option. **Recommended (a)**: harmless, and the recordings
match. Blocks nothing.

#### MCL-Q255 — A reward's combination question comes before the box that shows its part (E24 M6 T6h, a reading and a recording)

`grant_rewards` 0x49FA90 (Pandora's Box, an event) gives each artifact as it lists it for the box
it is still gathering, and `hero_give_artifact` 0x4E3070 asks SoD's assembly (GENRLTXT 733) inside
the gift: the player is asked to assemble a combination before the box says which artifact the
reward gave (recorded, `game-gain-box`; design-m6 §6.48). Every other visit asks after its box.
Options: (a) the original's order; (b) the question after the reward's artifacts' box, as at every
other visit, the original's for the comparisons only. **Recommended (a)**, as built: the box
names the combination, nothing is lost by either answer, the hero screen's right press assembles
later, and the order is what players of the original know. Blocks nothing.

### Map client sub-lane 2, E24 M7 (`MCL-Q300` to `MCL-Q399`)

The sub-lane `map-client-sub2`'s questions, counted from MCL-Q300.

#### MCL-Q301 — The Mana Vortex's first second with the fifth guild (E24 M7 T1a1, a reading)

With the Mage Guild 5 standing the Dungeon's Mana Vortex loops its frames 10 to 19, but its
counter starts at 0 like every piece's, so for the screen's first nine steps (1.35 s) frames 0
to 9, the guildless vortex's, are drawn over frame 10 (`town_screen_piece_draw` 0x5C2FF0;
`E24-design-m7.md` §7.2). VCMI 1.7.5 starts the counter at 10. To be seen in T1b's recording.
Options: (a) the original's; (b) the client's profile starts at 10, the original's for the
comparisons (`h3_render::Bugs`, E17's decision on drawing bugs). **Built** as (b) once T1b shows
the slip (as (a) if it does not show). **Recommended (b)**. Blocks nothing. **T1b1** (design §7.12):
the stills of a Dungeon with the fifth guild hold the counter at 7 at 1 050 ms (`dungeon-all`,
`dungeon-portal`): the slip is in the original's state; its frames are compared at T2.

#### MCL-Q302 — A town's name read as a format (E24 M7 T2b, a reading)

The town screen writes the town's name into its name item through `c_sprintf` with the name as
the format (`town_screen_load` 0x5C6870; `E24-design-m7.md` §7.6, §7.15): a `%` in a name a
map gives would be read as a conversion (its text cut, or an argument's bytes shown). A display
slip with no effect on play, unreachable from the shipped maps' names as far as seen; no still
reaches it. Options: (a) ours writes the name as it is always (as built); (b) ours writes it as it
is, the original's conversion behind `--bugs original` for the comparisons (`h3_render::Bugs`, as
MCL-Q8, Q12). **Recommended (a)** (a conversion's output depends on the stack's bytes: nothing to
compare it against); for M7's review list. Blocks nothing.

#### MCL-Q310 — The Thieves' Guild's tactic line (E24 M7 T6b1, a fact)

From level 3 the original shows each column's tactic, ArrayTxt 169 to 172 by the player's ai_type
(+0x34: Warrior, Builder or Explorer for a computer, drawn at the new game; Human for a human) at
(251 + 66 c, 452) (design-m7 §7.41). The engine tells none (`TWN-STUB-18`, lifted with E13's
computer play). Options: (a) the client shows "Human" for a player the view marks human
(`Player::human`, public) and leaves a computer's line empty until the engine tells it; (b) every
line empty until then; (c) the engine tells the tactic now (a human's and a stand-in for the
computer's) — the town lane's, protocol +1, `cross-lane`. **(a) built** meanwhile (T6b3; play's at
T6b4). **Recommended (a)** until `TWN-STUB-18` is lifted, then the engine's. Blocks nothing;
noted in the town lane's inbox.

#### MCL-Q314 — A Conflux's Marketplace shows no button to its Artifact Merchants (E24 M7 T6e3, a reading and a recording)

The market window's screens 0 and 1 show the button to the merchants' screens only in a Tower or a
Dungeon (`market_resources_redraw` 0x5EAAE1, `market_transfer_redraw` 0x5EB2D3), though a Conflux's
17 is the Artifact Merchants too: from its Marketplace the merchants are not reached, from the
merchants' own click one leaves to screens 0 and 1 and cannot come back (recorded:
`conflux-merchants`; `E09-trades.md` §2.2; design-m7 §7.73). A slip of the window with no effect on
the rules (the merchants' building opens the same window). Options: (a) the original's in every
profile (as built: `h3_map_view::market::town_buttons`); (b) the button shown in the client's
profile, the original's for the comparisons (`h3_render::Bugs`), as MCL-Q217 (b). **Recommended
(b)**: the button is the engine's own screen (its window offers the purchase there) and the
player's click saved; **(a) built** meanwhile. Blocks nothing.

#### MCL-Q315 — The Artifact Merchants on another player's turn: the stock is in no view (E24 M7 T6e3, a fact)

The original opens a town's merchants on another player's turn (design-m8 §8.25: no test of the
turn), and MCL-Q103 (a) lets such a window open read-only. The engine tells the merchants' stock
only inside the open `Decision::Market`, which a player has in its own turn alone, so the client
has nothing true to show then (the Freelancer's Guild's window needs nothing hidden and is built
read-only from the view). Options: (a) `GameQuery::TownScreen`'s answer tells the stock of an own
(or visited) town whose merchants stand with a visitor there, on any turn (the town lane's,
protocol +1, `cross-lane`; the prices by the engine's own rates on it), then the window opens
read-only as the guild's; (b) the click does nothing, as built (`MCL-STUB-209`); (c) the window
opens on screen 3 (the hero's artifacts, all in the view) without the purchase's. **Recommended
(a)**: what the original shows, and no player learns more than at its own turn; **(b) built**
meanwhile. Blocks nothing.

#### MCL-Q320 — The town list keeps the town a Castle Gate left (E24 M7 T6e4, a reading and a recording)

`town_castle_gate` 0x5D8480 changes the screen's town without writing the list's place
(`town_screen_list_place` 0x6AAA50, which the opening and the three switches write), so after a
jump the town list's gold frame stays on the town the hero left; its slot then does nothing (the
place is already it), the slot of the town shown loads that town again, and Up and Down step from
the town left, until a switch by the list sets the place again (design-m7 §7.78; recorded,
`gate-jump`: the frame on Ashford's slot under Briarwood's and Elmgrave's screens, Ashford's slot
dead at 2 300, Down to Briarwood at 2 550). Harmless, but the way back to the town just left needs
two switches. Options: (a) the original's everywhere (built); (b) the client's profile moves the
frame to the town shown (and the list's top so that it shows), the original's for the comparisons
(`h3_render::Bugs`); (c) an option. **Recommended (b)** (a slip no player can want, one line in the
model). Blocks nothing.

#### MCL-Q321 — Split's mode on at a change of town ends the original (E24 M7 T6e4, a reading and a run)

A switch by the list and a Castle Gate's jump clear the selected bar (+0x12C, `town_screen_load`
0x5C6D1D) and keep Split's mode (+0x1C4) on; the load's `town_screen_refresh` then reads the
selected bar's army for the split's frames (0x5D54B0 to 0x5D54BF) from the address 0 + 0x6C: an
access violation, so a stack selected, Split clicked and a town changed ends the game (run under
Wine by a switch: the page fault at 0x5D54BC, read of 0x6C, at the load's millisecond). Ours cannot
follow it: the mode ends with the selection at the load (built, both profiles; before, ours kept it
on after a switch, with nothing selected). Options: (a) as built; (b) another state the user
prefers (the mode kept, waiting for a stack). **Recommended (a)** (a crash is always fixed). Blocks
nothing.

#### MCL-Q325 — An ally's hero's visit boxes in a hot seat (E24 M7's leftovers, R8 (a), a reading)

At a town's opening (and an entry's, a build's, a hire's visit) the original shows each visit's
box but the Vortex's to the hero's owner when that player is human here (`town_visit_buildings`
0x5BD9FD, 0x5BDAB1 and on): in a hot seat Red, opening its own town with its human ally Blue's hero
on the entrance, sees Blue's hero's Stables, Wall of Knowledge, Academy, … boxes (and the Academy's
level-up). The engine tells a hero's changes to its owner alone (`docs/06-security.md`), so Red's
view shows none of them (the Vortex's box is the town's owner's, told by its own town's flag, and
shows: design-m7 §7.84), nor does Blue's later view. Options: (a) as built: none, the view hides
an ally's hero's gains; (b) the hot seat's host lends the ally's own events of the command to the
screen (the machine holds both seats; a server's seat never), the boxes as the original's; (c) the
engine tells a team's players the visit's gains (a change of `docs/06-security.md`, the town
lane's). **(a) built.** **Recommended (b)** if the user misses them, else (a): nothing is lost to
the players' rules, Blue's hero has its gains either way. Blocks nothing.

#### MCL-Q326 — The Thieves' Guild on another player's turn (E24 M7's leftovers, T6E-3, a fact)

The town's Tavern opened on another player's turn (a server's game) has its Thieves' Guild button
enabled, and the original opens the guild with no test of the turn (0x5D7BE0 to 0x5D7C2C; the
player's own count of Taverns). The engine answers `GameQuery::ThievesGuild` only while the
viewer's turn runs or its tavern decision is open (TWN-TAV-007, `TWN-Q18` decision 119;
`docs/06-security.md`), so the button does nothing. Who may ask the guild, and when, is a security
rule: the guild ranks every player's treasury, heroes and strength as they stand, and asked at any
moment of another's turn it would tell each of that player's purchases and battles as they happen
(a script could poll it; the original's window is a snapshot a hand opens). Options: (a) the gate
stays; the client disables the button then, as the other controls of MCL-Q103 (a) are; (b) the
engine answers the waiting viewer the guild as it stood at the end of its own last turn; (c) the
engine answers at any time, as the original does. **Meanwhile:** the button as the original's,
nothing opens, `MCL-STUB-215`. **Recommended (a)** (no new thing told; the original's window is
lost on another's turn only). (b) and (c) are the town lane's and change `docs/06-security.md`.
Blocks nothing.

### RMG lane (`RMG-Q<n>`)

#### RMG-Q6 — E30 increment 2's checkpoint, increment 3's cut

Increment 2 is built (`docs/epics/E30-log.md`, T2a to T2e). Costs in % over the census's two-player cases, lower
is better, the original 15.2.

1. **The search beyond ADR-0032's point 4.** The point names a search on an estimate alone; the engine's ends
   with a descent judged by the map step 2 really draws. (a) Keep it and add a sentence to the point; (b) take
   it out: 8.4 for 6.5 at the same instructions, one module less. **Recommended (a);** in until answered.
2. **One try a map** by default, the setting kept (point 3 stays): at the same instructions one is as good as two
   and better than four. (a) One, as set now; (b) four as first planned. **Recommended (a).**
3. **The budget** holds per size, not per map: single maps take up to 4.2 times the original's instructions,
   where it floods a map ours keeps as land. (a) As it is; (b) per map: no search left on L with two levels, 0.7
   to 2.2 points lost on others. **Recommended (a).**
4. **The sea with normal water** (decision 13: 20 % on every map). Of the original's maps 54 % have next to none,
   40 % over 30 %. Of 55 maps each, those that look unlike the original's (it: 1) and those without a sea (it: 29):
   (a) the rule as built: 8 and 9; (b) the zones' size at most 0.7: 2 and 19; (c) each map draws whether it has a
   sea (chance 60 %, then a target of 45 %), dry ones kept dry by their sizes: 5 and 30, the original's mix and nearly
   its rim. (a) and (b) keep a rim of water one cell wide along the map's edge unless step 2 is changed for
   objective maps (five lines). **Recommended (c),** if about half of the maps may have no sea.
5. **Increment 3's cut.** (a) The borders' repair, then the search's next step: in the lab 6.1 → 3.8 → 3.3 %, the
   maps with a teleport 22 → 23 → 14 %, for 2 to 2.5 % more instructions to step 6; (b) the repair alone; (c)
   none, on to phase 2. (a) and (b) let objective maps differ in step 2, which ADR-0032 keeps as the original's: a
   sentence there. **Recommended (a).** With it: a river the original's step cannot finish (about 2 in 3 500
   maps) is left out on objective maps, not the map refused; the room for gates between levels a preset's value,
   on; a small weight for equal starts once the repair is in.
6. **Phase 1's closing thresholds** (the epic, increment 3): **recommended** a census cost of at most 4 %, every
   template and every weighted objective better than the original's over all, the budget as in 3.

Increment 4's own questions (the look's measure as a gate, the seven balance measures and their weights) are in
the records on `e30/look` and `e30/balance` and are asked at its refinement. **Blocked:** increment 3.

### Town lane (`TWN-Q<n>`)

#### TWN-Q53 — A seen hero's id tells its tavern history (E09 T92b, a reading)

A hero's id (`HeroId`) is its place in the game's store of heroes, not its type: the build gives the
map's heroes and prisoners theirs, then the main towns' heroes by player, then the map's customised
types'; every other record is made when its type is first offered (`tavern::record_of`): at the
fills, player by player (`tavern::fill`), and at a hire's replacement (`hire.rs`). Every viewer that
sees a hero learns its id (`HeroHired`, `PrisonerFreed`, another player's hero's view: its
"identity", `docs/06-security.md`), so the id of another player's hired hero tells whether it is
that player's starting hero, or in whose tavern and at which fill or hire its type was first
offered: a part of the taverns' draws that the security rules keep from every other player ("the
fills are told only as their offers, never their draws"; another player's tavern heroes "never").
The original's hero records are by type, so its ids tell nothing. Found when MCL-Q309 (b) was
narrowed at E09 T92b (the guild names a best hero's id only where the game's looks give it a look
of its own). Options: (a) the ids by type at the build: every type's record (or at least its id)
made at the build in type order, so an id tells only its type (every state hash moves; the
replays, bot reports and the env's encodings re-recorded; the pool and record code in
`town/pool.rs`, `tavern.rs`, `hire.rs` and `setup.rs` touched); (b) the views name a hero by a
per-viewer handle the projection assigns (larger: every event and view that names a hero, and the
commands); (c) leave it: the leak is the order of first offers alone, of no use to a human and of
little to a learning agent. **Recommended (c)** now, with (a) when the hero store is next
reworked (a state-hash change anyway). Blocks nothing.

### HotA lane (`HTA-Q<n>`)

(no open questions)

### WoG lane (`WOG-Q<n>`)

(no open questions)

### Web lane (`WEB-Q<n>`)

(no open questions)

## Answered

Answered questions are history, kept out of the start-of-session reading. Read one only when a doc, a code comment or a queue entry cites its id (`git grep '<id>' -- docs`). The id's prefix says where it is; when a question is answered, move its entry from "Open" above to the **top** of that file (each lane edits only its own file, so lanes working at once never touch the same lines):

| Prefix | Answered entries |
|---|---|
| `BAT-Q` | [`lanes/battle/QUESTIONS-ANSWERED.md`](lanes/battle/QUESTIONS-ANSWERED.md) |
| `ADV-Q` | [`lanes/adventure/QUESTIONS-ANSWERED.md`](lanes/adventure/QUESTIONS-ANSWERED.md) |
| `SRV-Q` | [`lanes/server/QUESTIONS-ANSWERED.md`](lanes/server/QUESTIONS-ANSWERED.md) |
| `AI-Q` | [`lanes/ai/QUESTIONS-ANSWERED.md`](lanes/ai/QUESTIONS-ANSWERED.md) |
| `CLT-Q` | [`lanes/client/QUESTIONS-ANSWERED.md`](lanes/client/QUESTIONS-ANSWERED.md) |
| `MCL-Q` | [`lanes/map-client/QUESTIONS-ANSWERED.md`](lanes/map-client/QUESTIONS-ANSWERED.md) |
| `TWN-Q` | [`lanes/town/QUESTIONS-ANSWERED.md`](lanes/town/QUESTIONS-ANSWERED.md) |
| `HTA-Q` | [`lanes/hota/QUESTIONS-ANSWERED.md`](lanes/hota/QUESTIONS-ANSWERED.md) |
| `WOG-Q` | [`lanes/wog/QUESTIONS-ANSWERED.md`](lanes/wog/QUESTIONS-ANSWERED.md) |
| `WEB-Q` | [`lanes/web/QUESTIONS-ANSWERED.md`](lanes/web/QUESTIONS-ANSWERED.md) |
| `Q<n>` (numbered) and the decisions from before the lanes | [`adr/answered-questions.md`](adr/answered-questions.md) (shared; changed in a `shared/` pull request) |
