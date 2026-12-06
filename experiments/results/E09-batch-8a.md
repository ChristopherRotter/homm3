# E09 batch TWN-8a — results

> Played by the capture harness on 2026-12-05 (`clients/capture/h3adv.py batch clients/capture/batches/E09-batch-8a.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory. The recipe holds read steps the procedure does not: after each cast the next Red hero is selected before the towns' visitors are read (a town's visitor reads none while its hero is the selected one: the harness's README, "Towns"); after Blue's visit TWN-8-4, Blue's only hero, is still selected, so I1's visitor is read with the hero on its entrance; on Red's day 2 TWN-8-4 is read before the gate too. Towns are named by the spec's letters with their index in the game's town list (`TR (town 1)`). Two runs, the same in every record (the other one: `E09-batch-8a-run2.md`).

Map file: `E09-batch-8a.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `4a32e48f`.** The map's description in the scenario list starts with "Stamp 4a32e48f.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

**Teams: red and blue.** The map makes them allies; any other player plays alone.

1. Copy `E09-batch-8a.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human, difficulty **Easy**, both players' starting bonus Gold; Red and Blue are allies, Tan is the computer's. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E09-batch-8a.toml`, E09 T75): a hero's tile and level, movement points, the day's maximum and spell points, the towns' indices, owners and visitors, the Town Portal and Castle Gate lists' entries, the messages.
5. Tiles are (column, row) from 0 at the top left; a town's entrance is the tile its gate stands on. A step: click the target once (the path's marks show), then again (the hero goes). A cast: the spell book's Adventure Spells, Town Portal.
6. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## TWN-8-3 — Town Portal at each mastery (TD-40): the nearest team town below Advanced (the level ignored, a tie), the list at Advanced and Expert, the points and the mana (TD-40, TWN-TPT-001, TWN-TPT-002, TWN-TPT-003)

- Red hero **TWN-8-3** (Loynis, specialty spell Prayer): attack 1, defense 1, power 1, knowledge 5; no skills; Spell Book (spell book); spells Town Portal; army 2 Angel
- Red hero **TWN-8-3b** (Adela, specialty spell Bless): attack 1, defense 1, power 1, knowledge 5; Basic Earth Magic; Spell Book (spell book); spells Town Portal; army 2 Angel
- Red hero **TWN-8-3c** (Cuthbert, specialty spell Weakness): attack 1, defense 1, power 1, knowledge 5; Advanced Earth Magic; Spell Book (spell book); spells Town Portal; army 2 Angel
- Red hero **TWN-8-3d** (Adelaide, specialty spell Frost Ring): attack 1, defense 1, power 1, knowledge 5; Expert Earth Magic; Spell Book (spell book); spells Town Portal; army 2 Angel

1. Red's turn, day 1, before any hero moves. Note the teams and each town's index in the game's town list, owner, level and visitor; each Town Portal hero's tile, movement points, day's maximum and spell points.
2. TWN-8-3 (no Earth Magic) at (50, 30) casts Town Portal. Note what opened (a message, a list), its tile and level after, its movement points, day's maximum and spell points, TB's and TR's visitors.
3. TWN-8-3b (Basic Earth Magic) at (12, 20) casts Town Portal. Note the same, U's and S's visitors.
4. TWN-8-3c (Advanced) at (30, 50) casts Town Portal: a list opens. Note its entries in order; choose S. Note the same as above.
5. TWN-8-3d (Expert) at (34, 50) casts Town Portal: note the list's entries in order; choose B2 (Blue's). Note the same as above. (TWN-8-4's Blue turn follows.)

**Record**

- day 1 at the start: the teams; each town's index, owner, level and visitor; the four heroes' tiles, movement points, day's maxima and spell points: teams: red 0, blue 0, tan 1, green 0, orange 0, purple 0, teal 0, pink 0; towns (index, place, owner, visitor): 0 TB (46,34) blue, visitor none; 1 TR (54,26) red, visitor none; 2 S (12,14) red, visitor none; 3 I1 (50,50) red, visitor none; 4 I2 (62,62) red, visitor none; 5 B1 (38,62) blue, visitor none; 6 B2 (26,62) blue, visitor none; 7 TT (66,6) tan, visitor none; 8 U (12,24,1) red, visitor none; TWN-8-3: tile 50,30,0; points 2000, the day's maximum 2000; spell points 50; TWN-8-3b: tile 12,20,0; points 2000, the day's maximum 2000; spell points 50; TWN-8-3c: tile 30,50,0; points 2000, the day's maximum 2000; spell points 50; TWN-8-3d: tile 34,50,0; points 2000, the day's maximum 2000; spell points 50
- TWN-8-3 (no Earth Magic, the tie): what opened; its tile and level, movement points, day's maximum and spell points after; TB's and TR's visitors: the book opened; Town Portal; the view map; spell points 50 then 34; the list: no list; messages: none; after: tile 46,34,0; points 1700, the day's maximum 2000; spell points 34; TB's visitor (TWN-8-3b selected): TWN-8-3; TR's: none
- TWN-8-3b (Basic, the levels): what opened; its tile and level, movement points, day's maximum and spell points after; U's and S's visitors: the book opened; Town Portal; the view map; spell points 50 then 38; the list: no list; messages: none; after: tile 12,24,1; points 1700, the day's maximum 2000; spell points 38; U's visitor (TWN-8-3c selected): TWN-8-3b; S's: none
- TWN-8-3c (Advanced): the list's entries in order; after choosing S: its tile and level, movement points, day's maximum and spell points; S's visitor: the book opened; Town Portal; the view 0x642e30; spell points 50 then 38; the list: TR (town 1), S (town 2), I1 (town 3), I2 (town 4), B1 (town 5), B2 (town 6); chosen: S (town 2); OK after the row's click: enabled (state 0x6); messages: none; after: tile 12,14,0; points 1700, the day's maximum 2000; spell points 38; S's visitor (TWN-8-3d selected): TWN-8-3c
- TWN-8-3d (Expert): the list's entries in order; after choosing B2: its tile and level, movement points, day's maximum and spell points; B2's visitor: the book opened; Town Portal; the view 0x642e30; spell points 50 then 38; the list: TR (town 1), I1 (town 3), I2 (town 4), B1 (town 5), B2 (town 6); chosen: B2 (town 6); OK after the row's click: enabled (state 0x6); messages: none; after: tile 26,62,0; points 1800, the day's maximum 2000; spell points 38; B2's visitor (TWN-8-3 selected): TWN-8-3d; every town now: 0 TB (46,34) blue, visitor none (TWN-8-3 on the entrance); 1 TR (54,26) red, visitor none; 2 S (12,14) red, visitor TWN-8-3c; 3 I1 (50,50) red, visitor none; 4 I2 (62,62) red, visitor none; 5 B1 (38,62) blue, visitor none; 6 B2 (26,62) blue, visitor TWN-8-3d; 7 TT (66,6) tan, visitor none; 8 U (12,24,1) red, visitor TWN-8-3b
- anything odd: the game's version; the difficulty; the date: SoD; easy; month 1, week 1, day 1

## TWN-8-4 — The Castle Gate with an ally's visitor (T-35, TD-41): Blue's hero in Red's Inferno, sent by Red's town screen (T-35, TD-41, TWN-CGT-001, TD-32)

- Blue hero **TWN-8-4** (Fiona, specialty creature Hell Hound): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 2 Angel

1. Blue's turn, day 1. Note TWN-8-4's tile, movement points, day's maximum and primary skills.
2. TWN-8-4 (50, 52) walks into Red's I1 (entrance (50, 50)): the town screen opens. Click the Castle Gate: note what opened (a list: its entries in order; a message) and cancel it. Close the screen; note TWN-8-4's tile, movement points and primary skills and I1's visitor. Blue ends the turn (Tan plays).
3. Red's turn, day 2. Open I1's town screen (TWN-8-4 its visitor). Note the screen's visitor. Click the Castle Gate: note what opened (a list: its entries in order; a message); choose I2. Note what the screen shows (its town), TWN-8-4's tile, movement points, day's maximum and primary skills, I1's and I2's visitors and the messages.

**Record**

- Blue's day 1 at the start: TWN-8-4's tile, movement points, day's maximum and primary skills: the date: month 1, week 1, day 1; TWN-8-4: tile 50,52,0; points 2000, the day's maximum 2000; spell points 10; primary: 1/1/1/1
- Blue in Red's I1: the gate's list (entries in order) or message; after closing: TWN-8-4's tile, movement points, primary skills; I1's visitor: the screen: I1 (town 3); its visitor: TWN-8-4; the gate: the list: B1 (town 5); cancelled; the screen after: I1 (town 3); messages: none; after closing, TWN-8-4: tile 50,50,0; points 1800, the day's maximum 2000; spell points 10; primary: 1/1/1/1; I1's visitor (TWN-8-4 selected): none; on I1's entrance: TWN-8-4; the walk's messages: none
- Red's day 2 in I1's screen: the screen's visitor; the gate's list (entries in order) or message: the date: month 1, week 1, day 2; the screen: I1 (town 3); its visitor: TWN-8-4; before the gate, TWN-8-4: tile 50,50,0; points 1800, the day's maximum 2000; spell points 10; primary: 1/1/1/1; I2's visitor: none; the gate: the list; its list: I2 (town 4)
- after choosing I2: the screen's town; TWN-8-4's tile, movement points, day's maximum and primary skills; I1's and I2's visitors; the messages: chosen: I2 (town 4); OK after the row's click: enabled (state 0x6); the screen's town: I1 (town 3) to I2 (town 4); now: I2 (town 4); TWN-8-4: tile 62,62,0; points 1800, the day's maximum 2000; spell points 10; primary: 1/1/2/1; I1's visitor: none; I2's visitor: TWN-8-4; messages: GENRLTXT:583 (1, 1); after the screen closed, TWN-8-4: tile 62,62,0; points 1800, the day's maximum 2000; spell points 10; I1's visitor: none; I2's visitor: TWN-8-4; messages: none
- anything odd: Blue's End Turn: the messages up to Red's day 2: GENRLTXT:14
