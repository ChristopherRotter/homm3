# E10 batch GAM-1e — results

> Played by the capture harness on 2026-12-01 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-1e.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory.

Map file: `E10-batch-GAM-1e.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `29d12fb3`.** The map's description in the scenario list starts with "Stamp 29d12fb3.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

**Teams: red and blue.** The map makes them allies; any other player plays alone.

1. Copy `E10-batch-GAM-1e.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human (Tan is the computer's), difficulty **Easy**, both players' starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above.
4. A battle Red's or Blue's side fights during the computer's turn: auto combat. Every message box is noted and closed with its OK.
5. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E10-batch-GAM-1e.toml`, E10 T5a): a town's owner, visitor and garrison, a hero's army, a battle's sides at its opening (each side's owner and human flags: the battle manager +0x54A8, +0x54A4, +0x54A6) and stacks by army slot, the message boxes' texts as the records they were written from.
6. Tiles are (column, row) from 0 at the top left; a town's entrance is the tile its gate stands on. A step: click the target once (the path's marks show), then again (the hero goes).
7. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-1-8 — The computer besieges an ally's visitor: whose side defends, whose army (§6.1, TWN-SIE-001) (GAM-1-8, TWN-SIE-001, TWN-VIS-002)

- Blue hero **GAM-1-8** (Adela, specialty spell Bless): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Griffin
- Red hero **GAM-1-8r** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 1 Pikeman
- Tan (the computer) hero **GAM-1-8t** (Sylvia, specialty skill Navigation): attack 5, defense 5, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Archangel

1. Red's turn, day 1: note RT's garrison and the teams; End Turn.
2. Blue's turn, day 1: GAM-1-8 at (12, 17) walks onto RT's entrance (12, 14) (its ally's town: the town screen; close it). Note RT's visitor and garrison and GAM-1-8's army. End Turn.
3. Tan's turn (the computer's): if GAM-1-8t steps onto RT's gate, the battle shows; the defending side is played by auto combat. Note the battle's sides at its opening (whose colour, who plays each), the defending side's stacks by army slot, the outcome, every box, and then RT's owner, visitor and garrison and GAM-1-8's army. If no battle comes, note where GAM-1-8t went and end the turns until it does (at most three days).

**Record**

- before: RT's garrison; the teams: garrison: slot 0: 10 Pikemen, slot 1: 5 Archers; teams: red 0, blue 0, tan 1, green 0, orange 0, purple 0, teal 0, pink 0; tan: heroes 1; towns 1; days -1; out 0; human 0
- Blue's visit: the town screen; RT's visitor and garrison; GAM-1-8's army: town screen: yes; standing: GAM-1-8; garrison: slot 0: 10 Pikemen, slot 1: 5 Archers; GAM-1-8: 0: 1 Griffin; messages: none
- Tan's turn: the battle's day; GAM-1-8t's tile before it: before: 15,18,0; RT's visitor (GAM-1-8 selected): GAM-1-8; a battle: yes; now: month 1, week 1, day 2; GAM-1-8t on: 7,26,0; computer turns: tan (15.23 s)
- the battle's opening: the sides (owner, human, here): attacker tan (human 0, here 0); defender red (human 1, here 1)
- the battle's opening: the defending side's stacks by army slot: slot 0: 1 Griffin, slot 1: 10 Pikemen, slot 2: 5 Archers; attacker: slot 0: 10 Archangels
- the battle: the stacks at the start and the end; the winner: attacker 10 Archangels | defender 1 Griffin, 10 Pikemen, 5 Archers; end: attacker 10 Archangels | defender none; winner: attacker
- after it: the boxes; RT's owner, visitor and garrison; GAM-1-8's army; GAM-1-8 on the map: GENRLTXT:48, GENRLTXT:96; Red's start: GENRLTXT:14, ARRAYTXT:128; RT: tan; standing: none; garrison: empty; GAM-1-8: 0: 1 Pikeman; on the map: no
- anything odd: the game's version; the difficulty: SoD; easy; Blue's start: the boxes: GENRLTXT:14, ARRAYTXT:128
