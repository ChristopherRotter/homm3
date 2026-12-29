# E09 — archive: closed increments

Moved out of `E09-towns.md` verbatim on 2026-11-06 (increment 1, T10), on 2026-11-11 (increment 2, T20; decisions 36 to 63), on 2026-11-15 (increment 3, T30; decisions 64 to 97), on 2026-11-19 (increment 4, T41; decisions 98 to 160) on 2026-11-24 (increment 5, T51; decisions 161 to 195), on 2026-12-01 (increment 6, T61; decisions 196 to 232), on 2026-12-04 (increment 7, T72; decisions 233 to 269) and on 2026-12-10 (increment 8, T85; decisions 270 to 313), so that the epic file holds what is open and the decisions that apply to the whole epic (1 to 7, and those from 314). Cited elsewhere as "E09 decision N", "increment N" or by task (T7b2a …). The first section is the epic's starting point at its refinement. Increment 1's design note stays in `E09-design.md` (its Parts A to C, §1 to §22; decision 40), and so do increment 2's (Part D, §23 to §36; T20) increment 3's (Part E, §37 to §58; T30), increment 4's (Part F, §59 to §81; T41), increment 5's (Part G, §82 to §100; T51), increment 6's (Part H, §101 to §120; T61), increment 7's (Part I, §121 to §140; T72) and increment 8's (Part J, §141 to §160; T85); the record of every task is in `E09-log.md`, the audits of the exit criteria in its T10, T20, T30, T41, T51, T61, T72 and T85.

## Starting point (2026-10-31)

- **The map:** `h3-map` reads the towns' records (classes 77 and 98: owner, name, garrison and formation, the built and forbidden buildings or the has-fort flag, the required and banned spells, the town events, SoD's alignment byte; `docs/formats/h3m.md`'s object table). The import keeps a town as an untyped blocker (its footprint; a hero leaving a town's gate leaves upward, the queue archive's T14a note) and refuses a hero generated at a main town (128 maps) and a hero standing on a town's blocked tile (`Unsupported::HeroInTown`, 3 maps). The writer writes towns of a fixed faction (E04c T5b) for experiment maps.
- **The battle:** a siege plays from `BattleSetup.siege` (ADR-0023: the faction, the fort level, the moat by edition, the town's battle facts), given today by scenarios and the CLI; whoever starts a battle at a town derives them ("the town context, E09"). `Defender::Garrison` (E08 T84a) fights a mine's guards.
- **The game:** the store of heroes (ADR-0017; "the pool and the tavern are E09's"), the day's income (GAM-RES-004), the month's kind with the Plague, which changes nothing before towns (ADR-0017 point 4), the week's creature waiting for E09 and drawn from a stream of its own (E08 decision 197), `ADV-STUB-9` (a Tavern town to hire a retreated hero again), flags and owned objects (E08 increment 9).
- **Content:** factions are core content; no building, dwelling or town service is harvested yet, nor the spells' town chances or the hero classes' tavern weights (E04a T3a's note).
- **Notes from earlier work** for E09 are gathered in the town queue's inbox (`docs/lanes/town/QUEUE.md`).

## Increment 1 — towns on the map

### Scope

- **The import and the start:** towns of a fixed faction (98) and random towns (77); the players' faction choice at the start and a random town resolved from it (the original's rule for a neutral random town: the survey's); the town's record into the state (owner, garrison and formation, the buildings built at the start as the map sets them, its town events kept for the increments that apply them); **the main town's generated hero** with the hero pool it draws from (the faction's classes, the map's allowed heroes; the original's draw read); **the random hero** (class 70) by the same draw (decision 8) and **the starting-hero pick** beside the faction in the setup (decision 9); a hero placed on a town's blocked tile moved to the town's entrance, as VCMI's "H3M format quirk" (3 maps; only right of the entrance, decision 13).
- **The town on the map:** its entrance entered (the town classes typed: a visit from the entrance tile, the gate's leaving); the visiting hero; a player's own town visited (no service yet); **capture**: an unguarded town of another player or of none flagged by its visitor, a garrisoned or visited one taken by a **siege** with ADR-0023's facts derived from the town (faction, fort level, the moat by edition) against the garrison or the visiting hero (`Defender::Garrison`), the outcome applied (the survivors, the flag); the flag's reveal (E08's flag radius); an own or allied town entered, never captured (decision 16).
- **The day's income** of a town's hall and the Grail, with its Resource Silo's resources (decision 10), read by the day's start (E08 increment 9's path); one Capitol per player after a capture (survey §8.4, §11.3).
- **What a viewer sees** of a town (owner, faction, the fort level, the garrison by the original's levels: decision 11), written into `docs/06-security.md`.
- **Content** for what it reads: the buildings' identities per faction, the hall and fort levels, the silo's resources (T1a2: the starting heroes' draw uses no tavern weights, which move to increment 3); the harvest `cross-lane` (`h3-harvest` is the battle lane's) or a `shared/` task (E08 T81b's way).
- **Not in it:** construction, growth and recruitment, the Tavern's hire, the mage guild and every other service (increments 2 to 4); a player's defeat for losing all towns (E10); a computer player's town play (E10, E13).

### Decisions at the survey's checkpoint (2026-11-02, the user, TWN-Q2)

8. **The random hero in increment 1** (class 70; 176 on 36 shipped maps, 21 refused for it alone): drawn as the main town's hero (survey §4.4), its body then a placed hero's; every shipped map imports. Not chosen: later, with the Tavern (increment 3).
9. **The starting-hero pick, as the original** (survey §4.3): a hero per colour in the setup beside its faction (decision 6's seam), checked against the original's offer (up to 16 free heroes of the faction's two classes the colour may take, offered when its main town generates a hero or it has the random-hero flag); it goes to the colour's first random hero, else to a human colour's main-town hero; reserved before any draw (decision 12, T-2). Not chosen: the same for every colour (a computer colour's main-town hero too); every starting hero drawn until E10.
10. **The Resource Silo pays from increment 1** (survey §11.1): its resources a day by faction beside the gold (a constant of the executable, ADR-0006 tier 2, the reading its source); Rampart's Treasury and the Mystic Pond stay increment 4's. Not chosen: all of it in increment 4.
11. **The views by the original's levels** (survey §12.3, §12.5): the army another player sees by the viewer's towns with a Tavern (none: nothing; one: the stacks' creatures; two or more: their size words too), the counts with the hall, the income, the silo and the garrison hero's mark for the owner's team or a viewer's hero with expert Visions or a Rogue within reach (Visions when it is placed, E08's "Not placed yet"). Not chosen: VCMI's two levels; the owner's team only until increment 3.
12. **The quirk candidates as proposed:** T-1 (an alignment byte from 8 to 254) refused by the import, typed; T-2 (the pick not reserved) and T-3 (a random hero taking a later hero's type) fixed (state-corrupting): the picks reserved and the placed heroes' and prisoners' types out of the pool before any draw; T-4 (the draws' empty cases) typed failures; T-5 (a garrison hero without creatures) the original's, built with increment 3. Not chosen: T-5 fixed as a bug.
13. **TD-1, TD-4 and TD-6 by the reading** (no shipped map affected or a one-point chance; the wiki agrees where it speaks): an owned random town aligned to another colour takes the alignment's faction; a neutral town's level-4 roll 13 in 100; only a hero right of a town's entrance moves onto it. **TD-3, TD-5 and TD-7** are built by the reading and confirmed by batch TWN-1 (decision 15). Not chosen: batch rows for TD-1, TD-2 and TD-6; VCMI's where it differs.
14. **TD-2 by the enabled expansions, not the map's version** (the user: "the map version is never the decisive factor; it is always the enabled expansion that delivers the rules"; E08 decision 104, ADR-0017): with AB or SoD in the ruleset's packs, a neutral random town draws from nine factions on any map, and a player of an RoE-format map whose eight bits are all allowed may have Conflux (its Random draw or its pick); a player restricted to fewer stays restricted (VCMI's rule); with RoE alone, eight. The original's map-format test (survey §2.3) is the recorded deviation. Not chosen: Conflux always for an RoE-format map's players; never for players.
15. **Batch TWN-1 keeps rows 1 to 4** (TD-3, TD-5, TD-7, a siege's aftermath; survey §13). Rows 6 and 7 (the income, the Capitol after a capture) dropped: the reading, VCMI and the wiki agree. Row 5 (the game's version for an RoE-format map) dropped: by decision 14's rule the moat follows the enabled packs, and the reading (the scenario dialog's version, survey §9.4) is the original's source. Not chosen: all seven; rows 1 to 3 only; row 5 kept as a record.
16. **Teams at a town: the step's test** (survey §7.1): an own or allied town is entered, never captured; a defended town of another team or of none is attacked. A siege of a town whose visitor is an ally's hero (the ally defending under the town's owner) is a typed refusal, a stub until E10. Not chosen: the ally's defence built now; no teams until E10.

### Decisions at the ADR drafts (2026-11-02, the user, TWN-Q3)

17. **A store of towns in the game state:** `h3-towns`' state beside the adventure's, every town's record by a contract id `TownId` (its index among the map's towns), each shared by forks and copied on its first write as the store of heroes; its own hash part and version; the faction held once there (the draft ADR-0028). Not chosen: the town records inside the adventure state; the same store with an id local to `h3-game`.
18. **The hero pool is `h3-game`'s,** beside the store of heroes (ADR-0017's amendment): the starting heroes drawn from it at the build, the Tavern's offers (increment 3) composed by the game. Not chosen: the pool in `h3-towns`.
19. **A town ruleset part of its own:** `TownRuleset` compiled on the core, `packs/*/towns.toml`, an adapter crate `h3-pack-towns` (the town lane's). Not chosen: a section of `adventure.toml`; the core content.
20. **The moat in the town part, the SoD pack overriding** (decision 14's data): per faction the moat's kind and the siege's natural obstacles, the base pack as RoE and AB play them, the SoD pack's overrides as SoD plays them. Not chosen: the battle part's siege record; an edition input derived from the packs.

### Decisions at the design's checkpoint (2026-11-02, the user, TWN-Q4)

21. **The five ADR drafts accepted as written** (the draft ADR-0028 and the amendments of ADR-0015, -0016, -0017, -0023 in `docs/lanes/town/adr-drafts/`): T4 moves them into `docs/adr/` after batch TWN-1, with its verdicts (ADR-0028's number checked then). Not chosen: accepted with changes.
22. **The cut as proposed** (`E09-design.md` §21): fourteen tasks in rounds 2 to 10, batch TWN-1 first (T3a, T3b, T3c), then the `shared/` task (T4), the part and its content (T5a, T5b), `h3-towns` (T6), the import and the build (T7a, T7b), the map side (T8a, T8b, T8c), the gates (T9), the audit (T10); each task's cut confirmed at its start. Not chosen: the shared task before the batch; fewer, larger tasks.
23. **The buildings' content read and harvested** (design §3): a code reading of `building_tables_init` 0x4EB730 and the tables it fills, the names from the text files, VCMI's lists compared, written by `h3-harvest`'s gap-fill (`cross-lane`, as E08 T81b). Not chosen: a hand-written `towns.toml` with each value's source; only the roles increment 1 reads, the full lists in increment 2.
24. **The design note's agent's calls kept** (marked *agent's call* in `E09-design.md`; each stays changeable by the task that builds it). Not chosen: changes now.

### Decisions at batch TWN-1's scoring (2026-11-03, the user, TWN-Q5)

25. **Building 23 re-read in T5b** (survey §15: built in every Rampart, Necropolis and Conflux town of the standard set, not by the reading, not in VCMI): T5b, which stages the executable and reads `building_tables_init`'s lists anyway, reads where 23 comes from, whether a custom set gets it and whether the faction's list and so the keep count it; the content and TWN-SET-003 build it as found, a batch row only if a point stays open. Not chosen: a separate re-read task before T4; VCMI's way (no building 23).
26. **Batch TWN-1's row in `docs/experiments/README.md`** by T3c, `cross-lane` (the battle lane's file, as T3a and E08 T80). Not chosen: a note in the battle lane's inbox.

### Decisions at the buildings' reading (2026-11-03, the user, TWN-Q6)

27. **The hall companions left out of the town part** (survey §16.3): building 23 in Rampart,
    Necropolis and Conflux is the Village Hall's town-screen piece (27 to 29 the higher halls'),
    built with each hall, in no faction's list, read by no rule; a client draws them. Not chosen:
    companion buildings in the three records, built with each hall and excluded from the keep.
28. **The keep's count skips the hall-1 building in the derivation** (survey §16.4; design §6's
    `structures`): no faction's list holds the Village Hall, so the original never counts it. Not
    chosen: a building flag `buildable = false` (recommended: it would also refuse building it in
    increment 2); counting it as a recorded deviation.
29. **The standing set derived, T-6 fixed** (survey §16.5; design §4): the closure of
    `supersedes` plus the hordes' upgrade (a horde and its level's upgraded dwelling ever built
    bring the upgraded horde, as `town_build`); a custom set's horde does not leave its dwelling
    standing (`TWN-QUIRK-5`, fixed). Not chosen: both sets stored and built as `town_build` does,
    T-6 kept (recommended).
30. **TD-8 by the code** (survey §16.8): the Fortress' Glyphs of Fear (21) +2 attack, the Blood
    Obelisk (22) +2 defense for a siege's defender, as VCMI; the game's descriptions and the
    fandom wiki the reverse. Not chosen: the descriptions; a batch row first.
31. **A Rogue's Visions as town part data** (T8c2, *agent's call*; survey §12.3): any pack's
    `[town_visions]` names the creatures (the AB pack the Rogue), the base pack's `[town_params]`
    Visions' expert factor and least radius (3, 3), until the adventure map places Visions
    (then its spell's own record); measured from the town's entrance, strictly below, the
    viewer's own heroes only (the original's; VCMI the selected hero). Not chosen: a creature
    flag in the core (a `shared/` format change), the factor read from the core's spell now.
32. **T9 in three** (the user, 2026-11-06, at its start; as E08's T96): **T9a** the writer's town
    objects (a player's main town, random towns, a random hero, random garrison stacks), the town
    map and its golden replays; **T9b** the plans' towns and their properties; **T9c** the
    benchmarks, the env's test and the bot reports, the census with the original data (exit
    criterion 1). Not chosen: T9a in two (the writer and map, then the replays); two parts, the
    properties with the map.
33. **T9b in two** (the user, 2026-11-06, at its start; as E08's T96b1 was built, by halves):
    **T9b1** the plans in `play.rs` (towns laid out and played, the towns' checks, the cover
    test; `view.rs` keeps plans without towns); **T9b2** the view properties with towns
    (`view.rs`: the hygiene property's changes and the told views). Not chosen: T9b whole; three
    parts (the layout and invariants, the steps and the cover test, the views).
34. **T9b2 in two, the told views first** (the user, 2026-11-06, at its start): **T9b2a**
    `views_move_as_the_events_say` and the boat test with the plans' towns (`check_told`'s town
    events, a check of the town views against the state); **T9b2b** the hygiene property with
    towns (`vary` learns them; `townless` gone). The agent's call told with the question: the
    hygiene property varies the seed, and a seen random town's faction or a neutral garrison is a
    public draw, so its plans' towns draw nothing public (as E08 T96b1's random dwellings of one
    outcome), and `vary` removes a town only after every seen one (a seen town's `TownId` counts
    the towns before it, `docs/06-security.md`). Not chosen: T9b2 whole; the hygiene property
    first.
35. **T9c kept whole** (the user, 2026-11-06, at its start; offered in two, the benchmarks then
    the env and the census, or the reverse): one pull request with the benchmarks, the env's test
    and the bot reports, the census with the original data. *Agent's calls (change freely):* the
    siege's workload counts the game's step that opens the siege, the move decoded before it (its
    reachable-tiles query, two thirds of the env's step, is the reach workloads'); a fork workload
    on the town map (`fork-towns-36`: the design named only `fork-xl-144`, whose map has no
    towns); the census also counts the built towns' siege facts, halls and income. Not chosen:
    T9c in two.

### Tasks (outline; queue entries in `docs/lanes/town/QUEUE.md`, the cut confirmed at each checkpoint)

- **T0 E09 refined, the town lane opened.** Done (2026-10-31, `shared/town-lane`; decisions 1–7; TWN-Q1).
- **T1a1 The towns survey, part 1a: the census and the factions.** Done (2026-11-02, `town/e09-t1a1`; T1a cut in two at its start, the user): survey `E09-towns.md` §0 to §3; every map imports once the main town's hero, a hero in a town and the random hero exist; TD-1, TD-2, T-1.
- **T1a2 The towns survey, part 1b.** Done (2026-11-02, `town/e09-t1a2`; the user kept it whole): survey `E09-towns.md` §4 to §6; one uniform draw for the main town's and the random hero (no tavern weights); TD-3 to TD-6, T-2 to T-4.
- **T1b1 The towns survey, part 2a: the town on the map.** Done (2026-11-02, `town/e09-t1b1`; T1b cut in two at its start, the user): survey `E09-towns.md` §7 to §10; a defended town visited from the neighbouring tile, capture (the attacker stays outside after a siege), the change of owner and one Capitol per player, the garrison merged into a lone visitor's army, ADR-0023's facts and the game's version; TD-7, T-5.
- **T1b2a The towns survey, part 2b1: income, views and batch TWN-1's rows.** Done (2026-11-02, `town/e09-t1b2a`; T1b2 cut in two at its start, the user): survey `E09-towns.md` §11 to §13; a town's gold by its highest hall and the Grail, one Capitol per player only after a capture; another player sees the fort level and the army by its taverns (none, creatures, size words), the counts and the hall only as the owner's team or with expert Visions or a Rogue; seven rows.
- **T1b2b The checkpoint.** Done (2026-11-02, `town/e09-t1b2b`; `TWN-Q2`, three rounds): decisions 8–16: the random hero and the starting-hero pick in increment 1, the silo paid, the views by the original's levels, the quirk candidates as proposed, the disputes by the reading but TD-2 (the enabled expansions), batch TWN-1's rows 1 to 4, the allied town entered.
- **T2a The ADR drafts.** Done (2026-11-02, `town/e09-t2a`; T2 cut in two at its start, the user; `TWN-Q3`, decisions 17–20): `docs/lanes/town/adr-drafts/`: the draft ADR-0028 (`h3-towns` and `h3-pack-towns`, the split of a town, `TownId`, the store of towns, the town part, the seams, the moat by the packs, the pool the game's) and the amendments to ADR-0015 (crates, part, the import's towns and starting heroes), -0016 (the town as a map object: entered, capture, reveal, views), -0017 (setup, pool, the build's draws, income, capture and sieges), -0023 (the derivation, the moat by the packs).
- **T2b The design note, the cut and the checkpoint.** Done (2026-11-02, `town/e09-t2b`; the user kept it whole; `TWN-Q4`, decisions 21–24): `E09-design.md` §1 to §22 (the town part, the record and store, the setup and derivations; the import, the kind `Town`, the step, the siege, capture, the views; the setup's checks, the pool and the draws, the siege's battle, the income, the observation, the gates, versions and ids, batch TWN-1, the cut); the drafts accepted, the cut as proposed, the content harvested, the agent's calls kept.
- **The build** (decision 22; design §21; the queue holds the next round's entries):
  - Round 2: **T3a** batch TWN-1's maps and spec (§20; `cross-lane` in `h3-experiment`). Done (2026-11-02, `town/e09-t3a`; the user kept it whole): `fort` and an explicitly empty `garrison` for a spec's towns; `experiments/specs/E09-batch-1.toml`, rows 1 to 4 (row 3 played twice from one save).
  - Round 3: **T3b** batch TWN-1's harness and runs. Done (2026-11-03, `town/e09-t3b`; the user kept it whole, 3b in a new game): the harness's town reads, a new-game step, the town screen known; two whole runs recorded (`experiments/results/E09-batch-1.md`, `-run2.md`). **T3c** scored. Done (2026-11-03, `claude/peaceful-curie-q7wjex`; `TWN-Q5`, decisions 25, 26): survey `E09-towns.md` §15; TD-3, TD-5, TD-7 and the siege's aftermath as the reading, VCMI refuted in each; building 23 in every Rampart, Necropolis and Conflux town of the standard set, not predicted: re-read in T5b; the experiments README's row (`cross-lane`).
  - Round 4: **T4** `shared/` (cut in two at its start, the user: the ADRs first). **T4a** the ADRs and the glossary. Done (2026-11-03, `shared/e09-t4a`, `cross-lane`): ADR-0028 and the amendments of ADR-0015, -0016, -0017, -0023 in `docs/adr/` with T3c's verdicts (no point changed), the index's rows, `docs/03-domain.md`'s terms, the battle lane's inbox note; the drafts deleted. **T4b** the crate skeletons, `TownId`, the gates (§1). Done (2026-11-03, `shared/e09-t4b`, `cross-lane`): `h3-towns` (domain, logic: the empty `TownRuleset` and `Towns`, both version constants 1) and `h3-pack-towns` (adapter, doc only); `TownId` in `h3-contracts`; `Moat`'s doc comment (the packs decide); `arch.toml`'s edges, T5a's callers' too; `lanes.toml`; `clients.yml`; the versions rows, `docs/02` §3, ADR-0005, ADR-0006, `packs/README.md`; round 5's queue.
  - Round 5 (T5a cut in two at its start and the order changed, the user: the content before `GameRuleset`, so the replays move once): **T5a1** the town part, its compiler and the adapter (§2). Done (2026-11-03, `town/e09-t5a1`): `TownRuleset` with the checks and the hash's first encoding, `BuildingId` and `BuildingSet`, `h3-pack-towns`' parser and format; the file's shape changed where built (`gold`, one to seven levels, the siege's roles split; the log). **T5b** the content (§3, decision 23), cut in two at its start (the user): **T5b1** the reading. Done (2026-11-03, `town/e09-t5b1`; `TWN-Q6`, decisions 27–30): survey §16: `building_tables_init` and `town_build` read whole, building 23 the Village Hall's town-screen companion in three factions (decision 25), the keep never counting the Village Hall, the standing set's order (T-6), VCMI compared, TD-8, TD-9. **T5b2** the harvest, cut in two at its start (the user): **T5b2a** the hordes' upgrade as data and the synthetic records. Done (2026-11-03, `town/e09-t5b2a`): a building's `auto_with` (the compiler's checks, the part's hash v2), the synthetic packs' `towns.toml`, the adapter's constants; **T5b2b** the reader, the harvest and the three packs, cut in two at its start (the user): **T5b2b1** the reader. Done (2026-11-03, `town/e09-t5b2b1`, `cross-lane`): `h3-formats`' `TownTables` and `town_data` (the faction lists, the supersede lists, the map's slots, the creatures, the hordes, the silo, the neutral garrison, the 30), `installation.md` §7.61, `h3-harvest`'s `Inputs::town_tables`; **T5b2b2** the harvest and the three packs, whole (the user), the harvester compiling the town files after a `shared/` edge (the user). Done (2026-11-03, `town/e09-t5b2b2`, `cross-lane`; `shared/e09-harvest-towns-edge` first): `h3-harvest`'s `towns` module and the gap-fill's `[towns]` (the parameters, the roles, the moats by edition), `packs/{base,ab,sod}/towns.toml`, `h3-pack-towns`' `ORIGINAL_PACKS` and their test; **T5a2** `GameRuleset`, its callers and replay format v9 (§2), whole (the user). Done (2026-11-03, `town/e09-t5a2`, `cross-lane`): `GameRuleset::new` takes the town part, its check the part's core and a siege record for every town record; the callers pass the original part or the empty one (an encounter); the CLI's loader reads `towns.toml`; the adventure replay's header the part's hash (format v9), the 39 replays' headers re-recorded.
  - Round 6: **T6** `h3-towns`: the record, the store, the setup's functions, the derivations, `town.toml` (§4–§6); cut in three at its start (the user). **T6a** the record and the store. Done (2026-11-03, `town/e09-t6a`): `Town` (the ever-built and forbidden sets, the standing set derived), `TownStatic` and `TownEvent`, the store `Towns` and town state hash v1's first encoding. **T6b** the derivations (§6), whole, split between the agent and a sub-agent (the user). Done (2026-11-03, `town/e09-t6b`): the hall and the day's income, the fort level, the siege's facts with the named bonuses, the natural obstacles, the defender's bonuses, the reveal, the Tavern, the Capitol's limit with the store's first write; `docs/rules/catalog/town.toml` (eight rules). **T6c** the setup's functions (§5), whole, its code by a sub-agent (the user). Done (2026-11-04, `town/e09-t6c`): `TownSetup` and its types, the buildings at the start (TWN-SET-003; T-6 fixed as `TWN-QUIRK-5`, `docs/rules/quirks-town.md`; `TWN-STUB-2`), the garrison (TWN-SET-004), `town_setup` (the garrison's draws, then the buildings').
  - Round 7: **T7a** the import and the setup's checks (§7, §13), cut in two at its start (the user). **T7a1** the setup's new fields and the import. Done (2026-11-04, `town/e09-t7a1`, `cross-lane`): `PlayerStart` and `GameSetup`'s towns and pool inputs, a random hero without a type, the towns, the starts, the moved heroes (TWN-SET-010) and the pool's inputs imported; map import v17 (E08 T93b took v16); until T7b the build refuses a setup that needs a draw (`TWN-STUB-3`); 156 of the 160 shipped maps import, 4 are refused for a dwelling entered from water since E08 T93b (the census in `h3m.md`). **T7a2** `validate`'s checks (§13). Done (2026-11-04, `town/e09-t7a2`, `cross-lane`): `TownFaction`, `TownAlignment`, `Choice`, `MainTown` (its town one of the setup's), `Pick` (the offer, `GameSetup::offer`), `PickTaken`, `RandomHeroOwner`; `TownCount` and `MainTown`'s owner moved to T8a (the user); no version moved; no shipped map refused by a new check. **T7b** the pool and the build's draws (§14), cut in two at the towns at its start (the user: their owners and objects come with T8a). **T7b1** the pool and the heroes' draws. Done (2026-11-04, `town/e09-t7b1`, `cross-lane`): `HeroPool` in `GameState` (TWN-SET-005; `TWN-QUIRK-2`, `-3`), the players' `Random` choices a start reads (TWN-SET-001), the random heroes' types by pick or draw (TWN-SET-007, -008; `NoFreeHero`), a hero that leaves the map freed; game state hash v23, the 39 replays rehashed; `TWN-STUB-3` narrowed to a main town's hero; 31 shipped maps build (9 before). **T7b2** the towns' draws and the store (§14 steps 2's towns, 3 and 4; the garrisons and radii into the adventure), after T8a1 gives the town list and owners (round 8's order, the user, 2026-11-04); cut in two at the store at its start (the user). **T7b2a** the towns resolved and stored. Done (2026-11-04, `town/e09-t7b2a`, `cross-lane`): the random towns' factions, each town's `town_setup`, the store of towns in the game state (game state hash v24, the 39 replays rehashed), the garrisons and the towns' own reveal radii into the adventure; `TWN-STUB-5` narrowed to a whole-map reveal at the start; the census unchanged (31 build, 294 towns). **T7b2b** the main towns' heroes (§14 step 3; `TWN-STUB-3` lifted). Done (2026-11-05, `town/e09-t7b2b`, `cross-lane`): each main town's hero (TWN-SET-009: a human's pick, else the draw) on its entrance, ids after the setup's heroes, the unused picks freed after it; a second hero on an entrance refused (`TWN-QUIRK-6`); the guild's spells at the start wait for increment 4 (`TWN-STUB-6`, TD-10); the hero right of an entrance confirmed the visitor (the user's question); no version moved; all 156 imported maps build (31 before).
  - Round 8: **T8a** the kind, the step, entering and an undefended capture (§8, §9, §11), with `validate`'s `TownCount` and `MainTown`'s owner (from T7a2), cut in two at its start and the order changed (the user, 2026-11-04: T8a1, T7b2, T8a2, then T8b). **T8a1** the town as a map object (§8): the kind `Town` and the type `town` (adventure part v17), the import's towns typed with their owners (map import v18), the static map's town list and `Holds::Town`, towns ownable, the garrisons and the towns' reveal radii from the game (empty and the flag's until T7b2, `TWN-STUB-5`), `TownCount` and `MainTown`'s owner; adventure state hash v21 (after E08 T94b's v20); the entrance not entered until T8a2 (`TWN-STUB-4`). Done (2026-11-04, `town/e09-t8a1`, `cross-lane`, after E08 T94b's #716): `ObjectKind::Town`, the static map's `towns`, `town_id`, `town_object`, `Holds::Town`, `AdventureSetup::garrisons`, `town_garrison`, `start_game`'s radii; `GameSetupError::TownCount`, `MainTown` widened to a town of its own; the census unchanged (31 build), 1 468 towns typed. Then **T7b2** (above). **T8a2** the step onto a town, entering and an undefended capture (§9, §11), kept whole (the user). Done (2026-11-05, `town/e09-t8a2`, `cross-lane`): the entrance a typed visit (`TWN-STUB-4` lifted), an own town entered, an allied visitor met, an undefended town of another player or none captured (`AdventureOutcome::capture`, `capture_town`, the game's `town::capture` with the Capitol's limit, `TownCaptured`, `TownChanged`), a whole-map reveal at the start and the capture (`TownReveal`, `TWN-STUB-5` lifted); a defended town and another team's visitor refused until T8b (`TWN-STUB-7`); the reach's loop unchanged (a cold pass), the bench within −0.8 % to +0.38 %; no version moved. **T8b** the siege (§10, §15), cut in two at its start (the user). **T8b1** the siege's battle. Done (2026-11-05, `town/e09-t8b1`, `cross-lane`): `BattleStart::town`; the game's siege setup (the town's facts, the defending hero raised, the native terrain and the entrance's special ground), the defender's spell points after it, the attacker's +500 (TWN-SIE-006), the garrison's survivors and the capture after an attacker's win with the attacker outside, after the winner's levels (TWN-CAP-003); a walled Stronghold's natural obstacles `TWN-STUB-8`; no version moved. **T8b2** the step onto a defended town, the merge and the defender (§9, §10), cut in two at its start (the user, 2026-11-05). **T8b2a** the town its garrison alone defends. Done (2026-11-05, `town/e09-t8b2a`, `cross-lane`): `town_visit` (the visit's mode for the player: entered, from the tile before, or refused for another team's visitor), `visit_at` reading it, `visit_town`'s `siege_start` (`Defender::Garrison` owned, `Defender::Guards` neutral, at the entrance, `BattleStart::town`), `StaticMap::town_formation` set by the game's `siege_setup`; TWN-SIE-001; `TWN-STUB-7` narrowed to a visitor of another team; the reach's loop untouched, the bench within its gate; no version moved. **T8b2b** the siege against a town's visitor and the garrison's merge (§10), kept whole (the user, 2026-11-05). Done (2026-11-05, `town/e09-t8b2b`, `cross-lane`): `town_visit` gives a town another team's visitor defends the neighbour's visit, the step onto that visitor (`besieges`) the town's siege in the walk and the passage (`TWN-STUB-7` lifted), `siege_start`'s `Defender::Hero`; the merge (TWN-SIE-002: `h3_adventure`'s `town::merge`, `AdventureState::merge_garrison`; the game's `town::merge` before `start_battle`), its slots told as `StackChanged` to each army's owner by a new `ArmyRef::Garrison` (the user's choice; no army command manages it before increment 3, `ArmyCommandError::Garrison`); batch TWN-1's row 3 reproduced; the reach's loop untouched; no version moved. Round 8 closed.
  - Round 9: **T8c** the income, the views, the observation, `docs/06-security.md` (§12, §16, §17), cut in two at its start (the user, 2026-11-05: at the Rogue). **T8c1** the income and the observation's towns. Done (2026-11-05, `town/e09-t8c1`, `cross-lane`): each owned town's `daily_income` in the day's advance (TWN-INC-001, -002), `ObjectView::town` and `GameObservation::towns` (`TownView`: the public facts, the garrison by the viewer's taverns, the owner's team's top level; TWN-VEW-001 to -003); `TWN-STUB-9` (a Rogue's Visions); no version moved. **T8c2** the Rogue's Visions, `docs/06-security.md`'s "Towns", the inbox notes, kept whole (the user, 2026-11-06). Done (2026-11-06, `town/e09-t8c2`, `cross-lane`; the security doc a `shared/` pull request): `TWN-STUB-9` lifted (TWN-VEW-003; decision 31), town part v3, `h3_heroes::power`. **T9** the fixtures, replays, properties, benchmarks, the env (§18), cut in three at its start (the user, 2026-11-06; decision 32): **T9a** the writer's town objects, the town map, its replays. Done (2026-11-06, `town/e09-t9a`, `cross-lane`): `writer::AnyTown` (random towns, main towns, names, random stacks), `writer::RandomHero`; `fixtures/maps/e09-towns-36.h3m`; golden replays `towns-s173-d21`, `-s1702-d21`, `-s3435-d21` (random) and `towns-capture-s1`, `-siege-s1`, `-visitor-s1`, `-capitol-s1`, `-income-s1`; 55 adventure replays; no version moved. **T9b** the plans' properties, cut in two at its start (the user, 2026-11-06; decision 33): **T9b1** the plans play towns. Done (2026-11-06, `town/e09-t9b1`, `cross-lane`): `TownPlan` (one to four towns in three plans of four: fixed or random, owned or neutral, garrisons, the standard and Capitol sets, visited at load), `Step::Town` and its runs, `check_towns`, the entrances' invariant, `check_town_battle_end`, the income's and the isolation's town parts, the forks' store; the cover test `the_plans_capture_and_besiege_towns`; no version moved. **T9b2** the view properties with towns, cut in two at its start (the user, 2026-11-06; decision 34): **T9b2a** the told views with towns. Done (2026-11-06, `town/e09-t9b2a`, `cross-lane`): `check_told` follows `TownCaptured`, `TownChanged`, the merge's garrison slots and a town's view; `check_town_views` (the towns' objects and views against the state); `views_move_as_the_events_say` and the boat test with the plans' towns; the cover test `town_views_move_as_the_events_say`; no version moved. **T9b2b** the hygiene property with towns, kept whole (the agent, told at its start). Done (2026-11-06, `town/e09-t9b2b`, `cross-lane`): `hygienic` (the plans' towns draw nothing public), `vary` learns towns (where unseen another owner, garrison and buildings; removed only after every seen one, added after every other) and keeps a Shipyard's boat offsets (a gap of `master`'s), `outcome` compares the Capitols' changes, `check_town_views` in both games; two unit tests; no version moved. **T9c** the benchmarks, the env, the census, kept whole (the user, 2026-11-06; decision 35). Done (2026-11-06, `town/e09-t9c`, `cross-lane`): the workloads `siege-towns-36` (`h3 adventure bench --workload siege`), `day-start-towns-36`, `reach-towns-36`, `fork-towns-36`, `fork-xl-144` re-set at `master`'s count; the env's test on the town map (`h3-sim`'s `adventure/tests/towns.rs`, the town map in the main property); the bot reports unchanged; the census: all 160 shipped maps import and build (exit criterion 1), with the towns' siege facts, halls and income; no version moved.
  - Round 10: **T10** the audit against the exit criteria; increment 1 closed; increment 2 refined. Done whole (2026-11-06, `town/e09-t10`; decision 36; `TWN-Q7`, decisions 37–40): the seven criteria hold (`E09-log.md`); TWN-SIE-001, -002, TWN-CAP-003, TWN-SET-003, -004 `verified` by batch TWN-1; increment 1 closed; increment 2 refined (construction with the town events; T11 the random dwellings tied to a town, then the survey T12).

### Exit criteria

1. Every shipped map the import refused only for towns (a main town's hero, a hero in a town) imports, or a typed refusal names what is still missing; the census is in `docs/formats/h3m.md`.
2. Towns are entered and captured, by a visit or a siege whose facts are derived from the town; the siege plays the battle lane's rules on the map.
3. A town's hall pays its owner at the day's start.
4. Every rule has an id (`TWN-*`, or `ADV-`/`GAM-` where it amends one), a source and a test; the readings at risk are confirmed by batch TWN-1 or recorded as disputes.
5. The gates hold: 100 % coverage on `h3-towns` and the town modules, golden replays with a town captured, the adventure benchmarks inside their gate, the map oracle's property plans playing towns.
6. What each viewer sees of a town is in `docs/06-security.md` and tested.
7. The env plays the maps with towns (`cross-lane`).

## Increment 2 — construction

Refined with the user on 2026-11-06 (T10; `TWN-Q7`, asked at T10's start with a first look at the audit). Built like increment 1: commands, validation, events, observation, the env, replays and the gates grow with the content. The audit of increment 1's exit criteria is in `E09-log.md` (T10).

### Decisions at the refinement (2026-11-06, the user; TWN-Q7)

36. **T10 whole** (the user at T10's start, `AskUserQuestion`; recommended): the audit, the closure and this refinement in one session and one docs-only pull request, as E08's T53. Not chosen: T10a (the audit and the closure), then T10b (the refinement).
37. **Content: construction with the town events** (recommended). **The build command:** a town's owner, in its turn, builds one of the town's faction's buildings not built and not forbidden whose requirements stand, paid from the treasury, one a town a day (the original's rules as the survey reads them: the requirements and costs, one Capitol per player, the Shipyard's water and the Grail building, which the survey places); what a new building changes of increment 1's reads at once (the hall's income, the fort's siege, the Tavern's views, the silo); the map's forbidden buildings (173 custom sets forbid some, survey `E09-towns.md` §1.3). **The map's town events** (369 on 110 towns of the shipped maps: 70 build, 105 give resources, 56 add creatures, 189 carry a message only; §1.3): their buildings and resources on their days, their creatures with increment 3's growth. **The content:** each faction's requirements and costs harvested (TD-9 settled by the survey). A building's other effects come with the increments that build them (a dwelling's creatures 3, the guild and the services 4, the Grail's 5). The env plays the build command (decision 7). Not chosen: construction alone (the town events with increment 3); construction with growth and recruitment (increments 2 and 3 in one).
38. **The first round** (recommended): a survey (T12) and its checkpoint, then the ADR amendment drafts with the design note and the cut (T13), accepted before anything is built, as increment 1 (decision 7). Not chosen: the survey alone first.
39. **`ADV-STUB-13` first, a small task T11** (recommended): the random dwellings tied to a town (classes 216 and 217 whose identifier a town of the map has: 1 397 on the shipped maps, all tied to random towns, untyped blockers since E08 T93b) take the town's drawn faction at the build (`random_dwellings_resolve` 0x502B60, survey `E08-dwellings.md` §3.2; E08 decision 231), then play as E08's dwellings; `cross-lane` in the adventure lane's import and build, map import bumped, the census re-run with the original data; before increment 2's survey. Not chosen: inside increment 2; with increment 3; the adventure lane's inbox.
40. *Agent's call (change freely):* **increment 1's design note stays in `E09-design.md`** (§1 to §22; its header: the file goes when the epic closes): about 85 lines of code comments in 37 files of seven crates, in three lanes' paths (town, adventure, battle), cite it as "`E09-design.md` §N" or, in the town modules, "design §N". Increment 2's note joins the same file (T13) as its Part D, its sections numbered from §23, so no citation changes meaning. Not chosen: E08's way (the note moved into the log at the closure, its citations rewritten).

### Decisions at the survey's checkpoint (2026-11-07, the user; TWN-Q8)

41. **TD-9: the executable's list** (recommended; survey `E09-construction.md` §6, §11): the Conflux's upgraded Altar of Fire (40) needs the Altar of Fire (33) and the upgraded Altar of Air (38); a row of an experiment batch TWN-2 observes the original's hall, and its verdict overrides. Not chosen: the list without an experiment; VCMI's and the fandom wiki's (the Altar of Fire).
42. **TD-11: the town's owner builds and pays** (recommended; VCMI's rule): a TWN-2 row (two allied humans in hot seat, the visitor at the ally's hall) observes the original, which shows no owner test on the hall's path (§1.1, §1.4); revisited if it lets the visitor build. Not chosen: the owner without an experiment; the reading's (the current player in any town it visits, from its own treasury).
43. **One a town a day for every player** (recommended; §3): the computer's every other day on Easy and Normal comes with the computer player (E10, E13); the day's mark is kept across a capture and cleared when the town passes from a team without a human to a team with one, as read. Not chosen: a difficulty in the setup with the handicap now.
44. **The town events as the original plays them** (recommended; §8 to §10): at the owner's turn start, after the map's timed events, in the map's order; their days, players and kinds as the map's events'; the resources, then the buildings (the event's bits through the town's faction, less what stands, what the faction lacks, what the event's own buildings supersede and the Shipyard without its spot; no requirement, forbidden, Capitol, Grail, cost or day's-mark test; with the heroes' visit), then the creatures (the level's upgraded dwelling, else its dwelling, else lost). **T-8 is not a quirk to fix** (an event's Capitol beside the owner's other one stands); **TD-12 the original's day** (an every-day event fires from its first day, not VCMI's day before). Not chosen: one Capitol per player for events too; TWN-2 rows for both first.

### Decisions at the drafts (2026-11-07, the user; TWN-Q9)

Asked at T13's start, before the drafts were written (T13 kept whole, the user).

45. **The build is a town command** (recommended): `GameCommand::Town(h3_towns::TownCommand::Build
    { town, building })`; `h3-towns` checks the building (buildable now, the day's mark) and names
    the price, the game the turn, the owner and the treasury, then pays and applies, as
    `BuildBoat`; later town actions join `TownCommand`. No hero in the town (the original's town
    list opens the hall). Not chosen: a game command `GameCommand::Build` with each later town
    action its own variant; a pending decision opened by entering an own town.
46. **The Shipyard's water now** (recommended; `TWN-STUB-2`'s Shipyard half moved from increment
    4): the adventure fixes each town's boat spot when the game is built, as a Shipyard's tile
    (ADV-SHY-001); without one the Shipyard is forbidden from the start and a custom set's built
    Shipyard removed, as the original; the build and the town events skip it; the boat stays
    increment 4's. Not chosen: the Shipyard refused until increment 4 (the Castle's Lighthouse with
    it); buildable everywhere until then.
47. **The views as the original shows them** (the user: "this depends on what the original does;
    if a visiting ally hero sees the buildings, they should be revealed to them upon the
    visitation event"): the owner sees its town's buildings (the town list opens its town screen at
    any time); a player whose hero enters an ally's town learns them at that visit (the town screen
    opens for an allied town, survey `E09-towns.md` §7.2; with E10's teams); whether a town was
    built in today is public where the town is seen (the popup's portrait); the fort and the
    Capitol stay public, the top level's facts as they are; nobody else learns the buildings. Not
    chosen: the owner's team at any time; also at Visions' top level; the owner alone.

### Decisions at the checkpoint (2026-11-07, the user; TWN-Q10)

48. **The drafts accepted as written** (recommended): `docs/lanes/town/adr-drafts/0028-increment-2.md`,
    `0016-increment-2.md`, `0017-increment-2.md`, applied into `docs/adr/` by the `shared/` task
    T15 after batch TWN-2, with its verdicts. Not chosen: accepted with changes.
49. **The cut as proposed** (recommended; design §35): batch TWN-2 first (T14), the `shared/` task
    (T15), the part and the harvest (T16a, T16b), `h3-towns` (T17), the water, the command and the
    town events (T18a to T18c), the gates and the env (T19), the audit (T20). Not chosen: TWN-2
    alongside the build; fewer, larger tasks.
50. **The exit criteria as proposed** (recommended; below, design §35).
51. **The agent's calls kept** (recommended; design §26 to §31): the hall's offer (a horde as its
    upgraded horde), the day's mark a flag, the town's boat spot as the town object's
    `Resolved::BoatTile` fixed after the random dwellings resolve (until the build task reads the
    original's order), one `TownChanged` for the town's seen facts; **T-9 fixed without a flag**
    (the event loop's bits 41 to 43 read past the table: `TWN-QUIRK-7` with the build). Not chosen:
    T-9 with a `faithful` flag; changes now.

### Decisions at T18b2's start (2026-11-10, the user; SRV-Q26)

52. **T18b2 cut in two:** T18b2a the views and events of §31 with SRV-Q26's town gap; T18b2b the
    legal builds, `town_offer`, the bench gate, the plans building, the rollout's choice. Not
    chosen: three parts (the gap a task of its own); T18b2 whole.
53. **Every viewer's changed view of a town told to it** (the agent's recommendation, after the
    user's first pick was a misreading): a small `TownChanged` with the view's facts, then a
    `TownStackSeen` per shown stack and a `TownIncomeSeen` per income line (`GameEvent` stays
    `Copy`), after a build, a capture, a siege's merge, a garrison's battle and the day's start; it
    replaces decision 51's one `TownChanged` for the seen facts and covers a neutral garrison
    emptied by another player's battle and a new Tavern's raised levels. Not chosen: the whole view
    in one `TownChanged` (fixed arrays, every event larger); a notice and a query.
54. **Visions' reach stubbed** (`TWN-STUB-13`, the server lane told): a hero's step, army or Power
    moving another team's town in or out of its viewer's top level is not told. Not chosen: each
    Visions holder's reach compared after every command now.

### Decisions at T18b2b's start (2026-11-10, the user)

55. **T18b2b whole** (recommended): the listing, `town_offer`, the bench gate, the plans building
    and the rollout's choice in one session and one `cross-lane` pull request. Not chosen: two
    parts (the listing, the offer, the rollout and the bench; then the plans' new checks).
56. **The env's rollout skips the builds until T19** (recommended): its random agent draws from
    the listed commands but a town's build, which has no action before T19's build entry (drawn,
    it would end the turn); nothing in the env moves; T19 drops the skip with the entry. Not
    chosen: kept, a drawn build ending the turn (the town map's random games moved).

### Decisions at T18c's start (2026-11-10, the user)

57. **T18c whole, the plans' checks to T19** (recommended): the game's town events, their wire
    mapping and day 1's in one session and one `cross-lane` pull request; the plans'
    `check_towns` and `check_rewards` taught the events' builds and gains in T19, with the writer
    that first gives the plans' towns events (the writer writes none before T19, so checks taught
    now would run on nothing). Not chosen: as queued (the checks now, unexercised); two parts (the
    resources, `TownEventFired` and day 1; then the buildings, the views and the checks). The
    user also had the hygiene property's CI counterexample fixed first (#822).

### Decisions at T19's start (2026-11-10, the user)

58. **T19 cut in three** (recommended, as increment 1's T9, decision 32): **T19a** the writer's
    town events, the map and its scripted golden replays; **T19b** the plans (the step `Build`,
    `check_towns` and `check_rewards` taught the events, decision 57, the legal-builds,
    refused-build, told-views, hygiene and mark-clearing properties); **T19c** the env's build
    entry (the AI lane's action encoding), the rollout's skip dropped (decision 56), random play
    with builds, the benchmarks and the census. Not chosen: the plans folded into T19a (two
    parts); T19c cut again (the env and random play; the benchmarks and the census).
59. **Increment 2's own map** (recommended): `fixtures/maps/e09-builds-36.h3m` carries the Castle
    by water and the one inland, the Conflux, the town events and the custom set forbidding a
    requirement, so that the town map `e09-towns-36.h3m` and its replays, the env's seeds and the
    four `towns-36` workloads stay as they are (design §32 had the town map gain them). The env's
    and the benchmarks' builds (T19c) may use either map. Not chosen: the town map extended (eight
    replays re-recorded, the env's seeds searched again, four workloads re-set).

### Decisions at T19b's start (2026-11-10, the user)

60. **T19b whole** (recommended): the plans' towns given events, the step `Build` with runs of
    builds, `check_timed` and `check_towns` taught the events' gains and builds, the towns' cover
    test counting them, the hygiene and told-views properties with both, in one session and one
    `cross-lane` pull request. Not chosen: two parts (the events and their checks; then the step
    and the views).
61. **`master`'s counterexample of the plans' gains fixed first** (recommended): the adventure
    lane's inbox entry of T19a (a guarded Mystical Garden's gain expected before the joining
    monster's treasure), reproduced on `master`'s strategy and fixed in the same pull request,
    since T19b's new plan field changes the draws and its seed then replays another case. Not
    chosen: left to the adventure lane.

### Decisions at T19c's start (2026-11-10, the user)

62. **T19c cut in two, the env first** (recommended): **T19c1** the env's build entry and
    building head (the AI lane's action encoding v9), the rollout's skip dropped (decision 56), a
    test playing the town map to its end of days with builds, random replays with builds, the
    town map's workloads re-baselined where their random games moved, the AI lane's inbox told;
    **T19c2** the new benchmark workloads against `master` and the census of the 160 shipped maps
    with the original data, the map client's inbox told. Not chosen: the census and the new
    workloads first (the env's random games would then move the workloads a second time); T19c
    whole (one long session, one pull request over the AI, adventure and server lanes' paths).

### Decisions at T19c2's start (2026-11-11, the user)

63. **T19c2 whole** (the agent recommended the census first, while the original data were
    staged, and the workloads in a later session, which needs no original data): the census of
    the 160 shipped maps, the new benchmark workloads against `master` and the map client's inbox
    in one session and one `cross-lane` pull request (the benches README's rows in a `shared/`
    one). Not chosen: the census now and the workloads next; the workloads first.

### Tasks (outline; queue entries in `docs/lanes/town/QUEUE.md`, each task's cut confirmed at its start)

- **T11 The random dwellings tied to a town** (`ADV-STUB-13`, decision 39; `cross-lane`). Done 2026-11-06 (map import v20; `E09-log.md`).
- **T12 The construction survey** (decision 38; survey `E09-construction.md`), cut in two at its start (the user, 2026-11-06): **T12a** the build command's checks, what a build does, the cost and requirement tables, VCMI and the wiki compared: done 2026-11-07 (§0 to §7; TD-9 kept, TD-11 new; `E09-log.md`). **T12b** the town events, the census of the shipped maps, the disputes and quirk candidates of both parts, the checkpoint with the user: done 2026-11-07 (§8 to §12; TD-12 and T-8 new; `TWN-Q8`, decisions 41–44; `E09-log.md`).
- **T13 The ADR amendment drafts, the design note (Part D of `E09-design.md`, §23 to §36) and the cut**, kept whole at its start (the user): done 2026-11-07 (`TWN-Q9` before the drafts, decisions 45–47; the checkpoint `TWN-Q10`, decisions 48–51; `E09-log.md`).
- **T14 Batch TWN-2** (design §33; TD-9's and TD-11's rows), cut in three at its start (the user, 2026-11-07, as TWN-1's T3a to T3c): **T14a** the spec and template and **T14b** the harness's hall path, the recipe and two runs: done 2026-11-07 (`experiments/results/E09-batch-2a.md`, `-run2.md`; `E09-log.md`). **T14c** the scoring, kept whole at its start (the user): done 2026-11-07 (survey `E09-construction.md` §13: TD-9 as the reading, TD-11 refused by the build dialog's owner test; decisions 41 and 42 stand; the town screen's display pieces, nothing to build, no `T-10`; `E09-log.md`).
- **T15** `shared/`: the drafts into `docs/adr/` with TWN-2's verdicts, `docs/03`'s terms, `docs/06-security.md`'s words (design §35), kept whole at its start (the user): done 2026-11-07 (ADR-0028 points 2, 5, 6, 9; ADR-0016 points 1, 4, 6; ADR-0017 points 1 to 4, 6 to 10; the drafts deleted; `E09-log.md`).
- **T16a** the part's requirements, costs and the role `shipyard` (§24, part v4), kept whole at its start: done 2026-11-07 (part v4; the adventure replays' `town_ruleset_hash` line, `cross-lane`; `E09-log.md`). **T16b** their harvest (§25, `cross-lane`, original data), kept whole at its start: done 2026-11-07 (the base and AB packs re-harvested; the adventure replays' `town_ruleset_hash` line, `cross-lane`; `E09-log.md`).
- **T17** `h3-towns`: the day's mark, the store's writes, the rules, `TownCommand` (§26, §27), cut in two at its start (the user, 2026-11-09): **T17a** the mark, `built_with` and the store's writes: done 2026-11-09 (town state hash v2, game state hash v26, `cross-lane`; TWN-BLD-004, -005; `E09-log.md`). **T17b** the rules that decide a build, `TownCommand` and its errors, the other catalog entries, `TWN-QUIRK-7`: done 2026-11-09 (no version moved; TWN-BLD-001 to -003, -006, -007, TWN-EVT-003; `E09-log.md`).
- **T18a** the Shipyard's water (§28), kept whole at its start (the user, 2026-11-09): done 2026-11-09 (adventure ruleset part v19, `cross-lane`; TWN-SET-011; `E09-log.md`); **T18b** the command, the legal builds, the day's start, the capture's mark, the views (§29 to §31), cut in two at its start (the user, 2026-11-09): **T18b1** the command, the day's start, the capture's mark: done 2026-11-09 (adventure replay format v11, `cross-lane`; TWN-BLD-001, -004 the game's halves; `E09-log.md`); **T18b2** the legal builds and the views, cut in two at its start (the user, 2026-11-10; decisions 52 to 54): **T18b2a** the views and events with SRV-Q26's town gap: done 2026-11-10 (no version moved, `cross-lane`; TWN-VEW-001 amended, TWN-VEW-004, `TWN-STUB-13`; `E09-log.md`); **T18b2b** the legal builds and `town_offer`, kept whole at its start (the user, decisions 55, 56): done 2026-11-10 (no version moved, `cross-lane`; TWN-BLD-001 amended; `E09-log.md`); **T18c** the town events at the turn start (§30), kept whole at its start with the plans' checks moved to T19 (the user, decision 57): done 2026-11-10 (protocol v41, `cross-lane`; TWN-EVT-001, -002, -004, TWN-EVT-003's game half, GAM-CAL-004 amended, `TWN-STUB-10`; `E09-log.md`).
- **T19** the writer's town events, fixtures, replays, properties (with the plans' `check_towns` and `check_rewards` taught the events' builds and gains, decision 57), benchmarks, the env, the census (§32), cut in three at its start (the user, decisions 58, 59): **T19a** the writer's events, the builds map and its scripted replays: done 2026-11-10 (no version moved, `cross-lane`; `writer::TownEvent`, `e09-builds-36.h3m`, `builds-week-s1`, `-capture-s1`, `-events-s1`; `E09-log.md`); **T19b** the plans, kept whole at its start with `master`'s counterexample of the plans' gains fixed first (the user, decisions 60, 61): done 2026-11-10 (no version moved, `cross-lane`, tests only; `E09-log.md`); **T19c** the env, random play with builds, the benchmarks, the census, cut in two at its start (the user, decision 62): **T19c1** the env and random play: done 2026-11-10 (the AI lane's action encoding v9, `cross-lane`; `builds-s262-d14`, `-s271-d14`, `-s290-d14`; three workloads re-baselined; `E09-log.md`); **T19c2** the new benchmark workloads and the census, kept whole at its start (the user, decision 63): done 2026-11-11 (no version moved, `cross-lane`; `legal-towns-36`, `day-start-builds-36`; the census of exit criterion 6 in `h3-map`'s `original_data`; `E09-log.md`).
- **T20** the audit against the exit criteria; increment 2 closed; increment 3 refined.

### Exit criteria

Accepted at T13's checkpoint (decision 50; design §35; increment 1's: `E09-archive.md`):

1. A town's owner, in its turn, builds a building of its town's faction that the original's hall
   offers it (its requirements in the ever-built set by the executable's lists, not forbidden, the
   Shipyard only with water, one Capitol a player, the hordes as their upgrades), one a town a day,
   paid from its treasury at `Building.txt`'s costs; every other build is refused, typed, changing
   nothing (TWN-BLD-001 to -007, TWN-SET-011).
2. A build changes increment 1's reads at once: the hall's income, the fort and the siege's facts,
   the Tavern's view levels, the silo, the Capitol (tests per role).
3. The map's town events fire as the original's: their days, players and kinds, at their owner's
   turn start after the map's timed events, in the map's order; their resources, then their
   buildings without the hall's tests; their creatures registered for increment 3 (TWN-EVT-001 to
   -004; T-8 and TD-12 as decided).
4. The views are the original's: the owner sees its buildings, everyone who sees the town its
   day's mark, fort and Capitol; nothing else leaks (the hygiene and told-views properties with
   builds; `docs/06-security.md`).
5. The env plays the build; the plans build; golden replays cover a week of builds, a capture
   after a build and the town events, and the builds map's test each refusal (a replay holds no
   refused command, T19a); determinism and the forks' sharing hold (a build copies one town)
   (worded as built by T20).
6. With the original data all 160 shipped maps import, build and play their town events over
   their first days; the census (the Shipyards removed for want of water, the events fired, built
   and skipped) is recorded against the survey.
7. Batch TWN-2 is scored and its verdicts applied (TD-9, TD-11).
8. The gates hold (100 % coverage, the scoped verify, CI's full verify); the versions are bumped and
   recorded; the other lanes' inboxes are told (the AI lane's encoding, the map client's town
   screen, the server lane's wire for the command and the events); the server's manifest carries
   the part's hash since its own E16 T4 (worded as built by T20).

## Increment 3 — growth, recruitment and the army rows

Refined with the user on 2026-11-11 (T20; `TWN-Q11`, asked at T20's start with a first look at the audit). Built like increments 1 and 2: commands, validation, events, observation, the env, replays and the gates grow with the content. The audit of increment 2's exit criteria is in `E09-log.md` (T20).

### Decisions at the refinement (2026-11-11, the user; TWN-Q11)

64. **T20 whole** (the user at T20's start, `AskUserQuestion`; recommended): the audit, the closure and this refinement in one session and one docs-only pull request, as T10 (decision 36); a gap needing code queued as a small task. Not chosen: T20a (the audit and the closure), then T20b (the refinement).
65. **Content: growth, recruitment and the army rows** (recommended). **The weekly growth** of a town's dwellings: each dwelling's creatures a week, the castle's bonus by the fort's level, the hordes, the week's creature (drawn from a stream of its own, ADR-0017 point 4; E08 decision 197) and the month's kinds with the Plague, the owned dwellings on the map where the original's growth reads them (the survey; the inbox's E08 T94a, T94b, T97a notes), the town events' creatures (`TWN-STUB-10`: 59 firings on the shipped maps in their first days, T19c2's census); a dwelling's first creatures at its build (ADR-0017's increment 2 note). **Recruitment** at a town's dwellings into the garrison or the visiting hero through E08's hire dialog, reused (`HireSource` with a town's dwelling, `HireTarget` with the garrison; the inbox's E08 T95b note; the env's four purchases). **The town's two army rows:** the garrison as an army of E08's army commands (`ArmyCommandError::Garrison` lifted), a garrison hero and the heroes' swap between the visitor's row and the garrison's, and what a garrison hero changes of increments 1's and 2's reads (the siege's defender, TWN-SIE-001; the views' marks, TWN-VEW-001). The env plays the new commands (decision 7). **The Tavern becomes increment 4** of the sketch (its hire with the pool's offer and the eight heroes' limit, the hero classes' tavern weights, a defeated player's heroes, `ADV-STUB-9`'s rehire with E10, `Marshland Menace`'s tavern experience, the Tavern's information and the Thieves' Guild); the mage guild and the services become increment 5, travel and the Grail 6. Not chosen: as sketched (the Tavern's hire, its information and the Thieves' Guild in increment 3 too); growth, recruitment, the army rows and the Tavern's hire, with its information and the Thieves' Guild later.
66. **The first round** (recommended): a survey (T21: the code reading of `Heroes3.exe` for the week's growth, a dwelling's recruitment and the town screen's two rows and swap, VCMI and the wiki compared, a census of the shipped maps) and its checkpoint, then the ADR amendment drafts with the design note's Part E and the cut (T22), accepted before anything is built, as decisions 7 and 38. Not chosen: the survey alone first.
67. *Agent's calls (change freely):* **the design note's Part E** in `E09-design.md`, its sections numbered from §37, as decision 40. **The renumbering:** the live citations of the sketch's increments (the rules, the stubs, the town modules' comments, the queue; ADR-0016, -0017, -0028 and `docs/06-security.md` in `shared/e09-t20-increments`) renumbered by T20; the log, the archive, the surveys and the design note's Parts A to D keep their words, as E08's sketch keeps its trail. **The army rows with E08's increment 12:** its garrisons (classes 33, 219) exchange armies with a hero of their owner (E08 decision 295), as a town's garrison will: T21 reads the original's town screen and the adventure lane's T108a its garrison dialog, and the two lanes agree one army reference through their inboxes before either drafts (E08 T108b, T22); built once, by whichever lane builds first, as decision 4's hire dialog (the adventure lane's inbox told). **The inbox's 2026-11-11 note kept as built:** a siege won by a player who holds another Capitol tells the old owner the town with its Capitol before the limit demotes it (each event tells the town as it stood; the plans' check compares each viewer's last `TownChanged`).

68. **T21 whole** (the user at T21's start, `AskUserQuestion`; the agent recommended two parts, growth first, then recruitment and the rows): the survey in one session and one docs-only pull request. Not chosen: two parts; three (growth, recruitment, the rows).
69. **TD-13, a creature's month** (`TWN-Q12`; the user's own answer, "fix-optional flag"; survey `E09-growth.md` §3, §16): a quirk (candidate T-13), class `fix-optional`: faithful, only the index whose creature is the month's doubles (the original's code, the wiki, VCMI's forum); with the flag, the level whichever of its creatures is the month's (VCMI 1.7.5's code). Registered by its building task.
70. **TD-14 and T-12, the Plague in a neutral town** (`TWN-Q12`; the user's own answer, "fix-optional"): class `fix-optional`: faithful as read (the full growth taken off a count that got half of it); with the flag, every town keeps half of its count before the week.
71. **T-11, the Portal of Summoning's first creature** (`TWN-Q12`, recommended): drawn when the Portal is built and when its owner flags a dwelling while it has none, besides each week; the original's draw at the town screen is not modelled. Not chosen: only each week (the computer's path).
72. **TD-15, a neutral town's garrison week** (`TWN-Q12`, recommended): the reading (survey §4). Not chosen: VCMI's approximation.
73. *Agent's calls (change freely):* TD-16 (the Portal: a dwelling, then one of its creatures; the count set; no Plague) and TD-17 (an ally's visitor moves no hero, E10) as read; T-10 fixed by proposal (a town's counts saturate where the original's 16 bits wrap); the army reference (survey §15: the town's upper bar `ArmyRef::Garrison` or the garrison hero's, a map garrison a sibling reference, one owner rule) proposed in the adventure lane's inbox, settled in T22's and T108b's drafts; batch TWN-3's six rows (survey §14) for T22's cut.

74. **T22 in two halves, batch TWN-3 its own task** (`TWN-Q13`, the user at T22's start; recommended): **T22a** growth's drafts and the design note's Part E from §37 (docs only); **T22b** recruitment's and the two rows' (the army reference after the adventure lane's T108b answers T21's proposal), the building tasks' cut, the exit criteria and the checkpoint `TWN-Q14`; **T23** batch TWN-3 (survey §14), cut at its start, as increment 2's T13 and T14. Not chosen: T22 whole without the batch, the army reference settled with the user then; batch TWN-3 first.
75. **One towns' stream** (`TWN-Q13`; recommended): a new named kernel stream (`StreamId::TOWNS`, `shared/`) for every weekly town draw: the week's kind and creature, the neutral towns' garrison weeks, the Portals' weekly picks; the game's stream (the weekly objects, the month, the spawn) shifts nowhere. Not chosen: the week's creature alone on its own stream (E08 decision 197), the garrisons and the Portals on the game's in the original's order.
76. **The Legion's growth as hero effects** (`TWN-Q13`; recommended): `HeroEffect::TownGrowth` (the five pieces, by level) and `HeroEffect::OwnerTownGrowth` (the Statue, in basis points) in the core (pack format v52, `shared/`; the base and SoD packs' artifacts, `cross-lane`), derived by `h3-heroes` with each worn type once and a worn combination's parts counting (ADR-0013 point 16.4's draft). Not chosen: town part parameters naming the six artifacts.
77. **The week's kind in the game state** (`TWN-Q13`; recommended): beside the month's kind, `WeekStarted` carrying it and the observation showing it as the month's (`cross-lane`, with the protocol's mapping). Not chosen: the town store with a town event.
78. *Agent's calls of T22a (change freely; listed for `TWN-Q14`):* a horde's growth the core's `horde_growth` (the executable's horde table holds the same figures); `h3_towns::WeekKind` the town crate's type, its value the game's; the eligible week's creatures the town records' levels, an RoE map's only the records with `roe` (a setup flag from the import, map import v22); a `week_of` week drawn then overwritten, the month after it the level's base creature's without the creature's draw (`new_month` 0x4C8F63); the counts bounded at 32 767 (T-10); the external dwellings derived from the owners at each step, by a dwelling's first creature; the Portal drawn at a command's build from the builder's stream, at an event's from the towns' stream, at the setup from the setup stream, at a flagged dwelling from the visitor's, never at a capture (an open point); the week's, the garrisons' and the Portals' loops in `TownId` order; the owner's view showing the counts and the Portal; the quirks planned as `TWN-QUIRK-8` (T-10, fixed), `-9` (T-12), `-10` (T-13). Design note §37 to §47.

79. **T22b whole** (the user at T22b's start, `AskUserQuestion`; the agent recommended the design first,
    then the cut, the exit criteria and the checkpoint as T22b2): recruitment's and the rows' drafts,
    Part E from §48, the cut, the exit criteria and `TWN-Q14` in one session. The army reference was
    settled by the adventure lane's T108b before it (E08 decision 305, T21's proposal as written;
    the user at T22b's start: "decided by the other lane and merged"). Not chosen: the design, then
    the plan; recruitment, then the rest.
80. **The town's two rows open no decision** (`TWN-Q14` (1), recommended; design note §52): in its
    turn with no decision open, the owner's army commands name an own town's upper bar alone or
    with its visitor, by E08's one owner rule, as the original's town screen opens at will. Not
    chosen: E08's `Exchange` decision reused, opened by a town command and closed.
81. **The garrison hero's record moves whole into the town's** (`TWN-Q14` (2), recommended; §53):
    `Holds::Town`'s garrison hero, its army, points, marks and bonuses kept; the turn's, the day's
    and the week's steps, the income and the Legion's share reach it explicitly; not on the map.
    Not chosen: kept among the heroes on the map with a placement flag; leaving the map and
    dropping its on-map state.
82. **A capture's empty Portal is drawn** (`TWN-Q14` (3), recommended; §45, §51): at a capture that
    finds a standing Portal empty, from the capturer's stream after the capture's own draws (a
    human's capture opens the town screen, which draws at once). Not chosen: no draw at a capture.
83. **The cut, the exit criteria and the agent's calls as written** (`TWN-Q14` (4), recommended):
    the building tasks T23 to T30 in rounds 2 to 8, the rows after E08's T114a and T115a (§56); the
    eleven exit criteria below (§57); decision 78's calls and T22b's (§49 to §56): recruitment by
    building (`TownCommand::Recruit { town, building }`), the dialog opened at a count of 0 too, a
    Portal with nothing summoned refused, the town's refusals given as `HireError`'s, the hire's
    target the town's upper bar and never the visitor, `HireSeen` in the view and the event, the
    hero moves as `AdventureCommand::TownHeroes` (`Enter`, `Leave`, `Swap`), `GarrisonHeroChanged`,
    the own hero view's place, each env entry with its command's task (v10, v11), batch TWN-3's
    row 6 with the garrison hero's points, `TWN-QUIRK-11` for T-5.
84. **T23 kept whole** (the user at T23's start, asked; recommended was three parts: growth's rows,
    row 6, the scoring), its branch `cross-lane` (the battle lane's experiments README; the
    common capture harness). The week's and month's kinds forced as draws by xdd.dll, not written
    (survey §17: the globals are written by the draw and read straight after).
85. **T24 kept whole** (the user at T24's start, asked; recommended was two parts: the core code
    with ADR-0013, then the other ADRs, the glossary and the security lines). *Agent's calls*
    (change freely): `town_growth` collides in a list only at one level; the bound
    `TOWN_GROWTH_LEVELS` in `h3-content`; the two flags off in the synthetic packs' profiles (as
    the adventure's); the `synthetic-ext` Storm Regalia carries both kinds; ADR-0016's and
    ADR-0017's increment 3 texts placed after each point's increment 2 text (ADR-0016 point 3's
    garrison hero at the point's end, before E08's increment 12 text once T112 adds it).
86. **T25a kept whole** (the user at T25's start, asked; recommended was T25a in two: the part v5
    with its harvest first, then the store v3 with TWN-GRO-001 and -005). *Agent's calls* (change
    freely): `CREATURE_INDEXES` and `MAX_AVAILABLE` at the crate's root (design §40's `INDEXES`);
    the core passed to `Towns::build` and `town_setup` for the growths (one fact, held once, not
    copied into the part); the store's public `write(town, Town)`, its closure write renamed
    `update`; `GAME_STATE_HASH_VERSION` 28 taken now (the store's v3 moves every game hash), so
    T26a's week kind is v29; the harvest refuses a horde record whose growth is not its creature's
    `horde_growth`; the synthetic `vale`'s upgraded horde without a role (its levels have no
    upgrade), its Portal the Lookout's and its week's building the Grail's (no new building, so
    no synthetic id or legal command moves); the garrison week's weights one to six.
87. **T25b in two** (the user at T25b's start, asked; recommended): **T25b1** the week and the
    month (`WeekKind`, TWN-GRO-003, -004, `TWN-QUIRK-9`, `-10`), which draw nothing; **T25b2** a
    neutral town's garrison week and the Portal's draw (TWN-GRO-006, -007). Not chosen: T25b
    whole; T25b1 with the inbox's hygiene failure. *Agent's calls* (change freely): the month's
    kind as the towns read it the town crate's `MonthGrowth` (the game's `MonthKind` mapped to it
    by T26a); `WeekKind::names` and `bonus` public; the fixture's `core_with` (a profile's flags).
88. **T25b2 kept whole** (the user at T25b2's start, asked; recommended; not chosen: in two, the
    garrison week then the Portal; whole with the inbox's hygiene note). *Agent's calls* (change
    freely): `garrison_week` takes the army's slots and a stack's most from the game (`rules`,
    the adventure part's; the room ADV-ARM-007's, one army rule), returns the garrison in slot
    order and the town; a level the record lacks, a creature growing none and a growth above a
    stack's most add nothing (after the sums); `summon` checks the standing Portal itself (no
    draw without one) and empties the Portal without a dwelling (no draw); the fixture's AI values
    (ten times a handle) and `part_changed`.
89. **T26a in two** (the user at T26's start, asked; recommended): **T26a1** the towns' growth in
    the day with every week a normal one (each town's inputs with the Legion's two effects from
    `h3-heroes`, the week and the month in the day's order, the events' creatures with
    `TWN-STUB-10` lifted, the quirk flags' "planned" marks), no version moved; **T26a2** the week's
    kind (the towns' stream, the game state's week and hash v29, the draw with the setup's `roe`
    and map import v22 or the next free after E08's T113b, `WeekStarted`'s kind, the observation
    and the protocol, the month after a `week_of` week, the inbox's T97a note). Not chosen: T26a
    whole; the week's kind first (it races T113b for map import v22). *Agent's calls* (change
    freely): `h3_heroes::town_growth` and `owner_town_growth` beside the day's income in
    `day.rs`; the game's `town/growth.rs` with `inputs` (once a week, kept for the month of the
    same day), `grow_week`, `grow_month`; the month's block inside the week's in `advance_day`
    (a month's first day is a week's); a base dwelling counts at its upgrade's index only where
    the level has an upgrade; an event's creatures held at the counts' bound (`TWN-QUIRK-8`) and
    told by no event until T26b's views.
90. **T26a2 whole** (the user at T26a2's start, asked; recommended was the engine now and the
    telling with T26b's protocol work, one bump instead of two): the towns' stream and the week
    in the game state (hash v30, after E08 T114a2's v29), the draw with the setup's `roe` (map import v23), the kinds into
    the towns' week and month, the month after a `week_of` week, `WeekStarted`'s kind,
    `GameObservation::week` and the protocol (v53: the server lane's T11 and T12 and E08 T114a2 took v50 to v52); T26b bumps the protocol again for the views.
    The same session classified the inbox's 2026-11-11 hygiene note (the user's choice): a
    property plan's fault, fixed in the adventure lane's `view.rs` in this pull request. *Agent's
    calls* (change freely): the draw in `h3-towns` (`draw_week`, `week_creatures`,
    `building_week`), the game state's `roe` beside the week, the chance's draw before the
    creature's with no name index, the wire's `Week::Of` named as the engine's.
91. **T26b whole** (the user at T26b's start, asked; the agent recommended two parts, the draws
    then the owner's view with the protocol; not chosen: three, the week's draws, the Portal's
    other moments, the views). *Agent's calls* (change freely): a dwelling's flag named by the
    adventure's outcome (`AdventureOutcome::flagged_dwelling`, set in `enter_dwelling`); the game's
    `town/garrison.rs` and `town/portal.rs` with `Draws` and the state's `town_draws`;
    `h3_towns::has_portal`; a build draws when it makes the Portal stand, inside the build's
    `Told`; "holds nothing" is `portal() == None`; the counts and the Portal in
    `TownBuildingsView` (`available`, `portal`) as design §47 says, on the wire `TownBuildings`'
    two fields and `Summoned`; the week's views taken before its growth for every viewer and town,
    told at the towns' day; the growth tests' rules without the garrison week (odds 0).
92. **T27 whole** (the user at T27's start, asked; the agent recommended two parts, the engine,
    the wire and the replays first, then the env's `RECRUIT`; not chosen: three, the town's pure
    rules first with a second protocol bump). The user's choice is the AI lane's `cross-lane`
    consent for the env's encoding v10. *Agent's calls* (change freely): the Portal holding
    nothing refused by `h3_towns::recruit_source` with the record; `h3_towns::recruiting` for the
    legal set (one pass); `recruit_stock` without the core; the town's refusals as their own
    `RecruitError`, given as `HireError`'s; the adventure's `check_join` for a town's purchase
    (the room and the price) and `hire` returning the garrison's slot, which the game tells as
    `StackChanged`; `HireSeen` in `h3-game`'s observation, replacing the view's and the event's
    type and anchor; `GameState::hire_stock` public for the env; `RECRUIT` as entry 31 with
    `BUILD`'s heads.
93. **T28 in two, T28a whole** (the user at T28's start, asked; the agent recommended T28a in two
    more, the town's bars first, then the garrison hero). The user's choice is the AI lane's
    `cross-lane` consent for the env's encoding v11. *Agent's calls* (change freely): the moves
    a **town command** (`TownCommand::Heroes { town, change: TownHeroChange }`), not design §53's
    `AdventureCommand`: they are the town screen's, as the build and the recruitment, so they take
    the town's owner check, its `Told`, its replay word and its env heads; their rules stay the
    adventure's (`AdventureState::move_town_hero` with its `TownHeroMove`, `check_town_hero`,
    `TownHeroError` mapped one to one onto eight `TownCommandError`s); the garrison heroes in a
    state block of their own (`AdventureState::town_heroes`, `Option<Arc<…>>` by town), not in
    the static map's `Holds::Town` (which cannot change in play) nor on `HeroOnMap` (a field
    there costs every fork), their marks kept in E08 T115a's block by hero id (no move at
    `Enter` or `Leave`; the day's drops reach them); the most heroes on the map a town part
    parameter `most_heroes` (8; town part v6, as Visions' until the Tavern reads it);
    the town's garrison named while a garrison hero stands there refused as another's
    (`ArmyCommandError::Garrison`); two adventure events `GarrisonEntered`, `GarrisonLeft` (the
    viewers of the entrance; the owner moves its own view) in place of design §53's
    `GarrisonHeroChanged`, which T28b's level 3 view may add; the owner's garrison heroes a list
    of their own in the adventure observation (`garrison_heroes`, `GarrisonHeroView`) and in
    `GameObservation::heroes` with their details, not a place on `OwnHeroView`; `OwnHeroes` over
    them too; the town's views unchanged (the garrison hero in them is T28b's TWN-VEW-001);
    `TWN-STUB-14`: until T28b a garrison hero does not defend, its town falls as T-5's, the hero
    back to the pool (`release_town_hero` before the capture); `TOWN_HEROES` entries 32 to 34
    with the tile head.
94. **T28b in two, T28b1 now** (the user at T28b's start, asked; the agent recommended three
    parts, the visits and the view apart; not chosen: the visits first, whole): **T28b1** the
    garrison hero's day and income with growth's inputs (TWN-ROW-005; ADV-MOV-002, GAM-RES-003,
    -005 amended; design §53); **T28b2** the visits of another team (rows 1 and 3, TWN-SIE-001,
    -002, TWN-CAP-003, GAM-BAT-001), T-5 (`TWN-QUIRK-11`), `TWN-STUB-14` lifted and level 3's
    view (TWN-VEW-001) with the protocol (design §54). The cut is the adventure lane's
    `cross-lane` consent for T28b1's paths in its crates. *Agent's calls* (change freely): the
    garrison heroes' turn start `start_town_heroes` in the town lane's `src/town/rows.rs`, called
    last by `start_turn`, written only where the points change; the marks' drops change the block
    by hero id directly (`change_marks` admits only heroes on the map: the gap T28b1 found);
    `upper_bars` in `src/town.rs` (each owned town's garrison hero's army, else its garrison);
    the week's resources a short list of the creature types with an ability, not a set of every
    stack's (the bench); the Legion summed by level, saturating; no version moved.
95. **T28b2 whole** (the user at T28b2's start, asked; the agent recommended two parts, the
    visits with T-5 first and the view with the protocol next): rows 1 and 3 of a visit of
    another team (TWN-SIE-001, -002, TWN-VIS-001, TWN-CAP-003, GAM-BAT-001, -003 amended), T-5
    (`TWN-QUIRK-11`, preserve without a flag, its ledger entry and regression test), `TWN-STUB-14`
    lifted, the town's views with the garrison hero (TWN-VEW-001, -002 amended) and protocol v67
    (design §54). *Agent's calls* (change freely): the battle beside a garrison hero is a
    `BattleStart` without a town; a garrison hero's battle's end in the town lane's
    `end_town_hero_battle`, called by `AdventureState::end_battle` for a hero not on the map; a
    garrison winner keeps an empty army (the original's, survey §9.3) where a hero on the map
    leaves it (BAT-END-001); `hero_or_held_mut` for Necromancy, `change_marks` admitting a garrison
    hero for the bonuses' clear; the garrison view every level's upper bar (`upper_bar`), the
    owner's slots included; the mark a bool, not a hero id; no `GarrisonHeroChanged`: the town's
    whole view told (`Told` around the garrison hero's battle's end and the army commands naming
    its army).
96. **T29 in two, T29a now** (the user at T29's start, asked; the agent recommended three parts,
    the replays first): T29a the scripted replays on the builds map and the census of
    `original_data` to day 29 (design §47's and §55's gates), T29b the properties and the
    benchmarks (the week workload). *Agent's calls* (change freely): the builds map extended,
    every existing id kept (red's Dungeon "Pit" with a horde, the Portal and the Grail, the neutral
    Rampart "Grove", red's Valeska, red's Guardhouse owned at the start), its six replays
    re-recorded from their commands and `day-start-builds-36` re-baselined with it; three new
    replays (`builds-month-s1`, `-rows-s1`, `-siege-s1`), the siege's battles played by the
    `aggressor` bot for both sides (a scratch generator); the census's walk reads the draws
    (the week's and month's kinds, a garrison week's level from the garrison's change) as the
    game made them and walks every count from them.
97. **T29b whole** (the user at T29b's start, asked; the agent recommended two parts, the
    properties first) with a new workload `month-start-builds-36` (the user's pick: the step that
    starts day 29, where `day-start-builds-36` already times a week's first day). *Agent's calls*
    (change freely): the counts' bound in `check_invariants`, the plans' town events giving the
    file's most (65 535) of a level in one in 21 so that the counts meet it; the Plague's check in
    `check_towns` for a town no event of the command reached; a fork's week in its own property,
    the fork made at the step that starts the week; a purchase's amount in `check_towns`;
    `Step::Town` playing the hero moves (`Enter` in three steps of eight, `Leave` and `Swap` in one
    each) so that garrison heroes defend sieges; `check_progression` admitting a garrison hero's
    level-up; the hygiene's `vary` keeping a map garrison's entrance land (a gap of `master`'s).

### Tasks (outline; queue entries in `docs/lanes/town/QUEUE.md`, each task's cut confirmed at its start)

- **T20** the audit of increment 2's exit criteria, its closure, this refinement. Done 2026-11-11 (decisions 64–67; `E09-log.md`).
- **T21** the survey (decision 66), kept whole (decision 68). Done 2026-11-11: `docs/rules/surveys/E09-growth.md`, the checkpoint `TWN-Q12` (decisions 69–73; `E09-log.md`).
- **T22** the ADR amendment drafts, the design note's Part E and the cut (decision 66), in two halves (decision 74): **T22a** growth's: done 2026-11-11 (`TWN-Q13`, decisions 74–78). **T22b** recruitment's and the rows', the cut, the exit criteria: done 2026-11-11 (whole, decision 79; `TWN-Q14`, decisions 80–83; the five drafts `adr-drafts/*-increment-3.md` accepted; Part E §48 to §58; no version moved; `E09-log.md`).
- **T23** batch TWN-3 (survey §14, row 6 with design §55's record; decision 74). Done 2026-11-11, whole (decision 84): two runs of each part, every row as the reading (survey §17; `E09-log.md`).
- **T24** `shared/` (`cross-lane`): done 2026-11-12, whole (decision 85): the five drafts in `docs/adr/` with T23's verdicts, `StreamId::TOWNS`, the Legion's two effects and the two town flags (pack format v52, core ruleset hash v53), the packs' six artifacts, the 82 replays' and the bot reports' core hash, the glossary, `docs/06-security.md` (`E09-log.md`).
- **T25** growth's town side: **T25a** done 2026-11-12, whole (decision 86): the part's roles `horde`, `portal`, `week_of`, `roe` and the growth's parameters (part v5; the packs re-harvested, `cross-lane`), each town's fourteen counts and Portal (store v3, `TWN-QUIRK-8`), TWN-GRO-001, TWN-GRO-005; game state hash v28 and the 72 adventure replays (`cross-lane`; `E09-log.md`). **T25b** in two (decision 87): **T25b1** done 2026-11-12: `WeekKind`, TWN-GRO-003, -004, `TWN-QUIRK-9`, `-10` (no version moved; `E09-log.md`); **T25b2** done 2026-11-12, whole (decision 88): `garrison_week`, `summon`, TWN-GRO-006, -007 (no version moved; `E09-log.md`). **T26** growth in the game (`cross-lane`), T26a in two (decision 89): **T26a1** done 2026-11-12: the inputs (`h3_heroes::town_growth`, `owner_town_growth`), the towns' week and month in the day (TWN-GRO-001, -003, -004 in the game; GAM-CAL-002), the events' creatures (TWN-EVT-004, `TWN-STUB-10` lifted), no version moved (`E09-log.md`); **T26a2** done 2026-11-12, whole (decision 90): the week's kind (TWN-GRO-002; GAM-CAL-002, -003 amended), the towns' stream, game state hash v30, map import v23, protocol v53 (`E09-log.md`); **T26b** done 2026-11-13, whole (decision 91): the neutral garrison week (TWN-GRO-006), the Portal's draws each week, at a build, a flag and a capture (TWN-GRO-007), the owner's counts and Portal in the views (TWN-VEW-004), protocol v55, four replays, two workloads re-baselined (`E09-log.md`); **T27** recruitment, done 2026-11-13, whole (decision 92): `TownCommand::Recruit`, the hire dialog's town sources and garrison target, the purchase, the legal recruitments (TWN-REC-001, -002; GAM-DEC-008 amended), game state hash v32, protocol v59, replay format v15, the env's `RECRUIT` (encoding v10), the 72 replays, two workloads re-baselined (`E09-log.md`); **T28** the rows (`cross-lane`), in two (decision 93): **T28a** done 2026-11-14, whole: the town's two bars (TWN-ROW-001; GAM-MAN-001, -002 amended), the garrison hero's record and `TownCommand::Heroes` `Enter`, `Leave`, `Swap` (TWN-ROW-002 to -004), the hire into its army, town part v6 (`most_heroes`), adventure state hash v25, protocol v64, replay format v16, the env's `TOWN_HEROES` (encoding v11), `TWN-STUB-14` (`E09-log.md`); **T28b** what a garrison hero changes (design §56 round 7), in two (decision 94): **T28b1** done 2026-11-14: its day (TWN-ROW-005; ADV-MOV-002 amended: its points at its owner's turn start after the heroes on the map, its marks' drops), its income (GAM-RES-004, -005 amended: its `daily_income`, the upper bars' weekly resources) and growth's inputs (TWN-GRO-001 amended), no version moved (`E09-log.md`); **T28b2** done 2026-11-14, whole (decision 95): the visits of another team (rows 1 and 3: TWN-SIE-001, -002, TWN-VIS-001, TWN-CAP-003, GAM-BAT-001, -003 amended), T-5 (`TWN-QUIRK-11`), `TWN-STUB-14` lifted, the town's views with the garrison hero (TWN-VEW-001, -002 amended), protocol v67 (`E09-log.md`); **T29** the gates, in two (decision 96): **T29a** done 2026-11-15: the builds map extended (the Pit, the Grove, Valeska, a Guardhouse), its six replays re-recorded and three new ones (growth through a month with a creature's week and a Plague, recruitment at an upgraded dwelling and the Portal, `Enter`, a week in the garrison, `Leave`, `Swap`, the battle beside a garrison hero and its siege), `day-start-builds-36` re-baselined, the census of the 160 maps to day 29 against its own walk of growth (no version moved; `E09-log.md`); **T29b** done 2026-11-15, whole (decision 97): the properties (the counts' bound, the Plague never raising a count, a fork's week its parent's, a purchase never below 0, a garrison hero's siege and the battle beside one reached), two oracle gaps of the plans closed, `month-start-builds-36` baselined (no version moved; `E09-log.md`); **T30** the audit and the closure (design note §56): done 2026-11-15, whole (decision 98): the eleven criteria hold, criterion 11 worded as built; nine rules behind batch TWN-3's rows `verified`; the garrison moves' names below level 3 queued (T31, decision 101); increment 3 closed; increment 4 refined (`E09-log.md`).

### Exit criteria

Accepted at `TWN-Q14` (decision 83; the detail in design note §57):

1. The part's roles `horde`, `portal`, `week_of`, `roe` and the growth parameters compile; each town holds its fourteen counts (at most 32 767, `TWN-QUIRK-8`) and its Portal; a built dwelling gives its first creatures (TWN-GRO-005).
2. A dwelling's growth is the reading's sum; each week adds it with the week's bonus, halved in a neutral town (TWN-GRO-001, -003).
3. The week's kind from the towns' stream, public; the month after a `week_of` week; a creature's month (`TWN-QUIRK-10`) and the Plague (`TWN-QUIRK-9`) (TWN-GRO-002, -004; GAM-CAL-002, -003).
4. A neutral garrison's week; the Portal each week, at its build, a flagged dwelling and a capture; a town event's creatures (TWN-GRO-006, -007, TWN-EVT-004; `TWN-STUB-10` lifted).
5. Recruitment at a standing dwelling, horde or Portal through the hire dialog into the upper bar's army, an upgraded index's two creatures from one count; refusals change nothing (TWN-REC-001, -002; GAM-DEC-008).
6. Stacks within an own town's upper bar and between it and the visitor, by the one owner rule (TWN-ROW-001; GAM-MAN-001, -002).
7. The visitor enters the garrison all or nothing, the garrison hero leaves within the most heroes on the map, the two swap; a garrison hero keeps its record, its points at the turn's start, its spell points and marks' drops, its income and weekly resources (TWN-ROW-002 to -005; ADV-MOV-002, GAM-RES-003, -005).
8. A garrison hero alone defends the siege, a visitor beside one fights outside and the town stays, an empty one yields the town (`TWN-QUIRK-11`); level 3 sees it (TWN-SIE-001, -002, TWN-CAP-003, TWN-VEW-001).
9. Counts, Portal and hire dialog the owner's, the week's kind everyone's; every changed view told (TWN-VEW-004).
10. The env plays recruitment and the hero moves (v10, v11); the replays record them.
11. Every rule with id, source and tests; `TWN-QUIRK-8` to `-11`; the gates (coverage, the re-recorded replays, the census to day 29, the benchmarks; the week workload is the month's `month-start-builds-36`, decision 97, worded as built by T30); batch TWN-3 run and scored.

## Increment 4 — the Tavern

Refined with the user on 2026-11-15 (T30; `TWN-Q15`, asked at T30's start with a first look at the audit). Built like increments 1 to 3: commands, validation, events, observation, the env, replays and the gates grow with the content. The audit of increment 3's exit criteria is in `E09-log.md` (T30).

### Decisions at the refinement (2026-11-15, the user; TWN-Q15)

98. **T30 whole** (the user at T30's start, `AskUserQuestion`; recommended): the audit, the closure and this refinement in one session and one docs-only pull request, as T10 and T20 (decisions 36, 64); a gap needing code queued. Not chosen: T30a (the audit and the closure), then T30b (the refinement).
99. **Content: the Tavern as sketched** (recommended). **The Tavern's hire:** each player's two offers in its towns' taverns, drawn from the shared hero pool (the game's, decision 18) by the hero classes' tavern weights (harvested: the classes' table, whose RoE form lacks the Conflux column; the inbox's E04a T3a note), the price, the most heroes on the map (the part's `most_heroes`, 8), the week's refresh and a hired offer's replacement, the hired hero on the town's entrance; the heroes that lost, retreated or surrendered back in the pool and offered again (the battle's retreat facts' Tavern town, `ADV-STUB-9`, the computer's choice to retreat E10's); the map's customized heroes as the pool's (`Marshland Menace`'s map-wide 2 000 experience of 15 hero types; a hired type's skill its map bans, the adventure lane's inbox note of 2026-10-20). **The Tavern's information:** the Thieves' Guild's overview by the taverns a player owns (a projection, decision 6) and the Den of Thieves on the map. The rumours stay out (text, no rule). The survey settles each point's reading and the drafts place the Den of Thieves (the adventure's object kinds). Not chosen: the Tavern's hire alone, its information and the Thieves' Guild a later increment.
100. **The first round** (recommended): a survey (T32: the code reading of `Heroes3.exe` for the tavern's offers and their draw, the refresh, the returning heroes and the Thieves' Guild's levels; VCMI and the wiki compared; a census of the 160 shipped maps' hero settings and taverns) and its checkpoint, then the ADR amendment drafts with the design note's Part F and the cut (T33), accepted before anything is built, as increments 1 to 3 (decision 7). Not chosen: the survey alone first.
101. **The garrison moves below level 3** (`TWN-Q15`, the server lane's inbox note of 2026-11-14; recommended): a viewer that does not see a town's garrison hero (below TWN-VEW-001's level 3: neither the owner's team nor expert Visions or a Rogue within reach) is told `GarrisonEntered` as the hero leaving the map and `GarrisonLeft` as a hero coming into sight; the owner's team and a viewer at level 3 keep the named events (`docs/06-security.md`'s town part already says so: the code comes into line). A small task T31 before the survey (code; `cross-lane` where it touches the adventure lane's paths). Not chosen: the move public, `docs/06-security.md`'s town line worded so (a hero vanishing from an entrance may also be a dismissal, so the name tells more than the original's map shows).
102. *Agent's calls (change freely):* **the design note's Part F** in `E09-design.md`, its sections numbered from §59, as decisions 40 and 67; the survey `docs/rules/surveys/E09-tavern.md`; the experiment batch TWN-4; the inbox's notes that increment 3 acted on archived (`QUEUE-ARCHIVE.md`), the Tavern's three kept for T32.

### Decisions at the survey's checkpoint (2026-11-15, the user; TWN-Q16)

103. **TD-18, the week keeps a returning offer** (recommended): the reading (survey `E09-tavern.md`
     §2.3, §4): the week releases every offer but a retreated or surrendered hero that came back
     after its owner's turn ended. Not chosen: VCMI's release of both slots; the reading with a
     `fix-optional` flag.
104. **TD-19 and TD-20** (recommended): the reading for both: a returning hero's slot random,
     sparing another returning offer; the offers' movement at their owner's turn start, spell
     points only at a draw or a leave. Not chosen: VCMI's roles and daily regain. (The spell-point
     half amended by decision 127.)
105. **T-14, a dismissed hero's artifacts** (recommended): the original's, not a quirk: they stay
     with the hero in the pool (row TWN-4-5 confirms). Not chosen: a `fix-optional` flag.
106. **The map's Tavern in increment 4** (recommended): class 95 hires as a town's tavern onto its
     visited tile, no guild spells (`cross-lane`: the adventure's object kinds). Not chosen: E08's
     trades and services.
107. *Agent's calls (change freely):* TD-21 as read (one bound, `most_heroes`, on the map only);
     T-15 for the packs' validation; the SoD edition's Conflux rule to E11 as a lead; batch TWN-4's
     rows for T33's cut.

### Decisions at T33's start (2026-11-16, the user; TWN-Q17)

108. **T33 in two** (recommended): T33a the hire (the offers and their draw, the week and the
     start, the town's and the map Tavern's hire, the heroes that come back, the map's hero
     settings: their drafts and Part F §59 to §71); T33b the information (the Thieves' Guild, the
     Den of Thieves), the views, the env, the gates, batch TWN-4's rows, the building tasks and the
     exit criteria, then the checkpoint. Not chosen: T33 whole; every draft first, the design
     note's sections next.
109. **A hero type's record at its first draw** (recommended): a type gets its hero id and details
     the first time a tavern offers it and keeps them by type from then on (the original's 156
     records: a hero that left the game comes back as it left); the store of heroes grows in play.
     Not chosen: every allowed type's record at the build; a fresh record at every draw.
110. **The tavern weights in the town part** (recommended): each faction's town record holds its
     weight per hero class (`HCTRAITS.TXT`'s column); no shared change, no override for RoE's
     missing Conflux column. Not chosen: the core's hero classes with a weight per faction.
111. **The hire's two shapes** (recommended): a town's tavern by a town command (the town and the
     slot, in the owner's turn, no decision); the map's Tavern by a decision its visit opens,
     answered by a hire of one slot or a close. Not chosen: a decision for both.
112. **The dismissal in increment 4** (recommended): a management command; its hero leaves the
     game as a lost hero's does, its artifacts kept (decision 105). Not chosen: later.
113. *Agent's calls (change freely; for T33b's checkpoint):* a new named kernel stream for the
     taverns' fills (`StreamId::TAVERNS`); the away record in the pool; a Random faction no start
     read drawn at the first fill; a player without a faction weighted evenly; the start's fill
     after the build's last draw; a new record's points; `ADV-STUB-9` left to E10; T-15 closed as
     unreachable; T-16 (design §67: a `fix-optional` flag, on in `faithful`) and TD-22 (survey
     §12: the reading) as recommended for the checkpoint.

### Decisions at T33b's start and checkpoint (2026-11-16, the user; TWN-Q18)

114. **T33b whole** (the user at its start, `AskUserQuestion`): the information, the views, the env,
     the gates, batch TWN-4's rows, the cut and the exit criteria, then the checkpoint, in one
     session and one docs-only pull request, as T22b. Not chosen: T33b1 (the information, the
     views, the env and the protocol: the drafts made whole) then T33b2 (the gates, the cut, the
     checkpoint), the agent's recommendation; the drafts first, then the plan.
115. **The taverns' stream** (recommended): a new named kernel stream `StreamId::TAVERNS` for the
     start's and the week's fills (decision 113's call). Not chosen: the towns' stream.
116. **T-16, a non-returning leave's points over the cleared army** (recommended):
     `TWN-QUIRK-12`, `fix-optional`, on in `faithful` (off: the land maximum of its one
     creature). Not chosen: `preserve` without a flag; fixed without a flag.
117. **T-17, the Thieves' Guild's artifacts row by the backpacks alone** (survey `E09-tavern.md`
     §13): `TWN-QUIRK-13`, `fix-optional`, on in `faithful` (off: the worn and the backpack's
     artifacts, VCMI's). Not chosen: `preserve` without a flag (the agent's recommendation:
     information only); fixed without a flag.
118. **TD-22 and TD-23: the reading for both** (recommended): the dismissal refused for a town's
     visitor; the guild's best hero by army power, the towns' shown armies in the army row and the
     best creature. Not chosen: VCMI's for both; TD-22 the reading and TD-23 VCMI's.
119. **The views** (recommended; design §73, §75): a player's two tavern heroes always in its own
     observation, every change told (`TavernOffered`); the Thieves' Guild a query answered in the
     viewer's turn by its taverns (or at a map Tavern); a Den of Thieves' view an event. Not
     chosen: the tavern heroes only while the player owns a Tavern or stands at a map Tavern; the
     guild in every observation, told by events.
120. **The env** (recommended; design §76): `HIRE` + 2 (v12) and the tavern decision's answers by
     role (v13); no entry for `Dismiss` (a management command, E08 decision 99). Not chosen: a
     `Dismiss` entry per hero slot.
121. **The cut and the exit criteria as written** (recommended; design §79, §80): T34 to T41 in
     seven rounds, each task's own cut at its start; the twelve criteria below. Not chosen: the
     builds before batch TWN-4.
122. *Agent's calls (change freely):* the places' order within a tie by player id; the guild in
     the viewer's turn only and at level 0 at a map Tavern without a town tavern; `TavernHeroView`
     without points or returning mark; `HeroHired` carrying the hero's type, owner and tile to every
     viewer of the tile; the Den an entered object; the personality and the obelisks row as stubs
     (`TWN-STUB-18`, `-17`).

### Decisions at T34's start (2026-11-16, the user)

123. **T34 whole** (the user at its start, `AskUserQuestion`): the writer's Tavern and Den, the
     specs, the harness's reads and steps, the recipes, the runs and the scoring in one session
     and one pull request. Not chosen: three parts as E08's T119 to T121 (recommended: the map and
     specs; the harness and the runs; the scoring), two by subject, two by stage. The `cross-lane`
     changes of `h3-map`'s writer and `h3-experiment` consented (recommended).
124. *Agent's calls (change freely):* three maps (4a the offers over eight weeks, the hires and the
     Recruit button; 4b the leaves and the dismissal over days 6 to 8; 4c the Thieves' Guild); the
     taverns' draws logged by xdd.dll with their ranges (row TWN-4-8 settled by each class draw's
     total, not by chance); the narrowed pool written by the harness in place of a map's allowed
     heroes (the writer's `Map` holds none; 46 constructors); spell points written before the
     leaves (kept against refilled) and the resources before the guild's reads; a fresh agent's
     review of the specs skipped (the runs checked the setups).

### Decisions at T35's start (2026-11-16, the user; TWN-Q19)

125. **T35 in two** (recommended; `AskUserQuestion`): **T35a** the docs (the four drafts into
     ADR-0013, -0016, -0017 and -0028 with batch TWN-4's verdicts and decisions 126 and 127, the
     glossary's terms, `docs/06-security.md`'s section; no code, no version moved), **T35b** the
     code (`StreamId::TAVERNS`, the flags of `TWN-QUIRK-12` and `-13`, the profiles' ruleset hashes (no
     version: asked as "v54", corrected after, as E08 T115b's flag), the packs' profiles, the golden replays' `ruleset_hash` and the bot reports),
     before T37a. Not chosen: the code first; T35 whole (as T24).
126. **The returning marks cleared at every day's start** (recommended; survey `E09-tavern.md` §14,
     the original's `new_day` 0x4C80CF to 0x4C80FD): after the taverns' week when one runs, every
     player's two marks, beside its turn's end and a hire (design §68); TD-18 stands (the week's
     release comes first). Not chosen: the turn's end and the hire only (as drafted; not the
     original's).
127. **Every record's day's spell points** (recommended; survey §14, 0x4C8237): a tavern hero and a
     hero out of the game regain their day's spell points with every record of the store
     (HER-MAN-002 as built, ADR-0013 point 16.3), so TD-20's spell-point half (decision 104) is the
     original's and VCMI's; its movement half stands. Not chosen: the spell points set only at a
     draw and a leave (decision 104 as taken; not the original's).
128. *Agent's calls (change freely):* ADR-0017 point 9 and ADR-0028 point 9 without the adventure
     state hash (the drafts named it; design §77's table: the kinds hold no state); the marks'
     clear after the taverns' week (only the release reads the marks at a day's start); short
     Consequences and Alternatives lines in each of the four ADRs from the not-chosen options of
     decisions 103 to 127; each draft sentence moved verbatim but where a batch row is cited, a
     decision changes it or an anchor moved.

### Decisions at T35b's and T36's start (2026-11-16, the user)

129. **T35b whole** (recommended; `AskUserQuestion`): one `shared/` pull request, `cross-lane`
     consented (the battle lane's harvester and packs, the adventure lane's golden replays, the AI
     lane's bot reports, the server lane's test literal), as T24. Not chosen: the code and the flags
     first, the re-record second.
130. **T36 in the same session, whole** (the user; the agent recommended stopping after T35b, then
     T36 whole): one pull request after T35b's, `cross-lane` consented (the battle lane's harvester,
     the adventure lane's replays' `town_ruleset_hash`). Not chosen: the record and the parameter
     first with hand-written packs, the harvest second.
131. *Agent's calls (change freely):* the flags' names `quirk.town.leave_points_over_cleared_army`
     and `quirk.town.guild_artifacts_by_backpacks`; both ledger entries made with the flags (their
     regression tests with T38b and T39b).
132. *Agent's calls at T36 (change freely; design §60's As built):* the AB pack's overrides give
     its two classes' weights to the base records (the base pack cannot name them), a patch's
     weights changing or adding the classes it lists; the harvest from `H3bitmap.lod`'s
     `HCTRAITS.TXT` (`H3ab_bmp.lod`'s byte-identical); the price in the gap-fill, as
     `most_heroes`, not read from 0x67814C; an empty price compiles (a free hire, as a building's
     free cost); TWN-TAV-001's catalog entry left to T37a, which builds the draw.

### Decisions at T37a's start (2026-11-17, the user; TWN-Q20)

133. **T37a whole** (the user; `AskUserQuestion`; the agent recommended two parts, the hidden
     state and its rules first, the views, the events and the protocol second): one `cross-lane`
     pull request. Not chosen: two parts; three (the start's fill, the week and the turn, the
     views).
134. **The tavern view is the held hero screen's** (the user, after the agent's check; survey §2.1,
     `tavern_dialog_proc` 0x5D7D7D opening `hero_screen_show` as a held popup, 0x4E1969, the manual
     and VCMI's `CTavernWindow` agreeing): `GameObservation::tavern`'s `TavernHeroView` holds the id,
     the type, the level, the experience, the primary skills, the spell points, the skills, the worn
     artifacts, **the backpack's first five places and its count**, the army, the formation and the
     tactics flag; no learned spells (the spell book is a screen of its own), no offered levels.
     Design §75's `details: Arc<HeroDetails>` amended. Not chosen: the screen's parts with the whole
     backpack (recommended: simpler, a small leak); the whole details (§75 as drafted).
135. **`TavernOffered` a head and one part event** (recommended; `GameEvent` stays `Copy`, design
     §28's call): `TavernOffered { player, slot, hero: Option<TavernHero> }` with the view's parts
     without a list, then `TavernPartSeen { player, slot, part }` per stack, skill and artifact
     (worn by position, then the backpack's shown places) in that order; the fold exact, the
     spell points under `SRV-STUB-6`. Not chosen: a typed event per kind; the head alone with a new
     `SRV-STUB` gap (against exit criterion 10).
136. *Agent's calls at T37a (change freely; design §61 to §63, §68 and §75's As built):* a slot
     names its hero's type (its pool entry the record); a new record's away record has no points
     until its owner's turn start, the loose formation and the tactics flag on; a type with no
     valid starting army gets an empty one; the fill's steps in the original's order (the backpack,
     the spell points, then the army: the same draws as §63's text); the week's fill after the
     towns' growth and before the adventure's week step (the neutral garrisons and the Portals stay
     after it, as built); the start's fill after the build's state is made, before the first
     group's turn; the week tells a slot whose view changed; the five shown backpack places a
     constant (`TAVERN_BACKPACK_SHOWN`).

### Decisions at T37b's start (2026-11-17, the user; TWN-Q21)

137. **Every hero of a customised type takes its entry** (recommended; the code reading:
     `map_custom_heroes_read` 0x4C2CE0 fills the types' setup records before the objects are
     read, `load_hero_body` writes a body's set fields over its type's record, a random hero's
     by its drawn type, 0x502374 to 0x5023E7, and `placed_heroes_setup` 0x4CAE10 sets up all 156
     types' heroes from them before `main_town_heroes` and the taverns): a placed hero (its body
     over the entry, as built), **a random hero** (its body over its drawn type's entry), **a main
     town's hero** (the entry) and a tavern hero. VCMI 1.7.5 agrees for the main towns
     (`placeStartingHero` takes the map's predefined hero) and the taverns (`initHeroes`), not for
     a random hero (a new instance, `CGHeroInstance::pickRandomObject`): `TD-24`, the original
     followed. `Marshland Menace`'s player 5 (Fortress only) starts its main town's hero and its
     random hero at 2 000 experience whenever it draws one of the 15 customised types. Not chosen:
     the tavern records only (design §70 as drafted), the rest a stub.
138. **A customised type's record at the build** (recommended; amends decision 109 for these
     types): after the build's heroes, one record per customised type still free, in type order,
     its default experience, level seed and levels at load in the build's passes (hero id order,
     the setup stream); a draw finds the record made. The original's timing (every type's hero set
     up before the first fill); no new state, the game state hash's encoding unchanged; the order
     T37a left open is the build's (the seed before the levels, which `faithful` reads). Not
     chosen: the record at its first draw (§70 as drafted: the entries in the state, game state
     hash v34, the seed then the levels from the taverns' stream).
139. **T37b whole** (recommended): one `cross-lane` pull request (map import v25, `GameSetup`'s
     `custom_types` and its checks, the build, the goldens' import line). Not chosen: the import
     and the setup first, the build second.
140. **T38a cut in two** (the user, `TWN-Q22`; recommended): **T38a1** the hire's rule end to end
     (`TownCommand::Hire` and its refusals, the adventure's placement, the replacement, `HeroHired`,
     the protocol v71) and, as the agent found at the build, the replay word `town hire` (replay
     format v17: the server journals every command the wire takes, so a v16 journal could hold a
     line no v16 reader parses; the 89 goldens' format line only); **T38a2** the hire listed (the
     legal commands, the env's `HIRE` v12, the plans, the bench; `TWN-STUB-19` until then). Not
     chosen: T38a whole (T28a's size, more lost to an interruption).
141. **A hire tells its owner what the slot's view lacked** (the user, `TWN-Q22`; recommended; the
     T37a As built's note for T38a): after `HeroHired`, to the owner alone, `HiredPartSeen` per
     part (`HiredPart`: first the levels last offered with the worn positions' count, then the
     backpack past its first five, then the learned spells), so that the fold of the slot's view
     is the hero's details whole. ADR-0017 point 2's, ADR-0016 point 6's and `06-security.md`'s
     sentence on the owner's view gain it in the session's `shared/` pull request. Not chosen: the
     details told whole as parts (more events a hire, the slot's view unused), a fold gap as a
     stub.
142. *Agent's calls at T38a1 (change freely; design §64, §65, §75's As built):* the hire's refusals
     in §64's order with `NoTavern` after the owner and `UnknownSlot`, `EmptySlot` as the town's
     (not the game's) refusals; the room before the entrance (§64's order; `Leave`'s is the other,
     the original's button tests both at once); the adventure's half as `check_tavern_hire` and
     `place_hired` beside the rows (`src/town/hire.rs`), reusing a hero's arrival; the slot named
     in the event as `Option<u8>` (the projection blanks another viewer's); the parts only for a
     sink that keeps events; a new record's draws shared with the fill (`tavern::record_of`); the
     replacement's war machines none (the one-creature form gives only the first stack).
143. **T38a2 whole** (the user; the agent recommended a cut in two: the listing with the plans
     and every oracle taught a hire, the random agent skipping the listed hires as decision 56 did
     for the builds; then the env's entries with the seeds and the workloads): one `cross-lane`
     pull request, the listing, the plans, the env's v12, the seeds and the benches together.
144. *Agent's calls at T38a2 (change freely; design §64, §76's As built):* a town's hires listed
     after its recruitments and before its hero moves (§64's "after its recruitments", §76's
     "after a town's builds and recruitments"); the listing reuses the hire's checks
     (`town::hire::check`, one test of the Tavern a town before them); the env's entries named
     `TAVERN_HIRE + s` (`HIRE_BASE` already names the hire dialog's purchases), their mask and
     decoding as the hero moves' between the bars; the plans' `Step::Town` hires a listed hero in
     one step of eight; the hygiene's comparison ends at a hire the viewer is told (the hired hero
     is a draw of the taverns' stream the hidden differences move).
145. **T38b cut in two** (the user, `TWN-Q23`; recommended): **T38b1** every leave by a battle
     or a capture (the away record handed back by the adventure's end, the non-returning leave's
     one creature, spell points and T-16's points, the returns after a retreat or a surrender,
     `TavernOffered` after the battle's end), **T38b2** the dismissal (`Manage::Dismiss` with its
     refusals, TD-22, the legal commands, `manage dismiss`, the protocol, the plans); over T38b
     whole and over three (the leaves without return, the returns, the dismissal).
146. *Agent's calls at T38b1 (change freely; design §67's As built):* the leave runs last in the
     battle's end, after the winner's levels (the original's `hero_leave_game` 0x4AE6D5 after its
     levels 0x4AE324), the return told then; the return's slot `range_inclusive(0, 1)` from the
     owner's stream; a surrender whose survivors are none (its war machines or created stacks
     alone paid) returns with one creature, as a retreat (the original's empty army not kept: a
     hire never places a hero without a stack); a hero that is not its type's record (a setup
     that repeats a type; no shipped map does) becomes the record as it leaves, unless the type
     is offered (then the pool is left as it is); a new record's replacement takes the land points
     of its one creature (design §67 point 5, built here); the adventure's `end_battle` returns
     the heroes that left (`Vec<HeroOnMap>`), `release_town_hero` the hero (`HeroOnMap`).
147. **T38b2 kept whole** (the user, `TWN-Q24`; the agent recommended a cut in two as T38a's,
     decision 140: T38b2a the command, its refusals, the leave, the replay word and the protocol;
     T38b2b the listing, the plans and the bench).
148. *Agent's calls at T38b2 (change freely; design §69's As built):* the replay word `dismiss
     <hero>` (format v18), as the format's other management words, not `manage dismiss`; the
     refusals in the order `NotOnMap`, `InTown`, `LastHero`, then `NotYourHero` by the
     adventure's removal (`remove_hero` checks the owner); a dismissal inside a meeting, an army
     dialog or an exchange `DecisionOpen`; `InTown` for any town's entrance (the original tests
     the tile); the plans dismiss in one `Step::Manage` of sixteen, `managing` without the
     dismissals, so that the other steps play as before.

### Decisions at T39a's start (2026-11-18, the user; TWN-Q25)

149. **T39a kept whole as queued** (the user, `TWN-Q25`; the agent recommended the Tavern alone
     with the Den of Thieves' kind moved to T39b, whose visit is the Thieves' Guild): both kinds,
     the tavern decision, the env's v13, the replay word v19 and the protocol v73 in one
     `cross-lane` pull request (the user's consent), the Den's visit a stub until T39b
     (`TWN-STUB-20`); the game state hash v34 with it (the decision's hash kind 9, which design
     §77's table missed).
150. *Agent's calls at T39a (change freely; design §66's and §74's As built):* the kinds' rule ids
     ADV-VIS-007 and ADV-VIS-008 (the adventure's visit family), a pack's Tavern entered or Den
     visited from a neighbour refused; the visit's `h3_adventure::TavernVisit` (the hero, the
     Tavern's type and anchor, its visitable tile), held whole by the decision; the decision opens
     whatever the gold and the room (the original's dialog opens with its Recruit button
     disabled), its listing then `Close` alone; `Answer::Tavern(TavernAnswer::{Hire { slot },
     Close})`, the kind's own as the hire dialog's; the refusals a new
     `GameCommandError::Tavern(TavernError::{UnknownSlot, EmptySlot, TooManyHeroes, Occupied})`
     in that order, then `CannotPay` (the town's order without the town); a refused hire leaves
     the decision open, a hire closes it after its events; `DecisionView::Tavern` and
     `TavernOpened` the hero, the type and the anchor (the fold takes the view whole); the env's
     v13 the hire of slot 0 the first role, of slot 1 the second, `Close` the closing; the replay
     words `answer tavern hire <slot>` and `answer tavern close`; the plans name the kind in
     `settle` and `hiring` only (their maps lay out no Tavern; `check_legal` is T40's when a plan
     lays one out).

### Decisions at T39b's start (2026-11-19, the user; TWN-Q26)

151. **T39b cut in two** (recommended; `AskUserQuestion`): **T39b1** the Thieves' Guild as a query
     (TWN-TAV-007 to -009, TD-23, `TWN-QUIRK-13`'s test, `TWN-STUB-17`, `-18`), **T39b2** the Den
     of Thieves' visit (the adventure's outcome, `ThievesGuildSeen`, `TWN-STUB-20` lifted) with
     the whole protocol (v74: the guild's request and the events, the fold), each its own pull
     request, one a session; `cross-lane` consented for both (the adventure lane's power, the
     day's gold, the visit's outcome; the server lane's protocol). Not chosen: the request with
     T39b1 (v74, then v75 for the events); whole as queued.
152. **The guild's resource rows a town-part parameter** (the user, against the agent's
     recommendation): `[town_params]`'s `guild_resources`, three lists of core resources (part
     v8; the harvester's gap-fill gives `RESTYPES.TXT`'s indexes, `cross-lane`), the goldens'
     `town_ruleset_hash` moved. Not chosen: the rows by the core's resource order (the original's
     indexes in code, no version), the agent's recommendation.
153. *Agent's calls at T39b1 (change freely; design §73's As built):* a row's places by player
     id (each player's place, dense); `thieves_guild_at` without the viewer (the view is the same
     for every viewer of a level); the parts `GuildHero { hero_type, skills }` and `GuildPlayer
     { hero, creature }`; the best creature from 0 as the best hero (read at T39b1), a stack of
     count 0 skipped; the towns in `TownId` order (the original's town list's); sums saturating
     in u64; `TWN-QUIRK-13` off counting every worn position's artifact; the tavern count to 5 a
     sibling of the popup's; the income without the week's resources; `h3_heroes::primary_skills`
     beside `attack_defense`; the tests on the hire tests' game.

### Decisions at T39b2's start (2026-11-19, the user; TWN-Q27)

154. **T39b2 kept whole** (recommended; `AskUserQuestion`): the Den's visit, `ThievesGuildSeen`
     with its parts, the census and the whole protocol v74 (the events, their fold, the guild's
     request) in one `cross-lane` pull request (decision 151's consent). Not chosen: a cut at the
     request (the visit and the events with their wire and fold, v74; the request v75 in a next
     session). A new game event is mapped on the wire in its own pull request (the global trap),
     so the events could not leave the protocol.
155. *Agent's calls at T39b2 (change freely; design §74's and §75's As built):* the adventure's
     outcome a flag (`AdventureOutcome::thieves_guild`), told by the game after the visit's other
     effects (`settle_outcome`, `town::thieves::tell_den`); the guild told as `ThievesGuildSeen {
     player, level }` then `GuildPartSeen { player, part }` per `GuildPart` (`Place { row, of,
     place }` per shown row's player, the rows in order, then `Player { of, shown }` per player;
     `ThievesGuildView::parts`), nothing told or computed for a sink that keeps nothing
     (`Sink::RECORDS`); the engine has no fold of the parts (the wire's `ThievesGuild::see`, a
     client's); on the wire `GameQuery::ThievesGuild` (no field: the asking seat's player) and
     `GameAnswer::ThievesGuild { guild: Option<ThievesGuild> }`, the wire's `GuildRow`,
     `GuildRanking`, `GuildHero`, `GuildPlayer`, `GuildPart`; the fold drops both events; the
     ADR's wording by a `shared/` pull request (#1039).

### Decisions at T40's start (2026-11-19, the user; TWN-Q28)

156. **T40 cut in two, the census first** (recommended; `AskUserQuestion`): **T40a** the census
     of the 160 maps (the first offers and every week's to day 29, the pool, the customised
     types' records, the map's Taverns and Dens by class) and the pool's properties over the
     existing plans; **T40b** the taverns map with its scripted replays, the plans' map Tavern
     and Den of Thieves (`check_legal`, `check_isolation`, `check_conservation` taught that
     hire), the benchmarks. Not chosen: T29's cut (the map, its replays and the census first),
     three parts, whole.
157. **`cross-lane` for T40a** (the user's consent): `h3-map`'s `examples/original_data.rs`,
     `src/tests/play.rs` and its regressions, `h3-game`'s `lib.rs` re-export.
158. **The pool read through public read-only readers** (recommended): `GameState::hero_status`,
     `player_tavern` and `hero_record`, with `HeroStatus` and `PlayerTavern` public (in the town
     lane's `town/pool.rs`; nothing on the wire, the projections unchanged), so the plans and the
     census check the statuses themselves (design §81's risk: a type neither free nor taken is
     lost to every draw). Not chosen: the public observables only (the views, the map and the
     store; the statuses unchecked).

### Decisions at T40b's start (2026-11-19, the user; TWN-Q29)

159. **T40b whole** (`AskUserQuestion`; over the agent's cut in two, the plans first, and the
     queue's order with the map first): the plans' map Tavern and Den with the oracles taught the
     hire, the taverns map with its scripted replays and the golden counts, the benchmarks, in one
     session and one pull request.
160. **`cross-lane` for T40b** (the user's consent): `h3-map`'s plans, tests and regressions, the
     new fixture under `fixtures/maps/` and its replays under `fixtures/replays/adventure/`, the
     benchmarks under `benches/adventure/`, `h3-cli`'s replay notes, the server lane's golden
     replay count in `h3-protocol`'s fold test.

### Exit criteria (accepted at `TWN-Q18`, decision 121; design note §80)

1. The town part's tavern weights and the hire's price compile (part v7); each player's faction
   and two slots; the pool's `Offered`, records made at a first draw and kept by type, the away
   records (TWN-SET-001, -005).
2. The draw by the weights from the taverns' stream; the start's and every week's fill (full army,
   backpack equipped, spell points full); the week's release sparing a returning offer
   (TWN-TAV-001, -002; GAM-CAL-002; TD-18).
3. The town's and the map Tavern's hire, every refusal typed and changing nothing; the
   replacement from the hirer's stream with one creature (TWN-TAV-003, -004; GAM-DEC-010).
4. A hero that leaves the game keeps its record; a retreat or a surrender returns it at once
   (TD-19); every other leave frees the type under `TWN-QUIRK-12` (TWN-TAV-006; GAM-BAT-003).
5. The tavern heroes' points at the turn start, their spell points regained each day as every
   record's (decision 127), the marks cleared at the turn's end and at every day's start (decision
   126) (TWN-TAV-005; TD-20).
6. The dismissal with its refusals (TD-22), its hero freed with every artifact (GAM-MAN-003).
7. The map's customised types reach a record made at a draw (GAM-HER-001).
8. The Thieves' Guild by the viewer's taverns and a Den's everything: the rows as places, the best
   hero, its skills, the best creature (TD-23), the artifacts row under `TWN-QUIRK-13`;
   `TWN-STUB-17`, `-18` (TWN-TAV-007 to -009).
9. Classes 95 and 97 import and play.
10. The views and their events; the fold gate without a new gap; the protocol.
11. The env plays the hire and the tavern decision (v12, v13); the replays record the hire, the
    tavern answers and the dismissal.
12. Every new rule has its id, source and tests; `TWN-QUIRK-12`, `-13` recorded; the gates pass;
    batch TWN-4 run and scored, its consensus rows `verified`.

### Tasks (outline; queue entries in `docs/lanes/town/QUEUE.md`, each task's cut confirmed at its start)

- **T30** the audit of increment 3's exit criteria, its closure, this refinement. Done 2026-11-15 (decisions 98–102; `E09-log.md`).
- **T31** the garrison moves below level 3 (decision 101). Done 2026-11-15 (the projection; `E09-log.md`).
- **T32** the survey (decision 100), with its checkpoint (`TWN-Q16`). Done 2026-11-15 (decisions 103–107; `E09-log.md`).
- **T33** the ADR amendment drafts, the design note's Part F, the cut and the exit criteria (decision 100), in two (decision 108): **T33a** the hire's: done 2026-11-16 (`TWN-Q17`, decisions 109–113; the drafts `adr-drafts/*-increment-4.md`, Part F §59 to §71; `E09-log.md`). **T33b** the information's, the cut, the exit criteria and the checkpoint: done 2026-11-16 (whole, decision 114; `TWN-Q18`, decisions 115–122; the drafts accepted; Part F §72 to §81; survey §13; `E09-log.md`).
- **T34** batch TWN-4 (round 2): done 2026-11-16 (whole, decisions 123, 124; specs
  `experiments/specs/E09-batch-4a.toml` to `-4c.toml`, two runs each in `experiments/results/`;
  every row as the reading, survey §14; two points the reading missed, the new day's clear of the
  returning mark and the day's spell points of every hero record, for T35's checkpoint; the writer's
  classes 95 and 97, `cross-lane`; `E09-log.md`).
- **T35** `shared/` (round 3), in two (decision 125): **T35a** the drafts into the four ADRs, the
  glossary, `docs/06-security.md`: done 2026-11-16 (`TWN-Q19`, decisions 125–128: the marks cleared
  at every day's start, every record's day's spell points; the drafts deleted; `E09-log.md`).
  **T35b** `StreamId::TAVERNS`, the two quirk flags, the packs and the replays' hashes: done
  2026-11-17 (whole, decisions 129, 131; the base faithful hash 0x6ba8109889b34a25; `E09-log.md`). **T36** the town part v7 (round 4): done 2026-11-17 (whole, decisions 130, 132; `E09-log.md`). **T37** T37a the pool, the draw and the fills, the turn's points and marks, the views and the protocol: done 2026-11-17 (whole, decisions 133–136; game state hash v33, protocol v70; `E09-log.md`); T37b the map's customised types: done 2026-11-17 (whole, decisions 137–139; map import v25; `E09-log.md`). **T38** T38a the town's hire and the replacement, cut in two at its start (decision 140): T38a1 the hire's rule, the replacement, `HeroHired` and its parts, the protocol and the replay word: done 2026-11-17 (decisions 140–142; protocol v71, replay format v17; `E09-log.md`); T38a2 the hire listed (the legal commands, the env's `TAVERN_HIRE` v12, the plans, the town-map seeds, the benches): done 2026-11-18 (whole, decisions 143, 144; action encoding v12; `E09-log.md`); T38b cut in two at its start (decision 145): T38b1 the leaves and the returns (every leave by a battle or a capture, TWN-TAV-006, TD-18, TD-19, T-16): done 2026-11-18 (decision 146; `E09-log.md`); T38b2 the dismissal (`Manage::Dismiss`, its refusals, the listing, the plans): done 2026-11-18 (whole, decisions 147, 148; replay format v18, protocol v72; `E09-log.md`). **T39** T39a the map's Tavern and the Den of Thieves with the tavern decision: done 2026-11-18 (whole, decisions 149, 150; map import v26, the adventure part v22, game state hash v34, replay format v19, action encoding v13, protocol v73; `E09-log.md`); T39b cut in two at its start (decision 151): T39b1 the Thieves' Guild as a query (TWN-TAV-007 to -009, TD-23, `TWN-QUIRK-13`, `TWN-STUB-17`, `-18`; its resource rows the town part's, decision 152): done 2026-11-19 (decisions 151–153; town part v8; `E09-log.md`); T39b2 the Den's visit and the protocol: done 2026-11-19 (whole, decisions 154, 155; `TWN-STUB-20` lifted; protocol v74; `E09-log.md`); T39 done. **T40** the gates, cut in two at its start (decision 156): T40a the census of the 160 maps and the pool's properties: done 2026-11-19 (decisions 156–158; the pool's public readers; `E09-log.md`); T40b the taverns map, its replays, the plans' map Tavern and Den, the benchmarks: done 2026-11-19 (whole, decisions 159, 160; `week-start-taverns-36`; `E09-log.md`); T40 done. **T41** the audit and the closure (round 8, design note §79): done 2026-11-19, whole (decision 161): the twelve criteria hold as written; TWN-SET-005 `verified` (batch TWN-4's pool reads); increment 4 closed; increment 5 (the mage guild) refined, the services increment 6 and travel and the Grail 7 (decision 162; `E09-log.md`).

## Increment 5 — the mage guild

Refined with the user on 2026-11-19 (T41; `TWN-Q30`, asked at T41's start with a first look at the audit). Built like increments 1 to 4: commands, validation, events, observation, the env, replays and the gates grow with the content. The audit of increment 4's exit criteria is in `E09-log.md` (T41).

### Decisions at the refinement (2026-11-19, the user; TWN-Q30)

161. **T41 whole** (the user at T41's start, `AskUserQuestion`; recommended): the audit, the closure and this refinement in one session and one docs-only pull request, the README's row in a `shared/` pull request, as T30 (decision 98); a gap needing code queued. Not chosen: T41a (the audit and the closure), then T41b (the refinement).
162. **Content: the mage guild alone** (recommended). The guild's spells drawn into its levels in each town (the spells' town chances, harvested: the inbox's E04a T3a note; the map's required and banned spells of a town; the faction's highest level; the Tower's Library), learning them by the hero's spell book and Wisdom at a town's visit, at the start (a main town's hero, `TWN-STUB-6`, a dispute with VCMI) and at a hire (`TWN-STUB-15`), the spell book, the spell points restored in a town with a guild, the Dungeon's Mana Vortex. **The services become increment 6** (the Marketplace, the Artifact Merchants and the Freelancer's Guild on the adventure lane's market of E08's increment 14, the Blacksmith, the town's Shipyard, the buildings a hero visits once, the Stables, the Treasury, the Mystic Pond, the Lighthouse, the Necromancy amplifiers, the Cover of Darkness, the Lookout Tower, the Skeleton Transformer, the Magic University) and **travel and the Grail increment 7**: the epic has seven increments. The survey settles each point's reading and the drafts cut it (the Conflux's Aurora Borealis, every spell in its guild, there or with the Grail). Not chosen: the guild with the market's three services (the Marketplace, the Artifact Merchants, the Freelancer's Guild), the other services increment 6; the guild and every service in one increment, as sketched.
163. **The first round** (recommended): a survey (T42: the code reading of `Heroes3.exe` for the guild's draw, its levels and the Library, learning and the spell book, the spell points restored and the Mana Vortex; VCMI and the wiki compared; a census of the 160 shipped maps' towns' required and banned spells and guilds) with its checkpoint, then the ADR amendment drafts with the design note's Part G and the cut (T43), accepted before anything is built, as increments 1 to 4 (decisions 7, 100). Not chosen: the survey alone first.
164. *Agent's calls (change freely):* **the design note's Part G** in `E09-design.md`, its sections numbered from §82 (decisions 40, 67, 102); the survey `docs/rules/surveys/E09-guild.md`; the experiment batch TWN-5; the inbox's notes that increment 4 acted on archived (`QUEUE-ARCHIVE.md`), the services' kept for increment 6, the town chances' for T42; the adventure lane's inbox told the services' new number and two of its rules that batch TWN-4's rows played (GAM-BAT-003, ADV-VIS-008).
165. **T42 cut in two** (the user at T42's start, 2026-11-19, `AskUserQuestion`; recommended): **T42a** what the guild holds (the spells' town chances and their load, the draw with the map's required and banned spells, the levels and the faction's highest, the Tower's Library, a level built later, the Conflux's Aurora Borealis, the guild's window) with the towns' census; **T42b** what a hero gets (learning at each caller of `town_heroes_learn_spells` with the spell book and Wisdom, the spell book, the spell points restored, the Mana Vortex) with the heroes' census, batch TWN-5's rows and the checkpoint `TWN-Q31` over both. Each a docs-only pull request adding to `docs/rules/surveys/E09-guild.md`. Not chosen: three parts (the guild; learning and the spell book; the spell points, the Mana Vortex, the batch and the checkpoint); T42 whole.
166. **T42b whole** (the user at T42b's start, 2026-11-20, `AskUserQuestion`; recommended): learning at the nine callers, the spell book, the spell points restored, the Mana Vortex, VCMI and the wiki, the heroes' census, batch TWN-5's rows and the checkpoint `TWN-Q31` in one docs-only pull request (survey `E09-guild.md` §10 to §20). Not chosen: T42b1 (learning, the spell book, the census) then T42b2 (the rest with the checkpoint).
167. **TD-10: the original** (the checkpoint `TWN-Q31`, the user, 2026-11-20; recommended): a main town's hero with a spell book learns its town's guild spells at the start (`main_town_heroes` 0x4CA1A2: the visitor and the garrison hero); `TWN-STUB-6` lifts when built. Not chosen: VCMI's, nothing at the start.
168. **TD-25: the original** (`TWN-Q31`; recommended): a spell the town both requires and bans is never in its guild. Not chosen: VCMI's, the required spell added.
169. **TD-26 and T-18: the original's set, T-18 `fix-optional`** (`TWN-Q31`, asked again in other words after the user found the first wording ambiguous; recommended): the Aurora Borealis never teaches a spell the town bans (nor Titan's Lightning Bolt); a spell the map bans is taught in `faithful`, not in `strict-fixed`; the flag confirmed first (row TWN-5-2 or a second look, `docs/04-rules-and-sources.md`). Not chosen: the original without a flag; both bans respected without a flag; VCMI's set (the map's bans respected, the town's not).
170. **TD-27: the original's triggers with an opening command** (`TWN-Q31`; recommended): the town's heroes learn and visit its buildings (the Mana Vortex) at the original's triggers (survey §12, §15) and at a free command of the owner's standing for the town screen's opening (the garrison hero, then the visitor, visit the buildings; with a visitor both learn); its shape T43's. Not chosen: VCMI's visits at every turn start (with a skill changed in town teaching at once); the original's triggers without the opening.
171. *Agent's calls (change freely):* survey §17's (the computer's spell book purchase and its heroes' re-visits each turn are the computer player's, E10 and E13, the purchase's rule the human's; the visit's level-up after its learning as read; a siege's learning by whoever then stands in the town); batch TWN-5's five rows (§18) for T43's cut.
172. **T43 whole** (the user at T43's start, 2026-11-20, `TWN-Q32`'s first round): every ADR draft, the design note's Part G, the cut, the exit criteria and the checkpoint in one docs-only pull request. Not chosen: T43a (what the guild holds) then T43b (what a hero gets, the env, the cut, the checkpoint), recommended as T33a and T33b; three parts.
173. **The guild weights in the town records** (`TWN-Q32`; recommended): `[town.guild]`, a weight per spell key, in each pack's `towns.toml` (the AB pack's Conflux its own column; RoE needs no override), as decision 110's tavern weights. Not chosen: each spell record in the battle lane's pack (nine values by faction key).
174. **The Aurora Borealis in increment 5** (`TWN-Q32`; recommended): its learning branch with T-18's flag (decision 169); the Grail's finding stays increment 7's. Not chosen: increment 7, with a stub until then.
175. **The opening as `TownCommand::Open { town }`, listed only where it would change something** (`TWN-Q32`; recommended): legal at any own town in its turn; a visit's end, a capture and a siege's end apply the same (design §90, §89). Not chosen: listed always (as `Revisit`); implicit in every town command.
176. **The spell book as `TownCommand::BuySpellBook { town }`** (`TWN-Q32`; recommended): the owner in its turn with a Mage Guild standing, for the visitor else the garrison hero, which has no book, for the town part's price; then the town's heroes learn. Not chosen: a decision at the opening (the original's question); an automatic purchase when affordable (the computer player's way).
177. *Agent's calls (change freely but where decisions 178–181 settle them):* design §82's twelve (the stream, now decision 179's; the spare drawn in every town; the opening's learning, confirmed by 178; a visit's end the opening then the learning, a siege's end the learning alone; no new event kind; the owner's view; the Aurora set static; the Vortex's flag in every town; the book's hero named by the town; no ceiling on the Vortex; the roles' names; the start's learning after every draw of the build).
178. **The opening teaches both heroes whenever a guild stands** (the checkpoint `TWN-Q33`, the user, 2026-11-20; recommended): `Open` stands for the town screen and its guild window, so after the Vortex the visitor, then the garrison hero learn, with or without a visitor (design §90). Not chosen: only with a visitor (the screen's bars alone).
179. **The guild's draws from the towns' stream** (`TWN-Q33`; the user's choice over the agent's recommendation): `StreamId::TOWNS`, the guilds its first draws at the build; no `shared/` stream change, every later towns' draw moving, so the replays that play a week re-record their outcomes at T47a (design §85, §97, §100). Not chosen: a new named stream `GUILDS` (recommended: no existing draw moving); the setup stream.
180. **The views and events as proposed** (`TWN-Q33`; recommended): the owner's town view gains the shown spells by level, the Aurora mark and the Vortex's week flag; learning, the Vortex's points and the book told as `HeroChanged`, the flag by `TownChanged`, the night's refill silent (design §94). Not chosen: a dedicated Vortex event; no week flag in the view.
181. **The cut and the exit criteria as written** (`TWN-Q33`; recommended): design §98's rounds 2 to 8 (T44 batch TWN-5, T45 `shared/`, T46 the town part v9, T47 the guild drawn and shown, T48 learning, T49 the spell points and the commands, T50 the gates, T51 the audit) and §99's twelve criteria; the four drafts accepted (amended for decision 179). Not chosen: batch TWN-5 after the build; the commands before the learning.
182. **T44 whole** (the user at T44's start, 2026-11-20): the writer's spell sets, the spec's fields, the specs, the harness's reads, the runs and the scoring in one pull request, `cross-lane` (`h3-map`'s header writer and literals, `h3-experiment` and `docs/experiments/README.md`, with the user's consent). Not chosen: T44a (the maps) then T44b (the runs), recommended as T3a and T3b; a cut by rows.
183. **T45 whole** (the user at T45's start, 2026-11-20, `AskUserQuestion`; recommended): T45a and T45b in one `shared/` pull request, `cross-lane` with the user's consent (the golden adventure replays' headers the adventure lane's, the harvester's profiles the battle lane's, the bot reports the AI lane's, one test literal the server lane's; the second of it and E08 T134a to merge re-records again). Not chosen: T45a alone, T45b in the next session.
184. **T46 whole** (the user at T46's start, 2026-11-20, `AskUserQuestion`; recommended): the part's fields, the compiler, the harvest and the packs in one pull request, `cross-lane` with the user's consent (the harvester, its gap-fill and `packs/README.md` the battle lane's, the golden adventure replays' headers and one test file the adventure lane's), the hash moving once. Not chosen: T46a the schema, then T46b the harvest (the goldens re-recorded twice).
185. *Agent's calls of T46* (design §83's *As built*): the slots bounded 1 to 5 (the spare makes at most six); the guild roles by building id for every faction whose list holds it; no override of the weights; a 0 weight refused; the original data's checks in `h3-pack-towns`' original-packs test; the Conflux's key `aurora_borealias` as the packs spell it.
186. **T47a cut in two** (the user at T47a's start, 2026-11-20, `AskUserQuestion`; recommended): **T47a1** `h3-towns`' guild module alone (the draw `draw_guild` with `GuildSlots`, `guild_level` and `shown`, the Aurora set's computation; TWN-GLD-002, -003 and -004's set with their tests; no version, no replay, not `cross-lane`); **T47a2** the rest of T47a (the map's town spell sets with import v28 and the setup's refusal, TWN-SET-012; the store v4; the game's draw at the build from the towns' stream; the game state hash; every golden re-recorded once with the week replays' outcomes; `cross-lane`). Not chosen: the import's sets first (TWN-SET-012 with import v28, every golden re-recorded twice); T47a whole.
187. *Agent's calls of T47a1* (design §85 to §87's *As built*): six slots at every level (the part's slots bounded 1 to 5 at every level by T46, so any spare may make six; §86's twenty were the base part's), a byte a slot; `draw_guild` takes the parameters and a `GuildSets` of three `SpellSet`s; `shown` takes the slots beside the town and returns an iterator; `SpellSet` (one `u128` by handle) in `h3-towns`, as the battle's own; the Aurora set under TWN-GLD-004 (its set, the rule `implemented` with its learning planned for T48a), the quirk flag read from the core, `TWN-QUIRK-14`'s rule test with it; the fixture's `guild_core` and `guild_keep` for the later tasks' tests.
188. **T47a2 whole** (the user at T47a2's start, 2026-11-21, `AskUserQuestion`; recommended): the map's town spell sets with import v28 and the setup's refusal (TWN-SET-012), the store v4, the game's draw at the build, the game state hash v38 and every golden re-recorded once, in one `cross-lane` pull request. Not chosen: the import first (TWN-SET-012, the goldens' `import_version` line re-recorded), then the rest; the store and the draw first, then the import (the goldens' headers again). *Agent's calls* (design §84 to §86's *As built*): a spell the ruleset lacks left out by the import, as the pool's hero types; the refusal `GameSetupError::TownSpell` after the scenario's bans, in the game's town module; the Aurora set in `TownStatic`, computed by the game's build with the guild's draw; `Towns::start_week` and `take_vortex` built and tested, first called by T49a with the Vortex; the game's town test part gives each creature ability a battle row.
189. **T47b whole, with the inbox's guild fix** (the user at T47b's start, 2026-11-21, `AskUserQuestion`; recommended): the owner's view of the guild (TWN-VEW-004), the protocol v78 and `h3-map`'s hygiene oracle in one `cross-lane` pull request (the server lane's `h3-protocol`, the adventure lane's `h3-map` tests), with the adventure lane's report of E08 T135a fixed in the same file (a Den of Thieves' guild shown ends the property's comparison). Not chosen: T47b alone; T47b in two (the view, then the protocol). *Agent's calls* (design §94's *As built*): the view's guild as the town record's `GuildSlots` of the shown slots, so `GameEvent` stays `Copy`; the wire's as handles by level; the Vortex's flag raw in every town.
190. **T48a whole** (the user at T48a's start, 2026-11-21, `AskUserQuestion`; recommended): `h3_towns::teaches` with the Aurora and T-18 (TWN-GLD-004), the game's `learn` and the town's own five triggers (a build, a town event's build, the bars' moves, a hire, the start; TWN-GLD-005; `TWN-STUB-6` and `-15` lifted) in one `cross-lane` pull request (`GameState::change_hero` made `pub(crate)`, the start's call in `GameState::new`). Not chosen: by trigger kind (the builds and the bars, then the hire and the start); the pure rule first. *Agent's calls* (design §88, §89's *As built*): `learn` teaches the visitor then the garrison hero with no hero list; the build's learning after its `TownBuilt` and views, each event building in turn; the hire's after the placement's events; the bars' only while a visitor stands after the move; the start's once the state is assembled, before the tavern fill, telling nothing.
191. **T48b whole** (the user at T48b's start, 2026-11-21, `AskUserQuestion`; recommended, the draft measured first: no golden replay moved): the visit's end (a step, a `Revisit`, an undefended capture) and a siege's end teach the town's heroes (TWN-GLD-005) in one `cross-lane` pull request (`AdventureOutcome::town_entered` in the adventure lane's `command.rs`; the calls in `state.rs`' `settle_outcome` and `state/battle.rs`' `end_battle`). Not chosen: the visit's end, then the siege's. *Agent's calls* (design §89's *As built*): the visit's learning right after the capture; the siege's for the battle's town after the outcome and before the winner's levels (the original's order), whoever won; the siege's later capture sets no `town_entered`.
192. **T49a cut in two** (the user at T49a's start, 2026-11-21, `AskUserQuestion`; recommended): **T49a1** the night's refill (TWN-GLD-008) and the Mana Vortex with its week (TWN-GLD-009) at the triggers that exist (the visit's end, every build, a town's hire), its told flags; no command, no wire (`cross-lane`: `advance_day`'s two calls, `settle_outcome`'s visit, `GAM-CAL-002`, `h3-map`'s oracles); **T49a2** `TownCommand::Open` whole (the rule, its listing, the protocol, the replay word `town open`, the env's `TOWN_OPEN`, the seeds, the benchmarks). Not chosen: T49a whole; three parts (the command's rule with its wire, then its listing with the env). *Agent's calls* (design §92, §93's *As built*): `h3_towns::refills` and `vortex` beside `teaches`; the night computed inside the day's regain (the bench gate); the game's `visit` (the Vortex, then the learning) for the visit's end and T49a2's opening; `Town::with_vortex` public for the oracles.
193. **T49a2 whole** (the user at T49a2's start, 2026-11-22, `AskUserQuestion`; the agent recommended a cut in two for the task's size, against decision 192): `TownCommand::Open` (TWN-GLD-006) with its rule, its listing, the protocol v79, the replay word `town open` (format v24), the env's `TOWN_OPEN` (encoding v18), the seeds and the benchmarks, the plans, in one `cross-lane` pull request. Not chosen: the rule with the wire and the replay word, then the listing with the env, the seeds and the benchmarks; the rule, the wire and the listing with the plans, then the env. *Agent's calls* (design §90, §95's *As built*): `town::guild::open` and `opens` beside `visit`; `TOWN_OPEN` appended after encoding v17's entries (103), so that no entry moves; the plans probe every town's opening and play a listed one in one `Step::Town` of eight; the adventure lane's planned protocol v79, replay format v24 and encoding v18 (E08 T143, T144) move to v80, v25 and v19 (its inbox).
194. **T49b whole** (the user at T49b's start, 2026-11-23, `AskUserQuestion`; the agent recommended a cut in two, against it): `TownCommand::BuySpellBook` (TWN-GLD-007) with its rule and refusals `NoGuild`, `NoHero`, `HasSpellBook`, its listing after the opening, the protocol v80, the replay word `town book` (format v25), the env's `SPELL_BOOK` (encoding v19), the seeds and the benchmarks, the plans, in one `cross-lane` pull request. Not chosen: the rule with its wire and word first (nothing listed, no random game moved), then the listing with the env, the seeds and the benchmarks. *Agent's calls* (design §91, §95's *As built*): the original's book test (`hero_has_artifact`, the backpack included) read as "wears" (`h3_heroes::wears_spell_book`), since a spell book's slot is never carried; a visitor with a book is offered none even beside a bookless garrison hero (the original's window); a ruleset without a spell book artifact refuses with `NoGuild`; the listing's two guild commands asked at once (`h3_towns::guild_offers`, `town::guild::offers`: the derived roles read once, the hero's own book last); `SPELL_BOOK` appended after `TOWN_OPEN` (104); the plans play a listed purchase in one `Step::Town` of eight; the adventure lane's planned protocol v80, replay format v25 and encoding v19 (E08 T143, T144) move to v81, v26 and v20 (its inbox).
195. **T50 whole, with the inbox's hygiene failure** (the user at T50's start, 2026-11-23, `AskUserQuestion`; the agent recommended a cut in two, the census and the properties first, as T40a and T40b): the guild census, the properties, the guild map with its scripted replays, the benchmarks and the triage of `h3-map`'s `a_viewer_learns_nothing_it_cannot_see` failure (the lane's inbox, 2026-11-21) in one `cross-lane` pull request (the adventure lane's `h3-map` plans and census, the server lane's golden counts), the bounded parts handed to sub-agents one after another. Not chosen: the census and the properties first, then the map; the map first (the queue's order); the hygiene failure left in the inbox.

### Tasks (outline; queue entries in `docs/lanes/town/QUEUE.md`, each task's cut confirmed at its start)

- **T41** the audit of increment 4's exit criteria, its closure, this refinement. Done 2026-11-19 (decisions 161–164; `E09-log.md`).
- **T42a** the survey's first part, what the guild holds (decision 165). Done 2026-11-19 (`E09-log.md`; survey `E09-guild.md` §0 to §9).
- **T42b** the survey's second part, what a hero gets, with its checkpoint (`TWN-Q31`; decision 165). Done 2026-11-20 (decisions 166–171; `E09-log.md`; survey `E09-guild.md` §10 to §20).
- **T43** the ADR amendment drafts, the design note's Part G, the cut and the exit criteria (decision 163). Done 2026-11-20 (decisions 172–181; `E09-log.md`; drafts `docs/lanes/town/adr-drafts/*-increment-5.md`, design note Part G §82 to §100).
- **T44** batch TWN-5 (design §97): the specs and templates, the harness's reads, the runs, the scoring. Done 2026-11-20 (decision 182; `E09-log.md`; survey `E09-guild.md` §21: every row as the reading, T-18 confirmed).
- **T45** `shared/`: T45a the drafts into the ADRs with T44's verdicts, the glossary, the security lines; T45b T-18's flag (`TWN-QUIRK-14`). Done 2026-11-20 (decision 183; `E09-log.md`; ADR-0013, -0016, -0017, -0028 amended; `quirk.town.aurora_ignores_map_bans`, the base faithful hash 0x36b98ea152b4db95).
- **T46** the town part v9 (TWN-GLD-001): the guild weights harvested, the four roles, the slots, the book's price, the Vortex's factor. Done 2026-11-20 (decisions 184, 185; `E09-log.md`; part v9, the goldens' town hash 0xcf8db1aa2bb768d2).
- **T47** the guild drawn and shown: T47a cut in two (decision 186): **T47a1** `h3-towns`' guild module (the draw, what the guild shows, the Aurora set; TWN-GLD-002, -003, -004's set), done 2026-11-20 (decision 187; `E09-log.md`); **T47a2** the map's town spell sets (TWN-SET-012, import v28), the store v4, the game's draw from the towns' stream, the replays re-recorded, done 2026-11-21 (decision 188; `E09-log.md`; game state hash v38, town state hash v4); **T47b** the owner's view (TWN-VEW-004), the protocol v78, done 2026-11-21 (decision 189; `E09-log.md`).
- **T48** learning: **T48a** the set with the Aurora and T-18 (TWN-GLD-004), the town's own triggers (a build, an event, a hire, the start, the bars; TWN-GLD-005; `TWN-STUB-6`, `-15` lifted), done 2026-11-21 (decision 190; `E09-log.md`; no version, no replay moved); **T48b** the visit's end (a step, a `Revisit`, an undefended capture) and a siege's end, done 2026-11-21 (decision 191; `E09-log.md`; `AdventureOutcome::town_entered`, `cross-lane`; no version, no replay moved).
- **T49** the spell points and the commands: T49a cut in two (decision 192): **T49a1** the night's refill (TWN-GLD-008) and the Mana Vortex with its week (TWN-GLD-009) at the visit's end, the builds and the hire, done 2026-11-21 (`E09-log.md`; no version, no replay moved); **T49a2** `Open` (TWN-GLD-006), its listing, the protocol v79, the replay word (format v24), the env's `TOWN_OPEN` (encoding v18), done 2026-11-22 (decision 193; `E09-log.md`); **T49b** `BuySpellBook` (TWN-GLD-007), its listing, the protocol v80, the replay word (format v25), the env's `SPELL_BOOK` (encoding v19), done 2026-11-23 (decision 194; `E09-log.md`).
- **T50** the guild map, its replays, the census, the properties, the benchmarks, with the inbox's hygiene failure, done 2026-11-24 (decision 195; `E09-log.md`; the goldens to 118, the workload `day-start-guild-36`; no version moved).
- **T51** the audit and the closure (round 8, design note §98): done 2026-11-24, whole (decision 196): the twelve criteria hold as written; TWN-SET-012, TWN-GLD-002 to -006, -008 and -009 `verified` (batch TWN-5's rows); increment 5 closed; increment 6 (the town's trades) refined, the buildings for heroes and the map increment 7 and travel and the Grail 8 (decision 197; `E09-log.md`).

## Increment 6 — the town's trades

Refined with the user on 2026-11-24 (T51; `TWN-Q34`, asked at T51's start with a first look at the audit). Built like increments 1 to 5: commands, validation, events, observation, the env, replays and the gates grow with the content. The audit of increment 5's exit criteria is in `E09-log.md` (T51).

### Decisions at the refinement (2026-11-24, the user; TWN-Q34)

196. **T51 whole** (the user at T51's start, `AskUserQuestion`; recommended): the audit, criterion 12's gap fixed (the rules batch TWN-5's rows settle `verified`), the closure and this refinement in one docs-only pull request, the README's row in a `shared/` pull request, as T30 and T41 (decisions 98, 161). Not chosen: T51a (the audit, the gap and the closure), then T51b (the refinement).
197. **The services in two increments** (recommended): **increment 6 the town's trades**, the windows a town's owner trades at, on the adventure lane's market of E08's increment 14 (its rates in the adventure part, `Decision::Market`, D-71, A-46 fixed as ADV-QUIRK-48): the Marketplace's screens (resources for resources, resources to another player, artifacts for resources at the Artifact Merchants with their stock, artifacts sold, creatures sold at the Freelancer's Guild; a town's count of Marketplaces, D-70), the Blacksmith with the Stronghold's Ballista Yard, the town's Shipyard (E08's boat), the Conflux's Magic University and the Necropolis's Skeleton Transformer; **increment 7 the buildings for heroes and the map**: the buildings a hero visits once (the Wall of Knowledge, the Order of Fire, the Battle Scholar Academy, the Hall of Valhalla, the Cage of Warlords), the Stables, the Treasury, the Mystic Pond, the Castle's Lighthouse (A-30), the Necromancy Amplifier, the Cover of Darkness and the Lookout Tower; **travel and the Grail increment 8**: the epic has eight increments, each of the two with its own survey and checkpoint. The siege's buildings were increment 1's (ADR-0023). Not chosen: every service in one increment (decision 162's), cut into rounds by its drafts; increment 6 the trades alone, the rest unplaced in the sketch.
198. **The first round** (recommended): a survey (T52: the code reading of `Heroes3.exe` for each window: the market window's screens with a town's count of Marketplaces and the artifact sale (`market_window_run` 0x5EA130, `market_sell_artifact_proc` 0x5EDF60; survey `E08-trades.md` §3, §4, §11), the Artifact Merchants' stock and its monthly draw (`new_month` 0x4C8F40, game +0x1F664), the Blacksmith's war machines, the town's Shipyard, the Magic University's skills, the Skeleton Transformer; VCMI and the wiki compared; a census of the 160 shipped maps' towns with these buildings) with its checkpoint, then the ADR amendment drafts with the design note's Part H and the cut (T53), accepted before anything is built, as increments 1 to 5 (decisions 7, 100, 163). Not chosen: the survey alone first.
199. *Agent's calls (change freely):* **the design note's Part H** in `E09-design.md`, its sections numbered from §101 (decisions 40, 67, 102, 164); the survey `docs/rules/surveys/E09-trades.md`; the experiment batch TWN-6; T52's cut decided at its start; the inbox's notes: the market's (E08 T126 to T133b) and the combination artifacts' costs kept for increment 6, the Lighthouse's, the Necromancy's and the Cover of Darkness's labelled increment 7, the Grail buildings' (CLT-Q40) increment 8, the spells' town chances' (E04a T3a, acted on by increments 4 and 5) archived; `TWN-STUB-17`'s and the catalog's "increment 7" now 8; TWN-GLD-007 stays `implemented` (no row of batch TWN-5 bought a book); the adventure lane's and the AI lane's inboxes told the new numbers.
200. **T52 whole, with sub-agents** (the user at T52's start, `AskUserQuestion`): every window, the census, the comparison, batch TWN-6's rows and the checkpoint in one docs-only pull request, the narrow jobs (each window's code reading, VCMI, the wiki, the census) done by sub-agents one at a time; the survey `docs/rules/surveys/E09-trades.md`. Not chosen: two parts (recommended: T52a the Marketplace's window and the stock, T52b the other buildings, the batch and the checkpoint, as T42); three parts.
201. **D-70 the original** (`TWN-Q35`; recommended): wood or ore for gold at 2, 4 and 8 Marketplaces gives 37, 62 and 112 (E08's `MarketParams`; the wiki's table agrees); row TWN-6-1. Not chosen: VCMI's 38, 63 and 113.
202. **TD-28 `fix-optional`** (`TWN-Q35`; the user: the visitor-only rule seemed arbitrary, a flag if so; recommended was the original): it is (no other rule rests on it; the original's spell book, University, Transformer and Grail take the garrison hero; its only trace is the text GENRLTXT 274), so the new quirk candidate **T-28**: the Artifact Merchants, the Freelancer's Guild, the Blacksmith and the Ballista Yard serve the visitor only in `faithful`, the visitor or the garrison hero in `strict-fixed`; the flag confirmed first by row TWN-6-5. Not chosen: the original without a flag; VCMI's (both heroes) without a flag.
203. **TD-29 with T-19: the trader's count, at least 1** (`TWN-Q35`; the user's choice): the rates read the trading player's towns with the Marketplace (at most 10) whoever owns the town traded at, and a trader with none trades as with one, so the merchants' artifacts are never free (T-19 fixed). Not chosen: every trade refused at a count of 0 (recommended); the town owner's count (VCMI's).
204. **TD-30 with T-23 `fix-optional`** (`TWN-Q35`; recommended): the Conflux's Magic University teaches a school the map bans in `faithful`, never in `strict-fixed`, as T-18 (decision 169); the flag confirmed first by row TWN-6-7. Not chosen: the original without a flag; the ban always respected (VCMI's).
205. **T-22 fixed** (`TWN-Q35`; the user's choice): an artifact worn in SoD's fifth misc position sells like the other worn ones (the original's sale window never shows it). Not chosen: accepted (recommended); `fix-optional`.
206. **TD-31 the original** (`TWN-Q35`; recommended): one boat spot a town, fixed at the new game (two rows below the entrance, one column left, else right; TWN-SET-011), never recomputed; the wiki agrees; row TWN-6-6. Not chosen: VCMI's first free of the two tiles at each build.
207. **The agent's calls, each asked** (`TWN-Q35`; the user asked to go through them one by one; each accepted as recommended): T-20 fixed by construction (the sale names one artifact, priced and removed); T-21 fixed (a boat refused while a boat or a hero stands at the spot, ADV-SHY-003's rule); T-24 an empty stock entry when the picker finds none (ADV-OBJ-006), over the Grail (VCMI's); T-26 fixed by construction (one atomic transformation); T-25 the machine's cost charged per resource; T-27 the ship (20) derived from the spot, never stored; the stock's seven and the artifact pool's marks kept in the game state (a state hash), drawn at the new game and on each month's first day whether or not any merchants stand; the commands name the hero or the army where the original lets the player choose (the University's visitor or garrison hero; the Transformer's visitor's, garrison hero's or garrison's army), the actor owning it; batch TWN-6's eight rows (survey §11) for T53's cut.
208. **T53 whole, with sub-agents** (the user at T53's start, `TWN-Q36`'s first round): the drafts, Part H, the cut, the exit criteria and the checkpoint in one docs-only pull request, sub-agents for the narrow jobs (the E08 paths the trades reuse, the drafts from Part H). Not chosen: T53a (the market and the stock) then T53b (the other buildings, the views, the cut, the checkpoint; recommended, as T33a and T33b); three parts.
209. **The market window as E08's market decision** (`TWN-Q36`; recommended): `TownCommand::Market { town }` opens E08's market decision (GAM-DEC-011) with the town as its place, as `Recruit` opens the hire dialog: E08's answers and a new artifact sale, the env's 56 market entries reused (the original's town entries run the map's `market_window_run`). Not chosen: one stateless town command per trade (about 60 new env entries).
210. **The University as E08's University decision** (`TWN-Q36`; recommended): `TownCommand::University { town, hero }` opens E08's University decision (GAM-DEC-006) with the town as its place, the four schools at the part's price (the original's town University runs the map's dialog functions). Not chosen: a one-shot `TownCommand::LearnSkill`.
211. **The Blacksmith and the Ballista Yard as a one-shot town command** (`TWN-Q36`; recommended): `TownCommand::BuyWarMachine { town, building }`, one action as `BuySpellBook` (the original's own Buy-or-Cancel dialog). Not chosen: E08's hire dialog with a town source (the War Machine Factory's way).
212. **The stock and the artifact pool's marks in the adventure state** (`TWN-Q36`; recommended): beside the Black Markets' stocks, the picker keeping its pool after the build, the market's checks reading the stock as a Black Market's; the town lane's code in `h3-adventure`'s `src/town*`, the fields and the hash `cross-lane`. Not chosen: the stock in `h3-towns`' store with the marks in the adventure state.
213. *Agent's calls (change freely):* the design note's Part H §101's sixteen (one window for the three entries; the window's hero the town's; the count read at each view; the stock's draws, the new game's last from the setup stream and the month's from the towns' stream; the pool's marks kept whole; the stock seen only in its window; the combinations' costs in the core's compile; the sale one answer naming its place; the Blacksmith's machine a building field; the boat a town command; the University's student the command's; one stack a transformation; no new event kind; the town's record unchanged; the env's 42 entries; the batch before the `shared/` task), as the checkpoint `TWN-Q37` settles them.
214. **The month's draw from the towns' stream** (`TWN-Q37`, asked after the drafts and Part H were pushed; recommended): every later month's seven from `StreamId::TOWNS` at the month's start's end, as the guilds' (decision 179): no `shared/` change, every replay that passes day 28 changing its later towns' draws (re-recorded at T57); the new game's seven last from the setup stream. Not chosen: a named stream of its own (`shared/`, no existing draw moving).
215. **The combinations' costs in the core's compile** (`TWN-Q37`; recommended): `h3-content` gives a combination without a pack cost the sum of its parts' (HER-ART-008, `shared/` at T55b; the core ruleset hash), one cost for the merchants, the Black Markets and the sale. Not chosen: the market's own read; the sums written into the SoD pack by the harvest.
216. **The env's 42 entries** (`TWN-Q37`; recommended): the market's opening, the artifact sale by place (22), the two machines, the boat, the University's two openings and the transformation's fourteen (design note §115), the AI lane free to trim the sale's at its task. Not chosen: the env without the artifact sale (20).
217. **The cut and the exit criteria as written** (`TWN-Q37`; recommended): the design note's §118 (T54 batch TWN-6, T55 `shared/`, T56 the town part v10, T57 the stock, T58 the market at a town, T59 the services, T60 the gates, T61 the audit) and §119's twelve criteria. Not chosen: the batch after the build; the services before the market.
218. **T54 whole, with sub-agents** (the user at T54's start, `AskUserQuestion`): the eight rows' specs, recipes, harness reads, runs and scoring in one pull request, `cross-lane` consented (`h3-experiment` and `docs/experiments/README.md`, the battle lane's; the common harness); the live harness work and the runs a sub-agent's. Not chosen: two parts (recommended: T54a the Marketplace and the merchants, rows 1 to 5 and 8; T54b the Shipyard and the University, rows 6 and 7); three parts (rows 1, 2, 5 and 8; rows 3 and 4; rows 6 and 7).
219. **T55 whole, with sub-agents** (the user at T55's start, `AskUserQuestion`): T55a (the drafts into the ADRs, the glossary, the security lines) and T55b (the flags of `TWN-QUIRK-15` and `-16`, the combinations' costs, the re-hash) in one `shared/` pull request, `cross-lane` consented as T45's (decision 183); the drafts' application and the re-hash each a sub-agent's. Not chosen: T55a only, T55b in the next session (recommended); T55b first.
220. **T56 whole** (the user at T56's start, `AskUserQuestion`; recommended): the part v10 in `h3-towns` and `h3-pack-towns`, the executable's two tables in `h3-formats` and the harvest (`cross-lane` consented: the battle lane's `h3-formats`, `h3-harvest`, `packs/README.md` and `docs/formats/installation.md`, the adventure lane's golden replays and `h3-game`'s `tests/mod.rs`), the packs re-harvested, the replays re-hashed once. *Agent's calls:* the Transformer's dragons as `[town_transformer] dragons = [...]` (as `[town_visions]`, not design §102's `[[transformer_dragon]]` tables); `war_machine` a field of the building beside its roles (the roles are `Copy` and keyless); the University's skills at least one; the boat's type unbounded (as E08's Shipyard's); the Blacksmith's machine read from `blacksmith_machine_creatures` 0x642E90 (the file's table; `blacksmith_war_machines` 0x6AA9F8 is filled at start-up) through the gap-fill's war machine artifacts. Not chosen: T56a (the part with the synthetic packs) then T56b (the harvest, the original packs), the replays re-hashed twice.

221. **T57 whole** (the user at T57's start, `AskUserQuestion`; recommended): the pool's marks kept and the stock in the adventure state, both draws, the adventure state hash, the 118 golden replays re-recorded once, `cross-lane` consented (the adventure lane's `state.rs`, `state/draws.rs`, `h3-game`'s `state.rs` and `state/day.rs`, the replays, the server's literals). Not chosen: T57a (the marks, the stock, the new game's draw) then T57b (the month's draw), the replays re-recorded twice.
222. **`master`'s red build fixed first** (the user at T57's start; recommended): T56's `BuildingDef::war_machine` (#1189) met E31 T2d's new literal without it (#1190), `h3-game`'s tests no longer compiling on `master` 6035ed8; a one-line `cross-lane` pull request (`town/e09-war-machine-literal`, #1193, the AI lane's path), to merge before T57's; the AI lane's own #1192 merged the same line first, so #1193 was closed and T57's merged `master` in. Not chosen: the fix inside T57's pull request; the AI lane's inbox alone.
223. **ADV-OBJ-006's restart by class** (the user, found at T57; recommended): the engine's picker restarted every artifact's marks when one class ran out; the original restarts the drawn class's records alone and, widening to the four classes, theirs when none of them is left (`random_artifact_of_level` 0x4C94D0, survey `E09-trades.md` §3.1, E09 T52's reading): fixed in T57 (`cross-lane` in the adventure lane's `state/draws.rs`, ADV-OBJ-006 amended, every build's draw included; the replays re-recorded with T57's anyway). Not chosen: kept, as a discrepancy in the adventure lane's inbox; a quirk with a flag.

224. **T58a cut in two, then T58b** (the user at T58's start, `AskUserQuestion`; recommended, as T38a's cut, decision 140): **T58a1 the rule** (the count, `Market` opening E08's decision with the town as its place, the checks reading a resolved window, the trades, the transfer and the guild's sale, the merchants' purchase, T-28's hero rule, `TWN-STUB-21`, the view, the wire and the replay word `town market`; `cross-lane` consented: the adventure lane's `h3-adventure` and `h3-game` market and decision files, `h3-map`'s plans and view tests, `h3-files`' word, `h3-sim`'s replay version, the goldens; the server lane's `h3-protocol` and `h3-server`'s record test), **T58a2 the listing** (`legal_commands`, the env's opening entry, the plans, the seeds and workloads; `TWN-STUB-22` lifted), then **T58b** the artifact sale, done 2026-11-27 (decision 226; `E09-log.md`; TWN-MKT-005, `TWN-QUIRK-18`, `-20`, protocol v86, replay format v28, action encoding v23). Not chosen: T58a whole; T58a1 without the purchase (moved to T58a2).
225. **T58a2 whole** (the user at T58a2's start, `AskUserQuestion`; recommended, as T38a2's decision 143): the listing with the plans' oracles, the env's opening entry (action encoding v22) and the seeds and workloads that move, in one pull request; `cross-lane` consented (the adventure lane's `h3-adventure` `market.rs`, `h3-game`'s `state/market.rs`, `h3-map`'s plans, the adventure workloads; the AI lane's `h3-sim` `adventure/`). Not chosen: T58a2a the listing with the plans (measured on `master`'s games), then T58a2b the env's entry, the seeds and the re-baselined workloads.
226. **T58b whole** (the user at T58b's start, `AskUserQuestion`, over the recommended cut as decision 224's: T58b1 the rule with the wire and the word, the answer unlisted, then T58b2 the listing, the env's entries and the plans): the rule, the view, the listing, the wire (protocol v86), the word (format v28), the env's 22 entries (action encoding v23) and the plans in one pull request; `cross-lane` consented (the adventure lane's `h3-adventure` market, command and ruleset files, `h3-game`'s command and market files, `h3-files`' word, `h3-sim`'s replay version, the goldens, `h3-map`'s plans; the AI lane's `h3-sim` `adventure/`; the server lane's `h3-protocol`). Not chosen: T58b1 and T58b2; T58b1 without the wire.

227. **T59a whole** (the user at T59a's start, `AskUserQuestion`, over the recommended cut by command: T59a1 `BuyWarMachine`, then T59a2 `BuildBoat`, each with its own versions): both commands' rules (TWN-SMT-001, TWN-SHY-001; `TWN-QUIRK-19`, `-22`), the listing, the wire (protocol v87), the words (replay format v29), the env's three entries (action encoding v24), the plans and the town map's seed in one pull request; `cross-lane` consented (the adventure lane's `h3-adventure` `state/boats.rs`, `h3-files`' words, `h3-sim`'s replay version, the goldens' `format` lines, `h3-map`'s plans; the AI lane's `h3-sim` `adventure/`; the server lane's `h3-protocol`). Not chosen: by command (recommended); by layer (the rules with the wire and the words, then the listing, the env and the plans, as T58a). *Agent's calls* (design §110's and §111's *As built*): the machine's refusals in the recruitment's order (`UnknownBuilding`, `NoWarMachine`, `NotStanding`), then the window's hero (`NoVisitor`), then `HasWarMachine` for a machine held or no free position, then the treasury; the boat's spot before the treasury, a town without a spot refused as taken; the services' derived roles in `h3-towns` (`ServiceRoles`, unhashed); the env's machine entries by the record's sellers in order, standing or not; the town map's seed 128.

228. **T59b cut in two** (the user at T59b's start, `AskUserQuestion`; recommended, the user asking for a seam in big tasks): **T59b1 the University** (`TownCommand::University` opening E08's decision with the town as its place, `TWN-QUIRK-16`'s ban filter, `UniversityVisit::place` with the game state hash v42 and the 130 goldens re-recorded, the wire v88, the word format v30, the env's two entries v25, the plans), then **T59b2 the Transformer** (one-shot, no hash); `cross-lane` consented, the map client's two test literals included (`h3-map-client`'s `window.rs`, `h3-map-view`'s `notice/tests.rs`: the wire's `UniversityVisit` names its place). Not chosen: the Transformer first; T59b whole. *Agent's calls* (design §112's and §115's *As built*): the refusals `UnknownTown`, `NotOwner`, `NoUniversity`, `NotTownHero`, then the turn's own; the place `UniversityPlace` in `h3-adventure` beside `MarketPlace` (no index: the map's University is seen by type and anchor), `UniversitySeen` on the wire beside `MarketSeen`; the listing after the boat, the visitor's opening first; the env's entries by the student's place among the town's two heroes, any player's.

229. **T59b2 whole** (the user at T59b2's start: "a one-shot command with no hash change and 14 env entries, so probably one pull request without further splitting"; the agent agreed): the rule (TWN-TRF-001, `TWN-QUIRK-23`), the listing, the wire (protocol v90: E10 T3b1 took v89 first), the word (replay format v31, the goldens' `format` lines), the env's 14 entries (action encoding v26) and the plans in one pull request; `cross-lane` consented as decision 228's (the adventure lane's `h3-game` `lib.rs` re-export, `h3-files`' word, `h3-sim`'s replay version, the goldens' `format` lines, `h3-map`'s plans; the AI lane's `h3-sim` `adventure/`; the server lane's `h3-protocol`). *Agent's calls* (design §113's and §115's *As built*): `TownArmy` in `h3-towns`' `command.rs`; the refusals `UnknownTown`, `NotOwner`, `NoTransformer`, `NoVisitor` (an ally's visitor's army not the owner's), `UnknownSlot`, `EmptySlot` (the tavern's two, their texts made general), `NothingToTransform`; the write in `h3-adventure`'s `town/transform.rs`; the listing after the University, the visitor's army first, in slot order, a town without a hero or a spot asked only where its record has a Transformer (`may_transform`); the env's entries by army, then slot; TWN-TRF-001 `implemented` (no batch row: the code reading, VCMI and the wiki agree).

230. **T60 cut in three** (the user at T60's start, `AskUserQuestion`; recommended, the user asking for a seam in big tasks): **T60a the census and the stock's properties** (as T40a): the census of the 160 maps (the Artifact Merchants' stock at the start and on day 29, every town's boat spot, each player's count of Marketplaces at the start) and the properties (the stock's entries, its month's redraw, the count, the forks' stock); **T60b the plans meet every service** (the plans' towns given a boat spot, a University and a visitor at a Transformer, the cover test asserting each and a sale, which T58b to T59b2 met thinly or never); **T60c the trades map** (design §117's fixture, its scripted replays, its workload). Not chosen: two parts as T40 (the census and the properties, then the map with the plans' services and the bench); two parts with the map first; T60 whole. *Agent's calls* (T60a, change freely): the properties' stock oracle strict (the plans' maps ban no artifact, so the picker's fallback and an empty entry are the census's); the month's redraw checked as every entry drawn and a stock that differs (the old seven stay marked); the count's oracle in the listing's check and in the towns' cover test (the properties' 48 cases met no count of two); the census beside the guilds' in the imported branch, with its own play to day 29.

231. **T60b not cut** (the user at T60b's start, `AskUserQuestion`: "No cut, use subagents if necessary"; the agent had recommended two parts, the boat and the Transformer's visitor, then the University and the sale): the service towns drawn apart from `plan()` (`play/services.rs`: six kinds, a custom set each, water at a Shipyard's spot, a visitor where the kind serves one, artifacts in its backpack where it sells), the properties of `play.rs` and `view.rs` drawing them, a cover test of their own asserting each service (the towns' cover test keeps its 768 cases), the hygiene's `vary` keeping the towns' spots. *Agent's calls* (change freely): a new cover test, not the towns'; its plans without the objects laid around the heroes (one service town of eleven laid out with them, two of five without); its oracles as the trades' cover test runs them.
232. **T60c whole** (the user at T60c's start, `AskUserQuestion`; recommended): the town trades map (`e09-trades-36.h3m`), its eight scripted replays with their tests, the goldens' counts (138) and the workload `legal-trades-36` in one pull request; `cross-lane` consented as T50's (the adventure lane's `h3-map` tests, fixtures, replays and workloads; the server lane's golden counts). Not chosen: T60c1 (the map with the market's four replays) then T60c2 (the services' four and the workload); T60c and T61 in one session. *Agent's calls* (change freely): a new fixture, not the guild map grown; the Bone Dragon turned into a Skeleton, the Skeleton refused (§117's "a Bone Dragon … refused" against TWN-TRF-001); one workload, the listing's (the month's draw measured by `month-start-builds-36`).

### Tasks (outline; queue entries in `docs/lanes/town/QUEUE.md`, each task's cut confirmed at its start)

- **T51** the audit of increment 5's exit criteria, its closure, this refinement. Done 2026-11-24 (decisions 196–199; `E09-log.md`).
- **T52** the survey with its checkpoint (`TWN-Q35`; decision 198). Done 2026-11-24 (decisions 200–207; `E09-log.md`; survey `E09-trades.md`).
- **T53** the ADR amendment drafts, the design note's Part H, the cut and the exit criteria (decision 198). Done 2026-11-25 (decisions 208–217; `E09-log.md`; drafts `docs/lanes/town/adr-drafts/*-increment-6.md`, design note Part H §101 to §120).
- **T54** batch TWN-6 (survey §11's eight rows; design note §117). Done 2026-11-25 (decision 218; `E09-log.md`; scored in the survey's §14).
- **T55** `shared/`: the drafts into the ADRs with T54's verdicts, the glossary, `docs/06-security.md`; the flags of `TWN-QUIRK-15` and `-16`, the combinations' costs (HER-ART-008). Done 2026-11-25 (decision 219; `E09-log.md`).
- **T56** the town part v10 (TWN-TRD-001). Done 2026-11-26 (decision 220; `E09-log.md`; the goldens' town hash 0xc830faa47b612bfc).
- **T57** the stock (TWN-STK-001, -002). Done 2026-11-26 (decisions 221–223; `E09-log.md`; the adventure state hash v30, `TWN-QUIRK-21`, ADV-OBJ-006's restart by class).
- **T58** the market at a town (TWN-MKT-001 to -005): **T58a1** the rule, done 2026-11-26 (decision 224; `E09-log.md`; TWN-MKT-001 to -004, `TWN-QUIRK-17`, game state hash v40, protocol v85, replay format v27); **T58a2** the listing and the env's opening, done 2026-11-27 (decision 225; `E09-log.md`; `TWN-STUB-22` lifted, action encoding v22); **T58b** the artifact sale, done 2026-11-27 (decision 226; `E09-log.md`; `TWN-QUIRK-18`, `-20`, protocol v86, replay format v28, action encoding v23).
- **T59** the services: **T59a** the war machines and the boat (TWN-SMT-001, TWN-SHY-001), done 2026-11-27 (decision 227; `E09-log.md`; `TWN-QUIRK-19`, `-22`, protocol v87, replay format v29, action encoding v24); **T59b1** the University (TWN-UNI-001), done 2026-11-28 (decision 228; `E09-log.md`; game state hash v42, protocol v88, replay format v30, action encoding v25); **T59b2** the Transformer (TWN-TRF-001), done 2026-11-28 (decision 229; `E09-log.md`; `TWN-QUIRK-23`, protocol v90, replay format v31, action encoding v26).
- **T60** the gates, cut in three at its start (decision 230): **T60a** the census and the stock's properties (done, #1231); **T60b** the plans meet every service (done 2026-11-30, decision 231; `E09-log.md`); **T60c** the trades map, its replays, its workload (done 2026-11-30, decision 232; `E09-log.md`).
- **T61** the audit of the exit criteria (design note §119), increment 6 closed, increment 7 refined. Done 2026-12-01, whole (decision 233): the twelve criteria hold; the gap TWN-VEW-005 (planned by §114 and §116, never entered) entered `implemented`; the section moved here; increment 7 refined (decisions 233–237; `E09-log.md`).

## Increment 7 — the buildings for heroes and the map, the creature upgrade

Refined with the user on 2026-12-01 (T61; `TWN-Q38`, asked at T61's start with a first look at the audit). Built like increments 1 to 6: commands, validation, events, observation, the env, replays and the gates grow with the content. The audit of increment 6's exit criteria is in `E09-log.md` (T61).

### Decisions at the refinement (2026-12-01, the user; TWN-Q38)

233. **T61 whole, with sub-agents** (the user at T61's start, `AskUserQuestion`: "Whole, make sure to use subagents as needed, efficiently"; recommended whole): the audit, criterion 12's gap fixed (TWN-VEW-005 entered), the closure and this refinement in one pull request (its only code change the rule's markers, comments), the README's row and ADR-0028 point 6's signature in a `shared/` pull request, as T51 (decision 196). Not chosen: T61a (the audit, the gap and the closure), then T61b (the refinement).
234. **The town's creature upgrade in increment 7** (recommended): a stack of the town's garrison, its garrison hero's or its visitor's army upgraded where its level's upgraded dwelling stands, for the cost difference (the original's creature dialog in the town screen; E08's Hill Fort the nearest rule built), beside decision 197's buildings for heroes and the map, with one survey and checkpoint; the answer to the AI lane's E31 question (survey `E31-computer-player.md` §3.3 and §3.6: the computer's visit upgrades, its build choice values them). Not chosen: an increment of its own (8, travel and the Grail 9); with travel and the Grail in increment 8.
235. **The first round** (recommended): a survey (T62: the code reading of `Heroes3.exe` for each building of decision 197 and for the upgrade, VCMI and the wiki compared, a census of the 160 shipped maps' towns with these buildings) with its checkpoint, then the ADR amendment drafts with the design note's Part I, the cut and the exit criteria (T63), accepted before anything is built, as increments 1 to 6 (decisions 7, 100, 163, 198). Not chosen: the survey alone first.
236. **Two review notes into increment 7** (recommended): (1) the Thieves' Guild's best hero row breaks a tie in the original's list order (survey `E09-tavern.md` §3: the first strictly greater; `AdventureState::hero_list`, E08 T141a's note (2); today by id), a small build task of increment 7 with its test; (2) a map's enemy hero on the entrance of a player's own town (E10 T3c1's reading: the original's `visit_hero` 0x4A2800 sends the step to `town_visit`, which opens the town of the mover's team, no battle; TWN-VIS-002 makes it a siege; reachable only by TWN-SET-010's placement) the quirk candidate **T-29**, classified at T62's checkpoint. Not chosen: (1) as a small task right after T61, before the survey.
237. *Agent's calls (change freely):* the design note's Part I in `E09-design.md`, its sections numbered from §121 (decisions 40, 67, 102, 164, 199); the survey `docs/rules/surveys/E09-hero-buildings.md`; the experiment batch TWN-7; T62's cut decided at its start; TWN-SMT-001 and TWN-TRF-001 stay `implemented` (no row of batch TWN-6 played them) and TWN-VEW-005 enters `implemented` (no row read a view), as TWN-GLD-007 and TWN-VEW-004 (decision 199); the inbox's notes that increment 6 acted on or that only inform archived (`QUEUE-ARCHIVE.md`), the Lighthouse's, the Necromancy's and the Cover of Darkness's kept for increment 7, the Grail building's (CLT-Q40) for 8; E10 T1b's note's "your increment 7" for Town Portal's team list read as 8 (decision 197); the AI lane's inbox told the upgrade's home.
238. **T62 then T63 in one session, sub-agents two at a time** (the user at T62's start, `AskUserQuestion`: "T62, then T63"; "Two at a time"): the survey's narrow jobs (each group of buildings' code reading, the creature upgrade's, T-29's, VCMI, the wiki, the census, a second look at the deciding claims) done by sub-agents, at most two running at once, each writing a notes file outside the repository that the session merges; the checkpoint `TWN-Q39`; then T63 in the same session once the checkpoint is answered. Not chosen: T62 alone (recommended); T62a (the buildings for heroes and the map) alone, the upgrade, the census and the checkpoint in a T62b; up to four sub-agents at once.

239. **TD-32 the original's** (the checkpoint `TWN-Q39`, survey §16; recommended): the buildings visited once and the Stables serve the garrison hero, then the visitor, at the engine's triggers the Mana Vortex already has (the visit, `TownCommand::Open`, a build, a hire; the Castle Gate's in increment 8), an ally's garrison hero included; a siege's capture and a Town Portal's arrival give nothing until the next opening or visit. Not chosen: VCMI's entering hero alone.
240. **T-29: such maps refused, VCMI's fix the fallback** (the user's own option): the import refuses a map placing a hero on, or right of, the entrance of a town owned at the start by a player not of its team (TWN-SET-010 amended); wherever the state still arises (a manipulated save, another route), another team's hero on a player's own town's entrance is not its visitor (no service, gain or guild) and a step onto it is a field battle against it alone (TWN-VIS-002 amended). Not chosen: VCMI's fix alone (recommended); the engine's siege kept; the original's screen with owner tests; `fix-optional`.
241. **T-30 `fix-optional`** (recommended): `faithful` every Castle Lighthouse serves every hero, `strict-fixed` its owner's heroes only (VCMI's); the flag waits for row TWN-7-6. Not chosen: the original with no flag; fixed in every profile.
242. **TD-34 and TD-35 the original's** (recommended): the Cover of Darkness hides on each new day from day 2, before the first player's turn, then every player's objects re-reveal with team vision. Not chosen: VCMI's (day 1 too; the hidden player's own objects only).
243. **TD-36 the original's** (recommended): Necromancy without the skill is the Cloak's 0.30 alone. Not chosen: VCMI's (the Amplifier and the Soul Prison added).
244. **TD-33 the original's** (recommended), for when the handicap and the difficulty's bonus are modelled (E10, E13): the Treasury's gold outside both, the Pond's resource inside. Not chosen: VCMI's (both scaled, rounded up).
245. **The survey's agent's calls, each accepted** (asked one by one at the user's asking; survey §13.3 and §16): the marks per hero kept through re-hire; the +1 through ADV-QUIRK-13's bounded gain and the Academy with Learning; the Stables the map's flag; the Treasury trunc(G / 10) per Treasury before the income, saturating (T-32 fixed by construction); the Pond for every Pond town, neutral included, paid automatically; the Lighthouse read where the map's is, by T-30's profile; the Lookout's 20 and a neutral Cover hiding from every player; the Necromancy's towns part in the town context, read by the adventure lane (`cross-lane` at the build); the upgrade a town command for the whole stack at any time of the actor's turn, the target the town's or a type-6 specialty's, the price in 64 bits (T-31 fixed by construction); the Thieves' Guild's tie in the hero list's order; batch TWN-7's nine rows for T63.

246. **The marks as E08's object marks** (`TWN-Q40`, T63's ADR-level round; recommended): a hero's mark of a town is E08's once-per-hero object mark (`Visits`) of the town's object; no new field. Not chosen: a set of heroes in the town store; a new per-hero block.
247. **The Cover clears the teams' explored tiles** (recommended): ADR-0016's fog may lose tiles, each team told what it lost. Not chosen: a separate cover layer over a fog that only grows.
248. **The upgrade a one-shot town command** (recommended): `TownCommand::Upgrade { town, army, slot, target }`, as `BuyWarMachine`. Not chosen: a decision window as the Hill Fort's.
249. **The Necromancy's towns part a derived input** (recommended): h3-game sums the owner's towns' part and passes it to `h3_heroes::necromancy`, added only with the skill. Not chosen: an effect on the owner's heroes.
250. *Agent's calls (change freely but where `TWN-Q41` decides):* the design note's Part I from §121 with its eight calls (§121: one visit for the town's buildings in the original's branch order; roles, not factions; one value for the map's and the town's Stables and Lighthouse; the Lighthouse's towns part a derived per-player value in the adventure state; the Pond in the town store; the Cover's hide after the day's town work with E08's re-reveal; the upgrade's listing with the town's target; T-29's fallback in the adventure's visitor); the five drafts `docs/lanes/town/adr-drafts/*-increment-7.md`; rules TWN-HBL-001, TWN-ONC-001, TWN-STB-001, TWN-TRS-001, TWN-PND-001, TWN-LHT-001, TWN-SGT-001, TWN-COV-001, TWN-NEC-001, TWN-UPG-001, TWN-VEW-006; quirks `TWN-QUIRK-24` to `-27`; stubs `TWN-STUB-23`, `-24`.

251. **The cut as written** (`TWN-Q41`, T63's checkpoint; recommended): T64 batch TWN-7, T65 `shared/` (the drafts applied with T64's verdicts, `TWN-QUIRK-24`'s flag), T66 the town part v11, T67 the visit (the buildings visited once, the Stables; T-29 and the tie), T68 the week's economy (the Treasury, the Pond, the Lighthouse), T69 vision and Necromancy (the Lookout's reveal at the build, the Cover, the Amplifier), T70 the upgrade, T71 the map, the replays, the census and the benchmarks, T72 the audit (design note §138), each task's cut confirmed at its start. Not chosen: the builds before the batch.
252. **The exit criteria as written** (recommended): design note §139's twelve.
253. **The env's 14 `TOWN_UPGRADE` entries** (recommended): one per row and slot of a town, the town's target; the action encoding v27. Not chosen: fewer, coarser entries.
254. **The five drafts and T63's agent's calls accepted** (recommended): `docs/lanes/town/adr-drafts/{0028,0017,0016,0015,0013}-increment-7.md`, applied by T65 with T64's verdicts; decision 250's calls. Not chosen: the calls one by one.
255. **T64 then T65 in one session, T64 whole** (the user at T64's start, `AskUserQuestion`; recommended): batch TWN-7's nine rows in one batch (specs grouped by set-up), then the `shared/` task with its verdicts; `cross-lane` consented in `h3-experiment` and `docs/experiments/README.md` (none was needed); sub-agents two at a time. Not chosen: T64 alone; T64 and T66 in parallel (T66 ahead of T65, against decision 251's order); T64a rows 1 to 5, T64b rows 6 to 9.
256. **T66 whole, one pull request** (the user at T66's start, `AskUserQuestion`; recommended): the town part v11 in `h3-towns` and `h3-pack-towns` with the synthetic pack, the gap-fill and the harvest into the three original packs (`h3-harvest`, the battle lane's: `cross-lane`), the goldens' town hash moved once. Not chosen: T66a the part, T66b the harvest and the packs (the goldens re-hashed twice).
257. **The original's building ids folded into T66** (the user, the same round; recommended; the AI lane's offer at AI-Q46): a building's `original_id` in the part v11, harvested, the synthetic pack's by hand, so one part version and one re-hash; the AI lane's E31 T3c starts from it (its inbox told). Not chosen: left to the AI lane's T3c (the part v12, the goldens re-hashed again).

258. **T67 cut in two, T67a this session** (the user at T67's start, `AskUserQuestion`; recommended): T67a the visit (the buildings visited once and the Stables in `town::buildings` at the Vortex's triggers, E08's marks, the gains and levels, the opening's listing) in one pull request; T67b (T-29's refusal and fallback, the Thieves' Guild's tie) next, in its own. Not chosen: T67a then T67b in one session; T67 whole; T67b first.
259. **T67b whole, one pull request** (the user at T67b's start, `AskUserQuestion`; recommended): the import's refusal (map import v31), the fallback in the adventure's visitor (`AdventureState::visits_town` in `town_visitor`, `besieges`, `town_visit`) and the Thieves' Guild's tie, `cross-lane`. Not chosen: T67b1 (the tie and the refusal) now and T67b2 (the fallback) later; the fallback first.
260. **T67c, then T68 in three, T68a this session** (the user at T67c's start, `AskUserQuestion`; recommended): T67c the view oracles' waiting level-ups in its own pull request; T68a the Treasury (no state version) in a second; T68b the Pond (the town state v5, its view, the replays re-recorded) and T68c the Lighthouse (the adventure state v32) later, each its own. Not chosen: T67c alone; T67c with the Treasury and the Pond.
261. **T68b whole, one pull request** (the user at T68b's start, `AskUserQuestion`; recommended): the Pond's week in the town record (the town state hash v5, the game state hash v44, v45 after E10 T10a2a took v44), its draw and payment, the owner's view and the wire (protocol v95, v97 after the adventure lane took v95 and v96), the goldens re-recorded, `cross-lane`; T68c the next session. Not chosen: T68b1 (the state, the draw, the payment) and T68b2 (the view and the wire); T68b with T68c.
262. **T68c whole, one pull request** (the user at T68c's start, `AskUserQuestion`; recommended): each player's towns' sea points in the adventure state (the adventure state hash v32), counted by the game at the new game, a build and a capture by `TWN-QUIRK-24`'s profile and read with the map's Lighthouses, `TWN-QUIRK-24`'s ledger entry, the goldens re-recorded, `cross-lane`; T69 the next session. Not chosen: T68c then T69a (the Lookout's reveal at the build) in a second pull request; T68c1 (the state, the reads, the hash) and T68c2 (the game's counts and the profile), two re-recordings.
263. **The hygiene property's guild flake fixed in #1345** (the user, after its second CI run failed on it, `AskUserQuestion`; recommended): `h3-map`'s `view.rs` gives the hygiene test's map no Mage Guild (`guildless`), the inbox's seeds added as regression cases; `cross-lane` (the adventure lane's test file). Not chosen: the same fix in a pull request of its own first; re-running the job.
264. **T69 in two, T69a this session** (the user at T69's start, `AskUserQuestion`; recommended): T69a the Lookout's reveal at the build (TWN-SGT-001) and the Necromancy's towns part (TWN-NEC-001), two small derived reads in one pull request, `cross-lane` (the adventure's reveal, `h3_heroes::necromancy`, the battle's end, the computer's reads); T69b the Cover of Darkness whole (TWN-COV-001: the fog's hide, `TilesHidden`, the re-reveal, the protocol's fold and the server's projection, the bench) in a later session, cut again at its start if it needs it. Not chosen: the Lookout with the Cover (the vision part) first; three pull requests; T69 whole.
265. **The computer's artifact values read the towns' part too** (the user at T69's start, `AskUserQuestion`; recommended): the original's `hero_necromancy_power` adds the towns for every caller, so the computer's Necromancy room (`computer/artifacts.rs`, the AI lane's) takes them with the battle's end and the fight's estimate (design §130 named only those two); the AI lane told in its inbox. Not chosen: 0 there, left to the AI lane.
266. **T69b whole, one pull request** (the user at T69b's start, `AskUserQuestion`; the agent recommended two): the town part's Cover and sight radii, the adventure's hide and re-reveal with `TilesHidden` (a count, to the team), the new-day hook, the reveal's lost parts and the fold's drop on the wire (protocol v99), the bench, `cross-lane`; T70 next. Not chosen: T69b1 the engine with the event mapped, then T69b2 the projection and the fold; three pull requests.

267. **T70 whole, one pull request** (the user at T70's start, `AskUserQuestion`; the agent recommended T70a, the command, the listing, the wire and the word, now and T70b, the env's 14 entries, later): `TownCommand::Upgrade` with its refusals and price, the listing, the wire (protocol v101), the word (replay format v34), the env's 14 `TOWN_UPGRADE` entries (encoding v27), `cross-lane`; T71 next. Not chosen: T70a now and T70b later; T70a and T70b both this session. *Agent's calls (change freely):* design §131's single refusal for the army, `NotOwner` (an own town's visitor row without the actor's visitor too); `EmptySlot` for a slot past the army's; the price saturated to 32 bits above any treasury; the env's target the town's, read back by the decode; the upgrades listed after the transformations; `h3_towns::serves_garrison` in place of `may_transform` and the upgrades read with the services (one lookup of the record).
268. **T71 in three, T71a and T71b this session in one pull request** (the user at T71's start, `AskUserQuestion`; recommended): T71a the census (survey §1's counts pinned as the original-data step's checks: the twelve buildings at the start, the upgradable stacks, no T-29 map refused), T71b the plans' properties (hero towns among the service towns, a cover test counting the gains, the Ponds' draws, the hides, the upgrades of both armies and the war machines), `cross-lane` (the adventure lane's `h3-map` plans and census), no engine change and no version; T71c the hero buildings' map, its scripted replays, the goldens' counts and a workload, next. As increment 6's T60a to T60c. Not chosen: T71c first; T71a alone; T71 whole. *Agent's calls (change freely):* the hero towns appended to `SERVICE_TOWNS`, drawn by the properties in one draw of two beside the trades' kinds and by their own cover test, the trades' cover test keeping its draws (`TRADE_KINDS`); each visited, with its level-1 upgraded dwelling and a stack of the base creature in both armies; the census's three readings that differ from the survey's text pinned as read (the survey's notes).
269. **T71c whole, one pull request** (the user at T71c's start, `AskUserQuestion`; the agent recommended two: T71c1 the map with the visit's and the week's replays, T71c2 the Cover's and the upgrade's replays with the workload): a new map `e09-heroes-36.h3m` with every town its replays need, five scripted replays (the gains at each trigger, the week's Stables, Treasury and Ponds, the Lighthouse, the Cover, the upgrade of both armies), the goldens' counts in `h3-protocol` and `h3-server`, the workload `legal-heroes-36`, `cross-lane` (the adventure lane's `h3-map` tests, fixtures, replays and benchmarks, the server lane's counts). Not chosen: two parts; the map and every replay now, the workload later. *Agent's calls (change freely):* a new map, not the trades map's (a change there re-records its eight replays), its buildings to build in the replays left unbuilt (the Order of Fire, the Lighthouse, the Cover: a standing Cover or Lighthouse would act in every replay of the map); the Stables and the week's economy in one replay (both run to day 8); the workload the listing's (T60c's kind), where the opening's marks and the upgrades' offers have something to find.

### Tasks (outline; queue entries in `docs/lanes/town/QUEUE.md`, each task's cut confirmed at its start)

- **T61** the audit of increment 6's exit criteria, its closure, this refinement. Done 2026-12-01 (decisions 233–237; `E09-log.md`).
- **T62** the survey with its checkpoint (`TWN-Q39`; decisions 235, 236). Done 2026-12-01 (decisions 238–245; `E09-log.md`; survey `E09-hero-buildings.md`).
- **T63** the ADR amendment drafts, the design note's Part I, the cut and the exit criteria (decision 235). Done 2026-12-01 (decisions 246–254; `E09-log.md`; design note Part I §121 to §140).
- **T64** batch TWN-7 (nine rows). Done 2026-12-01 (decision 255; `E09-log.md`; survey `E09-hero-buildings.md` §14.1: every row as read, T-30 confirmed).
- **T65** `shared/`: the drafts applied, `TWN-QUIRK-24`'s flag. Done 2026-12-01 (decision 255; `E09-log.md`; the flag `QuirkFlag(73)`).
- **T66** the town part v11. Done 2026-12-01 (decisions 256, 257; `E09-log.md`; TWN-HBL-001 `verified`; the part v11 with the original ids; the goldens' town hash 0x6aa94436113460aa).
- **T67a** the visit: the buildings visited once and the Stables at the Vortex's triggers, the opening's listing. Done 2026-12-02 (decision 258; `E09-log.md`; TWN-ONC-001, TWN-STB-001 `verified`).
- **T67b** T-29's refusal and fallback, the Thieves' Guild's tie. Done 2026-12-02 (decision 259; `E09-log.md`; `TWN-QUIRK-25` entered; map import v31).
- **T67c** the view oracles' waiting level-ups (T67a's two level-ups of one player in one command). Done 2026-12-02 (decision 260; `E09-log.md`; no rule or version).
- **T68a** the Treasury. Done 2026-12-02 (decision 260; `E09-log.md`; TWN-TRS-001 `verified`; `TWN-QUIRK-27` entered, `TWN-STUB-24` registered).
- **T68b** the Pond. Done 2026-12-02 (decision 261; `E09-log.md`; TWN-PND-001 `verified`; town state hash v5, game state hash v45, protocol v97).
- **T68c** the Lighthouse. Done 2026-12-03 (decision 262; `E09-log.md`; TWN-LHT-001 `verified`; `TWN-QUIRK-24` entered; adventure state hash v32).
- **T69a** the Lookout's reveal at the build, the Necromancy's towns part. Done 2026-12-03 (decisions 264, 265; `E09-log.md`; TWN-SGT-001 `implemented`, TWN-NEC-001 `verified`; no state version).
- **T69b** the Cover of Darkness. Done 2026-12-03 (decision 266; `E09-log.md`; TWN-COV-001 `verified`; protocol v99; no state version).
- **T70** the upgrade. Done 2026-12-03 (decision 267; `E09-log.md`; TWN-UPG-001 `verified`; `TWN-QUIRK-26` entered, `TWN-STUB-23` registered; protocol v101, replay format v34, action encoding v27).
- **T71a** the census, **T71b** the plans' properties. Done 2026-12-04 (decision 268; `E09-log.md`; no rule, version or golden moved).
- **T71c** the map, its replays, the goldens' counts, a workload. Done 2026-12-04 (decision 269; `E09-log.md`; no rule or version; the goldens 155 → 160).
- **T72** the audit of the exit criteria (design note §139), increment 7 closed, increment 8 refined. Done 2026-12-04, whole (decision 270): the twelve criteria hold; criterion 2's gap (the mark kept through dismissal and re-hire, tested nowhere) closed by a test; the section moved here; increment 8 refined (decisions 270–275; `E09-log.md`).

## Increment 8 — travel and the Grail

Refined with the user on 2026-12-04 (T72; `TWN-Q42`, asked after the audit with a first look at the increment's ground); its survey T73's checkpoint `TWN-Q43` (decisions 276–281); its design T74's checkpoints `TWN-Q44` and `TWN-Q45` (decisions 282–291; design note Part J, §141–§160; the drafts `docs/lanes/town/adr-drafts/*-increment-8.md`). Built like increments 1 to 7: commands, validation, events, observation, the env, replays and the gates grow with the content. The audit of increment 7's exit criteria is in `E09-log.md` (T72).

**The ground at the refinement** (T72's first look; detail in `E09-log.md`): Town Portal is in the pack (spell 9) but not cast on the map (`ADV-STUB-20`); the Castle Gate (the Inferno's building 22) is data only; the import keeps the Grail (class 36: 21 on 21 shipped maps) and the Obelisks (class 57: 1 051 on 127 maps) as untyped footprints; no puzzle map and no dig (the Hole, class 124, is placeable); the Grail building (26) is refused (`TownCommandError::Grail`), its effects built but the Colossus' and the Spirit Guardian's morale and luck (CLT-Q40's note), the Grail victory's ban elsewhere (`TWN-STUB-2`) and the finder (`ADV-STUB-23`). Waiting on it: E10's goals 4 (the Grail) and 10 (the transport at Town Portal's arrival), the Thieves' Guild's obelisks row (`TWN-STUB-17`), the AI lane's AI-STUB-15, -17, -20, -22 and -32. No rule yet for the Obelisks, the puzzle map, the dig, the Town Portal spell or the Castle Gate.

### Decisions at the refinement (2026-12-04, the user; TWN-Q42)

270. **T72 whole, with sub-agents** (the user at T72's start, `AskUserQuestion`: "No cut, use subagents efficiently as needed"; the agent recommended T72a, the audit and the closure, now and T72b, this refinement, later): the audit with criterion 2's gap closed by a test, the closure and this refinement in one pull request, the README's row in a `shared/` pull request, as T61 (decision 233). Not chosen: T72a now, T72b later; the audit alone first.
271. **Travel and the Grail one increment** (recommended): Town Portal, the Castle Gate, the Obelisks with the puzzle map, the Grail's place on the map, the dig and the Grail's building with its missing effects, with one survey and checkpoint, built in rounds: travel first, then the Obelisks, the puzzle map and the dig, then the Grail's building. Not chosen: two increments (8 travel, 9 the Grail); the Grail's rounds before travel.
272. **An increment 9 for the inbox's other town rules, then E09 ends** (recommended): the computer's market lot as a `faithful` quirk (AI-Q47), a computer-only team's build every second day below Hard (E31 T3c's note, CPU-TWN-011's stand-in), the computer's artifact exchange in its own town (AI-Q50, a rule to decide), the town's name drawn by the engine at the new game (MCL-Q67), E18's count rows CT-66 to CT-85 with CT-1, E14 T7e's RoE Conflux start for review; refined at increment 8's audit; E09 closes with it. Not chosen: small tasks before increment 8's survey; inside increment 8's rounds.
273. **The first round as before** (recommended): a survey (T73: the code reading of `Heroes3.exe` for each feature, VCMI and the wiki compared, a census of the 160 shipped maps' Obelisks, Grails and Infernos) with its checkpoint, then the ADR amendment drafts with the design note's Part J, the cut and the exit criteria (T74), accepted before anything is built, as increments 1 to 7 (decisions 7, 100, 163, 198, 235). Not chosen: the survey and the design in one task with one checkpoint.
274. **The town lane builds the map side, `cross-lane`** (recommended): Town Portal's cast, the Obelisks, the dig and the puzzle map, in the adventure lane's crates outside the town modules, in `cross-lane` pull requests with the user's consent confirmed at each task's start and the adventure lane's inbox told, as increment 7's builds (decisions 258 to 269). Not chosen: the adventure lane building the map side from its inbox.
275. *Agent's calls (change freely):* the design note's Part J in `E09-design.md`, its sections numbered from §141 (decisions 40, 67, 102, 164, 199, 237); the survey `docs/rules/surveys/E09-travel-grail.md`; the experiment batch TWN-8; the inbox's notes that increment 7 acted on or that only inform archived (`QUEUE-ARCHIVE.md`: E10 T3a, T3c1, T3c2, T4, T7, T10b1b, E31 T3d, E14 T1c2); kept for increment 8: E10 T1b's and T10b2's Town Portal (the team's list, goal 10 at the arrival), E10 T5's GAM-1-4, E10 T8b's finder, E31 T1b's row 5 (the Castle Gate), E31 T2k's building 26 cost, CLT-Q40's morale and luck; for increment 9: E31 T3a, T3c, T3f, T4b, E18 T6, E24 M5 T4c, E14 T7e; the server lane's `TWN-STUB-13` note and the client lane's API note stay standing.

276. **T73 whole, sub-agents two at a time** (the user at T73's start, `AskUserQuestion`; the agent recommended T73a, travel and the census, now and T73b, the Grail's half with the checkpoint, later, and sub-agents one at a time): the readings, VCMI, the wiki and a second look at the deciding claims by sub-agents, each a narrow job writing a notes file the session merged, at most two at once; the census by the session; the checkpoint `TWN-Q43` at the end. Not chosen: T73a and T73b; the Grail's half first; three parts by the build's rounds; sub-agents one at a time or none.

277. **The disputes TD-37 to TD-48 the original's** (the checkpoint `TWN-Q43`, survey §12.1; recommended): Town Portal's arrival without a town visit, its mastery with the ground, its refusals and its nearest town (the level ignored, the first in town order); the Castle Gate without a victory test; the Obelisks' cap of 48; the puzzle's count, order and view; the Grail's place (no Grail without an object and obelisks, the box, the margins, the low byte); the Grail's building (the visitor else the garrison hero, the ban, the Colossus and the Spirit Guardian once per hero); the Grail never taken by a battle's winner. Batch TWN-8's rows check TD-40, TD-43, TD-44 and TD-47. Not chosen: one by one.
278. **T-34 fixed in every profile** (recommended): the puzzle a pure function of the state; its walk's and its view's seeds local, never the game's streams. Not chosen: `fix-optional`.
279. **T-35 `fix-optional`** (the user's choice; the agent recommended `faithful`): `faithful` the original's Castle Gate, which sends the town's visitor whoever owns it (an ally's hero), `strict-fixed` the visitor's owner's only (VCMI's); the flag waits for row TWN-8-4. Not chosen: `faithful`; fixed in every profile.
280. **T-36 `faithful`** (recommended): the Grail sold at the Artifact Merchants for 1 unit or sacrificed at the Altar for nothing, as the original. Not chosen: refused in every profile.
281. **The survey's agent's calls accepted** (recommended; survey §12.3): Town Portal the map cast's binding of spell 9; the Castle Gate a one-shot town command; the Obelisks' marks a byte of colours per obelisk in the adventure state; the puzzle a projection from pinned tables; the Grail's place drawn at the new game from the setup's stream; the dig a hero command adding a Hole; the Grail's building by the hall with the ban and the morale and luck once per hero; the Thieves' Guild's row 5; the Grail never captured; batch TWN-8 before the builds that rest on it. T-37 and T-38 fixed by construction, T-41 `faithful`; T-39 and T-40 classified at T74 with rows TWN-8-5 and -6. Not chosen: the calls one by one.

282. **T74 whole, sub-agents two at a time** (the user at T74's start, `AskUserQuestion`; the agent recommended T74a, the ADR-level round and the drafts, now and T74b, Part J, the cut and the exit criteria, later, and one sub-agent at a time): two read-only reports of the engine's ground, the session's ADR-level round and Part J, two writers of the drafts from Part J, the checkpoint `TWN-Q45`. Not chosen: T74a and T74b; the design first and the cut later; one sub-agent at a time or none.
283. **The Grail's place static, the rest dynamic** (`TWN-Q44`; recommended): the Grail's tile drawn in the adventure's new game from the setup stream and kept in the static map; its presence and the obelisks' colour bytes in the adventure state; a dug Hole an added object as the creature month's monsters; the adventure state hash bumped once. Not chosen: one Grail block in the adventure state with a dug-tile layer; the Grail in the game state.
284. **The puzzle masked by the pieces; the Grail's exact place never disclosed** (`TWN-Q44`; the user's addition to the recommended option: "It can only be inferred"): the count and the uncovered pieces always, the terrain and objects under the uncovered pieces only, never the Grail's tile (no mark drawn, even with every piece uncovered), on the wire and in the env's observation; T-41 does not arise. Not chosen: the whole puzzle to its viewer; the count and the pieces only. *Amended 2026-12-17 (MCL-Q223 (3), the user; E24 M6 T6c1a, GAM-RUM-004): the tavern's rumour tells the buried Grail's region of the map's thirds and its level, or its tile's terrain, as the original; never its tile (`TWN-STUB-25` lifted).* *Amended 2026-12-29 (MCL-Q557 (a), the user; E24 L8, protocol v171): the pictures are told of every view tile an uncovered piece touches, as the original draws them, each object on it whole, so also where an object's other cells lie under covered pieces, and for a touched tile off the map the frame of the map's edge (this one named to him after his answer, in the pull request of ADR-0016's amendment); the tiles' codes stay the centres'. Never the Grail's tile nor the view's place, as before.*
285. **T-39 fixed by construction** (`TWN-Q44`; recommended): the engine has no hero screen; an artifact move changes neither the points nor the day's maximum; row TWN-8-5 recorded. Not chosen: `faithful` (an artifact move rewriting the maximum); `fix-optional`.
286. **T-40 `faithful`** (`TWN-Q44`; recommended): the Grail kept by a defeated hero's record and returned at a re-hire by any player; row TWN-8-6 confirms, else the build follows the row. Not chosen: the Grail lost with its hero.
287. *Agent's calls (change freely but where `TWN-Q45` decides; design note §141):* Town Portal the map cast's sixth behaviour with the destination's entrance as its target; the Castle Gate `TownCommand::CastleGate { town, target }`; roles `castle_gate`, `morale`, `luck`; the core's artifact flag `grail`; the Obelisk a kind, the Grail object read into the setup; the Grail's draws last on the setup stream; the puzzle's count pinned and its generators local; the puzzle's view view-local (no map coordinate of its origin); the dig `AdventureCommand::Dig`; the Grail's building through `TownCommand::Build`; the Colossus' and the Spirit Guardian's +2 a derived input; the env's 24 entries (v28).
288. **The cut T75 to T85** (`TWN-Q45`; recommended; design note §158): batch TWN-8 (T75), the `shared/` task with the drafts, the core's `grail` flag and T-35's flag (T76), the parts and the import (T77a, T77b), travel (T78 Town Portal, T79 the Castle Gate), the Obelisks and the Grail's place (T80), the puzzle (T81), the dig (T82), the Grail's building and the Grail (T83), the map, its replays and the census (T84), the audit (T85); each task's cut confirmed at its start. Not chosen: the builds before the batch; fewer, larger tasks.
289. **The twelve exit criteria of §159** (`TWN-Q45`; recommended). Not chosen: the census's checks left out of the closure.
290. **The env's 24 entries** (`TWN-Q45`; recommended; §154): Town Portal the cast's sixth code (the stride 5 → 6 moving every later entry by 8), the Castle Gate one entry per hero slot with the destination in the tile head (an ally's visitor not the env's), the dig one per hero slot; the action encoding 27 → 28. Not chosen: Town Portal appended as a block of its own, no entry moving.
291. **The five drafts and T74's twelve calls accepted** (`TWN-Q45`; recommended): with call 8's reading of decision 284, the puzzle's view tiles by their place in the view, never the map coordinates of its origin. Not chosen: the view with its origin's coordinates (the mark still withheld).
292. **T75 whole** (the user at T75's start, `AskUserQuestion`; three parts by set-up recommended): batch TWN-8's eight rows in one task, as T64 (sub-agents two at a time: parts a and b side by side, then c). Not chosen: three parts by set-up (travel; the Obelisks and the puzzle; the Grail), each its own task; two halves (rows 1 to 4, rows 5 to 8).
293. **`cross-lane` for the experiment maps** (the user at T75, `AskUserQuestion`; recommended): `h3-map`'s writer takes the Grail (36, written with its radius 0) and the Obelisk (57, no body) among its plain objects, `h3-experiment` places them by picture; with them (the agent's, the same kind, told in the pull request) a map town on the underground (`level`); the spec format's lines and tests. Not chosen: a pull request of its own first; no change.
294. **CI's coverage gap outside the lane fixed in T75's pull request** (the user, `AskUserQuestion`; recommended): `h3-protocol`'s `tests/game_query.rs` covers `Route::tiles`' row overflow (F4's region `wire/game/query.rs:147:58`, which failed every pull request running the full coverage), `cross-lane`; the server lane's inbox told. Not chosen: the pull request red until the server or adventure lane adds it.
295. **T76 whole, one session** (the user at T76's start, `AskUserQuestion`; the agent offered the seam T76a, the docs (the drafts, the glossary, the security lines), now and T76b, the flags and the re-hash, next session, recommending it): the ADRs, the docs, the core's `grail` flag and `TWN-QUIRK-29`'s flag with the goldens' re-hash in one `shared/` pull request (`cross-lane`: the harvester and `packs/base` the battle lane's, the replays the battle and adventure lanes', the bots' records the AI lane's, a test literal the server lane's, the artifact definitions' literals in the lanes' tests), the lane's docs in `town/e09-t76`; two sub-agents applied the drafts side by side. Not chosen: T76a now and T76b next session; the docs alone.
296. **T77a whole** (the user at T77's start, `AskUserQuestion`, `TWN-Q46`; recommended): the town part v12 in one pull request, the goldens re-hashed once, `h3-formats` and `h3-harvest` (the battle lane's) changed `cross-lane` with the user's consent, the replays' header (the adventure lane's) too; T77b (the adventure part v29, the import v33) next. Not chosen: T77a1 the three roles alone (v12), T77a2 the puzzle (v13, a second re-hash); the puzzle first.
297. **The owner's roles named `owner_morale` and `owner_luck`** (the user, `AskUserQuestion`, `TWN-Q46`; recommended): the part's `morale` and `luck` are increment 1's siege roles (standing, the siege's defender), so the Colossus' and the Spirit Guardian's (ever built, every hero of the owner, anywhere) take their own keys; a `shared/` pull request (`shared/e09-t77a`, #1480) renames them in ADR-0013, -0017 and -0028, merged before T77a's. Not chosen: `hero_morale` and `hero_luck`; the siege's roles renamed `siege_morale` and `siege_luck` (the ADRs unchanged, the siege code, the harvester, the packs and the AI lane's tests changed).
298. **T77b whole** (the user at T77b's start, `AskUserQuestion`, `TWN-Q47`; the agent recommended the map side now, the Obelisk's kind and cap with the import, and Town Portal's binding and points moved to T78 with its cast): the adventure part v29 with Town Portal bound but not castable until T78 (`ADV-STUB-20`), the Obelisk's kind and cap, and the map import v34 (v33 the map-client sub-lane's) in one session and one pull request, `cross-lane`. Not chosen: the map side now and Town Portal's data at T78 (part v30 there); the part now and the import next session.
299. **The Grail object in `MapSetup::grail`** (the user at T77b, `AskUserQuestion`, `TWN-Q48`; recommended): the static map's setup input, which reaches the adventure as `AdventureSetup::map` (four literals), with ADR-0015's and ADR-0016's lines fixed by `shared/e09-t77b` (#1488), merged first. Not chosen: `AdventureSetup::grail` as the ADRs named it (`GameSetup` and `AdventureSetup` both, about a hundred literals across the lanes).
300. **T78 split, one branch, one pull request** (the user at T78's start, `AskUserQuestion`, `TWN-Q49`; the agent recommended T78a and T78b): T78a the cast (the refusals, the destination by mastery, the cost, the arrival with the learning and goal 10's moment, the listing and the plans' oracles, the protocol's new refusals, v116) with the env's entries passing Town Portal over behind `ADV-STUB-20`; T78b the env's sixth cast code (`AdventureSpell::ALL`, the stride 5 → 6, the action encoding v28, `python/`'s constants) with the stub lifted. **The user's own:** one branch `town/e09-t78`, pushed at T78a's end without a pull request; T78b continues it and opens the one pull request (`cross-lane`) at its end. `cross-lane` consented (`h3-adventure` and `h3-game` outside the town modules, `h3-map`'s plans, `h3-protocol`, `h3-sim`, `python/`). Not chosen: T78 whole; a split by layer (the adventure's half first).
301. **T79 split, one branch, one pull request** (the user at T79's start, `AskUserQuestion`, `TWN-Q50`; recommended): T79a the command (`TownCommand::CastleGate`, the refusals in order, the arrival with the learning and the visit, `TWN-QUIRK-29`'s flag, the listing and the plans' oracle, the protocol v117, TWN-CGT-001) with the env passing the gate over; T79b the env's eight entries (the action encoding v29). T79a pushed to `town/e09-t79` without a pull request; T79b continues it and opens the one `cross-lane` pull request, as T78. The replay word `town gate` (format v37) went with T79a's wire (the lane's trap: a command on the wire takes its word in the same pull request). Not chosen: T79 whole; T79a with its own pull request.
302. **The two coverage regions of the E12 T2 note in a pull request of their own** (the user at T79's start, `AskUserQuestion`, `TWN-Q50`; recommended): `town/e09-coverage` (#1505), lane-only, a unit test each in `h3-game`. Not chosen: inside T79's branch; later.
303. **T80 split, one branch, one pull request; the marks in the flags** (the user at T80's start, `AskUserQuestion`; both recommended): T80a the Obelisks (the static map's numbering, the marks, the visit and `ObeliskVisited`, `TWN-QUIRK-32`, the adventure state v33, the event on the wire, the Thieves' Guild's row 5, the replays re-recorded); T80b the Grail's place (the diggable test at the new game, the draw after the Merchants', the static place, the presence, `TWN-QUIRK-31`, `TWN-STUB-25`). T80a pushed to `town/e09-t80` without a pull request; T80b continues it and opens the one `cross-lane` pull request, as T78 and T79. The marks a byte per numbered obelisk in the existing flags block (beside the keys and the kind marks, none until the first mark), not a block of their own: no new field of `AdventureState`, so a fork costs nothing more (the lane's trap). The view's obelisk count waits for T81's puzzle view (the event changes no view now). Not chosen: T80 whole; T80a split by layer; the marks in a block of their own.

304. **T81 split, one branch, one pull request; the half-shown column at its shown half's centre** (the user at T81's start, `AskUserQuestion`; both recommended): T81a the projection in the engine (the count, the walk, the pieces, the view's origin and its masked view-local tiles, the obelisk count v of n; TWN-PUZ-001, -002, `TWN-QUIRK-28`; the projection's cost measured), pushed to `town/e09-t81` without a pull request; T81b the wire (the protocol, the server's projection with the map's pictures) and the env's observation, continuing the branch and opening the one `cross-lane` pull request, as T78 to T80. The view's last column, half shown (576 to 592 of 608), is tested at the centre of its shown part, 584: what a player of the original sees of it. Not chosen: T81 whole; three parts (the count and the pieces, the view and its mask, the wire and the env); the half-shown column left out.
305. **T81b split, one branch, one pull request; the env's puzzle on request, the count in every observation** (the user at T81b's start, `AskUserQuestion`; both recommended): T81b1 the count and the query (the viewer's Obelisk count v of n in the engine's `GameObservation` and the wire's, a marking `ObeliskVisited` folded as one more; `GameQuery::Puzzle` answered by the engine's projection, each view tile by its place as covered, off the map or the terrain's handle; the env's `AdventureEnv::puzzle`; protocol v123), pushed to `town/e09-t81`; T81b2 the session's pictures for the shown tiles (the terrain pictures, the non-flat objects drawn there by their place in the view, their templates) and the branch's one `cross-lane` pull request. The env builds the projection on request and keeps nothing (no state, nothing to fork): it changes only with the count, which every observation holds, so an agent asks again when that moves. Not chosen: T81b whole; the engine and the env first, the whole wire second; the projection cached in the env and rebuilt on a change of the team's marks.
306. **T81b2: the original's decoration only, a field of `Puzzle`, mask tiles and anchor for now** (the user at T81b2's start, `AskUserQuestion`): the code reading at the task's start found that the original's puzzle map draws only the decoration (classes 114 to 161 but the Hole, 124, and 139 to 146, the river deltas; not flat: `view_objects_pass` 0x410E6A and `view_objects_shadow_pass` 0x411806 under `puzzle_view` 0x6989F4), never a town, a mine, a monster, a hero or a boat, where the queue entry assumed every non-flat object; the user chose the original's (recommended): such objects never leave the map, so no object added in play is ever drawn (T82's Hole neither). The pictures go on the wire as `Puzzle::pictures` (`PuzzlePictures`: the shown tiles' terrain pictures as a palette and an index per view tile, the templates used, each object `[column, row, template]` by its anchor's place in the view; empty from the engine alone and a session without pictures), protocol v124 still (one pull request with T81b1). A decoration counts as on a tile in sight by its masks' tiles and its anchor, as the session's regular view tells scenery; the user: **to be made exact as the original later** (the picture's `.msk` cells), here and on the regular map (`TWN-STUB-26`; the map-client lane's inbox). The view's place on the map is `h3_game::puzzle_origin`, the server's alone. T81b2 whole this session (the pictures and the branch's pull request). Not chosen: every non-flat object; the pictures beside `Puzzle` in the answer; the whole 8 × 6 template box; the pictures alone, the pull request later.
307. **T82's cut: T82a the command, T82b the env's entries** (the user at T82's start, `AskUserQuestion`; `cross-lane` consented): T82a on `town/e09-t82` (the adventure's `Dig` with its four refusals, the dug Hole an added object, the find, `grail_finder`, `Dug`, the listing, the plans, the wire v127 (#1546 took v126) and the replay word `dig`, format v39), pushed without a pull request; T82b the env's eight `DIG_BASE` entries (the action encoding the next), the branch's one `cross-lane` pull request (recommended, as T79's decision 301). Not chosen: T82a1 (the command and the Hole) and T82a2 (the find, the listing, the plans); T82 whole. *Agent's calls* (change freely): the dig `town/dig.rs` in both crates; the four checks in the adventure in the original's order (the backpack read from the hero's details and the core's parameters, so no split with the game); the dug Hole of the part's first Hole type (none in a part without one), drawn on its one tile, its tile's hole the live tile's (`added_live`), `check_added` taking it; `Dug { hero, hole, at, found, team }` to the Hole's viewers, `found` to the team (the client's fold adds the Hole and the tile's hole); the game's finder after the outcome, from the presence before and after; the listing after the revisits (`AdventureState::diggers`); the env's rollout leaves the listed digs out of its draw until T82b (decision 56's way), so no random game moves; no draw for the Hole (the original's animation phase is a picture's).
308. **The dig on a hidden event's tile: the original's** (`TWN-QUIRK-35`; the user at T82a, `AskUserQuestion`, recommended): an event's tile is not diggable whoever it fires for, so the refusal and the listing tell of an event under the hero before it fires, as the landing's refusal does (ADV-SEA-003); the events' property test (`h3-game`'s `events.rs`) exempts the dig on the event's tile. Not chosen: a dig that ignores events (no leak, the original's corner changed).
309. **T83's cut: T83a the build, the ban and the Grail elsewhere; T83b the morale and luck** (the user at T83's start, `AskUserQuestion`; recommended; `cross-lane` consented): T83a on `town/e09-t83` (TWN-GRB-001 with `NoGrail`, the Grail taken, the hall's offer and the listing; the ban, `TWN-STUB-2` lifted; the capture's skip, HER-ART-004; where the original drops the loser's Grail, read and built, TWN-GRB-003; `TWN-QUIRK-30` entered with its test; protocol v130), pushed without a pull request; T83b the Colossus' and the Spirit Guardian's morale and luck (TWN-GRB-002) through `BattleBonuses` and the views, with the bench, the flag's `shared/` pull request (decision 311) and the branch's one `cross-lane` pull request. Not chosen: the build and the ban alone first (three sessions); T83 whole. *Agent's calls* (change freely): `h3_towns::buildable` and `check_build` take the input `grail` beside `holds_capitol` (the Grail's building offered free and on a day the town was built in only with it; its price none whatever the record says); the ban an input of `town_setup` (`(owned, grail_banned)`), read from the setup's victory by `h3_game`'s `town::grail_banned`; `h3_heroes::grail_place` the original's `hero_take_artifact` (the backpack first); the game's `town/grail.rs` (`carrier`, `town_carrier`, `take`, `lose`); the Grail's take before the build's events (`HeroChanged` to the hero's owner, then `TownBuilt`); the loss first in `heroes_after_battle`, the attacker's first in a draw; `TWN-QUIRK-30`'s test the Merchants' sale (the Altar's by its class, untested here).
310. **The Grail lost by the side that did not win, in every profile** (the user at T83a, `AskUserQuestion`; recommended): the reading found it in `battle_end` 0x4774A9 to 0x4774DD (before the experience and the capture: the loser's hero, both after a draw; no retreat or surrender test) and in `sim_battle_result`; the wiki agrees (a retreat, a surrender or a defeat loses it; a dismissal keeps it); batch TWN-8-6 observed the defeat. TWN-GRB-003. Not chosen: only a defeat, a retreat and a surrender keeping it (a `fix-optional` quirk).
311. **The Grail's building's hero: `TWN-QUIRK-36`, `fix-optional`, its flag in T83b** (the user at T83a, `AskUserQuestion`, two rounds; the agent recommended the original's in every profile, then no flag): `faithful` the original's (`town_grail_build` 0x5D30D0: the visitor whoever owns it, else the garrison hero, that hero alone tested, so an ally's visitor gives its Grail and hides the garrison hero's), `strict-fixed` the owner's visitor, else the garrison hero; the flag `quirk.town.grail_any_visitor` (`QuirkFlag(85)`; 86 as built at T83b, E12 T13b having taken 85) with T83b's `shared/` pull request (the registry, the harvester's profiles, `packs/base/core.toml`, the goldens re-hashed); until then the original's in every profile (`TWN-STUB-27`), both ways built and tested. Not chosen: the original's in every profile; own heroes only in every profile; the flag's `shared/` pull request this session or as a task of its own.
312. **T83b whole** (the user at T83b's start, `AskUserQuestion`; the agent recommended T83b1, the flag's `shared/` pull request with the branch reading it and `master` merged, now and T83b2, the morale and luck with the bench and the pull request, next session): the flag's `shared/e09-t83b` (#1574; `QuirkFlag(86)`, E12 T13b having taken 85), TWN-GRB-002, the branch's merge of `master` (protocol v131) and its one `cross-lane` pull request in one session, sub-agents for the re-hash and the re-recording. Not chosen: the flag first; the morale and luck first. *Agent's calls* (change freely): the bonuses `h3_heroes::BattleBonuses`' `town_morale` and `town_luck` (`TownBonus`), after the visits' effects; `h3_towns::owner_bonuses` over a derived set of the part (`owners`); `FactsInputs` holds what the player's towns give, so `of` and `is_of` take the rules; the computer's `own_sides` reads them (AI-STUB-17 narrowed to the Necromancy share's cap); `fight.rs`' simulated battle hero left without bonuses, as before.
313. **T84 whole in one session, with sub-agents** (the user at T84's start, `AskUserQuestion`; the agent recommended three parts, T84a the census now, T84b the plans, T84c the map, its replays and the workload; `cross-lane` consented with it): one branch `town/e09-t84` and one `cross-lane` pull request; the runner hands each part to one worker sub-agent in turn (A the census, B the plans' properties, C the map, its replays, the goldens' counts and the workload) and keeps the docs, the verify and the pull request. Not chosen: T84a the census alone; T84a the census and the plans with T84b the map (decision 268's cut). *Agent's calls* (change freely): the census beside T71a's in `examples/original_data.rs` with an independent diggable test and the Grail's draws replayed from known streams; the plans' travel a third part of `service_plan` after the service towns (`play/travel.rs`), the Obelisk and the Grail appended to `KINDS`, so no other cover test's draws move; TWN-GRL-001 `verified` by the census.

### Tasks (outline; queue entries in `docs/lanes/town/QUEUE.md`, each task's cut confirmed at its start)

- **T72** the audit of increment 7's exit criteria, its closure, this refinement. Done 2026-12-04 (decisions 270–275; `E09-log.md`).
- **T73** the survey with its checkpoint (`TWN-Q43`; decision 273). Done 2026-12-04 (decisions 276–281; `E09-log.md`; survey `E09-travel-grail.md`).
- **T74** the ADR amendment drafts, the design note's Part J, the cut and the exit criteria (decision 273). Done 2026-12-05 (decisions 282–291; `E09-log.md`; design note Part J, §141–§160).
- **T75** batch TWN-8 (§156; its eight rows; TWN-8-4 gates `TWN-QUIRK-29`'s flag). Done 2026-12-05 (decisions 292, 293; `E09-log.md`; survey §13.1: every row the reading's but TWN-8-6, whose Grail leaves the game with its defeated carrier, so T-40 does not arise by decision 286's terms; T-35 confirmed).
- **T76** `shared/`: the five drafts applied with T75's verdicts, the core's `grail` flag, the glossary, the security lines, `TWN-QUIRK-29`'s flag. Done 2026-12-06 (decision 295; `E09-log.md`; `shared/e09-t76`: ADR-0013, -0015, -0016, -0017, -0028 amended, the drafts removed; `ArtifactType::grail` and `Ruleset::grail_artifact`, the core ruleset hash v55, pack format v54; `quirk.town.castle_gate_any_visitor` at `QuirkFlag(83)`; the goldens re-hashed).
- **T77** the parts: T77a the town part v12 with the factions' puzzles; T77b the adventure part v29 and the import v33. T77a done 2026-12-06 (decisions 296, 297; `E09-log.md`; TWN-HBL-002; the town part v12; the puzzle view's size read: 592 × 544 from (8, 8), 19 × 17 tiles; `shared/e09-t77a` #1480, `town/e09-t77a` #1482 `cross-lane`, merged). T77b done 2026-12-06 (decisions 298, 299; `E09-log.md`; TWN-HBL-002 amended; the adventure part v29, Town Portal bound but not castable until T78; the map import v34, `MapSetup::grail`; `shared/e09-t77b` #1488, `town/e09-t77b` #1490 `cross-lane`).
- **T78** Town Portal: T78a the cast, T78b the env's sixth code (decision 300; one branch, one pull request at T78b's end). T78a done 2026-12-06 (`E09-log.md`; TWN-TPT-001 to -003; protocol v116; `town/e09-t78` pushed, no pull request). T78b done 2026-12-07 (`E09-log.md`; the action encoding v28, `ADV-STUB-20` lifted; the one pull request of `town/e09-t78`, `cross-lane`). **T79** the Castle Gate: T79a the command, T79b the env's eight entries (decision 301; one branch, one pull request at T79b's end). T79a done 2026-12-07 (`E09-log.md`; TWN-CGT-001, `TWN-QUIRK-29`'s entry; protocol v117, replay format v37; `town/e09-t79` pushed, no pull request). T79b done 2026-12-07 (`E09-log.md`; the action encoding v29; the one pull request of `town/e09-t79`, `cross-lane`).
- **T80** the Obelisks and the Grail's place: T80a the Obelisks, T80b the Grail's place (decision 303; one branch, one pull request at T80b's end). T80a done 2026-12-08 (`E09-log.md`; TWN-OBL-001, `TWN-QUIRK-32`, TWN-TAV-008 amended, `TWN-STUB-17` lifted; the adventure state v33, protocol v120 at the merges). T80b done 2026-12-08 (`E09-log.md`; TWN-GRL-001, `TWN-QUIRK-31`, `TWN-STUB-25` registered; the place and presence under v33; the pull request `cross-lane`). **T81** the puzzle: T81a the projection, T81b the wire and the env's observation (decision 304; one branch, one pull request at T81b's end). T81a done 2026-12-08 (`E09-log.md`; TWN-PUZ-001 `verified`, TWN-PUZ-002, `TWN-QUIRK-28`; `town/e09-t81` pushed, no pull request). T81b: T81b1 the count and the query, T81b2 the session's pictures and the pull request (decision 305). T81b1 done 2026-12-08 (`E09-log.md`; TWN-VEW-007 entered; protocol v125; pushed, no pull request). T81b2 done 2026-12-08 (decision 306; `E09-log.md`; TWN-PUZ-002 amended, `TWN-STUB-26` registered; `h3_game::puzzle_origin`, `PuzzlePictures`; the branch's `cross-lane` pull request #1543, merged).
- **T82** the dig: T82a the command, T82b the env's entries (decision 307; one branch, one pull request at T82b's end). T82a done 2026-12-08 (decisions 307, 308; `E09-log.md`; TWN-DIG-001, `TWN-QUIRK-33`, `TWN-QUIRK-35`, `ADV-STUB-23` lifted; protocol v128 at the merge, replay format v39; `town/e09-t82` pushed, no pull request). T82b done 2026-12-09 (`E09-log.md`; the action encoding v30, the random agent draws the digs; the one pull request of `town/e09-t82`, `cross-lane`).
- **T83** the Grail's building and the Grail (round 3): T83a the build, the ban and the Grail elsewhere, T83b the morale and luck, the flag and the pull request (decision 309; one branch, one pull request at T83b's end). T83a done 2026-12-09 (decisions 309 to 311; `E09-log.md`; TWN-GRB-001, -003, TWN-SET-003 and HER-ART-004 amended, `TWN-QUIRK-30`, `-36` entered, `TWN-STUB-2` lifted, `TWN-STUB-27` registered; protocol v131 at the merge, E24 M8 T3e1 having taken v130; `town/e09-t83` pushed, no pull request). T83b done 2026-12-09 (decision 312; `E09-log.md`; TWN-GRB-002, AI-STUB-17 narrowed, `TWN-STUB-27` lifted with the flag of `shared/e09-t83b`, #1574; the branch's one pull request, `cross-lane`).
- **T84** the map of travel and the Grail, its replays, the census. Done 2026-12-09 (decision 313; `E09-log.md`; whole by sub-agents: the census of the 160 maps, TWN-GRL-001 `verified`; the plans meet Town Portal, the Castle Gate, the Obelisks, the dig and the Grail's building; the map `e09-travel-36` with five replays, the goldens 174; the workload `legal-travel-36`; `town/e09-t84`, one `cross-lane` pull request). **T85** the audit of the exit criteria (design note §159), increment 8 closed, increment 9 refined. Done 2026-12-10, whole (decision 314): the twelve criteria hold; criterion 9's gap (the Grail at the Altar, tested nowhere) closed by a test, `cross-lane` (decision 318); TWN-DIG-001, TWN-GRB-002 and -003 `verified`; the section moved here; increment 9 refined (decisions 314–319; `E09-log.md`).

## Increment 9 — the inbox's other town rules

Refined with the user on 2026-12-10 (T85; `TWN-Q51`, asked after the audit with a first look at the increment's ground). E09's last (decision 272): each rule built as increments 1 to 8 build theirs (commands, validation, events, views, the env, replays and the gates where it has them); most items are small and apart, so the first round is one task (decision 317). The audit of increment 8's exit criteria is in `E09-log.md` (T85).

**The ground at the refinement** (T85's first look at the inbox; detail in `E09-log.md`):

- *The original computer's town rules:* every player trades at the human's lot (`MarketParams::resource_lot`, ADV-MKT-002); the computer's lot (AI-Q47, `ai_market_trades` 0x42AC20; the user's answer a `faithful` quirk) is not built and the policy's trades (CPU-TRD-004) use the human's; no trade inside a dwelling's or a Refugee Camp's hire (E31 T4b, `AI-STUB-38`); one build a day for every player (TWN-BLD-004), a computer-only team's second day below Hard held by the policy's stand-in (E31 T3c, CPU-TWN-011); no artifact move between a town's two heroes outside a decision (AI-Q50, `AI-STUB-36`); the computer's Castle Gate jump past a failed purchase of building 22 and its Merchants' price trunc(cost / rate) not placed (E31 survey §3.6 rows 5 and 7; E12 decision 27).
- *The client's town facts:* nothing tells what stands on a town's boat spot (MCL-Q300); the growth's map parts (the Statue of Legion's share, the heroes' Legion pieces, the owner's dwellings) are in no view (MCL-Q303); `TownCommand::Open` learns and visits where the town screen's switch only learns (MCL-Q304); a town the map does not name has `Town.name` none and the client's own pick (MCL-Q67); `h3_adventure::town::merge` is crate-private (AI-STUB-40).
- *Review and sources:* E14 T7e's RoE Conflux start in TWN-SET-001 (an agent's call, not a reading); GAM-1-4's observation not entered on TWN-VEW-004 (E10 T5).
- *E18's town counts:* `MAX_CREATURE_LEVELS = 7`, `CREATURE_INDEXES = 14` and `Dwelling` / `Horde { level, upgraded }` in `h3-towns`, the import's nine factions, CT-1's `TOWN_GROWTH_LEVELS` in the core (survey `E18-extensions.md` §2 "town", CT-66 to CT-85; ADR-0031 point 7: a town's dwellings are lines and steps).
- *Waiting on it:* the ai lane's `AI-STUB-36`, `-38` and `-40` and the stand-ins of CPU-TWN-011 and CPU-TRD-004; the map client's for MCL-Q67, -Q300, -Q303 and -Q304; E34's and E35's eighth level and second upgrade.

### Decisions at the refinement (2026-12-10, the user; TWN-Q51)

314. **T85 whole** (the user at T85's start, `AskUserQuestion`; the agent recommended T85a, the audit and the closure, now and T85b, this refinement, next session): the audit with criterion 9's gap closed by a test, the closure and this refinement in one pull request, the README's row in a `shared/` pull request, as T72 (decision 270). Not chosen: T85a now and T85b later; T85a with the inbox's triage now, the refinement's decisions next session.
315. **Everything town-side** (`TWN-Q51`; recommended): decision 272's sketch (the computer's market lot, AI-Q47; a computer-only team's build every second day below Hard; the computer's artifact exchange in its own town, AI-Q50; the town's name drawn at the new game, MCL-Q67; E18's count rows; E14 T7e's RoE Conflux start for review) and the inbox's newer town items: MCL-Q300 (the ship on the boat spot), MCL-Q303 (the growth's map parts), MCL-Q304 (a switch learns without a visit), AI-STUB-40's public merged-visitor read, the computer's Castle Gate jump and Merchants' price (E31 survey §3.6 rows 5 and 7, E12 decision 27), the computer's trades inside a dwelling's or a Refugee Camp's visit (E31 T4b, the form of AI-Q47's trade), GAM-1-4's observation for TWN-VEW-004; E09 closes with only the standing notes in its inbox. Not chosen: the sketch with the client's facts alone (the computer's rows 5 and 7 and T4b's trades left to E31); the sketch alone.
316. **E18's town tree increment 9's last round** (`TWN-Q51`; recommended): the count rows CT-66 to CT-85 (a dwelling's line and step in place of its level and `upgraded`, the bounds from the town part, the import's and the writer's tables by edition), CT-1 in a small `shared/` pull request first, after the rules and the client's facts, with a design section of its own; the town state hash, the wire and the env's hire indexes move once there. Not chosen: an increment 10 of its own; out of E09, to the first extension epic that needs an eighth level or a second upgrade.
317. **The first round one task** (`TWN-Q51`; recommended): T86 the survey and the design together (the readings not made yet, VCMI and the wiki compared, the quirk calls, the design note's Part K with the ADR amendment drafts, the cut and the exit criteria) with one checkpoint before anything is built; the builds `cross-lane` with the user's consent at each task's start, as decision 274. Not chosen: the survey and the design as two tasks with two checkpoints (decision 273's shape).
318. **Criterion 9's gap closed by a test, `cross-lane`** (`TWN-Q51`; recommended): `h3-adventure`'s `state/tests/altar.rs` (the adventure lane's file) `twn_quirk_30_the_altar_takes_the_grail_for_no_experience_beside_another_artifact`, in T85's pull request labelled `cross-lane`. Not chosen: recorded as held by construction.
319. *Agent's calls (change freely):* TWN-DIG-001, TWN-GRB-002 and TWN-GRB-003 `verified` at the audit (rows TWN-8-5, -8 and -6 matched them, as an audit marked TWN-GRO-001); TWN-GRB-001, TWN-PUZ-002, TWN-HBL-002, TWN-VEW-007 and HER-ART-004 stay `implemented` (no row built the Grail's building by the hall or read the view or the part); criterion 9 read with decision 310 and row TWN-8-6 (the Grail leaves the game with the side that did not win; no record keeps it) and criterion 12's quirks as entered (`TWN-QUIRK-28` to `-33`, `-35`, `-36`; two flags; `-34` unused); the design note's Part K in `E09-design.md` from §161 (decision 40); the survey `docs/rules/surveys/E09-last-rules.md`; an experiment batch TWN-9 only for a reading at risk; the inbox's notes that increment 8 acted on or that only inform archived (`QUEUE-ARCHIVE.md`: E12 T13b, T4c, F5; E24 M8 T3b, M7 T4d2, T4d1, M6 T3a; the coverage tests; E31 T4d1c and T2k, built by the ai lane; E10 T13b, T10b2, T8b, T1b; CLT-Q40), the rest kept for increment 9; the server lane's `TWN-STUB-13` note and the client lane's API note stay standing.

### Decisions at T86's checkpoint (2026-12-10, the user; `TWN-Q52`)

Asked in three rounds after the survey `docs/rules/surveys/E09-last-rules.md` and the design note's
Part K (`E09-design.md` §161 to §176) were drafted; detail in Part K, the survey's §12 and
`docs/lanes/town/QUESTIONS-ANSWERED.md`.

320. **T86 whole, by sub-agents** (the user at T86's start; the agent had proposed T86a the survey
     and T86b the design): seven narrow jobs, two at a time, each one item's reading, its
     comparison with VCMI and the wiki and its drafts; the session merged them.
321. **The town's names in the packs** (recommended): the 144 names of `townname.txt` harvested as
     the heroes' (Q13), each record's `names`; an unnamed town's name drawn when the game is built,
     the setup stream's last draws; the state holds the list's place, the wire always a name
     (ADR-0028 point 2 amended). Not chosen: the place only, the text the client's; the client's
     pick as built.
322. **The original computer's town rules copied** (recommended): its Artifact Merchants' price,
     its Castle Gate jump's 100 points with no arrival's learning or visit, its artifact exchange in
     its own town, beside AI-Q47's market lot. Not chosen: its trades inside a hire as an engine
     rule (decision 325).
323. **Slips or fairness** (the user's rule, in place of the agent's per-rule flags): every rule for
     a computer player is either a slip, under the one flag for those (AI-QUIRK-1's
     `quirk.computer.original_ai_slips`), or a matter of fairness, a quirk with its own flag "the
     same way it was done for the battle AI" (BAT-QUIRK-27). The lot, T-47's one gold, the
     merchants' price and the gate's points are slips (`TWN-QUIRK-38`); the town exchange is
     fairness (`TWN-QUIRK-40`, `QuirkFlag(88)`).
324. **The build every second day is the computer's policy, not the engine's** (the user: "simply the
     policy of the weaker player, nothing the engine should even know about (any player may build
     once a day per town, whether they do that is their concern)"): TWN-BLD-004 unchanged;
     CPU-TWN-011 the ai lane's for good. Not chosen: the agent's draft of a count by difficulty and
     team.
325. **The computer's trades inside a hire: the policy trades first** (recommended): at a town
     window before the visit, the same amounts at the same lot; GAM-DEC-001 whole; `AI-STUB-38`
     narrowed to the order. Not chosen: a market trade taken with a hire open; `HireAnswer::Trade`.
326. **The RoE Conflux start narrowed** (recommended): an RoE player's Conflux main town adds Conflux
     only to an empty set of its eight bits (map import v38). Not chosen: E14 T7e's change kept;
     dropped.
327. **The town screen's facts by a query** (recommended): `GameQuery::TownScreen` for the ship
     (MCL-Q300) and the growth's map parts (MCL-Q303). Not chosen: view fields told by events;
     neither.
328. **`TownCommand::Switch` and a town's hire closed after any purchase** (both recommended;
     MCL-Q304, MCL-Q308, the latter added to decision 315's list).
329. **No batch TWN-9** (recommended): the slips built after a blind re-read (AI-QUIRK-1's rule),
     the exchange on E31's and T86's readings; rows TWN-9-1 to -7 kept as optional. Not chosen: the
     float row alone; rows 4 to 7.
330. **E18's town tree as planned** (recommended): lines and steps with SoD's bytes equal (no hash,
     replay, encoding or import version moves), CT-1 raising `TOWN_GROWTH_LEVELS` to 8 in one
     `shared/` pull request (`cross-lane`), `TownPatch`'s line appends proven by an 8th line on a
     synthetic pack. Not chosen: the appends left to E35; the town part re-encoded.
331. **The cut, the agent's calls and the ADR drafts accepted** (recommended): T87 to T92 (Part K
     §174), the exit criteria (§175), Part K §161's calls, the capture's same-day clear a fairness
     quirk read by teams (`TWN-QUIRK-42`, `QuirkFlag(89)`), the drafts
     `docs/lanes/town/adr-drafts/0028-`, `0017-`, `0015-increment-9.md` (moved into the ADRs by T87's
     `shared/` pull request). Not chosen: a stop for the user's review of the drafts first.

### Decisions at T92 (2026-12-15, the user; `AskUserQuestion` at T92's start and after its audit)

332. **ADR-0028's amendment accepted as drafted** (recommended): points 2 and 5 by line and step
     as T91a to T91f built them, folded by T92's `shared/` pull request with the Town Portal's
     slip (decision 334). Not chosen: a review first.
333. **T92 whole in one session, sub-agents for the audit and the builds** (the user's own
     answer; offered: T92a the audit and the tidy, or T92 with the leftovers handed on): the three
     leftovers of the inbox built inside E09 before it closes (MCL-Q311 (a), MCL-Q309 (b), AI-STUB-43),
     then the closure by the session itself.
334. **The original computer's Town Portal copied under AI-QUIRK-1's flag** (recommended; decision
     323's rule; after a blind re-read this session): TWN-TPT-004. Not chosen: declined, the
     human's cast for every player.
335. **E09's open stubs handed on** (recommended, after T92's audit found eight still on E09):
     `TWN-STUB-8` to E11, `-13` and `-25` (the taverns' rumours, recommended there) to E12, `-18` to
     E31, `-26` to E24, `AI-STUB-17` and `-27` to E31; `-28`, `-29` stay E34's.
336. **`TWN-STUB-23` built in this session** (the user's own answer; offered: the battle lane's
     inbox with E11, E34, a backlog line): Gelu's and Dracon's upgrade specialty as T92d.
337. *Agent's calls (change freely):* the start events go in a message of their own, told and not
     folded (`GameStartEvents`; a `GameEvents` would count the treasury's gains twice over the
     snapshot); the guild names a hero's id only where it has a look of its own (an id is the
     record's creation order, so another hero's would tell the taverns' draws; the wider leak
     opened as `TWN-Q53`); the computer's Portal keeps the book's spell-point test and the boat's
     refusal (an exploit for another controller of a computer's seat; the original's plan always
     passes them); the specialty's upgrade whatever the town's faction and dwellings (the reading),
     the hero screen's upgrade away from a town `TWN-STUB-32` (E12); E18 T6's item (b) built
     (`h3_pack_towns::compile_setup`), its item (c) a trap.

### Tasks (outline; queue entries in `docs/lanes/town/QUEUE.md`, each task's cut confirmed at its start)

- **T86** done (2026-12-10): the survey `E09-last-rules.md`, Part K §161 to §176, the ADR drafts,
  `TWN-Q52` (decisions 320 to 331); `E09-log.md`.
- **T87** done (2026-12-10): the ADRs moved (#1608, `shared/`), the RoE start narrowed (map import
  v38), a town's hire closed after its purchase, `merged_visitor` (`TWN-QUIRK-41`), GAM-1-4's
  sources; `E09-log.md`.
- **T88** done (2026-12-10): the town's names (TWN-NAM-001, `TWN-QUIRK-37`): the harvest, the
  part v14 (with `castle_gate_computer_points`), `TownName` (town state hash v6, game state hash
  v49), the draw last on the setup stream, the view, protocol v137, the map client's readers; every
  golden re-recorded; `E09-log.md`.
- **T89a** done (2026-12-10; the user cut T89 in two at its start): the `shared/` flags
  (`QuirkFlag(88)`, `(89)`, #1622), the capture's clear by teams (`TWN-QUIRK-42`, TWN-BLD-004
  amended), the town exchange (`TWN-QUIRK-40`, TWN-ROW-006, GAM-MAN-001/-002 amended); no version
  moved; `E09-log.md`.
- **T89b1** done (2026-12-10; the user cut T89b in two at its start): the gate's computer form
  (TWN-CGT-002, `TWN-QUIRK-38` entered with T-50, `TWN-QUIRK-39`), the market's three blind
  re-reads (T-45, T-46, T-47: all agree with the survey); no version moved; `E09-log.md`.
- **T89b2** done (2026-12-11; the user chose it whole): the market's slips (TWN-MKT-006,
  `TWN-QUIRK-38`: the lot, T-47's gain, the merchants' price; `Trader`, `MarketWindow::trader`),
  the policy switched (`POLICY_VERSION` 27); no golden or report moved; `E09-log.md`.
- **T90a** done (2026-12-11; the user cut T90 in two, one branch `town/e09-t90` and one pull
  request with T90b): the town screen's facts asked (TWN-VEW-008: `h3_game::town_screen`, the
  ship and the growth's parts; `GameQuery::TownScreen`, protocol v139); `E09-log.md`.
- **T90b** done (2026-12-11, on `town/e09-t90`, one pull request with T90a): the town screen's
  switch (TWN-GLD-005, -006: `TownCommand::Switch`, `guild::switch`, listed after the opening, no
  env entry), the replay format v40, the wire on v139; `E09-log.md`.
- **T91a** done (2026-12-14; the user took T91a and T91b in one session): CT-1, `TOWN_GROWTH_LEVELS`
  an engine capacity of 8 (`shared/` #1651, `cross-lane`); no version moved; `E09-log.md`.
- **T91b** done (2026-12-14): the part's tree (`CreatureLine`, `Dwelling`/`Horde { line, step }`,
  `week_of` a line, the compile, `[line, step]` in the packs, `h3-harvest`'s writer), the part's
  hash byte-equal, the interim bound `TWN-STUB-31`; CT-81 left to T91d (*agent's call*); no version
  moved; `E09-log.md`.
- **T91c** done (2026-12-14; the user took T91c and T91d1 in one session): the import's
  `TownFormat` by edition (CT-76 to -78, -80, -82; CT-83 noted), `SlotSet` a 64-slot capacity
  (`MAX_BUILDING_SLOTS`); no version moved; `E09-log.md`.
- **T91d1** done (2026-12-14): the counts' storage by line and step: the index from the part
  (`indexes()`, `index_of`, `line_step`), capacity 32 (`MAX_CREATURE_INDEXES`), the store and its
  hash (the part's first `indexes()` counts), `GrowthInputs`, CT-81 by the capacity; the interim
  bound `TWN-STUB-31` kept, the view and the wire on SoD's 14 (`TWN-STUB-30`); every SoD hash
  byte-equal, no version moved; `E09-log.md`.
- **T91d2a** done (2026-12-14; the user cut T91d2 at its start: the steps now, the lines next):
  the rules over a line's steps (growth and hire at the highest ever-built step, first creatures
  from the lower steps, the event's step, the upgrade's index set, `WeekKind::Of` a step array),
  the bound's steps half lifted (`TWN-STUB-31` the lines alone), `TWN-STUB-29`, the 3-step
  fixture; no version moved; `E09-log.md`.
- **T91d2b** done (2026-12-15; taken whole by the user): the rules over the lines (`MAX_LINES` 15
  and `TownCompileError::Capacity`, the level-keyed inputs by the level's first line under
  `TWN-STUB-28`, the events by line), `TWN-STUB-31` lifted, the 8-line and two-lines-one-level
  fixtures, a 3-step line through the game's commands; no version moved; `E09-log.md`.
- **T91e** done (2026-12-15; taken whole by the user): the view and the wire by the part
  (`h3_towns::Counts` in `TownBuildingsView` and the town screen, the wire's `TownBuildings::available`
  and `Week::Of::creatures` lists, `WeekKind::steps`, the map client's readers by the part's
  index), `TWN-STUB-30` lifted; protocol v141, no hash moved; `E09-log.md`.
- **T91f** done (2026-12-15; taken whole by the user; `cross-lane` battle): CT-75's appends
  (`TownPatch`'s lines and buildings, the record compiled again over the closures that wrote it),
  `synthetic-ext`'s level-8 line and dwelling appended to `vale` through the part's rules; the
  catalog's twelve rules by line and step, ADR-0028's amendment draft, E18's rows marked (the
  `shared/` pull request), the hota, wog and ai inboxes; no version moved; `E09-log.md`.
- **T92** done (2026-12-15; whole, decision 333): the audit of §175's ten and §169's seven
  criteria (every rule, quirk and test present; the gaps: stubs still on E09, done inbox notes,
  two traps, MCL-Q67 unmoved, E18 T6 (b), unrecorded CI); the leftovers built: **T92a** day 1's
  start events whole (`GameStartEvents`, protocol v143), **T92b** the guild's best hero by its id
  (no leak), **T92c** the original computer's Town Portal (TWN-TPT-004, `AI-STUB-43` lifted),
  **T92d** Gelu's and Dracon's upgrade specialty (`creature_upgrade`, core ruleset hash and pack
  format v56, `TWN-STUB-23` lifted, `TWN-STUB-32` for E12); `compile_setup`; ADR-0028 amended;
  increment 9 and E09 closed; `E09-log.md`.
