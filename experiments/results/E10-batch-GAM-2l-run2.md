# E10 batch GAM-2l — results

> Played by the capture harness on 2026-12-03 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-2l.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; a single scenario (Red human, the others the computer's), difficulty Hard, the starting bonus gold, Show Route on; read from the game's memory. The map started anew 2 more time(s) by the recipe's `new_game` steps (new games, no save loaded).

> The score screens (the dumps `score-game1.xwd` to `score-game3.xwd`, looked at by the worker agent, not committed): game 1 total time 1, base score 249, Hard, final score 323; game 2 1, 224, Hard, 291; game 3 22, 220, Hard, 285.

Map file: `E10-batch-GAM-2l.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `fda386d9`.** The map's description in the scenario list starts with "Stamp fda386d9.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Hard.** Choose it in the scenario list before you start.

1. Copy `E10-batch-GAM-2l.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map as a single scenario: *New Game → Single Scenario*, Red human (Blue is the computer's), difficulty **Hard**, Red's starting bonus Gold; each game anew. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. A battle: auto combat. Every message box is noted (its text's record or, played by hand, its words) and closed with its OK. On the won screen note the score screen's five values, then enter the name Red; the high score's entry is read.
5. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E10-batch-GAM-2l.toml`, E10 T11): the Grail's place (game +0x1F690 column, +0x1F692 row, +0x1F694 level, +0x1F696 present; written for game 1's dig), `grail_finder` 0x69950C, the conquest flag 0x69951C, the date, Red's towns (+0x3E), a hero's backpack, a town's buildings, the scenario's end (0x6972B8, its result 0x699510), the new high score's entry (the manager 0x6993CC's scenarios' table, the row high_score_newest 0x67F1F8), the message boxes' texts as the records they were written from.
6. Tiles are (column, row) from 0 at the top left; a town's entrance is the tile its gate stands on. A step: click the target once (the path's marks show), then again (the hero goes).
7. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-2-10 — The score's Grail bonus: dug up and kept, or built from an event's gift (D-88) (GAM-2-10, D-88, GAM-SCO-001, GAM-SCO-002)

- Red hero **GAM-2-10** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Pikeman
- Red hero **GAM-2-10f** (Sorsha, specialty creature Swordsman): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Archangel
- Blue hero **GAM-2-10b** (Ivor, specialty creature Wood Elf): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Wood Elf

1. Game 1, Red's turn, day 1: the Grail placed under GAM-2-10 (12, 17) (the harness writes its place; by hand: a shipped map's Grail and its puzzle). Note the Grail's place and finder; GAM-2-10 digs (D): note the boxes, the finder and GAM-2-10's backpack.
2. GAM-2-10f at (20, 17) steps onto Blue's GAM-2-10b at (21, 17): auto combat; Blue is out. Note the boxes, the conquest flag, Red's towns, the date and the won screen; then the score screen's values and the high score's entry (the name Red).
3. Game 2 (a new game): GAM-2-10 steps onto the event at (12, 16) (the Grail given: its box), then onto RT's gate (12, 14); in the town screen click the hall and answer yes to the Grail's question. Note the boxes, RT's buildings, GAM-2-10's backpack and the finder.
4. GAM-2-10f beats GAM-2-10b as in game 1: note the boxes, the conquest flag, Red's towns, the date, the won screen, the score screen's values and the high score's entry.

**Record**

- game 1, before: the Grail (place, present, finder, conquest); the date; Red's record: the Grail: at 12,17,0 (present 1); finder none; conquest 0; date: month 1, week 1, day 1; red: heroes 3; towns 1; days -1; out 0; human 1
- game 1, the dig: the boxes in order; the Grail's finder; GAM-2-10's backpack: boxes: message GENRLTXT:16 [other: 94 characters]; message GENRLTXT:16 [other: 174 characters]; the Grail: at 12,17,0 (present 0); finder red; conquest 0; backpack: The Grail; worn: Catapult (war machine 4)
- game 1, the battle: the winner; the boxes in order; the Grail and the conquest; Red's towns; the date; ended? (its result, the screen): winner: attacker; boxes: battle (the hero on 20,17); message GENRLTXT:6; message GENRLTXT:660; the Grail: at 12,17,0 (present 0); finder red; conquest 1; red: heroes 3; towns 1; days -1; out 0; human 1; date: month 1, week 1, day 1; ended: yes (result 1); the walk: result 1 (the display: <out>/ended.xwd)
- game 1, the score: the high score's entry (score, days): score 323; days 1
- game 2, the event: the boxes in order; GAM-2-10's backpack: boxes: message GENRLTXT:16 [other: 38 characters]; backpack: The Grail; worn: Catapult (war machine 4)
- game 2, the Grail built: the boxes and questions in order; RT's buildings; GAM-2-10's backpack; the Grail's finder: in the town: question GENRLTXT:598 (yes); RT built: 10, 23, 26, 30; backpack: none; the Grail: at -1,-1,255 (present 0); finder none; conquest 0; the walk's boxes: none; ended: no
- game 2, the battle: the winner; the boxes in order; the Grail and the conquest; Red's towns; the date; ended? (its result, the screen): winner: attacker; boxes: battle (the hero on 20,17); message GENRLTXT:31; message GENRLTXT:6; message GENRLTXT:660; the Grail: at -1,-1,255 (present 0); finder none; conquest 1; red: heroes 3; towns 1; days -1; out 0; human 1; date: month 1, week 1, day 1; ended: yes (result 1); the walk: result 1 (the display: <out>/ended.xwd)
- game 2, the score: the high score's entry (score, days): score 291; days 1
- anything odd: the game's version; the difficulty: SoD; hard; 2 dialog(s) after the key; 2 dialog(s) after the walk to [21, 17]; 1 dialog(s) after the walk to [12, 16]; 3 dialog(s) after the walk to [21, 17]

## GAM-2-9 — The score's Hard factor on a base that is a multiple of 10 (A-63) (GAM-2-9, A-63, GAM-SCO-001, GAM-SCO-002)

- Red hero **GAM-2-9** (Edric, specialty creature Griffin): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Pikeman

1. Game 3 (a new game), Red's turn: the date written as month 1, week 4, day 1 (day 22; by hand: play to day 22 without a second town). Note the date, Red's towns and the Grail's finder.
2. GAM-2-10f beats GAM-2-10b as in game 1: note the boxes, the conquest flag, Red's towns, the date, the won screen, the score screen's values and the high score's entry.

**Record**

- game 3, before: the date; Red's record; the Grail and the conquest: date: month 1, week 4, day 1; red: heroes 3; towns 1; days -1; out 0; human 1; the Grail: at -1,-1,255 (present 0); finder none; conquest 0
- game 3, the battle: the winner; the boxes in order; the Grail and the conquest; Red's towns; the date; ended? (its result, the screen): winner: attacker; boxes: battle (the hero on 20,17); message GENRLTXT:6; message GENRLTXT:660; the Grail: at -1,-1,255 (present 0); finder none; conquest 1; red: heroes 3; towns 1; days -1; out 0; human 1; date: month 1, week 4, day 1; ended: yes (result 1); the walk: result 1 (the display: <out>/ended.xwd)
- game 3, the score: the high score's entry (score, days): score 285; days 22
- anything odd: 2 dialog(s) after the walk to [21, 17]
