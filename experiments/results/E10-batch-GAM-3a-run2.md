# E10 batch GAM-3a — results

> Played by the capture harness on 2026-12-05 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-3a.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; a single scenario (Red human, the others the computer's), difficulty Normal, the starting options red random bonus, Show Route on; read from the game's memory. The shipped map(s) Rebellion.h3m (the run's Maps/ holding them all). The map started anew 11 more time(s) by the recipe's `new_game` steps (new games, no save loaded).

Maps: the shipped `Rebellion.h3m` (the installation's `Maps`; no stamp: not a writer's map). Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Difficulty: Normal.** Choose it in the scenario list before you start.

1. Put the shipped `Rebellion.h3m` into the game's `Maps` (it is there in a full installation).
2. Start a single scenario: *New Game → Single Scenario*, Rebellion, difficulty **Normal**, Red's starting bonus **Random** (the default; Red has no hero, so the arrows skip Artifact), Begin. Then start it anew eleven times the same way (twelve new games, no save loaded).
3. The records are the game's memory (the capture harness, `clients/capture/batches/E10-batch-GAM-3a.toml`, E10 T16): the scenario screen's records before Begin (each colour's bonus +0x6C and handicap +0x78), the game's drawn bonus (+0x1F864), handicap (+0x1F6A8), faction (+0x1F6B0) and first hero (+0x1F844) per colour, the treasury (player +0x9C).
4. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-3-1 — Random without a hero: gold or resource, never the artifact (D-91) (GAM-3-1, D-91, GAM-BON-001, GAM-BON-002)

1. Game 1: note the scenario screen's records before Begin; begin. Day 1, Red's turn: note Red's drawn bonus (with its handicap, faction and first hero), Red's treasury and standing.
2. Games 2 to 12: start the map anew the same way; note the same each time.

**Record**

- game 1: the choice before Begin; Red's start; Red's treasury: chosen: Rebellion (Rebellion.h3m): red bonus random, handicap none; blue bonus random, handicap none; tan bonus random, handicap none; start: bonus resource (2); handicap none (0); faction 3; first hero none (-1); treasury: 20 wood, 15 mercury, 20 ore, 10 sulfur, 10 crystal, 10 gems, 20000 gold
- game 2: the choice before Begin; Red's start; Red's treasury: chosen: Rebellion (Rebellion.h3m): red bonus random, handicap none; blue bonus random, handicap none; tan bonus random, handicap none; start: bonus gold (1); handicap none (0); faction 8; first hero none (-1); treasury: 20 wood, 10 mercury, 20 ore, 10 sulfur, 10 crystal, 10 gems, 20600 gold
- game 3: the choice before Begin; Red's start; Red's treasury: chosen: Rebellion (Rebellion.h3m): red bonus random, handicap none; blue bonus random, handicap none; tan bonus random, handicap none; start: bonus resource (2); handicap none (0); faction 4; first hero none (-1); treasury: 25 wood, 10 mercury, 25 ore, 10 sulfur, 10 crystal, 10 gems, 20000 gold
- game 4: the choice before Begin; Red's start; Red's treasury: chosen: Rebellion (Rebellion.h3m): red bonus random, handicap none; blue bonus random, handicap none; tan bonus random, handicap none; start: bonus gold (1); handicap none (0); faction 0; first hero none (-1); treasury: 20 wood, 10 mercury, 20 ore, 10 sulfur, 10 crystal, 10 gems, 20700 gold
- game 5: the choice before Begin; Red's start; Red's treasury: chosen: Rebellion (Rebellion.h3m): red bonus random, handicap none; blue bonus random, handicap none; tan bonus random, handicap none; start: bonus resource (2); handicap none (0); faction 5; first hero none (-1); treasury: 20 wood, 10 mercury, 20 ore, 14 sulfur, 10 crystal, 10 gems, 20000 gold
- game 6: the choice before Begin; Red's start; Red's treasury: chosen: Rebellion (Rebellion.h3m): red bonus random, handicap none; blue bonus random, handicap none; tan bonus random, handicap none; start: bonus gold (1); handicap none (0); faction 1; first hero none (-1); treasury: 20 wood, 10 mercury, 20 ore, 10 sulfur, 10 crystal, 10 gems, 20900 gold
- game 7: the choice before Begin; Red's start; Red's treasury: chosen: Rebellion (Rebellion.h3m): red bonus random, handicap none; blue bonus random, handicap none; tan bonus random, handicap none; start: bonus resource (2); handicap none (0); faction 6; first hero none (-1); treasury: 30 wood, 10 mercury, 30 ore, 10 sulfur, 10 crystal, 10 gems, 20000 gold
- game 8: the choice before Begin; Red's start; Red's treasury: chosen: Rebellion (Rebellion.h3m): red bonus random, handicap none; blue bonus random, handicap none; tan bonus random, handicap none; start: bonus resource (2); handicap none (0); faction 2; first hero none (-1); treasury: 20 wood, 10 mercury, 20 ore, 10 sulfur, 10 crystal, 14 gems, 20000 gold
- game 9: the choice before Begin; Red's start; Red's treasury: chosen: Rebellion (Rebellion.h3m): red bonus random, handicap none; blue bonus random, handicap none; tan bonus random, handicap none; start: bonus resource (2); handicap none (0); faction 6; first hero none (-1); treasury: 28 wood, 10 mercury, 28 ore, 10 sulfur, 10 crystal, 10 gems, 20000 gold
- game 10: the choice before Begin; Red's start; Red's treasury: chosen: Rebellion (Rebellion.h3m): red bonus random, handicap none; blue bonus random, handicap none; tan bonus random, handicap none; start: bonus resource (2); handicap none (0); faction 2; first hero none (-1); treasury: 20 wood, 10 mercury, 20 ore, 10 sulfur, 10 crystal, 13 gems, 20000 gold
- game 11: the choice before Begin; Red's start; Red's treasury: chosen: Rebellion (Rebellion.h3m): red bonus random, handicap none; blue bonus random, handicap none; tan bonus random, handicap none; start: bonus resource (2); handicap none (0); faction 8; first hero none (-1); treasury: 20 wood, 16 mercury, 20 ore, 10 sulfur, 10 crystal, 10 gems, 20000 gold
- game 12: the choice before Begin; Red's start; Red's treasury: chosen: Rebellion (Rebellion.h3m): red bonus random, handicap none; blue bonus random, handicap none; tan bonus random, handicap none; start: bonus gold (1); handicap none (0); faction 3; first hero none (-1); treasury: 20 wood, 10 mercury, 20 ore, 10 sulfur, 10 crystal, 10 gems, 20700 gold
- Red's standing (game 1): heroes 0; towns 1; days -1; out 0; human 1
- anything odd: the game's version; the difficulty: SoD; normal
