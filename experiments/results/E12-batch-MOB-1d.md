# E12 batch MOB-1d — results

> Played by the capture harness on 2026-12-08 (`clients/capture/h3adv.py batch clients/capture/batches/E12-batch-MOB-1d.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory.

Map file: `E12-batch-MOB-1d.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `3739e764`.** The map's description in the scenario list starts with "Stamp 3739e764.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

**Teams: red and blue.** The map makes them allies; any other player plays alone.

1. Copy `E12-batch-MOB-1d.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human (Tan is the computer's), difficulty **Easy**, both players' starting bonus Gold. Red and Blue are allied. Before you start it, compare the stamp at the start of the map's description with the stamp above. Right-click M1 (13, 20) at the start: its aggression must make the row's two answers differ (the capture harness reads it, 3 to 5; played by hand, play on and note it).
4. Order: day 1, Red: MOB-1-4 (the popup, Disguise, the popup again), then MOB-1-5 (M1's popup, Visions, M1's and M2's popups, the visits of M1 and M2); End Turn. Blue: MOB-1-4b right-clicks MOB-1-4. Then the map is done.
5. A right-click popup: hold the right button on the tile, note the window (its lines; a hero's: every stack's creature picture and the number or word under it), release.
6. Every question is answered as the procedure says; every message box is noted (its text's record or, played by hand, its words) and closed with its OK.
7. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E12-batch-MOB-1d.toml`, E12 T10): a hero's army, spell points and day marks (+0x10E Disguise, +0x129 Visions), the popup's lines as the records they were written from and a hero popup's creature pictures (the screen dumped for its counts), the monster's tile word (creature, count, aggression), a player's gold, the questions' and boxes' records.
8. Tiles are (column, row) from 0 at the top left. A step: click the target once (the path's marks show), then again (the hero goes).
9. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## MOB-1-4 — Disguise at Advanced seen by the owner's ally: the disguised army or the true one (D-97) (MOB-1-4, D-97, ADV-FOG-006)

- Red hero **MOB-1-4** (Rion, specialty skill First Aid): attack 1, defense 1, power 1, knowledge 3; Advanced Air Magic; Spell Book (spell book); spells Disguise; army 10 Pikeman, 4 Griffin, 1 Angel
- Blue hero **MOB-1-4b** (Sorsha, specialty creature Swordsman): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 5 Swordsman
- Tan (the computer) hero **MOB-1-4t** (Sanya, specialty skill Eagle Eye): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Peasant

1. Day 1, Red's turn: note MOB-1-4's army, spell points and Disguise mark (+0x10E). Right-click MOB-1-4 (10, 10) (the owner's own view before the cast): note the window's lines and every stack shown (the creature and the number under it).
2. MOB-1-4 casts Disguise (the spell book, Disguise): note the messages, the spell points and the Disguise mark.
3. Right-click MOB-1-4 again (the owner's own view after the cast): note the lines and every stack shown (creature, number).
4. (MOB-1-5's steps; End Turn.) Blue's turn, day 1: select MOB-1-4b, right-click MOB-1-4 (10, 10) (the ally's view): note the lines and every stack shown (creature, number), and MOB-1-4's Disguise mark. Then the map is done.

**Record**

- before (day 1, Red): MOB-1-4's army; spell points; the Disguise mark (+0x10E): army: 0: 10 Pikemen, 1: 4 Griffins, 2: 1 Angel; spell points: 30; Disguise: -1
- the owner's view before the cast: the lines; the stacks shown (creature; the number under it): ?: [other: 25 characters]; lines: 1 / 4 / 10 / 30 / 3 / 1 / 1 / 1 / [other: 7 characters]; stacks: 2015: Angel; 2013: Griffin; 2011: Pikeman; numbers: <out>/popup-MOB-1-4-own-before.xwd
- the cast: messages; spell points; the Disguise mark after: messages: none; spell points: 30 then 28; Disguise: 2
- the owner's view after the cast: the lines; the stacks shown (creature; the number under it): ?: [other: 24 characters]; lines: 0 / 0 / 0 / 28 / 3 / 1 / 1 / 1 / [other: 7 characters]; stacks: 2015: Angel; 2013: Angel; 2011: Angel; numbers: <out>/popup-MOB-1-4-own-after.xwd
- the row (day 1, Blue): the ally's view of MOB-1-4: the lines; the stacks shown (creature; the number under it); MOB-1-4's Disguise mark: ?: [other: 24 characters]; lines: 0 / 0 / 0 / 28 / 3 / 1 / 1 / 1 / [other: 7 characters]; stacks: 2015: Angel; 2013: Angel; 2011: Angel; numbers: <out>/popup-MOB-1-4-ally.xwd; ; Disguise: 2
- anything odd: the game's version; the difficulty; the teams: SoD; easy; red 0, blue 0, tan 1, green 0, orange 0, purple 0, teal 0, pink 0; the starts: 1; the evaluating agent: the lines are the quick view's text items, the stacks' counts from the last slot back, the spell points, the four primary skills from Knowledge back, the name; the ally's dump of the earlier run below (looked at, not kept) shows three Angel pictures over 0, 0, 0, the skills 1 1 1 3 and 28 spell points: the owner's own view and the ally's are the same disguise

## MOB-1-5 — Visions' monster answer on Easy with Basic Diplomacy, against the visit's offer (A-70) (MOB-1-5, A-70, ADV-MON-007, ADV-MON-008)

- Red hero **MOB-1-5** (Loynis, specialty spell Prayer): attack 1, defense 1, power 6, knowledge 2; Basic Diplomacy; Spell Book (spell book); spells Visions; army 5 Angel

1. Day 1, Red's turn (after MOB-1-4): note M1 (13, 20) (creature, count, aggression), M2 (10, 23), MOB-1-5's army, spell points and Visions mark (+0x129), Red's gold. Select MOB-1-5 and right-click M1 (the ordinary popup, before the cast): note its lines.
2. MOB-1-5 casts Visions: note the messages, the spell points and the Visions mark.
3. With MOB-1-5 selected, right-click M1, then M2: note each window's lines (the count; the answer and any price).
4. **The row:** MOB-1-5 walks onto M1 (13, 20): note the question (join, join for gold, flee) and answer the offer to join (free or for gold) **Yes**; an offer to flee No. Note the questions and boxes in order, MOB-1-5's army, Red's gold, M1's tile.
5. **The control:** MOB-1-5 walks onto M2 (10, 23): the offer to flee: **No** (it leaves). Note the questions and boxes in order, MOB-1-5's army, M2's tile. End Turn.

**Record**

- before (day 1, Red): M1 (creature, count, aggression); M2; MOB-1-5's army, spell points, Visions mark (+0x129); Red's gold: M1: 20 Pikemen; aggression ; 4; ; M2: 30 Peasants; aggression ; 10; ; MOB-1-5: 0: 5 Angels; spell points: 20; Visions: -1; treasury: 30 wood, 15 mercury, 30 ore, 15 sulfur, 15 crystal, 15 gems, 30900 gold
- M1's popup before the cast: the lines: ?: [other: 15 characters]; lines: [other: 15 characters]
- the cast: messages; spell points; the Visions mark after: messages: GENRLTXT:66; spell points: 20 then 16; Visions: 0
- M1's popup after the cast (Visions): the lines: GENRLTXT:246: [other: 59 characters]; lines: GENRLTXT:246 / [other: 10 characters]
- the control M2's popup after the cast: the lines: GENRLTXT:246: [other: 60 characters]; lines: GENRLTXT:246 / [other: 11 characters]
- the row: the visit of M1: the questions and boxes in order; battles; MOB-1-5's army; Red's gold; M1's tile: order: question ADVEVENT:89+90 (yes); battles: none; MOB-1-5: 0: 5 Angels, 1: 20 Pikemen; treasury: 30 wood, 15 mercury, 30 ore, 15 sulfur, 15 crystal, 15 gems, 29700 gold; M1: none
- the control: the visit of M2: the questions and boxes in order; battles; MOB-1-5's army; M2's tile: order: question ADVEVENT:91 (no); battles: none; MOB-1-5: 0: 5 Angels, 1: 20 Pikemen; M2: none
- anything odd: the evaluating agent: GENRLTXT 246 is the popup's flight line, the other line the count and name; an earlier run of the same build (M1's aggression 5) gave the same: the popup GENRLTXT:246, the visit ADVEVENT:89+90 (yes, 1 200 gold paid), M2 GENRLTXT:246 and ADVEVENT:91; aggression 3 is part e's MOB-1-5b
