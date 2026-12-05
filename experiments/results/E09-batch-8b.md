# E09 batch TWN-8b — results

> Played by the capture harness on 2026-12-05 (`clients/capture/h3adv.py batch clients/capture/batches/E09-batch-8b.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory.

Map file: `E09-batch-8b.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `ccf09a8d`.** The map's description in the scenario list starts with "Stamp ccf09a8d.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

1. Copy `E09-batch-8b.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human, difficulty **Easy**, both players' starting bonus Gold; leave each player's town the Castle. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E09-batch-8b.toml`, E09 T75): the obelisks' count and marks, each player's faction at the setup, the puzzle's uncovered ranks (`puzzle_shown_mask`) and their pieces, the Grail's place, the messages. Played by hand, count the puzzle's uncovered pieces and note which (their places in the picture).
5. Tiles are (column, row) from 0 at the top left. A visit: click the obelisk once (the path's marks show), then again (the hero goes and visits). The puzzle map: the Adventure Options' Puzzle Map button.
6. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## TWN-8-1 — The puzzle's count for v of five obelisks (TD-43): Red's pieces after each first visit, a repeat visit (TD-43, TWN-PUZ-001, TWN-OBL-001)

- Red hero **TWN-8-1** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 2 Angel

1. Red's turn, day 1, before any hero moves. Note the obelisks' count and their indices by tile, each player's faction at the setup, the Grail's place, Red's puzzle (Adventure Options, Puzzle Map: how many pieces, which).
2. TWN-8-1 (8, 12) visits O1 (8, 10): note the message and the puzzle that opens (how many pieces, which), the obelisks' marks. Close it.
3. The same for O2 (11, 10), O3 (14, 10), O4 (17, 10) and O5 (20, 10), in that order.
4. TWN-8-1 visits O5 again: note the message, whether a puzzle opens, the marks. (TWN-8-2's Blue turn follows.)

**Record**

- day 1 at the start: the obelisks' count and indices; each player's faction at the setup; the Grail's place; Red's puzzle (pieces, which): obelisks: count 5; 0 (8,10): none; 1 (11,10): none; 2 (14,10): none; 3 (17,10): none; 4 (20,10): none; factions: red castle (0), blue castle (0); the others -1; the Grail: at 18,22,0 (present 1); finder none; conquest 0; Red's puzzle: red, castle (0): 0 pieces; ranks none; pieces none; Red's marks: 0 of 5; bonus: 0
- after O1 (v = 1): the message; the puzzle's pieces (how many, which); the marks: dialogs: message ADVEVENT:96; puzzle (6 pieces); puzzle: red, castle (0): 6 pieces; ranks 0, 1, 2, 4, 5, 6; pieces 2, 7, 47, 4, 19, 45; Red's marks: 1 of 5; bonus: 0; marks: 0 (8,10): red; 1 (11,10): none; 2 (14,10): none; 3 (17,10): none; 4 (20,10): none
- after O2 (v = 2): the message; the puzzle's pieces; the marks: dialogs: message ADVEVENT:96; puzzle (14 pieces); puzzle: red, castle (0): 14 pieces; ranks 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14, 15; pieces 2, 7, 47, 4, 19, 45, 11, 10, 38, 46, 13, 5, 36, 9; Red's marks: 2 of 5; bonus: 0; marks: 0 (8,10): red; 1 (11,10): red; 2 (14,10): none; 3 (17,10): none; 4 (20,10): none
- after O3 (v = 3): the message; the puzzle's pieces; the marks: dialogs: message ADVEVENT:96; puzzle (23 pieces); puzzle: red, castle (0): 23 pieces; ranks 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 22, 24; pieces 2, 7, 47, 39, 4, 19, 45, 11, 10, 38, 46, 13, 5, 14, 36, 9, 31, 44, 25, 8, 37, 15, 3; Red's marks: 3 of 5; bonus: 0; marks: 0 (8,10): red; 1 (11,10): red; 2 (14,10): red; 3 (17,10): none; 4 (20,10): none
- after O4 (v = 4): the message; the puzzle's pieces; the marks: dialogs: message ADVEVENT:96; puzzle (34 pieces); puzzle: red, castle (0): 34 pieces; ranks 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 35; pieces 2, 7, 47, 39, 4, 19, 45, 11, 10, 38, 46, 13, 5, 14, 36, 9, 31, 44, 25, 8, 37, 28, 15, 40, 3, 16, 32, 12, 18, 33, 20, 17, 43, 34; Red's marks: 4 of 5; bonus: 0; marks: 0 (8,10): red; 1 (11,10): red; 2 (14,10): red; 3 (17,10): red; 4 (20,10): none
- after O5 (v = 5): the message; the puzzle's pieces; the marks: dialogs: message ADVEVENT:96; puzzle (48 pieces); puzzle: red, castle (0): 48 pieces; ranks 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47; pieces 2, 7, 47, 39, 4, 19, 45, 11, 10, 38, 46, 13, 5, 14, 36, 9, 31, 44, 25, 8, 37, 28, 15, 40, 3, 16, 32, 12, 18, 33, 20, 17, 43, 24, 21, 34, 35, 6, 41, 30, 1, 26, 42, 0, 27, 29, 23, 22; Red's marks: 5 of 5; bonus: 0; marks: 0 (8,10): red; 1 (11,10): red; 2 (14,10): red; 3 (17,10): red; 4 (20,10): red
- O5 again: the message; a puzzle or none; the marks: dialogs: message ADVEVENT:97; puzzle windows: none; the shown mask after: 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47; marks: 0 (8,10): red; 1 (11,10): red; 2 (14,10): red; 3 (17,10): red; 4 (20,10): red
- anything odd: the game's version; the difficulty: SoD; easy; 1 dialog(s) after the walk to [8, 10]; 1 dialog(s) after the walk to [11, 10]; 1 dialog(s) after the walk to [14, 10]; 1 dialog(s) after the walk to [17, 10]; 1 dialog(s) after the walk to [20, 10]; 1 dialog(s) after the key; not in the procedure: TWN-8-1 steps off O5 (its tile after; the dialogs; the marks): 20,9,0; none; 0 (8,10): red; 1 (11,10): red; 2 (14,10): red; 3 (17,10): red; 4 (20,10): red

## TWN-8-2 — The order of the puzzle's first pieces for two colours on the same faction (TD-44): Blue's pieces after two visits against Red's (TD-44, TWN-PUZ-002, TWN-OBL-001)

- Blue hero **TWN-8-2** (Sorsha, specialty creature Swordsman): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 2 Angel

1. Blue's turn, day 1, before any hero moves. Note Blue's puzzle (Adventure Options, Puzzle Map: how many pieces, which) and the obelisks' marks.
2. TWN-8-2 (24, 12) visits O5 (20, 10): note the message and the puzzle (how many pieces, which), the marks.
3. TWN-8-2 visits O4 (17, 10): note the same.

**Record**

- Blue's day 1 at the start: Blue's puzzle (pieces, which); the marks: Blue's puzzle: blue, castle (0): 0 pieces; ranks none; pieces none; Blue's marks: 0 of 5; bonus: 0; marks: 0 (8,10): red; 1 (11,10): red; 2 (14,10): red; 3 (17,10): red; 4 (20,10): red
- after O5 (Blue's v = 1): the message; the puzzle's pieces (how many, which); the marks: dialogs: message ADVEVENT:96; puzzle (6 pieces); puzzle: blue, castle (0): 6 pieces; ranks 0, 1, 3, 4, 5, 10; pieces 2, 7, 39, 4, 19, 46; Blue's marks: 1 of 5; bonus: 0; marks: 0 (8,10): red; 1 (11,10): red; 2 (14,10): red; 3 (17,10): red; 4 (20,10): red, blue
- after O4 (Blue's v = 2): the message; the puzzle's pieces; the marks: dialogs: message ADVEVENT:96; puzzle (14 pieces); puzzle: blue, castle (0): 14 pieces; ranks 0, 1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14, 16; pieces 2, 7, 39, 4, 19, 45, 11, 10, 38, 46, 13, 5, 36, 31; Blue's marks: 2 of 5; bonus: 0; marks: 0 (8,10): red; 1 (11,10): red; 2 (14,10): red; 3 (17,10): red, blue; 4 (20,10): red, blue
- anything odd: 1 dialog(s) after the walk to [20, 10]; 1 dialog(s) after the walk to [17, 10]
