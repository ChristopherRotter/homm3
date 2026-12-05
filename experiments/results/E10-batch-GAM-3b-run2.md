# E10 batch GAM-3b — results

> Played by the capture harness on 2026-12-05 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-3b.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; a single scenario (Red human, the others the computer's), difficulty Normal, the starting options red artifact bonus, Show Route on; read from the game's memory.

Map file: `E10-batch-GAM-3b.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `c6a5c344`.** The map's description in the scenario list starts with "Stamp c6a5c344.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Normal.** Choose it in the scenario list before you start.

**Starting options: Red: bonus Artifact.** Choose them in the scenario screen's advanced options before you start (a handicap only in a hot seat).

1. Copy `E10-batch-GAM-3b.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map as a single scenario: *New Game → Single Scenario*, Red human (Blue the computer's), difficulty **Normal**, Red's starting bonus **Artifact** (the advanced options). Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. The records are the game's memory (the capture harness, `clients/capture/batches/E10-batch-GAM-3b.toml`, E10 T16): the scenario screen's records before Begin (each colour's bonus and handicap), the game's drawn bonus (+0x1F864), handicap (+0x1F6A8), faction (+0x1F6B0) and first hero (+0x1F844) per colour, the player's hero list (player +0x8), the heroes' worn artifacts and backpacks.
5. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-3-2 — The starting bonus Artifact with two placed heroes: the first in object order (D-92) (GAM-3-2, D-92, GAM-BON-003, GAM-SET-004)

- Red hero **GAM-3-2** (Ivor, specialty creature Wood Elf): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Peasant
- Red hero **GAM-3-2b** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Peasant
- Blue hero **GAM-3-2c** (Valeska, specialty creature Archer): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 5 Archer

1. In the scenario list, before Begin: note each colour's bonus and handicap (Red's Artifact).
2. Begin. Day 1, Red's turn: note Red's drawn bonus, handicap, faction and first hero as the game holds them, and Red's hero list in its order.
3. Note GAM-3-2's worn artifacts (each with its slot and class) and its backpack, then GAM-3-2b's.

**Record**

- before Begin, each colour's bonus and handicap: E10 batch GAM-3b (E10-batch-GAM-3b.h3m): red bonus artifact, handicap none; blue bonus random, handicap none
- day 1, Red's start (bonus, handicap, faction, first hero); Red's hero list: start: bonus artifact (0); handicap none (0); faction 0; first hero GAM-3-2; list: GAM-3-2b, GAM-3-2
- day 1, GAM-3-2's worn artifacts (slot, class); its backpack: worn: Legs of Legion (misc 1; treasure); backpack: none
- day 1, GAM-3-2b's worn artifacts (slot, class); its backpack: worn: none; backpack: none
- anything odd: the game's version; the difficulty: SoD; normal
