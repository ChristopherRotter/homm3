# E12 batch MOB-1e — results

> Played by the capture harness on 2026-12-08 (`clients/capture/h3adv.py batch clients/capture/batches/E12-batch-MOB-1e.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory. Started again 4 time(s) for the recipe's `require` (M3's aggression 3 (L 0, 1 and 2 give three answers); M3's aggression 3 (L 0, 1 and 2 give three answers); M3's aggression 3 (L 0, 1 and 2 give three answers); M3's aggression 3 (L 0, 1 and 2 give three answers) missing).

Map file: `E12-batch-MOB-1e.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `1dcff47c`.** The map's description in the scenario list starts with "Stamp 1dcff47c.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

1. Copy `E12-batch-MOB-1e.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human, difficulty **Easy**, both players' starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above. M3's aggression must be 3 (the capture harness reads it; played by hand, play on and note it).
4. Order: day 1, Red: MOB-1-4e casts Disguise; MOB-1-5b casts Visions, right-clicks M3, visits it; End Turn. Blue: MOB-1-4f right-clicks MOB-1-4e; End Turn. Day 2, Red: the Disguise mark; End Turn. Blue: MOB-1-4f right-clicks MOB-1-4e again. Then the map is done.
5. A right-click popup: hold the right button on the tile, note the window (its lines; every stack's creature picture and the word under it), release.
6. Every question is answered as the procedure says; every message box is noted (its text's record or, played by hand, its words) and closed with its OK.
7. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E12-batch-MOB-1e.toml`, E12 T10): a hero's army, spell points and Disguise mark (+0x10E), the popup's lines as the records they were written from and its creature pictures (the screen dumped for the words under them), the monster's tile word (creature, count, aggression), a player's gold, the questions' and boxes' records.
8. Tiles are (column, row) from 0 at the top left.
9. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## MOB-1-4e — Disguise at Advanced seen by an enemy, and on the next day (D-97's control) (MOB-1-4, D-97, ADV-FOG-006)

- Red hero **MOB-1-4e** (Rion, specialty skill First Aid): attack 1, defense 1, power 1, knowledge 3; Advanced Air Magic; Spell Book (spell book); spells Disguise; army 10 Pikeman, 4 Griffin, 1 Angel
- Blue hero **MOB-1-4f** (Sorsha, specialty creature Swordsman): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 5 Swordsman

1. Day 1, Red's turn: note MOB-1-4e's army, spell points and Disguise mark (+0x10E). MOB-1-4e casts Disguise: note the messages, the spell points and the mark. End Turn.
2. Blue's turn, day 1: select MOB-1-4f, right-click MOB-1-4e (10, 10) (the enemy's view): note the lines and every stack shown (the creature and the word under it). End Turn.
3. Day 2, Red's turn: note MOB-1-4e's Disguise mark. End Turn.
4. Blue's turn, day 2: right-click MOB-1-4e again: note the lines and every stack shown (creature, word).

**Record**

- before (day 1, Red): MOB-1-4e's army; spell points; the Disguise mark (+0x10E): army: 0: 10 Pikemen, 1: 4 Griffins, 2: 1 Angel; spell points: 30; Disguise: -1
- the cast: messages; spell points; the Disguise mark after: messages: none; spell points: 30 then 28; Disguise: 2
- the control (day 1, Blue): the enemy's view of MOB-1-4e: the lines; the stacks shown (creature; the word under it); the Disguise mark: ARRAYTXT:174: [other: 20 characters]; lines: ARRAYTXT:174 / ARRAYTXT:174 / ARRAYTXT:174 / [other: 8 characters]; stacks: 2015: Angel; 2013: Angel; 2011: Angel; words: <out>/popup-MOB-1-4e-enemy.xwd; ; Disguise: 2
- day 2, Red: MOB-1-4e's Disguise mark: Disguise: -1; ; the date: month 1, week 1, day 2
- day 2, Blue: the enemy's view again: the lines; the stacks shown (creature; the word under it): ARRAYTXT:180: [other: 21 characters]; lines: ARRAYTXT:174 / ARRAYTXT:174 / ARRAYTXT:180 / [other: 8 characters]; stacks: 2015: Angel; 2013: Griffin; 2011: Pikeman; words: <out>/popup-MOB-1-4e-enemy-day2.xwd
- anything odd: the game's version; the difficulty; the teams: SoD; easy; red 0, blue 1, tan 2, green 3, orange 4, purple 5, teal 6, pink 7; the starts: 5 (start 1: M3's aggression 3 (L 0, 1 and 2 give three answers) missing; start 2: M3's aggression 3 (L 0, 1 and 2 give three answers) missing; start 3: M3's aggression 3 (L 0, 1 and 2 give three answers) missing; start 4: M3's aggression 3 (L 0, 1 and 2 give three answers) missing); the evaluating agent: the lines are the size words' records (ARRAYTXT 174 to 201), the stacks' from the last slot back, then the name; level 1: no skills, no spell points

## MOB-1-5b — Visions' monster answer on Easy with Basic Diplomacy at aggression 3, against the visit's offer (A-70) (MOB-1-5, A-70, ADV-MON-007, ADV-MON-008)

- Red hero **MOB-1-5b** (Cuthbert, specialty spell Weakness): attack 1, defense 1, power 6, knowledge 2; Basic Diplomacy; Spell Book (spell book); spells Visions; army 5 Angel

1. Day 1, Red's turn (after MOB-1-4e's cast): note M3 (13, 20) (creature, count, aggression), MOB-1-5b's army, Red's gold. MOB-1-5b casts Visions: note the messages and the Visions mark (+0x129).
2. With MOB-1-5b selected, right-click M3: note the window's lines (the count; the answer and any price).
3. MOB-1-5b walks onto M3: note the question (join, join for gold, flee) and answer the offer to join (free or for gold) **Yes**; an offer to flee No. Note the questions and boxes in order, MOB-1-5b's army, Red's gold, M3's tile. End Turn.

**Record**

- before (day 1, Red): M3 (creature, count, aggression); MOB-1-5b's army; Red's gold: M3: 20 Goblins; aggression ; 3; ; MOB-1-5b: 0: 5 Angels; treasury: 30 wood, 15 mercury, 30 ore, 15 sulfur, 15 crystal, 15 gems, 30900 gold
- the cast: messages; spell points; the Visions mark after: messages: GENRLTXT:66; spell points: 20 then 16; Visions: 0
- M3's popup after the cast (Visions): the lines: GENRLTXT:245: [other: 68 characters]; lines: GENRLTXT:16 / [other: 22 characters] / [other: 10 characters]
- the visit of M3: the questions and boxes in order; battles; MOB-1-5b's army; Red's gold; M3's tile: order: question ADVEVENT:86 (yes); battles: none; MOB-1-5b: 0: 5 Angels, 1: 20 Goblins; treasury: 30 wood, 15 mercury, 30 ore, 15 sulfur, 15 crystal, 15 gems, 30900 gold; M3: none
- anything odd: the evaluating agent: the popup's text is GENRLTXT 245 whole (its two lines, the second the fee with a three-digit number: 800), then the count and name; no gold paid at the visit (30 900 before and after)
