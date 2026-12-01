# E09 batch TWN-7c — results

> Played by the capture harness on 2026-12-01 (`clients/capture/h3adv.py batch clients/capture/batches/E09-batch-7c.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory. TWN-7-4's walk to R2 goes in legs along its column, each to a tile the last one's sight showed (a click on a tile not explored makes no path); the walk onto R2's entrance plans a battle (auto combat) because two earlier runs stopped there on a battle the recipe did not plan; in these runs none came (R2's garrison read empty).

Map file: `E09-batch-7c.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `f5878473`.** The map's description in the scenario list starts with "Stamp f5878473.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

1. Copy `E09-batch-7c.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human, difficulty **Easy**, both players' starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E09-batch-7c.toml`, E09 T64): the players' treasuries, a town's owner and buildings (standing and every built), its Mystic Pond's draw of the week (town +0x34 the amount, +0x38 the resource), the messages a click brings with the numbers they show (as the records they were written from, `GENRLTXT:679`, never their text), the date. Played by hand they show on the resource bar and the town screen.
5. Tiles are (column, row) from 0 at the top left; a town's entrance is the tile its gate stands on. A step: click the target once (the path's marks show), then again (the hero goes).
6. Each day Red plays the steps below (none on most days), then ends the turn; Blue ends its turn at once.
7. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## TWN-7-5 — The Mystic Pond built on day 1 (§4.2): its message in week 1, the payment on day 8 with no visit, and again after the Fountain of Fortune (TWN-PND-001)

- Red hero **TWN-7-5** (Edric, specialty creature Griffin): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Pikeman

1. Red's turn, day 1. Set Red's resources to 10 wood, 10 mercury, 10 ore, 10 sulfur, 10 crystal, 10 gems and 10 000 gold. Open R1 (10, 8) from the town list, its hall, the Mystic Pond and Build. Note R1's buildings and its Pond's draw (amount, resource). Click the Mystic Pond: note the message with its numbers. Close the town. (TWN-7-5 stands at (3, 20) and never moves.)
2. Red's day 7: open R1, click the Mystic Pond: note the message and the Pond's draw. Close the town. (TWN-7-4's write and the turn's end follow.)
3. Red's day 8 (week 2), after TWN-7-4's first read: note R1's Pond draw. Open R1 and click the Mystic Pond: note the message with its numbers. Set Red's resources to 10 wood, 0 mercury, 10 ore, 0 sulfur, 10 crystal, 0 gems and 5 000 gold; open R1's hall, the Fountain of Fortune and Build. Note R1's buildings. Click the Fountain of Fortune: note the message with its numbers. Close the town.
4. Red's day 15, after TWN-7-4's read: note R1's Pond draw. Open R1 and click the Fountain of Fortune: note the message with its numbers. Close the town.

**Record**

- day 1: R1's buildings after the build; the Pond's draw; the click's message: built: 10, 17, 22, 23; the draw: none; the click: GENRLTXT:678 (no numbers); the draw after: none; gain: none
- day 7: the click's message; the Pond's draw: the click: GENRLTXT:678 (no numbers); the draw: none
- day 8: the Pond's draw; the Pond's click: the message: the draw: 3 gems; the click: GENRLTXT:679 (3); the draw after: 3 gems
- day 8: R1's buildings after the Fountain; the Fountain's click: the message: built: 10, 21, 22, 23; the click: GENRLTXT:679 (2, 3)
- day 15: the Pond's draw; the Fountain's click: the message: the draw: 3 mercury; the click: GENRLTXT:679 (2, 3)
- anything odd: day 7's start: the messages: GENRLTXT:14 (no numbers), GENRLTXT:14 (no numbers), GENRLTXT:14 (no numbers), GENRLTXT:14 (no numbers), GENRLTXT:14 (no numbers), GENRLTXT:14 (no numbers), GENRLTXT:14 (no numbers), GENRLTXT:14 (no numbers), GENRLTXT:14 (no numbers), GENRLTXT:14 (no numbers), GENRLTXT:14 (no numbers), GENRLTXT:14 (no numbers)

## TWN-7-4 — The Rampart's Treasury on the week's first day (§4.1): one Treasury on day 8, two on day 15 (TWN-TRS-001)

- Red hero **TWN-7-4** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Pikeman

1. Red's turn, day 1: note Red's resources and R1's and R2's owners and buildings.
2. Red's day 7, after TWN-7-5's click: set Red's resources to 10 wood, 0 mercury, 10 ore, 0 sulfur, 0 crystal, 0 gems and 12 345 gold; note them; end Red's turn (Blue's day 7 ends at once).
3. Red's day 8 (week 2), before any action: note Red's resources and the date.
4. After TWN-7-5's day-8 steps: TWN-7-4 stands at (25, 19), 11 tiles south of R2: walk onto the entrance (25, 8) (neutral, an empty garrison: taken without a battle, the town screen opens). Close the town. Note R2's owner and buildings.
5. Red's day 14: set Red's resources to 10 wood, 0 mercury, 10 ore, 0 sulfur, 0 crystal, 0 gems and 12 345 gold; note them; end the turn.
6. Red's day 15, before any action: note Red's resources and the date.

**Record**

- day 1: Red's resources; R1's and R2's owners and buildings: Red: 30 wood, 15 mercury, 30 ore, 15 sulfur, 15 crystal, 15 gems, 31000 gold; R1: red; built: 10, 22, 23; R2: neutral; built: 10, 22, 23
- day 7: Red's resources as written: 10 wood, 0 mercury, 10 ore, 0 sulfur, 0 crystal, 0 gems, 12345 gold
- day 8: Red's resources; the date: 10 wood, 0 mercury, 10 ore, 0 sulfur, 0 crystal, 3 gems, 14079 gold; date: month 1, week 2, day 1; income: 0 wood, 0 mercury, 0 ore, 0 sulfur, 0 crystal, 3 gems, 1734 gold; the turn's messages: GENRLTXT:14 (no numbers), GENRLTXT:14 (no numbers), GENRLTXT:16 [other: 78 characters] (no numbers)
- day 8: R2 taken: its owner and buildings: R2's garrison before: empty; battle: no; winner: no battle; defenders at the start: no battle; town screen: yes; messages: none; owner: red; built: 10, 22, 23; TWN-7-4 on the map: yes
- day 14: Red's resources as written: 10 wood, 0 mercury, 10 ore, 0 sulfur, 0 crystal, 0 gems, 12345 gold
- day 15: Red's resources; the date: 10 wood, 3 mercury, 10 ore, 0 sulfur, 0 crystal, 0 gems, 15813 gold; date: month 1, week 3, day 1; income: 0 wood, 3 mercury, 0 ore, 0 sulfur, 0 crystal, 0 gems, 3468 gold; the turn's messages: GENRLTXT:14 (no numbers), GENRLTXT:14 (no numbers), GENRLTXT:16 [other: 73 characters] (no numbers)
- anything odd: the game's version; the difficulty: SoD; easy; day 8: the walk's legs to (25, 15) and (25, 11): points left: 760
