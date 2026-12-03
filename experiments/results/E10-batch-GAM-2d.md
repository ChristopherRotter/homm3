# E10 batch GAM-2d — results

> Played by the capture harness on 2026-12-03 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-2d.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory.

Map file: `E10-batch-GAM-2d.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `29748dfb`.** The map's description in the scenario list starts with "Stamp 29748dfb.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

**Conditions: victory `transport` at [12, 14].** Check them in the scenario information before you start.

1. Copy `E10-batch-GAM-2d.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human, difficulty **Easy**, both players' starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above, and the scenario information's victory with the conditions above.
4. Every message box is noted (its text's record or, played by hand, its words) and closed with its OK.
5. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E10-batch-GAM-2d.toml`, E10 T11): a town's visitor and garrison hero, a hero's tile and worn artifacts, the scenario's end (0x6972B8, its result 0x699510), the message boxes' texts as the records they were written from.
6. Tiles are (column, row) from 0 at the top left; a town's entrance is the tile its gate stands on. A step: click the target once (the path's marks show), then again (the hero goes).
7. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-2-7 — The transport goal's moment: the visit only, or any check while in the town (D-90) (GAM-2-7, D-90, GAM-VIC-014)

- Red hero **GAM-2-7** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; Centaurs Axe (right hand); no spells; army 10 Pikeman
- Blue hero **GAM-2-7b** (Valeska, specialty creature Archer): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 5 Archer

1. Red's turn, day 1: note RT's visitor and garrison hero, GAM-2-7's tile and worn artifacts, and whether the scenario ended. End Turn: note every box and whether the scenario ended.
2. Blue's turn, day 1: End Turn: note every box and whether the scenario ended.
3. Red's turn, day 2: note the boxes of the turn's start and whether the scenario ended.
4. GAM-2-7 walks one step south, to (12, 15) (out of the town): note the boxes and whether the scenario ended.
5. GAM-2-7 walks back onto RT's entrance (12, 14) (the town's visit): note the boxes in order, the town screen, and whether the scenario ended (its result, the screen).

**Record**

- before: RT's visitor and garrison hero; GAM-2-7's tile and worn artifacts; ended?: standing: GAM-2-7; visitor: none; garrison hero: none; GAM-2-7 on: 12,14,0; worn: Centaurs Axe (right hand), Catapult (war machine 4); ended: no
- Red's End Turn (day 1): the boxes; ended?: boxes: none; ended: no; the step: no; Blue's start: GENRLTXT:14
- Blue's End Turn (day 1): the boxes; ended?: boxes: none; ended: no; the step: no
- Red's day-2 start: the boxes; ended?: boxes: GENRLTXT:14; ended: no; current: red; date: month 1, week 1, day 2
- out of the town (12, 15): the boxes; ended?: boxes: none; GAM-2-7 on: 12,15,0; standing: none; ended: no; the walk: no
- back in (the visit): the boxes in order; the town screen; ended? (its result, the screen): order: message GENRLTXT:293; town screen: no; ended: yes (result 1); the walk: result 1 (the display: <out>/ended.xwd)
- anything odd: the game's version; the difficulty: SoD; easy; 1 dialog(s) after the walk to [12, 14]
