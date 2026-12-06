# E12 — The map objects' long tail: quests, information objects and everything left on the map

Status: **refined** (2026-12-05, the user, ADV-Q68); **T1 done** (2026-12-06: the survey `docs/rules/surveys/E12-objects.md`, its proposed cut §7, its questions ADV-Q70); **next T2, the cut** at one checkpoint (decision 4). Builds on E08 (the adventure map, closed with increment 15; its decisions 127, 396 and 406 sent the quests, the information objects and the unplaced items here) and E10 (the game's end, done 2026-12-05). Lane: adventure.

## Goal

Nothing on a map stays a silent blocker: every object class of the 160 shipped maps and of the generated maps (E14) is played as the original plays it, or is scenery, or is refused at the import. The quests (Seer's Huts and Quest Guards), the information objects outside E09's with the four information spells, the Sign and the Sanctuary are built as E08's and E10's increments are, so that the shipped maps' 379 quest objects work, generated maps lose their last blockers (ADR-0029), the original's computer player (E31) reads its missing object values, WoG's objects (E35 increment 8) and the custom generator's verdict (E30) can build on them, and the map client (E24) shows them from the engine's facts. With them the adventure lane clears its inbox: every pending rule built, decided or handed on, and its performance notes measured.

## Census at the refinement (2026-12-05, `master` 9501ed8)

All 160 shipped maps import whole (`h3-map`'s `original_data`: "imported and valid: 160"). The classes the import leaves as untyped blockers, scenery (114 to 211 but the hole, 124) aside, objects / maps (a throwaway reader over `h3_map::read`, not committed):

| Class | Object | Objects / maps | Home |
|---|---|---|---|
| 83 | Seer's Hut | 265 / 66 (3 without a quest) | E12 |
| 215 | Quest Guard | 114 / 31 | E12 |
| 27 | Eye of the Magi | 173 / 46 | E12 |
| 37 | Hut of the Magi | 106 / 44 | E12 |
| 15 | Cover of Darkness | 105 / 50 | E12 |
| 91 | Sign | 328 / 66 | E12 |
| 80 | Sanctuary | 127 / 71 | E12 |
| 57 | Obelisk | 1 051 / 127 | E09 increment 8 (town lane) |
| 36 | Grail | 21 / 21 | E09 increment 8 (town lane) |

The quests' missions, Seer's Huts / Quest Guards: level 22 / 29, primary skills 28 / 7, defeat a monster 33 / 5, artifacts 125 / 15, creatures 26 / 2, resources 28 / 48, be a hero type 0 / 4, be a player 0 / 4; defeat a hero none shipped; no deadline set. The Seer's Huts' rewards: artifact 73, creatures 56, resources 48, experience 45, primary skill 26, spell 6, secondary skill 2, spell points 2, morale 2, nothing 2 (luck none).

## Decisions at the refinement (2026-12-05, the user, ADV-Q68)

1. **Scope** (the user's choice of all four offered, and "anything else that is on the map and has no home yet"): (a) **the quests**: the Seer's Hut (83) and the Quest Guard (215), their nine missions and the rewards, the deadlines, the quest log's facts, the Seer's reward through the army dialog (0x573C80); (b) **the information objects outside E09's**: the Eye and the Hut of the Magi (27, 37) and the Cover of Darkness (15), with the four information spells (Visions, Disguise, View Earth, View Air; `ADV-STUB-19`, E08 decision 406); (c) **the Sign (91) and the Sanctuary (80)**; (d) **everything else on the map without a home**: every object class of the shipped and the generated maps typed and played, scenery, or refused (E18's O4: an unknown class refused, never skipped, CT-44, CT-59, CT-60), the generated maps' extras (ADR-0029: Seer's Huts and Sanctuaries blockers until E12); (e) **the adventure inbox's other rules**: each note built, decided with the user, or handed to its owner or the archive with a reason. **Not in E12:** the Obelisks and the Grail (E09 increment 8, the town lane), simultaneous play (decision 3), the tutorial mode (decision 8), the campaigns' hero placeholders (214, E20), the computer player's behaviour (E31) beyond the stubs of decision 7.
2. **F5 first** (recommended): the refinement now, then F5 (MCL-Q87: the walk streamed and cancellable, its design and the user's checkpoint), then T1. Not chosen: F5 after E12 is built; F5's design beside T1.
3. **Simultaneous play to E33** (recommended): HD's simultaneous turns are E33's since 2026-11-30, its contact rule from E29 M1's survey of HD; ADR-0017 point 7's inventory of the state two players' commands can write keeps growing with each E12 increment until E33 decides the contact rule and the commutation target. Not chosen: a last E12 increment; E33 without the inventory.
4. **One survey for every family first, then the cut into increments at one checkpoint** (the user). Not chosen: the quests first as E08 and E10 (recommended), the information objects first.
5. **The survey not cut into tasks** (the user: "no cut, use subagents efficiently"): T1 is one task whose families each go to one narrow sub-agent with a concise brief and a short structured answer (AGENTS.md, "Token efficiency"); the runner keeps the synthesis. Not chosen: four parts by family then the cut (recommended), two parts, the split measured at T1's start.
6. **Each increment after the cut as E08 and E10, an experiment batch only on a dispute** (the user): the ADR amendment drafts with a design note, the user's acceptance, the build in rounds, an audit of the exit criteria; a batch in the original only where the code reading, the wiki and VCMI 1.7.5 disagree on a rule with gameplay impact. Not chosen: a batch per increment for the readings at risk (recommended), every draft at the cut.
7. **The ai lane's stubs lifted by this lane, `cross-lane`** (the user, against the recommendation that the ai lane lift them): `AI-STUB-10` (the Eye of the Magi's turn-start value; re-pointed from the closed E08 to E12), `AI-STUB-20` (the object values of the Hut of the Magi and the Seer's Hut; the Obelisk's with E09 increment 8) and `AI-STUB-23` (the search's Sanctuary and Quest Guard) are lifted in the pull request of the increment that builds their object, labelled `cross-lane` (the user's consent given here), the ai lane told in its inbox.
8. **The inbox's performance notes join E12** (the user): the gates' pairing (E08 decision 285), the month's walk's tile test (decision 230), a flyer's or water walker's reach (T42) and `h3_map`'s test time in CI's coverage job (the rmg lane's note of 2026-12-02), each measured first (`homm3-bench-regression`), then fixed inside its gate or closed with its numbers; the cut places them. **The tutorial mode stays out** (the backlog's inbox, a ruleset flag across three lanes; not chosen: into E12, both into E12).
9. *Agent's calls (change freely):* the survey `docs/rules/surveys/E12-objects.md` (this census its §0), the design notes `E12-design.md`, the log `E12-log.md`, `E12-archive.md` at the first closure; decisions numbered on from 10 here; the rule groups decided at the survey (quests `ADV-QST-*`, the information objects `ADV-INF-*` proposed); E12's experiment batches named `MOB-<n>` (rows `MOB-<n>-<m>`), since E08's batch E12 already owns the rows `E12-<n>`; the import types the new classes as before (ADV-OBJ-002, map import version per change); a mission names its hero or monster by the map's identifier and the game keeps it through captures and removals as E10's conditions do (E10's design note §23).

## Exit criteria

1. Every object class of the shipped maps and the generated maps is typed and played as the original's, or scenery, or refused at the import; `original_data`'s census shows no untyped class outside scenery.
2. The quests: each mission and reward kind as the original's (its deadline, the guard's passage, the reward through the army dialog), the quest log's facts in each player's projection, nothing of another player's quests beyond what the original shows.
3. The information objects and the four spells as the original's, within the views of `docs/06-security.md` (what a covered or disguised object hides, from whom, until when).
4. `ADV-STUB-19`, `AI-STUB-10`, `-20` (its E12 classes) and `-23` lifted; no new stub without an epic.
5. Every note in the adventure inbox at T1's time built, decided with the user, or handed on with a reason; the queue within its 15 KB aim.
6. Each performance note measured and fixed inside its gate or closed with its numbers.
7. The gates of every increment: rule ids with sources and tests, the replays and bot reports, coverage, the property tests, the ADRs and the security doc amended as built.

## Increments

Cut at T2 (decision 4), in the order and size the survey proposes (`E12-objects.md` §7: four increments, about 26 tasks) and the user decides.

## Tasks

- **T1** the survey, whole (decisions 4, 5): **done** 2026-12-06 (`adventure/e12-t1`): `docs/rules/surveys/E12-objects.md` §0 to §7 (five families by five sub-agents, the synthesis and the proposed cut by the runner); D-95 to D-97, A-68 to A-71, batch MOB-1's rows 1 to 5, rule ids proposed `ADV-QST-001` to `-013`, `ADV-INF-001` to `-013`, `ADV-OBJ-009` to `-012`; ADV-Q70 for T2; no code. Record: `E12-log.md`.
- **T2** the cut at the user's checkpoint: in `QUEUE.md`.

## Inputs

- E08: decisions 127 (the quests after E09 and E10), 396 (the leftovers here), 406 (the four spells); T97c's census (`E08-log.md`); E08's line "Later increments" (`E08-adventure-map.md`).
- `docs/stubs.toml`: `ADV-STUB-19`, `AI-STUB-10`, `-20`, `-23`.
- The original's quest code already mapped by other lanes (`docs/exe/map.toml`: `quest_init` 0x56CB80 to `quest_hint_be_hero` 0x572160, `quest_log_state` 0x4039B0, `quest_log_open` 0x52E430, the AI's `ai_seer_*` and `ai_quest_*_price`, the generator's `rmg_seer_*`; `cover_of_darkness_hide` 0x4C7BA0, `covered_view_redraw` 0x4CA5B0, `covered_view_new_week` 0x4CA840, `hero_visions_level` 0x4E5DE0, `hero_visions_reach` 0x4E5E10).
- `h3_map`: the reader's `SeerTask`, `Quest`, `Mission`, `Reward` and `Body::Sign` (parsed, not imported); the generator's `Body::Seer` (`generated.rs`).
- Surveys: `E31-computer-player.md` (the rows of the Seer's Hut, the Quest Guard, the Hut and the Eye of the Magi), `E14-generator.md` (the extras that stay blockers), `E08-spells.md` (the four spells, increment 15's design note §3).
- The adventure lane's inbox (`QUEUE.md`) and E18's counts rows for the adventure (`E18-extensions.md` §2).

## Risks

- The quests name heroes, monsters, players and artifacts: the identifiers must survive captures, defeats and removals, and a mission completed or lost by another player's act (a monster killed by someone else) must follow the original.
- The information spells and the Cover of Darkness change what a player sees of others: each is a projection rule (security), and the Cover's re-shroud interacts with the views and the team's explored layer.
- The inbox's rules touch other lanes' code (the town, the ai, the map client): each `cross-lane` with the owner told, or handed to it.
- One survey for every family is large: the sub-agents' briefs must stay narrow, or T1's context grows with every family.
