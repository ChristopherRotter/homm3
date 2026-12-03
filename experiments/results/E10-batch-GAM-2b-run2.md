# E10 batch GAM-2b — results

> Played by the capture harness on 2026-12-03 (`clients/capture/h3adv.py batch clients/capture/batches/E10-batch-GAM-2b.toml`): the same Complete 4.0 `Heroes3.exe` under Wine, without the HD mod; hot seat, difficulty Easy, the starting bonus gold, Show Route on; read from the game's memory.

Map file: `E10-batch-GAM-2b.h3m`. Fill in the blanks below and keep this file; an agent records the results (`docs/experiments/README.md`).

**Stamp `c88f68b6`.** The map's description in the scenario list starts with "Stamp c88f68b6.": compare the two before you play. If they differ, the map is not this template's build: do not play it, ask for the map again.

**Difficulty: Easy.** Choose it in the scenario list before you start.

**Conditions: victory `mines`.** Check them in the scenario information before you start.

1. Copy `E10-batch-GAM-2b.h3m` into `D:\Heroes3\HoMM 3 Complete\Maps`.
2. Use the HD launcher with plain HD (HD+ off).
3. Start the map in hot seat: *New Game → Multiplayer → Hot Seat*, Red and Blue both human, difficulty **Easy**, both players' starting bonus Gold. Before you start it, compare the stamp at the start of the map's description with the stamp above, and the scenario information's victory with the conditions above.
4. Every message box is noted (its text's record or, played by hand, its words) and closed with its OK.
5. The records are the game's screens and memory (the capture harness, `clients/capture/batches/E10-batch-GAM-2b.toml`, E10 T11): a mine's or Lighthouse's record (game +0x4E38C, 0x40 bytes each: its owner), the scenario's end (0x6972B8, its result 0x699510), the message boxes' texts as the records they were written from.
6. Tiles are (column, row) from 0 at the top left. A step: click the target once (the path's marks show), then again (the hero goes).
7. Fill in this file (anything unexpected goes into the encounter's last line) and keep it in the repo.

## GAM-2-2 — The mines goal's objects: do the Lighthouses count (D-85) (GAM-2-2, D-85, GAM-VIC-013)

- Red hero **GAM-2-2** (Orrin, specialty skill Archery): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 10 Pikeman
- Blue hero **GAM-2-2b** (Valeska, specialty creature Archer): attack 1, defense 1, power 1, knowledge 1; no skills; no artifacts; no spells; army 5 Archer

1. Red's turn, day 1: note the three records' owners (the sawmill by its entrance (13, 16), the ore pit (19, 16), the Lighthouse (16, 14)) and whether the scenario ended.
2. GAM-2-2 at (16, 18) walks onto the sawmill's entrance (13, 16): its flag's box. Note the boxes, the three owners and whether the scenario ended.
3. GAM-2-2 walks onto the ore pit's entrance (19, 16): the same notes.
4. GAM-2-2 walks to the Lighthouse (16, 14) (it stops beside it): the same notes; if the scenario ended, the won screen and its result.

**Record**

- before: the three owners; ended?: sawmill: record 0; owner none; resource wood; abandoned 0; guards none; ore pit: record 1; owner none; resource ore; abandoned 0; guards none; Lighthouse: record 2; owner none; resource Lighthouse (100); abandoned 0; guards none; ended: no
- the sawmill flagged: the boxes; the three owners; ended?: boxes: message MINEEVNT:0; sawmill: record 0; owner red; resource wood; abandoned 0; guards none; ore pit: record 1; owner none; resource ore; abandoned 0; guards none; Lighthouse: record 2; owner none; resource Lighthouse (100); abandoned 0; guards none; ended: no; the walk: no
- the ore pit flagged (both mines Red's): the boxes; the three owners; ended? (its result, the screen): boxes: message MINEEVNT:2; sawmill: record 0; owner red; resource wood; abandoned 0; guards none; ore pit: record 1; owner red; resource ore; abandoned 0; guards none; Lighthouse: record 2; owner none; resource Lighthouse (100); abandoned 0; guards none; ended: no; the walk: no
- the Lighthouse flagged: the boxes; the three owners; ended? (its result, the screen): boxes: message ADVEVENT:69; message GENRLTXT:291; sawmill: record 0; owner red; resource wood; abandoned 0; guards none; ore pit: record 1; owner red; resource ore; abandoned 0; guards none; Lighthouse: record 2; owner red; resource Lighthouse (100); abandoned 0; guards none; ended: yes (result 1); the walk: result 1 (the display: <out>/ended.xwd)
- anything odd: the game's version; the difficulty: SoD; easy; 1 dialog(s) after the walk to [13, 16]; 1 dialog(s) after the walk to [19, 16]; 2 dialog(s) after the walk to [16, 14]
