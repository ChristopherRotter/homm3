# E10 batch GAM-1a — results

> Played by the capture harness on 2026-12-01 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-1a.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory.

Map file: `E10-batch-GAM-1a.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `8c5075d0`.** The map's description in the scenario list starts with "Stamp 8c5075d0.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

1. Copy `E10-batch-GAM-1a.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human (Tan is the computer's), difficulty **Easy**, both players' starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. Move no hero. Only End Turn is pressed; every message box is noted (its text's record or, played by hand, its words) and closed with its OK.
5. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E10-batch-GAM-1a.toml`, E10 T5a): a player's record (game +0x20AD0 + 0x168 x colour: the heroes +0x1, the days without a town +0x3D, the towns +0x3E, the human flag +0xE2), the players out of the game (game +0x1F636 + colour), the message boxes' texts as the records they were written from.
6. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-1-1 — A human player that starts without a town: the warning, the days' boxes and the elimination by the days (§2's timeline) (GAM-1-1, A-56, A-57, D-80, GAM-END-002, GAM-END-006)

- Red hero **GAM-1-1** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Pikeman
- Blue hero **GAM-1-1b** (Adela, specialty spell Bless): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Pikeman

1. Red's turn, day 1. Note the players' records (Red's, Blue's, Tan's: heroes, towns, days without a town, out of the game, human).
2. Press End Turn. Note every message box shown before Blue's turn (its text, its picture) and Red's record after it.
3. Then press End Turn on every human turn, Red's and Blue's, up to Blue's turn of day 8. At each of Red's turn starts (days 2 to 7) note the message boxes and Red's days without a town; at Blue's turn start of day 7 the message boxes, Red's record and whether Red's hero GAM-1-1 is still on the map; at Blue's turn of day 8 who played since Blue's day 7.

**Record**

- day 1, Red's turn: the players' records (Red; Blue; Tan): red: heroes 1; towns 0; days -1; out 0; human 1; blue: heroes 1; towns 1; days -1; out 0; human 1; tan: heroes 0; towns 1; days -1; out 0; human 0; teams: red 0, blue 1, tan 2, green 3, orange 4, purple 5, teal 6, pink 7; date: month 1, week 1, day 1
- Red's first End Turn: the boxes before Blue's turn (records, pictures); Red's record after it: the turn's end: GENRLTXT:7; pictures: GENRLTXT:7: Red; Blue's start: GENRLTXT:14; current: blue; red: heroes 1; towns 0; days 6; out 0; human 1

| Red's turn start | the boxes (records) | Red's days without a town |
|---|---|---|
| day 2 | GENRLTXT:14, ARRAYTXT:128; GENRLTXT:14: Red; ARRAYTXT:128: Red | 6; date: month 1, week 1, day 2 |
| day 3 | GENRLTXT:14, ARRAYTXT:128; GENRLTXT:14: Red; ARRAYTXT:128: Red | 5; date: month 1, week 1, day 3 |
| day 4 | GENRLTXT:14, ARRAYTXT:128; GENRLTXT:14: Red; ARRAYTXT:128: Red | 4; date: month 1, week 1, day 4 |
| day 5 | GENRLTXT:14, ARRAYTXT:128; GENRLTXT:14: Red; ARRAYTXT:128: Red | 3; date: month 1, week 1, day 5 |
| day 6 | GENRLTXT:14, ARRAYTXT:128; GENRLTXT:14: Red; ARRAYTXT:128: Red | 2; date: month 1, week 1, day 6 |
| day 7 | GENRLTXT:14, ARRAYTXT:129; GENRLTXT:14: Red; ARRAYTXT:129: Red | 1; date: month 1, week 1, day 7 |

- Red's End Turn of day 7: the boxes; Red's record: none; red (at Blue's start): heroes 0; towns 0; days 0; out 1; human 1
- Blue's turn start of day 7: the boxes (records, pictures); Red's record; GAM-1-1 on the map: GENRLTXT:14, GENRLTXT:9; pictures: GENRLTXT:14: Blue; GENRLTXT:9: Red; red: heroes 0; towns 0; days 0; out 1; human 1; GAM-1-1 on the map: no; current: blue; date: month 1, week 1, day 7; ended: no
- Blue's turn of day 8: the boxes since Blue's day 7; the current player; Red's record: none; Blue's start: GENRLTXT:14, ARRAYTXT:134; current: blue; date: month 1, week 2, day 1; red: heroes 0; towns 0; days 0; out 1; human 1; tan: heroes 1; towns 1; days -1; out 0; human 0; ended: no
- anything odd: the game's version; the difficulty: SoD; easy; Blue's day-2 start: the boxes: GENRLTXT:14; Blue's day-3 start: the boxes: GENRLTXT:14; Blue's day-4 start: the boxes: GENRLTXT:14; Blue's day-5 start: the boxes: GENRLTXT:14; Blue's day-6 start: the boxes: GENRLTXT:14
