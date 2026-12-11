# E12 — The map objects' long tail: quests, information objects and everything left on the map

Status: **refined** (2026-12-05, the user, ADV-Q68); **T1 done** (2026-12-06: the survey `docs/rules/surveys/E12-objects.md`); **T2 done** (2026-12-06: the cut, ADV-Q70, decisions 10 to 30: four increments); **increment 1** (the class rule, the Sign and the Sanctuary) **closed** on 2026-12-08 (T11, the audit): its scope, decisions 31 to 44 and tasks T3 to T11 are in `E12-archive.md`, its design note in `E12-design.md` §1 to §17; **increment 2** (the quests) **closed** on 2026-12-11 (T20, the audit): its scope, decisions 45 to 58 and tasks T12 to T20 are in `E12-archive.md`, its design note in `E12-design.md` §18 to §35; **increment 3** (the information objects and the four spells) **refined** on 2026-12-11 by T21 (its design note `E12-design.md` §36 to §53, the user's checkpoint ADV-Q75, decisions 59 to 66), **next: T22**, the drafts applied (`docs/lanes/adventure/QUEUE.md`). Builds on E08 (the adventure map, closed with increment 15; its decisions 127, 396 and 406 sent the quests, the information objects and the unplaced items here) and E10 (the game's end, done 2026-12-05). Lane: adventure.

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

## Decisions at the cut (2026-12-06, the user, ADV-Q70; T2)

10. **The survey's four increments in its order** (recommended; survey §7): 1 the import's class rule, the Sign and the Sanctuary; 2 the quests; 3 the information objects and the four spells; 4 the original computer's own map rules and the close. Not chosen: the quests first; the information objects before the quests.
11. **Batch MOB-1 beside the build** (recommended): each rule is built on its row's recommended side meanwhile, and a row that disagrees changes the rule before its increment's audit. Rows 1 to 5 as the survey's §6.2; row 6 is the Sanctuary's ally (decision 22). Not chosen: the batch before the increments that need it.
12. **A-68: VCMI's keep-one rule, always** (recommended; `exploit-fix`): a creatures mission never leaves the hero without a creature (VCMI's rule with `h3BugQuestTakesEntireArmy` off, survey §1.4; ADV-ARM-004), an `ADV-QUIRK` row at increment 2; MOB-1-2 records the original's armyless hero for the ledger. Not chosen: the original's armyless heroes; `fix-optional`.
13. **D-95: the part must be loose** (recommended; the reading): an artifact mission neither sees nor takes a part inside an assembled combination; MOB-1-1 confirms. Not chosen: VCMI's disassembly.
14. **A-69: always fixed** (the user, against the recommendation): a battle with no human side records its defeats as any other battle (HotA 1.8.1, VCMI); an `exploit-fix` row at increment 2. Not chosen: `fix-optional`, faithful on (recommended).
15. **D-96: the Eye of the Magi entered** (recommended; the original's class table); MOB-1-3 confirms. Not chosen: VCMI's visit from beside.
16. **D-97: a `fix-optional` quirk** (the user's own answer): if MOB-1-4 confirms the reading (the disguised owner's allies see the disguise too), a `fix-optional` quirk, the reading on in `faithful`, enemies only when off (VCMI, the wiki); if the row shows enemies only, enemies only and no quirk. The owner's own view stays true either way. Not chosen: allies too, plainly (recommended); enemies only.
17. **A-70: `fix-optional`, faithful on** (recommended): Visions' monster answer ignores Easy's Diplomacy +1 in `faithful`, and is the visit's answer when off; MOB-1-5 confirms. Not chosen: always the visit's answer.
18. **Visions' monster view: a query naming the selected hero** (the user's own answer): the state keeps no selected hero; the viewer's query names one of its own heroes on the map (validated as the viewer's) and is answered only when that hero's Visions reach holds the monster, as F4's route is a query per destination. Increment 3's design note says whether the other three popups (another team's heroes, towns, garrisons: by any own hero in reach in the reading) take the same shape. Not chosen: any own hero in reach (recommended); a selected hero in the state.
19. **View Earth and View Air a one-shot event** to the caster's owner (recommended; the original's screen): no explored layer changes, nothing kept. Not chosen: a memory kept until the new day.
20. **Visions' data to the core** (recommended; inbox note of 2026-11-06): the spell's effect by level and Power in the core, the least radius and the Visions creatures adventure part data; the town part's `visions_*` leave with a town part version, with the town lane (`cross-lane` or its own task, settled at increment 3's checkpoint). Not chosen: the adventure reading the town part's.
21. **The hero quick view's level 1 in E12, with Disguise** (recommended): the stack types and count words to every viewer who sees the hero, built in increment 3. Not chosen: later.
22. **An ally on a Sanctuary: a batch row first** (the user's own answer): MOB-1-6 plays an ally's hero stepping toward a hero standing on a Sanctuary; the engine builds the owner test meanwhile (the reading and VCMI; decision 11), and the team test if the row shows that the ally meets. Not chosen: the owner test without a row (recommended); the team test.
23. **The Obelisk (57) and the Grail (36) listed blockers** when the import starts refusing unknown classes (recommended), under a new stub to E09 increment 8, unless its T77b merges first. Not chosen: the refusal only after E09 increment 8.
24. **The scenery list adventure part data** harvested from the decoration flags at 0x63A854 (recommended; as the rmg part's `object_decoration`, since HotA and WoG differ per edition): an adventure ruleset part version. Not chosen: a constant in the import's table.
25. **Unknown classes refused now; the (class, subclass) pairs with E18's per-format object lists** (recommended; E34, E35). Not chosen: E12 refusing now the pairs SoD's `Objects.txt` lacks.
26. **MCL-Q203: the engine's rule and a ledger row** (recommended): the War Machine Factory sells a machine to a hero with 64 artifacts in its backpack (harmless: the backpack is untouched; no recording reaches 64), an `ADV-QUIRK` row in increment 1's ledger task; the map-client lane moves MCL-Q203 to its answered file. Not chosen: the original's refusal (a `HireError` of its own); the refusal under `faithful` only.
27. **The original computer's own map rules: one E12 increment** (recommended; survey §4.1 Q2): increment 4 copies each as the original's, a computer-only rule keyed on `human` and a `faithful` configuration entry (as E31 T1b's battle rows 1 and 2): the computer's fog (row 9) and a flyer's guard met at its walk's end (`AI-STUB-24`), the free Dimension Door (row 4, `AI-STUB-25`), a boat from afar at another's or an unowned Shipyard (row 3), the patrol radius (row 6, `AI-STUB-5`), the exchange with an ally's hero (`AI-STUB-39`; D-82 stays the human's rule), a computer's side always loose (beside `ADV-QUIRK-8`), an explorer's 50 points if read; rows 5 and 7 (the Castle Gate's jump, the Black Market's price) the town lane's; `AI-STUB-24` and `-25` re-pointed from the closed E08 to E12. Not chosen: decided row by row now and built elsewhere; none copied (each asymmetry a ledger row).
28. **The map client's facts built by the map-client lane** (recommended; survey §4.1 Q3): each `cross-lane` in the adventure crates when its milestone needs it, after its question's answer (as M5 T11b built MCL-Q53 and M6 T3a Q61, Q65, Q66), the notes handed to its inbox as one list of ids; E12 builds only its own objects' facts (the Seer's and the Sign's texts, the quests' views). Not chosen: one E12 increment; kept in this lane's inbox.
29. **The lifted reach: both levers** (recommended; survey §5.3): (a) the landing's day points once a query, in increment 1's passage task (`reach-sea-xl-144` re-set down, about −7 %); (b) the layered step's common case inline, a tuning task in increment 4 (`reach-lifted-xl-144`, `random-play-duel-36`, `random-play-sea-36`). Not chosen: (a) alone, (b) closed with its numbers.
30. *Agent's calls (change freely):* the inbox placed as the survey's §4 sorts it, every note leaving the queue (`QUEUE-ARCHIVE.md`, "Inbox notes placed by E12 T2"): the performance notes of 2026-11-09, -11-03 and -12-02 closed with §5's numbers; the coverage regions (2026-12-05) in increment 1, the town lane's two modules (`town/capture.rs`, `town/hire.rs`) to its inbox; T-33 (2026-12-01), WOG-Q5 (2) (2026-12-01), TWN-4's two rules (2026-11-19) and decision 26's row an increment 1 ledger task; the client lane's E27 M4 T6 points (1) to (3) with increment 1's small fixes, (4) (the human flags after a load, a seam) at increment 1's checkpoint; E18's counts rows other than O4 one line in `TRAPS.md`; the two loader crashes of 2026-11-24 in ADV-QST-012; the harness check's growth with batch MOB-1; `h3_map::pictures`' predicate (2026-12-06) in ADV-OBJ-012. The class rule's listed blockers shrink with each increment (83, 215 until increment 2; 27, 37, 15 until increment 3; 57, 36 under decision 23's stub). Increment 1's task list below; the task numbers continue from T3; increments 2 to 4 are sketched and cut at their starts.

## Decisions at T21 (2026-12-11, the user; ADV-Q75)

59. **The Cover's hide shared with the Necropolis' day, `cross-lane` in T25** (recommended; A1, design note §39): one `hide_around` for both rules, `town::cover::reveals` split out, the two town-lane files changed a few lines each, the town lane told in its inbox. Not chosen: an adventure-lane copy of the hide and the reveals' loop (about 40 lines), no town file touched.
60. **The Hut's event: one `TilesRevealed` per visit** (the user's own answer, "if the client's faithfulness relies on the event-per-eye approach, take it", settled on the recommended side; A2, §38): it does not, since after the reveal every Eye is explored for the visitor's team (each Eye's tile lies in its own disk), so the client finds the Eyes of its view and tours them in the reading's order (level, column, row; the view centred, the minimap, 2 000 ms) as the original does; no wire change, the map-client lane told the tour at T24. Not chosen: one event per Eye naming it (a protocol change, `cross-lane` server).
61. **Visions' other three popups by any own hero in reach** (recommended; B3, §44): another team's hero, a town and a garrison at the best level among the viewer's own heroes whose reach holds them, pushed views as built for the Rogue (TWN-VEW-003, ADV-GAR-006). The user added that the monster query must change too if it is not faithful: it is (`monster_popup` 0x417150 reads only the screen player's selected hero, survey §2.2; decision 18's query names the viewer's own hero its client has selected), so decision 18 stands. Not chosen: each popup a query naming a hero (TWN-VEW-003 and ADV-GAR-006 rewritten, two heroes no longer combine).
62. **A-72: a harmless, not-reproduced row `ADV-QUIRK-85`** (recommended; B5, §46): the engine's owner views stay true (`OwnHeroView`, the hero screen); a client may draw the owner's quick view disguised from its own army and `DaySpells::disguise` (the map-client lane's inbox). Not chosen: under `ADV-QUIRK-83` (the owner's view gaining the disguised stacks in `faithful`); no row.
63. **The env casts all ten** (the user, against the recommendation; B1, §42): `h3-sim`'s `CAST_SPELLS` (`adventure/action.rs`, `AdventureSpell::ALL.len()`) 6 → 10 with Visions, View Earth, Disguise and View Air; the action encoding v31 (every entry from `TOWN_MARKET` on moves by 32) in T28 with the four bindings, `cross-lane` with the ai lane (its inbox at T28); the observation of a cast's result (the day levels, `WorldViewed`) stays the ai lane's call. Not chosen: the first six codes kept, no action encoding change (recommended).
64. **Decision 20's way: one `cross-lane` task, T29** (recommended; B2, §43): the adventure part's Visions data, `h3-game/src/visions.rs`, `town::view` and `garrisons.rs` switched and the town part's `visions_*` fields gone (town part v15) in one pull request, the town lane told. Not chosen: the town lane's own task after the adventure's (two models meanwhile).
65. **`HeroGlanced` replaces `HeroStackSeen`** (recommended; B4, §45): the team's army by slot folded into the quick view (`HeroQuickView::army`, withheld while the hero is disguised to the team), `Glances` replacing `TeamArmies`. Not chosen: both kept (two views of one army).
66. **The import last (T27); the note, the drafts and the cut otherwise as written** (recommended; §51): T22 the drafts applied, T23 the quirk flags, T24 to T26 the objects and the computer, T27 the import, T28 to T34 the spells, T35 the audit. Not chosen: changes first.

*Agent's call at the checkpoint (not asked):* Expert View Earth's ground (B6), by the user's faithfulness principle in 60 and 61: T34 reads the six sibling drawers of 0x5F82E0 first and builds what they show, the terrain of each unexplored tile expected (design note §48, §53).

## Exit criteria

1. Every object class of the shipped maps and the generated maps is typed and played as the original's, or scenery, or refused at the import; `original_data`'s census shows no untyped class outside scenery.
2. The quests: each mission and reward kind as the original's (its deadline, the guard's passage, the reward through the army dialog), the quest log's facts in each player's projection, nothing of another player's quests beyond what the original shows.
3. The information objects and the four spells as the original's, within the views of `docs/06-security.md` (what a covered or disguised object hides, from whom, until when).
4. `ADV-STUB-19`, `AI-STUB-10`, `-20` (its E12 classes) and `-23` lifted; no new stub without an epic.
5. Every note in the adventure inbox at T1's time built, decided with the user, or handed on with a reason; the queue within its 15 KB aim.
6. Each performance note measured and fixed inside its gate or closed with its numbers.
7. The gates of every increment: rule ids with sources and tests, the replays and bot reports, coverage, the property tests, the ADRs and the security doc amended as built.

## Increments

Cut at T2 (2026-12-06, decisions 10 to 30): four, each as E08's and E10's (decision 6): a design note (`E12-design.md`) and the ADR drafts at the user's checkpoint (its question from ADV-Q71), the drafts applied in a `shared/` pull request, the build in rounds, an audit of the increment's exit criteria; a closed increment moves to `E12-archive.md`.

| Increment | Scope | Tasks | Lifts | MOB-1 | State |
|---|---|---|---|---|---|
| 1. The class rule, the Sign and the Sanctuary | survey §3 (ADV-OBJ-009 to -012); decisions 22 to 26, 29 (a), 36 to 40; the inbox's small fixes and ledger rows (decision 30) | T3 to T11 (T9b) | `AI-STUB-23`'s Sanctuary half | row 6; the batch's run (T10) | closed (T11, `E12-archive.md`) |
| 2. The quests | survey §1 (ADV-QST-001 to -013, the two loader crashes in -012); decisions 12 to 14 | T12 to T20 (T13b) | `AI-STUB-20` (the Seer's Hut), `-23` (the Quest Guard) | rows 1, 2 (played at T10) | closed (T20, `E12-archive.md`) |
| 3. The information objects and the four spells | survey §2 (ADV-INF-001 to -012); decisions 15 to 21, 59 to 66 | T21 to T35 | `ADV-STUB-19`, `AI-STUB-10`, `-20` (the Hut), `TWN-STUB-13` | rows 3 to 5 (played at T10), A-72 | refined (T21); next T22 |
| 4. The computer's map rules and the close | decision 27's rows; decision 29 (b); the audit of E12's exit criteria | about 6 | `AI-STUB-5`, `-24`, `-25`, `-39` | — | sketched |

Exit criterion 1 holds after increment 3 (the listed blockers are E12's own five; 57 and 36 were settled by E09 T77b, decision 40).

### Increment 3 — the information objects and the four spells

**Scope** (the table's row 3; decisions 15 to 21; refined at T21, decisions 59 to 66; design note `E12-design.md` Part F, §36 to §53): survey §2 (rules `ADV-INF-001` to `-013` proposed); batch MOB-1's rows 3 to 5 and A-72 as played at T10; `ADV-STUB-19`, `AI-STUB-10`, `AI-STUB-20`'s Hut of the Magi and `TWN-STUB-13` lifted; 15, 27 and 37 leave `ADV-STUB-24`'s list, which then closes. The drafts: `docs/lanes/adventure/adr-drafts/0015-`, `0016-`, `0017-e12-increment-3.md`.

**Tasks** (*agent's calls, change freely*):

- **T21** the design note and the drafts: **done** 2026-12-11 (`adventure/e12-t21`, docs only; checkpoint ADV-Q75, decisions 59 to 66): Part F §36 to §53, the drafts `adr-drafts/0015-`, `0016-`, `0017-e12-increment-3.md`; record `E12-log.md`.
- **T22** `shared/e12-t22`, docs only: the three drafts applied (ADR-0015, -0016, -0017), the glossary's terms, `docs/06-security.md`'s lines (§50).
- **T23** `shared/e12-t23`, `cross-lane`: `QuirkFlag(90)` and `(91)` (`ADV-QUIRK-82`, `-83`), on in `faithful`; the core re-hash, every lane's goldens' `ruleset_hash`, the bots' records, the server's record pin; the two ledger rows.
- **T24** the three kinds (§36, adventure part v34) and the Eye's and the Hut's visits (§37, §38: `magi_eyes`, one `TilesRevealed`, decision 60); ADV-INF-001, -002.
- **T25** the Cover's visit (§39, §40): `AdventureOutcome::cover`, `hide_around` shared with TWN-COV-001 (`cross-lane` town, decision 59); ADV-INF-003.
- **T26** the computer's values (§41; `cross-lane` ai, decision 7): the Eye value and its refresh, the Hut's value, the walk's zeroing; `AI-STUB-10`, `-20` closed; the bench once.
- **T27** the import, last (§36, decision 66): 15, 27, 37 typed (map import v40), `ADV-STUB-24` closed; the census; the map `e12-magi-36` and its goldens; the bots' reports; ADV-INF-012.
- **T28** the day levels and the four bindings (§42, §43's data: part v35, state hash v36); the env's ten casts, action encoding v31 (`cross-lane` ai, decision 63); the own view's two levels (`cross-lane` server); ADV-INF-004.
- **T29** Visions' reach and one model of it (§43, §47's levels): `visions.rs`, `town::view` on `best`, the town part's fields gone (v15; `cross-lane` town, decision 64); ADV-INF-005.
- **T30** Visions' reach told (§47): `visions::Moved`, `TWN-STUB-13` closed, the server's fold test without its exemption (`cross-lane` server, town).
- **T31** the monster query (§44): `monster_glance` under `ADV-QUIRK-82`, `GameQuery::Monster` (`cross-lane` server); ADV-INF-006.
- **T32** the quick view (§45): `HeroQuickView`, `HeroGlanced` replacing `HeroStackSeen` (decision 65), GAM-TEM-004 (`cross-lane` server); the bench once; ADV-INF-007.
- **T33** Disguise on the quick view (§46): `shown_stacks`, `ADV-QUIRK-83` to `-85` (decision 62); ADV-INF-008.
- **T34** View Earth and View Air (§48): the six drawers of 0x5F82E0 read first, `WorldViewed` (`cross-lane` server), `ADV-STUB-19` closed; ADV-INF-010, -011.
- **T35** the audit (§52); the ADRs and the security doc as built (`shared/`); the README's row (3/4); increment 3 to `E12-archive.md`.

Order (§51): T24 before T25 to T27, T28 before T29 to T34, T29 before T30 to T32, T32 before T33, T23 before T31 and T33.

## Tasks

- **T1** the survey, whole (decisions 4, 5): **done** 2026-12-06 (`adventure/e12-t1`): `docs/rules/surveys/E12-objects.md` §0 to §7 (five families by five sub-agents, the synthesis and the proposed cut by the runner); D-95 to D-97, A-68 to A-71, batch MOB-1's rows 1 to 5, rule ids proposed `ADV-QST-001` to `-013`, `ADV-INF-001` to `-013`, `ADV-OBJ-009` to `-012`; ADV-Q70 for T2; no code. Record: `E12-log.md`.
- **T2** the cut at the user's checkpoint: **done** 2026-12-06 (`adventure/e12-t2`, docs only): the twenty questions in five rounds (ADV-Q70), decisions 10 to 30, the four increments, increment 1's tasks T3 to T11 queued, every inbox note placed (`QUEUE-ARCHIVE.md`) and the notes for the town, ai and map-client lanes in their inboxes. Record: `E12-log.md`.
- **T3 to T11**: increment 1, closed (`E12-archive.md`). **T12 to T20**: increment 2, closed (`E12-archive.md`). **T21 to T35**: increment 3, above; T22 and T23 in `QUEUE.md`.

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
