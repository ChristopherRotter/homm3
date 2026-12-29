# Open questions

Questions waiting for the user. Agents add new ones here (context, options, recommendation, what is blocked). When answered, record the decision (ADR or doc) and move the entry to the top of its lane's `QUESTIONS-ANSWERED.md` (table at the end of this file).

Since Phase 0 (2026-10-07) every lane adds its questions here with a lane id that counts per lane: `BAT-Q1`, `ADV-Q1`, `SRV-Q1`, `CLT-Q1`, `MCL-Q1`, `TWN-Q1`, `AI-Q1` (`lanes.toml`); the numbered ids (`Q55`) stay. A new entry goes under its lane's block at the end of the "Open" section, as `#### <CODE>-Q<n> — title` (blocks keep concurrent lanes from editing the same lines).

## Open

### Q2 — Project name and crate prefix

The repo is `homm3`; crates use the provisional prefix `h3-`. "Heroes of Might and Magic" is a trademark of its owner; a public project name should probably avoid implying endorsement. Decide before first public release; renaming later is cheap but not free.

**2026-10-24 (Q59):** asked before the repository goes public, the user had no preference: it goes public as `homm3` with the prefix `h3-`, and the README says the project is not affiliated. A later rename stays possible (it then also moves links and forks).

**2026-12-21 (SRV-Q42):** `homm3` and `h3` stay for the 0.x releases; the name is decided before 1.0 or before clients are published. *Replaced by the next day's answer, since the first release holds the client.*

**2026-12-22 (the user, with E22's questions):** **the project gets a name of its own before the first release.** The links' scheme and the player's folder follow it (CLT-Q190, answered the same day). **Open: which name.** An agent may prepare suggestions; the choice is the user's. Not chosen: the working names for every 0.x.

This entry **stops the first release, the server's part too**: `packaging/release/names.sh` lets nothing be published while its heading stands here. It looks at this file only, not at the code, so **the entry moves to the answered ones only in the pull request that has renamed**:

- **the links' scheme**, `h3` today: `link::SCHEME` in `clients/crates/h3-client/src/link.rs`, **letters only** (a Linux desktop that `xdg-open` does not know refuses one with a digit); beside it there the desktop entry's file and name, Windows' description (`OURS`), and the words in `h3-client`'s help and in `packaging/client/README.txt`. The links of E21 and E28 take the same scheme;
- **the player's folder**, `homm3` today: `APP` in `clients/crates/h3-battle-client/src/folder.rs`, and where the help and the package's README name it;
- **what a download is called**: the archives and the image (`homm3-server-…`, `homm3-client-…`, `packaging/`), the texts that call `homm3` and `h3` working names (`README.md`, `CHANGELOG.md`);
- **the copyright line**, "the authors of homm3" today: `LEGAL_NOTICE` in `crates/h3-server/src/version.rs` and in `clients/crates/h3-battle-client/src/version.rs`, and the program's words in `packaging/notices.toml` (`test_licence.py` holds the three together).

With the name the user also says whether the repository (its address stands in the downloads' check), the programs (`h3-server`, `h3-client`) and the crates' prefix `h3-` are renamed. Those can come later at a smaller price (a registered link and an installed service name the program's file); the first two cannot: a renamed folder leaves settings, saves and account keys behind, a renamed scheme every link.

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

(no open questions; next SRV-Q48)

### AI lane (`AI-Q<n>`)

(no open questions; next AI-Q107)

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

#### MCL-Q86 — A timed event's negative amount at 0 or below (E24 M5 T8, F4, R4-8; recordings)

A hot seat's cover shows the map's timed events' boxes over the covered picture (MCL-Q71), each
adding its resources as it opens (`Loop::hand_events`, `saturating_add`): an event that takes more
than the player holds leaves a negative amount in the resource bar. `map_timed_events` 0x4CD910 is
not read for a floor (recordings only: play shows no timed event yet, `MCL-STUB-8`). Options: (a) as
built (no floor); (b) a floor at 0. **Recommended:** read the floor first, then (b) if it is there;
(a) meanwhile. Blocks nothing.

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

#### MCL-Q127 — A game that cannot be opened closes the dialog with no word (E24 M8 T7c, a reading and a recording)

After the Host dialog's OK a failure to open the session ends the whole Multiplayer dialog with no
box (`multiplayer_dialog_click`'s Host; `net-host`, `open-refused`). On our server that is a refusal
(too many games, a drain, no rules for hosts' maps). Options: (a) as the original's, the reason on
standard error; (b) Join's failure box (GENRLTXT 456, an error connecting) with stage 2 staying.
**Recommended (b)**. Built (a) meanwhile.

#### MCL-Q130 — A newcomer re-seats everyone while the host's options are closed (E24 M8 T7d, a reading)

In the original an arrival gives the newcomer the first free colour only while the host has the
advanced options open; with them closed every player is seated anew by the slots' order
(0x58A1AC, `scenario_players_init` 0x584C40), so the colours the host gave by the flags are lost,
the towns and heroes chosen with them. The server does so (protocol v152). Options: (a) as the
original's; (b) the newcomer alone seated, always. **Recommended (b)**: a slip that undoes the
players' choices without a word; one condition on the server. Built (a) meanwhile.

#### MCL-Q174 — Three winners' names in a network game's lost box (E24 M8 T8b, a reading)

`team_names_text` 0x4F1460 joins the winning team's names (its players not defeated) for the lost
box of a special goal in a network game (GENRLTXT 633, 635, …): two as "A & B"; from three on ", "
while the names joined are fewer than their count less two, then ", & " for the last **two** joints:
"A, & B, & C" where "A, B, & C" was meant (an off-by-one). Options: (a) the original's; (b) the last
joint alone ", & ". **Recommended (b)** (a text's slip, no rule). Built (a) meanwhile
(`h3_map_view::ending::Words::team`).

#### MCL-Q181 — The map's music under a battle's opening tune (E24 M8, the second look; a reading)

The user heard the other turn's tune under the battle's opening tune and expected it to fade as the tune
starts. In the original it plays on: `battle_start` asks for the fight's music only when its tune has ended
(at most 10 s), and that request fades the old track (0.9 s; design-m8 §8.53). So for whoever attacks, whom
a computer attacks and the attacked side of a network game; only a hot seat's cover fades it before.
Options: (a) the original's; (b) the map's track fades out as the tune starts, in every case. **Recommended
(a)**: it is how every battle of the original opens, no slip of its code. Built: (a). (b) is one line in the
battle client's sound (`Player::start`). Blocks nothing.

#### MCL-Q187 — The other players' tune without the focus (E24 M8, the second hand test; a reading)

While another player's turn runs, the original's sound manager takes no request (its +0x84 is 0,
design-m8 §8.53), the focus's loss among them (`sound_focus_lost` 0x599C61): the tune of that turn
(`AITheme0` to `AITheme2`) plays on behind other windows, where on the own turn and in the menus the
music fades out. Options: (a) the client's: silent without the focus on every turn; (b) the
original's. **Recommended (a)**: the original's reads as a slip of the shared switch, and two windows on
one PC would sound at once. Built since M3: (a), left so meanwhile because the user's note of this
test asks for silence without the focus. Blocks nothing.

#### MCL-Q189 — The points left when a path's next step is dearer (E24 M8, §8.62, a reading)

A path past today's reach is walked as far as the points pay. In the original the walk tries the next step too, and
a step it cannot pay takes **all** points left (`hero_move_step` 0x480864 to 0x48087A; ADV-MOV-006 names it). It
shows only where what is left would still pay a cheaper step beside the hero (else the drop to 0 after a step took
it already): with 80 points left on a dirt road (75 a step) and a path that leaves the road (100), the hero ends
with 0 there. Our walk sends today's part alone, for `MoveHero` rejects a path with a step not paid, so the 80 stay,
the hero list's bar shows them, and the Move Reminder asks at End Turn. Options:

- **(a) The original's:** `MoveHero` takes a path whose last step is not paid and sets the points to 0 there (an
  engine rule, `cross-lane` adventure; the AI lane's action space and the replays' hash stay, new behaviour for such
  a path alone).
- **(b) As built:** the points stay; the player may use them or not.

**Recommended (b)**: the loss is a side effect of how the loop stops, it only ever costs the player something, and
one who keeps the points can still end his turn. (a) is the original's to the point, should you want it. Blocks
nothing.

#### MCL-Q179 — A click meant for the map as the others' walks begin ends them (E24 M8 T11, §8.64; ours)

A waiting player may click his lists or the minimap. If his turn comes at that moment, the click ends the others'
walks before he saw them, and nothing shows them again until the Adventure Options' button is built
(`MCL-STUB-7`). The original has no such case: its replay starts by the player's own click. Options:

- **(a) As agreed:** any click or key ends them at once.
- **(b) In their first half second a click or a key does nothing;** after it as (a).

**Recommended (b)**: nobody reads the walks and ends them within half a second. Built: (a). Blocks nothing.

#### MCL-Q191 — Escape while typing in a battle keeps the line (E24 M8, §8.55, an oddity of the original)

On the map Escape empties the chat's line (`chat_edit_cancel` 0x402240); in a battle it only closes the
edit (0x4727F0), and the next Tab shows the old line again. Options: (a) as the original's; (b) emptied
in both. **Recommended (a)**: harmless, and a line put aside for the battle is not lost. Built: (a).
Blocks nothing.

#### MCL-Q193 — The walk that ended in an attack on you shows after the battle (E24 M8 T11, §8.64; ours)

A battle against a waiting player opens at once, without the attacker's walk (nothing moves his view meanwhile). The
walk shows with the others at his own turn's start, the battle's result at its place. Options:

- **(a) So:** every walk in order at the turn's start, as the original's records have it.
- **(b) The attacker's own walk live before its battle,** the view following it, and left out later. You see who comes
  before you fight, but the view moves in another's turn.

**Recommended (a)**, which is your rule to the letter and the original's order. Built: (a). Blocks nothing.

#### MCL-Q180 — What an ally's town serves a player who opens it from afar (E24 M8, design-m8 §8.57, a reading)

With MCL-Q195 an ally's town screen opens from anywhere. The original tests the owner there in three places
alone (the build dialog's Build, a dwelling's Recruit, the Marketplace) and serves the opener in all others, for
his own gold: a hero hired in the ally's tavern onto the ally's gate (`town_tavern_click` 0x5D82B0), a boat at his
Shipyard (0x5D36B4), the Portal of Summoning's creatures into his garrison (0x5D2950, whose hire leaves out the
dwellings' owner flag), a spell book, war machines, artifacts and University skills for his hero there, his
garrison turned into Skeletons, his garrison hero sent out, his hero sent through his Castle Gate to the
opener's town. The engine takes these commands from the owner and, a visit's services, from the player of a
visiting hero (E10 decisions 23 and 24, TWN-TAV-003, TWN-REC-001; the user, 2026-12-16: an ally's town sells
nothing). Options: (a) as built: from afar an ally's town is read, nothing is served (`MCL-STUB-85`'s
controls disabled); (b) the original's, each service (the engine's rules changed, `cross-lane` town); (c) only
the two that touch nothing of the ally's, the hire and the boat. **Recommended (a)**: where the original thought
of the owner it refuses, the rest is a missing test, and several of them change another player's town or
heroes. Built (a). Blocks nothing.

### Map client sub-lane 1, E24's last task (`MCL-Q200` to `MCL-Q299`, then `MCL-Q500` to `MCL-Q599`)

The sub-lane `map-client-sub1`'s questions (`docs/08-work-process.md`, "Sub-lanes"). M6 closed 2026-12-28 with none open.

#### MCL-Q556 — When Replay Opponent Turn is enabled (E24 L8, a difference)

The original enables the button where a turn record of another player's is kept (0x49DA70), also one the viewer saw nothing
of: an enabled button whose replay shows nothing tells that somebody acted in the dark. A server never tells a view what
it did not see (ADR-0008), so the client cannot know it. Options: (a) enabled where the others' turns told the viewer
something of the map (built); (b) enabled after every other player's turn, whether it told something or not. Recommended:
(a): the button then always shows something, and nothing hidden is hinted at. Blocks nothing.

#### MCL-Q557 — The puzzle's pictures at the openings' edges (E24 L8, `cross-lane`; touches decision 284)

The puzzle's projection told the pictures of those view tiles alone whose centre an uncovered piece lays open ("nothing at a
piece's tabs", TWN-PUZ-002; decision 304 fixed the half-shown column's centre). The original draws the map under every
uncovered pixel, so its openings end along the jigsaw's edge; ours would have had holes there, a tile's part each. Built:
the pictures of every tile an uncovered piece touches (protocol v170), and for such a tile off the map the frame of the
map's edge drawn there. Still never told: the view's place, the Grail's tile, a tile no uncovered piece touches. What it
adds: a changed client could show the whole of a tile the original shows in part, and an edge's frame tells its column or
row modulo 4, which the original's player sees on the screen as well. Kept from the player as before: a few pixels that no
piece of four factions' pictures covers (Castle 2, Tower 4, Dungeon 7, Fortress 3), where the original shows the grey map
from the start; ours shows what was under the window there until a piece beside them is gone. Options: (a) as built; (b) the pictures by the
centres alone and the edges' parts left black; (c) as built, the edges' frames replaced by one plain frame. Recommended:
(a), what a player of the original sees. Blocks nothing; (b) and (c) are small changes of the session.

**MCL-Q564** (2026-12-29, E24 L9, a design choice; for the user and the adventure lane) **Who draws a
Seer's name and a quest's text variant.** The original draws both as it reads the map (one of 48
names, no two huts alike; one of three texts) and keeps them for the game, so every player reads the
same. E12's decision 28 left both to the client. Built since E24 L9: the engine draws them when the
game is built, after every other draw of the setup, and tells them with the quest log's entries
(ADV-QST-014, protocol v170), as MCL-Q40 (a) has the engine draw a week's name and TWN-NAM-001 a
town's. Options: (a) as built; (b) each client draws its own: two players of a network game read
other names for the same hut, and a client that knows only the huts it has seen cannot keep the
names apart. **Recommended (a).** Only the hash of a game with such objects moved (three golden
replays).

**MCL-Q565** (2026-12-29, E24 L9, a reading) **The meeting's Quest Log in a network trade.** The button
of the viewing player's own hero opens the log of the **current player** (`swap_button_click`
0x5B116A), not of the hero's owner as the hero screen's does. In a single game and a hot seat both are
the same. In a network game's trade the player whose hero is visited is not the current one: his own
Quest Log would show him the quests of the ally who visits him. Options: (a) his own quests; (b) the
original's, the visitor's quests told to him while the trade is open (the server's, as TWN-VEW-009
tells a garrison hero's). Built: (a), since no fact tells him another's quests. **Recommended (a):** a
slip of the original's, and another player's hidden facts stay hidden.

- **MCL-Q572 (L10, a reading and recordings): SoD's fifth misc position in the Kingdom Overview.** A hero's row
  shows its worn artifacts on two pages of nine, positions 0 to 8 and 9 to 17 (0x51DF6B, round 18): the nineteenth, the
  fifth misc position, is on neither. Options: (a) the original's; (b) a place of our own under the fixed profile.
  **Recommended (a)**, as MCL-Q228's answer for the market's window: nothing invented, the hero's screen is a click away.
  Built (a). Blocks nothing.
- **MCL-Q573 (L10, a reading and recordings): the Kingdom Overview's left arrow of a backpack skips the last artifact.**
  *On* moves a place round the count from nine artifacts; *back* moves only from ten and round **one fewer** (0x521BE2 to
  0x521C6C: the last occupied place taken for the count), so back from the first place shows the last but one first, and
  nine artifacts have no way back. Options: (a) the original's in both profiles; (b) the fixed profile round the count from
  nine, the recordings the original's. **Recommended (b)** (as MCL-Q229: a slip of the display, no rule rests on it).
  Built both: play the original's until the answer (`overview_play::ODDITIES`, `Bugs::Original`). Blocks nothing.
- **MCL-Q574 (L10, a reading and recordings): the flagged objects' list with fewer than seven kinds.** Its moves compare
  without a sign (0x51E7F0, 0x51E6C1): "to the last" goes to the count less seven, below 0, the flags then at the column's
  foot; "one on" from the first goes on, the first flag out of sight. Options: (a) the original's in both profiles; (b) the
  fixed profile leaves the list where it is while every kind shows. **Recommended (b)**, as MCL-Q573. Built as MCL-Q573.
- **MCL-Q575 (L10, a reading and recordings): the keys of the Kingdom Overview leave its scroll bar's thumb.** Home, End,
  Page Up and Page Down move the rows and not the bar (0x522177); the next click on an arrow goes on from the thumb's place,
  so the rows jump. Options: (a) the original's in both profiles; (b) the fixed profile's thumb follows (the user's word for
  the client lane's lists, CLT-Q198: a list always follows its bar). **Recommended (b)**. Built as MCL-Q573.
- **MCL-Q576 (L10, a reading): End and Page Down in a Kingdom Overview of fewer than four rows.** The top row becomes the
  count less four, below 0, and only Page Up tests that (0x522177): the executable draws rows from the bytes before its
  lists (another table's: a hero or a town of anyone's, or a crash). Options: (a) the first row; (b) nothing else is
  possible: a read past a list shows another player's facts. **Built (a), in every profile** (`docs/06-security.md`).
- **MCL-Q577 (L10, a reading and a recording): the Kingdom Overview opens where it was left, whoever left it.** The page and
  both pages' top rows are kept from one opening to the next (0x69CC54, 0x69CC58) and never set anew at a turn's or a
  game's start: a hot seat's second player opens it on the first's page and row (held within his own rows). Options: (a) the
  original's; (b) kept by player. **Recommended (a)**: harmless, a row's number tells nothing. Built (a).
- **MCL-Q578 (L10, a reading and a recording): the Kingdom Overview's Elemental Conflux and Golem Factory** (MCL-QUIRK-146).
  A slip (an assignment for a comparison, 0x5208E0) shows them as a Basilisk Pit and a Behemoth Crag, with those
  creatures' names; the pictures and the words made for them never show. Options: (a) the original's in both profiles; (b)
  the fixed profile shows them as they were meant, the recordings the original's. **Recommended (b)**, as MCL-Q229 (a slip of
  the display that misleads). Built both: play the original's until the answer, as MCL-Q573 to Q575 by one line
  (`overview_play::ODDITIES`).
- **MCL-Q579 (L10, a recording): what a page's turn leaves on the Kingdom Overview.** The turn draws the items 100 to 999
  alone (0x51E657), so the scroll bar's thumb stays where the other page had it though its value is set, and the pixels the
  old rows' slots cover beyond the empty ones stay (a point at a row's corner; a line along the top and the left of a row
  the new page has none of), until a click on the bar, on the flags' buttons or a hero's screen draws them again. Of the same
  kind: the resource bar keeps its gold after a stack's Upgrade (a hire alone writes it, 0x51F714), and the exit's button
  shows disabled while a hire runs (its Recruit has the same id). Options:
  (a) the original's in both profiles; (b) the fixed profile draws the window whole, and right, at each change.
  **Recommended (b)**: a scroll bar at a wrong place and gold already spent mislead (CLT-Q198). Built as MCL-Q573.

- **MCL-Q524 (L4, a reading and recordings): sleep's button lit with a town chosen.** A visit in which the selected hero is
  lost ends by drawing sleep's button for that hero (`visit_and_update` 0x4AAB3F: any hero given; cast a spell's test 0x403BF0 also
  asks for its owner, which it no longer has), after the next choice. With no hero left a town is chosen and the button stays lit
  until the next choice; pressing it does nothing (recorded, `after-lost`, `after-draw`). Options: (a) the original's in both
  profiles; (b) the fixed profile draws it disabled. **Recommended (b)**: a lit button that does nothing misleads. Built (a)
  (`Buttons::sleep`), one line to change.
- **MCL-Q525 (L4, a reading and recordings): which town is shown after a lost battle, and a draw's second hero.** The player's next
  choice is made more than once: after a battle against a monster or an object's guards twice (0x4AE8F3, then 0x4AC917), so with
  two towns and no hero the second is shown (`after-lost`); after a draw between two heroes once inside the second hero's leaving
  (0x4D9FD9), before its sound, so the second hero fades out in a view that no longer shows it (`after-draw`). Options: (a) the
  original's in both profiles; (b) the fixed profile shows the second hero's leaving where the battle was, and the first town.
  **Recommended (a)**: nothing misleads and no state differs. Built (a).

### Map client sub-lane 2, E24 M7 (`MCL-Q300` to `MCL-Q399`)

Closed with M7 (2026-12-23): no question left open, its numbers retired.

### RMG lane (`RMG-Q<n>`)

(no open questions)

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
