# E10 batch GAM-2a — results

> Played by the capture harness on 2026-12-03 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-2a.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory.

Map file: `E10-batch-GAM-2a.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `44c6909a`.** The map's description in the scenario list starts with "Stamp 44c6909a.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

**Conditions: victory `creatures`.** Check them in the scenario information before you start.

1. Copy `E10-batch-GAM-2a.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human, difficulty **Easy**, both players' starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above, and the scenario information's victory with the conditions above.
4. Every message box is noted (its text's record or, played by hand, its words) and closed with its OK.
5. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E10-batch-GAM-2a.toml`, E10 T11): a player's record (game +0x20AD0 + 0x168 x colour: the heroes +0x1, the towns +0x3E, the human flag +0xE2) and its hero list, a town's garrison and garrison hero (+0xC), a hero's army, the scenario's end (0x6972B8, its result 0x699510), the message boxes' texts as the records they were written from.
6. Tiles are (column, row) from 0 at the top left; a town's entrance is the tile its gate stands on. A step: click the target once (the path's marks show), then again (the hero goes).
7. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-2-1 — The creatures goal and a garrison hero's army: counted once or twice (A-60, D-86) (GAM-2-1, A-60, D-86, GAM-VIC-005)

- Red hero **GAM-2-1** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Pikeman
- Blue hero **GAM-2-1b** (Ivor, specialty creature Wood Elf): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 5 Wood Elf

1. Red's turn, day 1: note Red's record and hero list, RT's garrison and garrison hero, GAM-2-1's army, and whether the scenario ended.
2. GAM-2-1 at (12, 17) walks onto RT's entrance (12, 14) (the town screen: a town's visit). Note whether the scenario ended at the visit (a won box, the won screen).
3. In the town screen move GAM-2-1 into the garrison row (its portrait below, then the garrison's above). Note RT's garrison hero and garrison, Red's record and hero list, every box, and whether the scenario ended. Close the town screen; note again.
4. If the scenario has not ended: End Turn. Note every box of the turn's end and whether the scenario ended (a won box, the won screen) before Blue's turn.
5. Blue's turn, day 1: End Turn; note every box and whether the scenario ended.
6. Red's turn, day 2 (the control): open RT from the town list, its Guardhouse: hire five Pikemen (they join the garrison hero's army). Note GAM-2-1's army, the boxes and whether the scenario ended; close the town screen and note it again.
7. End Turn: note every box of the turn's end and whether the scenario ended (its result, the screen).

**Record**

- before: Red's record and hero list; RT's garrison and garrison hero; GAM-2-1's army; ended?: red: heroes 1; towns 1; days -1; out 0; human 1; hero list: 1: GAM-2-1; RT garrison: empty; garrison hero: none; GAM-2-1: 0: 10 Pikemen; ended: no
- the visit (GAM-2-1 on RT's gate): the boxes; ended?: boxes: none; standing: GAM-2-1; ended: no
- after the move into the garrison (the town screen): RT's garrison hero and garrison; Red's record and hero list; the boxes; ended?: garrison hero: GAM-2-1; garrison: empty; standing: GAM-2-1; red: heroes 0; towns 1; days -1; out 0; human 1; hero list: 0; messages: none; ended: no
- the town screen closed: the boxes; ended? (its result, the screen): boxes: none; ended: no; the walk: no; garrison hero: GAM-2-1; hero list: 0
- End Turn (if played): the turn's end's boxes; ended? (its result, the screen); whose turn next: boxes: none; ended: no; the step: no; current: blue; Blue's start: GENRLTXT:14
- Blue's End Turn (day 1): the boxes; ended?: boxes: none; ended: no; the step: no; Red's day-2 start: GENRLTXT:14
- day 2, five Pikemen hired: GAM-2-1's army; RT's garrison hero; the boxes; ended? (the town screen closed): GAM-2-1: 0: 15 Pikemen; garrison hero: GAM-2-1; ended (in the town): no; boxes: none; ended (closed): no; the step: no
- Red's End Turn (day 2): the boxes; ended? (its result, the screen): boxes: GENRLTXT:277; ended: yes (result 1); the step: result 1 (the display: <out>/ended.xwd); current: red
- anything odd: the game's version; the difficulty: SoD; easy
