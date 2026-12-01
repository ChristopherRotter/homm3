# E09 batch TWN-7e — results

> Played by the capture harness on 2026-12-01 (`clients/capture/h3adv.py batch clients/capture/batches/E09-batch-7e.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory. The batch's first pair of runs was played again once its recipe's records were fixed (their labels, and a field a step's record overwrote); the game showed the same values.

Map file: `E09-batch-7e.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `1fc886a0`.** The map's description in the scenario list starts with "Stamp 1fc886a0.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

**Teams: red and blue.** The map makes them allies; any other player plays alone.

1. Copy `E09-batch-7e.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human, difficulty **Easy**, both players' starting bonus Gold; Tan is the computer's (the map lets no human play it). Red and Blue are allied. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E09-batch-7e.toml`, E09 T64): the creature dialog's Upgrade and Dismiss buttons (their states) and the creature it upgrades to, the question it asks (as the record it was written from, `GENRLTXT:208`, never its text) and its pictures, the players' treasuries and teams, a hero's army, a town's garrison, visitor and buildings. Played by hand they show on the dialogs and the resource bar.
5. Tiles are (column, row) from 0 at the top left; a town's entrance is the tile its gate stands on. A step: click the target once (the path's marks show), then again (the hero goes). On the town screen a stack of the visitor's row clicked twice opens its creature dialog. The Kingdom Overview opens from the adventure map's button; its towns page lists each town's garrison and visitor's stacks, a left click on one opens its creature dialog.
6. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## TWN-7-9a — 2 Angels upgraded in a Castle with the upgraded dwelling 7 (§8.2, §8.3): the button, the question, the price (TWN-UPG-001)

- Red hero **TWN-7-9a** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 2 Angel

1. Red's turn, day 1. Set Red's resources to 10 wood, 0 mercury, 10 ore, 0 sulfur, 0 crystal, 10 gems and 10 000 gold. Note TWN-7-9a's army and C1's buildings.
2. TWN-7-9a stands south of C1 at (8, 10): walk onto the entrance (8, 8). On the town screen click TWN-7-9a's Angels (the visitor's row, slot 0) twice: the creature dialog opens. Note the Upgrade button's state and the creature it upgrades to. Press it: note the question and its pictures; answer yes. Note Red's resources and TWN-7-9a's army. Close the dialog and the town.

**Record**

- before: Red's resources; TWN-7-9a's army; C1's buildings: Red: 10 wood, 0 mercury, 10 ore, 0 sulfur, 0 crystal, 10 gems, 10000 gold; army: 0: 2 Angels; C1 built: 10, 43
- the creature dialog: the Upgrade button; the creature offered: upgrade: enabled (state 0x6); offered: 2 Angels; offers Archangel; dismiss: no button
- Upgrade pressed: the question; its pictures: question: GENRLTXT:208; pictures: GENRLTXT:208: 4 gems, 4000 gold
- after yes: Red's resources; TWN-7-9a's army: Red: 10 wood, 0 mercury, 10 ore, 0 sulfur, 0 crystal, 6 gems, 6000 gold; army: 0: 2 Archangels; screen: town
- anything odd: the game's version; the difficulty: SoD; easy

## TWN-7-9b — A town's garrison upgraded from the Kingdom Overview with no visit (§8.1) (TWN-UPG-001)

- Red hero **TWN-7-9b** (Valeska, specialty creature Archer): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Pikeman

1. Red's turn, day 1, after TWN-7-9a. Note Red's gold, C2's garrison (10 Pikemen) and its visitor (none). (TWN-7-9b stands at (3, 30) and never moves.)
2. Open the Kingdom Overview, its towns page. Left-click C2's garrison stack (the Pikemen): the creature dialog opens. Note the Upgrade button's state and the creature it upgrades to; press it, answer yes. Note Red's gold and C2's garrison. Close the overview.

**Record**

- before: Red's gold; C2's garrison and visitor: gold: 6000; garrison: slot 0: 10 Pikemen; visitor: none
- the overview's creature dialog: the Upgrade button; the creature offered; the question: upgrade: enabled (state 0x6); offered: 10 Pikemen; offers Halberdier; dismiss: enabled (state 0x6); question: GENRLTXT:208; pictures: GENRLTXT:208: 150 gold
- after yes: Red's gold; C2's garrison: gold: 5850; garrison: slot 0: 10 Halberdiers; screen: kingdom
- anything odd: 

## TWN-7-9c — Gelu visiting a Castle with the upgraded dwelling 2 (§8.2 point 4): the upgrade in the town screen and in the overview (TWN-UPG-001)

- Red hero **TWN-7-9c** (Gelu, specialty upgrade): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Archer, 5 Archer

1. Red's turn, day 1, after TWN-7-9b. Note Red's gold and TWN-7-9c's army (10 Archers, then 5 Archers).
2. TWN-7-9c stands south of C3 at (28, 10): walk onto the entrance (28, 8). On the town screen click its first stack (10 Archers) twice: note the Upgrade button's state and the creature it upgrades to (the dialog's offers if more than one); press it, answer yes. Note Red's gold and TWN-7-9c's army. Close the dialog and the town.
3. Open the Kingdom Overview's towns page; left-click C3's visitor's second stack (5 Archers): note the Upgrade button's state and the creature it upgrades to; press it, answer yes. Note Red's gold and TWN-7-9c's army. Close the overview.

**Record**

- before: Red's gold; TWN-7-9c's army: gold: 5850; army: 0: 10 Archers, 1: 5 Archers
- the town screen's dialog: the Upgrade button; the creature offered: upgrade: enabled (state 0x6); offered: 10 Archers; offers Sharpshooter; dismiss: enabled (state 0x6)
- after yes: Red's gold; TWN-7-9c's army: gold: 2850; army: 0: 10 Sharpshooters, 1: 5 Archers; question: GENRLTXT:208; pictures: GENRLTXT:208: 3000 gold
- the overview's dialog: the Upgrade button; the creature offered: upgrade: enabled (state 0x6); offered: 5 Archers; offers Marksman; dismiss: enabled (state 0x6)
- after yes: Red's gold; TWN-7-9c's army: gold: 2600; army: 0: 10 Sharpshooters, 1: 5 Marksmen; question: GENRLTXT:208; pictures: GENRLTXT:208: 250 gold
- anything odd: 

## TWN-7-9d — Blue's hero upgrading in Red's allied Castle (§8.3): who pays (TWN-UPG-001)

- Blue hero **TWN-7-9d** (Tyris, specialty creature Cavalier): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Pikeman

1. Blue's turn, day 1. Set Blue's resources to 10 wood, 0 mercury, 10 ore, 0 sulfur, 0 crystal, 0 gems and 1 000 gold. Note Red's and Blue's gold, the teams and TWN-7-9d's army.
2. TWN-7-9d stands south of Red's C4 at (8, 22): walk onto the entrance (8, 20) (an ally's town: its screen opens). Note whether C4's garrison row shows. Click TWN-7-9d's Pikemen twice: note the Upgrade button's state and the creature; press it, answer yes. Note Red's and Blue's gold and TWN-7-9d's army. Close the dialog and the town.

**Record**

- before: Red's and Blue's gold; the teams; TWN-7-9d's army: Red: 2600; Blue: 1000; teams: red 0, blue 0, tan 1, green 0, orange 0, purple 0, teal 0, pink 0; army: 0: 10 Pikemen
- C4's screen: the garrison row; the creature dialog: the Upgrade button; the creature offered: garrison row shown: none; C4's garrison: empty; garrison hero: none; visitor row: 0: 10; upgrade: enabled (state 0x6); offered: 10 Pikemen; offers Halberdier; dismiss: no button
- after yes: Red's and Blue's gold; TWN-7-9d's army: Red: 2600; Blue: 850; army: 0: 10 Halberdiers; question: GENRLTXT:208; pictures: GENRLTXT:208: 150 gold
- anything odd: Blue's turn: the date: month 1, week 1, day 1; C4's screen opened (an ally's town): yes

## TWN-7-9e — A visitor's last stack in the Kingdom Overview (§8.1, §13.4): whether Dismiss empties the hero's army (TWN-UPG-001, ADV-ARM-004)

- Blue hero **TWN-7-9e** (Edric, specialty creature Griffin): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 5 Pikeman

1. Blue's turn, day 1, after TWN-7-9d (the batch's last steps). Note TWN-7-9e's army (one stack, 5 Pikemen).
2. TWN-7-9e stands south of B at (28, 22): walk onto the entrance (28, 20). On the town screen click its Pikemen twice: note the creature dialog's Dismiss button's state. Close the dialog and the town.
3. Open the Kingdom Overview's towns page; left-click B's visitor's stack: note the dialog's Dismiss button's state. Press Dismiss (a question: yes). Note the messages and TWN-7-9e's army. Close the overview; select TWN-7-9e on the map and note anything odd.

**Record**

- before: TWN-7-9e's army: 0: 5 Pikemen
- the town screen's dialog: the Dismiss button: dismiss: no button; upgrade: no button; offered: 5 Pikemen; offers none
- the overview's dialog: the Dismiss button: dismiss: enabled (state 0x6); upgrade: no button; offered: 5 Pikemen; offers none
- Dismiss pressed: the messages; TWN-7-9e's army: question: GENRLTXT:13; messages: none; army: none; screen: kingdom
- anything odd: TWN-7-9e selected on the map after the dismissal: its army, tile, points; B's visitor: none; on the map: yes; tile: 28,20,0; points: 1360; B's visitor: TWN-7-9e
