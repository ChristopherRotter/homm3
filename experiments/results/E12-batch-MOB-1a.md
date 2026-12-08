# E12 batch MOB-1a — results

> Played by the capture harness on 2026-12-08 (`clients/capture/h3adv.py batch clients/capture/batches/E12-batch-MOB-1a.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory.

Map file: `E12-batch-MOB-1a.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `88ec4a5a`.** The map's description in the scenario list starts with "Stamp 88ec4a5a.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

**Teams: red and blue.** The map makes them allies; any other player plays alone.

1. Copy `E12-batch-MOB-1a.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human (Tan is the computer's), difficulty **Easy**, both players' starting bonus Gold. Red and Blue are allied. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. Order: day 1, Red: the reads; End Turn. Blue: MOB-1-6b onto the Sanctuary's entrance, then MOB-1-6p onto it (the owner's control); End Turn. Tan plays. Day 2, Red: MOB-1-6 toward the entrance (the row), then MOB-1-6c onto MOB-1-6p (the plain control). Then the map is done.
5. Every message box is noted (its text's record or, played by hand, its words) and closed with its OK. A hero exchange screen that opens is noted (the two heroes) and closed.
6. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E12-batch-MOB-1a.toml`, E12 T10): the players' team bytes, a hero's tile and points, a tile's word and the object under a hero, the path's marks (the adventure manager's path arrows), the cursor over the target, the status bar, the screens a walk passed and the meeting's two heroes (the swap manager).
7. Tiles are (column, row) from 0 at the top left. A step: click the target once (the path's marks show, or none), then again only if a path showed (the hero goes, or meets the hero there).
8. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## MOB-1-6 — An ally's hero standing on a Sanctuary's entrance: met or not (decision 22, the owner test against the team test) (MOB-1-6, ADV-OBJ-011, GAM-TEM-003, GAM-MET-001)

- Red hero **MOB-1-6** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Pikeman
- Red hero **MOB-1-6c** (Sylvia, specialty skill Navigation): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Pikeman
- Blue hero **MOB-1-6b** (Ivor, specialty creature Wood Elf): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 5 Wood Elf
- Blue hero **MOB-1-6p** (Edric, specialty creature Griffin): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 5 Wood Elf
- Tan (the computer) hero **MOB-1-6t** (Sanya, specialty skill Eagle Eye): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Peasant

1. Day 1, Red's turn: note the players' team bytes, MOB-1-6's tile and points. End Turn.
2. Blue's turn, day 1: MOB-1-6b at (11, 10) walks onto the Sanctuary's entrance (10, 10) (one step west). Note every box, MOB-1-6b's tile and the object under it.
3. **The owner's control:** MOB-1-6p at (11, 11) clicks (10, 10), where its own MOB-1-6b stands: note the marks; if a path shows, click again. Note the screens (the hero exchange screen: the two heroes; close it), the boxes and MOB-1-6p's tile. End Turn (Tan plays).
4. Red's turn, day 2: put the mouse on (10, 10) and note the status bar.
5. **The row:** MOB-1-6 at (10, 11) clicks (10, 10), where Blue's MOB-1-6b stands on the entrance: note the cursor before the click and the path's marks (or none). If a path shows, click again: note the screens (the hero exchange screen: the two heroes; close it), every box, any battle, MOB-1-6's tile and points.
6. **The plain control:** MOB-1-6c at (12, 12) clicks (11, 11), where Blue's MOB-1-6p stands on grass: note the cursor and the marks; if a path shows, click again. Note the screens (the exchange: the two heroes; close it), the boxes and MOB-1-6c's tile.

**Record**

- before (day 1, Red): the players' team bytes; MOB-1-6's tile and points: teams: red 0, blue 0, tan 1, green 0, orange 0, purple 0, teal 0, pink 0; MOB-1-6: 10,11,0; points: 1560
- day 1, Blue: MOB-1-6b's walk onto (10, 10): the boxes; its tile; the tile's word and the object under it: boxes: message ADVEVENT:114; tile: 10,10,0; (10, 10): 0xffffffff class 80.0
- the owner's control (day 1, Blue): MOB-1-6p's click on (10, 10): the marks; clicked again; the screens; the meeting; the boxes; MOB-1-6p's tile: marks: 10,10; clicked again: yes; screens: exchange; meeting: MOB-1-6p (left, the visitor) and MOB-1-6b (right); boxes: exchange screen; tile: 11,11,0; MOB-1-6b: 10,10,0
- day 2, Red: the status bar over (10, 10): hint: [other: 19 characters]; (10, 10): 0x00000015 class 34.0; hero MOB-1-6b, under it 0xffffffff class 80
- the row: MOB-1-6's first click on (10, 10): points before; the cursor; the marks (tiles, or none): points before: 1560; cursor: type 1, frame 0; mark: none; marks: none
- the row: the second click (if a path showed): the screens; the meeting; battles; the boxes; MOB-1-6's tile and points; MOB-1-6b's tile: clicked again: no; screens: none; meeting: none; battles: none; boxes: none; MOB-1-6: 10,11,0; points: 1560; MOB-1-6b: 10,10,0
- the plain control: MOB-1-6c's click on (11, 11): the cursor; the marks; clicked again; the screens; the meeting; the boxes; MOB-1-6c's tile: cursor: type 1, frame 8; marks: 11,11; clicked again: yes; screens: exchange; meeting: MOB-1-6c (left, the visitor) and MOB-1-6p (right); boxes: exchange screen; tile: 12,12,0; MOB-1-6p: 11,11,0
- anything odd: the game's version; the difficulty: SoD; easy; 1 dialog(s) after the walk to [10, 10]
