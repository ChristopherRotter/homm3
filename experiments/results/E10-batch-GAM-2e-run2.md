# E10 batch GAM-2e — results

> Played by the capture harness on 2026-12-03 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-2e.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory.

Map file: `E10-batch-GAM-2e.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `10b91047`.** The map's description in the scenario list starts with "Stamp 10b91047.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

**Conditions: victory `resources`.** Check them in the scenario information before you start.

1. Copy `E10-batch-GAM-2e.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human, difficulty **Easy**, both players' starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above, and the scenario information's victory with the conditions above.
4. Every message box is noted (its text's record or, played by hand, its words) and closed with its OK.
5. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E10-batch-GAM-2e.toml`, E10 T11): the players' treasuries (player +0x9C), the trade window's state (its pair, rate and amount), the scenario's end (0x6972B8, its result 0x699510), the message boxes' texts as the records they were written from.
6. Tiles are (column, row) from 0 at the top left. A town is opened from the town list (no hero visits it).
7. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-2-11 — The resources goal reached by a trade: spent before End Turn, then kept (decision 36) (GAM-2-11, GAM-VIC-003, GAM-VIC-006)

- Red hero **GAM-2-11** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Pikeman
- Blue hero **GAM-2-11b** (Valeska, specialty creature Archer): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 5 Archer

1. Red's turn, day 1: note Red's and Blue's treasuries and whether the scenario ended.
2. Open RT (12, 14) from the town list, its Marketplace: give gold, want wood, one wood; Trade. Note the rate, Red's wood and gold, the boxes and whether the scenario ended; close the window and the town screen and note it again.
3. Open RT again: the hall, the Tavern, Build. Note Red's wood and gold, the boxes and whether the scenario ended; close the town screen.
4. End Turn: note every box of the turn's end and whether the scenario ended. Blue's turn: End Turn, the same notes.
5. Red's turn, day 2: note the turn start's boxes, Red's wood and whether the scenario ended.
6. Open RT, its Marketplace: give gold, want wood, five wood; Trade. Note Red's wood and gold, the boxes and whether the scenario ended; close the window and the town screen and note it again.
7. End Turn: note every box of the turn's end and whether the scenario ended (its result, the screen).

**Record**

- before: Red's and Blue's treasuries; ended?: red: 30 wood, 15 mercury, 30 ore, 15 sulfur, 15 crystal, 15 gems, 30900 gold; blue: 30 wood, 15 mercury, 30 ore, 15 sulfur, 15 crystal, 15 gems, 30500 gold; ended: no
- day 1, the trade: the rate; Red's wood and gold; the boxes; ended? (in the window; the town screen closed): pair: gold for wood; rate: 2500 gold for 1 wood; slider: wanted; amount: 1; the trade's change: +1 wood, -2500 gold; treasury: 31 wood, 15 mercury, 30 ore, 15 sulfur, 15 crystal, 15 gems, 28400 gold; ended (in the window): no; boxes: none; ended (closed): no; the step: no
- day 1, the Tavern built: Red's wood and gold; the boxes; ended?: treasury: 26 wood, 15 mercury, 30 ore, 15 sulfur, 15 crystal, 15 gems, 27900 gold; RT's buildings: 5, 10, 14, 23; boxes: none; ended: no; the step: no
- Red's End Turn (day 1): the boxes; ended?: boxes: none; ended: no; the step: no; Blue's start: GENRLTXT:14; Blue: 30 wood, 15 mercury, 30 ore, 15 sulfur, 15 crystal, 15 gems, 30500 gold
- Blue's End Turn (day 1): the boxes; ended?: boxes: none; ended: no; the step: no
- Red's day-2 start: the boxes; Red's wood; ended?: boxes: GENRLTXT:14; treasury: 26 wood, 15 mercury, 30 ore, 15 sulfur, 15 crystal, 15 gems, 28400 gold; ended: no; current: red; date: month 1, week 1, day 2
- day 2, the trade: Red's wood and gold; the boxes; ended? (in the window; the town screen closed): rate: 2500 gold for 1 wood; amount: 5; the trade's change: +5 wood, -12500 gold; treasury: 31 wood, 15 mercury, 30 ore, 15 sulfur, 15 crystal, 15 gems, 15900 gold; ended (in the window): no; boxes: none; ended (closed): no; the step: no
- Red's End Turn (day 2): the boxes; ended? (its result, the screen): boxes: GENRLTXT:279; treasury: 31 wood, 15 mercury, 30 ore, 15 sulfur, 15 crystal, 15 gems, 15900 gold; ended: yes (result 1); the step: result 1 (the display: <out>/ended.xwd); current: red
- anything odd: the game's version; the difficulty: SoD; easy
