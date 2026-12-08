# E12 batch MOB-1b — results

> Played by the capture harness on 2026-12-08 (`clients/capture/h3adv.py batch clients/capture/batches/E12-batch-MOB-1b.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory.

Map file: `E12-batch-MOB-1b.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `6a7078f2`.** The map's description in the scenario list starts with "Stamp 6a7078f2.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

1. Copy `E12-batch-MOB-1b.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human, difficulty **Easy**, both players' starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. Order: day 1, Red: the reads; End Turn. Blue: MOB-1-7b onto S1's entrance (10, 10), MOB-1-7c onto S2's (20, 10); End Turn. Day 2, Red: the status bar, the row (MOB-1-7 to (9, 11)), the flyer onto (10, 10), the walker MOB-1-7w to (19, 11), the flight control (MOB-1-7f to (29, 11)). Then the map is done.
5. Every message box is noted (its text's record or, played by hand, its words) and closed with its OK.
6. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E12-batch-MOB-1b.toml`, E12 T10): a hero's tile, points and worn artifacts, a tile's word and the object under a hero, the path's marks (the adventure manager's path arrows, in walking order), the cursor over the target, the status bar, the battles and the boxes.
7. Tiles are (column, row) from 0 at the top left. A step: click the target once (the path's marks show, or none), then again only if a path showed (the hero goes).
8. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## MOB-1-7 — A human's flyer beside an enemy hero standing on a Sanctuary's entrance: a flight over it or no path (D-98, decision 42) (MOB-1-7, D-98, ADV-Q72, ADV-OBJ-011, ADV-MOV-009)

- Red hero **MOB-1-7** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; Angel Wings (shoulders); no spells; army 10 Pikeman
- Red hero **MOB-1-7f** (Valeska, specialty creature Archer): attack 1, defense 1, power 1, knowledge 1; no skills; Angel Wings (shoulders); no spells; army 10 Pikeman
- Red hero **MOB-1-7w** (Sylvia, specialty skill Navigation): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Pikeman
- Blue hero **MOB-1-7b** (Ivor, specialty creature Wood Elf): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 5 Wood Elf
- Blue hero **MOB-1-7c** (Edric, specialty creature Griffin): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 5 Wood Elf

1. Day 1, Red's turn: note MOB-1-7's tile, points and worn artifacts, MOB-1-7w's and MOB-1-7f's tiles and worn artifacts. End Turn.
2. Blue's turn, day 1: MOB-1-7b at (9, 11) walks onto S1's entrance (10, 10) (one step up-right, from below); MOB-1-7c at (19, 11) onto S2's entrance (20, 10). Note every box, each hero's tile and the object under it. End Turn.
3. Red's turn, day 2: put the mouse on (9, 11), then on (10, 10): note the status bar each time.
4. **The row:** MOB-1-7 at (11, 11) clicks (9, 11) (the tile beyond, reachable only over (10, 10)): note its points, the cursor before the click and the path's marks in order (or none). If a path shows, click again: note MOB-1-7's tile and points, any battle, every box, MOB-1-7b's tile.
5. **Side row 1:** MOB-1-7, from where it stands now, clicks (10, 10) (the enemy's hero on the entrance itself): note the cursor and the marks; if a path shows, click again (a battle by auto combat). Note MOB-1-7's tile, any battle, every box.
6. **Side row 2:** MOB-1-7w (no flight) at (21, 11) clicks (19, 11) (the tile beyond, reachable only over (20, 10)): note the cursor and the marks; if a path shows, click again. Note MOB-1-7w's tile and points, any battle, every box.
7. **The flight control:** MOB-1-7f (Angel Wings) at (31, 11) clicks (29, 11) (the tile beyond, reachable only over the tree's tile (30, 10)): note the cursor and the marks in order; if a path shows, click again. Note MOB-1-7f's tile and points.

**Record**

- before (day 1, Red): MOB-1-7's tile, points and worn artifacts; MOB-1-7w's; MOB-1-7f's: MOB-1-7: 11,11,0; points: 1560; worn: Angel Wings (shoulders); MOB-1-7w: 21,11,0; worn: none; MOB-1-7f: 31,11,0; worn: Angel Wings (shoulders)
- day 1, Blue: MOB-1-7b's walk onto (10, 10): the boxes; its tile; the tile's word and the object under it: boxes: message ADVEVENT:114; tile: 10,10,0; (10, 10): 0xffffffff class 80.0
- day 1, Blue: MOB-1-7c's walk onto (20, 10): the boxes; its tile; the tile's word and the object under it: boxes: message ADVEVENT:114; tile: 20,10,0; (20, 10): 0xffffffff class 80.0
- day 2, Red: the status bar over (9, 11); over (10, 10): hints: 9,11: none; 10,10: [other: 19 characters]; (10, 10): 0x00000015 class 34.0; hero MOB-1-7b, under it 0xffffffff class 80
- the row: MOB-1-7's first click on (9, 11): points before; the cursor; the target's mark; the marks in order (or none): points before: 1560; cursor: type 1, frame 0; mark: none; marks: none
- the row: the second click (if a path showed): MOB-1-7's tile and points; battles; the boxes; MOB-1-7b's tile: clicked again: no; MOB-1-7: 11,11,0; points: 1560; battles: none; boxes: none; MOB-1-7b: 10,10,0
- side row 1: MOB-1-7's click on (10, 10): the cursor; the marks; clicked again; MOB-1-7's tile; battles; the boxes: from: 11,11,0; cursor: type 1, frame 0; marks: none; clicked again: no; tile: 11,11,0; battles: none; boxes: none
- side row 2: MOB-1-7w's click on (19, 11): the cursor; the marks; clicked again; MOB-1-7w's tile and points; battles; the boxes: points before: 1560; cursor: type 1, frame 0; marks: none; clicked again: no; tile: 21,11,0; points: 1560; battles: none; boxes: none
- the flight control: MOB-1-7f's click on (29, 11) over the tree: the cursor; the marks in order; clicked again; MOB-1-7f's tile and points: points before: 1560; cursor: type 1, frame 4; marks: 30,10 29,11; clicked again: yes; tile: 29,11,0; points: 1278; tree's tile (30, 10): 0xffffffff class 155.0
- anything odd: the game's version; the difficulty: SoD; easy; 1 dialog(s) after the walk to [10, 10]; 1 dialog(s) after the walk to [20, 10]
