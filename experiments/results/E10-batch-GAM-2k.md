# E10 batch GAM-2k — results

> Played by the capture harness on 2026-12-03 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-2k.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; a single scenario (Red human, the others the computer's), difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory.

Map file: `E10-batch-GAM-2k.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `464ad5e4`.** The map's description in the scenario list starts with "Stamp 464ad5e4.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

**Conditions: victory `town` at [28, 30].** Check them in the scenario information before you start.

1. Copy `E10-batch-GAM-2k.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map as a single scenario: *New Game → Single Scenario*, Red human (Blue is the computer's), difficulty **Easy**, Red's starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. A battle: auto combat. Every message box is noted (its text's record or, played by hand, its words) and closed with its OK.
5. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E10-batch-GAM-2k.toml`, E10 T11): the scenario's conditions as the game holds them (game +0x1F89C: the victory's code, its standard and computers flags), the conquest flag (0x69951C), a town's owner, the players' records, the scenario's end (0x6972B8, its result 0x699510), the message boxes' texts as the records they were written from.
6. Tiles are (column, row) from 0 at the top left; a town's entrance is the tile its gate stands on. A step: click the target once (the path's marks show), then again (the hero goes).
7. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-2-8 — The capture goal without the standard victory: every enemy beaten, the town neutral (§1.4) (GAM-2-8, GAM-VIC-015, GAM-END-004)

- Red hero **GAM-2-8c** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Archangel
- Blue hero **GAM-2-8d** (Ivor, specialty creature Wood Elf): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Wood Elf

1. Red's turn, day 1: note the conditions and the players' records.
2. GAM-2-8c at (12, 17) steps onto Blue's GAM-2-8d at (14, 17): auto combat. Note the winner, every box after the battle in order, Blue's record, the conquest flag and whether the scenario ended.
3. If the scenario has not ended: End Turn twice; note every box and whether the scenario ended (days 2 and 3).

**Record**

- before: the conditions; Red's and Blue's records; ended?: conditions: victory 6 (standard 0, computers 0); met no; loss 255 (none); red: heroes 1; towns 1; days -1; out 0; human 1; blue: heroes 1; towns 0; days -1; out 0; human 0; ended: no
- the battle: the winner; the boxes in order; Blue's record; the conquest flag; ended? (its result, the screen): winner: attacker; boxes: battle (the hero on 13,17); message GENRLTXT:31; message GENRLTXT:6; blue: heroes 0; towns 0; days -1; out 1; human 0; the Grail and the conquest: at -1,-1,255 (present 0); finder none; conquest 0; conditions: victory 6 (standard 0, computers 0); met no; loss 255 (none); ended: no; the walk: no
- End Turn (day 1): the boxes; ended?; the date: boxes: none; Red's day 2: none; ended: no; the step: no; date: month 1, week 1, day 2
- End Turn (day 2): the boxes; XT's owner; ended?; the date: boxes: none; Red's day 3: none; XT: neutral; ended: no; the step: no; date: month 1, week 1, day 3
- anything odd: the game's version; the difficulty: SoD; easy; 2 dialog(s) after the walk to [14, 17]
