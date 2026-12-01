# E09 batch TWN-7b — results

> Played by the capture harness on 2026-12-01 (`clients/capture/h3adv.py batch clients/capture/batches/E09-batch-7b.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory. The first start stopped on a lost click in the scenario list's starting bonuses (the harness's check) and was started again. A message's gains are counted from the step's start, so a walking hero's own cost shows in the first one (`message_gains`).

Map file: `E09-batch-7b.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `d10a9af5`.** The map's description in the scenario list starts with "Stamp d10a9af5.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

1. Copy `E09-batch-7b.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human, difficulty **Easy**, both players' starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E09-batch-7b.toml`, E09 T64): a hero's points left (+0x4D) and day's maximum (+0x49), whether it is in a boat, its Stables mark (hero +0x105 bit 1), MOVEMENT.TXT as the game loaded it, a town's owner, buildings, visitor and garrison hero, the messages in order (as the records they were written from, `GENRLTXT:581`, never their text), the date. Played by hand the points show on the hero's movement bar.
5. Tiles are (column, row) from 0 at the top left; a town's entrance is the tile its gate stands on. A step: click the target once (the path's marks show), then again (the hero goes). A boat is boarded by a click on it from the land tile beside it and left by a click on a free coast tile beside it. On the town screen the lower portrait is the visitor, the upper the garrison's: click the lower, then the upper, to move the visitor into the garrison.
6. Each day Red plays the steps below, then ends the turn; Blue ends its turn at once.
7. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## TWN-7-3 — The Castle's Stables visited with points left (§3): at once, on the land days, a day in a boat, day 8 (TWN-STB-001, HER-ADV-009)

- Red hero **TWN-7-3** (Sorsha, specialty creature Swordsman): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Pikeman

1. Red's turn, day 1. Note TWN-7-3's points left, day's maximum and Stables mark; MOVEMENT.TXT's Stables value as the game loaded it.
2. TWN-7-3 stands at (20, 19), 11 tiles south of C1: walk straight north onto the entrance (20, 8) (11 steps on grass). The town screen opens: note the messages, TWN-7-3's points left, day's maximum and Stables mark. Close the town.
3. Open C1 again from the town list (select another hero first): note the messages and TWN-7-3's points left. Close the town. (TWN-7-6's and TWN-7-1e's day-1 steps follow; then end the turn.)
4. Red's day 2: note TWN-7-3's points left and day's maximum (a land day). Walk it to (25, 10) and board the boat B2 east of it (26, 10). Note its points left, day's maximum and whether it is in a boat.
5. Red's day 3 (TWN-7-3 starts the turn in the boat): note its points left, day's maximum and Stables mark, beside TWN-7-6's (in B1 since day 1). Land TWN-7-3 on (25, 10); note its points left and day's maximum.
6. Red's day 4: note TWN-7-3's points left and day's maximum (on land).
7. Red's day 8 (week 2): note TWN-7-3's points left, day's maximum and Stables mark.

**Record**

- day 1 before: TWN-7-3's points left; day's maximum; Stables mark; MOVEMENT.TXT's Stables: points: 1560; maximum: 1560; mark: clear; MOVEMENT.TXT: land 1300, 1360, 1430, 1500, 1560, 1630, 1700, 1760, 1830, 1900, 1960, 2000, 2000, 2000, 2000, 2000, 2000, 2000, 2000, 2000, 2000; sea 1500, 2250, 3000, 3750; gloves 300, boots 600, necklace 1000, wings 600, stables 400, lighthouse 500
- day 1 at C1: the messages; points left; day's maximum; Stables mark: town screen: yes; messages: GENRLTXT:581 (no numbers); gains: GENRLTXT:581 (TWN-7-3 points 1560 to 860, TWN-7-3 day points 1560 to 1960); points: 860; maximum: 1960; mark: set
- day 1, C1 opened again: the messages; points left: messages: none; gains: none; points: 860; maximum: 1960; mark: set
- day 2 (land): points left; day's maximum: points: 1960; maximum: 1960; mark: set
- day 2 after boarding: points left; day's maximum; in a boat: points: 0; maximum: 1960; in a boat: yes; tile: 26,10,0
- day 3 (in the boat): TWN-7-3's points left, day's maximum, Stables mark; TWN-7-6's points left and day's maximum: TWN-7-3 points: 3000; maximum: 3000; mark: set; in a boat: yes; TWN-7-6 points: 3000; maximum: 3000; in a boat: yes
- day 3 after landing: points left; day's maximum: points: 0; maximum: 3000; in a boat: no; tile: 25,10,0
- day 4 (land): points left; day's maximum: points: 1960; maximum: 1960; mark: set
- day 8 (week 2): points left; day's maximum; Stables mark: points: 1560; maximum: 1560; mark: clear; date: month 1, week 2, day 1
- anything odd: the game's version; the difficulty: SoD; easy; day 2, at (25, 10) before boarding: points left: 1378

## TWN-7-6 — A Red hero's sea points with Blue's Castle Lighthouse and two neutral ones on the map (T-30, §5) (T-30, TWN-LHT-001, HER-ADV-009)

- Red hero **TWN-7-6** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Pikeman

1. Red's turn, day 1, after TWN-7-3's day-1 steps. Note the Castles with the Lighthouse (B Blue's, N1 and N2 neutral) and their owners; MOVEMENT.TXT's Lighthouse value as the game loaded it; TWN-7-6's points left and day's maximum.
2. TWN-7-6 stands at (25, 14): board the boat B1 east of it (26, 14). Note its points left, day's maximum and whether it is in a boat.
3. Red's day 2 (TWN-7-6 starts the turn in the boat; it stays there to day 3): note its points left and day's maximum.
4. Red's day 3: note the same (TWN-7-3's step 5 reads it beside TWN-7-3's).

**Record**

- day 1: the Lighthouses' towns and owners; MOVEMENT.TXT's Lighthouse; TWN-7-6's points left and day's maximum: B (9, 30): blue; built: 10, 17; N1 (20, 30): neutral; built: 10, 17; N2 (31, 30): neutral; built: 10, 17; MOVEMENT.TXT: land 1300, 1360, 1430, 1500, 1560, 1630, 1700, 1760, 1830, 1900, 1960, 2000, 2000, 2000, 2000, 2000, 2000, 2000, 2000, 2000, 2000; sea 1500, 2250, 3000, 3750; gloves 300, boots 600, necklace 1000, wings 600, stables 400, lighthouse 500; points: 1560; maximum: 1560
- day 1 after boarding: points left; day's maximum; in a boat: points: 0; maximum: 1560; in a boat: yes; tile: 26,14,0
- day 2 (in the boat): points left; day's maximum: points: 3000; maximum: 3000; in a boat: yes
- day 3 (in the boat): points left; day's maximum: points: 3000; maximum: 3000; in a boat: yes
- anything odd: 

## TWN-7-1e — A garrison hero and an entering visitor at the Stables in week 2 (TD-32): the gains at the town screen's opening and their order (TD-32, TWN-STB-001, TWN-ONC-001)

- Red hero **TWN-7-1e** (Edric, specialty creature Griffin): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Pikeman
- Red hero **TWN-7-1f** (Tyris, specialty creature Cavalier): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Pikeman

1. Red's turn, day 1, after TWN-7-6's day-1 steps. TWN-7-1e stands at (9, 19), 11 tiles south of C2: walk onto the entrance (9, 8). The town screen opens: note the messages, TWN-7-1e's points left, day's maximum and Stables mark. Move TWN-7-1e into the garrison. Close the town. End Red's turn.
2. Red's day 2: note TWN-7-1e's points left and day's maximum (a garrison hero).
3. Red's day 8 (week 2; TWN-7-1e in C2's garrison since day 1, TWN-7-1f never moved): note TWN-7-1e's and TWN-7-1f's points left, day's maximum and Stables marks; C2's garrison hero and visitor.
4. TWN-7-1f stands at (9, 22): walk onto C2's entrance (9, 8) (14 steps). The town screen opens: note the messages in order and whose each is (the hero whose points have risen when it shows), both heroes' points left, day's maximum and Stables marks. Close the town.

**Record**

- day 1 at C2: the messages; TWN-7-1e's points left, day's maximum, Stables mark: town screen: yes; messages: GENRLTXT:581 (no numbers); gains: GENRLTXT:581 (TWN-7-1e points 1560 to 860, TWN-7-1e day points 1560 to 1960); points: 860; maximum: 1960; mark: set; C2's garrison hero after: TWN-7-1e
- day 2: TWN-7-1e's points left and day's maximum: points: 1960; maximum: 1960; C2's garrison hero: TWN-7-1e
- day 8 before: TWN-7-1e's and TWN-7-1f's points left, day's maximum, Stables marks; C2's garrison hero and visitor: TWN-7-1e points: 1560; maximum: 1560; mark: clear; TWN-7-1f points: 1560; maximum: 1560; mark: clear; C2 garrison hero: TWN-7-1e; visitor: none
- day 8, TWN-7-1f's entry: the messages in order, whose each: town screen: yes; messages: GENRLTXT:581 (TWN-7-1e points 1560 to 1960, TWN-7-1e day points 1560 to 1960, TWN-7-1f points 1560 to 160), GENRLTXT:581 (TWN-7-1f points 160 to 560, TWN-7-1f day points 1560 to 1960); order: message GENRLTXT:581; message GENRLTXT:581
- day 8 after: TWN-7-1e's and TWN-7-1f's points left, day's maximum, Stables marks: TWN-7-1e points: 1960; maximum: 1960; mark: set; TWN-7-1f points: 560; maximum: 1960; mark: set
- anything odd: 
