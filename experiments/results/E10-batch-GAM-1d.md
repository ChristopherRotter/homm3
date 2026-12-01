# E10 batch GAM-1d — results

> Played by the capture harness on 2026-12-01 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-1d.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory.

Map file: `E10-batch-GAM-1d.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `dd214ffc`.** The map's description in the scenario list starts with "Stamp dd214ffc.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

1. Copy `E10-batch-GAM-1d.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human (Tan is the computer's), difficulty **Easy**, both players' starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. Each battle by auto combat (the human's side loses). Every message box is noted (its text's record or, played by hand, its words) and closed with its OK.
5. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E10-batch-GAM-1d.toml`, E10 T5a): a player's record (game +0x20AD0 + 0x168 x colour: the heroes +0x1, the days without a town +0x3D, the towns +0x3E, the human flag +0xE2), the players out of the game (game +0x1F636), the current player, the scenario's end (0x6972B8) and result (0x699510), the message boxes' texts as the records they were written from.
6. Tiles are (column, row) from 0 at the top left. A step: click the target once (the path's marks show), then again (the hero goes).
7. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-1-7 — A human without a town loses its last hero attacking the computer's in its own turn: the box, then whose turn (§11's turn) (GAM-1-7, GAM-END-001, GAM-END-006)

- Red hero **GAM-1-7** (Orrin, specialty skill Archery): attack 0, defense 0, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Peasant
- Opponent: Tan (the computer) hero **GAM-1-7t** (Sylvia, specialty skill Navigation): attack 5, defense 5, power 1, knowledge 1; no skills; no artifacts; no spells; army 20 Archangel

1. Red's turn, day 1. Note the players' records and the current player.
2. GAM-1-7 (one Peasant) steps east onto Tan's GAM-1-7t at (9, 10): auto combat; Red loses. Note every box after the battle in order (text, picture), then what the game shows: Blue's turn at once, or Red's map with only End Turn left (then press it and note the boxes).
3. Note the players' records, the current player and the date once Blue plays.

**Record**

- before: the players' records (Red; Blue; Tan); the current player: red: heroes 1; towns 0; days -1; out 0; human 1; blue: heroes 1; towns 0; days -1; out 0; human 1; tan: heroes 2; towns 1; days -1; out 0; human 0; current: red; teams: red 0, blue 1, tan 2, green 3, orange 4, purple 5, teal 6, pink 7
- the battle: the stacks at the start and the end; the winner: attacker 1 Peasant | defender 20 Archangels; end: attacker none | defender 20 Archangels; winner: defender
- after the battle: the boxes in order (records, pictures); the current player then: battle (the hero on 8,10); message GENRLTXT:96; messages: GENRLTXT:96; pictures: none; current: red; red: heroes 0; towns 0; days -1; out 1; human 1; the end: no
- Red's map left open: End Turn pressed (its boxes), or not played: none; the next turn's start: GENRLTXT:14, ARRAYTXT:128
- Blue's turn: the players' records (Red; Blue; Tan); the current player; the date; the scenario's end: red: heroes 0; towns 0; days -1; out 1; human 1; blue: heroes 1; towns 0; days 7; out 0; human 1; tan: heroes 2; towns 1; days -1; out 0; human 0; current: blue; date: month 1, week 1, day 1; the end: no
- anything odd: the game's version; the difficulty: SoD; easy; 1 dialog(s) after the walk to [9, 10]

## GAM-1-6 — No human left: Blue, the last human, loses its last hero in its turn while the computer plays on (D-84) (GAM-1-6, D-84, GAM-END-005)

- Blue hero **GAM-1-6** (Adela, specialty spell Bless): attack 0, defense 0, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Peasant
- Opponent: Tan (the computer) hero **GAM-1-6t** (Caitlin, specialty resource gold): attack 5, defense 5, power 1, knowledge 1; no skills; no artifacts; no spells; army 20 Archangel

1. Blue's turn, day 1 (after GAM-1-7). GAM-1-6 (one Peasant) steps east onto Tan's GAM-1-6t at (21, 10): auto combat; Blue loses.
2. Note every box after the battle in order (text, picture), the players' records, whether the scenario ended (its result) and the screen that follows.

**Record**

- the battle: the stacks at the start and the end; the winner: attacker 1 Peasant | defender 20 Archangels; end: attacker none | defender 20 Archangels; winner: defender
- after the battle: the boxes in order (records, pictures): battle (the hero on 20,10); message GENRLTXT:96; messages: GENRLTXT:96; pictures: none
- after the battle: the players' records (Red; Blue; Tan); the scenario's end and result; the screen: red: heroes 0; towns 0; days -1; out 1; human 1; blue: heroes 0; towns 0; days 7; out 1; human 1; tan: heroes 2; towns 1; days -1; out 0; human 0; the end: yes (result 0); the step: result 0 (the display: <out>/ended.xwd)
- anything odd: 1 dialog(s) after the walk to [21, 10]
