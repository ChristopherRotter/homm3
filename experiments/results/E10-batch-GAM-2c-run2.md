# E10 batch GAM-2c — results

> Played by the capture harness on 2026-12-03 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-2c.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory. Started again 2 time(s) for the recipe's `require` (the Peasants' aggression 5 to 7 (a join for gold); the Peasants' aggression 5 to 7 (a join for gold) missing). The map started anew 1 more time(s) by the recipe's `new_game` steps (new games, no save loaded).

Map file: `E10-batch-GAM-2c.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `05dd967e`.** The map's description in the scenario list starts with "Stamp 05dd967e.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

**Conditions: victory `monster` at [14, 16].** Check them in the scenario information before you start.

1. Copy `E10-batch-GAM-2c.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human, difficulty **Easy**, both players' starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above, and the scenario information's victory with the conditions above. The map is played twice (game 1, game 2): each time a new game.
4. Every question is answered as the procedure says; every message box is noted (its text's record or, played by hand, its words) and closed with its OK.
5. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E10-batch-GAM-2c.toml`, E10 T11): the monster's tile word (its creature, count and aggression), a hero's army, a player's resources, the questions' and boxes' texts as the records they were written from, the scenario's end (0x6972B8, its result 0x699510).
6. Tiles are (column, row) from 0 at the top left. A step: click the target once (the path's marks show), then again (the hero goes).
7. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-2-6 — The monster goal met by a join for gold and by a flight (§1.3) (GAM-2-6, GAM-VIC-011)

- Red hero **GAM-2-6** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; Expert Diplomacy; no artifacts; no spells; army 20 Swordsman
- Opponent: 10 Peasant (wandering monster, friendly, may flee)
- Blue hero **GAM-2-6b** (Valeska, specialty creature Archer): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 5 Archer

1. Game 1, Red's turn, day 1: note the monster at (14, 16) (creature, count, aggression), GAM-2-6's army, Red's gold and whether the scenario ended.
2. GAM-2-6 at (10, 16) walks onto the monster (14, 16): the offer to join for gold: Yes. Note the questions and boxes in order, GAM-2-6's army, Red's gold, the monster's tile, whether the scenario ended (its result, the screen).
3. Game 2: start the map again (a new game, the same settings). Red's turn, day 1: the same notes as in game 1.
4. GAM-2-6 walks onto the monster: the offer to join for gold: No; the offer to let it flee ("pursue them?"): No. Note the questions and boxes in order, GAM-2-6's army and tile, the monster's tile, whether the scenario ended (its result, the screen).

**Record**

- game 1, before: the monster (creature, count, aggression); GAM-2-6's army; Red's gold; ended?: monster: 10 Peasants; aggression: 6; GAM-2-6: 0: 20 Swordsmen; treasury: 30 wood, 15 mercury, 30 ore, 15 sulfur, 15 crystal, 15 gems, 30800 gold; ended: no
- game 1, the join for gold: the questions and boxes in order; GAM-2-6's army; Red's gold; the monster's tile; ended? (its result, the screen): order: question ADVEVENT:89+90 (yes); message GENRLTXT:287; GAM-2-6: 0: 20 Swordsmen, 1: 10 Peasants; treasury: 30 wood, 15 mercury, 30 ore, 15 sulfur, 15 crystal, 15 gems, 30700 gold; monster: none; ended: yes (result 1); the walk: result 1 (the display: <out>/ended.xwd)
- game 2, before: the monster (creature, count, aggression); GAM-2-6's army; Red's gold; ended?: monster: 10 Peasants; aggression: 7; GAM-2-6: 0: 20 Swordsmen; treasury: 30 wood, 15 mercury, 30 ore, 15 sulfur, 15 crystal, 15 gems, 30600 gold; ended: no
- game 2, the flight: the questions and boxes in order; GAM-2-6's army and tile; the monster's tile; ended? (its result, the screen): order: question ADVEVENT:89+90 (no); question ADVEVENT:91 (no); message GENRLTXT:287; GAM-2-6: 0: 20 Swordsmen; tile: 13,16,0; monster: none; ended: yes (result 1); the walk: result 1 (the display: <out>/ended.xwd)
- anything odd: the game's version; the difficulty: SoD; easy; 1 dialog(s) after the walk to [14, 16]; 1 dialog(s) after the walk to [14, 16]
