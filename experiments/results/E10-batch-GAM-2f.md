# E10 batch GAM-2f — results

> Played by the capture harness on 2026-12-03 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-2f.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; a single scenario (Red human, the others the computer's), difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory.

Map file: `E10-batch-GAM-2f.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `78a62a48`.** The map's description in the scenario list starts with "Stamp 78a62a48.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

**Conditions: victory `hero` at [14, 17] (the standard victory too).** Check them in the scenario information before you start.

**Teams: blue; red.** The map makes them allies; any other player plays alone.

1. Copy `E10-batch-GAM-2f.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map as a single scenario: *New Game → Single Scenario*, Red human (Blue is the computer's), difficulty **Easy**, Red's starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. A battle: auto combat. Every message box is noted (its text's record or, played by hand, its words) and closed with its OK.
5. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E10-batch-GAM-2f.toml`, E10 T11): the scenario's conditions as the game holds them (game +0x1F89C: the victory's code, 255 the standard alone, its flags, the hero's type; the loss), the teams (+0x1F879), the scenario information (I on the map), the players' records, the scenario's end (0x6972B8, its result 0x699510), the message boxes' texts as the records they were written from.
6. Tiles are (column, row) from 0 at the top left; a town's entrance is the tile its gate stands on. A step: click the target once (the path's marks show), then again (the hero goes).
7. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-2-3 — The hero goal's start drop on a map with teams: Red on team 1, the hero Blue's (A-59) (GAM-2-3, A-59, GAM-VIC-002, GAM-VIC-009)

- Red hero **GAM-2-3** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Archangel
- Blue hero **GAM-2-3b** (Ivor, specialty creature Wood Elf): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Wood Elf

1. Red's turn, day 1: note the teams, the scenario's conditions as the game holds them and the players' records.
2. Open the scenario information (I): note its victory and loss marks and texts; close it.
3. GAM-2-3 at (12, 17) steps onto Blue's GAM-2-3b at (14, 17): auto combat. Note the winner, every box after the battle in order, the conditions and whether the scenario ended (a won box, the won screen).
4. If the scenario has not ended: End Turn; Blue's turn is the computer's. Note every box and whether the scenario ended; on Red's day 2 note the conditions and Blue's record.

**Record**

- before: the teams; the conditions; Red's and Blue's records; ended?: teams: red 1, blue 0, tan 0, green 0, orange 0, purple 0, teal 0, pink 0; conditions: victory 255 (the standard alone); met no; loss 255 (none); red: heroes 1; towns 1; days -1; out 0; human 1; blue: heroes 1; towns 1; days -1; out 0; human 0; ended: no
- the scenario information: the conditions' marks; its texts (victory, loss): marks: scnrloss.def frame 3 / scnrvict.def frame 11; texts: [other: 9 characters] / [GENRLTXT:662] / [GENRLTXT:522] / [GENRLTXT:521] / [GENRLTXT:78] / [GENRLTXT:519] / [GENRLTXT:518] / [GENRLTXT:228] / [GENRLTXT:235] / 80% / [ARRAYTXT:10] / [other: 9 characters] / [other: 20 characters][ARRAYTXT:142][other: 20 characters] / [other: 48 characters] / [other: 54 characters] / [other: 47 characters] / [other: 16 characters] / [GENRLTXT:392]: / [GENRLTXT:391]: / [GENRLTXT:499] / [GENRLTXT:498] / [GENRLTXT:497] / [GENRLTXT:496] / [GENRLTXT:495] / [GENRLTXT:219]: / [GENRLTXT:493]:; dialog: 0x641710; screen: <out>/info.xwd
- the battle: the winner; the stacks at the end: winner: attacker; end: attacker 10 Archangels | defender none
- after the battle: the boxes in order; the conditions; Blue's record; ended? (its result, the screen): boxes: battle (the hero on 13,17); message GENRLTXT:31; conditions: victory 255 (the standard alone); met no; loss 255 (none); blue: heroes 0; towns 1; days -1; out 0; human 0; ended: no; the walk: no
- End Turn (if played): the boxes; ended?; Red's day 2: the conditions; Blue's record; the date: boxes: none; Red's day 2: none; ended: no; the step: no; conditions: victory 255 (the standard alone); met no; loss 255 (none); blue: heroes 0; towns 1; days -1; out 0; human 0; date: month 1, week 1, day 2
- anything odd: the game's version; the difficulty: SoD; easy; 1 dialog(s) after the walk to [14, 17]
