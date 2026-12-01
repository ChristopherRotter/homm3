# E10 batch GAM-1c — results

> Played by the capture harness on 2026-12-01 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-1c.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory.

Map file: `E10-batch-GAM-1c.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `ca748e9e`.** The map's description in the scenario list starts with "Stamp ca748e9e.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

**Teams: red and blue.** The map makes them allies; any other player plays alone.

1. Copy `E10-batch-GAM-1c.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human (Tan is the computer's), difficulty **Easy**, both players' starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. Order: day 1, Red: GAM-1-4 (the popup, the meeting, Blue's town, the walk east, Town Portal); End Turn. Blue: GAM-1-5 (Tan's town, then Tan's hero). The game ends there.
5. Each battle by auto combat; a level-up's dialog after it: take the left skill.
6. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E10-batch-GAM-1c.toml`, E10 T5a): the heroes' armies, artifacts and spells, the exchange's slots as it shows them, the popup's texts as the records they were written from, the players' explored tiles (the tiles' vision words), a town's owner and buildings, a player's record (game +0x20AD0 + 0x168 x colour), the players out of the game (game +0x1F636), the scenario's end (0x6972B8) and result (0x699510).
7. Tiles are (column, row) from 0 at the top left; a town's entrance is the tile its gate stands on. A step: click the target once (the path's marks show), then again (the hero goes).
8. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-1-4 — Two allied humans: the meeting and its gifts, the ally's town and its guild, the ally's hero's popup, the shared fog, Town Portal to the ally's town (§6) (GAM-1-4, D-82, GAM-TEM-002, GAM-TEM-003, GAM-TEM-004, TWN-VIS-002)

- Red hero **GAM-1-4** (Loynis, specialty spell Prayer): attack 1, defense 1, power 1, knowledge 5; Expert Earth Magic, Expert Logistics; Boots of Speed (feet), Centaurs Axe (right hand), Spell Book (spell book); spells Town Portal; army 2 Archangel, 1 Angel
- Blue hero **GAM-1-4b** (Adela, specialty spell Bless): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 3 Archangel

1. Red's turn, day 1. Note the teams, GAM-1-4's and GAM-1-4b's armies and artifacts, GAM-1-4's spells, and the tiles of the east box (21, 12) to (32, 22) Blue has explored.
2. Right-click Blue's GAM-1-4b at (9, 18): note the window's lines (its army's counts as numbers or as words).
3. GAM-1-4 steps east onto GAM-1-4b (the meeting: the exchange opens, GAM-1-4 on the left). (1) Click GAM-1-4's Angel (slot 1), then GAM-1-4b's empty slot 1: note both armies as shown. (2) Click GAM-1-4's Centaur's Axe (right hand), then GAM-1-4b's right hand: note both heroes' worn artifacts. (3) Click GAM-1-4b's Archangels (slot 0), then GAM-1-4's empty slot 2: note both armies. (4) Click GAM-1-4's Archangels (slot 0), then GAM-1-4b's Archangels (slot 0): note both armies. Close the exchange; note both heroes' armies and artifacts.
4. GAM-1-4 walks onto BT's entrance (12, 14): note whether the town screen opens; open the hall, click the Tavern's slot and press Build: note the button's state and BT's buildings. Close; note GAM-1-4's spells. Walk GAM-1-4 off the gate to (12, 16).
5. GAM-1-4 walks east to (26, 17): note the east box's tiles Blue has explored now.
6. GAM-1-4 casts Town Portal (Expert): note what opens (the town list and its entries, or a refusal); close the list without choosing (Escape: no cast) and note GAM-1-4's tile and spell points. End Turn (note the boxes).

**Record**

- before: the teams; GAM-1-4 (army, artifacts, spells); GAM-1-4b (army, artifacts); the east box explored by Blue: teams: red 0, blue 0, tan 1, green 0, orange 0, purple 0, teal 0, pink 0; GAM-1-4: 0: 2 Archangels, 1: 1 Angel; worn: Centaurs Axe (right hand), Boots of Speed (feet), Catapult (war machine 4), Spell Book (spell book); spells: Town Portal; GAM-1-4b: 0: 3 Archangels; worn: Catapult (war machine 4); Blue explored: none
- GAM-1-4b's popup for Red: its lines; its army's counts (numbers or words): ?: [other: 21 characters]; the window: <out>/popup-GAM-1-4b.xwd (its army's counts drawn outside the text items: numbers, or words); looked at (the T5a agent, the dump not kept): the Archangels' count shown as the number 3, the spell points 10
- the meeting (1): the Angel into GAM-1-4b's empty slot 1: both armies shown: left: 0: 2; right: 0: 3, 1: 1
- the meeting (2): the axe given: both heroes' worn artifacts: GAM-1-4: Boots of Speed (feet), Catapult (war machine 4), Spell Book (spell book); GAM-1-4b: Centaurs Axe (right hand), Catapult (war machine 4)
- the meeting (3): GAM-1-4b's Archangels clicked, then GAM-1-4's empty slot: both armies shown: left: 0: 2; right: 0: 3, 1: 1; selected: no bars
- the meeting (4): the merge onto GAM-1-4b's Archangels: both armies shown: left: 0: 2; right: 0: 3, 1: 1; selected: no bars
- after the meeting: both heroes' armies and artifacts: GAM-1-4: 0: 2 Archangels; worn: Boots of Speed (feet), Catapult (war machine 4), Spell Book (spell book); GAM-1-4b: 0: 3 Archangels, 1: 1 Angel; worn: Centaurs Axe (right hand), Catapult (war machine 4); screens: exchange
- BT: the town screen; the Tavern's Build button; BT's buildings; GAM-1-4's spells before and after: Build: greyed (state 0x26); town screen: yes; built: 0, 10, 23; spells before: Town Portal; after: Summon Boat, Town Portal, Magic Arrow, Dispel, Stone Skin, Haste; messages: GENRLTXT:7
- the walk east: the east box explored by Blue after it: Blue: 21,12 22,12 23,12 24,12 25,12 26,12 27,12 28,12 21,13 22,13 23,13 24,13 25,13 26,13 27,13 28,13 29,13 21,14 22,14 23,14 24,14 25,14 26,14 27,14 28,14 29,14 30,14 21,15 22,15 23,15 24,15 25,15 26,15 27,15 28,15 29,15 30,15 31,15 21,16 22,16 23,16 24,16 25,16 26,16 27,16 28,16 29,16 30,16 31,16 21,17 22,17 23,17 24,17 25,17 26,17 27,17 28,17 29,17 30,17 31,17 21,18 22,18 23,18 24,18 25,18 26,18 27,18 28,18 29,18 30,18 31,18 21,19 22,19 23,19 24,19 25,19 26,19 27,19 28,19 29,19 30,19 31,19 22,20 23,20 24,20 25,20 26,20 27,20 28,20 29,20 30,20 23,21 24,21 25,21 26,21 27,21 28,21 29,21 24,22 25,22 26,22 27,22 28,22; Red: 21,12 22,12 23,12 24,12 25,12 26,12 27,12 28,12 21,13 22,13 23,13 24,13 25,13 26,13 27,13 28,13 29,13 21,14 22,14 23,14 24,14 25,14 26,14 27,14 28,14 29,14 30,14 21,15 22,15 23,15 24,15 25,15 26,15 27,15 28,15 29,15 30,15 31,15 21,16 22,16 23,16 24,16 25,16 26,16 27,16 28,16 29,16 30,16 31,16 21,17 22,17 23,17 24,17 25,17 26,17 27,17 28,17 29,17 30,17 31,17 21,18 22,18 23,18 24,18 25,18 26,18 27,18 28,18 29,18 30,18 31,18 21,19 22,19 23,19 24,19 25,19 26,19 27,19 28,19 29,19 30,19 31,19 22,20 23,20 24,20 25,20 26,20 27,20 28,20 29,20 30,20 23,21 24,21 25,21 26,21 27,21 28,21 29,21 24,22 25,22 26,22 27,22 28,22; GAM-1-4 on: 26,17,0
- Town Portal: what opened (the list's entries); the messages; GAM-1-4's tile and spell points after it: the book opened; Town Portal; the view 0x642e30; spell points 50 then 50; listed: Summon Boat (place 0), Town Portal (place 1); the window: 0x642e30; its texts: [TOWNNAME:9] / [GENRLTXT:687] / [SPTRAITS:14]; its items: 30721, 30722, 14, 3, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 2, 1, 0; dialog: none; messages: none; tile: 26,17,0; spell points: 50; unknown screens: none
- Red's End Turn: the boxes: none; pictures: none; Blue's start: GENRLTXT:14
- anything odd: the game's version; the difficulty: SoD; easy; 1 dialog(s) after the walk to [12, 14]; GAM-1-4 off BT's gate: its tile; BT's visitor: 12,16,0; none

## GAM-1-5 — The team's victory: Tan's town and last hero taken by Blue (§4.2) (GAM-1-5, GAM-END-004, GAM-END-006)

- Blue hero **GAM-1-5** (Caitlin, specialty resource gold): attack 5, defense 5, power 1, knowledge 1; no skills; no artifacts; no spells; army 5 Archangel
- Opponent: Tan (the computer) hero **GAM-1-5t** (Sylvia, specialty skill Navigation): attack 0, defense 0, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Peasant

1. Blue's turn, day 1 (after Red's End Turn). Note the players' records. GAM-1-5 at (28, 33) walks onto Tan's TT entrance (28, 30) (empty: TT becomes Blue's). Note every box, TT's owner and Tan's record.
2. GAM-1-5 steps onto Tan's GAM-1-5t at (32, 31): auto combat. Note every box after the battle in order (text, picture), Tan's record, whether the scenario ended and the screen that follows.

**Record**

- before: the players' records (Red; Blue; Tan): red: heroes 1; towns 0; days 6; out 0; human 1; blue: heroes 2; towns 1; days -1; out 0; human 1; tan: heroes 1; towns 1; days -1; out 0; human 0; current: blue
- TT taken: the boxes; TT's owner; Tan's record: none; town screen: yes; TT: blue; tan: heroes 1; towns 0; days 7; out 0; human 0
- the battle: the stacks at the start and the end; the winner: attacker 5 Archangels | defender 1 Peasant; end: attacker 5 Archangels | defender none; winner: attacker
- after the battle: the boxes in order (records, pictures); Tan's record; the scenario's end and result; the screen: battle (the hero on 31,31); message GENRLTXT:6; message GENRLTXT:660; messages: GENRLTXT:6, GENRLTXT:660; pictures: GENRLTXT:6: Tan; tan: heroes 0; towns 0; days 7; out 1; human 0; the end: yes (result 1); the step: result 1 (the display: <out>/ended.xwd)
- anything odd: 2 dialog(s) after the walk to [32, 31]
