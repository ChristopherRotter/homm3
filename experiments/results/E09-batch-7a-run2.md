# E09 batch TWN-7a — results

> Played by the capture harness on 2026-12-01 (`clients/capture/h3adv.py batch clients/capture/batches/E09-batch-7a.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory. The recipe holds steps the template's procedure does not, each noted under its encounter's last line: W2 opened with TWN-7-1b's and TWN-7-1v's marks cleared by a write (hero +0x121: TWN-7-1's exact set-up); S opened from the town list before TWN-7-1c walks onto its entrance (after the siege it stood on (7, 20), not S's visitor: the template's step 3); TWN-7-2c stepped off W4's entrance to (25, 8) before its dismissal (on the entrance the hero screen's Dismiss is disabled). The batch was run again after the first runs had stopped on the recipe's faults (a refused read, the tavern's close awaited, the dismissal).

Map file: `E09-batch-7a.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `3b6fdfe5`.** The map's description in the scenario list starts with "Stamp 3b6fdfe5.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

1. Copy `E09-batch-7a.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human, difficulty **Easy**, both players' starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E09-batch-7a.toml`, E09 T64): a hero's primary skills, experience, level, secondary skills, spell points, tile and its marks of the towns (hero +0x121, by the town's index), a town's owner, visitor and garrison hero, the messages in order with the numbers they show (as the records they were written from, `GENRLTXT:582`, never their text), Red's offers and resources. Played by hand they show on the hero screen and the messages.
5. Tiles are (column, row) from 0 at the top left; a town's entrance is the tile its gate stands on. A step: click the target once (the path's marks show), then again (the hero goes). On the town screen the lower portrait is the visitor, the upper the garrison's (the town's flag without a garrison hero): click the lower, then the upper, to move the visitor into the garrison. To open a town from the town list while a hero stands on its entrance, first select another hero in the hero list.
6. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## TWN-7-1a — A hero placed on the entrance of a Tower with the Wall of Knowledge (TD-32): the town opened from the town list, twice (TD-32, TWN-ONC-001)

- Red hero **TWN-7-1a** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Pikeman

1. Red's turn, day 1, before any hero moves. Note TWN-7-1a's primary skills and marks and W1's visitor (TWN-7-1a has stood on W1's entrance (7, 7) since the start and entered nothing).
2. Select TWN-7-1v in the hero list, then open W1 from the town list: the town screen opens with TWN-7-1a as its visitor. Note the messages in order and TWN-7-1a's primary skills and marks. Close the town.
3. Open W1 again from the town list: note the messages and TWN-7-1a's primary skills. Close the town.

**Record**

- before: TWN-7-1a's primary skills; its marks; W1's visitor: primary: 1/1/1/1; marks: none; visitor: TWN-7-1a
- the first opening: the messages; TWN-7-1a's primary skills; its marks: visitor on the screen: TWN-7-1a; messages: GENRLTXT:582 (1, 1); gains: GENRLTXT:582 (TWN-7-1a knowledge 1 to 2); primary: 1/1/1/2; marks: town 0 (7, 7)
- the second opening: the messages; TWN-7-1a's primary skills: messages: none; gains: none; primary: 1/1/1/2
- anything odd: the game's version; the difficulty: SoD; easy

## TWN-7-1b — The Wall of Knowledge built with a garrison hero and a visitor, both unmarked (TD-32, TWN-7-2's build): the gains and their order (TD-32, TWN-ONC-001)

- Red hero **TWN-7-1b** (Valeska, specialty creature Archer): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Pikeman
- Red hero **TWN-7-1v** (Edric, specialty creature Griffin): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Pikeman

1. Red's turn, day 1, after TWN-7-1a. Note TWN-7-1b's and TWN-7-1v's primary skills and marks.
2. TWN-7-1b stands south of W2 at (16, 9): walk onto the entrance (16, 7). The town screen opens (W2 has Mage Guild 1, no Wall of Knowledge): note the messages. Move TWN-7-1b into the garrison. Close the town.
3. TWN-7-1v stands at (16, 11): walk onto the entrance (16, 7). The town screen opens: note the messages, W2's garrison hero and visitor.
4. Set Red's resources to 20 wood, 0 mercury, 20 ore, 0 sulfur, 0 crystal, 0 gems and 20 000 gold. Open W2's hall, the Wall of Knowledge and Build. Note each message in order and whose gain it is (the hero whose Knowledge has risen when it shows), then both heroes' primary skills and marks and W2's buildings. Close the town.

**Record**

- before: TWN-7-1b's and TWN-7-1v's primary skills; their marks: TWN-7-1b: 1/1/1/1; marks: none; TWN-7-1v: 1/1/1/1; marks: none
- TWN-7-1b's entry (no Wall): the messages; its primary skills; its marks: town screen: yes; messages: none; gains: none; after: TWN-7-1b points 1560 to 1360; primary: 1/1/1/1; marks: none; W2's garrison hero after: TWN-7-1b
- TWN-7-1v's entry: the messages; W2's garrison hero and visitor; TWN-7-1v's primary skills: garrison hero: TWN-7-1b; visitor: TWN-7-1v; primary: 1/1/1/1; town screen: yes; entry messages: none; gains: none
- the Wall built: the messages in order, whose each; W2's buildings: messages: GENRLTXT:582 (TWN-7-1b knowledge 1 to 2, TWN-7-1v points 1560 to 1160), GENRLTXT:582 (TWN-7-1v knowledge 1 to 2); order: message GENRLTXT:582; message GENRLTXT:582; built: 0, 10, 23
- after the build: TWN-7-1b's and TWN-7-1v's primary skills; their marks: TWN-7-1b: 1/1/1/2; marks: town 1 (16, 7); TWN-7-1v: 1/1/1/2; marks: town 1 (16, 7)
- anything odd: the exact set-up: the marks cleared: TWN-7-1b: none; TWN-7-1v: none; W2's garrison hero: TWN-7-1b; visitor: TWN-7-1v; the exact set-up, W2 opened with both marks cleared: on the screen: garrison hero: TWN-7-1b; visitor: TWN-7-1v; the exact set-up: the messages in order, whose each: GENRLTXT:582 (1, 1), GENRLTXT:582 (1, 1); gains: GENRLTXT:582 (TWN-7-1b knowledge 2 to 3), GENRLTXT:582 (TWN-7-1v knowledge 2 to 3); order: message GENRLTXT:582; message GENRLTXT:582; the exact set-up: after: TWN-7-1b: 1/1/1/3; marks: town 1 (16, 7); TWN-7-1v: 1/1/1/3; marks: town 1 (16, 7)

## TWN-7-1c — An enemy Stronghold with the Hall of Valhalla taken by a siege (TD-32): the Attack at the capture and at the next opening (TD-32, TWN-ONC-001)

- Red hero **TWN-7-1c** (Tyris, specialty creature Cavalier): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 20 Pikeman

1. Red's turn, day 1, after TWN-7-1b. Note TWN-7-1c's primary skills and marks; S's owner, garrison and buildings.
2. TWN-7-1c stands south of S at (7, 21): walk onto the entrance (7, 19): the siege against S's garrison (1 Goblin). Win it with auto combat. Note the battle's result, the messages after it, whether a town screen opens, TWN-7-1c's tile, primary skills and marks, S's owner and visitor.
3. Select another hero, then open S from the town list (if TWN-7-1c is not S's visitor, walk it onto the entrance instead). Note the messages and TWN-7-1c's primary skills and marks. Close the town.

**Record**

- before: TWN-7-1c's primary skills; its marks; S's owner, garrison, buildings: primary: 1/1/1/1; marks: none; S owner: neutral; garrison: slot 0: 1 Goblin; built: 10, 23
- after the siege: the result; the messages; a town screen; TWN-7-1c's tile, primary skills, marks; S's owner and visitor: winner: attacker; messages: none; gains: none; after: TWN-7-1c points 1560 to 1360; order: battle (the hero on 7,20); town screen: no; tile: 7,20,0; primary: 1/1/1/1; marks: none; S owner: red; S visitor (another hero selected): none
- S opened: how; the messages; TWN-7-1c's primary skills; its marks: how: TWN-7-1c walked onto the entrance (7, 19); town screen: yes; messages: GENRLTXT:585 (1, 1); gains: GENRLTXT:585 (TWN-7-1c points 1360 to 1260); after: TWN-7-1c attack 1 to 2; primary: 2/1/1/1; marks: town 4 (7, 19); S visitor: none
- anything odd: S opened from the town list first (TWN-7-1c not its visitor): the messages; TWN-7-1c's primary skills; its marks: messages: none; primary: 1/1/1/1; marks: none

## TWN-7-1d — Town Portal into an own Tower with the Wall of Knowledge (TD-32): the Knowledge at the arrival and at the next opening (TD-32, TWN-ONC-001)

- Red hero **TWN-7-1d** (Adela, specialty spell Bless): attack 1, defense 1, power 1, knowledge 2; no skills; Spell Book (spell book); spells Town Portal; army 1 Pikeman

1. Red's turn, day 1, after TWN-7-1c. Note TWN-7-1d's primary skills, spell points, tile and marks.
2. TWN-7-1d (33, 33) casts Town Portal (its spell book; no Earth Magic, so the nearest of Red's towns without a visitor: W3, entrance (33, 30)). Note the messages, whether a town screen opens, TWN-7-1d's tile, primary skills and spell points, W3's visitor.
3. Select another hero, then open W3 from the town list. Note the messages and TWN-7-1d's primary skills and marks. Close the town.

**Record**

- before: TWN-7-1d's primary skills; spell points; tile; marks: primary: 1/1/1/2; spell points: 20; tile: 33,33,0; marks: none
- after the cast: the messages; a town screen; TWN-7-1d's tile, primary skills, spell points; W3's visitor: messages: none; gains: none; after: TWN-7-1d points 1560 to 1260; town screen: no; screens: none; tile: 33,30,0; primary: 1/1/1/2; spell points: 4; W3 visitor (another hero selected): TWN-7-1d
- W3 opened: the messages; TWN-7-1d's primary skills; its marks: messages: GENRLTXT:582 (1, 1); gains: GENRLTXT:582 (TWN-7-1d knowledge 2 to 3); primary: 1/1/1/3; marks: town 5 (33, 30)
- anything odd: 

## TWN-7-2a — The Academy of Battle Scholars for a hero with Expert Learning (§2.1): the experience and the message's number (TWN-ONC-001, HER-EXP-001)

- Red hero **TWN-7-2a** (Rion, specialty skill First Aid, 2000 experience): attack 1, defense 1, power 1, knowledge 1; Expert Learning; no artifacts; no spells; army 1 Pikeman

1. Red's turn, day 1, after TWN-7-1d. Note TWN-7-2a's experience, level, primary and secondary skills (Expert Learning; experience 2 000 at the start, its levels at load chosen by the game).
2. TWN-7-2a stands south of D at (33, 9): walk onto the entrance (33, 7). The town screen opens: note each message with the numbers it shows, TWN-7-2a's experience, level and marks. Close the town.

**Record**

- before: TWN-7-2a's experience; level; primary skills; secondary skills: experience: 2000; level: 3; primary: 1/2/2/1; skills: Learning expert, Tactics advanced
- at D: the messages with their numbers; the level-ups; TWN-7-2a's experience, level, marks: messages: GENRLTXT:584 (1150, 1000); pictures: none; order: message GENRLTXT:584; level-ups: none; experience: 3150; level: 3; marks: town 3 (33, 7); town screen: yes
- anything odd: 

## TWN-7-2c — A hero who used the Wall of Knowledge dismissed and hired again (§2.2): the mark and the Knowledge (TWN-ONC-001, TWN-TAV-001)

- Red hero **TWN-7-2c** (Christian, specialty creature Ballista): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Pikeman

1. Red's turn, day 1, after TWN-7-2a. Note TWN-7-2c's primary skills and marks.
2. TWN-7-2c stands south of W4 at (25, 9): walk onto the entrance (25, 7). The town screen opens: note the messages and TWN-7-2c's primary skills and marks. Close the town.
3. Open TWN-7-2c's hero screen and click Dismiss (the question: yes). Note its owner, primary skills and marks.
4. Set Red's resources to 20 wood, 0 mercury, 20 ore, 0 sulfur, 0 crystal, 0 gems and 20 000 gold. The harness narrows the pool: every free type reserved but TWN-7-2c's. Open W4 from the town list, click the Tavern, select slot 0, Recruit. Note the hired hero, the messages, its primary skills and marks, and Red's slot 0 (the replacement).
5. Move the hired hero into W4's garrison. Click the Tavern, select slot 0 (TWN-7-2c), Recruit. Note the messages, TWN-7-2c's primary skills and marks, W4's visitor and garrison hero. Close the town.

**Record**

- before: TWN-7-2c's primary skills; its marks: primary: 1/1/1/1; marks: none
- the visit: the messages; TWN-7-2c's primary skills; its marks: messages: GENRLTXT:582 (1, 1); gains: GENRLTXT:582 (TWN-7-2c knowledge 1 to 2, TWN-7-2c points 1560 to 1360); primary: 1/1/1/2; marks: town 2 (25, 7)
- dismissed: TWN-7-2c's owner, primary skills, marks: on W4's entrance, Dismiss: disabled (state 0xe); question: none; owner: red; primary: 1/1/1/2; marks: town 2 (25, 7); on (25, 8), Dismiss: enabled (state 0x6); question: GENRLTXT:23; owner: none; primary: 1/1/1/2; marks: town 2 (25, 7); pool: free
- the first hire: the hero hired; the messages; its primary skills and marks; Red's slot 0 after: hired: Sorsha; messages: GENRLTXT:582 (1, 1); gains: GENRLTXT:582 (Sorsha new 2/2/1/2); primary: 2/2/1/2; marks: town 2 (25, 7); slot 0: TWN-7-2c (Knight, type 6): 1 Pikeman; points 2000 of 2000; spell points 20; artifacts worn 0, backpack 0
- TWN-7-2c hired again: the messages; its primary skills; its marks; W4's visitor and garrison hero: messages: none; gains: none; after: TWN-7-2c new 1/1/1/2; primary: 1/1/1/2; marks: town 2 (25, 7); visitor: TWN-7-2c; garrison hero: Sorsha
- anything odd: the dismissal refused on W4's entrance: TWN-7-2c stepped off to (25, 8) and dismissed there (an extra step); its tile; W4's visitor: tile: 25,8,0; W4's visitor: none; W4's tavern before the first hire: Red's offers: slot 0: Sorsha (Knight), slot 1: Pasis (Planeswalker); Recruit: enabled (state 0x6); the first hire's hero moved into W4's garrison: messages: none; gains: none; W4's garrison hero: Sorsha
