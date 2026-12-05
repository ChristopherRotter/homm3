# E10 batch GAM-3e — results

> Played by the capture harness on 2026-12-05 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-3e.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; a single scenario (Red human, the others the computer's), difficulty Impossible, the starting bonus random, Show Route on; read from the game's memory. The map started anew 2 more time(s) by the recipe's `new_game` steps (new games, no save loaded). Game 2: a single scenario, easy. Game 3: a single scenario, expert.

Map file: `E10-batch-GAM-3e.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `1362ecde`.** The map's description in the scenario list starts with "Stamp 1362ecde.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Impossible.** Choose it in the scenario list before you start.

1. Copy `E10-batch-GAM-3e.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map as a single scenario: *New Game → Single Scenario*, Red human (Blue the computer's), difficulty **Impossible** (game 1), then the map started anew on **Easy** (game 2) and on **Expert** (game 3). Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. The records are the game's memory (the capture harness, `clients/capture/batches/E10-batch-GAM-3e.toml`, E10 T16): Blue's day's income (player +0x108, computed at each day's start for every player not defeated), its treasury (player +0x9C), its town's buildings and its hero list (player +0x8), read on Red's turn of each day, and the date.
5. Red never moves: End Turn on each of Red's turns; the computer plays its own.
6. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-3-6 — The computer's wood and ore raise on Impossible, days 2 to 8, three sawmills and three ore pits (D-94) (GAM-3-6, D-94)

- Blue hero **GAM-3-6** (Fiona, specialty creature Hell Hound): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Imp
- Blue hero **Rashka** (Rashka, specialty creature Efreeti): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Imp
- Blue hero **Marius** (Marius, specialty creature Demon): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Imp
- Blue hero **Ignatius** (Ignatius, specialty creature Imp): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Imp
- Blue hero **Calh** (Calh, specialty creature Gog): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Imp
- Blue hero **Pyre** (Pyre, specialty creature Ballista): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Imp
- Blue hero **Nymus** (Nymus, specialty creature Pit Fiend): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Imp
- Blue hero **Ash** (Ash, specialty spell Bloodlust): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Imp

1. Game 1, Impossible. Day 1, Red's turn: note Blue's drawn bonus, its treasury, its income (not yet computed), its town's buildings and its heroes.
2. End Turn on each of Red's turns. On Red's turn of each day 2 to 8: note Blue's day's income (player +0x108), its treasury, its town's buildings, its heroes and the date.

**Record**

- day 1, Blue's start (bonus, handicap, faction, first hero); its treasury: start: bonus artifact (0); handicap none (0); faction 6; first hero GAM-3-6; treasury: 15 wood, 7 mercury, 15 ore, 7 sulfur, 7 crystal, 7 gems, 10000 gold
- day 1, Blue's income; BT's buildings; Blue's heroes: income: 0 wood, 0 mercury, 0 ore, 0 sulfur, 0 crystal, 0 gems, 0 gold; BT built: 10; heroes: GAM-3-6, Rashka, Marius, Ignatius, Calh, Pyre, Nymus, Ash
- day 2, Blue's income; the date: income: 11 wood, 0 mercury, 9 ore, 0 sulfur, 0 crystal, 0 gems, 750 gold; date: month 1, week 1, day 2
- day 2, Red's income (a human, no factor): 0 wood, 0 mercury, 0 ore, 0 sulfur, 0 crystal, 0 gems, 500 gold
- day 2, Blue's treasury: 21 wood, 7 mercury, 24 ore, 7 sulfur, 7 crystal, 7 gems, 10250 gold
- day 2, BT's buildings; Blue's heroes: BT built: 5, 10; heroes: GAM-3-6, Rashka, Marius, Ignatius, Calh, Pyre, Nymus, Ash
- day 3, Blue's income; the date: income: 10 wood, 0 mercury, 11 ore, 0 sulfur, 0 crystal, 0 gems, 1500 gold; date: month 1, week 1, day 3
- day 3, Blue's treasury: 31 wood, 7 mercury, 35 ore, 7 sulfur, 7 crystal, 7 gems, 9250 gold
- day 3, BT's buildings; Blue's heroes: BT built: 5, 11; heroes: GAM-3-6, Rashka, Marius, Ignatius, Calh, Pyre, Nymus, Ash
- day 4, Blue's income; the date: income: 9 wood, 0 mercury, 11 ore, 0 sulfur, 0 crystal, 0 gems, 1500 gold; date: month 1, week 1, day 4
- day 4, Blue's treasury: 20 wood, 7 mercury, 26 ore, 7 sulfur, 7 crystal, 7 gems, 5750 gold
- day 4, BT's buildings; Blue's heroes: BT built: 5, 7, 11; heroes: GAM-3-6, Rashka, Marius, Ignatius, Calh, Pyre, Nymus, Ash
- day 5, Blue's income; the date: income: 9 wood, 0 mercury, 10 ore, 0 sulfur, 0 crystal, 0 gems, 1500 gold; date: month 1, week 1, day 5
- day 5, Blue's treasury: 24 wood, 7 mercury, 31 ore, 7 sulfur, 7 crystal, 7 gems, 6950 gold
- day 5, BT's buildings; Blue's heroes: BT built: 5, 7, 11, 30; heroes: GAM-3-6, Rashka, Marius, Ignatius, Calh, Pyre, Nymus, Ash
- day 6, Blue's income; the date: income: 9 wood, 0 mercury, 9 ore, 0 sulfur, 0 crystal, 0 gems, 1500 gold; date: month 1, week 1, day 6
- day 6, Blue's treasury: 23 wood, 7 mercury, 40 ore, 7 sulfur, 7 crystal, 7 gems, 5200 gold
- day 6, BT's buildings; Blue's heroes: BT built: 5, 7, 11, 30, 32; heroes: Rashka, Marius, Ignatius, Calh, Pyre, Nymus, Ash
- day 7, Blue's income; the date: income: 9 wood, 0 mercury, 9 ore, 0 sulfur, 0 crystal, 0 gems, 1500 gold; date: month 1, week 1, day 7
- day 7, Blue's treasury: 32 wood, 7 mercury, 44 ore, 7 sulfur, 7 crystal, 7 gems, 4700 gold
- day 7, BT's buildings; Blue's heroes: BT built: 5, 7, 11, 30, 31, 32; heroes: Rashka, Marius, Ignatius, Calh, Pyre, Nymus, Ash
- day 8, Blue's income; the date: income: 11 wood, 0 mercury, 9 ore, 0 sulfur, 0 crystal, 0 gems, 1500 gold; date: month 1, week 2, day 1
- day 8, Blue's treasury: 38 wood, 7 mercury, 48 ore, 7 sulfur, 7 crystal, 7 gems, 3200 gold
- day 8, BT's buildings; Blue's heroes: BT built: 5, 7, 11, 30, 31, 32, 33; heroes: Rashka, Marius, Ignatius, Calh, Pyre, Nymus, Ash
- anything odd: the game's version; the difficulty: SoD; impossible. The computer's acts (from the records): BT built the Tavern (5) on Blue's turn of day 1, the Town Hall (11, over the Village Hall 10) on day 2, so the gold is 1 000 x 1.5 = 1 500 from day 3; then the Fort (7) on day 3 and the dwellings 30, 32, 31, 33 on days 4 to 7; no Marketplace (14) or Resource Silo (15): no trade, no rare income; the treasury's wood and ore move by the income less the buildings' prices. GAM-3-6 (Fiona) left Blue's hero list on Blue's turn of day 5 (no battle; the cause not read); no hero was hired. `start:blue` reads faction 6 though BT is an Inferno (no main town: the scenario's drawn town, not BT's). None of it touches the wood and ore income.

## GAM-3-7 — The computer's gold factor on Easy and Expert, day 2, a town with the Village Hall alone (§1.4) (GAM-3-7)

- Red hero **GAM-3-7** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Peasant

1. Game 2: the map started anew on Easy. End Turn; on day 2, Red's turn: note Blue's day's income, its treasury, its town's buildings and its heroes.
2. Game 3: the map started anew on Expert; the same.

**Record**

- Easy, day 2, Blue's income; the difficulty; the date: income: 6 wood, 0 mercury, 6 ore, 0 sulfur, 0 crystal, 0 gems, 375 gold; difficulty: easy; date: month 1, week 1, day 2
- Easy, day 2, Blue's treasury: 6 wood, 2 mercury, 11 ore, 2 sulfur, 2 crystal, 2 gems, 5775 gold
- Easy, day 2, BT's buildings; Blue's heroes: BT built: 5, 10; heroes: GAM-3-6, Rashka, Marius, Ignatius, Calh, Pyre, Nymus, Ash
- Expert, day 2, Blue's income; the difficulty; the date: income: 9 wood, 0 mercury, 8 ore, 0 sulfur, 0 crystal, 0 gems, 625 gold; difficulty: expert; date: month 1, week 1, day 2
- Expert, day 2, Blue's treasury: 19 wood, 7 mercury, 23 ore, 7 sulfur, 7 crystal, 7 gems, 10925 gold
- Expert, day 2, BT's buildings; Blue's heroes: BT built: 5, 10; heroes: GAM-3-6, Rashka, Marius, Ignatius, Calh, Pyre, Nymus, Ash
- anything odd: both games: BT built the Tavern (5) on Blue's turn of day 1 (its 5 wood and 500 gold in the treasury), nothing else; no hero was hired.
