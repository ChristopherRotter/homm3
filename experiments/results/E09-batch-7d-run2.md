# E09 batch TWN-7d — results

> Played by the capture harness on 2026-12-01 (`clients/capture/h3adv.py batch clients/capture/batches/E09-batch-7d.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory. TWN-7-7's walk east goes in legs, each to a tile the last one's sight showed (a click on a tile not explored makes no path). The notes read the disc round the town's anchor (32, 30) beside the template's round its entrance (30, 30), and the edge's tiles that tell the two apart.

Map file: `E09-batch-7d.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `50c72448`.** The map's description in the scenario list starts with "Stamp 50c72448.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

**Teams: red and tan.** The map makes them allies; any other player plays alone.

1. Copy `E09-batch-7d.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human, difficulty **Easy**, both players' starting bonus Gold; Tan is the computer's (the map lets no human play it) and Red's ally. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E09-batch-7d.toml`, E09 T64): whether a player has explored a tile (its bit in the tile's vision word), how many tiles of a disc it has explored, the players' teams and towns, a hero's skills, worn artifacts and army, a battle's killed creatures by stack and the creatures raised, the messages. Played by hand the explored tiles show on the map (each player's own view).
5. Tiles are (column, row) from 0 at the top left; a town's entrance is the tile its gate stands on. A step: click the target once (the path's marks show), then again (the hero goes).
6. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## TWN-7-7 — Blue's Cover of Darkness standing at the start (TD-34, TD-35): the tiles Red and its ally Tan keep on days 1 and 2 (TD-34, TD-35, TWN-COV-001, ADV-FOG-002)

- Red hero **TWN-7-7** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Pikeman

1. Red's turn, day 1, before any hero moves. Note the teams; for Red and for Tan whether each has explored X1 (50, 34), X2 (50, 35), MR1 (39, 38) and MT1 (21, 40), and how many tiles each has explored of the disc round N's entrance (30, 30) of radius 20 (√(dx² + dy²) ≤ 20.5).
2. TWN-7-7 (52, 36) walks east to (64, 36). Note the same for Red.
3. (TWN-7-8's battle follows; Red ends the turn.) Blue's turn, day 1: note the same for Red and Tan, and Blue's count of the disc. (TWN-7-8b's battle follows; Blue ends the turn; Tan plays.)
4. Red's turn, day 2, before any hero moves: note the same for Red and Tan, and Blue's count of the disc.

**Record**

- day 1, Red's turn at the start: the teams; Red: X1, X2, MR1, MT1, the disc's count; Tan: the same: teams: red 0, blue 1, tan 0, green 0, orange 0, purple 0, teal 0, pink 0; Red X1: yes; X2: yes; MR1: yes; MT1: yes; disc: 96 of 1313; Tan X1: yes; X2: yes; MR1: yes; MT1: yes; disc: 96 of 1313
- day 1 after TWN-7-7's walk: Red: X1, X2, MR1, MT1, the disc's count: X1: yes; X2: yes; MR1: yes; MT1: yes; disc: 96 of 1313; tile: 64,36,0
- day 1, Blue's turn: Red: X1, X2, MR1, MT1, the disc's count; Tan: the same; Blue's count: Red X1: yes; X2: yes; MR1: yes; MT1: yes; disc: 96 of 1313; Tan X1: yes; X2: yes; MR1: yes; MT1: yes; disc: 96 of 1313; Blue's: 97 of 1313; date: month 1, week 1, day 1
- day 2, Red's turn: Red: X1, X2, MR1, MT1, the disc's count; Tan: the same; Blue's count: Red X1: no; X2: yes; MR1: yes; MT1: yes; disc: 74 of 1313; Tan X1: no; X2: yes; MR1: yes; MT1: yes; disc: 74 of 1313; Blue's: 97 of 1313; date: month 1, week 1, day 2
- anything odd: the game's version; the difficulty: SoD; easy; day 1 at the start: the discs round the anchor (32, 30) for Red, Tan, Blue: Red: 115 of 1313; Tan: 115 of 1313; Blue: 97 of 1313; day 1 at the start: Red's explored tiles of the box (47, 31)..(54, 36): 50,31 51,31 52,31 53,31 54,31 49,32 50,32 51,32 52,32 53,32 54,32 48,33 49,33 50,33 51,33 52,33 53,33 54,33 47,34 48,34 49,34 50,34 51,34 52,34 53,34 54,34 47,35 48,35 49,35 50,35 51,35 52,35 53,35 54,35 47,36 48,36 49,36 50,36 51,36 52,36 53,36 54,36; day 2: the discs round the anchor (32, 30) for Red, Tan, Blue: Red: 93 of 1313; Tan: 93 of 1313; Blue: 97 of 1313; day 2: Red's explored tiles of the box (47, 31)..(54, 36): 51,31 52,31 53,31 54,31 51,32 52,32 53,32 54,32 51,33 52,33 53,33 54,33 51,34 52,34 53,34 54,34 50,35 51,35 52,35 53,35 54,35 50,36 51,36 52,36 53,36 54,36; day 2: the tiles each centre's edge decides (Red): (50, 31) and (51, 31) round (30, 30), (52, 31) and (53, 31) round (32, 30): (50, 31): no; (51, 31): yes; (52, 31): yes; (53, 31): yes

## TWN-7-8 — A hero without Necromancy wearing the Cloak of the Undead King, its owner with a Necromancy Amplifier (TD-36): the creatures raised after a battle (TD-36, TWN-NEC-001, HER-NEC-001, GAM-BAT-006)

- Red hero **TWN-7-8** (Edric, specialty creature Griffin): attack 1, defense 1, power 1, knowledge 1; no skills; Cloak of the Undead King (shoulders); no spells; army 10 Archangel
- Opponent: 100 Gnoll (wandering monster, never flees)

1. Red's turn, day 1, after TWN-7-7's walk. Note TWN-7-8's secondary skills (none), worn artifacts (the Cloak of the Undead King on the shoulders), army and experience; Red's towns (RN (66, 8), a Necropolis with the Amplifier).
2. TWN-7-8 (60, 50) attacks the 100 Gnolls east of it (61, 50) with auto combat and wins. Note the battle's result, the Gnolls killed per enemy stack, the creatures raised (the message and TWN-7-8's army after) and its experience.

**Record**

- before: TWN-7-8's skills, worn artifacts, army, experience; Red's towns: skills: none; worn: Cloak of the Undead King (shoulders), Catapult (war machine 4); backpack: none; army: 10 Archangels; experience: 0; RN (66, 8): red; built: 10, 21, 23
- after the battle: the result; the Gnolls killed per stack; the creatures raised; TWN-7-8's army and experience; the messages: winner: attacker; Gnolls at the start: 100 Gnolls; at the end: none; Red at the end: 10 Archangels; army: 10 Archangels, 30 Skeletons; experience: 600; messages: GENRLTXT:146 (30, 30); questions: none
- anything odd: 

## TWN-7-8b — A hero with Basic Necromancy, its owner with two Necromancy Amplifiers (§7): the creatures raised after a battle (TWN-NEC-001, HER-NEC-001, GAM-BAT-006)

- Blue hero **TWN-7-8b** (Septienna, specialty spell Death Ripple): attack 1, defense 1, power 1, knowledge 1; Basic Necromancy; no artifacts; no spells; army 10 Bone Dragon
- Opponent: 100 Gnoll (wandering monster, never flees)

1. Blue's turn, day 1, after TWN-7-7's read. Note TWN-7-8b's secondary skills (Basic Necromancy), worn artifacts (none), army and experience; Blue's towns (N and N2, each a Necropolis with the Amplifier).
2. TWN-7-8b (10, 64) attacks the 100 Gnolls east of it (11, 64) with auto combat and wins. Note the battle's result, the Gnolls killed per enemy stack, the creatures raised and TWN-7-8b's army and experience.

**Record**

- before: TWN-7-8b's skills, worn artifacts, army, experience; Blue's towns: skills: Necromancy basic; worn: Catapult (war machine 4); army: 10 Bone Dragons; experience: 0; N (30, 30): blue; built: 10, 17, 21, 23; N2 (30, 64): blue; built: 10, 21, 23
- after the battle: the result; the Gnolls killed per stack; the creatures raised; TWN-7-8b's army and experience; the messages: winner: attacker; Gnolls at the start: 50 Gnolls, 50 Gnolls; at the end: none; Blue at the end: 10 Bone Dragons; army: 10 Bone Dragons, 30 Skeletons; experience: 600; messages: GENRLTXT:146 (30, 30); questions: none
- anything odd: 
