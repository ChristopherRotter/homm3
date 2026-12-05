# E10 batch GAM-3c — results

> Played by the capture harness on 2026-12-05 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-3c.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; a single scenario (Red human, the others the computer's), difficulty Normal, the starting options Arrogance.h3m selected with red artifact bonus; then Rebellion.h3m selected, Show Route on; read from the game's memory. The shipped map(s) Arrogance.h3m, Rebellion.h3m (the run's Maps/ holding them all).

Maps: the shipped `Arrogance.h3m`, `Rebellion.h3m` (the installation's `Maps`; no stamp: not a writer's map). Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Difficulty: Normal.** Choose it in the scenario list before you start.

1. Put the shipped `Arrogance.h3m` and `Rebellion.h3m` both into the game's `Maps` (they are there in a full installation).
2. Start a single scenario: *New Game → Single Scenario*. In the list select **Arrogance**; in the advanced options set Red's starting bonus to **Artifact**. Then select **Rebellion** in the list (do not touch the bonus again), difficulty **Normal**, Begin.
3. The records are the game's memory (the capture harness, `clients/capture/batches/E10-batch-GAM-3c.toml`, E10 T16): the scenario screen's records before Begin (each colour's bonus +0x6C and handicap +0x78), the game's drawn bonus (+0x1F864), handicap (+0x1F6A8), faction (+0x1F6B0) and first hero (+0x1F844) per colour, the treasury (player +0x9C).
4. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-3-3 — Artifact chosen on a map with Red's hero, begun on one without (A-66) (GAM-3-3, A-66, GAM-BON-001, GAM-BON-003)

1. In the scenario list: Arrogance selected, Red's starting bonus Artifact; Rebellion selected. Note the scenario screen's records before Begin (the selected map, each colour's bonus and handicap).
2. Begin. Day 1, Red's turn: note Red's drawn bonus, handicap, faction and first hero as the game holds them, Red's treasury and Red's standing (heroes, towns).

**Record**

- before Begin: the selected map; each colour's bonus and handicap: Rebellion (Rebellion.h3m): red bonus artifact, handicap none; blue bonus random, handicap none; tan bonus random, handicap none
- day 1: Red's start (bonus, handicap, faction, first hero); Red's treasury; Red's standing: start: bonus artifact (0); handicap none (0); faction 1; first hero none (-1); treasury: 20 wood, 10 mercury, 20 ore, 10 sulfur, 10 crystal, 10 gems, 20000 gold; standing: heroes 0; towns 1; days -1; out 0; human 1
- anything odd: the game's version; the difficulty: SoD; normal
