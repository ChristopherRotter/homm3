# E10 batch GAM-3d — results

> Played by the capture harness on 2026-12-05 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-3d.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Normal, the starting options red gold bonus and mild handicap, blue gold bonus and severe handicap, Show Route on; read from the game's memory.

Map file: `E10-batch-GAM-3d.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `4bd95a2b`.** The map's description in the scenario list starts with "Stamp 4bd95a2b.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Normal.** Choose it in the scenario list before you start.

**Starting options: Red: bonus Gold, handicap Mild; Blue: bonus Gold, handicap Severe.** Choose them in the scenario screen's advanced options before you start (a handicap only in a hot seat).

1. Copy `E10-batch-GAM-3d.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human, difficulty **Normal**; in the advanced options Red's handicap **mild** and Blue's **severe** (the handicap's button beside each name), both starting bonuses **Gold**. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. The records are the game's memory (the capture harness, `clients/capture/batches/E10-batch-GAM-3d.toml`, E10 T16): the scenario screen's records before Begin (each colour's bonus and handicap), the game's drawn bonus (+0x1F864), handicap (+0x1F6A8), faction (+0x1F6B0) and first hero (+0x1F844) per colour, the treasuries (player +0x9C) and the day's income (player +0x108, computed at each day's start for every player).
5. Nobody moves: day 1 Red's turn, End Turn, Blue's turn, End Turn, day 2 Red's turn.
6. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-3-4 — The handicap on the start's resources, mild and severe, with the Gold bonus (D-93, A-65) (GAM-3-4, D-93, A-65, GAM-HCP-001, GAM-RES-002, GAM-BON-002)

- Red hero **GAM-3-4** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Peasant

1. In the scenario list, before Begin: note each colour's bonus and handicap (Red Gold mild, Blue Gold severe).
2. Begin. Day 1, Red's turn: note Red's and Blue's drawn bonus, handicap, faction and first hero as the game holds them, and both treasuries.

**Record**

- before Begin, each colour's bonus and handicap: E10 batch GAM-3d (E10-batch-GAM-3d.h3m): red bonus gold, handicap mild; blue bonus gold, handicap severe
- day 1, Red's start (bonus, handicap, faction, first hero); Red's treasury: start: bonus gold (1); handicap mild (1); faction 0; first hero GAM-3-4; treasury: 17 wood, 8 mercury, 17 ore, 8 sulfur, 8 crystal, 8 gems, 17765 gold
- day 1, Blue's start (bonus, handicap, faction, first hero); Blue's treasury: start: bonus gold (1); handicap severe (2); faction 6; first hero GAM-3-5; treasury: 14 wood, 7 mercury, 14 ore, 7 sulfur, 7 crystal, 7 gems, 14559 gold
- anything odd: the game's version; the difficulty: SoD; normal

## GAM-3-5 — The handicap on day 2's income: a sawmill, a crystal cavern, Blue's gold 2 850 (D-93, A-65) (GAM-3-5, D-93, A-65, GAM-HCP-002)

- Blue hero **GAM-3-5** (Caitlin, specialty resource gold): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Peasant

1. Day 1: End Turn for Red, then for Blue (nobody moves).
2. Day 2, Red's turn: note Red's and Blue's day's income (player +0x108) and both treasuries.

**Record**

- day 2, Red's income; Red's treasury: income: 1 wood, 0 mercury, 0 ore, 0 sulfur, 0 crystal, 0 gems, 425 gold; treasury: 18 wood, 8 mercury, 17 ore, 8 sulfur, 8 crystal, 8 gems, 18190 gold
- day 2, Blue's income; Blue's treasury: income: 1 wood, 0 mercury, 0 ore, 0 sulfur, 0 crystal, 0 gems, 1994 gold; treasury: 15 wood, 7 mercury, 14 ore, 7 sulfur, 7 crystal, 7 gems, 16553 gold
- anything odd: 
