# E10 batch GAM-2h — results

> Played by the capture harness on 2026-12-03 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-2h.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; a single scenario (Red human, the others the computer's), difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory.

Map file: `E10-batch-GAM-2h.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `74327069`.** The map's description in the scenario list starts with "Stamp 74327069.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

**Conditions: victory `hero` at [22, 16] (the standard victory too).** Check them in the scenario information before you start.

1. Copy `E10-batch-GAM-2h.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map as a single scenario: *New Game → Single Scenario*, Red human (Blue and Tan are the computer's), difficulty **Easy**, Red's starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. Every message box is noted (its text's record or, played by hand, its words) and closed with its OK.
5. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E10-batch-GAM-2h.toml`, E10 T11): the scenario's conditions as the game holds them (game +0x1F89C: the victory's code, its flags, the hero's type, met and by whom), the players' records (the heroes +0x1, the towns +0x3E, the days without a town +0x3D, out of the game), a hero's tile and army, the scenario's end (0x6972B8, its result 0x699510), the message boxes' texts as the records they were written from.
6. Tiles are (column, row) from 0 at the top left; a town's entrance is the tile its gate stands on.
7. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-2-4 — The hero goal's hero beaten by a computer of another team, then the conquest (A-62) (GAM-2-4, A-62, GAM-VIC-009, GAM-VIC-015)

- Red hero **GAM-2-4** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Pikeman
- Blue hero **GAM-2-4b** (Ivor, specialty creature Wood Elf): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Swordsman
- Tan (the computer) hero **GAM-2-4t** (Valeska, specialty creature Archer): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Peasant

1. Red's turn, day 1: note the conditions and the three players' records; End Turn. Blue's and Tan's turns are the computer's.
2. Red's day 2: note every box of the computers' turns, Tan's and Blue's records, GAM-2-4t's tile (or that it is gone), GAM-2-4b's tile and army, the conditions, and whether the scenario ended.
3. End Turn day after day until the scenario ends (at most to day 10): note every box and the day it ended on, its result and screen.

**Record**

- before: the conditions; Red's, Blue's and Tan's records; ended?: conditions: victory 5 (standard 1, computers 0, hero GAM-2-4t); met no; loss 255 (none); red: heroes 1; towns 1; days -1; out 0; human 1; blue: heroes 1; towns 0; days -1; out 0; human 0; tan: heroes 1; towns 0; days -1; out 0; human 0; ended: no
- day 1's End Turn: the boxes; Red's day 2: Tan's record; GAM-2-4t; Blue's record; GAM-2-4b's tile and army; the conditions; ended?: boxes: GENRLTXT:6; Red's day 2: none; tan: heroes 0; towns 0; days 7; out 1; human 0; GAM-2-4t on the map: no; owner: none; blue: heroes 1; towns 0; days 6; out 0; human 0; GAM-2-4b: 23,16,0; army: 10 Swordsmen; conditions: victory 5 (standard 1, computers 0, hero GAM-2-4t); met by blue; loss 255 (none); ended: no; the step: no; date: month 1, week 1, day 2
- the days after: the boxes; Blue's and Tan's records; ended? (its result, the screen); the date: boxes: none; the new turns: GENRLTXT:9, GENRLTXT:660, ARRAYTXT:134; blue: heroes 0; towns 0; days 0; out 1; human 0; tan: heroes 0; towns 0; days 7; out 1; human 0; conditions: victory 5 (standard 1, computers 0, hero GAM-2-4t); met by blue; loss 255 (none); ended: yes (result 1); the step: result 1 (the display: <out>/ended.xwd); date: month 1, week 2, day 1
- anything odd: the game's version; the difficulty: SoD; easy
