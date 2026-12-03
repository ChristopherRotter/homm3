# E10 batch GAM-2i — results

> Played by the capture harness on 2026-12-03 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-2i.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory. The map started anew 1 more time(s) by the recipe's `new_game` steps (new games, no save loaded). Game 2: a single scenario, easy.

Map file: `E10-batch-GAM-2i.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `3868a4b5`.** The map's description in the scenario list starts with "Stamp 3868a4b5.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

**Conditions: loss `hero` at [12, 17].** Check them in the scenario information before you start.

1. Copy `E10-batch-GAM-2i.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Game 1: start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human, difficulty **Easy**, both players' starting bonus Gold. Game 2: start it anew as a single scenario: *New Game → Single Scenario*, Red human (Blue the computer's), **Easy**, Red's starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. A battle: auto combat. Every message box is noted (its text's record or, played by hand, its words) and closed with its OK.
5. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E10-batch-GAM-2i.toml`, E10 T11): the scenario's conditions as the game holds them (game +0x1F89C to +0x1F90C: the loss's code, 255 none, its hero's type, met and by whom), the players' records, the scenario's end (0x6972B8, its result 0x699510), the message boxes' texts as the records they were written from.
6. Tiles are (column, row) from 0 at the top left; a town's entrance is the tile its gate stands on. A step: click the target once (the path's marks show), then again (the hero goes).
7. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-2-5 — The hero loss with two human teams (dropped) and with one human (D-89) (GAM-2-5, D-89, GAM-VIC-002, GAM-LOS-002)

- Red hero **GAM-2-5** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Peasant
- Blue hero **GAM-2-5b** (Ivor, specialty creature Wood Elf): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 5 Wood Elf

1. Game 1 (hot seat), Red's turn, day 1: note the conditions and Red's record.
2. GAM-2-5 at (12, 17) attacks the Archangels at (13, 17): auto combat; Red loses its hero. Note every box after the battle in order, the conditions, Red's record and whether the scenario ended (a lost box, the lost screen).
3. If Red's map stays: End Turn; note every box and whether the scenario ended before Blue's turn.
4. Game 2 (a single scenario): note the conditions; GAM-2-5 attacks the Archangels again (auto combat). Note every box after the battle in order and whether the scenario ended (its result, the screen).

**Record**

- game 1, before: the conditions; Red's record; ended?: conditions: victory 255 (the standard alone); met no; loss 255 (none); red: heroes 1; towns 1; days -1; out 0; human 1; ended: no
- game 1, the battle: the winner; the boxes in order; the conditions; Red's record; ended? (its result, the screen): winner: defender; boxes: battle (the hero on 12,17); conditions: victory 255 (the standard alone); met no; loss 255 (none); red: heroes 0; towns 1; days -1; out 0; human 1; current: red; ended: no; the walk: no
- game 1, End Turn (if played): the boxes; ended?; whose turn: boxes: none; the next turn: GENRLTXT:14; ended: no; the step: no; current: blue
- game 2, before: the conditions; Red's and Blue's records; ended?: conditions: victory 255 (the standard alone); met no; loss 1 (hero GAM-2-5); loss met no; red: heroes 1; towns 1; days -1; out 0; human 1; blue: heroes 1; towns 1; days -1; out 0; human 0; ended: no
- game 2, the battle: the winner; the boxes in order; the conditions; ended? (its result, the screen): winner: defender; boxes: battle (the hero on 12,17); message GENRLTXT:254; conditions: victory 255 (the standard alone); met no; loss 1 (hero GAM-2-5); loss met by red; ended: yes (result 0); the walk: result 0 (the display: <out>/ended.xwd)
- anything odd: the game's version; the difficulty: SoD; easy; 1 dialog(s) after the walk to [13, 17]
