# E10 batch GAM-1b — results

> Played by the capture harness on 2026-12-01 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-1b.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory.

Map file: `E10-batch-GAM-1b.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `606ad95f`.** The map's description in the scenario list starts with "Stamp 606ad95f.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

1. Copy `E10-batch-GAM-1b.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human (Tan is the computer's), difficulty **Easy**, both players' starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. Order: day 1, Red: GAM-1-3's battle and its reads; End Turn. Blue: GAM-1-2's capture of R, GAM-1-3's hire at B; End Turn. Then End Turn on every turn, noting Red's turn starts' boxes; day 4, Red: GAM-1-2 takes N and steps off; day 5, Blue: GAM-1-2c takes N; Red's day 6 start ends the batch.
5. Each battle by auto combat; a level-up's dialog after it: take the left skill.
6. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E10-batch-GAM-1b.toml`, E10 T5a): a player's record (game +0x20AD0 + 0x168 x colour: the heroes +0x1, the days without a town +0x3D, the towns +0x3E, the human flag +0xE2, the tavern offers +0x28), the players out of the game (game +0x1F636), the towns' owners, the mine, Lighthouse, dwelling and garrison records and the Shipyard's tile word, a hero's record off the map, the message boxes' texts as the records they were written from.
7. Tiles are (column, row) from 0 at the top left; a town's entrance is the tile its gate stands on. A step: click the target once (the path's marks show), then again (the hero goes).
8. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-1-2 — A human's last town captured in an enemy's turn; a town taken in time resets the days; lost again, seven days anew (A-55) (GAM-1-2, A-55, D-80, GAM-END-002)

- Red hero **GAM-1-2** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Pikeman
- Blue hero **GAM-1-2b** (Adela, specialty spell Bless): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Pikeman
- Blue hero **GAM-1-2c** (Caitlin, specialty resource gold): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Pikeman

1. Blue's turn, day 1 (after GAM-1-3's battle and Red's End Turn). Note Red's record. Blue's GAM-1-2b stands at (8, 10): walk onto R's entrance (8, 7) (R's garrison is empty: R becomes Blue's). Note every box, R's owner and Red's record.
2. End Turn on every turn. At Red's turn starts of days 2, 3 and 4 note the boxes and Red's days without a town.
3. Day 4, Red: GAM-1-2 at (27, 10) walks onto N's entrance (27, 7) (empty, neutral: N becomes Red's). Note every box, N's owner and Red's record. Then walk GAM-1-2 off the gate to (25, 10).
4. Red's day-5 start: note the boxes and Red's record. Blue's day 5: GAM-1-2c at (31, 10) walks onto N's entrance. Note every box, N's owner and Red's record. End Turn: Red's day-6 start: note the boxes and Red's record.

**Record**

- day 1, Blue: R captured: the boxes; R's owner; Red's record (before; after): before: red: heroes 2; towns 1; days -1; out 0; human 1; R: red; after: the boxes: none; town screen: yes; R: blue; red: heroes 2; towns 0; days 7; out 0; human 1

| Red's turn start | the boxes (records) | Red's record |
|---|---|---|
| day 2 | GENRLTXT:14, ARRAYTXT:128; GENRLTXT:14: Red; ARRAYTXT:128: Red | heroes 2; towns 0; days 7; out 0; human 1; date: month 1, week 1, day 2 |
| day 3 | GENRLTXT:14, ARRAYTXT:128; GENRLTXT:14: Red; ARRAYTXT:128: Red | heroes 2; towns 0; days 6; out 0; human 1; date: month 1, week 1, day 3 |
| day 4 | GENRLTXT:14, ARRAYTXT:128; GENRLTXT:14: Red; ARRAYTXT:128: Red | heroes 2; towns 0; days 5; out 0; human 1; date: month 1, week 1, day 4 |

- day 4, Red: N taken: the boxes; N's owner; Red's record: none; town screen: yes; N: red; red: heroes 2; towns 1; days -1; out 0; human 1
- day 5, Red's turn start: the boxes; Red's record: GENRLTXT:14; red: heroes 2; towns 1; days -1; out 0; human 1; date: month 1, week 1, day 5
- day 5, Blue: N captured: the boxes; N's owner; Red's record: none; town screen: yes; N: blue; red: heroes 2; towns 0; days 7; out 0; human 1
- day 6, Red's turn start: the boxes; Red's record: GENRLTXT:14, ARRAYTXT:128; GENRLTXT:14: Red; ARRAYTXT:128: Red; red: heroes 2; towns 0; days 7; out 0; human 1; date: month 1, week 1, day 6
- anything odd: Blue's day-2 start: the boxes: GENRLTXT:14; Blue's day-3 start: the boxes: GENRLTXT:14; GAM-1-2 off N's gate: its tile; N's visitor: 25,10,0; none; Blue's day-4 start: the boxes: GENRLTXT:14; Blue's day-5 start: the boxes: GENRLTXT:14

## GAM-1-3 — A computer player without a town loses its last hero: its elimination, its owned objects, its hero later in a tavern (§3, §4.1) (GAM-1-3, D-81, GAM-END-001, GAM-END-003, GAM-BAT-004)

- Red hero **GAM-1-3** (Gunnar, specialty skill Logistics): attack 5, defense 5, power 1, knowledge 1; no skills; Centaurs Axe (right hand), the backpack filled to 64 with Centaurs Axe; no spells; army 10 Archangel
- Opponent: Tan (the computer) hero **GAM-1-3t** (Sylvia, specialty skill Navigation): attack 0, defense 0, power 1, knowledge 1; no skills; Centaurs Axe (right hand); no spells; army 1 Peasant

1. Red's turn, day 1, first. Note Tan's record and offers, and the five objects' records: the sawmill (entrance (19, 16)), the Lighthouse (24, 16), the Guardhouse (29, 16), the garrison (19, 22) and the Shipyard (27, 22): owner, guards, army.
2. GAM-1-3 (Red, ten Archangels) steps east onto Tan's hero GAM-1-3t at (13, 18): auto combat. Note every box after the battle in order (text, picture), Tan's record and offers, the five objects again, GAM-1-3t's record (owner, army, artifacts) and its type's pool state.
3. Blue's turn, day 1 (after GAM-1-2's capture). Open B (8, 33) from the town list, its Tavern: note Blue's two offers; mark every free hero type of the pool reserved but GAM-1-3t's (the harness's narrowed pool, batch TWN-4b's); hire the left offer (2 500 gold). Note Blue's two offers again and the record of the one drawn in the hired one's place.

**Record**

- before: Tan's record and offers (their pool states; the pool); the five objects (owner, guards, army): tan: heroes 1; towns 0; days -1; out 0; human 0; offers: slot 0: Wystan (Beastmaster), slot 1: Xarfax (Heretic); their pool states: reserved; reserved; the pool: blue 2, free 133, red 2, reserved 18, tan 1; sawmill: record 0; owner tan; resource wood; abandoned 0; guards none; Lighthouse: record 1; owner tan; resource Lighthouse (100); abandoned 0; guards none; Guardhouse: record 0; class 17.56; owner tan; creatures 0: 14 Pikemen; guards none; garrison: record 0; owner tan; stacks 0: 5 Pikemen; removable 1; entrance 19,22; Shipyard: 0xff171902 class 87.0 (owner tan, boat tile 25,23)
- the battle: the stacks at the start and the end; the winner: attacker 10 Archangels | defender 1 Peasant; end: attacker 10 Archangels | defender none; winner: attacker
- after the battle: the boxes in order (records, pictures): battle (the hero on 12,18); message GENRLTXT:6; messages: GENRLTXT:6; pictures: GENRLTXT:6: Tan
- after the battle: Tan's record and offers (their pool states; the pool); out of the game: tan: heroes 0; towns 0; days -1; out 1; human 0; offers: slot 0: Wystan (Beastmaster), slot 1: Xarfax (Heretic); their pool states: free; free; the pool: blue 2, free 136, red 2, reserved 16; current: red
- after the battle: the five objects (owner, guards, army): sawmill: record 0; owner none; resource wood; abandoned 0; guards none; Lighthouse: record 1; owner none; resource Lighthouse (100); abandoned 0; guards none; Guardhouse: record 0; class 17.56; owner none; creatures 0: 14 Pikemen; guards none; garrison: record 0; owner none; stacks 0: 5 Pikemen; removable 1; entrance 19,22; Shipyard: 0xff1719ff class 87.0 (owner none, boat tile 25,23)
- after the battle: GAM-1-3t's record (owner, army, artifacts); its pool state; GAM-1-3's artifacts: GAM-1-3t (Knight, type 3): 1 Pikeman; points 2000 of 2000; spell points 10; artifacts worn 2, backpack 0; owner: none; worn: Centaurs Axe (right hand), Cards of Prophecy (misc 1), Catapult (war machine 4); backpack: none; pool: free; GAM-1-3 worn: Centaurs Axe (right hand), Catapult (war machine 4); GAM-1-3 backpack count: 64
- Blue's day 1, B's Tavern: Blue's offers before; after the hire: Blue's offers; the offer drawn (its record): before: slot 0: Vey (Battle Mage), slot 1: Valeska (Knight); the dialog: offers shown 0, 1; selected 0 (framed 0); Recruit enabled (state 0x6); after: slot 0: GAM-1-3t (Knight), slot 1: Valeska (Knight); slot 0: GAM-1-3t (Knight, type 3): 1 Pikeman; points 2000 of 2000; spell points 10; artifacts worn 2, backpack 0; worn: Centaurs Axe (right hand), Cards of Prophecy (misc 1), Catapult (war machine 4); backpack: none; pool: reserved
- anything odd: the game's version; the difficulty; the teams: SoD; easy; red 0, blue 1, tan 2, green 3, orange 4, purple 5, teal 6, pink 7; 1 dialog(s) after the walk to [13, 18]; Blue's day-1 start: the boxes: GENRLTXT:14
