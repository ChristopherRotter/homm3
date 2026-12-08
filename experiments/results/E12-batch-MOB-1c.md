# E12 batch MOB-1c — results

> Played by the capture harness on 2026-12-08 (`clients/capture/h3adv.py batch clients/capture/batches/E12-batch-MOB-1c.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory.
>
> The boxes' records: `SEERHUT:<row>.<column>` is a Seer's default text by its SEERHUT.TXT row (1 the Seer without a quest; 22, 23, 24 the artifact mission's proposal, progress and completion; 27, 29 the creature mission's proposal and completion) and its variant column (1 to 3, one per hut for all its texts); a question's text is the completion's. GENRLTXT 309 is the defeat's message (the hero abandons the player), ADVEVENT 48 the Eye of the Magi's visit; of the hero bytes +0x1C5 to +0x1C8 only +0x1C8 is set while the Admiral's Hat is worn (the neck, position 2, if a lock byte per position starts at +0x1C6; not checked further). Day 2's walk onto the Peasant passed one dialog the harness does not know (vtable 0x63D46C) besides GENRLTXT 309; MOB-1-2's slots and points after it are its record once off the map.

Map file: `E12-batch-MOB-1c.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `a1dac5ad`.** The map's description in the scenario list starts with "Stamp a1dac5ad.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

1. Copy `E12-batch-MOB-1c.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human, difficulty **Easy**, both players' starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. Order: day 1, Red: MOB-1-1 (the pile, then Seer S1 twice: off its entrance and back), MOB-1-1c (Seer S2 twice), MOB-1-2 (Seer S3, then one step), MOB-1-3 (onto the Eye); End Turn. Blue: End Turn. Day 2, Red: MOB-1-2's reads, then MOB-1-2 attacks the Peasant. Then the map is done.
5. Every message box is noted (its text's record or, played by hand, its words) and closed with its OK; a Seer's question (OK and Cancel) is answered **yes** (OK). A battle is played by auto combat.
6. The records are the game's memory (the capture harness, `clients/capture/batches/E12-batch-MOB-1c.toml`, E12 T10): a hero's tile and points, its worn artifacts by position and its backpack, the combination locks (hero bytes +0x1C5 to +0x1C8), its army slots, a tile's word and the object under it, the path's marks, the boxes in their order (a Seer's default texts by their SEERHUT.TXT row and column).
7. Tiles are (column, row) from 0 at the top left. A step: click the target once (the path's marks show), then again (the hero goes, or visits what stands there).
8. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## MOB-1-1 — A Seer asking for the Sea Captain's Hat, visited wearing the assembled Admiral's Hat (D-95: the part inside the combination seen or not) (MOB-1-1, D-95)

- Red hero **MOB-1-1** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Pikeman
- Red hero **MOB-1-1c** (Valeska, specialty creature Archer): attack 1, defense 1, power 1, knowledge 1; no skills; Sea Captain's Hat (head); no spells; army 10 Pikeman

1. Day 1, Red's turn: note MOB-1-1's and MOB-1-1c's worn artifacts and backpacks.
2. MOB-1-1 at (4, 5) clicks the Admiral's Hat's pile at (6, 5) (twice): note the boxes, MOB-1-1's tile, its worn artifacts by position, its backpack and the combination locks.
3. **The row:** MOB-1-1 clicks Seer S1's hut at (9, 5) (twice): note every box in order (a question: answer yes) and MOB-1-1's tile; then its worn artifacts by position, its backpack and the locks.
4. MOB-1-1 steps off west to (8, 5) and back onto the hut (a second visit; a click on the hero's own tile opens the hero screen): note the boxes.
5. **The control:** MOB-1-1c at (4, 9), wearing a loose Sea Captain's Hat, clicks Seer S2's hut at (9, 9): note every box in order (a question: answer yes), MOB-1-1c's worn artifacts and backpack after; then a second visit (off west to (8, 9) and back): the boxes.

**Record**

- before (day 1, Red): MOB-1-1's worn artifacts and backpack; MOB-1-1c's: MOB-1-1 worn: 16: Catapult; backpack: none; MOB-1-1c worn: 0: Sea Captain's Hat, 16: Catapult; backpack: none
- MOB-1-1 onto the pile (6, 5): the boxes; its tile; worn by position; backpack; the locks +0x1C5 to +0x1C8: boxes: message GENRLTXT:16 [other: 86 characters]; tile: 5,5,0; worn: 0: Admiral's Hat, 16: Catapult; backpack: none; +0x1C5: 0; +0x1C6: 0; +0x1C7: 0; +0x1C8: 1
- the row: MOB-1-1's first visit to S1 (9, 5): the boxes in order (a question answered yes); its tile: boxes: message SEERHUT:22.3; tile: 9,5,0
- the row after it: MOB-1-1's worn artifacts by position; backpack; the locks +0x1C5 to +0x1C8: worn: 0: Admiral's Hat, 16: Catapult; backpack: none; +0x1C5: 0; +0x1C6: 0; +0x1C7: 0; +0x1C8: 1
- the row: MOB-1-1's second visit to S1: the boxes; worn by position after: boxes: message SEERHUT:23.3; tile: 9,5,0; worn: 0: Admiral's Hat, 16: Catapult
- the control: MOB-1-1c's first visit to S2 (9, 9): the boxes in order; its worn artifacts and backpack after: boxes: message SEERHUT:22.1; question SEERHUT:24.1 (yes); tile: 9,9,0; worn: 16: Catapult; backpack: none
- the control: MOB-1-1c's second visit to S2: the boxes: boxes: message SEERHUT:1.1; worn: 16: Catapult
- anything odd: the game's version; the difficulty: SoD; easy; 1 dialog(s) after the walk to [6, 5]; 1 dialog(s) after the walk to [9, 5]; 1 dialog(s) after the walk to [9, 5]; 1 dialog(s) after the walk to [9, 9]; 1 dialog(s) after the walk to [9, 9]

## MOB-1-2 — A Seer asking for exactly a hero's whole army (A-68: the last stack taken, the hero armyless) (MOB-1-2, A-68, ADV-ARM-004)

- Red hero **MOB-1-2** (Edric, specialty creature Griffin): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Pikeman

1. Day 1, Red's turn: note MOB-1-2's army slots and points.
2. **The row:** MOB-1-2 at (4, 13), with 10 Pikemen only, clicks Seer S3's hut at (9, 13) (twice): note every box in order (a question: answer yes) and MOB-1-2's tile; then its army slots and points.
3. MOB-1-2 clicks (8, 14) (one step south): note whether it moves, its tile, its points and any box.
4. End Turn; Blue: End Turn.
5. Day 2, Red's turn: note MOB-1-2's army slots, whether it is on the map, its points and the day's points.
6. MOB-1-2 clicks the Peasant at (8, 18) (twice): note the marks, every box, whether a battle opens (its stacks; auto combat), MOB-1-2 after (on the map, tile, slots) and the Peasant after.

**Record**

- before (day 1, Red): MOB-1-2's army slots; points: slots: 0: 10 Pikemen; points: 1560
- the row: the visit to S3 (9, 13): the boxes in order (a question answered yes); its tile: boxes: message SEERHUT:27.3; question SEERHUT:29.3 (yes); tile: 9,13,0
- after the take: MOB-1-2's army slots; army; points: slots: none; army: none; points: 1060
- the step to (8, 14): moved; tile; points; the boxes: moved: yes; tile: 8,14,0; points: 919; boxes: none
- day 2: MOB-1-2's army slots; on the map; points; the day's points: slots: none; on the map: yes; points: 2000; day's points: 2000
- day 2: MOB-1-2 onto the Peasant (8, 18): the marks; the boxes; battles; the battle's stacks; MOB-1-2 after (on the map, tile, slots); the Peasant after: marks: 8,15 8,16 8,17 8,18; boxes: message GENRLTXT:309; battles: none; stacks at the start: no battle; winner: no battle; on the map: no; tile: 8,17,0; slots: 0: 1 Pikeman; (8, 18): 1 Peasant
- anything odd: 1 dialog(s) after the walk to [9, 13]; 1 dialog(s) after the walk to [8, 18]

## MOB-1-3 — A hero ordered onto an Eye of the Magi: on its tile after the visit, or beside it (D-96) (MOB-1-3, D-96)

- Red hero **MOB-1-3** (Sorsha, specialty creature Swordsman): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Pikeman
- Blue hero **MOB-1-B** (Rion, specialty skill First Aid): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Pikeman

1. Day 1, Red's turn: note MOB-1-3's tile and points, the Eye's tile (8, 22) (its word and object) and the access bytes of (7, 21) to (9, 23).
2. **The row:** MOB-1-3 at (4, 22) clicks the Eye at (8, 22): note the path's marks (their tiles); click again: note every box, MOB-1-3's tile and points after and the object under it.

**Record**

- before (day 1, Red): MOB-1-3's tile; points; (8, 22)'s word and object; access (7, 21) to (9, 23): tile: 4,22,0; points: 1560; (8, 22): 0xffffffff class 27.0; access: blocked none; visitable 8,22
- the row: MOB-1-3's first click on (8, 22): the marks (tiles); clicked again: mark: green; marks: 5,22 6,22 7,22 8,22; clicked again: yes
- the row after the walk: the boxes; MOB-1-3's tile; points; (8, 22)'s word and the hero on it: boxes: message ADVEVENT:48; tile: 8,22,0; points: 1160; (8, 22): 0xffffffff class 27.0
- anything odd: 1 dialog(s) after the walk to [8, 22]

- A Seer's Hut at [10, 5], its quest: bring Sea Captain's Hat.
- A Seer's Hut at [10, 9], its quest: bring Sea Captain's Hat.
- A Seer's Hut at [10, 13], its quest: bring 10 Pikeman.
