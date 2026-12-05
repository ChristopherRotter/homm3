# E09 batch TWN-8c — results

> Played by the capture harness on 2026-12-05 (`clients/capture/h3adv.py batch clients/capture/batches/E09-batch-8c.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory.

Map file: `E09-batch-8c.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `ba057afe`.** The map's description in the scenario list starts with "Stamp ba057afe.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

1. Copy `E09-batch-8c.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human, difficulty **Easy**, both players' starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E09-batch-8c.toml`, E09 T75): the Grail's place and finder, a hero's tile, movement points, day's maximum, worn artifacts and backpack, army, morale and luck as the game shows them, the towns' buildings, a tile's objects, the tavern's offers and the pool, the market's offers, the messages.
5. Tiles are (column, row) from 0 at the top left; a town's entrance is the tile its gate stands on. A step: click the target once (the path's marks show), then again (the hero goes). The dig: the Adventure Options' Dig button (or D) for the selected hero.
6. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## TWN-8-5 — The dig (T-39, TD-46): a full backpack where the Grail lies, a movement artifact swapped in the hero screen before digging, the find (T-39, TD-46, TWN-DIG-001, TWN-GRL-001)

- Red hero **TWN-8-5** (Sylvia, specialty skill Navigation): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 2 Angel
- Red hero **TWN-8-5a** (Sorsha, specialty creature Swordsman): attack 1, defense 1, power 1, knowledge 1; no skills; the backpack filled to 64 with Centaurs Axe; no spells; army 2 Angel
- Red hero **TWN-8-5b** (Christian, specialty creature Ballista): attack 1, defense 1, power 1, knowledge 1; no skills; Boots of Speed (feet); no spells; army 2 Angel

1. Red's turn, day 1, before any hero moves. Note the Grail's place, whether the map has one and its finder; the objects on T_G (30, 30) and whether it is blocked.
2. TWN-8-5a (29, 30) steps onto T_G (30, 30). Note its tile.
3. TWN-8-5b (44, 30) has not moved: note its movement points and day's maximum. Open its hero screen, take the Boots of Speed off into the backpack, close it. Note its movement points, day's maximum, worn artifacts and backpack. Dig: note the message, whether a Hole appears on its tile, its points after. (Red's other rows follow; Red ends the turn; Blue's turn.)
4. Red's turn, day 2. TWN-8-5a on T_G (full points: note them and the day's maximum) digs: note the message, whether a Hole appears, its points, backpack count and the Grail's place and flag after. TWN-8-5a steps east off T_G to (31, 30).
5. TWN-8-5b (full points, the Boots in the backpack) digs where it stands: note the message, the Hole, its points after.
6. TWN-8-5 (30, 33) steps onto T_G (30, 30). Red ends the turn; Blue's turn.
7. Red's turn, day 3. TWN-8-5 on T_G (full points) digs: note the message, the Hole, its points and day's maximum, its backpack, the Grail's place, flag and finder after.

**Record**

- day 1 at the start: the Grail's place, whether the map has one, its finder; T_G's objects and blocked bit: the Grail: at 30,30,0 (present 1); finder none; conquest 0; T_G's draw list: none; its access: blocked none; visitable none; its tile: 0x00000000 class 0.-1
- day 1: TWN-8-5a's tile after its step onto T_G: tile: 30,30,0; the path's mark: green; points: 1900; of the day's: 2000; dialogs: none; T_G's draw list: none
- day 1: TWN-8-5b before the hero screen (points, maximum); after taking the Boots off (points, maximum, worn, backpack); its dig: the message, a Hole, its points: in the hero screen after the clicks: backpack: Boots of Speed; shown: Boots of Speed, empty, empty, empty, empty; worn: none; the cursor holds: none; before the hero screen: points: 2600; maximum: 2600; the screen closed: points: 2600; maximum: 2000; worn: none; backpack: Boots of Speed; the dig: options (Dig state 0x6); messages: GENRLTXT:57; a Hole on its tile before: no; after: no; points: 2600; maximum: 2000
- day 2: TWN-8-5a on T_G: points and maximum; its dig: the message, a Hole, its points, its backpack's count, the Grail's place and flag: tile: 30,30,0; points: 2000; maximum: 2000; the dig: options (Dig state 0x6); messages: GENRLTXT:248; a Hole before: no; after: no; points: 2000; backpack's count: 64; the Grail: at 30,30,0 (present 1); finder none; conquest 0
- day 2: TWN-8-5b's dig (no swap): the message, a Hole, its points: points: 2000; maximum: 2000; the dig: options (Dig state 0x6); messages: GENRLTXT:60; a Hole before: no; after: yes (object 16); points: 0; maximum: 2000; its tile's draw list: object 16 class 124.0 (AVLholg0.def; anchor 44,30, cell 0,0, layer 0)
- day 3: TWN-8-5's dig on T_G: the message, a Hole, its points and maximum, its backpack, the Grail's place, flag and finder: tile: 30,30,0; points: 2000; maximum: 2000; the dig: options (Dig state 0x6); messages: GENRLTXT:59 [then The Grail, 0 more characters], ARTRAITS:4.22 (The Grail's description); pictures: none; a Hole before: no; after: yes (object 17); points: 0; maximum: 2000; backpack: The Grail; the Grail: at 30,30,0 (present 0); finder red; conquest 0; T_G's draw list: object 17 class 124.0 (AVLholg0.def; anchor 30,30, cell 0,0, layer 0)
- anything odd: the game's version; the difficulty; the date; C1's entrance (10, 8): its draw list (the read's check): SoD; easy; month 1, week 1, day 1; object 9 class 98.0 (AVCcasx0.def; anchor 12,8, cell 2,0, layer 1); the date at Red's day 2: month 1, week 1, day 2; TWN-8-5a's step east off T_G: its tile; T_G's draw list after: 31,30,0; none; TWN-8-5's step onto T_G (day 2): its tile; its points: 30,30,0; 1700; the date at Red's day 3: month 1, week 1, day 3

## TWN-8-6 — A hero carrying the Grail defeated by a hero, then hired again from a tavern (T-40, TD-48) (T-40, TD-48, TWN-GRB-002, HER-ART-004)

- Red hero **TWN-8-6** (Tyris, specialty creature Cavalier): attack 1, defense 1, power 1, knowledge 1; no skills; Centaurs Axe (right hand), The Grail (backpack); no spells; army 1 Peasant
- Opponent: Blue hero **TWN-8-6x** (Crag Hack, specialty skill Offense): attack 5, defense 5, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Archangel

1. Red's turn, day 1. Note TWN-8-6's worn artifacts, backpack and army; TWN-8-6x's (Blue's) worn artifacts and backpack.
2. TWN-8-6 (16, 40) attacks TWN-8-6x east of it (17, 40) with auto combat and loses. Note the battle's winner, TWN-8-6's record (owner, worn artifacts, backpack, army), its pool state, TWN-8-6x's worn artifacts and backpack, the messages.
3. In C1 (10, 8): Red's tavern offers. Make TWN-8-6's type the only free one (the harness narrows the pool), hire one of the offers (the replacement offer drawn is then TWN-8-6), move it out of the visitor's place, and hire TWN-8-6. Note its worn artifacts, backpack, army and the offers.

**Record**

- before: TWN-8-6's worn artifacts, backpack, army; TWN-8-6x's worn artifacts and backpack: TWN-8-6: worn: Centaurs Axe (right hand); backpack: The Grail; army: 1 Peasant; TWN-8-6x: worn: none; backpack: none; pool: red
- after the battle: the winner; TWN-8-6's record (owner, worn, backpack, army); its pool state; TWN-8-6x's worn and backpack; the messages: winner: defender; TWN-8-6: owner: none; worn: none; backpack: none; its count: 0; army: 1 Pikeman; pool: free; TWN-8-6x: worn: Centaurs Axe (right hand); backpack: none; the dialogs: battle (the hero on 16,40); message GENRLTXT:31; messages: GENRLTXT:31
- the tavern: Red's offers; the first hire; the replacement offer: Red's offers: slot 0: Orrin (Knight), slot 1: Ingham (Cleric); the pool narrowed: blue 2, free 1, red 5, reserved 148; TWN-8-6: free; hired from slot 0: Orrin; the offers after: slot 0: TWN-8-6 (Knight), slot 1: Ingham (Cleric)
- TWN-8-6 hired again: its worn artifacts, backpack, army: C1's visitor: TWN-8-6; worn: none; backpack: none; its count: 0; army: 1 Pikeman; owner: red; the offers after: slot 0: empty, slot 1: Ingham (Cleric); pool: red
- anything odd: TWN-8-6's battle: the stacks at the start and the end: attacker 1 Peasant | defender 10 Archangels; attacker none | defender 10 Archangels; the first hire moved out of the visitor's place: C1's garrison hero, visitor: Orrin; none; C1's visit: the messages; the order: none; none

## TWN-8-7 — The Grail at the Artifact Merchants (T-36): offered, for how much, sold (T-36, TWN-GRB-002, TWN-MRC-001)

- Red hero **TWN-8-7** (Valeska, specialty creature Archer): attack 1, defense 1, power 1, knowledge 1; no skills; The Grail (backpack); no spells; army 2 Angel

1. Red's turn, day 1. Note TWN-8-7's backpack and Red's resources; MT's Merchants' stock.
2. TWN-8-7 (10, 26) walks into MT (entrance (10, 24)). Open the Marketplace, the artifacts' sale (the hero's artifacts against resources): note whether the Grail is offered and its price for each resource. Sell it for gold. Note TWN-8-7's backpack, Red's resources and the messages; the Merchants' stock.

**Record**

- before: TWN-8-7's backpack; Red's resources; the Merchants' stock: backpack: The Grail; Red: 30 wood, 15 mercury, 30 ore, 15 sulfur, 15 crystal, 15 gems, 25500 gold; stock: Cards of Prophecy (treasure), Cape of Conjuring (treasure), Helm of the Alabaster Unicorn (treasure), Scales of the Greater Basilisk (minor), Vampire's Cowl (minor), Buckler of the Gnoll King (minor), Pendant of Negativity (major)
- the sale: the Grail offered? its price per resource: screen: 3 (artifacts sold); the backpack's places: 18: The Grail, 19: empty, 20: empty, 21: empty, 22: empty; the pair: position 18 (The Grail) for wood; wood: 1 The Grail for 1 wood; mercury: 1 The Grail for 1 mercury; ore: 1 The Grail for 1 ore; sulfur: 1 The Grail for 1 sulfur; crystal: 1 The Grail for 1 crystal; gems: 1 The Grail for 1 gems; gold: 1 The Grail for 1 gold; most: 1; buttons: screens 16, 17, 18; trade enabled
- after selling for gold: TWN-8-7's backpack; Red's resources; the messages; the Merchants' stock: gained: +1 gold; backpack: none; Red: 30 wood, 15 mercury, 30 ore, 15 sulfur, 15 crystal, 15 gems, 25501 gold; the action's messages: none; places: 18: empty, 19: empty, 20: empty, 21: empty, 22: empty; stock: Cards of Prophecy (treasure), Cape of Conjuring (treasure), Helm of the Alabaster Unicorn (treasure), Scales of the Greater Basilisk (minor), Vampire's Cowl (minor), Buckler of the Gnoll King (minor), Pendant of Negativity (major)
- anything odd: TWN-8-7's visit: a town screen; how it closed; the messages; the windows: town screen: yes; closed: click; messages: none; windows: none

## TWN-8-8 — Two Castles with the Colossus and two Ramparts with the Spirit Guardian (TD-47): a hero's morale and luck, against one of each (TD-47, TWN-GRB-002)

- Red hero **TWN-8-8** (Rion, specialty skill First Aid): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Pikeman, 1 Skeleton
- Blue hero **TWN-8-8b** (Caitlin, specialty resource gold): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Pikeman, 1 Skeleton

1. Red's turn, day 1. Note C1's, C2's, R1's and R2's buildings. Note TWN-8-8's morale and luck as the game shows them (the hero screen; the modifiers' lines where shown).
2. Blue's turn, day 1. Note BC's and BR's buildings, TWN-8-8b's morale and luck as shown (the same).

**Record**

- Red: C1, C2, R1, R2's buildings; TWN-8-8's morale and luck (and the lines shown): C1: 5, 7, 10, 23, 26; C2: 7, 10, 26; R1: 7, 10, 23, 26; R2: 7, 10, 23, 26; TWN-8-8's morale shown: +2 (frame 5); its lines: [other: 13 characters] / [other: 57 characters] / [other: 27 characters] / BLDGSPEC:9 (castle 26) +2; luck shown: +2 (frame 5); its lines: [other: 11 characters] / [other: 81 characters] / [other: 25 characters] / BLDGSPEC:20 (rampart 26) +2
- Blue: BC, BR's buildings; TWN-8-8b's morale and luck (and the lines shown): BC: 7, 10, 26; BR: 7, 10, 23, 26; TWN-8-8b's morale shown: +2 (frame 5); its lines: [other: 13 characters] / [other: 57 characters] / [other: 27 characters] / BLDGSPEC:9 (castle 26) +2; luck shown: +2 (frame 5); its lines: [other: 11 characters] / [other: 81 characters] / [other: 25 characters] / BLDGSPEC:20 (rampart 26) +2
- anything odd: 
