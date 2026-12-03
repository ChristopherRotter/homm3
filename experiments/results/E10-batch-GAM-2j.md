# E10 batch GAM-2j — results

> Played by the capture harness on 2026-12-03 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-2j.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; a single scenario (Red human, the others the computer's), difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory.

Map file: `E10-batch-GAM-2j.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `6e80e518`.** The map's description in the scenario list starts with "Stamp 6e80e518.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

**Conditions: victory `town` at [25, 18].** Check them in the scenario information before you start.

1. Copy `E10-batch-GAM-2j.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map as a single scenario: *New Game → Single Scenario*, Red human (Blue is the computer's), difficulty **Easy**, Red's starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. Every message box is noted (its text's record or, played by hand, its words) and closed with its OK.
5. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E10-batch-GAM-2j.toml`, E10 T11): the scenario's conditions as the game holds them (game +0x1F89C: the victory's code, its standard and computers flags, met and by whom), a town's owner, the players' records, the scenario's end (0x6972B8, its result 0x699510), the message boxes' texts as the records they were written from.
6. Tiles are (column, row) from 0 at the top left; a town's entrance is the tile its gate stands on.
7. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-2-8 — The capture goal without the standard victory, not for the computers: a computer captures the town (§1.3) (GAM-2-8, GAM-VIC-003, GAM-VIC-010)

- Red hero **GAM-2-8** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Pikeman
- Blue hero **GAM-2-8b** (Ivor, specialty creature Wood Elf): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Swordsman

1. Red's turn, day 1: note the conditions, XT's owner and the players' records; End Turn. Blue's turn is the computer's.
2. Red's day 2: note every box of the computer's turn, XT's owner, Blue's record, the conditions and whether the scenario ended.
3. End Turn again: note every box, XT's owner and whether the scenario ended (day 3).

**Record**

- before: the conditions; XT's owner; Red's and Blue's records; ended?: conditions: victory 6 (standard 0, computers 0); met no; loss 255 (none); XT: neutral; red: heroes 1; towns 1; days -1; out 0; human 1; blue: heroes 1; towns 0; days -1; out 0; human 0; ended: no
- day 1's End Turn: the boxes; Red's day 2: XT's owner; Blue's record; GAM-2-8b's tile; the conditions; ended?: boxes: none; Red's day 2: none; XT: blue; blue: heroes 1; towns 1; days -1; out 0; human 0; GAM-2-8b: 21,14,0; conditions: victory 6 (standard 0, computers 0); met no; loss 255 (none); ended: no; the step: no; date: month 1, week 1, day 2
- day 2's End Turn: the boxes; XT's owner; ended?; the date: boxes: none; Red's day 3: none; XT: blue; conditions: victory 6 (standard 0, computers 0); met no; loss 255 (none); ended: no; the step: no; date: month 1, week 1, day 3
- anything odd: the game's version; the difficulty: SoD; easy
