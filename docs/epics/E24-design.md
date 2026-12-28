# E24 design notes

Working detail of E24: the code readings, formats and layouts of the adventure map client.
Decisions live in the epic file ([`E24-map-client.md`](E24-map-client.md)), done tasks in full in
[`E24-log.md`](E24-log.md). Addresses are `Heroes3.exe` (GOG Complete, SoD 4.0; `docs/exe/`),
each with a map entry; "the manager" is the adventure manager (pointer 0x699268, `structs.toml`
`adventure_manager`). Code readings are one source each (`docs/04-rules-and-sources.md` §2): every
point names VCMI 1.7.5's agreement or difference (§1.7), and the captures of T3b to T5 confirm.

## 1. The view's tiles and the moment (M1 T1a, 2026-10-23)

Path read: the manager's procedure (0x4087B0, its idle step at 0x408A88) draws the view with
0x40F3F0 from the view's top-left (manager +0xE4); the puzzle map's mode (0x6989F4, set by the
Obelisk's 0x41A7F0) and the covered mode (0x699538, §1.5) are clear in play. Not read: the network
branches at 0x40F40E and 0x40F426, the debug frame rate (+0x3C), the panels' redraw at the end.

### 1.1 The draw and its passes

`adventure_view_draw` (0x40F3F0; the top-left x, y, level, then two flags) first runs the tick
0x4ED490 (§1.6). Without its first flag and while 0x6989C0 is 0 it draws nothing (inferred: the
map not shown, set by the manager's construction and cleared around unseen moves, 0x480732).
Then **one pass after the other, each over the whole view**: rows j = −1 … 17 (outer), columns
i = −1 … 19 (inner), each call taking the tile (vx + i, vy + j) and its place (i, j):

| # | Pass | When | Draws |
|---|---|---|---|
| 1 | 0x412900 | always | terrain, the map's edge outside it (§1.3, §1.4) |
| 2 | 0x411B80 | not the puzzle | rivers |
| 3 | 0x411D60 | not the puzzle | roads |
| 4 | 0x412470 | not the puzzle | the flat objects (§2.2) |
| 5 | 0x411590 | always | the shadows: objects', then heroes' and boats' (§2.2) |
| 6 | 0x411F50 | a path shown (+0x4C), not the puzzle | the path arrows' shadows, `adag.def` (+0xB0) by the arrows of +0x48 (§2.2) |
| 7 | 0x410C00 | always | the bodies: objects by layer, heroes and boats among them (§2.2) |
| 8 | 0x4120B0 | a path shown, not the puzzle | the path's arrows (§2.2) |
| 9 | 0x47FC80 | manager +0x1EC (a hero moving; cleared when the current player has no selected hero) | the moving hero's frame step and sounds (§2.2; M2) |
| 10 | 0x412220 | not the puzzle | the unexplored tiles (§1.5) |
| 11 | 0x40F2F0 | always | the view's four corner gems |

So each layer lies over every lower layer of every tile: a road's lower half over the next row's
river, the shroud over the objects and the path, the gems over the shroud. **The corner gems**
(0x40F2F0): `agemul`, `agemur`, `agemll`, `agemlr` (+0xB4 … +0xC0), frame = the viewing
player (0x4CEA20, a colour 0–7), their 46 × 46 at (6, 6), (556, 6), (6, 508), (556, 508), through the plain
drawer (`def_draw_plain`, runs skipped, not mirrored): part of the view, not of the frame picture.

### 1.2 Where a tile goes

- Tile (vx + i, vy + j) is drawn at **(32 i, 8 + 32 j)** plus manager +0xF4, +0xF8, which the
  construction sets to 0 (0x406DF0). So the scroll moves the view by tiles (§3.4); **corrected by
  M2 T1b:** a walk's animation writes them, the map sliding by pixels under the walking hero
  (`hero_walk_animation` 0x480380, §3.5).
- Every pass clips each 32 × 32 tile to **x 8 … 599, y 8 … 551** (592 × 544): columns 0 and 18
  show 24 pixels each (x 8–31, 576–599), columns 1–17 whole, rows 0–16 whole; column −1 and 19,
  row 17 draw nothing, row −1 only a road's lower half. Its constants (8, 600, 544 and the 8 added
  to y; the loops' 19 and 17) are immediates in each pass: what an HD layout changes.
- The idle step shows the rectangle (0, 8) to (608, 552) (0x40F270, 0x408AF8), so the frame's
  8-pixel columns beside the view are shown with it.
- **E17's formula corrected:** E17 design §6.3 (from the harness's clicks) put tile (x, y) at
  (8 + 32 (x − vx), …); its left edge is at 32 (x − vx). The tile under the mouse (manager +0xE8,
  0x40DEB0) is (vx + mx div 32, vy + my div 32) of the mouse message's position (the procedure
  passes its +0x10, +0x14, 0x408A57): if those are screen coordinates, the bottom 8 pixel rows of
  each drawn tile report the tile below (open point for M3).

### 1.3 Terrain, rivers, roads

The tile record (`map_item`, 0x26 bytes, manager +0x5C's +0xD0) holds terrain +0x4 and its
picture +0x5, river +0x6 and picture +0x7, road +0x8 and picture +0x9, and in +0xC the mirror
bits (map_tiles_load). Each layer is group 0's frame number *picture* of a DEF the manager loads
once (0x406FD0) from a name table, drawn through 0x47BF50 into `draw_frame_raw` (encodings 0 and
2: raw pixels in the DEF's 16-bit palette +0x20, runs skipped):

| Layer | DEF (manager field, names' table) | Frame | Mirrors (+0xC) | Offset |
|---|---|---|---|---|
| terrain 0–9 | +0x60 + 4 t: `dirttl`, `sandtl`, `grastl`, `snowtl`, `swmptl`, `rougtl`, `subbtl`, `lavatl`, `watrtl`, `rocktl` (0x65F55C) | +0x5 | bit 0 left-right, 1 top-bottom | — |
| river 1–4 (0 none) | +0x88 + 4 r: `clrrvr`, `icyrvr`, `mudrvr`, `lavrvr` (0x65F588) | +0x7 | bits 2, 3 | — |
| road 1–3 (0 none) | +0x9C + 4 r: `dirtrd`, `gravrd`, `cobbrd` (0x65F59C) | +0x9 | bits 4, 5 | 16 pixels down |

- A road covers the lower half of its tile and the upper half of the one below; on the map's last
  row (y = side − 1) only its top 16 rows are drawn, so nothing reaches past the map. The pass
  takes the 16 rows off what the view's cut (§1.2) left (0x411ED3), so at the view's bottom row,
  where that cut already left 16, it draws nothing (MCL-Q2; T3b1 read it).
- Rivers and roads skip tiles outside the map; no pass checks a picture against the DEF's frame
  count (the viewer refuses such a map, *provisional*).
- A run in a terrain frame would leave what the buffer held. **None has one** (T2's gate on the
  user's files, §1.9): every terrain frame is encoding 0; the rivers' and roads' are encoding 2
  with runs of index 0 only (their transparent parts), so the raw drawer skips no shadow.

### 1.4 The map's edge

The terrain pass draws a tile outside the map (0x4B1330 false; the bounds 0x6783C8, 0x6783CC)
with `edg.def` (+0xAC), not mirrored: the corners 16 (−1, −1), 17 (W, −1), 18 (W, H), 19 (−1, H);
the edges top 20 + (x and 3), right 24 + (y and 3), bottom 28 + (x and 3), left 32 + (y and 3);
every tile further out ((x + 16) mod 4) + 4 ((y + 16) mod 4). The bottom edge tests x against the
height (0x412B4D), harmless while maps are square (MCL-Q1: the viewer tests the width, the user,
2026-10-23).

### 1.5 The unexplored tiles

The pass (0x412220) covers a tile of the map whose vision word (tile_vision_word) lacks the
viewer's bit (0x69CCBC = 1 << the viewing player 0x69120C, set as a human's turn starts, 0x4C7323);
an explored tile gets nothing (the original has no fog of war over explored tiles).

- **The mask** (0x40F8C0): a bit for each of the eight neighbours **not** explored: 1 north, 2 east,
  4 south, 8 west, 0x10 north-east, 0x20 south-east, 0x40 south-west, 0x80 north-west; neighbours
  outside the map count as unexplored (set from the tile's side of the map, never read).
- **v = 0** (the table 0x65F694 [mask], below; only mask 255 gives 0): `tshrc.def` (+0xC4) frame
  ((85 x xor 85 y) div 64) and 3 (the pass draws it whenever 0x40F8C0 returns 0, 0x41237F; M1 T6b,
  the reviewer: the viewer takes the table's 0 so too, not the mask 255).
- **Any other v:** v ≥ 100 means mirrored left-right and v − 100; v of 1 or 5 on an odd x takes
  v + 1, v of 3 on an odd y takes 4; `tshre.def` (+0xCC) frame v − 1 (34 frames used).
- **Drawn twice** (0x47BFF0): `draw_frame_raw` (the raw pixels in their colours), then 0x47E820
  over the runs of encoding 2's layout: codes 1 and 2 the border shadow ⌊c/4⌋ + ⌊c/2⌋, 3 and 4 the
  body shadow ⌊c/2⌋ per channel (E17 design §3.3's masks), the rest untouched; it mirrors both
  ways. A hidden tile beside an explored one so shows its terrain and objects through the piece.
- **Which hidden tiles get an edge piece** (the adventure lane's T8b1 question): every unexplored
  tile with an explored tile among its eight neighbours, exactly ADR-0016's fringe; every other
  unexplored tile gets the full piece. Only the viewer's own bit is tested (a team's bits are set
  together when tiles are revealed, E08).
- **The covered mode** (0x699538, set and cleared by 0x4CA5B0 and 0x4CA840 around a turn's start
  and after a battle; inferred: the hot seat's covered map, M5): the view draws from (0, 0) and
  every tile of the map, and below it, gets the full piece. Not read further.

The table, mask = 16 × row + column:

```
 11   7   8 129   9  10 128  33 108  29  30  32  28 133  34  22
 11   7   8 113   9  10 128 126 108  29  30 131  28 133  34 120
 11   7   8 129   9  10 112 127 108  29  30  32  28 133 125 121
 11   7   8 113   9  10 112 103 108  29  30 131  28 133 125 117
 11   7   8 129   9  10 128  33 108  29  30  32  12  27  25  21
 11   7   8 113   9  10 128 126 108  29  30 131  12  27  25 118
 11   7   8 129   9  10 112 127 108  29  30  32  12  27   1  19
 11   7   8 113   9  10 114 103 108  29  30 131  12  27   1 116
 11   7   8 129   9  10 128  33 108  13  30  31  28  26  34  20
 11   7   8 113   9  10 128 126 108  13  30   5  28  26  34  24
 11   7   8 129   9  10 112 127 108  13  30  31  28  26 125  18
 11   7   8 115   9  10 112 103 108  13  30   5  28  26 125 123
 11   7   8 129   9  10 128  33 108  13  30  31  12   3  25  17
 11   7   8 113   9  10 128 126 108  15  30   5  12   3  25  23
 11   7   8 129   9  10 112 127 108  13  30  31  14   3   1  16
 11   7   8 115   9  10 114 103 108  15  30   5  14   3   1   0
```

### 1.6 The moment

- **Terrain and rivers never change frame**; they animate by their palettes. The tick 0x4ED490
  (at the start and end of every view draw and from 69 other sites) runs once the clock
  (clock_ms, timeGetTime) reaches 0x6989B4: it sets that to now + 200 ms (110 while 0x698A18 is 1
  or 3, a battle's value, 0 on the map) and, while 0x67F574 is set (1 at start; the visits'
  dialogs clear and restore it), rotates by one step (`palette16_rotate` with −1: each entry takes
  its lower neighbour's colour, the first the last's) these ranges of the DEFs' 16-bit palettes:
  water 229–240 and 242–253, lava 246–254, the clear river 183–194 and 195–200, the mud river
  228–239, 183–188 and 240–245, the lava river 240–248; the icy river none. One tick rotates them
  all, so **one count k** (mod 36) gives every animated tile's colours: the ticks since the DEFs
  were loaded (whether a reload resets them: not read). A late tick is not caught up.
- **Objects:** the frame of an object's DEF group is (the object's phase + manager +0x100) mod the
  group's frames (0x410F3E, 0x4127B8); the phase, the 12-byte object record's +0xA, is
  random_between(0, 255) per object at load (0x504470, called per object by
  map_objects_place_all). +0x100 counts 180-ms steps: after each idle redraw (0x408B26) and in the
  redraw helpers (0x40F270 and eight sites like it), once the clock reaches frame_deadline 0x698998
  and +0x104 is clear, +0x100 grows by one and the deadline by max(180, the lateness). The draw
  comes first: after an idle step the screen shows +0x100 − 1. Which group a hero, boat or flag
  uses: T1b, T5.
- **What a still needs:** k (or the palettes read from memory), +0x100 at the last draw and every
  object's phase (memory): T3b settles how the harness gets them and whether its virtual clock
  drives clock_ms here.
- **The screen lags the palettes** (T3b2, the idle step 0x408A88 read and a capture): the view is
  redrawn only once the clock reaches frame_deadline (0x698998, every 180 ms), while the tick
  rotates the palettes whenever one of its 71 callers polls it after its time; between a tick and
  the next redraw (up to 180 ms) memory holds k and the screen shows k − 1 (a capture saw it:
  42 035 pixels of water differed by that step). The screen's water and lava change at the
  redraws, each showing the ticks before it (the redraw's own tick at its start included): M2's
  animation follows the redraws, not the ticks.
- **The rivers can trail the terrains by a step** (T6a, the inbox's half tick: about one still
  in seven found `lavatl` and `watrtl` one step ahead of the rivers for as long as it read). The
  manager loads the DEFs kind by kind (adventure_manager_start 0x406FD0: the terrains, then the
  rivers, the roads, …) with a step of the loading screen's progress bar between the kinds
  (load_progress_step 0x4ED2A0), which shows the bar through screen_show_rect 0x602BD0, and that
  runs the tick before and after. The map's load runs in real time, so when a tick falls due at
  the step after the terrains, it rotates their palettes alone (the rivers' fields are still
  empty, which the tick skips), and the rivers start one step behind for the whole game; within a
  kind there is no step, so all terrains share one k and all rivers one, k or k − 1. The screen
  draws each DEF with its own palette: water and lava at k, the rivers at k − 1. So a still has
  two steps, the terrains' and the rivers' (`h3_map_view::live::Moment`'s `cycles` and
  `river_cycles`); the harness reads each kind's k from memory (`h3map.py`'s `cycle_step`, which
  refuses any other difference) and `live.toml` gives both. The viewer's own clock keeps them
  together (`Moment::at`): the split is an accident of the original's load time (MCL-Q5, answered
  (a): in step, the comparisons alone take the two). The captures (T6a): three stills of 56 with
  the rivers behind (`rivers-lava`, `rivers-mud`; T6a's sandbox loaded faster than T4b's), each
  exact; drawn in step, the first differs in 3 655 pixels of its lava river.

### 1.7 VCMI 1.7.5 compared

| Point | VCMI (`client/mapView/MapRenderer.cpp` unless named) | |
|---|---|---|
| Passes | per tile: terrain, river, road, objects, path, overlay, fog (`MapRenderer::renderTile`); the original layer by layer over the view | same inside a tile; across tiles T1b |
| Place, clip | game area (7, 7) to (601, 553) (`config/widgets/adventureMap.json`), tiles placed from a pixel centre (`MapViewModel`) | differ: one pixel on each side, the original's fixed grid (§1.2) |
| Terrain, river, road | DEF by type, frame = picture, mirrors from bits 0–1, 2–3, 4–5 (its `verticalFlip` mirrors left-right); a road's halves 16 pixels down; none past the last row | agree |
| Edge | corners 16–19 and edges 20–35 as the original; further out \|x\| mod 4 + 4 (\|y\| mod 4) | differ for x or y of −3, −5, …: a view at the map's top-left corner |
| Which hidden tiles | full piece only when none of the eight neighbours is visible | agree |
| Full piece | frame ((997 x xor 1009 y) div 101) mod frames | differ |
| Edge piece | its table over visible bits (a corner counts visible beside a visible side) | same piece and mirror for 240 of 256 masks at even x and y; for the 12 masks of piece 12 frame 13 (not 11), for the 4 of piece 15 frame 12 (not 14); never the odd-x or odd-y variants (frames 1, 3, 5) |
| Shadows | black at alpha 64 for 1 and 2, 128 for 3 and 4 (`renderSDL/ScalableImage.cpp`) | same intent, other rounding (E17 design §3.3) |
| Palette cycles | the same ranges, the same direction (`config/terrains.json`, `config/rivers.json`; `ScalableImageParameters::shiftPalette`), a step every 180 ms of a continuous time (`MapRendererContext.cpp`) | differ: 200 ms, polled |
| Objects' frame | (time div 180 + the object's id) mod frames (`MapRendererContext.cpp`) | differ: a random phase, a counter that skips when late |

### 1.8 Open points

- ~~Terrain frames with runs (§1.3) and the DEFs' frame counts~~: closed by T2's gate (§1.9).
- The mouse's tile and the 8-pixel offset (§1.2): M3, with a capture hovering at y = 8 + 32 k + 28.
- Passes 4 to 9: read in T1b (§2). The puzzle and covered modes: later (M5 for the hot seat).
- ~~The minimap (0x412C40) takes a terrain's colour from its DEF's palette entry 22~~: entries 8 and 9
  (a 16-bit palette's colours start at +0x1C; M3 T3a, §4.4).
- What 0x6989C0 means and when the DEFs are reloaded (k's origin).

### 1.9 The frame and the gate's findings (M1 T2, 2026-10-23)

- **The frame picture** (adventure_full_update 0x417420, its first part read; called from 21
  sites): `AdvMap.pcx` (0x6603E0) loaded, entries 224–255 of its 16-bit palette given the viewing
  player's 32 colours (0x5FFE20, as a dialog picture's), drawn opaque from (0, 0) at its own size
  (0x44FDB0 with the last argument 0); then the panels (not read), the view (0x40F3F0 from the
  manager's +0xE4), the minimap (0x412C40), and the whole 800 × 600 shown when its first argument
  is set. The columns x 0–7 and 600–607, which the idle step shows with the view (§1.2), keep
  the frame's pixels: the passes' clip leaves them. VCMI 1.7.5 agrees: its frame is parts of the same
  picture in the player's colours (`config/widgets/adventureMap.json`, `imagesPlayerColored`).
- **The gate** (`h3-map-view gate`, T2) on the user's files: every name of the tables and the
  layout is found in the base archive searched first, `H3sprite.lod` (the DEFs) or
  `H3bitmap.lod` (`AdvMap.pcx`, 800 × 600, 8-bit; `PLAYERS.PAL`), and decodes. Group 0's frames: the terrains dirt 46, sand 24, grass,
  snow, swamp, rough, subterranean and lava 79, water 33, rock 48; each river 13, each road 17;
  `edg` 36, `tshrc` 4, `tshre` 34, each gem 8: exactly what the view draws (§1.4, §1.5, §1.1).
  The 159 shipped `.h3m` maps all read and give pictures up to dirt 45, sand 23, grass, snow,
  swamp and rough 78, subterranean 77, lava 76, water 32, rock 47, each river 12, each road 16:
  inside every DEF, so the viewer's refusal of a picture past its DEF's frames (§1.3) never
  meets a shipped map, and every code they use has its table entry. Encodings: terrains and `edg`,
  `tshrc` 0; rivers, roads and `tshre` 2 (`tshre`'s runs: index 0 and the shadow codes 1–4, as
  §1.5's second drawer reads them); the gems 1, runs of index 0 only.

### 1.10 The still (M1 T3b1 and T3b2, 2026-10-23)

- **The cut and the mirrors** (read at T3b1): a pass hands `def_draw_raw` a source rectangle of
  the tile's 32 × 32 picture as placed, (8 − x, …) when the tile starts left of the clip and so
  on (the roads' 0x411E67 to 0x411EC6; the others' the same, §1.2); `draw_frame_raw` turns it
  into the frame's own when mirrored (0x47DDD9: full width − x − w, and the height alike), so the
  rectangle cuts the picture as drawn. The viewer clips each piece on the screen to its tile's
  rectangle inside the view's clip (`h3_map_view::scene`), the same thing.
- **What `render` draws** (`h3-map-view render`): the frame's picture in the viewer's colours
  (§1.9), the passes 1, 2, 3, 10 and 11 (§1.1), each piece through the map's two drawers
  (`h3_map_view::draw`: `draw_frame_raw`'s literal pixels with runs skipped, mirrored both ways;
  0x47E820's runs 1–2 and 3–4 as shadows, the unexplored tiles' second time), the gems through
  the compositor's plain drawer with runs skipped. The palettes cycle by the moment's k, each
  step giving a range's entries their lower neighbour's colour (§1.6).
- **The canvases:** every frame of the twenty DEFs the passes draw (the terrains, rivers, roads,
  `edg`, `tshrc`, `tshre`) has a 32 × 32 canvas, the passes' source rectangle (a one-off read of
  the user's `H3sprite.lod` at T3b1).
- **The captures (T3b2):** the virtual clock (`xdd.dll`) drives the adventure map as it drives
  a battle: frozen, two dumps 1.5 s apart are the same, and a 400 ms step moves the hero's flag
  and the panels; the menus run in real time, so a capture's palette step k (mod 36) is read
  from the cycling DEFs' palettes in memory (each range its file's rotated up by k: one k fits
  all five DEFs) and the objects' frame steps from the manager's +0x100, never assumed; the
  harness steps the frozen clock to the later of the next tick and the next redraw, so the
  screen shows the palettes memory holds (§1.6, the lag). A
  minimap click reaches views past every edge ((−2, −2), (22, 21) on a 36-tile map) and the one
  whose bottom row is the map's last (MCL-Q2's case: reachable, the roads missing). Red's
  explored tiles are written into the vision words before the view is set (the harness,
  `clients/capture/README.md`, "The map's stills"); the unexplored pass reads only those bits.
  Every situation of the map's capture set (`clients/map/situations/`) matches the original pixel
  for pixel outside the panels: terrain of every kind with its transitions and mirrors, water
  and lava cycling, the four rivers, the three roads (the last row's at both views), the edge
  at both corners, the unexplored tiles' pieces.

## 2. The objects' draw order and shadows (M1 T1b, 2026-10-23; research item 9)

Path read: the placement of an object on its tiles (place_object_tiles 0x505B20, its layers
0x505060, the insertion 0x505230), passes 4 to 9 of §1.1, the hero and boat pieces (0x40FB30,
0x40FE30, 0x410760, 0x4102C0, 0x4109B0), the drawers' wrappers. Not read: the moving hero's own
pieces (0x47F860, 0x47FB40, pass 9) and the attacking monster's substitute (§2.2, both M2), the
puzzle's class filter; the owners' tables in T5b1 (§2.9). The frames that confirm it: T4a
(§2.6), T4b (§2.7), T5a (§2.8) and T5b1 (§2.9).

### 2.1 A tile's draw list

- Each map tile keeps a list (map_item +0xE) of 4-byte entries, first drawn first: the object's
  index (u16, map +0x14), its **cell** (byte 2: dy in the high nibble, dx in the low; the cell
  dx columns left of and dy rows above the object's anchor, its bottom-right corner) and its
  **layer** (byte 3).
- **Placement** (0x505B20; at load for every object in the map's order, map_objects_place_all
  0x4FD690, and for one placed in play): every cell of the template's width × height (+0x10,
  +0x11, from its picture's `.msk`, msk_load 0x514610) whose tile lies on the map gets an entry,
  column by column from the anchor leftwards, each bottom up, inserted by 0x505230 (then the
  tile's object is recomputed, 0x505610). Heroes (class 34), boats (8), the Grail (36), random
  heroes (70) and hero placeholders (214) get none; an event (26) only marks its entrance tiles
  (the tile's class and word). Cells off the map (left of or above it, or right of and below it
  when the anchor lies past the edge) have no entries: **those parts are never drawn**.
- **A cell's layer** (0x505060) comes from the template's passability (+0x1C, a set bit
  passable: the `.h3m`'s mask). A flat template (+0x40; inferred: the `.h3m` template's priority
  byte not 0, which the special grounds set) gives every cell layer 0. Otherwise, per column
  dx = 0 … w − 1, walking dy = 0 … h − 1 with L = 1 at the column's start:
  1. if dy > 0, the cell is blocked and the cell below it passable: L = 1;
  2. if dx > 0, the cell is passable and its right neighbour (dx − 1, dy) blocked: L = that
     neighbour's layer;
  3. the cell's layer is L, then L += 1.

  So a layer counts the rows from the column's base (the anchor row, or a blocked cell standing
  on a passable one) and a passable cell beside a blocked one takes the blocked cell's layer.
  Layers run 0 to 6 (never above dy + 1).
- **Insertion** (0x505230) keeps the list ordered by layer. The new entry N walks back from the
  end: past every entry of a higher layer; at an entry P of the same layer it compares the two
  objects' footprints (their rectangles' intersection, clipped to the map): if on any of those
  tiles P's layer (its entry there) is above N's (N's cell there), N goes under P and walks on;
  otherwise N stops right above P. It also stops above an entry of a lower layer, or at the
  list's start. So on a tile **the higher layer is on top; at equal layers the later-placed
  object is on top, unless the earlier one is higher on another tile they share.**
- **Removal** (remove_map_object 0x4AABB0; M1 T6b, the reviewer's R1-1): an object taken off the
  map loses its entry on each tile of its footprint, the later entries moving down a place in
  their order (0x4AACE2 to 0x4AAD03). The lists of a game played from its start are therefore
  those of every object placed, the fallen ones' entries taken out, which can differ from lists
  built without them (an object between two others decided their order): `DrawLists::build`
  builds them so. What a loaded saved game's lists hold (the objects gone before the save) is not
  read (M4).
- **The tile's object** (0x505610: the step, the visit, the pathfinder; E08 survey §2.5) is the
  topmost visitable entry of that order: at equal layers the later object in the map, as the
  engine takes it, but an object whose layer on that tile is higher wins whatever the map's order
  (the adventure lane's T14a point; its inbox, 2026-10-23).

### 2.2 How the passes draw them

Each object pass walks the view's tiles (§1.1), skips tiles off the map, and draws an entry as
**one 32 × 32 piece**: the frame (phase + manager +0x100) mod the frames of group 0 (§1.6) of the
template's DEF (map +0x24 by template), its square at (32 (w − 1 − dx), 32 (h − 1 − dy)), at the
tile's place (§1.2), clipped to the view. An object is drawn piece by piece; two objects may
stack differently on different tiles.

- **Pass 4** (0x412470): flat templates only, every cell (no mask), in list order, through the
  flagged drawer (draw_frame_flagged 0x47D0A0: raw pixels, runs of 5 in a colour when one is
  given, every other run skipped): the owner's colour (below) for classes 17, 20, 33, 42, 53, 77,
  87, 98 (0x47BE10), none for every other class (0x47BDC0 passes 0: its flag pixels are skipped).
- **Pass 5, the shadows** (0x411590): every entry, in list order, whose template is not flat and
  whose shadow mask (+0x24; H3API: the `.msk`'s shadow mask) has the cell, through 0x47BE60 into
  draw_frame_shadow_pass 0x47D930 (runs of 1 the border shadow, of 4 the body shadow; E17 design
  §3.3); then the moving hero's shadow (below); then the heroes' and boats' shadows over the tile
  (§2.3) in slots k = 0 … 5, at each k the hero's before the boat's (0x4102C0, 0x4109B0, through
  0x47C0D0 into the same drawer).
- **Pass 6** (0x411F50, a path shown): the arrows' shadows: `adag.def` frame a − 1 (a the tile's
  arrow, manager +0x48) through 0x47BFA0 into draw_frame_run_shadows 0x47E820.
- **Pass 7, the bodies** (0x410C00): for L = 0 … 6, every entry of layer L in list order whose
  template is not flat and whose colour mask (+0x14; H3API: the `.msk`'s colour mask) has the cell, through the
  flagged drawer, the owner's colour for the eight classes, none otherwise. **After L = 1** the
  heroes and boats standing on the tile's row (k = 0, 1, 2), **after L = 2** those standing on the
  row below (k = 3, 4, 5), at each k the hero before the boat (0x40FE30, 0x410760, through
  0x47C080 into the flagged drawer). A tile with an empty list draws its heroes and boats
  k = 0 … 5.
- **Pass 8** (0x4120B0): the arrows: `adag.def` frame a − 1, raw pixels (def_draw_raw 0x47BF50).
- **Pass 9** (0x47FC80): steps the moving hero's frame (manager +0x200) and plays its sounds.
- **The owner** (0x40FD20, of the entrance tile 0x4FEC30 gives): the dwelling's, garrison's,
  lighthouse's, mine's, shipyard's or town's owner from its table or word (a hero standing there:
  the object under the hero), −1 none; the colour is game_palette16's entry 64 + owner (63 for
  none; the palette's colours start at +0x1C, the code reads +0x9C + 2 × owner). The colours,
  the classes and the entrance: §2.9.
- **Substitutes, never in a still** (M2): the object whose index is manager +0x218 (a monster
  attacking a hero: monster_attacks_guarded 0x4A79D2, visit_object 0x4A97B9) is drawn in passes 5
  and 7 from the DEF at manager +0xE0, frame +0x220 + 2 × +0x21C. While a hero moves (manager
  +0x1EC, set by hero_move_step 0x480922) 0x47FB40 (pass 5) and 0x47F860 (pass 7) draw it at the
  view's places i = 8 … 10, its upper row at j = 7 after L = 2 and its lower at j = 8 after L = 1
  (group +0x1FC, frame +0x200): the view keeps the moving hero at its centre.

So every tile of the view is composed as: flat objects, **every shadow** (objects', the moving
hero's, heroes', boats', the path's), the bodies by layer with the heroes and boats between layers
1 and 2 and between 2 and 3, the path's arrows, the shroud (§1.5), the gems. **No shadow ever lies
on a body**, and every shadow lies on the flat objects.

### 2.3 Heroes and boats

- They have no entries. For a tile (x, y) the passes look at the six tiles x − 1 … x + 1,
  y … y + 1 for one whose class (+0x1E) is the hero's (34) or the boat's (8), with an entrance
  there and a word other than −1 (0x40FB30; nothing in the puzzle): slot k = 3 dy + dx + 1. The
  96 × 64 frame covers its tile's column ± 1 and its row and the one above; the piece is the
  frame's square at (32 (2 − k mod 3), 32 (1 − k div 3)).
- **So a hero is an object two rows tall with layers 1 and 2**, drawn after the objects of its
  layer: on its row over every layer-1 piece and under every piece of layer 2 or more, on the row
  above over layers 1 and 2. Among heroes and boats the right one is over the left one, the lower
  over the upper.
- **A hero on land** (0x40FE30, by the tile's word): its flag `af00` … `af07` (manager +0x16C by
  owner +0x22), then the hero `ah00_` … `ah17_` (+0x10C by class +0x30; names 0x65F5F0,
  0x65F5A8); group from 0x4D9110 (its facing, §2.8), frame manager +0x100 mod group 0's frames
  (no phase), mirrored when its facing (+0x47) is above 4.
- **A hero in a boat** (status bit 18): the waves `abm01_` … `abm03_` (manager +0x160 by the
  boat's type; names 0x65F67C) unless the hero's tile has map_item +0xD bit 0x02 (the coast,
  water beside land), then the boat's flag `abf0Nx` (+0x18C, type × 8 + the boat's colour; names
  0x65F610), then the boat `ab01_` … `ab03_` (+0x154; names 0x65F670); no hero picture. The boat
  comes from 0x4CE900 (inferred: the hero's boat), its type +0x1A, its colour +0x1C.
- **A boat without a hero** (0x410760, by the tile's word): the waves (but on the coast), then the
  boat, group from 0x4D9160; its template's DEF (`avxboat0` …) is never drawn on the map.
- 0x4102C0 and 0x4109B0 draw the same pictures in the same order through the shadow drawer.

### 2.4 VCMI 1.7.5 compared

VCMI orders a tile's objects by one comparator (`CMap::compareObjectBlitOrder`,
`lib/mapping/CMap.cpp`: the print priority, the `.h3m`'s byte × 100, below everything; then the
object with more blocked tiles directly under the other's blocked tiles on top; then the lower
anchor row on top; then heroes on top; then the id), inserted per tile
(`client/mapView/MapRendererContextState.cpp`) on every tile of the `.msk` rectangle in the map
(`ObjectTemplate::readMap`: every cell visible; `readMsk` gives only the size). Per tile it draws
terrain, river, road, then each object whole (its shadow with its body, then its flag, then its
overlay; `MapRendererObjects::renderObject`), then the path, then the fog
(`MapRenderer::renderTile`).

| Point | Original | VCMI |
|---|---|---|
| Pieces | 32 × 32 per tile, the cell's square of the frame, nothing off the map | same |
| Flat objects | layer 0, pass 4, under every shadow, without shadow or mask | print priority ≠ 0 first in the tile, with their shadow |
| D1. Shadows | all before any body (pass 5) | each with its object's body, in the tile's order |
| D2. Two objects | per tile, by their cells' layers: may stack differently on different tiles | one order for the pair on every tile |
| D3. Equal layers | the later placed on top, unless the earlier is higher on a shared tile | blocked-tile counts, anchor row, heroes, id |
| D4. Heroes and objects | a two-row object of layers 1 and 2 (§2.3) | by the comparator: above objects of its anchor row, below those anchored lower |
| D5. Heroes among themselves | right over left, lower over upper | by the comparator: lower over upper, then the id |
| D6. A hero's flag | under the hero | over it |
| D7. Boats | waves (not on the coast), flag, boat; an empty boat waves and boat | boat, flag, waves; flag and waves only with a hero aboard |
| D8. The `.msk` masks | a body only in cells of the colour mask, a shadow only in cells of the shadow mask | every cell of the rectangle |
| D9. The path | the arrows' shadows under the bodies (pass 6), the arrows over them (pass 8) | the arrow whole over the tile's objects |
| D10. Flag pixels | coloured for eight classes, skipped for the rest | coloured for any owner, neutral too |
| D11. A random object | a copy of its random template: its masks, layers and place kept, the drawn DEF's frames; an artifact's DEF by its id, one off from 128 (§2.7, MCL-Q3) | the new type's own template for the terrain, placed again (`CGObjectInstance::setType`) |

The user's note (neither their engine nor VCMI got the order right) is D1 to D5: VCMI's
comparator approximates the layers with its blocked-tile rule (the layers' rule 1) but keeps one
order per pair and draws shadows with bodies.

### 2.5 T4's situations and open points

Each a map of the writer (T3a: objects of any template) or a shipped map's view:

1. **D1:** an object with shadow pixels in a cell where another object drawn before it in VCMI's
   order has body pixels (a tree beside a resource pile on its left, the pile earlier in the
   map): the original keeps the pile's body clear.
2. **D2:** object A with a passable cell under a blocked one in a column (layers 1, 2, then 1)
   and object B anchored one row higher with its blocked base on A's fringe row: A over B on the
   fringe row, B over A on the row above.
3. **D3:** two objects anchored on one row and overlapping in a column where the later one has a
   blocked cell on a passable one (layer 1 on the upper row, rule 1) and the earlier one two
   passable cells (layer 2 there): the earlier stays on top on every shared tile; VCMI (no
   blocked tile under the other's, so the id) puts the later on top.
4. **D4:** a hero beside (left or right of) a blocked cell standing on a passable one of an object
   anchored one row lower (the cell's layer 1): the hero over that cell; VCMI under.
5. **D5:** two heroes on neighbouring tiles of one row, the left one later in the map.
6. **D6, D7:** heroes at rest (T5's situations), an empty boat and a hero in a boat, each in open
   water and on a coast tile.
7. **D8:** a template whose DEF has body or shadow pixels in a cell its `.msk` leaves clear, if any
   (T4's gate lists them by checking every object DEF against its `.msk`).
8. **D9:** a path arrow on a tile under an object's upper part.
9. Flat objects (Cursed Ground, Magic Plains, …) under another object's shadow; objects cut by
   the map's left and top edges and anchored past its right and bottom edges.

Open points: none. Settled by T5b2 (§2.10): point 8 (D9) in `path-objects`. Settled by T5b1
(§2.9): 0x4FEC30 is the entrance; the flag pixels outside the eight classes are in pictures the
map never draws (D10). Settled by T5a
(§2.8): the coast test for the waves; points 4, 5 and 6 in its captures; point 8 (D9) moved to
T5b with the path. Settled by T4a (§2.6): +0x40 as the priority byte, +0x14 and +0x24 as the
`.msk`'s masks; points 1 to 3 and 9 are in the copies of §2.6, so their own maps were not built;
points 4, 5, 6 and 8 moved to T5 with the heroes and the path, point 7 to T4b. Settled by T4b
(§2.7): point 7 (D8) finds nothing in the shipped files, the gate checks it.

### 2.6 The objects' frames (M1 T4a, 2026-10-23)

- **The `.msk`** (msk_load 0x514610 read further): two bytes, the width and height in tiles, then
  two masks of 6 bytes; bit i of a file mask (byte i div 8, bit i mod 8) becomes bit i of a 48-bit
  set (0x51486F to 0x5148AF), so a cell (dx, dy) is bit 7 − dx of byte 5 − dy, as in the `.h3m`'s
  masks; the first mask goes to the record's +8, the second to +0x10, and on to the template's
  colour (+0x14) and shadow (+0x24) masks. A survey of the user's sprite archives (every DEF
  with a `.msk`, 1 659, group 0's frames) agrees: every body pixel (literal or a flag's run of 5)
  lies in a cell of the first mask and every shadow run (1 or 4) in one of the second, while the
  masks swapped miss 800 and 604 DEFs; the one exception is `radar.def` (encoding 1, a 148 × 132
  canvas for a 3 × 3 mask), which is no map object. So D8 finds nothing in the shipped files
  (T4b's gate check keeps it so). Every object DEF is encoding 3 and its first group is id 0
  (the passes take the first group's frame count, 0x410EA1). A DEF without a `.msk` takes
  `default.msk` (1 × 1, in `H3sprite.lod`).
- **The insertion and the layers read again** (0x505230, 0x505060): as §2.1 says. At equal
  layers N's layer on each tile of the footprints' intersection comes from 0x505060 and P's from
  its entry on that tile; the intersection is clipped to the map (0x505348 to 0x505384), so cells
  off the map never decide. `h3_map_view::objects` follows it.
- **Flat templates:** the `.h3m`'s priority byte (`Objects.txt`'s last column) is 1 for the
  special grounds and for many swamp and other ground decorations (`AVLswp10` … `AVLswp70`);
  their pieces are drawn in pass 4 under every shadow, confirmed by `objects-flat` (47 flat
  objects) and `objects-witch`.
- **The moment:** a frame is (phase + the frame step the draw saw) mod the first group's frames;
  the harness reads the step after the redraw and subtracts one (§1.6), and every object's
  anchor and phase from the 12-byte records (map +0x14 to +0x18, the map's order: the anchors
  equal the `.h3m`'s, the two heroes included). One step more changes 620 pixels of
  `objects-mandate`.
- **The captures** (`clients/map/situations/`, `h3map.py`): four copies of shipped maps' dense
  corners with their objects (`objects-mandate`, `-witch`, `-flat`, `-myth`: 116 to 161 objects
  each) and objects cut by the map's four edges (`objects-edge-top-left`, `-bottom-right`: an
  8 × 6 flat ground, a volcano, a mountain, a windmill) are exact outside the panels. Counted
  from the draw lists in the views: a later entry's shadow cell over an earlier entry's body
  cell (D1) on 2 679 tile pairs, 17 pairs of objects stacked both ways on different tiles (D2),
  406 entries kept under an earlier object of the same layer (D3), 207 flat pieces under a
  shadow: the cases where VCMI's order can draw otherwise (cells, not pixels: a cell pair need
  not overlap in pixels), all drawn as the original draws them.

### 2.7 Random objects and shipped maps' views (M1 T4b, 2026-10-23; research item 9 closed)

- **When the original draws them** (resolve_random_objects 0x4C9DD0, from the new game's setup
  0x4BFE70): after the map's load has placed every object on its tiles (map_objects_place_all
  0x4FD690) and given it its phase (0x504470). Per tile with an entrance (level, row, column) a
  random artifact (65–69) becomes an artifact of its level (random_artifact_of_level 0x4C94D0), a
  random monster (71–75, 162–164) a monster of its levels (0x4C92C0), a random resource (76) a
  pile (79) of a random resource; the tile's class and subclass are set, then
  object_template_redraw 0x4C9990 gives the object its picture. The towns' setup does the same for
  a random town and the towns' pictures by their buildings (0x4CAA70; T5).
- **The picture** (0x4C9990): the object's template is **copied** onto the end of the map's
  templates and the copy's DEF name, class (+0x38) and subclass (+0x3C) replaced: an artifact
  `ava%04d.def` of its id (0x677974), a monster the DEF of the last template of class 54 with its
  creature (0x505EA0, the game's per-class lists), a pile `avtwood0` … `avtgold0` by resource
  (0x677958). The DEF is loaded onto the map's DEF list (+0x20) and the object's record points at
  the copy; its draw entries stay as placed. So **a random object keeps its random template's
  size, colour and shadow masks, passability (its layers) and priority, and is drawn with the new
  DEF's frames** (its phase as before). `h3_map_view::objects::shape` follows it.
- **What it changes on screen:** the random monsters' and resources' templates have the same
  masks as every monster and pile (the gate compares them), so nothing; a random artifact's
  (2 × 1, the body in the anchor's cell) cuts the Crown of Dragontooth (44: 2 body pixels) and the
  combination artifacts' pictures (`AVA0130` … `AVA0141`: 10 to 584 body pixels), which random
  relics can be (relics, not among the three disabled ids of 0x63B98C; 104 of the 160 shipped
  maps allow them). And `ava%04d` is one off from 128 on: the editor's templates (`Objects.txt`)
  name `AVA0129` for 128 (Armageddon's Blade), `AVA0130` for 129 and so on, `AVA0128` (a box) for
  none, so a random relic that became Angelic Alliance shows Armageddon's Blade. **MCL-Q3**
  (answered: the client draws the artifact's own picture and masks, the game's last template of
  its class and subclass, `Drawn::own`; `--bugs original` the copy, for the comparisons).
- **The gate** (`h3-map-view gate`): every template DEF of `Objects.txt` and of the shipped maps
  (1 333) has a shape and no body or shadow pixel outside its `.msk`'s masks (D8: none); and the
  pictures a random object can become, drawn with a random template's masks, listed with the
  pixels they lose (the artifacts above).
- **The harness** (`h3map.py`, `h3mem.Mem.map_templates`): a situation names a shipped map whole
  (`map`); the original loads it as a single scenario with the scenario list's setup (its first
  human player), its first day's messages closed by their OK (`adventure`, not `adventure_map`:
  that screen's probes hold the level button greyed, as a map without an underground shows it);
  the human player's explored bits written; `live.toml` gains the viewer and every object's
  template in memory (its DEF, class and subclass), which `render --live` compares with the map's:
  a differing one is what a random object became. The random dwellings (216–218) are resolved
  apart, when the map loads (T5b1, §2.9): in one start of four Tale of two lands' had moved a
  tile from the map's anchor (as an Angel Portal; at a Hydra Pond it had not).
- **The captures** (`clients/map/situations/shipped-*`): five views of four shipped maps (72, 108
  and 144 tiles) without heroes, boats or owned objects near them, one underground, with 3 to 6
  random artifacts, 4 to 9 random monsters and 2 to 8 random resources each among 110 to 217
  objects: exact outside the panels on their first runs, the whole set of 22 again after. With
  §2.6's copies this closes research item 9: the draw order (§2.1, §2.2), the shadows (pass 5,
  §2.2) and the random objects, read and confirmed by frames. Heroes and boats among the layers
  and the path's arrows: T5.

### 2.8 Heroes and boats (M1 T5a, 2026-10-23)

- **Their pictures** (view_hero_piece 0x40FE30, view_boat_piece 0x410760, their shadows 0x4102C0
  and 0x4109B0; §2.3): every picture in the group of the hero's facing (a hero in a boat: its
  waves, flag and boat too) or of an empty boat's: hero_map_group 0x4D9110 and boat_map_group
  0x4D9160 share one table, facing 0 (up) group 0, 1 and 7 group 1, 2 and 6 group 2, 3 and 5
  group 3, 4 (down) group 4, above 7 group 2; mirrored above 4. The frame is manager +0x100
  modulo group 0's frames of each DEF (no phase): the heroes `ah00_` … `ah17_`, the boats `ab01_`
  … and their waves `abm01_` … hold one frame in each standing group (ids 0–4; 5–9 are their
  moving groups, eight frames each), the flags `af00` … `af07` and `abf01l` … eight, so at rest a
  hero stands still and its flag waves with the objects' frame step. All through 0x47C080 with no
  colour: the pictures' flag runs are skipped; each colour has flag DEFs of its own (by owner
  0x65F5F0, a boat's by type × 8 + colour 0x65F610, its letters l g r d b p w k).
- **The coast** (map_item +0xD bit 0x02, map_tiles_load 0x4FE220): water of a shore picture
  (below 20) or land with the map file's coast bit, at the hero's or boat's own record's tile; no
  waves there (`TileArt::coast`).
- **Who is drawn:** a tile of class 34 or 8 with the entrance bit and a word (§2.3) names the
  hero among the 156 by type or the boat; a hero needs an owner 0–7 (but its boat's body in pass
  7, whose shadow pass checks the owner for both: 0x410325; no still has one). The hero record's
  class +0x30, facing +0x47, status +0x105 bit 18 (in a boat) and id +0x1A; its boat from
  hero_boat 0x4CE900 among the game's boats (a vector at game +0x4E3BC, 0x28 bytes: the tile, in
  use +0x18, type +0x1A, facing +0x1B, colour +0x1C, hero +0x20, aboard +0x24; `structs.toml`).
- **A new game** (observed in every capture): every hero faces right (2; hero_reset 0x4D8720
  writes 2 at 0x4D883C) and every boat; a map's boat has colour −1 and the type of its template's
  subclass. A hero the map places on water gets no boat: it stands on the water on horseback
  (`Live::at_start` keeps such a hero on land, as drawn). Boarding (hero_boards_boat 0x4A1010)
  takes the day's points without the Admiral's Hat, so a still's hero in a boat lies where the
  boat lay, beside land; the boat takes the hero's owner as its colour. At a human player's turn
  start the original lifts its selected hero off its tile (no class 34 there, adventure manager
  +0x1EC set: §2.2's moving hero) until the view moves (observed, not read: M2's).
- **The viewer** (`h3_map_view::scene`): the heroes and boats by tile from the live part; pass 5
  draws the six slots after the objects' shadows, pass 7 slots 0–2 after layer 1 and 3–5 after
  layer 2, each hero's or boat's pictures in the original's order, the frame's square on the tile
  (`Draw::Piece`'s group), clipped; tiles off the map get none. The tables' `[map.heroes]`
  (`clients/map/assets/base.toml`): the DEFs by class, colour, type, type and colour, and the
  facings' groups; the gate checks each DEF's five groups against group 0's frames (all hold
  them).
- **The harness** (`h3map.py`, `h3mem`): a situation's heroes of any colour (a class's hero
  types in order), Red's walks by play (`h3adv.walk`: a hero boards a boat by walking onto it),
  the facings written into the records after the view moved (`write_facing`, the heroes found
  by their records, `hero_on`: a still's staging, as the explored bits), the heroes and boats the
  view draws into `live.toml` (`map_heroes`), which `render --live` draws.
- **The captures:** `heroes-classes-0` to `-2` (the 18 classes × 8 facings, 48 heroes each, every
  colour's flag in each facing over the three: D6); `heroes-objects` (on The Mandate of Heaven's
  objects' passable cells, found in the original's draw lists: two beside a blocked cell on a
  layer-1 cell of an object anchored a row lower, D4; others on layer-2 and layer-3 cells; two
  side by side, the left one later in the map, and two one above the other, D5); `boats`
  (Deluge's lake: empty boats of the three types in open water and on the coast, turned; three of
  Red's heroes boarded, one on the coast and two on tiles given an open picture, D7): each exact
  on its first run.
- **Not captured:** the boats' flags of other colours than Red's (a computer player's hero would
  have to board; the gate checks their names and groups); a moving hero (M2).

### 2.9 The owners' colours, the towns' pictures, the random dwellings (M1 T5b1, 2026-10-24)

- **Which bodies take a colour** (passes 4 and 7: the jump tables at 0x41153C and in 0x412470, on
  the drawn template's class +0x38): the dwellings 17 and 20, a garrison 33, a lighthouse 42, a
  mine 53, the towns 77 and 98, a shipyard 87 draw their flag pixels (a frame's runs of index 5)
  through def_draw_flagged 0x47BE10 in their owner's colour; every other body through 0x47BDC0
  with colour 0, which the flagged drawer takes as none (its runs of 5 skipped). The map's classes
  are loaded as the game's (object_class_values 0x63A6E4 into the template's +0x38, 0x503BA3):
  the vertical garrison 219 as 33 and the AB mine 220 as 53 (and decorations 165–205, 221, 223,
  230 as others), so both are owned classes (the tables list them). The gate lists the object
  pictures with flag pixels by class: outside these, only `default.def`, a hero template's
  (`ah05_e`; heroes are drawn from their own DEFs, §2.8) and the random dwellings' (never drawn:
  resolved at the load, below), so no drawn object loses its colours (D10).
- **The owner** (tile_object_owner 0x40FD20) of the object on the entrance tile:
  object_entrance_tile 0x4FEC30 walks the template's cells, rows from the anchor's upwards within
  its height (+0x11), each from the anchor's column leftwards within its width (+0x10), and gives
  the first visitable one (+0x2C) on the map. Without one on the map the passes take tile (0, 0) of the
  surface's owner (0x410FC8, 0x4126B9): **MCL-Q4** (answered: none of the shipped maps has such
  an owned object, the gate counts them; the client takes the object's own owner, `--bugs
  original` the tile's). The tile's class and word name the record: the dwellings' (game +0x4E39C, 0x5C bytes,
  owner +0x57), the garrisons' (+0x4E3AC, 0x40 bytes, +0x0), the mines' and lighthouses'
  (+0x4E38C, 0x40 bytes, +0x0), the towns' (+0x21614, 0x168 bytes, +0x1), a shipyard's the
  word's low byte; a hero on the tile stands for the object under it (the hero record's +0xC,
  +0x14).
- **The colour**: game_palette16's entry 64 + the owner, 63 without one (`game.pal`: grey 63, then
  Red, Blue, Tan, Green, Orange, Purple, Teal, Pink; startup's 0x4EE430 converts it to 5-6-5), so
  a neutral object's flags are grey.
- **A town's picture** (object_template_redraw 0x4C9990, its town branch 0x4C9ADE): a Capitol
  (13) gives the faction's picture of 0x677A54 (`AVCcasz0` …), else a Fort, Citadel or Castle (7,
  8, 9) that of 0x677A30 (`AVCcasx0` …, the editor's), else that of 0x677A0C (`AVCcast0` …).
  setup_towns 0x4CAA70 redraws every town so at a new game, after its buildings (0x5C08C0): the
  standard set has a Fort when the map gives one (0x5C0C0F); the chosen buildings are the map's
  bits through 0x6888C0 (bits 2–5: Capitol, Fort, Citadel, Castle for every faction). A random
  town (77) first becomes a town of its faction (98). The copy keeps the template's masks (§2.7);
  the gate draws every faction's three pictures with each town template's masks and finds none
  that loses a pixel. `Live::at_start` gives each town its picture so (`[map.towns]`), and
  `render --live` refuses a town the original drew otherwise.
- **The random dwellings** (random_dwellings_resolve 0x502B60, from map_objects_place_all before
  the objects are placed on their tiles): each gets a faction (its linked town's, else one of its
  faction bits, 0x5132D0) and a level between its body's two, so a creature (0x6747B4); a Stone
  Golem makes the Golem Factory (20, 1), any other the last dwelling of class 17 that 0x63D570
  lists for it; 0x505F20 gives the object that class's last template of the subclass (appended
  to the map's templates). Its anchor's x then grows by the new template's bottom-row cells, from
  the anchor leftwards, that are passable and not visitable (of the class 17 and 20 templates only
  the Angel Portal's moves, by one); its dwelling record takes the body's owner. So its entries
  are the new template's at the new anchor; `render --live` takes the template (`Objects.txt`'s
  last with the original's DEF, class and subclass) and the anchor from memory.
- **The viewer**: the tables' `[map.owners]` (the palette, the neutral entry, the classes) and
  `[map.towns]` (the three lists by faction); `Draw::Piece`'s `flag` (an entry of the scene's
  `flags` palette) for the owned classes' flat and body pieces, the compose's flagged drawer in its
  colour; `objects::entrance`, `objects::flag_owner`; the live part's owners from the map at the
  start, from memory in the comparisons (`Mem.map_owners`, by the original's walk and records).
  `objects::entrance` walks all 8 × 6 cells where the original stays within the `.msk`'s width
  and height: the same while no template has a visitable cell outside it, which the gate checks
  (none of the 2 622 of `Objects.txt` and the shipped maps; M1 T6b, the reviewer's R1-5).
  `--bugs original`'s owner for MCL-Q4 takes the last object whose entrance is tile (0, 0), where
  the original takes that tile's object (the topmost visitable entry of its list, 0x505610, a hero
  there standing for the one under it): *provisional*, compared nowhere, since no shipped map has
  the case (the review list).
- **The captures:** `owners-objects` (the seven mines and an abandoned one, a dwelling, the Golem
  Factory and the Elemental Conflux, the garrisons, both vertical ones, a lighthouse, a shipyard:
  every colour and neutral), `owners-random-dwellings` (random dwellings of any kind, of level 7
  and of Castle: the Angel Portal's moved anchor in about one run of two, seen exact),
  `towns-0` to `-2` (the nine factions' villages, forts, citadels and castles, capitols, every
  colour and neutral), `towns-random`, and the shipped maps `shipped-hoard` and
  `shipped-too-many-monsters` (owned towns, neutral mines and dwellings, heroes): each exact on
  its first run, the whole set (35) again.

### 2.10 The path's arrows and the explored tiles (M1 T5b2, 2026-10-24)

- **The arrows** (view_path_shadows_pass 0x411F50, view_path_arrows_pass 0x4120B0, read): while
  the manager's +0x4C is set, each pass takes the tile's u16 from the array at manager +0x48, at
  (level × height + y) × width + x (every level, `structs.toml`), skips 0 and draws `adag.def`
  (+0xB0) frame a − 1 of group 0 at the tile's place, clipped to the tile inside the view's clip
  as every tile pass (§1.2): pass 6 through def_draw_run_shadows 0x47BFA0 into 0x47E820 (the
  frame's runs 1–2 as the border shadow and 3–4 as the body shadow, its pixels not drawn), pass 8
  through def_draw_raw 0x47BF50 (its pixels, the runs skipped). `adag.def` holds 50 frames of a
  32 × 32 canvas in encoding 2 (`PackedRows`, the shroud's layout): 1–25 green (a move today),
  26–50 the same arrows red (`h3mem.GREEN_FRAMES`, observed); arrow 26 (frame 25) the red cross
  at a path's end (both captures), frame 0 its green twin by its size. So an arrow's shadow lies under every body and over every other shadow, and the
  arrow over every body, under the shroud (§2.2). How a path's arrows are chosen from its steps
  and the hero's points is not read: M2's (the hero's walk), the engine's path from M4; in M1
  the live part takes them from memory.
- **The explored tiles** (§1.5): the unexplored pass reads only the viewer's bit of each tile's
  vision word; a new game sets it around the human player's heroes and towns (the reveal is the
  engine's, ADR-0016). The live part takes every level's bits from memory (`Mem.explored_rows`);
  `Live::at_start` keeps every tile explored.
- **The viewer**: the tables' `[map] path` (the gate checks its 50 frames); `Live::path`, one
  `Arrow` (tile, arrow) per tile; `Pass::PathShadow` (pass 6, the compose's `draw::shadows`
  alone) and `Pass::Path` (pass 8, `draw::raw`), each over the whole view between the shadows and
  the bodies and between the bodies and the shroud; an arrow 0, off the map or on another level
  is not drawn.
- **The harness** (`h3map.py`, `h3mem`): a situation's Red hero with a `path` is selected (the
  hero list centres the view on it), the view set again, the path's tile clicked once (as
  `h3adv.walk`'s first click) and its arrow there awaited; `explored = "start"` (a shipped map)
  leaves the new game's explored bits as they are; a boat's `colour` is written into the record
  of the boat its hero boarded (+0x1C, a still's staging as the facings, §2.8). `live.toml`
  gains `explored` (a row string of `0` and `1` per row of each level) and `path` (`[x, y,
  level, arrow]` while +0x4C is set, `Mem.path_arrows`).
- **The captures:** `path-objects` (objects-mandate's copy, a Red hero's path along a row the
  decorations' upper parts cover, D9: the arrows over their bodies, their shadows under them, the
  last arrow over the hero; green and red), `path-edge` (a path from a hero right of the view,
  cut by the view's right and left columns), `start-dwarven-tunnels` and `start-hoard` (shipped
  maps as a new game starts them, the shroud's edges around the explored circles, one reaching
  the map's right column beside the edge), `boats-colours` (seven boarded boats of the three
  types, Blue to Pink): each exact on its first run, the whole set (40) again.

## 3. The map moving (M2, from T1a1, 2026-10-26)

### 3.1 The idle loop in time order (M2 T1a1)

Path read: the managers' loop (`executive_loop` 0x4B0E40) on the adventure screen without a
dialog, a human player's turn, no network game, no hero moving; from the loop's turn through
`input_next_message` 0x4EC590 and the adventure manager's idle step (0x408A88) to the tick
(0x4ED490) and the redraws' own polls. Not read: the managers below the adventure manager (the
chain stops at it: its idle step answers 1), the panels' redraw at the end of the view draw, the
sound the idle step starts (0x4088F9 to 0x408996: a network game's, §3.11), the call that ends `pump_messages`.

- **The loop.** Each turn of `executive_loop` pumps the Windows messages (`pump_messages`
  0x4F7FB0), takes the next input message (`input_next_message`: **the tick first**, then the
  oldest of the input manager's 64 queued messages, else an **idle message**, kind 0) and hands it
  to the managers from the top down (each one's procedure, vtable +8) until one answers 1; then it
  starts over at once. Nothing waits: at a frozen clock the loop spins (the harness's "clock
  reads"), and a step of the clock is met by its next turn.
- **The tick** (§1.6) is polled by every turn of the loop, before its message, and inside each
  redraw (the view draw's start and end, 0x40F3F9 and 0x40F823; `screen_show_rect` before and
  after, 0x602BDE and 0x602C40). So a palette step falls in the first turn at or after its time
  (`palette_tick_time` 0x6989B4), and **before that turn's idle step**. Every 60 ms
  (`tick_60ms_time` 0x6989AC) it also calls `network_keepalive` 0x5546B0 (nothing outside a
  network game) and `turn_timer_poll` 0x557AF0 (inferred: a turn's timer, idle in a single game);
  neither draws.
- **The idle step** (the adventure manager's procedure on an idle message, 0x408A88): once the
  clock reaches `frame_deadline` 0x698998 it clears +0x200 (the moving hero's frame, T1b), draws
  the view (0x40F3F0, from +0xE4), shows (0, 8) to (608, 552) at once (`screen_show_rect`) and,
  while the clock still has reached the deadline and +0x104 is clear, grows +0x100 and moves the
  deadline on by max(180, the lateness) (0x408B26); then it pumps the messages. `view_show_step`
  0x40F270 is the same show and step after the other redraws (a move, a visit).
- **So, per millisecond of the clock:** the palette step if one is due, then the redraw if one is
  due. A redraw shows every palette step up to its own millisecond and draws the objects at the
  step +0x100 held before it (§1.6); the screen changes only at redraws. The palette steps come
  every 200 ms and the redraws every 180 ms, on two grids whose phase is the map's load's real
  time; neither is late when the clock moves 1 ms at a time (the harness), and a late one is
  not caught up. Since 180 < 200 a redraw shows one palette step or none, never two: one redraw
  in ten shows none, the one after a redraw that came less than 20 ms after a step (in the
  recordings, at the step's own millisecond: 180, 1 980, 3 780, … after their 0).

### 3.2 The recording (M2 T1a1)

`h3map.py frames [--only <id>]` (the runbook, "The map's sequences") plays each sequence of
`clients/map/sequences.toml`: its situation staged as a still is (`stage`, `capture`'s first
half), the clock frozen once both deadlines lie ahead of it, then **the sequence's 0** set to the
next millisecond by writing the palette tick's, the redraw's and the mouse poll's next times
there (the harness's own timers, as E17's `align_mouse_poll`: the phase between the grids is the
load's real time, so without this two runs differ), checked to have run at 0; then 1-ms steps to
`ms`, each followed by the state memory holds and the screen. Every screen whose view (outside the
panels) changed is kept (local); the **timeline** (`clients/map/timelines/<id>.txt`, numbers
only) lists the changes: `<ms> view <x> <y> <level>`, `<ms> objects <n>` (+0x100 counted from
0), `<ms> cycles <terrains> <rivers>` (each kind's palette steps counted from 0) and `<ms> screen
<x0>,<y0>,<x1>,<y1>` (where the screen changed since the screen kept before: each one kept); the
first state at 0, whose screen is always kept; the lines of one millisecond in that order, not
the events' (the tick comes before the redraw). The live part at 0 is a still's
(`timelines/<id>-live.toml`, kept from a run as recorded or new): the viewer's frame drawn with
it is compared with the original's at 0 (must be exact).

- **`idle-cycles`** (`seq-idle-cycles`: lava and water, the muddy, clear and lava rivers in four
  quadrants of one view; 8 000 ms): the palettes step at 0, 200, 400, … (40 steps after 0, both
  kinds together), the redraws at 0, 180, 360, … (+0x100 grows at each); the screen changes at
  every redraw but 180, 1 980, 3 780, 5 580 and 7 380 (39 screens after 0's), each time over the
  whole view: as §3.1 says, nothing between the redraws.
- **`idle-objects`** (`objects-flat`: 116 objects, 47 flat, among cycling terrain; 8 000 ms): the same steps; the
  screen changes at every redraw (44 after 0's), at the five redraws without a palette step only
  the objects ((8, 13) to (600, 552)).
- Each recorded twice, the second run's timelines as the first's; the frame at 0 exact in all
  four runs. So the reading holds frame by frame for the map standing still: M2 T2's schedule is
  the two grids from the sequence's 0, and at each redraw a still (§1.6) at the steps it shows.

### 3.3 VCMI 1.7.5 compared

| Point | VCMI (`client/mapView/`) | |
|---|---|---|
| Time | `MapViewController::tick` adds each rendered frame's time to the adventure context's `animationTime`; the map is drawn every frame | differ: the original draws the map only at its 180-ms redraws (§3.1) |
| Palette steps | `MapRendererAdventureContext::terrainImageIndex`: `animationTime` div 180 | differ (§1.7): every 200 ms, polled, shown at the next redraw (none at one redraw in ten) |
| Objects' steps | `objectImageIndex`: `animationTime` div 180 plus the object's id | the same 180 ms; differ (§1.7): a random phase, a step only at a redraw, a late redraw not caught up |
| Scroll (T1a2) | `AdventureMapInterface::handleMapScrollingUpdate` (`client/adventureMap/`): every frame by `scrollSpeedPixels` × the frame's time, in pixels (the options' 400, 800, 1200 for the original's three speeds) | differ: whole tiles, 1, 2 or 3 a step, a step every 70 ms at the edges (§3.4) |
| Edge (T1a2) | `borderScrollWidth` 15: x < 15, x > width − 15; none while Ctrl is down or the window has no focus | differ by a pixel: 16 (x < 16, x > 784); the original's own focus flag the same (§3.4) |
| Keys (T1a2) | the eight direction keys walk the selected hero (`config/keyBindingsConfig.json`, `moveHeroDirectional`); no key scrolls | the same without Ctrl; with Ctrl they scroll, one step a press (§3.4) |
| Edge cursors (T1a2) | `Cursor::Map::SCROLL_*` by the direction while scrolling, the pointer when the delta is nothing | the same frames (32 to 39); the arrow once the view stops at a limit (§3.4) |
| Walk's time (T1b) | `MapViewController::tick`: the move's progress by each rendered frame's time over `heroMoveTime` a tile (the options 200, 150, 100, 50, 25 ms and 0 instant, default 150; `enemyMoveTime` the computer's) | the same 200, 150, 100 ms a tile at speeds 1 to 3 and instant at 4, but in 4, 3 or 2 frames of 50 ms (§3.5); no 50 or 25 |
| The view in a walk (T1b) | centred on the hero's interpolated place every rendered frame (`setViewCenter`), the hero drawn by `objectImageOffset` | the same centring, the map sliding by 8, 10-12-10 or 16 pixels a frame under the hero drawn at a fixed place (§3.5) |
| The walking hero's frames (T1b) | `MapRendererAdventureMovingContext::objectImageIndex`: the animation time div 50 mod the group's frames; `moveGroups` by the rotation | the same 50 ms and walking groups (5 to 9, the left ones mirrored); the frame counted from the walk's start, one a drawn frame, carried from step to step (§3.5) |
| The path in a walk (T1b) | `HeroMovementController::updatePath`: the node removed when the server's move arrives, before its animation | the same: the next tile's arrow gone at the step's start (§3.5) |
| Objects in a walk (T1b) | animated on (the context's animation time runs) | differ: they stand still (no idle step runs during a walk), the palettes step on (§3.5) |
| Step sounds (T1b) | `getMovementSoundFor`: one looped sound while the terrain stays, the terrain's `horseSound` on a road at both ends, else `horseSoundPenalty`; `HORSE10` flying | one looped sample from the walk's start to its end (`horse00` to `horse09` by the terrain, `horse10` flying, the water's in a boat), changed only where the view's middle changes terrain, at the frame's wrap to 0; no road (§3.11) |

### 3.4 The scroll (M2 T1a2)

Path read: the adventure manager's procedure (`adventure_manager_procedure` 0x4087B0) on a
human player's turn, its messages by kind (0x4089AE: 0 idle, 1 a key down, 4 the mouse moved,
0x200 a control's; a key up does nothing), the key-down's eight direction keys
(`adventure_key_down` 0x408C40), the scroll itself (`view_scroll` 0x4195C0), the edge scroll
(`edge_scroll` 0x419820), the mouse-move's branch outside the view (`adventure_mouse_move`
0x40E360 from 0x40EB7D), the key messages' queuing (`input_key_message` 0x4EC0E0) and the window
procedure's focus flag (`window_procedure` 0x4F7C00); the settings by their registry names
(`settings_read` 0x50B7B0, `settings_check` 0x50B260). Not read: the other keys, the mouse over
the view (the cursor by the tile under it: M3), the minimap's redraw (0x412C40), the options
dialog beyond its speed buttons.

- **The speeds.** The registry's "Window Scroll Speed" and "Walk Speed" (`settings_names`
  0x63FF74) are read into `option_scroll_speed` 0x69878C (0 to 2, any other 1; the options
  dialog's three buttons) and `option_walk_speed` 0x69875C (1 to 4, any other 2: the hero
  speed, its use M2 T1b); "Computer Walk Speed", `option_computer_walk_speed` 0x698758 (2 to 5,
  any other 3). The scroll reads its speed at each step, so a sequence's options are written into
  memory once its situation is staged (`h3map.py frames`).
- **A step** (`view_scroll`, a direction 0 to 7 clockwise from north, a flag): the step is 1, 2
  or 3 tiles at the speeds 0, 1, 2 (`scroll_steps` 0x63A66C); `scroll_time` 0x691674 = now; the
  view's corner moves by the step (north y less, north-east x more and y less, … north-west x and
  y less); with the flag the cursor becomes the direction's edge cursor; then the corner is held
  within x −9 to the map's width less 10 and y −8 to its height less 9 (the map's first and last
  column at the view's middle column, 9 of 19; its first and last row at row 8 of 17), so a
  diagonal step at one limit still moves along the other side. An unchanged corner ends the step:
  no redraw. A changed one: the selected hero back on its tile if the turn's start lifted it
  (`adventure_hero_stop` 0x417680, no redraw), the corner written, the minimap redrawn, **the
  view drawn and shown at once** ((0, 8) to (608, 552), as the idle step shows it, with the
  objects at the step +0x100 holds and the palettes as the tick left them), and if the clock has
  reached `frame_deadline` the objects stepped as at a redraw (+0x100 + 1, the deadline on by
  max(180, the lateness)): the step's redraw then takes the place of the redraw due. Then the
  messages are pumped.
- **The keys** (`adventure_key_down`, by scan code): 72 Up north, 73 PgUp north-east, 77 Right
  east, 81 PgDn south-east, 80 Down south, 79 End south-west, 75 Left west, 71 Home north-west
  (the keypad's with NumLock off give the same codes). **With Ctrl** (the message's modifiers
  +0xC and 0xC) a step that way, without the edge cursor; **without Ctrl** the selected hero
  steps that way (`hero_move_step` 0x4805E0: M2 T1b), nothing without a selected hero. A key-down
  message is one step at once, no delay of its own; Windows repeats a held key's WM_KEYDOWN and
  every one is queued (`input_key_message`, its repeat flag not looked at; the waits of a step's
  frames dispatch the window's messages, `wait_until` 0x4F82F0), so a held key steps at the
  system's keyboard rate and the repeats that come during a step wait in the ring (64 messages,
  key-ups too; a write that meets the read index drops the oldest, 0x4EC1D9: 63 kept): the hero
  walks on after the key's release until they are used up, its points permitting (MCL-Q10). The game has no repeat of its own: the harness turns the display's
  repeat off (it repeats in real time, which one step of the virtual clock spans many times
  over), so in a sequence a key held is one press.
- **The edge** (`edge_scroll`, called before every message the adventure manager gets, idle
  ones too, while `app_active` 0x6783D0, set by WM_ACTIVATEAPP): the mouse's point now
  (`mouse_position_now` 0x50D500: GetCursorPos, x rounded down to even; not the 33-ms poll's).
  Off the 800 × 600 screen or not within 16 pixels of a side: `scroll_time` = now, nothing else.
  Within: west x < 16, east x > 784, north y < 16, south y > 584, a corner both (so the zones
  are 16, 14, 16 and 15 pixels wide, the east one narrowed by the rounding: MCL-Q6); nothing until
  70 ms after `scroll_time`, then a step with the edge cursor (which sets `scroll_time` = now);
  if then the cursor is an edge cursor and the view did not move (a limit), the arrow (frame 0
  of `cradvntr.DEF`). So the pointer arriving at an edge at t steps at t + 70, t + 140, … while
  it stays within the 16 pixels; moving between edges keeps the grid (a step whose view did not
  move counts as one); a key's step starts it anew.
- **The edge cursors:** `cradvntr.DEF` (type 1) frames 32 to 39, north clockwise to north-west;
  hot spots (`cursor_hot_spots` 0x67FF50 + (144 + frame) × 8): (6, 0), (16, 1), (22, 6),
  (16, 17), (6, 22), (0, 17), (0, 5), (0, 1). Set by each edge step (also by one whose view did
  not move, before the arrow above); a move of the mouse outside the view (0x40EB7D) keeps an
  edge cursor while the mouse lies within the 16 pixels and sets the arrow otherwise. Drawn at
  the mouse poll's point (E17 design §9.10): the point lags a move by up to 33 ms, the frame
  changes at once.

**Recorded** (`clients/map/sequences.toml`, situation `seq-scroll`: a 36-tile map copied from a
shipped one, the view at (9, 10); every frame at 0 exact):

- **`scroll-0`, `scroll-1`, `scroll-2`** (one speed each, the same inputs): Ctrl and Up, PgUp,
  Right, PgDn, Down, End, Left, Home pressed at 100, 300, … 1 500 step the view at the press's
  own millisecond by 1, 2 or 3 tiles in that direction (back at (9, 10) after the eighth); Ctrl
  and Right held from 1 700 to 2 100: one step. The pointer at the left edge (2, 300) from 2 300:
  the arrow's point moves at the poll (2 310), the first step at 2 370 with the west cursor (38),
  then every 70 ms to 2 650. In the top-right corner (798, 1) from 2 700: the west cursor drawn
  there at the poll (2 706) until the grid's next step at 2 720 turns it north-east (33), steps
  to 3 000; over the right panel at 3 000 (after that millisecond's step) the arrow. Each step
  redrew the whole view at once; the cursor lines are the same at every speed.
- **`scroll-limits`** (the fast speed): the pointer in the bottom-right corner at 100 steps at
  170, 240, … 520 by 3 tiles until (26, 27), the map's last column and row (x clamped at 520 from
  27, y from 28); the step at 590 moves nothing and the cursor turns from south-east (35) to the
  arrow. In the top-left corner from 800: the grid kept (a step at 800 before the move, the next
  at 870), (−9, −8) at 1 640, the arrow at 1 710. In the top-right corner from 1 900 with the top
  reached: x moves by 3 at 1 920 to 2 200, y stays, the cursor north-east (33) throughout. Over
  the right panel at 2 200 (the step at 2 200 came first): the arrow. Ctrl and Up at the top
  limit at 2 300: nothing. Every step that moved redrew the whole view at once (screen lines at
  the steps' own milliseconds); the cursor's point followed each move at the next poll (132,
  825, 1 914, 2 211: the 33-ms grid from 0).

### 3.5 The walk (M2 T1b)

Path read: a human player's walk along the path shown, from the click on its destination
(`hero_move_loop` 0x407B80; its visits by the destination's class, the switch at 0x408750, not
read), and the eight direction keys without Ctrl (`adventure_key_down` from 0x408E97); in
`hero_move_step` 0x4805E0 what draws and times a step (its pricing: E08; boarding and landing,
0x480949 to 0x480B0C and `hero_boards_boat` 0x4A1010, the visits and the network branches not
read: M4); the animation (`hero_walk_animation` 0x480380), the lifted hero's passes 5, 7 and 9
(0x47FB40, 0x47F860, 0x47FC80), `hero_walk_end` 0x47F7D0, `mobilize_hero` 0x4175E0 and the lift
and centring in `hero_select` 0x417B20 (the hero list and path rebuilt in between not read),
`wait_until` 0x4F82F0 during the frames. Not read: the computer player's walks (its speed's use
only, M4), `hero_step_allowed` 0x481BE0's tests, `draw_frame_blend` 0x47D4F0, which samples the
step sounds are and the ambient sounds (0x4183D0; both T5: §3.11).

- **The lifted hero.** A human player's selected hero is drawn apart from the map while the
  manager's +0x1EC is set: lifted off its tile (+0x20C; `hero_select` hides it from its tile's
  draw list, +0x1F0 its class, 34, or a boat's, 8) and drawn at the screen's fixed place (256,
  232), 96 × 64: the view's columns 8 to 10 and rows 7 and 8, its tile at the view's (9, 8). Pass
  5 draws its shadow's six 32 × 32 pieces and pass 7 its pieces among the layers (§2.2: row 7
  after layer 2, row 8 after layer 1), pass 9 the whole of it once more over everything through
  `def_draw_group_blend` 0x47C120 (inferred: a 50/50 blend, `draw_frame_blend`), its part beyond
  the map's side not drawn. In a boat: the waves (not on a coast tile), the boat's flag and the
  boat; on land the flag and the hero (§2.3's DEFs). Group +0x1FC, frame +0x200, the flag's frame
  (+0x100 + +0x200) mod 8, mirrored when the facing +0x47 is above 4. The places are fixed: the
  view's pixel offset below does not move them. A scroll puts the hero back on its tile
  (`adventure_hero_stop` clears +0x1EC and +0x20C, §3.4); the turn's start and each step lift it
  again.
- **The walk** (`hero_move_loop`, the second click on the path's destination): the hero lifted
  (`mobilize_hero` with 1, 0, 0: not centred), the start tile's step sound played, then the
  pathfinder's path step by step through `hero_move_step`, **no wait between steps**. After each
  step the loop drains the input messages: a key-down, a mouse button or a control's message ends
  the walk after the step running; so do a refused or unpaid step and an event. At its end
  `hero_walk_end` (the standing group by the facing, `hero_map_group` 0x4D9110; frame 0; the step
  sound stopped), the path cleared once the hero stands on its destination, else rebuilt for the
  rest (`make_hero_path` 0x418DD0, which redraws), the cursor by the mouse, the terrain's music.
  Nothing else redraws: the standing hero shows at the next idle redraw (§3.1), at once when its
  deadline passed during the walk, which then steps +0x100 once for each 180 ms the walk spanned
  past it, up to the deadline's catching up (the deadline moves by max(180, the lateness)).
- **A step** (`hero_move_step`): `view_shown` set by whether the viewing player sees the step's
  start or end tile (0x48071F: else no frame is drawn); `mobilize_hero` with 0, 0, 1 (a hero not
  lifted, as after a scroll, is lifted, the view centred on it and the whole screen shown at once:
  `hero_select` 0x417E44, 0x41809B); +0x1EC set; the facing +0x47 and +0x1F4 the direction; **the
  next tile's arrow zeroed** (`path_arrow_at` 0x41B010, 0x480B30: no redraw of its own, the next
  frame shows it gone); the step refused by `hero_step_allowed` (the walk ends); then the
  animation; the points; at the walk's last step (the path's last tile, the points then 0, or an
  event) the standing group, frame 0 and the step sound stopped (0x4811CD); the terrain's music
  when the tile at the view's centre changed terrain (0x4812DF: `terrain_music_tracks` 0x678330,
  `music_track_play` 0x59A1E0); the new tile's step sound (below); the ambient sounds (0x48141B);
  the view's offset back to 0 (0x481423).
- **The animation** (`hero_walk_animation`): the walking group by the direction (0x4805BC: 5 up,
  6 up-right and up-left, 7 right and left, 8 down-right and down-left, 9 down; the left ones
  mirrored by the facing), +0x390 set, **the hero's tile moved to the next at once**. With
  `view_shown`: **the view's corner the new tile less (9, 8)** (centred on the hero, never
  clamped: the scroll's limits, §3.4, hold anyway) and **the view's pixel offset** (+0xF4, +0xF8,
  added to every tile's place by every pass: §1.2's "no pixel scrolling" holds for the scroll,
  not for the walk) from (32 dx, 32 dy) (`walk_start_offsets` 0x63D6F0): the screen looks as
  before the step. Then each frame: its end = now + the frame's time, the offset less the
  frame's pixels times (dx, dy), the view drawn (`view_draw_here` 0x40F870) and (0, 8) to (608,
  552) shown at once, `wait_until` its end; so the map slides under the hero, who stays at the
  view's centre. The speed is `option_walk_speed` for a human player, `option_computer_walk_speed`
  else, read at each step (0x480421), by the tables `walk_frame_pixels` 0x63D6C8 and
  `walk_frame_times` 0x63D6DC:

  | Speed | Frames a tile | Their pixels | A frame | A tile |
  |---|---|---|---|---|
  | 1 | 4 | 8 | 50 ms | 200 ms |
  | 2 (the default) | 3 | 10, 12, 10 (0x480509) | 50 ms | 150 ms |
  | 3 | 2 | 16 | 50 ms | 100 ms |
  | 4 | the view drawn and shown once at offset 0, no wait (0x480483) | | | 0 |
  | the computer's 2 to 4 | as the human's 2 to 4 | | | |
  | the computer's 5 | none (32 / 100 frames): nothing drawn | | | 0 |

  Table index 0 (16 frames of 2 pixels, 100 ms each) is no setting's. The waits run the tick
  (`wait_until` calls `adventure_tick`), so the palettes step every 200 ms during a walk and show
  at the next frame; the objects' step +0x100 does not move during a walk (no idle step runs), so
  the map's objects stand still while the hero walks, the hero's own flag stepping with its frame.
- **The frames.** Pass 9 steps the frame +0x200 after it drew it while +0x390 is set (0x47FF6D):
  one frame of the group a frame of the animation, mod 8, carried from step to step, back to 0
  at the walk's end. Memory after a frame holds the frame pass 9 draws next (the timeline's
  `walk` lines).
- **The keys without Ctrl** (`adventure_key_down` 0x408E97): with a selected hero whose step that
  way `hero_step_allowed` allows: a path shown is cleared and the view redrawn and shown at once
  (with the objects' step when due); the hero's destination the neighbour; `hero_move_step` with
  the last step's flag (one step, as above); `hero_walk_end` when the step says so; the cursor,
  the music. A key-down is one step (the original repeats nothing itself, §3.4).
- **The sounds** (T5: §3.11): the walk's start plays the start tile's step sound (0x407D03); a
  step's end where the music's terrain changes plays the new tile's at once while the frame
  +0x200 is 0, else queues it (`step_sound_next` 0x6968E4) and pass 9 plays it when the frame
  wraps to 0 (0x47FF88), stopping the one playing (`step_sound_playing` 0x6968E0); `hero_walk_end`
  stops it. The sounds: the manager's +0x360 by the tile's terrain (in a boat too), +0x388 flying
  (Angel Wings, or +0x112 not -1).

**Recorded** (`clients/map/sequences.toml`; situations `seq-walk`, `seq-walk-follow`,
`seq-sail`; the timeline's walk lines since T1b: `hero`, `walk`, `arrows`, only where they
change; the objects' phases and frame steps written 0, as the screen's changed boxes at the
idle redraws moved with the load's random phases and real time: the runbook; every frame at 0
exact):

- **`walk-2`** (speed 2): each direction key steps the hero at its press's millisecond: the
  view's corner the new tile less (9, 8), the walking group by the direction (5, 6, 7, 8, 9, 8, 7,
  6 for north to north-west, the facing 0 to 7) and frames at the press, + 50 and + 100 with
  the offsets 22, 10, 0 times (dx, dy), each a whole view; at + 150 the standing group (0 to 4 by
  the facing) and frame 0 in memory and an idle redraw at once (its deadline passed during the
  step: the objects + 1, the deadline kept on its 180-ms grid), whose screen changes only at the
  hero. The path clicked at 2 500 shows four arrows at once (`make_hero_path`'s redraw, the
  objects as they stood); clicked again at 2 700, after the idle redraw due then: four steps at
  2 700, 2 850, 3 000 and 3 150, each starting with its tile's arrow gone and the view moved, the
  frame carried on (1, 2, 3, then 4, 5, 6, then 7, 0, 1, then 2, 3, 4); the palettes stepping at
  2 800, 3 000, 3 200 in the frames, the objects not; the last frame at 3 250, the standing group
  and the idle redraw at 3 300 (the objects + 2: the deadline 2 880 had passed by 420 ms).
- **`walk-1`, `walk-3`** (speeds 1 and 3, the same inputs): four frames 50 ms apart with the
  offsets 24, 16, 8, 0 (a key's step ends at + 200), two with 16, 0 (+ 100); the click's walk at
  2 700 steps every 200 and 100 ms, the frame carried on (speed 1: 1 to 4, 5 to 0, 1 to 4, 5 to
  0); otherwise as `walk-2`.
- **`walk-follow`** (speed 2; the view at (0, 9), the hero at (6, 17), the view's column 6):
  the path to (14, 19) shown at 100; walked from 300: the first frame already at the view
  centred on the first step's tile ((−2, 9): x past the map's side), every step moving it with
  the hero; the standing group at 1 500. Ctrl and Down at 1 800 scroll the view to (5, 12), the
  hero back on its tile (its flag stepping there at 2 040, a row above the centre); Right at
  2 100 steps it and the first frame shows the view centred again ((6, 11)).
- **`walk-4`** (speed 4): a key's step is one whole-view frame at its press, the view and the
  hero's tile moved, the standing group already in memory: the frame drawn shows the walking
  group's frame 0 (the one draw), the standing picture at the next idle redraw on the 180-ms grid
  (+ 80). The click's walk of four tiles falls whole in its millisecond (2 700: the view, the
  hero, the arrows gone, the standing group); the walk's end then reads the pointer, still on the
  clicked tile (the harness settles a click before the next input: the cursor drawn there until
  the poll at 2 706 moves it to the parked point).
- **`walk-points`** (450 points, a tile six steps east): the path's arrows, four green and two
  red (the frames + 1: 12, then 37 and the destination's 26); four steps (300 to 750), the points
  then 50, less than a step: 0 and the walk's last step; the standing group at 900, the two red
  arrows kept (the path rebuilt the same).
- **`walk-sail`** (the hero in a boat, 1 500 points, a water tile five steps north-east): the
  boat's walking group 6 and its frames as a hero's, five steps 150 ms apart from 300; the
  standing group 1 at 1 050; the view's corner passing the map's top (y −1). The palettes keep
  stepping the water, shown at each redraw.

### 3.6 The map over time, headless (M2 T2)

No new reading: §3.1 and §3.4 built as `h3_map_view::timeline` (*provisional*), checked against
T1a's six sequences line by line and frame by frame.

- **One millisecond** (`Loop::run`): the palette tick when due (the next one now + 200 ms), the
  mouse poll when due (the cursor drawn where the mouse is, its x even under `Bugs::Original`, E17
  design §9.9; the next poll on by the larger of 33 ms and its lateness), then the idle message
  (the edge scroll, then the idle redraw when due), then each action given at that millisecond as
  its message, the edge scroll before each. A pointer's move is seen by the edge scroll of its own
  message (GetCursorPos reads the new point); outside the view it sets the arrow unless the point
  lies in a zone (an edge cursor stays). The actions come after the millisecond's idle turns, as
  the harness gives its inputs: a key's step at a redraw's millisecond draws the step the idle
  redraw left (`scroll-0` at 900), while an edge step there comes first, in the idle message, and
  takes the redraw's place (`scroll-limits` at 1 080). Both give the timeline's lines; neither
  view shows an animated object then, so the frames cannot tell the two orders apart.
- **The counts.** The timeline's `objects` is +0x100 less its value after 0's redraw; a draw shows
  +0x100 before its step, so the draw at a redraw after 0 shows the line's count before it plus
  one, and the live part's `frames` is what 0's draw showed. The `cycles` count the ticks after 0's
  (both kinds alike: the viewer's clock keeps the rivers with the terrains, MCL-Q5; a still's split
  comes from the live part). The objects' step after a redraw loops while the deadline is reached,
  the deadline on by the larger of 180 and the lateness: a redraw 220 ms late steps twice (as
  `walk-2`'s +2 at 3 300 showed); each step is a redraw of its own, the screen the last (§3.8).
- **The screen** (the `sequences` adapter): the view as its last draw shows it, the cursor over
  it (`cradvntr.def`'s frame by the mouse manager's drawer, runs skipped: `Cursor::read`, copied
  from `h3-view`; its hot spot from `cursor_hot_spots` 0x67FF50 + (144 + frame) × 8, the layout's
  `[cursor]`, 43 frames, read 2026-10-27: 32 to 39 as §3.4 lists them, the arrow (0, 0)). Drawn
  at each millisecond the draw or the cursor changed, its box against the last kept screen within
  (0, 0) to (608, 552) is the `screen` line: so the viewer's `screen` lines say its frames change
  where the original's did, and the frame check says they are the same frames.
- **The edge zones** (MCL-Q6): the client's 16 pixels on every side (x < 16, x ≥ 784, y < 16,
  y ≥ 584), the original's (x even, x < 16, x > 784, y < 16, y > 584) under `Bugs::Original`, which
  `h3-map-view sequences` takes by default (the comparisons). The sequences' points lie in both.
- **Not played:** a walk (a hero's step, a click: T3's, `Unplayable::Walk`; `sequences` lists the
  seven walk sequences as T3's), the pointer over the view (M3's cursor by the tile: refused).
- **Checked** (2026-10-27, T1a's six sequences recorded again in a fresh sandbox, each as
  recorded): every line of each timeline as the viewer makes it (`h3-map-view sequences`; the
  unit tests replay all but the `screen` lines without the original files), and every kept screen
  of the original against ours outside the panels, 181 frames (`idle-cycles` 40, `idle-objects`
  45, `scroll-0` and `scroll-1` 22 each, `scroll-2` 24, `scroll-limits` 28), all exact
  (`timelines/<id>-frames.txt`). The edge cursors' and the arrow's frames and hot spots are
  among them (the cursor over the frame's left border at (2, 300) and in the top-left corner).

### 3.7 The walk over time, headless (M2 T3a)

§3.5 built into `h3_map_view::timeline` (*provisional*) and checked against T1b's seven walk
sequences, every line but the `screen` ones (the walk drawn is T3b's). Read this time, filling
§3.5's gaps (`docs/exe/map.toml`):

- **A walk's waits run the tick.** `wait_until` returns at once when its time has passed, else
  runs `adventure_tick` at each turn of its wait (0x4F83A3): the mouse poll and the palettes'
  step, nothing else; so during a walk the cursor's point follows the mouse on its 33-ms grid, and
  no idle message runs (no redraw, no objects' step, no edge scroll).
- **The cursor** is hidden from a walk's start (`mouse_hide`: a key's at 0x409013, after the path's
  clearing; the path's at 0x407E7C, after the lift) to its end (`mouse_show`), whose last act reads
  the mouse's point now (`mouse_position_now`, its x even) and passes it to `adventure_mouse_move`
  with the tile under the mouse forgotten (+0xEC −1: a key's 0x4090F1, the path's 0x40812F): the
  cursor drawn there at once (`walk-4`'s 2 700, off the poll's grid), its frame by the move (off
  the view as §3.4; over it the cursor by the tile, M3's: `walk-4` recorded the arrow over a tile
  its hero could reach, which M3's reading of 0x40E91B on, the pathfinder's tile records, will
  explain; the timeline keeps the frame there).
- **A key with a path shown** clears it, draws and shows the view and steps the objects once if
  the redraw is due (0x408F52 to 0x409002: the deadline on by max(180, the lateness)), before the
  step.
- **The animation** (0x480391 on): the offset 0, the walking group (the switch 0x4805BC), +0x390,
  the hero's tile moved, the view's corner the tile less (9, 8) (immediates: the layout's
  `[scroll] middle`); speed 4 draws once without touching the offset; else n = 32 / the speed's
  pixels frames, each: its end now + 50, the offset less the pixels (speed 2's second frame 12),
  the view drawn and shown, `wait_until`; +0x390 cleared at the end. Pass 9 steps the frame by 1
  mod 8 (0x47FF74, a constant): the tables' `[map.walk]`. `mobilize_hero` (0x480914) runs before
  the facing is set (0x480946): a hero lifted by a step is drawn standing by its old facing once.

**The model** (*provisional*; what no recording shows is marked so):

- The selected hero stands on its tile at 0 (the harness sets a sequence's view through the
  minimap, which puts back the hero a turn's start lifted); a step or a walk lifts it, a scroll
  that moves the view puts it back (§3.4). Its tile and facing come from the live part at 0
  (`sequence::selected`: the viewer's only hero).
- **The path walked** is the path shown, ordered from the hero neighbour by neighbour (memory
  lists the arrows by level, row and column: `timeline::chain`), its green arrows (1 to 25) the
  steps: the first red one is a step the points do not pay (`walk-points`). Clicking shows the path
  to the tile (`make_hero_path`'s draw), the destination clicked again walks it. In M2 the paths
  are the original's, the first `arrows` line after each click (`Sequence::paths`); the engine's
  path and move from M4. A walk that stops short keeps the arrows left (the original builds the
  path again: `walk-points` the same) and draws the view.
- **The tile clicked:** the view's corner plus the point's x and y divided by 32 (§1.2's open
  point, M3's; the sequences click tiles' middles).
- **Actions given during a walk** wait; the mouse's point is read at once. A key's step leaves
  them to the loop's turn at its end, before the idle message; the path's walk empties the queue
  at its start (`input_flush` 0x4EC570 at 0x407E87, after `mouse_hide`: the messages behind its click
  gone) and after each step reads the messages up to the first key-down (a step's, a scroll's,
  Ctrl's alone), mouse button or control's message (kinds 1, 8, 0x20, 0x200: 0x407FA7), which
  ends it after that step: those before it are dropped, the one itself taken, those behind it
  left for the loop's turn after the walk (no flush on the way out); a hero flying over a tile it
  cannot stop on reads none (0x407F4D). Taken after the walk, a message's edge scroll and cursor
  read the mouse's point now, a click its own tile. A walk a message ended stands the hero
  (`hero_walk_end` 0x408002) before `make_hero_path` redraws the path left (0x4080C9; with the
  option Show Route, 0x698774, off it clears the path instead). M2 T6a (the reviewer's R1-1 to
  R1-5) corrected this paragraph, which had all the messages dropped. Not recorded: the
  sequences give only the parked pointer after a click; a key without a binding (Ctrl alone,
  M3's hotkeys) is no action of the client's yet.
- A key's step off the map's side does nothing (the engine's `hero_step_allowed` from M4; not
  recorded). The hero speed is 2 when a sequence gives none (`option_walk_speed`).

**Checked** (2026-10-27, no new recording): T1b's seven timelines line by line but the `screen`
boxes (`h3-map-view sequences`, the unit tests), the T2 six unchanged and `drawn` the same.
`walk-follow` gives its scroll speed since: T1b's original held 0 (Ctrl and Down moved one tile),
the harness otherwise leaves the game's setting.

**For T3b (the walk drawn):** done, §3.8.

### 3.8 The walk drawn (M2 T3b)

§3.5's lifted hero and the view's offset built into the scene (*provisional*), checked against
T1b's seven walk sequences recorded again, every line and every frame. Read this time
(`docs/exe/map.toml`):

- **The blend** (`draw_frame_blend` 0x47D4F0): it reads the frame as encoding 3 whatever its
  encoding (the heroes', flags' and boats' DEFs are all encoding 3: the gate), clips as the other
  drawers and mirrors across the frame's width; a literal pixel is blended half and half with the
  screen, `((c >> 1) & H) + ((d >> 1) & H)` with the half mask 0x6968A4 (0x47EF60's encoding 1
  blend, E17 design §3.3); a run of 5 is blended so with the colour argument when that is not 0;
  every other run is skipped. Both callers pass 0: `def_draw_group_blend` 0x47C120 (pass 9) and
  `draw_frame_transparent` 0x47EF60's encoding 3 (`h3_render`'s `Drawer::Translucent` draws that
  one plain, *provisional* there: the client lane's inbox). So pass 9 draws the lifted hero's
  pixels over themselves with each channel's lowest bit lost, and shows the hero half through
  whatever a later layer drew over it.
- **Pass 9's cut** (`view_moving_hero_step` 0x47FC80, drawn while `view_shown` 0x6989C0 is set):
  the 96 × 64 picture at (256, 232) loses, with the view's corner (x, y) and the map's side n,
  32 × −(x + 8) + the offset's x on the left when x + 8 < 0, 32 × (x + 11 − n) on the right when
  x + 11 ≥ n, 32 × −(y + 7) + the offset's y at the top when y + 7 < 0 and 32 × (y + 9 − n) at
  the bottom when y + 9 ≥ n. The boat's flag there is by its type and the hero's owner (pass 7's
  by the boat's colour); no waves.
- **Passes 5 and 7's cells**: on the view's tiles of columns 8 to 10 and rows 7 and 8 that lie on
  the map (off it nothing: 0x4115A1, 0x410C13), the cell (i − 8, j − 7) at its fixed place,
  clipped to it. Pass 5 (0x411A2C): after the tile's objects' shadows, before the heroes' and
  boats' (the hero's or the boat's shadow alone). Pass 7: row 8's cell after layer 1's heroes
  and boats (0x41133B), row 7's after layer 2's (0x4112FB); a tile whose list is empty (0x410D8F)
  draws all its heroes and boats, then the cell (0x411396), so a standing hero on the row below
  comes first there.
- **The map's side during a step** (MCL-Q7): passes 5 and 7 cut the lifted hero at the view's
  tiles, which the offset does not move, pass 9 on the left and the top at the map's side moved by
  the offset, on the right and the bottom at the tiles. So for a step's frames but its last, with
  a strip up to 24 pixels wide (32 less the first frame's pixels): a step away from a side shows
  the hero over the map's edge; one onto the last column or row leaves a strip of it on the map
  undrawn; one onto the first column or row shows that strip half transparent (pass 9's blend
  alone). A standing hero is cut at the map's side. No sequence walks there. **Built at T6b2b**
  (the user's answer): the client cuts all three at the map's side moved by the offset (the
  map's tiles' places with the offset: `scene`'s `map_shown`), passes 5 and 7 on every cell of the
  picture, on the map or not, so a strip off the map is cut and one on it drawn; at offset 0 the
  same as the original's. The original's cut behind `--bugs original` (`sequences` and `drawn`).
- **A late redraw** (0x408A88 to 0x408B46): each idle redraw steps the objects once, the deadline
  on by the larger of 180 and the lateness; one later than a step (only after a walk, when no idle
  message ran) leaves the deadline at the clock, so the loop's next turn, in the same
  millisecond, redraws again and steps once more. The screen shows the last draw: at `walk-1`'s
  key steps (200 ms) and every path walk's end the lifted hero's flag one frame on. T2's model
  stepped twice under one draw (no recorded frame showed an animated picture then).

**Built** (*provisional*): the live part's `walking` (the offset, the lifted hero by its index,
its group and frame; none in a still); the scene adds the offset to every tile pass's places (not
the gems' or the lifted hero's), leaves the lifted hero off its tile, draws its cells in passes 5
and 7 as read and the whole of it after the arrows (`Pass::Blend`, `draw::blend`), its flags'
frame the objects' step plus its own modulo the walk's 8 (passes 7 and 9); the timeline's idle
redraw draws again for each step it is late (`step_objects` one step); the gate asks the heroes',
flags', boats' and waves' DEFs for the walking groups 5 to 9 with 8 frames each (their standing
groups hold 1, the flags' 8: `check::walk_problems`); `h3-map-view sequences` draws a walk (each
draw puts the selected hero where the draw has it, lifted or on its tile, and the path's arrows
left), so its `screen` lines and `--frames` cover the walks; the harness's frame check and
`drawn` cover them (`walks` gone from `h3map.py`).

**VCMI 1.7.5** (`client/mapView/`): the moving hero is drawn once among the objects at its
interpolated place (`MapRenderer.cpp`; transparency only for fading, `objectTransparency`): no
second, blended draw over the later layers, and no cut by tiles at the map's side.

**Checked** (2026-10-27, T1b's seven recorded again in a fresh sandbox, each timeline as
recorded and its frame at 0 exact): every line of all 13 sequences as the viewer makes it, the
`screen` boxes included (`h3-map-view sequences`: 13 played, 13 as recorded), and every kept
screen of the walks against ours outside the panels, 269 frames (`walk-1` 64, `walk-2` 55,
`walk-3` 45, `walk-4` 32, `walk-follow` 36, `walk-points` 17, `walk-sail` 20), all exact
(`timelines/<id>-frames.txt`); `drawn` the 40 situations the same and the 13 sequences' 450
frames recorded. The first draw differed only at the walks' ends (the late redraw above).

### 3.9 The window (M2 T4a)

`h3-map-view window` built on E17's adapter (E17 design §8.1; ADR-0024), no reading of its own
(*provisional*):

- **The replay.** A sequence plays as `sequences` plays it (the same set-up and drawing, the
  binary's `paint`), a situation as a sequence without inputs (its kept live part, the speeds the
  original's defaults, the pointer parked, no hero selected). `h3_map_view::replay` runs the
  timeline's loop forward only as far as the clock needs (`at`: the change shown at a time;
  `after`: the next one, at most 600 s ahead) and forgets the changes before the one shown, so a
  window left open keeps a few. A change is a new view draw or cursor: on the map at least one
  each 180 ms (the redraw's step), so the window presents about 5.5 frames a second standing
  still. Past a sequence's inputs the map stands still on; a restart plays it again from 0.
- **The cursor** in a replay is the timeline's, drawn in the frame at its point, as the headless
  frames have it; the system's is hidden over the window (`Window::open`), the mouse does nothing
  (since T4b1 past a sequence's inputs the live pointer, the hardware or drawn cursor: §3.10).
- **The keys** (the user, 2026-10-26; `h3_map_view::keys`): one table of commands, each with its
  chords (a key by `h3_sdl::Key`'s name, `Ctrl+` holding either Control key). Defaults: the
  original's eight direction keys (§3.4) for the hero's steps and with Ctrl for the scroll; the
  window's own on the function keys and Esc (F5 pause, F6 the next frame while paused, F7
  restart, F8 vsync, F11 fullscreen, Esc quit; pause, a frame on, restart and vsync with Ctrl
  since E17 M6 T4b2a, the user, 2026-11-04: the original's battle takes F5 to F8 alone), because
  the original's map takes the arrows, Home, End and the page keys and nearly every letter (M3's
  hotkeys), so `h3-view window`'s P, →, Home, F and V would clash there. A chord matches exactly
  (Ctrl and F5 is not F5). A user's `keys.toml` (`--keys`, else the working directory's) replaces
  the chords of each command it names; a chord bound twice, an unknown command or key, or Control
  alone is refused at the start, and since E24 M4 T1a a `Shift+` chord (the map reads no Shift,
  as the original's: `keys::refuse_shift`).
- **Measured** (the sandbox, Xvfb, scale 1): a frame shows a median 5 to 9 ms after its time, p95
  8 to 11 ms (the software renderer's present; at scale 2, 21 and 35); every frame read back
  exact (log: M2 T4a).

### 3.10 The window's live input (M2 T4b1)

No new reading but `input_key_message` 0x4EC0E0's (T1a2: the message's code is lParam's bits 16 to
23); the rest is the timeline's (§3.4, §3.5) given as the player gives it (*provisional*).

- **When.** A sequence plays its recorded inputs as before (§3.9); after its last one, and in a
  situation (or a sequence without inputs) from the start, the map is live: the keys and the
  mouse are the timeline's actions (`Action`), given at the clock's millisecond, at least one
  after the change shown (`Replay::give`). Pointer moves of one batch of events are one move; a
  key's or a click's goes first. A restart plays the recording again, the input given forgotten.
- **The replay given actions as they come.** The window composes the next change's frame ahead,
  so the loop has run past the clock (up to 180 ms standing still). Each change keeps the loop as
  of its millisecond; an action at a time the loop ran runs it again from the latest change
  kept before that time (the one shown at least), the later changes forgotten, the next frame
  made again if it changed. Given so, the changes are a headless play's of every action (the
  replay's tests give five sequences' actions this way, the loop behind each at least once).
- **Live in the timeline** (`Start::live`): the pointer over the view is played (the recorded
  sequences refuse it: `Unplayable::OverView`): the edge zones that overlap the view (x 8 to 15,
  y 8 to 15) scroll there too, and the cursor is the arrow outside a zone (M3: the cursor by the
  tile under the pointer); a click off the view or on a tile no given path leads to only moves
  the pointer (M3: the panels; M4: the engine's paths). A click is the left button's press (which
  of press and release the original acts on is not read: M3).
- **A situation's hero.** The viewer's hero is selected when the live part holds one only
  (*provisional*: M4 selects by the game; `heroes-classes-*` have several, so no hero steps
  there); its path, as the still shows it (`path-objects`), is the timeline's at 0
  (`Start::path`, chained from the hero) and one of the paths a click shows: its destination
  clicked walks it, to its first red arrow (the points the situation gives).
- **The keys.** A held key's repeats are given (`Window::set_key_repeats`), as the original
  queues every WM_KEYDOWN (§3.4): a direction key held walks the hero on at the system's rate, the
  steps queued during a step as the timeline queues them (no bound yet: the original's ring keeps
  63 messages and the hero's points end the walk, M4; MCL-Q10); the window's own commands act once a
  press. The keypad's eight keys are bound with the direction keys: the original's code is the
  scan code, the keypad's the same in either NumLock state, and SDL 3 gives the keypad's own
  keycodes in both (its default `SDL_HINT_KEYCODE_OPTIONS`), so the adapter names them
  `Keypad1` to `Keypad9` (no 5). F9 switches the cursor's kind.
- **The cursor.** The hardware cursor (default) shows the timeline's frame (the arrow, the edge
  cursors), set when its change falls due, hidden while a walk hides it; the frame draws none,
  and a change that moves only the cursor's point presents nothing. Drawn (`--drawn-cursor`, F9),
  it is drawn in the frame at the mouse poll's point (§3.4), not while that point lies off the
  frame (the window's black border, the pointer outside: `(-1, -1)`, where no edge scrolls). SDL's
  failure to make the hardware one falls back to the drawn.
- **Checked** (Xvfb, two cores, scale 1, driven by `xdotool`): `--check` reads every frame back
  and at the end plays every action headless (`timeline::play`) and compares each change shown;
  both exact in every run: `path-objects` with Ctrl and Right, Ctrl and the keypad's Right
  (NumLock off) and 6 (on), Ctrl and Down (the view (0, 0) to (6, 2)); the east edge, then the
  west zone over the view; the path's destination clicked (the walk to its first red arrow, the
  view centred at (−1, −5)) and Down; Right held 1.5 s (23 steps, the hero walking on to the
  map's side); the same with the drawn cursor; `walk-1` with the mouse at the east edge and
  Ctrl+Down during its inputs (not taken), live after them (the pointer given where it lay: the
  view scrolled to the limit, (26, 9)); `walk-sail` at scale 2 with the drawn cursor. F9 three
  times: drawn. The 13 sequences as recorded, `drawn` the same (the window's changes do not
  touch `sequences`).
- **Measured** there: a frame a median 5 to 7 ms after its time; a frame at an input's time
  (composed once the input came) 37 to 60 ms, the view's composition in this sandbox (30 to
  60 ms for a whole view, the scene and the compositor of M1; a scroll redraws it whole); a walk
  at hero speed 2 frames late as much, its frames due faster than they compose here. An
  incremental scroll (the view moved by whole tiles, only the new strip drawn) would cut the
  input's delay (*provisional*; T4b3 makes the whole view's drawing fast first).
- **On the user's machine** (M2 T4b2: Windows, 2560 × 1440 at 100 %; the cross-built
  `h3-map-view.exe`, 9.0 MB, system DLLs only; `clients/out/win/map-measure.cmd`, five runs,
  the `.cmd` naming `--map` and `--install`, as the exe looks for its data where it was built):
  SDL took Direct3D 11 at scale 2 (1600 × 1200) and WASAPI (48 kHz, 480 frames a buffer).
  `--check`: `walk-1` 203 of 203 frames read back exact, `path-objects` with the user's keys,
  clicks and edge scrolls 345 of 345, each change shown the headless loop's (both runs).
  `walk-1` (vsync off and on): a frame a median 0.4 ms after its time, p95 0.6, the start's
  26 to 32 ms. `path-objects` with the user's input (vsync off): a median 2.6 ms, **p95 99 ms**,
  87 frames passed over in 30 s; a frame at an input's time a median 13.5 ms, p95 66; with
  `--check` (the read-back) a median 32 and 49. The view's composition is the cost: one view
  of `path-objects` (1564 draws) takes 775 million instructions (callgrind, sandbox), 92 % of
  them `draw::flagged` and `draw::shadow_pass` visiting every pixel of every frame, transparent
  ones included, with a division per pixel; a walk's frames are due every 50 ms. **T4b3** makes
  it fast, its frames unchanged. The user, watching and listening: a held direction key walks
  the hero on well after its release (the original's too: MCL-Q10), the keys step through
  obstacles and a click shows no new path (the engine's from M4 and M5), the sound's
  transitions not clean (compared by ear once whole maps load: M4).


### 3.11 The map's sound (M2 T5)

Path read: the terrain music's requests (`music_track_play` 0x59A1E0 and its callers on the map:
the manager's start 0x419990, `hero_select` 0x417B20, `hero_move_step` 0x4805E0, the walk's and
the key's ends) and the music's thread (M2 T6a2: `play_music` 0x59ACB0, `music_thread`
0x59A840, `music_stop_fade` 0x59B080; E17 §8.2 for the rest); the step sounds' loads
(`adventure_manager_start` 0x407474) and plays (0x407CD0, 0x481344, pass 9's 0x47FF88, `hero_walk_end` 0x47F7D0); the
ambient sounds (`ambient_sounds_at` 0x4183D0, `ambient_sound_visit` 0x418C10, `tile_ambient_sound`
0x418620, `sample_control` 0x599F40) and their callers. Not read: the mine record's set-up (its
`abandoned` byte +2 as H3API names it), a network game's turn start (0x419E00: the music and the
ambient sounds again 6 s later, 0x4088F9), the visits', battles' and the computer players' sounds
(M4), the AI's turn music; the sound without the focus (M2 T6a2, the lane's inbox:
`window_procedure` 0x4F7C00 calls `sound_focus_lost` 0x599C40 on losing it, every effect sample
stopped and the music faded out by the stub 0x59A830, and `music_resume` 0x59AC00 on regaining
it, the track asked for again; the effects' return not read).

- **The settings.** Nothing plays with the effects' setting (0x698764) at 0 (`ambient_sounds_at`
  returns before its scan, `sound_volume` gives 0) or the music's (0x698760) at 0 (`play_music`
  returns); a volume v is v × (s + 1) / 10 at a setting s (E17 §8.2). The harness's settings have
  no sound (`clients/capture/setup.sh`), so the original's cues are not recorded (below).
- **The music** (the manager's +0x58: the terrain whose music was asked for last). Asked for by
  the terrain of the tile at the view's middle (the corner plus (9, 8); off the map, tile (0, 0)'s)
  when the map's screen starts (0x419BFD); by the selected hero's tile's when `hero_select` centres
  the view on it (with its flag c: the turn's start, a step's start after a scroll, 0x418104);
  at a step's end by the view's middle's (the hero's new tile: 0x4812C6), each only when that
  terrain differs from +0x58, which it then becomes. `terrain_music_tracks` 0x678330 gives the
  track, `music_track_play` its name (0x684AE8: track 2 Water, 3 Grass, 4 Snow, 5 Swamp, 6 Lava,
  7 Sand, 8 Dirt, 9 Rough, 10 Underground; rock's 0 plays nothing, the music on) through
  `play_music` with a loop count of 0 and the effects kept (below: dropped when that name is
  pending or playing). The walk's and the key's ends ask for +0x58's again (no change).
- **The music's thread** (M2 T6a2; three of the manager's critical sections: +0xC0 the names,
  +0x90 Miles' calls, +0xA8 a thread's whole run). `play_music` (nothing with the music's setting
  at 0) drops a request whose name is the pending one (`music_pending_name` 0x6A3394, 0x59AD0D),
  or the one the thread opened last (`music_playing_name` 0x6A3290) while its stream
  (`music_stream` 0x69FE78) plays (`AIL_stream_status` 4, 0x59AD43 to 0x59ADA6): a fading track
  plays. That name with its stream not playing (one missing, one played once and ended) is asked
  for again once +0xA8 is free (the game's thread waits for it, 0x59AE2B). Any other name becomes
  the pending one (0x59AF1F) and starts a thread of its own (0x59AEFD). A thread enters +0xA8 first
  (0x59A859) and leaves it at its end (0x59ABE7): threads run one after another, and one that finds
  no pending name ends (0x59A883). Else `music_stop_fade` (+0xA8 too): a stream open and not yet
  faded (+0x8C, set when a thread opens one, 0x59A9CF) has its place (`AIL_stream_position`)
  kept under its name *before* its fade (0x59B146 to 0x59B1A8; `music_positions` 0x69FEC0, 0x108
  bytes an entry, one appended for a new name), then fades from its volume (`AIL_stream_volume`
  0x59B1E2: the whole, since a fade-in holds +0xA8) by a tenth every 100 ms (0x59B21B, an f32 sum
  truncated: 114, 101, 88, 76, 63, 50, 38, 25, 12 from 127, `Sleep(100)` between), paused after
  900 ms (0x59B26A). The thread closes it (0x59A8F4), takes the pending name *as it is then*
  (0x59A96A, cleared at 0x59A9A8: the last asked for during the fade), opens it, starts a looping
  one silent where its name's last fade began (0x59AA82) and fades it in (E17 §8.2: 12, 25, …
  114, then 127 after 900 ms) still holding +0xA8 (0x59AB42 to 0x59ABB1); it starts a stream only
  while the game is the active application (`app_active`, 0x59AA15). So a track asked for
  during a fade-in waits for its end, then the new track fades out from the whole; one asked for
  during a fade-out replaces the pending one; and the old track asked for again during its own
  fade-out is dropped: grass, dirt and grass again within 900 ms keeps Dirt playing on grass
  until the music's terrain next changes (**MCL-Q12**). **Built at T6b2b** (the user's answer,
  `h3_ui::music`'s filter, `h3_map_view::music`'s until M3 T1a; the original's behind `--bugs
  original`): the client drops the track opened last only while nothing else is pending; during its own fade-out it becomes the
  pending one (it comes back where its fade began, after the fade); during its fade-in or while
  it is opened (the same slip a fade-in later: grass, dirt during Grass's fade-in, grass again;
  *provisional* at T6b2b, confirmed by the user at M3 T0) the pending one is dropped and it plays
  on, the thread waiting finding no pending name (0x59A883). The fades run on the thread's real time,
  not the game's clock. The place is Miles' stream position, an offset in the file: whether it
  is what is heard or Miles' read point is Miles' own (not read; the viewer keeps what is heard).
- **The step sounds.** `horse00.wav` to `horse10.wav` loaded into the manager's +0x360 to +0x388
  (0x40747A, `horse%02d.wav`): by the terrain 0 to 9, and +0x388 for a hero flying (its Fly
  spell's level +0x112 not −1, or Angel Wings, artifact 72); a hero in a boat (+0x105 bit 18)
  takes the tile's terrain's, the water's (0x481351, 0x407CCB). Each plays looping (+0x30 = 0)
  at its loader's volume, 127, in category 0 (sample handle 0, E17 §8.2). The path's walk starts
  the start tile's at once (0x407D03: `step_sound_playing` 0x6968E0). A step's end changes it only
  where the music's terrain changes (0x4812D9 jumps past both): the new tile's plays at once when
  the lifted hero's frame +0x200 is 0 (the one playing stopped), else waits in `step_sound_next`
  0x6968E4 for pass 9's step of the frame to 0 (0x47FF88). The walk's last step stops it first
  (0x481216, the frame 0 then, so a new terrain's starts at once) and `hero_walk_end` stops it
  again (0x47F825); a key's step (no `hero_move_loop`) starts none but a new terrain's, stopped
  at its end. So a walk on one terrain plays one loop from its first step to its end, and the
  direction keys' steps play none (T4b2: the manager's +0x360 to +0x388 are read nowhere else,
  `exe.py grep`). `Heroes3.snd` also holds `HORSE20` to `HORSE27` and `HORSE29` (none for 28, the
  water's index: perhaps the roads' sounds, *inferred*), longer than their 00 to 09; the
  executable's only `horse` string is the loader's, so they never play (**MCL-Q11**, the user at
  T4b3: "a few terrain-specific samples which the original doesn't seem to play").
- **The ambient sounds** (`ambient_sounds_at`, this = the manager; a tile and a stop flag): four
  slots at +0x228 (8 bytes each: a sound's index, −1 none, and its distance, 127 none), the
  sounds loaded on demand at +0x248 (70 pointers), +0x224 a bit set of the sounds found. Called
  with the view's middle: by the map's start (0x419C22, stop 1), by `hero_select` whatever its
  flags (0x4180FF, stop 1: the turn's start, the walk's lift after a scroll, a step's), by each
  step's end (0x48141B, stop 0); the scroll calls neither it nor the music (`view_scroll`
  0x4195C0). Its run:
  1. each slot with a sound: stopped and emptied with the stop flag; its distance 127;
  2. with the effects on and a tile, +0x224 = 0, then two passes; each visits the middle at
     distance 0, then the rings at Chebyshev distance 1 to 3, each ring's 8 d tiles by i from 0
     to 2 d − 1 four at a time: the top row's (x − d + i, y − d), the right column's (x + d, y − d
     + i), the bottom row's (x + d − i, y + d), the left column's (x − d, y + d − i);
  3. a visit (0x418C10) of a tile on the map with a sound s (below): a slot holding s takes the
     smaller distance and sets +0x224's bit 1 << s (on x86 the shift's count is s mod 32); in the
     first pass nothing else; in the second the slot of the greatest distance above this one (the
     first such) is taken: its sound stopped, s at this distance, loaded (`wav_load` of
     `ambient_loop_names` 0x65F794), played looping in category 3 (the 8 handles 6 to 13) at
     `ambient_volumes` 0x63A64C[distance] (32, 28, 20, 10 for 0 to 3), and +0x224 ^= 1 << s;
  4. each slot then: a distance above 5 (not found) stopped and emptied; a sound whose bit is set
     takes `ambient_volumes`[its distance] (`sample_control` with 100 → `AIL_set_sample_volume`).
  So at most four loops, the nearest by their tiles; kept loops change only their volume as the
  view moves, unless the stop flag restarts them all. With the shift's count taken mod 32, two
  sounds 32 apart share a bit: one's XOR in the second pass clears the other's, which then keeps
  its earlier volume (**MCL-Q8**). **Built at T6b2b** (the user's answer): the client keeps a bit
  for each of the 70 loops (`sound`'s set in 128 bits), so each loop found takes its distance's
  volume; the original's 32 behind `--bugs original`.
- **A tile's sound** (`tile_ambient_sound` 0x418620, on the tile's record: §2.1, the E08 survey's
  §2.5 for which object a tile records): water (terrain 8) of a picture below 21 (the shore's,
  one more than the coast's 20: **MCL-Q9**; built at M3 T0, the user's answer: the client's the
  coast's water, below 20, the original's 21 behind `--bugs original`, `TileSounds::build`)
  `loopocea` (69), before any object; else on an entrance tile (+0xD bit 0x10) by the class
  +0x1E as the game loads it (`object_class_values` 0x63A6E4: 219 as 33, 220 as 53, 221 as 99,
  223 as 21, 230 as 46, 165–189 as 114–138, 190–205 as 143–161) and the subclass +0x22: the
  table's `classes` (`clients/map/assets/base.toml`, `[map.sound]`); a creature bank (16), the
  fourth dwelling (20) and a garrison (33) by subclass; a dwelling (17) by its creature
  (`dwelling_creatures` 0x63D570[subclass]), `LoopSwor` for one the switch lacks; a mine (53)
  `LoopCave` when abandoned (H3API's +2: the map's 220 or subclass 7, *inferred*), else by its
  type (+1, the subclass); without an entrance a volcano (158) `LoopVolc`, and a tile of class 0
  the special ground's (`tile_special_ground` 0x4FCE20: the first of 21, 46, 222, 224 to 229 and
  231 among its objects from the top: 21 `loopcurs`, 46 `LoopMagi`, the others none). A hero's
  tile (class 34: a hero standing; the lifted one restores the class under it, 0x4D7746) and
  every other class has none.
- **The viewer** (*provisional*): `h3_map_view::sound` holds the tiles' sounds (`TileSounds`,
  from the art, the live part, the draw lists and the tables: the class a tile records by
  0x505610's walks) and the original's state (`Sound`: +0x58, the slots, the step sound playing
  and queued); the timeline's loop drives it at the moments above and gives its cues (`Cue`:
  the music asked for, a step sound started or stopped, a slot's loop started, stopped or its
  volume) with their milliseconds. The window plays them (below); `sequences` does not write
  them (no recording to compare with). A hero flies in no situation (M4: the engine's).
- **The window** (`audio`, *provisional*; E17 §8.2's way): the WAVs the tables name decoded when
  the map loads, a track on a thread of its own when first asked for (the map's first before
  the window opens); one stream for the music, one for the step sound, one per ambient slot;
  the volumes as SDL gains of v / 127 (both settings at their highest). The music (M2 T6a2):
  `h3_ui::music` (`h3_map_view::music` until M3 T1a) models the thread above on a clock of the
  frames the device has played (`Music`: the pending and playing names, the stream opening, fading in, playing or fading out,
  the places; `Queue`: the model at the frames heard and a copy at the frames queued, a second
  ahead), its runs' samples scaled by their volume; a request lands at the frames heard and,
  taken, takes back what is queued (the stream cleared, queued again from there), so the fades
  follow the device's time, as the original's thread follows real time. A track still being
  decoded holds the music (the original opens its file at once; a terrain track decodes well
  within a fade-out), one not of 44.1 kHz stereo is refused (the nine terrain tracks are). F2 and
  F3 switch the music and the effects (their gains held at 0, the loops running on), `--mute`
  plays nothing, `--cues` writes each cue played.
- **Checked** (Xvfb, SDL's `disk` driver writing the mix; the tracks decoded by `ffmpeg` and
  aligned with the mix, correlation 1.0): `objects-myth` the Dirt track fading in by 100 ms steps
  to its whole after 900 ms (each step's gain measured on the samples); `seq-walk` driven by
  `xdotool` (three steps north-west and one west onto the dirt patch): the Grass track's fade-out
  114 … 12 by 100 ms steps, then the Dirt track from its start fading in, sample-exact; the step
  sound's beats from its cue to its stop (`walk-follow`); the cues of the shore (`walk-sail`:
  `horse08` sailing, `loopocea` restarted by the lift), the volcano and medusas
  (`objects-flat`), the gold and gem mines (`owners-objects`); every frame read back exact and
  every change shown the headless loop's in each run.
  M2 T6a2, the music on the model (the same way; the mix located in the tracks by normalised
  cross-correlation, 100 ms at a time): `seq-walk` onto the dirt patch and back 326 ms later:
  Grass faded out, Dirt from its start faded in and playing on (the second request dropped);
  back 1 320 ms later, during Dirt's fade-in: its fade-in ended, its fade-out from 114 at once,
  then Grass where its fade-out began, fading in; every window at the whole volume correlation
  1.0000.

### 3.12 The view drawn fast (M2 T4b3)

No reading; the frames as before, pixel for pixel (*provisional* in what follows).

- **The drawers** (`h3_map_view::draw`): a frame's pixels go row by row: a row off the canvas or
  outside the clip and the screen is passed over, the row's first and last columns inside them
  worked out once, the screen's row (`Screen::pixels_mut`, `h3-render`'s, additive) walked
  forwards or, mirrored, backwards beside the frame's indices and runs, each drawer's own test per
  pixel inlined; a frame whose runs end early (only a test's) is padded with literal ones.
- **The composition** (`compose`): the frame's picture drawn from its rows in the viewer's
  colours with no copy of it (the 480 000 pixels before were cloned and drawn through the
  general blitter's division per pixel); a DEF's cycled palette kept by its name as the scene
  spells it (no upper-cased copy a piece); the flag palette's colours once a scene; the batch's
  names looked up as they are when they hold no lower-case letter.
- **The pictures** (`paint`): every asset a view of the map draws at 0, each level scanned view
  by view, decoded when the map loads (a path's arrows shown later are still decoded when first
  drawn).
- **Measured.** Callgrind (sandbox, `render` of `path-objects`): the composition 775 million
  instructions before, 24.6 million after (31 times fewer; `draw::flagged` 392 → 8,
  `draw::shadow_pass` 326 → 9). The window reports how long each frame took to make (the view,
  the cursor, the widening to 32 bits): in the sandbox a median 5.2 to 5.7 ms, p95 9. On the
  user's machine (`map-measure.cmd` again): a frame made in a median 4.0 to 5.8 ms, p95 4.5 to 7.9,
  at most 10.7; `path-objects` with the user's input a frame a median 0.6 ms after its time, p95
  8.2, **none passed over** (87 before), an input's frame a median 7.8 ms (13.5); `walk-1` as
  before (median 0.5, p95 1.6). Every frame read back exact (162, 393), every change the headless
  loop's.
- **Left** (the user: "it will do for now, but we should check back in at some point"): a frame
  of a near-empty view still takes about 4 ms on the user's machine: the frame picture's 480 000
  pixels, the terrain's tiles, the widening of 480 000 pixels to 32 bits, the painter's two
  copies of the screen, the scene built afresh; the objects' frames are still visited pixel by
  pixel, transparent ones included. Spans of a frame's drawn pixels made once, the frame picture
  converted once a viewer, the screen not copied, and a scroll or a walk redrawing only what
  moved are the next steps (the queue's inbox).

## 4. The adventure screen (M3, from T2a, 2026-10-28)

### 4.1 The dialog at a map's start (M3 T2a)

Read: `adventure_dialog_create` 0x401510 in full, `adventure_full_update` 0x417420's panel calls,
the resource bar's constructor 0x558BA0, and every site that sets a button's state (below);
checked against the running original's dialog (`h3mem.dialog_items` on `heroes-objects` and
`path-objects`: every item's id, box and state as read). *Provisional* where marked.

- **The dialog** (the manager's +0x44, H3API's `H3AdventureMgrDlg`; vtable 0x63A5E4): the base
  dialog at (0, 0), 800 × 600 (0x5FE9F0 with flags 1), its items added in this order (0x402157:
  `AddItem` with -1, each in turn; draw order, E17-design §9.7). Areas (0x44FF10: draw nothing):
  0 the map (8, 8, 592 × 544; +0x50), 1 the minimap (630, 26, 144 × 144; +0x4C), 2 the status
  window (605, 389, 188 × 182). Buttons (0x455EF0: frame 0, click frame 1, flags 2; the hotkey a
  scan code into +0x48, 0x404200): 3 the kingdom overview `iam002.def` (679, 196; K 0x25), 4 the
  underground `iam010.def` (711, 196; U 0x16), 5 the quest log `iam004.def` (679, 228; Q 0x10),
  6 sleep `iam005.def` (711, 228; Z 0x2C), 7 move hero `iam006.def` (679, 260; M 0x32), 8 cast a
  spell `iam007.def` (711, 260; C 0x2E), 9 the adventure options `iam008.def` (679, 292; A 0x1E),
  10 the system options `iam009.def` (711, 292; O 0x18), each 32 × 32; 11 next hero `iam000.def`
  (679, 324; H 0x23) and 12 end turn `iam001.def` (679, 356; E 0x12), 64 × 32; 13 and 14 the hero
  list's arrows `iam012.def` (609, 196) and `iam013.def` (609, 372), 64 × 16. The hero list: five
  pictures without a picture (0x4502D0, flags 0x800) at (617, 212 + 32 i), 48 × 32, ids 15 to 19
  (+0x70: the portraits, `hpsxxx.pcx` in an empty slot, 0x403662) and five more there, ids 39 to
  43 (+0x84: the selection's frame `hpsyyy.pcx`, 0x4033D7); DEF items (0x4EA720, flags 0x10) of
  `imobil.def` at (610, 213 + 32 i), 8 × 32, ids 20 to 24, and `imana.def` at (666, 213 + 32 i),
  ids 25 to 29. The town list: its arrows `iam014.def` (747, 196) and `iam015.def` (747, 372),
  48 × 16, ids 30 and 31; DEF items of `itpa.def` at (747, 212 + 32 i), 48 × 32, ids 32 to 36. Then
  the status bar 200 (0x5BC760: `AdRollvr.pcx` behind `smalfont.fnt`, colour 1, centred, at (8,
  556), 592 × 18; +0x60), a text 37 (0x5BC280: `medfont.fnt` at (54, 100), 520 × 440, empty;
  +0x54) and the chat's edit 38 over the status bar (0x5541A0; +0x58; draws nothing while not
  editing, not read). The status window's panel (+0x98) is built later (0x415DE0: a hero's, a
  town's, the kingdom's; T5); the resource bar is a panel of its own (+0x5C, 0x558BA0): at (3,
  575), 794 × 22, its picture 1000 `aresbar.pcx` from its corner in the viewer's colours
  (0x450520), the seven amounts 1001 to 1007 at (37 + 84 i, 3), 50 × 18, and the date 1008 at
  (607, 3), 180 × 18 (texts in `smalfont.fnt`, T5), and seven areas 1009 to 1015 for the hints.
- **A full update** (0x417420, after `AdvMap.pcx`): the buttons 3 to 12 in the viewer's colours
  (0x403F60: 0x4569E0 puts the players' palette's 32 entries of the viewer over the DEF's
  224–255), the hero list (0x4032E0) and the town list (0x403420) rebuilt, the quest log's state
  (0x4039B0), the status window chosen (0x415DE0), the resource bar (0x403F00), the dialog's items
  redrawn (vtable +0x14 with the ids −65535 to 65535: all, in order), the selection's frames
  (0x4038C0); then the view and the minimap. Neither the lists' arrows nor the status bar take the
  viewer's colours.
- **The buttons' states** at the human player's turn (a state's bit 8 or 0x20 draws the disabled
  frame 2, E17-design §9.7): the kingdom overview, both options and end turn enabled; the
  underground disabled on a map of one level (`adventure_manager_start` 0x4070ED: state 8), its DEF
  `iam010.def` on the surface and `iam003.def` underground (0x403C40, table 0x65F22C; the view's
  level, then the viewer's colours again); the quest log disabled (0x4039B0: its vtable +0x24,
  state 0x20) unless a seer hut's or quest guard's quest (game +0x1FBD4, +0x1FBE4) was visited by
  the viewer; sleep (0x403BA0) and cast a spell (0x403BF0) enabled with a hero selected, disabled
  with a town selected (`town_select` 0x417830), sleep's DEF `iam011.def` while the hero sleeps
  (+0x11C; 0x403CC0, table 0x65F238, the hotkey W 0x11 instead); move hero enabled when the
  selected hero's path has a green arrow, a step it pays today (`make_hero_path` 0x418DD0 with its
  third argument: 0x4191A2, from a click on a tile `tile_click_path` 0x40AA17, a hero's selection
  0x417FE2), disabled without a destination (0x418EB7) or a path (0x4191ED), with a town selected
  and at a walk's start (0x407E2C, a key's step 0x408F0B); next hero enabled when a
  hero of the player's is awake and can still move (`next_hero_find` 0x4BAA40: from the one after
  the selected, round to it; `hero_can_move` 0x4E5F30: its points at least the cheapest step from
  its tile, 0x4B1880), set at the view's entry (0x419C53), after 0x40EC90 rebuilds a path (0x40F208)
  and at a walk's end when the hero cannot move on (0x4081C4); the hero list's up arrow disabled at its top
  (+0x64 0), its down arrow when the list has no more than five heroes below the top (the player's
  +0x1 heroes, 0x4032E0), the town list's the same (+0x68, the player's +0x3E towns, 0x403420).
  A change is sent with the state 0x4008 or 0x4000: the item redrawn and its rectangle shown at
  once (0x602370 through the window manager for move hero; 0x5FEED0, 0x5FEF60 for the rest).
  VCMI 1.7.5 (`client/adventureMap/AdventureMapShortcuts.cpp`) agrees on each:
  `optionCanToggleLevel` (two levels), `optionCanViewQuests` (quests not empty),
  `optionHeroSelected` (sleep, cast), `optionHeroCanMove` (a path whose next node is this turn's),
  `optionHasNextHero` (a next wandering hero), the rest `optionInMapView`.
- **Seen in the sequences** (M3 T2a's recordings, `Mem.buttons` every millisecond; the reading
  above leaves the order of these messages open, so the timeline follows the recordings,
  *provisional*): a path's walk keeps move hero as the click set it (the start's disable is not
  seen) until its end, which turns it off on the destination (the path cleared) or sets it by the
  rest's green arrows; a key's step turns it on when it lifts a hero not lifted (the selection's
  path, the step's own) and off once the hero is lifted; next hero turns off at a walk's end
  that leaves its only hero unable to move (`walk-points`). A state the original set before the
  harness wrote a hero's points stays as set (`walk-sail`: next hero off at 0 with 1 500 points):
  the live part carries the states memory holds (`buttons`).
- **Seen** (the captures): the disabled buttons show frame 2 (a blank red plate where
  `AdvMap.pcx` paints the enabled icon), the list arrows' frame 2 a plain plate; the cursor
  parked at (700, 300) is drawn over the adventure options' button (the arrow, frame 0), and the
  status bar shows that button's hint (T6).
- **Built** (*provisional*): `adventure.toml`'s `[dialog]` (h3_ui::ui's format) and
  `[resource_bar]`; `h3_map_view::panels` turns the live part's `kingdom` (the viewer's heroes in
  the list's order, each asleep or not and able to move or not, its towns, the one selected, the
  lists' tops, whether it has a quest), its `buttons` (move hero's and next hero's states, as the
  original or the timeline last set them) and the view's level into the items' states, DEFs and
  colours; the scene draws `AdvMap.pcx`, the dialog's items, the resource bar's picture, the view,
  then (a still) the cursor at the live part's pointer. Not drawn yet: the lists' contents (T4),
  the minimap (T3), the status window, the amounts and the date (T5), the hints (T6):
  `h3map.py`'s `panels` mask keeps their rectangles.

### 4.2 The frame made once (M3 T2b1)

No reading; every frame as before, pixel for pixel (*provisional* in what follows). The user's
asks at the cut (2026-10-28): a spatial structure for the draw objects (a jump to a town or
anywhere on the map, HotA's 252 × 252 maps and larger), the widening computed once.

- **Measured before** (callgrind, the window's frames on `path-objects`, 111 frames): 101 million
  instructions a frame: the widening to 32 bits 63 (`PixelFormat::unpack`'s per-channel loops,
  pixel by pixel), the composition 28.5 (the frame picture, the dialog's items and the resource
  bar about 9 of it; the view's drawers 19), the scene 7.3 (each object's shape found by its
  DEF's name for every piece, the draw lists built over the whole level), the painter's two
  copies of the screen 1.3. The sandbox: a 144 × 144 map 3.5 ms a frame more than `path-objects`.
  The user's machine (`map-measure-t2b-before.txt`): a frame made in a median 4.2 ms on `walk-1`,
  3.3 (p95 11.3) on *Tale of two lands*, 3.3 (p95 7.3) on `path-objects` with the user's input.
- **The widening** (`h3_render::screen::Widening`): every pixel of a format widened once, a table
  of 65 536 entries (256 KiB), `Screen::xrgb`'s values; `widen` into a kept vector, `widen_onto`
  a screen onto a part of a frame. The window makes each frame into a vector a frame no longer
  shown gave back (`Maker`), none allocated afresh.
- **The composer** (`compose::Composer`, the painter's): the scene's leading draws that do not
  move with the view (the frame's picture, the dialog's items and the resource bar) are drawn on
  black once as the background while they stay the same (they change with the buttons' states:
  at a walk's start and end, a selection); each scene restores from it the rectangle its other
  draws and the last scene's cover (the view's clip and the gems': (6, 6) to (602, 554)) and draws
  them over it. Each DEF's palette is kept for its cycles' steps (made again when they step), its
  sprite and palette looked up once a scene by the name as spelled. `compose` is a new composer's
  first scene.
- **The spatial index** (`scene::TileIndex`): a level's draw lists in a dense grid of its tiles
  (the map is a bounded grid: a tile's list at once, whatever the map's size, a perfect hash) and
  each listed object's look (its DEF, shape, flatness, flag's entry and phase), worked out once,
  the level's map-wide checks (every listed object's shape) made as it is built. `scene_in`
  visits only the view's tiles: a jump costs a scroll's frame, a 252 × 252 map a 36 × 36 one's.
  `scene` builds the view's level's index and calls it. The painter builds every level's at the
  map's load; it holds while the live part's objects stay as they were (their pictures, owners,
  phases and whether they stand: no draw changes them before M4, which builds it again or
  updates a tile's list).
- **The painter and the window:** the view drawn into the composer's frame, no copy of it kept;
  a frame is that frame widened, then the cursor's rectangle cut out, the cursor drawn on it and
  widened over the frame (`Cursor::rect`, `Screen::cut`). A scene's names are decoded only when
  a spelling is new (`batch::spelled`). The shadows' masks are worked out once a draw.
  `--check` also compares each frame made with the screen's own pixels widened one by one (the
  line `widened`).
- **Measured after:** callgrind on `path-objects` 25.2 million instructions a frame (101): the
  view's drawers 16 (the shadow pass 6.5, the flagged drawer 6.3, the raw one 3.4), the widening
  3.9, the scene 2.3. The sandbox's medians: `walk-1` 6.4 → 1.3 ms, `path-objects` 10.8 → 4.5,
  *Tale of two lands* 14.3 → 4.2 (the map's size no longer counts). The user's machine
  (`map-measure-t2b1.txt`): a frame made in a median 0.7 ms on `walk-1` (4.2; p95 0.9 to 1.0,
  4.5 to 4.8), 2.3 on *Tale of two lands* (3.3; p95 2.7, 11.3), 1.7 and 0.2 on `path-objects`
  with the user's input (3.4 and 3.3; p95 2.9 and 2.5, 7.1 and 7.3); an input's frame shown a
  median 3.5 ms after its time (8.8); every frame read back exact and widened as the screen's own
  (1 051 on `path-objects`).
- **Left** (T2b2): the drawers visit every pixel of a piece, transparent ones included; every
  frame draws the whole view and widens and uploads the whole screen, though an idle frame changes
  only the animated objects and the cycling water and a scroll moves what it keeps.

### 4.3 A frame redrawing only what changed (M3 T2b2)

No reading; every frame as before, pixel for pixel (*provisional* in what follows). The user's ask
at T2b's cut: draw efficiently whatever moves, the draw objects found by T2b1's spatial index; T2b2
kept whole ("no cut", 2026-10-28).

- **Measured before** (T2b1's build, the sandbox): callgrind on the window's frames 25.1 million
  instructions a frame on `path-objects` standing, 10.1 on `walk-1` (§4.2: the view's drawers 16
  of the 25, every pixel of a piece visited, the transparent ones too); every frame drew the whole
  view, widened the whole screen and uploaded it to the texture.
- **The spans** (`draw::Spans`): each frame's rows as spans of literal pixels and of runs of one
  index, worked out once as its DEF is decoded (`Batch::drawable` gives a frame with its spans),
  the runs of index 0 left out (no drawer draws them); each drawer visits only its spans, cut to
  the canvas, the clip and the screen. The gems go through the raw drawer (the plain drawer with
  runs skipped draws their frames the same), so that a cell can cut them.
- **The cells** (`compose::Composer`): of the draws over the background, each has its rectangle
  (a piece's clip, a gem's canvas). The view's 32 × 32 cells (their corners at the view's origin
  plus whole tiles, `Scene::view`'s `ViewPlace`: the clip, the origin and the tile; a scene
  without one at (0, 0)) cover this scene's rectangles and the last's. A cell is left as it is when
  its draws (each draw whose rectangle meets it, in order) are the last scene's and their DEFs'
  palettes cycle the same; the others, merged into rectangles (each row's runs, a run below one of
  the same columns joined), are restored from the background and drawn again, each draw cut to
  them. Exact by construction: every drawer puts a pixel from the screen's pixel there and the draws
  over it. A new flag palette, a frame's picture or a dialog's item among the view's draws, or a
  new background (a button's state: a walk's start and end) draw everything again.
- **The move:** when the view's origin moved (a scroll, a walk's slide; the same clip and tile, a
  move smaller than the clip) and the background is one colour across the clip (the black of
  `AdvMap.pcx` there; only then is a moved pixel of the background the background), the clip's
  pixels move by as much first, and each cell wholly inside what the move keeps is compared with
  the last scene's draws moved (the minimap's too: where it met the clip its pixels moved), each
  cell clear of the clip with them where they were (E24 M3 T7's review, F2-3); a cell partly kept
  (the strip it brings in, the gems' corners) is drawn again. A jump nearer than the clip's size
  (a minimap's click, next hero, a town chosen: up to 18 columns and 16 rows) is such a move; one
  as far as the clip or farther, or onto another level's background, draws the whole view (F2-4).
- **What changed, widened and uploaded:** the composer reports the rectangles a scene changed
  (`Composer::damage`); the painter numbers each composition and keeps the last 64's
  (`damage::History`). A frame widened (the painter's `Widened`) knows the composition it holds
  and its cursor's rectangle: the window's spare frames are widened again only where the
  compositions since changed and where both cursors lie (`Widening::widen_rect`), whole when the
  history no longer reaches. The texture likewise holds the frame last uploaded: a frame shown
  uploads only what differs from it (`Window::present_part`: `SDL_UpdateTexture` a rectangle at a
  time; past 64 rectangles their bounding one), the whole frame again after the window asked for
  a redraw (its contents may be lost).
- **The names:** the painter no longer collects a scene's names each frame (T2b1's `spelled`);
  an asset the preload did not decode (a path's arrows shown later, an object's other picture) is
  decoded when the composer finds it missing, and the scene drawn again.
- **The check:** `--check`'s `afresh` line (T2b1's `widened`) compares every frame made with the
  same frame composed afresh and widened pixel by pixel; the read-back checks the texture's
  uploads. The timing line says how much went to the texture (`uploaded`).
- **Measured after** (the sandbox; Xvfb's software renderer): callgrind 25.1 → 5.6 million
  instructions a frame on `path-objects` standing (the scene 2.3, the composer 2.9: its drawers
  1.0, the cells' lists and comparisons about 1.2; the widening 0.35), 10.1 → 3.2 on `walk-1`. A
  frame made in a median 0.9 → 0.3 ms on `walk-1` (25 % of the pixels uploaded), 4.0 → 1.0 on
  `path-objects` standing (5.5 %), 3.2 → 1.3 on *Tale of two lands* standing (11 %: its water
  cycles), 1.4 → 0.6 and 1.9 → 1.5 on them with input (`xdotool`: 9 scrolls, 37 steps, 4 clicks;
  29 % and 52 %).
- **The user's machine** (`map-measure-t2b1.txt` → `map-measure-t2b2.txt`, Direct3D 11, 1600 ×
  1200): a frame made in a median 0.7 → 0.2 ms on `walk-1` (24.9 % of the pixels uploaded), 2.3 →
  0.9 on *Tale of two lands* (p95 2.7 → 0.9; 11.1 %), 0.2 → 0.0 on `path-objects` with the user's
  input (p95 2.5 → 1.5; 54 %; the check's run 1.7 → 0.3); every frame read back exact, made as the
  same frame composed afresh, and shown as the headless loop's.
- **Left:** the scene built afresh each frame (2.3 million instructions, about half of what a
  standing frame costs now; its draws' names are strings, a few thousand allocations a frame); a
  button's change (a walk's start and end) draws the background and the whole view again; M4's
  changes to the objects (the tile index again, §4.2; the cells compare whatever the scene draws).

### 4.4 The minimap (M3 T3a)

Read: `minimap_draw` 0x412C40 in full but its view-world and network branches,
`tile_object_entrance` 0x4FCAA0, the arguments of three callers (`adventure_full_update`
0x41753A and `hero_select` 0x418046: the view's corner +0xE4, then 0, 1, 0, 0, 0; `view_scroll`
0x41973E: the corner, then 1, 1, 0, 0, 0, which T3a had as the others'), and `radar.def`'s load
(0x40742B into the manager's +0xC8). Its callers and when each draws it again: T3b, below.

- **The call** (thiscall on the manager, six arguments): the view's corner as a packed tile (x and
  y signed 10 bits, the level bit 26), `show` (the area shown at once, `screen_show_rect`
  0x602BD0), a third never read, and three reveals that draw a tile of class 53 (mines), 34
  (heroes) or 98 (towns) unexplored (the spells' view of the world: 0 at the callers read). It
  returns at once during a computer's turn outside a network game (`player_is_human` 0x4BADA0 of
  the current player, `remote_turn` 0x691209); the network branch is not read.
- **The area:** the dialog's area 1 (+0x44, its +0x4C: x +0x18, y +0x1A, width +0x1C, height
  +0x1E: (630, 26), 144 × 144), written straight into the back buffer.
- **A tile's colour**, row by row from the top, each row's tiles from the left (the map's width a
  row, its height rows): black (0) when the viewer has not explored it (`viewing_player_bit`
  0x69CCBC in `tile_vision_word` 0x4F79B0's low byte) or while the covered view (0x699538) is
  set; else the terrain's open colour, its DEF's (+0x60 + 4 t) 16-bit palette (+0x20) entry 8
  (+0x2C: the colours start at +0x1C; 0x412F6C), then the first that applies:
  - the tile of the screen's player's selected hero (`game_screen_player` 0x4CE9B0, +0x4; on the view's
    level): game_palette16's entry 64 + the hero's owner (+0x22), as the flags' (§2.9);
  - a hero's tile (class 34 with the entrance bit +0xD 0x10, which `hero_show` sets with the
    class): entry 64 + its owner (game +0x4DF18 by the tile's word, the hero);
  - by `tile_object_class` 0x4FCBD0 (a hero's tile the class under it; the switch 0x412FF0, its
    table 0x413670 indexed by the class less 17): the dwellings 17 and 20, a garrison 33, a
    lighthouse 42 and a mine 53, a shipyard 87 and a town 98, where the tile is blocked or an
    entrance (+0xC bit 0x40 clear or +0xD 0x10 set): entry 64 + the owner of the object recorded
    on the entrance tile `tile_object_entrance` gives (`tile_object_setup` 0x4FCC30, its record's
    owner as `tile_object_owner` 0x40FD20 reads it), 63 with none; the terrain's colour without
    an entrance tile;
  - 21 decorations (116, 118, 119, 121, 123, 126, 128, 131, 133, 134, 135, 137, 148, 149, 152,
    153, 154, 155, 158, 159, 160: cacti, craters, dead trees, frozen and other lakes, hills, lava
    lakes, mandrakes, mounds, mountains, the trees, dunes and pits, stalagmites, stumps, tar pits,
    volcanoes; not the brush, flowers, kelp, logs, moss, rocks or skulls) on a blocked tile (+0xC
    bit 0x40 clear): the terrain's blocked colour, entry 9 (+0x2E);
  - every other class (none, a boat, a monster, a pile, the other decorations): the open colour.

  A tile records a blocking object without an entrance only through 0x505610's two blocking walks
  (§2.5 of `rules/surveys/E08-objects.md`), which clear the bit, so an owned object's tiles all
  take its owner's colour and a listed decoration's its terrain's blocked one (but the hole's,
  124, which the fourth walk records unblocked and the list leaves out). The ten terrains' entries
  8 and 9 are VCMI's `minimapUnblocked` and `minimapBlocked` (`config/terrains.json`) to within
  the 5-6-5 rounding: water's blocked colour is not VCMI's (the original's entry 9, (0, 41, 108),
  never drawn: no listed decoration stands on water).
- **The pixels** by the map's height (`map_height` 0x6783CC; the jump tables 0x4135D0 and
  0x413700 indexed by the height less 36): 36 four by four a tile, 72 two by two, 108 the columns
  2, 1, 1 and the rows 1, 1, 2 over and over (two counters: the column's carried from tile to tile,
  the row's stepped before its row is drawn), 144 one pixel; any other height draws no tile (the
  box still drawn). A row's pointer steps by the rows its tiles took.
- **The box:** `radar.def` (+0xC8), group 0, its frame by the height: 36 frame 4 at the scale 4.0,
  72 frame 3 at 2.0, 108 frame 2 at 1.33 (the f32 0x3FAA3D71), any other frame 1 at 1.0. Its
  place: x = 630 + trunc(vx × s) for the view's corner vx ≥ 0 (`fild`, `fmul`, `fadd` of the
  area's x, `fstp` to an f32, `crt_ftol` 0x6179D4), else 630 with its canvas cut from column
  trunc(−vx × s); y the same. Drawn through `def_draw_button_frame` 0x47BF00 (the plain drawer,
  runs skipped) with the width the DEF's (+0x30: 148) less the columns cut, less what lies past
  the area's right edge (x + 148 always does: 774 − x − the columns cut), the height likewise
  (+0x34: 132; cut at the area's bottom only past it). The frames: 19 × 17, 25 × 23, 38 × 34
  and 76 × 68 at their canvas's corner (frame 1 one pixel a tile: the view's 18.5 × 17 tiles
  rounded up). The x87's roundings of a product with 1.33 could carry it across an integer only
  with its fraction within 2^-14 of the next; none comes within 2^-10 for a corner of −10 to 255
  (a test checks), so the client truncates the exact product of the f32's bits.
- **The view-world dialog** (`view_world_open` 0x6AAC3C, inferred): the frames 5 to 13 by its
  scale 0x68C6B8 (16.0, 11.84, 7.68) and with one of them no box; the spells' view (M4 or later).
- **Built** (*provisional*): `h3_map_view::record`, the object a tile records (0x505610's walks,
  M2 T5's, now shared by the sound and the minimap; the tables' `[map.records]`, moved out of
  `[map.sound]`); `h3_map_view::minimap` with the tables' `[map.minimap]` (the palette entries,
  the owned and blocking classes, each size's columns, rows, frame and scale by the f32's bits),
  a level's `Base` built with its `TileIndex` (each tile's colour by its terrain and record: an
  owned class blocked or an entrance its owner's, a listed class blocked the blocked colour),
  `Base::tiles` each scene (the unexplored tiles black, every hero on the level in its owner's
  colour: the selected hero's rule and a standing hero's give the same) and `Base::radar` (the
  exact product, design above). The scene's draws `Minimap` and `Radar` after the gems; the
  composer fills each tile's rectangle (a terrain's colours from its DEF's palette as the scene
  cycles it, an owner's from the flag palette) and draws the box through the raw drawer cut as
  0x47BF00 cuts it (the cut columns taken once more when the box passes the area's right edge:
  `774 − x − cut`; no frame reaches it). Its cells compare them as draws that stay: the same only
  while the view does not move. An owned object without an entrance on the map: its owner's
  colour (MCL-Q4's answer for its flags), the terrain's under `--bugs original`. Each scene draws
  the minimap as it was last drawn (T3b, below).
- **The kept frame** (T2b2's composer): the minimap's draws stay where they are when the view
  moves (compared unmoved, their last rectangles unmoved), a cell clear of the view's clip keeps
  its pixels through a move, a terrain's palette step counts for the minimap only where a cycle
  rotates its entries (none does: 8 and 9 lie below every range), and its draw's comparison,
  which meets some 25 cells, is made once a scene. Measured (the sandbox, `--measure 20`, `master`
  against T3a): a frame made in a median 0.5 and 0.5 ms on `walk-1`, 1.0 and 1.0 on
  `path-objects`, 1.4 and 1.5 on *Tale of two lands*; uploaded 24.9 → 25.5 % (the minimap at a
  step), 5.2 and 5.2 %, 11.1 → 11.2 %. `Base::tiles` (the explored tiles and the heroes, each
  scene) costs some 36 000 instructions a frame on a 36-tile map, about 0.6 million on a 144-tile
  one: gone with T3b, which makes the tiles only when the original draws them.
- **When it is drawn again** (M3 T3b): 13 call sites in 11 functions, and 20 in 14 more through
  `minimap_redraw` 0x413790 (the manager's corner and its own five arguments). Its second
  argument shows the area at once; `hero_select` and the full update pass 0 and show the whole
  screen after (0x41809B; the full update by its first argument). What M3's sequences meet:
  - **a scroll** that moves the corner (`view_scroll` 0x41973E: Ctrl and a direction key, the
    screen's edges): after the hero is put back on its tile and the corner written, shown at once,
    then the view;
  - **a hero's selection that centres the view** (`hero_select` 0x418046: its c and `view_shown`):
    after the centring, before the view. `mobilize_hero` 0x4175E0 selects only a hero not lifted,
    so a key's step (0x480914, with 0, 0, 1) draws it when it lifts the hero, at a sequence's
    start (the harness's view puts the hero back) or after a scroll: the view centred on the tile
    the hero steps from, the hero on it; the steps after find the hero lifted and draw none there.
    The path's walk lifts the hero with 1, 0, 0 (c clear: no centring, no minimap, 0x407DEC);
  - **each step's end**: after its frames and the end's sounds, every path of `hero_move_step`
    reaches the guard's test (`after_step_guard_check` 0x480090 at 0x48169D), whose first call is
    `minimap_redraw` with 1, 1, 0, 0, 0 (0x4800A5): the view's corner centred on the new tile, the
    hero on it, shown at once. Through a step's frames the box and the hero stay where they were
    (the recordings: `walk-1`'s minimap changes at 300, 600, … and at each of the path's step
    ends, never at a frame).
  - Not met: the full update 0x41753A (a map's start, after a dialog: 21 callers); the step's own
    `minimap_redraw` (0x4810E6) only in a network game (0x481077 jumps past it otherwise);
    `hero_move_loop`'s 0x4086CD only at the end of the manager's mode 7 (its +0x40, not read; the
    walk's end, 0x408730, draws none).
- **The rest** (M4 and later, their calls only, inferred): `minimap_click` 0x40A0C0 (a left click
  on it: the corner the tile clicked less (9, 8), shown at once, 0x40A280, and while the button
  stays down, 0x40A509; a right click its help text: T6); `network_map_redraw` 0x405E30 (a network
  game's); the view world (`view_world_run` 0x5FBF90, opened by V among others: its handlers draw
  it at the dialog's corner with the three reveals); through 0x413790: `hero_relocate` 0x41D930
  (a hero put on another tile at once, 12 callers), `adventure_spell_cast` 0x41D090,
  `visit_object` 0x4A93A0, `visit_and_update` 0x4AAAA0,
  `hero_battle_on_map` 0x4AAFD0, `battle_aftermath` 0x4AC930, `adventure_battle` (three sites),
  `next_player_turn` (two), `turn_start_minimap` 0x4CA530, `hero_screen_show` 0x4E19E5,
  `battle_flag_toggles` 0x4F450D: the engine's moves, visits, battles and turns, and the dialogs.
- **Built** (T3b, *provisional*): the timeline's `Minimap`, its last draw (the view's corner and
  the selected hero's tile): the still's at 0, again at a scroll that moves the view, at a lift
  that centres it (`Loop::lift` with `centred`) and at each step's end, carried in each `Draw`; the live part's
  `minimap` (`minimap::Shown`, the selected hero by its index), which a scene draws the box and
  the selected hero from (none: the scene's view and the heroes where they stand, a still's).
  `Base` makes the level's colours with its explored tiles once, with the index (whatever changes
  the explored tiles builds it again, as the objects); `Tiles` holds them shared (`Arc`, compared
  by their allocation first) with the heroes' tiles over them, so a scene no longer copies the
  level's tiles and the composer's comparison of an unchanged minimap is the heroes' few.
- **Checked** (T3b): the 13 sequences recorded again with the minimap compared (`masks.toml` one
  list, `panels`, for the situations and the sequences): every kept screen of the 459 exact, every
  timeline line as the viewer's; the 40 situations' digests unchanged. **Measured** (the sandbox,
  `--measure 20` side by side with `master`'s build): a frame made in a median 0.3 → 0.2 ms on
  `walk-1`, 0.7 and 0.7 on `path-objects`, 0.9 and 0.9 on *Tale of two lands*; uploaded the same
  (25.7, 5.2, 11.2 %); callgrind on *Tale of two lands* (144 tiles a side): a scene (`scene_in`)
  2.33 → 1.55 million instructions.

### 4.5 The hero and town lists (M3 T4a)

Read (T4a, 2026-10-29): `hero_list_slot` 0x403560, `town_list_slot` 0x4037A0, the bars' frames
0x4E5330 and 0x4E5380, `town_list_frame` 0x5BD700, `lists_selection_frames` 0x4038C0 to its end,
the lists' updates 0x4032E0 and 0x403420 in full, the hero list's scroll 0x403220, the lists'
items in `adventure_dialog_create` (0x401BE0–0x401EB4) and the DEF item's message 0x200/4
(`dialog_def_message` 0x4EA810); checked against the running original (`h3mem.kingdom`, the
town records) and its captures (below). *Provisional* where marked.

- **The items** (in the dialog's order, §4.1): the portraits 15–19 and the selection frames 39–43,
  pictures created without one (flags 0x800) at (617, 212 + 32 i), 48 × 32; the movement bars
  `imobil.def` 20–24 at (610, 213 + 32 i) and the mana bars `imana.def` 25–29 at (666, 213 + 32 i),
  8 × 32, DEF items (flags 0x10, frame 0); after the town list's arrows, `itpa.def` 32–36 at
  (747, 212 + 32 i), 48 × 32. The bars' frames are 6 × 30 (610–615, 666–671), clear of the
  portraits and frames (617–664).
- **A hero's slot i** (`hero_list_slot`, the screen's player): the hero `heroes[top + i]` (the
  player's +0x8, `top` the dialog's +0x64); none (−1) or the view covered (0x699538: the hot seat's
  handover, M5): the picture `hpsxxx.pcx`, both bars frame 0 (sent before their state's bit 2 is
  cleared: a DEF item takes the message only with it). Else the picture `hero_info` 0x679DD0's
  +0x30 (0x5C bytes an entry, 163; the hero's +0x34 its index), the movement bar's frame by the
  points left +0x4D (0x4E5330: 0 at or below 0, points / 100 below 2 300, then 23, 24 from 2 500,
  25 from 2 800) and the mana bar's by the mana +0x18 (0x4E5380: (mana + 4) / 5 below 116, then 23,
  24 from 145, 25 from 170). The frame 39 + i is shown (state 4) when the slot holds the selected
  hero (+0x4), else hidden; with the slot's second argument the three items are drawn again and
  the frame with `hpsyyy.pcx` (0x403743); with its third the rectangle (609, 212 + 32 i, 48 × 32)
  is shown (T4b: it leaves out the portrait's last 8 columns and the mana bar).
- **A town's slot i** (`town_list_slot`): the town `towns[top + i]` (the player's +0x40, `top` the
  dialog's +0x68) when i is below the player's number of towns (+0x3E: the slot, not top + i, is
  tested; the town list's update keeps `top` within the towns when it scrolls, T4b to confirm when
  a town is lost); its frame 0x5BD700 with 1: 2 + 2 × faction (+0x4) with a Fort in the town's
  every-built set (+0x158, building 7; a Citadel or Castle keeps the bit, installation.md §7.27),
  20 + 2 × faction without, one more when it built today (+0x2): 2–37 of `itpa.def`'s 39. Else
  frame 0 (the empty slot's leather).
- **The selections** (`lists_selection_frames`, after every item is drawn, §4.1): the selected
  town (+0x3F) among the slots shown gets frame 1, `itpa.def`'s yellow border with a clear middle,
  and that item alone is drawn again: the mark over the picture just drawn; the frames 39–43 are
  hidden, then the selected hero's among the slots shown gets `hpsyyy.pcx`, is shown and drawn.
  The town's item keeps frame 1: drawn alone again later it would put the mark over whatever lies
  under it (a redraw artifact, not copied; T4b reads when it happens). Selecting a hero
  (`hero_select` 0x417B20) or a town (`town_select` 0x417830, which sets the selected hero to −1)
  updates both lists with their redraw; the arrows scroll by one (0x403220 for the heroes) and
  redraw.
- **The lists' order** (the running original): the map's order of the player's heroes and towns at
  a new game; a town record's place (+0x5, +0x6, +0x7) is its entrance, two columns left of its
  anchor.
- **VCMI 1.7.5 compared** (`client/adventureMap/CList.cpp`): the same items and places
  (`CHeroItem`, `CTownItem`: the portrait one right of the movement bar, the mana bar one right of
  the portrait), the selection the same pictures (`HPSYYY`, `ITPA` frame 1 over the picture), the
  town's frame its faction's icon + 2 by fort and built; the bars differ: `min(25, points / 100)`
  and `min(25, mana / 5)` (the original's last three frames span 2 300–2 499, 2 500–2 799 and
  2 800 on, its mana rounded up below 116: any mana shows).
- **Built** (T4a, *provisional*): `h3_map_view::lists` (the tables' `[map.lists]`: the portraits,
  the bars' rules, the towns' frames; each list's slots from its top; the selection's slot);
  `panels::dialog` gives the slots' pictures (`h3_ui::ui::Shown::pictures`, new) and frames and
  hides 39–43, `panels::selections` the mark or the frame drawn after the items (before the
  resource bar: disjoint); the live part's kingdom gains each hero's portrait, points and mana and
  each town's faction, fort and day (`[asleep, movable, portrait, points, mana]`, `[faction, fort,
  built]`; the form before, which the sequences' kept live parts hold until T4b, still read); a
  map's start gives the map's portraits and towns, no points or mana (the engine's from M4); the
  layout's items 15–29, 32–36, 39–43; the gate checks the bars' and towns' frames and every
  portrait (165 pictures, 48 × 32). The harness writes a situation's heroes' `points` and `mana`
  and towns' `built`, then selects its `select` from its list (both lists redrawn).
- **Checked** (T4a): three new situations, `lists-heroes`, `lists-scrolled`, `lists-towns` (the
  bars' every edge, both lists scrolled, a town's mark, empty slots, five factions with and
  without a fort, built today), exact first time; the set recaptured with the lists compared
  (`masks.toml`'s `stills`; the sequences keep `panels` until T4b).
- **When they are drawn again** (T4b, 2026-10-29; read: `hero_list_slot`'s and
  `hero_list_update`'s 34 call sites listed, `town_list_update` 0x403420 in full, the sites below
  read; `hero_move_step` 0x4805E0 around its points): every call of the slot is (−1, 1, 1): the
  selected hero's slot, when the list shows it (none else), drawn and its rectangle (609, 212 +
  32 i, 48 × 32) shown at once. Both updates with their redraw draw every item of the dialog
  (vtable +0x14 over −65535 to 65535), the town list's then the selected town's mark alone
  (frame 1, 0x403509) as the full update's selection does; with their show the whole screen is
  shown. What M3's sequences meet:
  - **a step's end** (`hero_move_loop` 0x407EEF, `adventure_key_down` 0x409069, after
    `hero_move_step` returns: after the step's end's sounds and the guard's minimap): the slot.
    The step's cost is priced at its start (0x4807DA) and taken after its frames (0x48118C), the
    points dropping to 0 when fewer than the cheapest step from the new tile remain (0x481191);
    a step not paid sets them to 0 at its start (0x48087A) and is not taken, the slot drawn all
    the same. So the movement bar changes at each step's end, never during its frames;
  - **a lift that centres the view** (`hero_select` with c, a key's step lifting a hero not
    lifted, 0x480914 with 0, 0, 1; §4.4): `hero_list_update` with the hero's place, c and 0
    (0x417F09: the list scrolled to show it, 0x403318: kept while it shows, else the place held
    within the last five) and `town_list_update` with −1, c, 0 (0x417F19), shown with the whole
    screen (0x41809B), before the step: the points the last step left (the harness's write of a
    sequence's `points` shows first here). The path's lift (1, 0, 0) draws neither;
  - **a walk's end that leaves the hero unable to move** (`hero_can_move` 0x4E5F30 clear; the
    path's 0x408193, a key's 0x40913E): `make_hero_path` with 1, 0, 0, then `hero_list_update`
    with −1, 1, 1 (0x4081B9, 0x409167): every slot, the whole screen shown (`walk-points`).
  - Not met: `hero_dig` 0x40EC90's update (0x40F1D5, the hero unable to move; from a key of
    `adventure_key_down` other than the directions, 0x409318, and two more callers), the lists'
    arrows (`hero_list_scroll` 0x403220, `town_list_scroll` 0x403280: T6's clicks), the full
    update and the turn's start, a boat boarded or left (0x4A10A8, 0x49E6E0: the slot after the
    points set to 0), a spell (`adventure_spell_cast` 0x41D2D5, `hero_relocate_spell` 0x41D8B4,
    `hero_spend_mana` 0x4D931E: the slot after the mana is spent), visits, battles and the hero
    screen: M4 and later.
- **The slot's rectangle** holds the movement bar (610–615) and the portrait's and the frame's
  first 40 columns (617–656); the mana bar (666–671) and their last 8 columns lie outside, drawn
  but not shown until something shows the whole screen. In M3 the slot's hero, portrait and mana
  never change between its draws (a walk changes the points alone); after a spell's cost (M4) the
  screen would keep the old mana bar until the next update or lift (MCL-Q14).
- **The town's item left at frame 1** (T4a): drawn again by every redraw of all the items while
  its town is selected, it puts the mark over the picture and mark the screen holds there:
  nothing changes. Every town list update sets the slots' frames again before its redraw
  (`town_list_slot`, then the mark), so no picture is lost under a stale mark; M3's sequences
  have no towns.
- **Built** (T4b, *provisional*): the timeline's `Draw` carries the kingdom as the panels last
  showed it (`Arc<Kingdom>`; the live part's at 0); a step's end shows the selected hero's points
  in it (its slot, when shown), a lift that centres the view and a walk's end that leaves the hero
  unable to move the whole kingdom (the hero list scrolled to the hero at the lift,
  `lists::top_showing`); the loop's kingdom in memory takes the selected hero's points from
  `Start::points` at 0 and at each step's end (M3's walks scripted: a recording's `points` lines,
  `Sequence::points`; the engine's from M4); the timeline's `points` lines (memory's). The
  harness records `points` each millisecond (`Mem.points`) and keeps the live part's kingdom as
  read before it writes a sequence's `points` (the list as shown at 0); `masks.toml` one list
  again (`panels`); the kingdom's form before T4a no longer read.
- **Checked** (T4b): the 13 sequences recorded again with the lists compared: every kept screen
  of the 459 exact, every timeline line as the viewer's; the 43 situations' digests unchanged.
  A bar that changes is a dialog draw, which rebuilds the panels' background and uploads the
  whole screen (`walk-1`: 31.0 % of the pixels uploaded, `master` 25.7 %; T4c).

### 4.6 A changed panel item drawn again alone (M3 T4c)

No reading; every frame as before, pixel for pixel (*provisional* in what follows). Found by
T4b's measurement (§4.5, "Checked"): a scene whose panels' draws (the background: the frame's
picture, the dialog's items, the lists' selections, the resource bar) differ from the last's in
some items drew the background again whole, then the whole view, and uploaded the whole screen,
as a button's state already did at a walk's start and end (§4.3, "Left").

- **An item's reach** (`h3_ui::paint::reach`, the drawers' own): the rectangle its drawer can
  change: a picture's at most its item's size of it, a button's or a DEF item's its frame's canvas
  (frame 0 past the group's, as drawn), a darkened rectangle itself; unknown for a text and a
  label (the text drawer's lines may pass the item's box, `h3_render::text`: not read; known
  since T5a, §4.7) and for an asset the batch lacks.
- **The areas** (`compose::changed_areas`): with as many background draws as the last scene's,
  each pair that differs gives its old and its new item's reach; with more or fewer, every item
  between the two lists' common start and end. Each is cut to the screen, overlapping ones joined.
  Everything is drawn again as before when a changed item's reach is unknown (a frame's picture,
  a text, a missing asset), when an area meets the view's clip or the background's one-colour clip
  (the pixels a scroll moves, §4.3), when a frame's picture or a dialog's item lies among the
  draws over the background (no cut reaches them), or when the bugs changed.
- **The background in the areas** (`Background::redraw`): on a scratch screen kept by the
  composer, black in each area, the frame's picture cut to each, every dialog item whose reach
  meets one (or is unknown) drawn whole (the dialog's drawers have no cut; what they draw
  elsewhere on the scratch is never copied), then each area copied into the background. Exact by
  construction: an area's pixels are the background's draws in their order, and outside the areas
  neither the old nor the new items reach.
- **The screen over it:** the view's cells that meet an area are dirty whatever their draws
  (restored from the new background, every draw meeting them drawn again cut to them, §4.3); a
  scene that draws its other draws whole (another flag palette) restores the areas with what the
  last scene drew. The damage is those cells: for `walk-1`'s movement bar or a button's state the
  few cells they meet, not the screen.
- **Checked:** the window under Xvfb, `--check 10` on `walk-1`, `walk-points`, `lists-scrolled`
  and *Tale of two lands*: every frame read back exact, made as the same frame composed afresh,
  every change the headless loop's; `drawn` the same (43 situations, 13 sequences).
- **Measured** (the sandbox, `--measure 20`, alternating with `master`'s build twice each):
  `walk-1` 30.8–31.0 → 24.6–24.8 % of the pixels uploaded (25.7 before T4b), a frame made in a
  median 0.8 ms (both), p95 3.6–4.0 → 2.9–3.0; *Tale of two lands* (11.2 %) and `path-objects`
  (5.2 %) as before, their times within the runs' spread (medians 1.8–2.0 and 1.3–1.5 ms).
- **Left:** a changed text or label draws everything again (T5's status window, resource bar
  and date, T6's hints: its reach needs the text drawer's extent, read where T5 needs it; done in
  T5a, §4.7); a dialog item drawn on the scratch is drawn whole however little of it an area
  needs.

### 4.7 The resource bar's amounts and the date (M3 T5a)

Read: `resource_bar_create` 0x558BA0's texts, `resource_bar_redraw` 0x558F20 in full, the
calls of `resource_bar_update` 0x403F00 (16 sites; `hero_select`'s at 0x417F48), `shown_player`
0x69778C's writes.

- **The items** (0x558CE5's loop, then 0x558DB2; texts alone, `text_item_create` 0x5BC280): the
  amounts 1001 to 1007 at (37 + 84 i, 3) of the bar, 50 × 18, in `smalfont.fnt`, colour 4,
  alignment 0 (left, top), background 0, flags 8, each followed by its hint's area 1009 + i (T6);
  then the date 1008 at (607, 3), 180 × 18, the same but centred (alignment 1). The bar's picture
  `aresbar.pcx` is its first item, drawn under them.
- **Their texts** (0x558F20, `this, draw, show`): the picture in the colours of `shown_player`
  0x69778C (the current player at a human's turn, `next_player_turn` 0x4C7730; a saved game's
  load 0x4BDBF7), that player's record (game +0x20AD0 + 0x168 × colour) +0x9C read as seven
  `i32` in the order of the table 0x641008 (0 to 6: wood, mercury, ore, sulfur, crystal, gems,
  gold), each written by `%d` (0x660A1C) into its item; the date by the executable's format
  0x682E64 (three words, each with its number) from `general_text`'s rows 63, 64, 65 (the
  month's, the week's and the day's words) and the game's month +0x1F642, week +0x1F640 and day
  of the week +0x1F63E (`u16` each, from 1); with `draw` every item of the bar drawn (0x5AA4F0,
  the ids −65535 to 65535: the picture under the texts), shown with `show`. A full update and
  `hero_select` (0x417F48: draw, not show; the screen is shown later) call it through 0x403F00; a
  town's selection does not, so a write into memory shows after a hero's selection.
- **The catalogue** (`clients/text/keys.toml`, common): `map.resources.amount` (`EXE:0x660A1C`,
  the argument `amount`), `map.resources.date` (`EXE:0x682E64`; `month_word`, `month`,
  `week_word`, `week`, `day_word`, `day`), `word.month`, `word.week`, `word.day` (GENRLTXT 63 to
  65). The viewer's binary reads the original's forms of these keys alone
  (`h3_map_view::panels::KEYS`, its `texts.rs`: the catalogue's families, the battle's, left out)
  from the archives as the game searches a name and from `Heroes3.exe`; a form it cannot read
  stops it.
- **A text's reach** (`h3_ui::paint::text_reach`, closing §4.6's "Left"): the line drawer
  (0x4B5260) draws a line only inside the box's height, skips the glyphs that would start left of
  it and stops before the first whose advance passes its right edge, so a glyph's pixels leave the
  box only by a negative right space (past its advance) or, after the first, a negative left one:
  the reach is the box, its columns widened by the font's widest of each (`smalfont.fnt`: 1 and 1).
  A changed amount draws its box's background again and the cells it meets, not the screen.
- **Built** (*provisional*): the live part's `kingdom` has `resources` (seven, the original's
  order) and `date` (`[month, week, day]`), from `h3mem.py`'s `Mem.kingdom`; a map's start none
  and the first day (the difficulty's starting resources are the engine's rule, M4);
  `panels::resource_bar` fills the texts from the tables' catalogue (`Tables::texts`, empty from
  the committed tables: a key shows as itself); the layout's eight labels; a situation's
  `resources` and `date`, written by the harness before its selection (`Mem.write_resources`,
  `write_date`), which must be a hero's; the situation `resources-date`; `masks.toml`'s `panels`
  without the bar's eight rectangles.
- **Seen** (MCL-Q15): an amount of eight digits (12 345 678 gems) is cut to the seven that fit its
  box (`1234567`): the text drawer's last line cut at the glyph that fits (`h3_render::text`), the
  viewer's the same.
- **Checked:** `set`: the 44 situations exact with the bar (the new `resources-date` first time);
  `frames`: the 13 sequences, every frame exact, their timelines as before but `scroll-limits`'
  corner box (it now reaches the bar) and `scroll-0`'s start points (the start's random army,
  `TRAPS.md`); `drawn` the same after `--record`; the window under Xvfb (`walk-1`, `walk-points`,
  `lists-scrolled`, `resources-date`, *Tale of two lands*, `--check 10`): every frame read back
  exact, made as the same frame composed afresh, every change the headless loop's.
- **Measured** (the sandbox, `--measure 20`, alternating with `master`'s build): the same within
  the runs' spread: `walk-1` 24.6–24.8 % uploaded both, a frame made in a median 0.4 (0.5 on
  `master`); *Tale of two lands* 11.2 %, 1.2 (1.3); `path-objects` 5.2 %, 0.9 both. No sequence
  changes an amount or the date (M4's turns and pick-ups will).

### 4.8 The status window of a hero and a town (M3 T5b1)

Read: `status_window_choose` 0x415DE0 in full, its kinds' builders' callers 0x415F20, 0x415FB0,
0x416160, 0x4162F0, 0x4163A0, 0x416450 and 0x4164F0, the kind's setter 0x415D60, the hero's window
0x451AB0 and the town's 0x4521F0 in full, `town_garrison_army` 0x5C1460, `town_list_frame`
0x5BD700 (T4a's), the arguments at the chooser's call sites in M3's paths. The other kinds'
builders only by their pictures (T5b2 reads the date's and the kingdom's; the user, 2026-10-29: the
other player's turn and the messages are M4's).

- **The kinds** (the manager's +0x398 the kind asked, +0x394 the kind shown, +0x39C a timed kind's
  end): 0 the selection's; 1 the date's (`AdStatOt.pcx`, `NewDay.def`, `newday.wav`: 0x450DD0); 2
  the kingdom's (`AdStatin.pcx`, `itmtl.def`: 0x452B80); 3 a hero's (`AdStatHr.pcx`: 0x451AB0); 4 a
  town's (`AdStatCs.pcx`: 0x4521F0); 5 another player's turn (`AdStatNx.pcx`, `crest58.def`,
  `HourSand.def`, `HourGlas.def`: 0x453250); 6 a resource found (`AdStatOt.pcx`, `resour82.def`:
  0x451220, the manager's +0x3A0 to +0x3A8); 7 a text (`AdStatOt.pcx`: 0x451820); 8 none. 0x415D60
  sets a kind and its end: the time given, or without one (negative) 3 000 ms for 1 to 4 and
  5 000 for 6 (5 and 7 then end at once); the chooser turns a kind whose end has passed
  (`clock_ms` − +0x39C ≥ 0) back to 0, but 8. Kind 0 at a human's turn
  with the view not covered (`covered_view` 0x699538): the selected hero's window (the current
  player's +0x4 ≠ −1), else the selected town's (+0x3F ≠ −1), else the date's builder; otherwise
  kind 5's.
- **A builder** (`this, force`): the same kind shown and no `force` builds nothing (returns 0);
  else +0x394 set, the panel made (0x34 to 0x74 bytes) and given to the dialog (0x402C10, not
  read further); the date's and the kingdom's also redraw the resource bar
  (0x403F00 with 1, 1). Then the chooser (`this, force, draw, show`) with a panel built and `draw`
  draws the dialog's items again (0x402BC0, `show` its rectangle). The calls in M3's paths:
  `adventure_full_update` 0x4174BC (1, 0, 0), `hero_select` 0x41800B (1, 1, 0), every view redraw
  0x40F861 (0, 1, 1: only a timed kind's end builds), `hero_dig` 0x40F173 and a key's step
  0x4090FE (1, 1, 1: the same window built again, the same pixels). The status window's click
  (the dialog's handler 0x409A70 at 0x409FD8, items 2000 to 2200): kind 2 → 1; another kind but 0
  → 0; 0: the kingdom's (2), or the date's (1) when the kingdom's shows; the end now + 3 000; then
  (1, 1, 1). T5b2 and T6 build those.
- **The panel** (0x5AA470): at (614, 400), 176 × 166, inside the dialog's area 2; its items added
  to the adventure dialog's list (`AddItem` −1, 0x5AA4A0), ids from 2000 in the order made; none
  overlaps another, nor another panel's.
- **A hero's** (0x451AB0; the current player's selected hero): 2000 the picture (0, 0); 2001 the
  large portrait (`hero_info` 0x679DD0 + 0x5C × the record's portrait +0x34, its +0x34) at (3, 2),
  58 × 64; 2002 the name (+0x23) in `smalfont.fnt`, colour 4, left (alignment 0), at (66, 2),
  107 × 17; 2003 to 2006 the primary skills (+0x476 to +0x479, i8): above 99 shown 99, above 0
  itself, else 0 for attack and defense and 1 for power and knowledge (0x451CFC: the places'
  table pointer from 0x660BC0), by `%d` at the table 0x660BB0's places (65, 51), (92, 51),
  (120, 51), (148, 51), 23 × 16, centred; 2010 the spell points (+0x18, i16) by `%d` in `tiny.fnt`
  at (145, 93), 27 × 14, centred; 2008 the morale (`imrl22.def`, frame `H3Hero::GetMoraleBonus`
  0x4E39B0 + 3) at (5, 74), 22 × 12; 2009 the luck (`ilck22.def`, `H3Hero::GetLuckBonus` 0x4E36C0
  + 3) at (5, 91); then, when a slot is filled, each slot in turn (types +0x91, counts +0xAD) at
  the table 0x660BD0's place (36, 73), (72, 73), (108, 73), (18, 121), (54, 121), (90, 121),
  (126, 121), every slot stepping the place (0x4520E9): a filled one's `cprsmall.def` frame (the
  creature + 2), 32 × 32, and below it (+34) its count in `tiny.fnt`, 32 × 13, centred: below
  10 000 by `%d`, else the thousands (0x10624DD3: truncated) by `%dk` (0x660CB0).
- **A town's** (0x4521F0; the current player's selected town, game +0x21614 + 0x168 × +0x3F):
  2000 the picture; 2001 `itpt.def` at (3, 2), 58 × 64, its frame `town_list_frame` with 0 (the
  town list's frame less its 2); 2002 the name (char* +0xC8) at (66, 1), 107 × 16, as the hero's;
  the hall from the buildings standing (u64 +0x150, by the game's ids: an upgrade clears what it
  replaces, unlike the every-built set +0x158): the Town Hall (11) 1, the City Hall (12) 2, the
  Capitol (13) 3, tested in that order, else 0 (its hint's text 0x6A6294 + 4 × it, T6's), 2003
  `itmtls.def` at (67, 31), 34 × 34; the fort: the Fort (7) 0, the Citadel (8) 1, the Castle (9) 2,
  else 3, 2004 `itmcls.def` at (105, 31); with a garrison hero (+0xC ≠ −1) 2008 `townqkgh.pcx` at
  (149, 76), 22 × 30; with a Resource Silo (15, the every-built set) the resources its income
  holds (`H3Town::GetResourceSiloIncome` 0x5C1280, seven i32: the non-zero ones from wood): two,
  2007 `smalres.def` at (6, 75) and (6, 87), 20 × 18, frames the resources; one, at (6, 81); more
  or none, nothing; 2006 the gold income (`H3Town::GoldIncome` 0x5BF600 with 1, its low 16 bits
  sign-extended: 0x45279F, MCL-Q16) by `%d` in `tiny.fnt` at (144, 54), 28 × 12, centred; then the
  army shown (0x5C1460: the garrison hero's +0x91 with one, else the town's own +0xE0), when it
  has a stack (`H3Army::GetStackCount` 0x44ACC0), each filled slot at the next of the table
  0x660C08's places (the same as 0x660BD0's), the place stepping with a filled slot only
  (0x452A38: the slots packed, unlike a hero's), its picture and count as a hero's (the count
  written by a stream: the number, or the thousands and `k` 0x660CD0, the same text).
- **Seen** (the captures): the hero's and the town's windows as read, pixel for pixel; every
  situation and sequence shows one or the other at its moment (the selection's: memory's +0x394,
  3 or 4).
- **Built** (*provisional*): `h3_map_view::status` (the panels `status_hero` and `status_town` of
  `adventure.toml`, h3_ui::ui's format, our ids: the original's for the fixed items, the army's
  pictures 2011 to 2017 and counts 2021 to 2027 by place, the silo's 2007, 2018 and 2019 by place;
  the tables' `[map.status]`: the 163 large portraits, the frames' offsets, the skills' bounds,
  the thousands, the halls and forts tested), drawn after the resource bar; the live part's
  `kingdom.status` (`Status`: a hero's type, whether its name is its own, skills, morale, luck and
  army; a town's name as a record of `TownName.txt`, buildings standing, garrison hero, army
  shown, silo and income; another kind not drawn), read by the harness from memory (`Mem.status`:
  the records and the window's own items for the bonuses, the silo and the income, the original's
  rules computed) and at a map's start the selection's with what the map gives; the names by the
  catalogue (`hero.<type>` over `HOTRAITS.TXT`, `town-name.<record>` over `TownName.txt`, an
  `optional` family of `h3_ui::text::keys`; the numbers by `map.status.number` and
  `map.status.thousands`), a hero's own name the map's (`MapArt::hero_names`: a hero object's,
  else a disposed hero's; `h3_ui::text::decode_1252`); the gate checks the window's DEFs, pictures
  and large portraits. A situation writes a hero's `skills`, `morale`, `luck` and `army` and a
  town's `garrison` and `garrison_hero`, and gives a town a `silo`; the situations `status-hero`,
  `status-town` and `status-garrison`; `masks.toml`'s `panels` without the status window; the
  harness refuses a still or a sequence whose window is another kind, or a town's name
  `TownName.txt` lacks (a map's own: M4's).
- **Checked:** `set`: the 47 situations exact with the window (the three new ones too); `frames`:
  the 13 sequences, every frame exact; `drawn` the same after `--record`; the window under Xvfb
  (`status-hero`, `status-town`, `status-garrison`, `walk-1`, `lists-scrolled`, `--check 10`):
  every frame read back exact, made as the same frame composed afresh, every change the headless
  loop's.
- **Measured** (the sandbox, `--measure 20`, alternating with `master`'s build): the same:
  `walk-1` 24.8 % uploaded, a frame made in a median 0.4–0.5 ms; *Tale of two lands* 11.2 %, 1.2;
  `path-objects` 5.2 %, 0.9–1.0.

### 4.9 The date's and the kingdom's status windows, and when each shows (M3 T5b2)

Read: `status_date_create` 0x450DD0 and `status_kingdom_create` 0x452B80 in full, the date's
panel's step `status_date_update` 0x4511A0 and its vtable 0x63BB0C, `status_panel_update`
0x402B90 and its callers, `status_window_date` 0x415FB0 again, the item message 0x5FE4F0's subtype
5 (0x5FE599 to 0x5FE5E4), every caller of `adventure_view_draw` 0x40F3F0 for its fifth argument
(1 at each), `hero_select`'s chooser call (0x417FEF to 0x41800B), a key's step's (0x4090F6). The
other kinds (another player's turn, a resource found, a text) are M4's (the user, T5b1's cut).

- **The date's** (0x450DD0; kind 1): the panel at (614, 400), 176 × 166; 2000 `AdStatOt.pcx`
  (0, 0); on a week's first day but the game's first (0x450EB4: day 1, not week 1 of month 1)
  the week's picture (the table 0x660BA0 by the week of the month: `NewWeek1.def` to
  `NewWeek4.def`, 4, 8, 12 and 16 frames) and "%s %d" (0x660C98) with GENRLTXT 64 ("Week") and
  the week, no sound; else `NewDay.def` (10 frames) and GENRLTXT 65 ("Day") with the day of the
  week, then `newday.wav` (`play_sound_async`, time-out 30 000, category 3). 2001 the picture at
  (0, 0), 175 × 166 (a column narrower than the panel), frame 0; 2002 the text in `medfont.fnt`,
  colour 4, alignment 1, at (10, 10), 148 × 146. The panel keeps the picture (+0x38), the text
  (+0x34), the frame (+0x3C, 0), its step (+0x40, 100 ms) and its last step's time (+0x44, the
  clock at the build). Every picture's frame is 175 × 166, opaque but 62 transparent pixels at
  the same places in each (so a frame drawn over the last shows the panel's picture there as
  over the picture itself).
- **Its step** (0x4511A0, the vtable's +4; `status_panel_update` 0x402B90 calls it when its
  argument is 0 or the dialog's +0x6C is set; the other panels' +4 is a lone `ret` 0x5BC690):
  while the frame is not the picture's group 0's last and the clock is 100 ms or more past +0x44,
  the frame + 1, the picture drawn and the text over it, the picture's rectangle shown at once
  (0x5FE7C0 with 5, 0x4000: the item message's subtype 5 adds the state and, with 0x4000, shows
  the item's rectangle and clears it), +0x44 the clock now. `status_window_date` 0x415FB0 calls
  it (with 0) when the date's shows and it is not forced; three sites in the computer's turns
  (M4's) and a message box (with 1) too.
- **The kingdom's** (0x452B80; kind 2): 2000 `AdStatin.pcx`; the current player's towns counted
  by their every-built sets (+0x158; `building_bits` 13, 12, 11: the Capitol, the City Hall, the
  Town Hall, tested in that order, else a village; the town's window tests the standing set
  +0x150, the same in play); for each hall i of four `itmtl.def`'s frame i at (6 + 42 i, 11),
  38 × 38 (ids 2001 to 2004), and under it, when it has towns, the count by `%d` in
  `smalfont.fnt`, colour 4, centred, at (7 + 42 i, 56), 37 × 17 (id −1); "%s:" (0x660D28) with
  GENRLTXT 391 ("Allies") at (10, 103) and 392 ("Enemies") at (10, 134), 57 × 20, left (id −1);
  then by colour each player not out of the game (game +0x1F636) of the shown player's team
  (+0x1F879, the shown player 0x69778C among them) on the first row, `itgflags.def`'s frame the
  colour at (67 + 15 k, 102), 15 × 20, the others on the second at (67 + 15 k, 133), each row
  stepping by its own flags, ids from 2005 in the order made.
- **When each shows** (§4.8's chooser, read again): every view's draw ends with the chooser (0,
  1, 1: each caller of 0x40F3F0 passes its fifth argument 1, so the idle redraws, a scroll's, a
  walk's frames and the rest), so a kind asked for a time (+0x398 and +0x39C,
  `status_window_set_kind`: a new day asks the date's for 3 000 ms) shows until the first draw at
  or after its end and then the selection's (kind 0: the selected hero's, else the selected
  town's, else the date's); the date's, asked or the selection's, steps its frame at each draw
  100 ms or more after its last step, up to its last (at the idle redraws, every 180 ms). Forced:
  `hero_select` with its c (0x417FF6: a lift that centres the view) and a key's step's end
  (0x4090FE, after its visit and the mouse's move) build the window again: the date's at its
  first frame, with its sound. The status window's click (0x409FD8, T6) cycles the kingdom's, the
  date's and the selection's.
- **Seen** (the captures): the date's (the day's at frame 1, the third week's) and the kingdom's
  (four towns by their halls, two teams written) as read, pixel for pixel, first time; the kind
  asked at a sequence's 0 shows from 0's redraw; the kingdom's gives way to the hero's at the
  redraw at 720 (asked for 700 ms); the date's steps at 180, 360 … 1 620 to its tenth frame,
  each step's screen change the picture's rectangle, and gives way to the hero's at 3 060; the
  colours out of the game (no player) show no flag.
- **Built** (*provisional*): the live part's `Status::Date` (the frame) and `Status::Kingdom`
  (the halls' counts, the allies' and the enemies' colours), `Status::kind`, the kingdom's
  `selection` (the selection's window, read before a kind is asked: what the end builds again);
  `status::window`'s date's and kingdom's (the layout's `status_date`, `status_kingdom`: our ids
  2021 to 2024 for the counts, 2031 and 2032 for the labels, 2041 and 2051 for the two rows'
  eight places), the tables' `[map.status.date]` (the day's and the weeks' pictures, their frames,
  the step, the sound; the gate checks each picture's frames exactly), `DateArt::shows`; the
  catalogue's keys `map.status.date`, `map.status.side`, `word.allies`, `word.enemies`;
  `timeline::Loop`'s chooser at the end of each draw and forced at a centring lift and a key's
  step's end (`Start::asked`: a recording's kind asked at 0 and its end; none: a date's or
  kingdom's window at 0 asked until no end), the date's step and build (`Cue::Effect` for its
  sound, played once on a stream of the window's own; `SoundRules::effects`); a status window
  the live part does not give (none) is left as it is. A map's start without a selection gives
  the date's at its first frame. The harness: `Mem.status` for the kinds 1 and 2 (the frame from
  the picture's item; the halls, allies and enemies computed from memory), `Mem.ask_status`
  (+0x398, +0x39C, with `rebuild` +0x394 none), `h3map.ask_status` (the selection's window read
  first); a situation's `status` (1 or 2, asked until long after the still) and `teams` (written
  into +0x1F879), a sequence's `status = [kind, end]` (asked at 0, built afresh by 0's redraw; a
  date's window at 0 the sequence did not ask is refused: its steps' times are unknown), the
  situations `status-date`, `status-week`, `status-kingdom` (`TownBuilt`'s `townhall` and
  `cityhall`, additive), the sequences `status-kingdom-end`, `status-date-end`. Not built: the
  date's window over a computer's walk (M4's), a message box's (+0x6C), the click (T6).
- **Checked:** `set --only` on the three new situations: exact (0 of 469 344 differing);
  `frames --only` on the two new sequences: every frame exact (6 and 19), the viewer's timeline
  the recorded one line for line; `drawn` all the 47 situations and 13 sequences recorded before
  the same, then `--record`; unit tests (the windows, what the date shows, the chooser over time:
  the date's steps and last frame, the ends, a town's selection, a selection's window unknown,
  nothing selected, a still's date stepping on, a lift's and a key's step's rebuild, the sound
  when built and not for a week or a later frame), 100 % coverage; the window under Xvfb
  (`status-date-end`, `status-kingdom-end`, `status-kingdom`, `status-week`, `--check 10`): every
  frame read back exact, made as the same frame composed afresh, every change the headless
  loop's.
- **Measured** (the sandbox, `--measure 20`, alternating with `master`'s build twice each): the
  same: `walk-1` 24.8 % uploaded, a frame made in a median 0.5 ms (0.4–0.6 on `master`); *Tale of
  two lands* 11.2 %, 1.2–1.3 (1.2). The chooser at each draw compares a status or returns.

### 4.10 The mouse over the map and the panels (M3 T6a1)

Read: `adventure_mouse_move` 0x40E360 whole (its human turn's part from 0x40E392), `view_mouse_tile`
0x40DEB0 (another player's turn: the tile, its hint and three cursors; M4's), `tile_cursor_kind`
0x40E280, `town_defended` 0x5BDFE0, `map_hint` 0x40B150's frame (0x40B150 to 0x40B215 and its tail
0x40D0B0 to 0x40D225) and its cases 0 (the classes 0, 3, 26, 36), 17 (34), 29 (54), 46 (98) and the
default, `hint_tile` 0x40AFB0, `adventure_panel_hint` 0x403010, `panel_hint_index` 0x402C50,
`dialog_item_at` 0x5FF3E0, the loads of the texts (`help_text_load` 0x5B98B0's groups,
`arraytxt_load` 0x5B9CC0's, `objnames_load` 0x5B92D0) and `pathfinder_run` 0x56B440's stop. Built in
`h3_map_view::hover` and the timeline's `Loop::moved` (*provisional*); recorded and compared:
`hover-panels`, `hover-map`, `hover-sail` (every frame exact, each timeline the recorded one; their
status bar compared, `masks.toml`'s `hinted`).

- **The tile under the mouse** (0x40E3D2): the view's corner plus the mouse message's point divided
  by 32, x and y: the point is the screen's, so a drawn row's last 8 pixels give the tile below
  (§1.2; observed: (336, 196) over the drawn row 5 is row 6; MCL-Q18). The item's bounds compare x
  with its x and with its y plus its width (both 8: no effect). The tile is looked at only when the
  view's column or row under the mouse changes (+0xEC, +0xF0; set to -1 after a walk's end, 0x40812F,
  and a key's step, 0x4090F1): a scroll under a still pointer looks at nothing, nor does a return to
  the column and row last looked at after the pointer left the view (MCL-Q17).
- **On a change** (0x40E41A on): the click's action +0x40 to -1; off the map or on a tile the
  viewer has not explored the arrow and nothing else (the hint left); else the tile's hint
  (0x40E521), then the cursor (type 1, `cradvntr.def`). Without a hero selected (0x40E570): a town
  of the player's team (by its entrance's setup, `tile_object_entrance` 0x4FCAA0 and
  `tile_object_setup` 0x4FCC30; or the manager's +0x3D, a debug flag, not modelled) frame 3 and
  action 3, a hero of the player's own (its +0x22 the current player, not the team) frame 2 and
  action 2, a shipyard of the team (its setup's low byte the owner) frame 6 and action 8; else the
  arrow. With one: another level the arrow; its own tile frame 2, action 2; a blocked tile (+0xD
  bit 0x01, 0x40E730): a town's of the team frame 3, action 5, a shipyard's frame 6, action 8, else
  the arrow (the pathfinder's path list emptied, 0x40E836: nothing drawn changes); from land a
  water tile only with a hero, a boat or a shipwreck (85) on its entrance, from a boat only water or
  the coast (class 3), else the arrow (0x40E862). Then (0x40E91B) the pathfinder run for the
  selected hero to the tile (`movement_calculations_mouse` 0x4194A0 → `pathfinder_run` 0x56B440,
  with the hero's points now), and the tile's node (+0x24 at ((y + 2 z h) w + x), 30 bytes): not
  reached the arrow; else the action 1 and the days d = 0 within the points (+0x4D), else
  (cost − points − 1) / day points (+0x49) + 1, at most 3 (0x40E98F). The kind by the tile's class
  (switch 0x40E9DE, index table 0x40EC18): the coast from a boat 7 (a landing), a boat 6 (from a
  boat 0 and the action -1), a garrison's or town's entrance not the team's with an army (its
  record +0x4 / `town_defended`: a visiting hero, else a garrison hero's army, else its own) 5, a
  hero of the team 8, another hero or a monster 5; else `tile_cursor_kind`: a tile a monster guards
  (the vision word's bit 8) 5 unless an entrance of a class never entered (the object settings'
  first byte, `object_classes_not_entered` 0x63AA58); from a boat a water entrance 0x1C, else 6;
  on land an entrance 9 (on water only a shipwreck's), else 4. The frame: kind + 6 d, but 0x1C
  from a boat 28 + d. Seen: 0 2 3 4 5 6 7 9 10 11 12 13 14 15 16 21 in the three sequences.
- **The pathfinder stops** (0x56BC7E): after each expansion, once the destination's node is
  reached (its +4 bit 0 set when found), so its cost is the one it was first found at, not always
  the cheapest (MCL-Q19). The harness therefore reads each tile's cost after a run to it: before a
  sequence's 0 it moves the pointer over each tile its inputs visit (`look_over_view`), then over
  the kingdom overview and back to the parking (the hint as before) and writes +0xEC and +0xF0 -1.
- **Outside the view** (0x40EB7D): an edge cursor (32 to 39) stays while the mouse now lies on the
  screen within 16 pixels of a side (x < 16 or x > 784, y < 16 or y > 584, x not rounded), any
  other cursor becomes the arrow; then the panel's hint.
- **The panel's hint** (0x403010): with the chat's edit not editing, the item under the point
  (`dialog_item_at` 0x5FF3E0: the dialog's items from the last back, the first whose box holds it
  and whose state has 0x2 without 0x8 or 0x1000); the same id as the static 0x65F228 (initially -1)
  does nothing, so the map's hints leave it (MCL-Q17). -1: the arrow and no text. Read from the
  running original's items: a disabled button (the underground on one level, move hero without a
  green arrow, a list's arrow at its end) has 0x8 and takes no mouse, the quest log's 0x20 does; a
  list's portrait and bars take it only in a slot holding a hero or a town, the hero list's
  selection frames (39 to 43, added after the portraits) always; the chat's edit 38 lies over the
  status bar (no text there); the resource bar's and the status window's items are panels of their
  own: none over the bar, the status window's area 2 over the whole window (observed). The text:
  a hero's slot (15 to 29 and 39 to 43, by its list's top) GENRLTXT's record 16 ("%s the %s") with
  its name (+0x23) and class (`hero_class_name` 0x4D8F70: the class record's +0x4, HCTRAITS; a
  campaign hero's own text, not modelled), a town's slot (32 to 36) "%s, %s" (0x65F3D4) with its
  name (+0xC8, none an empty text) and type (`town_type_names` 0x6A74F4: ARRAYTXT's records 219 to
  227), the ids 1001 to 1015 none, else `panel_hint_index`: 1 to 14 the pair id − 1, 15 to 29 and
  39 to 43 14, 30 15, 31 16, 32 to 36 17, 200 26, the resource bar's 1001 to 1015 18 to 25 (other
  screens'), else none; the pairs 0x6A56E0 are Help.txt's records 291 to 317. The text set into the
  status bar (200), the item drawn and its rectangle shown at once (0x4031AA to 0x4031E9).
- **The map's hint** (0x40B150; nothing while the chat edits): `hint_tile` 0x40AFB0 with the view's
  column and row: at (9, 8) with a selected hero off its tile (+6 0, the lifted one) the hero shown
  there for the hint (`hero_show`) and the mouse's tile; else the entrance of the tile's object
  (`tile_object_entrance`) when another: the same class there that tile, a hero or a boat standing
  there taken off (`hero_hide`) and that tile, else that tile. By its class (switch 0x40B20E, index
  table 0x40D314, 59 cases): 0, 3, 26, 36 the special ground's name (`tile_special_ground`
  0x4FCE20: none gives 0, no text), 34 a hero's text as its slot's, 98 a town's as its slot's, 54 on
  an entrance "%s %s" (0x660344) with the size word of its count (the word's low 12 bits;
  `creature_quantity_word` 0x44ADE0 with form 1: ARRAYTXT's records 175 + 3 n) and its creature's
  plural name (+0x18, none above 150), off an entrance nothing (the original writes nothing there,
  0x40C342, its bar keeping the buffer's last text: the client's fix, MCL-Q27); every class without
  a case (0x40D0E7) its name (`object_names` 0x6A79EC: OBJNAMES's record per class, 0 to 231); the
  other 55 cases (visits, owners, contents): T6a2. The message buffer set into the status bar, drawn and shown at once
  (0x40D178 to 0x40D1D1).
- **Built:** the live part's `[hover]` (the facts only the game knows: each object's entrance word
  and army, the towns' names and types, the heroes' indices and own names, the viewer's lists, the
  teams, the guarded tiles, the selected hero's costs of the tiles looked at and its day points;
  `h3mem.Mem.hover`); the tiles from the map's objects (`record`, the heroes and boats on them; a
  water tile is never the coast's class 3, M3 T6a1's fix to `record`); the timeline's
  `Loop::moved` over the view and outside it, the click's move first; the status bar's text in the
  scene by the catalogue (the families `map-hint`, `object`, `hero-class`, `town-type`, `creature`,
  the keys `map.hint.*`, `map.army.*`; h3-ui's families learn `count`: records one by one, blank
  ones included). A still's hint: the panel's at its parked pointer. After a walk the costs are no
  longer the hero's: the arrow over the tiles they gave (the engine's from M4).
- **Not built:** another player's turn (0x40DEB0's), the chat's edit, a debug flag +0x3D, a
  campaign hero's class text, the hints' 55 cases (T6a2a: §4.11; T6a2b), the clicks (T6b).

### 4.11 The map hint's visit marks (M3 T6a2a)

Read in the sandbox (`scripts/exe.py`, the cases of switch 0x40B20E; M3 T6a2 cut with the user,
2026-10-30, by what runs the hint: T6a2a the 35 classes whose case is inline and shows what was
visited, T6a2b the 20 others: owners, contents and the seven sub-functions their cases call).
Every one of the 35 starts as a class
without a case: its name (`object_names` 0x6A79EC) into the message buffer; on a tile that is
not its object's entrance (+0xD bit 0x10) nothing more. On the entrance it appends, each by
" %s" (0x66034C) or a space (0x660330) and the text, in this order:

- **The bonus** (XtraInfo.txt's record n, `xtrainfo_load` 0x405D80 into `xtra_info` 0x69127C,
  28 records) when the viewing player (`viewing_player` 0x4CEA20, 0 to 7) knows the kind: its
  bit in the game's `kinds_visited` +0x4E344 + k (structs.toml). Class (k, n): Buoy 11 (0, 0),
  Swan Pond 14 (1, 1), Faerie Ring 28 (2, 2), Garden of Revelation 32 (4, 4), Learning Stone 100
  (5, 5), Library 41 (6, 6), Marletto Tower 23 (7, 7), Mercenary Camp 51 (8, 8), School of Magic
  47 (9, 9), School of War 107 (10, 10), Star Axis 61 (11, 11), Fountain of Youth 31 (13, 13),
  Hill Fort 35 (14, 14), Magic Spring 48 (15, 15), Mermaid 52 (16, 16), Rally Flag 64 (17, 17),
  Idol of Fortune 38 (22, 22), Temple 96 (23, 23), University 104 (24, 24), Magic Well 49 (25,
  25), Oasis 56 (26, 26), Watering Hole 110 (27, 27); the Fountain of Fortune 30 (n 3) by its
  own word instead: bit 5 + `shown_player` (0x69778C, 0 to 7).
- **The mark** (GENRLTXT's record 353 visited, 354 not visited), by what the class keeps:
  - with a selected hero only (the screen player's +0x4, `game_screen_player` 0x4CE9B0), by its
    `status_flags` +0x105: Magic Well bit 0, Stables 94 bit 1, Buoy 2, Swan Pond 3, Idol bits 4
    or 25, Fountain of Fortune bits 5, 27, 28 or 29, Watering Hole 6, Oasis 7, Temple 8 or 26,
    Faerie Ring 13, Fountain of Youth 14, Mermaid 15, Rally Flag 16, Sirens 92 bit 20; by the bit
    (word & 0x1F) of its per-object field: Learning Stone +0x57, Marletto +0x5B, Garden +0x5F,
    Mercenary Camp +0x63, Star Axis +0x67, Library +0x6F, Arena 4 +0x73, School of Magic +0x77,
    School of War +0x7B; by that bit of the screen player's record: Corpse 22 +0xC0, Lean To 39
    +0xC4, Magic Spring +0xBC (and its word's bit 6 clear, else not visited); the Pyramid 63 by
    its word's bit 5 + the hero's owner (+0x22, 0 to 7; else not visited).
  - without one too: the Mystical Garden 55 by the bit (word & 0x1F) of the screen player's
    +0xB8 and its word's bit 10 clear; the Obelisk 57 by the viewing player's bit in the game's
    +0x4E3E9 + its word (a signed byte); the Wagon 105 and Warrior's Tomb 108 by the word's bit
    5 + `current_player` (0x69CCA8, 0 to 7; else not visited); the Water Wheel 109 and Windmill
    112 only when that bit is set: visited when what is left is none (the wheel's word & 0x1F
    times 500 in 16 bits, the mill's bits 13 to 16), else not visited.
  - none: Hill Fort, University.

The four players are one in a human's turn of a single-player game (the comparisons'); their
differences matter in the hot seat (M5). **Built:** the live part's `[hover]` `visits`, per map
object whether the viewer knows its bonus and its mark (visited, not visited or none), which the
harness derives from memory by the rules above (`h3mem.Mem.visits`) and the engine gives from M4
(for the hero selected when it is read: a selection changed by a click, T6b, reads it again);
`Hint::Visits` composes the name, the bonus (`map-bonus.<n>`) and the mark (`map.hint.visited`,
`map.hint.not-visited`) with `map.hint.more` (0x66034C) between. A situation's `visits` writes
them into the original for a comparison (`h3map.stage`: the same rules inverted).

### 4.12 The map hint's owners and contents (M3 T6a2b)

Read in the sandbox (kept whole by the user, 2026-10-30): the other 20 cases of switch 0x40B20E and
the sub-functions they call. Each starts with a name; the separators the sub-functions take are a
space (0x660330), so every part after the name is " %s" (`map.hint.more`).

- **Border Guard and Gate** (9, 212; 0x40B2FD) and **Keymaster's Tent** (10, 0x40B328): "%s %s"
  (0x660344) with the colour's name (`keymaster_colour_names` 0x6A7520, TentColr.txt by
  `tentcolr_load` 0x5B9880; the tile's +0x22 subclass) and the class's; a Tent on its entrance
  its mark (GENRLTXT 353/354) by the viewing player's bit of the game's u8[8] +0x4E364 + colour.
- **Dwellings** (17, 20; 0x40B587, 0x40B5CA): the dwelling record's (game +0x4E39C, 0x5C bytes, by
  the word) name by its +1 (CrGen1, CrGen4), with an owner (+0x57) "%s - %s" (0x66033C) and its
  "Owned by" text (`player_owned_names` 0x6A5898, ARRAYTXT 23-30); no entrance test.
- **Lighthouse** (42, 0x40BEA2): its name, on its entrance with an owner (game +0x4E38C, 0x40
  bytes, +0) " - %s" (0x660334). **Resource** (79, 0x40C785): `resource_names` 0x6A5E64
  (RESTYPES, `restypes_load` 0x5B9310) by its subclass.
- **Mine** (53, `mine_hint_text` 0x40D670, the viewing player): the name (`mine_names` 0x6A74D0,
  MineName by the record's +1; its +2 set the eighth, an abandoned mine's), then with an owner its
  "Owned by" text; where the owner is of the viewer's team (game +0x1F879) "(" (0x660354), the
  resource's name and ")"; with guards (the record's army +4) `army_description_text` 0x40ABE0
  without its details: GENRLTXT 203, the size word of the total count in form 2 (ARRAYTXT 176 +
  3 n) and the only creature's plural, or GENRLTXT 44 for several (the stacks merged by creature,
  `army_add_stack` 0x44ACE0). No entrance test.
- **Creature banks** (`creature_bank_hint` 0x40D3F0, the shown player; 16 its subclass, 85 kind 7,
  24 kind 8, 84 kind 9, 25 kind 10): the kind's name (CrBanks.txt's record 2 + 4 k, the table at
  `creature_bank_kinds_pointer` 0x67029C), then GENRLTXT 354 unless the word's bit 5 + player;
  visited, GENRLTXT 353 once looted (bit 25) or its army (game +0x4E3DC, 0x6C bytes, by bits
  13-24) empty, else "(" and the guards as a mine's and ")". No entrance test.
- **Shrines** (88-90, `shrine_hint` 0x40D8D0), **Tree of Knowledge** (102, 0x40DB00), **Witch Hut**
  (113, 0x40DCC0), the current player: the name; on the entrance, once the word's bit 5 +
  player: a Shrine's "(Learn %s)" (GENRLTXT 356) with its spell (bits 13-22, signed) and, when
  the selected hero has it (+0x430 + spell), GENRLTXT 355; a Tree's price (`tree_price_names`
  0x6A64D8, ARRAYTXT 202-204 by bits 13-15; each text begins with a space: MCL-Q20); a Witch Hut
  with a skill (bits 13-19 not all set) "(Learn %s)" (GENRLTXT 357) with it and, when the hero
  has it (+0xC9 + skill), GENRLTXT 358. Else, once the kind is known (kinds_visited 19-21, 18,
  12 by the current player), its XtraInfo row. A Tree then shows the selected hero's mark by its
  +0x6B bit (word & 0x1F).
- **Seer's Hut** (83, `seer_hut_hint` 0x5741B0; its 19-byte record at game +0x1FBD4 by the word,
  the viewing player) and **Quest Guard** (215, `quest_guard_hint` 0x573040; 5 bytes at +0x1FBE4,
  the shown player): a Seer's Hut not visited (its +4 bit) its name, visited GENRLTXT 348 with
  the seer's name (SeerHut.txt 50 + its +0x11); a Quest Guard its name; then, visited and with a
  quest (+0), a space and the quest's text: its vtable (`quest_vtables` 0x64174C + 0x3C x type,
  `quest_create` 0x573240) +0x1C, SeerHut.txt's "rollover" record 5 x type in the column of the
  quest's +4 (seer 1-3, guard 4-6) by its variant +0x38, formatted with the level (+0x40), the
  primary skills above 0 ("%s %i", PRISKILL), the hero's name (+0x44, +0x40 to be), the monster's
  plural (+0x48), the artifacts' names (+0x44's vector), the creatures ("%d %s", the singular for
  one; +0x54's types, +0x44's counts), the resources above 0 ("%d %s"), or the colour's name
  (PlColors) in lower case (0x6172B6); a list joined by ", " and GENRLTXT 142 before its last
  (`list_join` 0x56C960).

The players again are one in the comparisons (§4.11). **Built:** `hover::contents`: the live part's
`[hover]` contents (`mines`, `banks`, `shrines`, `trees`, `witch_huts`, `quests`: sparse rows by
object; the Tent's mark a `visits` rule), `Hint`'s variants (`Keymaster`, `Dwelling`,
`Lighthouse`, `Resource`, `Mine`, `Bank`, `Teaches`, `Quest`; `Hint` no longer `Copy`), the
catalogue's keys and families (`clients/text/keys.toml`); the harness's `Mem.contents`,
`Mem.quest`, `Mem.write_content` (a situation's `visits` with `hero` and `guards`) and the Quest
Log's state as shown (`Mem.item_states`: the harness's writes do not run `quest_log_state`); the
writer's quests (`Extras::quests`, a situation object's `quest`). An object whose data names
nothing (a colour or resource past its table, a defeat-hero quest without its hero) shows nothing
there (MCL-Q21).

### 4.13 The buttons' press, the hotkeys, the lists' clicks and Next Hero (M3 T6b1)

Read in the sandbox (T6b cut by the user into T6b1 to T6b3, 2026-10-30), checked by two
sequences (`choose-lists`, `press-buttons`: every frame exact, the status bar compared).

- **The dispatch.** An item's message of type 0x200 reaches `adventure_manager_procedure`
  0x4087B0: subtype 0xC (the left button down on an item, 0x408A40) `adventure_click` 0x4097E0,
  subtype 0xD (an item's command, 0x408A19) `adventure_command` 0x409A70 (named `end_turn_button`
  before; its switch 0x409AB4 on the id less 3). `adventure_click`'s table 0x409A44 by id: 0 and
  37 the tile's click (`tile_click_path` 0x40A5D0), 1 the minimap (`minimap_click` 0x40A0C0,
  T6b2), 15-19 and 39-43 a hero list's slot, 32-36 a town list's, every other item nothing.
- **A button** (`def_button_message` 0x456190; E17 design §9.10): skipped disabled (state 8) or
  0x20 (the quest log without a quest, 0x456287). The left button down inside it (0x456328)
  presses it (0x456860: state 1, `button.wav` played, 0x694DA4 loaded at 0x4EDA51; drawn in its
  click frame and shown at once) and runs the button's own loop (0x45641C: `pump_messages`, the
  tick 0x4ED490, the next message): the map's idle step does not run (no view redraw, no objects'
  step, no edge scroll; the palettes step in memory and show at the first redraw after it), every
  message but the mouse's goes to the button and is dropped; a move inside presses it again (its
  sound again, 0x4563A2), outside releases it (0x4563B5); the button up (0x10, 0x456451) releases
  it and, pressed, returns its command 0x200/0xD. A hotkey's key down (0x45659F: the message's
  scan code among +0x4C to +0x50) presses it the same way and returns 0x200/0xC (the key never
  reaches `adventure_key_down`, whose switch takes none of the letters); its key up (0x4564D6)
  releases it and returns its command. The hotkeys (`adventure_dialog_create`): K kingdom, U
  underground, Q quest log, Z sleep (W while the hero sleeps, 0x403CC0), M move hero, C cast, A
  and O the options, H next hero, E end turn.
- **Recorded, not read** (*provisional*): the mouse's release ends the hold with the hint of the
  point it left (released off a button, the status bar the point's item's); the map's idle step
  runs again in the release's millisecond (the deadline the hold kept: the objects' step there).
- **The commands** (0x409A70): 3 the kingdom overview, 5 the quest log (0x52E430), 6 sleep, 7
  move hero, 8 cast, 9 and 10 the options, 12 end turn: dialogs and the engine's actions (M4, M5:
  a recording refuses them, live nothing); 4 the underground (T6b2); 11 next hero (0x409D89); 13
  and 14 the hero list's arrows (`hero_list_scroll` 0x403220 with 1 and 0), 30 and 31 the town
  list's (0x403280).
- **Next hero** (0x409D89, a human's turn): a path shown (+0x4C) cleared, the view drawn and shown
  with the objects' step when due (0x40F270), then `hero_select` of `next_hero_find` 0x4BAA40
  (from the one after the selected, or the first, to the end, then from the first to the
  selected: the first awake that can move).
- **A hero list's slot** (0x409829): slot i the hero `heroes[top + i]` unless i (not top + i,
  0x409844: harmless while the update keeps top within the last five) is past the count; the
  selected hero's opens its screen (+0x40 = 2, `hero_move_loop`'s case 1: M4, M5), another
  `hero_select` (hero, 0, 0, 1). The selection frames 39-43 take the mouse in every slot (§4.10),
  over the portraits: a press finds them, a slot past the list does nothing.
- **A town list's slot** (0x40987D; an empty slot takes no mouse): move hero disabled (0x4098BB),
  a path shown cleared and the view drawn and shown with the objects' step when due; the selected
  town opens its screen (+0x40 = 3, case 2: M4, M5), another `town_select` (town, 0, 1).
- **`hero_select`** 0x417B20 (hero, a, b, c): the town selected −1 (0x417B54), move hero disabled
  and the path's flag cleared with c (0x417B80), the selected hero put back (0x417BAC), the new
  one lifted (b clear) and the view centred on it when the viewer sees its tile or a neighbour
  (a hero of the viewer's always: 0x417DAE), the underground's DEF by its level (a change a full
  update, 0x417EBB: T6b2); its place in the list (0x4BA9E0); both lists updated (0x417F09,
  0x417F19), cast and sleep by the hero, the resource bar, the dialog drawn; with c and a = 0 its
  path made again from its destination +0x35 (0x417FD5, `make_hero_path` 0x417FE2 with its third
  argument: move hero by its green arrows); the status window built (0x41800B), +0x1EC, the
  minimap, the view drawn and the whole screen shown (0x418046 to 0x41809B); its ambient sounds
  and its terrain's music (0x4180FF, 0x41812D); the mouse's move posted with +0xEC 0 (0x418146: the
  view's column forgotten, its row kept).
- **`town_select`** 0x417830 (town, b, c), read in full: the hero put back, the selected hero −1
  and the town set; the view's corner its record's place (+5 to +7, the entrance: §4.5) less (9,
  8), never clamped; the underground's DEF by the level (0x41790E); the town list updated to show
  it, the hero list (0x417953, 0x417961), cast and sleep disabled; move hero disabled and the
  path's flag cleared (0x4179AF); `adventure_full_update` (0x4179CE: the status window, the view,
  the minimap); the ambient sounds and the music of the terrain at the view's middle (0x417A33,
  0x417AF8); the mouse's move posted, +0xEC 0.
- **The hint hidden by a dialog's redraw.** Every update of a list with its redraw (and a full
  update) draws every item (`dialog_redraw` 0x5FF020 with the whole range); the chat's edit 38,
  added after the status bar over its box and shown, draws its picture `AdRollvr.pcx` with its
  empty text (`edit_draw` 0x5BB400): the status bar shows no text while its item keeps the hint
  and 0x65F228 the item looked at last, so only another item's or the map's next hint shows a
  text again (observed live: the item's text kept; MCL-Q22).
- **The client's fixes** (T7c2, *provisional*; the original's behind `--bugs original`, which
  the comparisons use): after such a redraw the status bar shows the hint of the mouse's item
  again at the turn's end (MCL-Q22 (b): off the view the panel's item under the mouse now and its
  hint now, looked at as the last; over the view the tile's hint memory holds, which the
  mouse-over changes only with the mouse's column or row). A hotkey's key up while the mouse
  holds a button down is dropped by the button's loop (its message to the mouse manager,
  0x456341, then the next unless a move, 0x45634D), so the button the key pressed stays drawn
  pressed with its command lost (MCL-Q28, read in T7c2; the minimap's loop alike, MCL-Q24,
  §4.14): the client releases it, drawn and shown, without its command or a sound; the button
  the mouse holds is left to its hold (`Loop::key_released`).
- **The choices' facts** (the harness): `h3map.py`'s `choose_each` chooses each of Red's heroes and
  towns from their lists before the sequence's 0 (a situation's `choose`), reading each one's
  status window, a hero's path and tile, a town's place, then the staging's selection, the lists'
  first slots and the view again; the live part's `[chosen]`. A situation with `choose` may give
  several heroes a path (each one's destination; the staging's selection's shown at 0).
- **Built** (*provisional*): `timeline::Action`'s `Press`, `Release`, `Key`, `KeyUp` (`Click` a
  press and a release at once), `Hotkey`, `Unplayable::Command`; the loop's hold, the hotkeys'
  presses, the commands (next hero, the lists' arrows), the lists' slots, `hero_select` and
  `town_select` as above, a choice's path kept for the hero chosen away from (its destination
  stays), the hint hidden by every lists' draw; `Draw::selected` and `pressed` (the panels' click
  frames: `Live::pressed`), `Minimap::index`; `live::Chosen` (`[chosen]`; `Live::at_start` gives
  each hero's and town's choice with what a map gives, a town centred on its entrance); the key
  table's `Command::Panel` (`kingdom-overview` … `end-turn`), `h3_sdl::Key`'s K, Q, U and Z; the
  tables' `[map.sound] button`; the window's presses and releases apart and hotkeys' releases.
  After a choice the mouse-over's reach and the hero's own marks are the staged hero's (the
  engine's from M4): a sequence moves the pointer over the map only before its first choice.

### 4.14 The underground, the minimap's click and drag, the status window's click (M3 T6b2)

Read in the sandbox (T6b cut by the user into T6b1 to T6b3, 2026-10-30), checked by three
sequences on the new situation `seq-underground` (a writer's map of two levels): `underground`,
`minimap-drag`, `status-click` (every frame exact, the status bar compared).

- **The underground** (`adventure_command` 0x409F6B, the command 4; its button's press and U as
  §4.13): on a map of two levels (game +0x1FC48) the selected hero put back on its tile, the view's
  level the other (0x409FAE: 1 − the level within the corner's field), its corner kept, the
  button's picture by the level (`underground_button_level` 0x403C40: `iam010.def` on the surface,
  `iam003.def` below, drawn and shown) and `adventure_full_update` with 1. No sound changes (the
  surface's music plays on below), no mouse move is posted. A hero chosen on the other level
  (`hero_select` 0x417EBB) or a town there (0x41790E) changes the level with its centring and
  updates the whole screen as before.
- **The whole screen's update** (`adventure_full_update` 0x417420, read in its middle): the
  background, the buttons' colours, both lists and the quest log updated, the status window built
  (`status_window_choose` with 1, 0, 0: forced, the same kind built again, the date's at its first
  frame with its sound) and the resource bar, then the dialog's every item drawn (its vtable +0x14
  with the whole range: the new window's items too, and the chat's edit 38 over the status bar, so
  the hint is hidden as after a list's redraw, MCL-Q22), the lists' selection frames, the view and
  the minimap; shown whole.
- **The minimap's press** (`minimap_click` 0x40A0C0, read whole; `adventure_click`'s id 1): a
  right click its help text (M4, M5); else the selected hero put back, the point less the area's
  corner (the dialog's item 1: (630, 26), 144 × 144) divided by an f32 by the map's height (4.0,
  2.0, 1.3333 (0x3FAAA993, not the box's 1.33) or 1.0; the tables' `click`) and truncated
  (`crt_ftol`), less (9, 8) the view's corner, held within −9 to the width − 10 and −8 to the
  height − 9; the minimap drawn and shown (0x40A280), the view drawn and shown ((0, 8), 608 × 544)
  and the objects stepped when due, as a scroll's step does (0x40A2D8: `frame_deadline` moved on
  by the larger of 180 and its lateness).
- **Its loop while the button is held** (0x40A344 to 0x40A5BE): `pump_messages`, then
  `input_next_message` (whose wait runs the tick: the palettes step in memory, the mouse poll
  draws the cursor where the mouse is) until the queue is empty or the left button's release; the
  last move among them is kept, every other message (keys, other buttons) taken and dropped. A move
  is held inside the area (x within its width, y from its top to its top plus the *width* less 1:
  harmless on the square area), sent to the mouse manager (its handler 0x4EC560 returns at once:
  nothing drawn), its tile within 0 to the width − 1 for both (the map is square), the corner that
  less (9, 8) with no further limit; then the minimap, the view and the objects' step as the press,
  **whether the corner moved or not** (a move drawn again at the same corner). No idle step runs
  (no redraw, no objects' step, no edge scroll; the map stands still while the mouse does), no
  hint, no cursor change (an arrow over the view stays). The release (a move to another point
  before it, the harness's, is drawn first) ends the loop; the manager's next turn, in the same
  millisecond, redraws when the hold passed the deadline (`minimap-drag`'s 2 400: two objects'
  steps in one millisecond). A hotkey's key up among the dropped messages leaves the button its
  key pressed drawn pressed (MCL-Q24; the client's fix releases it, §4.13). The release is the
  loop's: the area's state keeps the press's bit 1
  (observed in memory: the staging's own minimap click leaves item 1 at state 7), harmlessly
  (below).
- **An item's press and release** (`dialog_area_message` 0x44FF60, the areas' and the pictures'
  handler; the DEF items' `dialog_def_message` 0x4EA810 and the text items' 0x5BC440 alike): with
  the state's bit 2 a left button down inside the item's box sets its bit 1 and becomes 0x200/0xC
  with its id (`adventure_click`); a left button up while bit 1 is set, **wherever the mouse is**,
  clears it and becomes 0x200/0xD with its id (`adventure_command`). `dialog_send_to_items`
  0x5FEDE0 offers each message to the items from the list's head until one takes it, and
  `dialog_add_item` 0x5FECB0 puts each new item at the head (−1: one above the head's +0x12), so
  the newest are asked first: the status window's items (ids 2000 to 2024, built last), then the
  resource bar's, the status bar, …, the buttons, the areas 2, 1, 0 (observed: the adventure
  dialog's list in memory). A press on the status window's picture (614, 400, 176 × 166) is its
  items'; around it (inside area 2, 605, 389, 188 × 182) area 2's, which does nothing; a release
  goes to the first item holding a press, a stale one (the minimap's, the view's after a walk,
  whose loops took their releases) only after every newer one: their commands (ids 0 and 1) do
  nothing.
- **The status window's click** (0x409FD8, the command of an id 2000 to 2200; §4.8): the kind
  asked (+0x398) 2 gives 1, another but 0 gives 0, 0 gives 2, or 1 while the kingdom's shows
  (+0x394 2); the kingdom's and the date's asked until now + 3 000 ms (+0x39C; the tables'
  `[map.status] asked`), the selection's with the end left; then `status_window_choose` with 1, 1,
  1: the window built, its panel's items drawn and its rectangle shown (`status_panel_show`
  0x402BC0 draws only the panel's items: the hint stays). So the click fires at the release,
  wherever it is; a window built anew between the press and the release (`status_panel_set`
  0x402C10 drops the old panel's items: a timed kind's end at a redraw) takes the press with it, and
  that release does nothing. The selection's window is kept while another shows (the timeline's
  `selection`), so the chooser's kind 0 builds it again.
- **Built** (*provisional*): `timeline::Loop`'s `underground` (the command 4), `minimap_press`
  and its loop `drag` (`dragging`: the idle step stopped, every action but the moves and the
  release dropped), `release` and `status_click` (`status_held`, dropped by a window built anew),
  the selection's window kept by `choose`; `minimap::divided` and the tables' `click` (each size's
  divisor, exact in integers: no point of the area lies within 0.24 of the next integer, so the
  x87's roundings never carry it across), `[map.status] asked`; `PanelItems::area`, `in_status`;
  `Kingdom::realm` (the kingdom's window as the original would build it: a live part's `realm`,
  `h3mem.Mem.realm`; `Live::at_start`'s from the map: the towns' halls, which `built_at_start` now
  reads with the Town Hall and City Hall bits, and the players a human or the computer may play
  by the map's teams); the situation's `underground` (the writer's second level, terrains alone;
  the harness explores it whole and waits for the screen `adventure`, whose probes take the
  underground's button enabled). Not built: the minimap's right click (its help text: M4, M5), a
  hero or town of the other level in a recording (the harness reads the view's level's heroes).

### 4.15 The keys during a walk, the input ring, Space, the sound without the focus (M3 T6b3)

Read in the sandbox (T6b3 taken whole by the user, 2026-10-30), checked by four sequences on
`seq-walk` (`walk-queue`, `walk-stop-key`, `walk-stop-press`, `walk-stop-space`: every line and
frame as recorded, the status bar compared) and by the hero's tile read in the running original.

- **The input ring** (`input_key_message` 0x4EC0E0, `input_mouse_message` 0x4EC290, read whole):
  every WM_KEYDOWN (kind 1, a repeat's too), WM_KEYUP (2), WM_MOUSEMOVE (4, each one, none
  merged), the left button's down (8) and up (0x10), the right one's (0x20, 0x40) is a 32-byte
  message in a ring of 64; a write that meets the read index moves it on (0x4EC1D9, 0x4EC3F1): the
  63 newest wait, the oldest dropped. Nothing reads it during a key's step or a walk's frames
  (their waits only pump the window's messages, §3.7), so what comes meanwhile waits there. Recorded
  (`walk-queue`): a step east, and during it 80 key messages (east and west pressed and released by
  turns) and Space's two: the ring kept the last 63, whose 30 key downs (east first) stepped one
  after another, Space last.
- **Space** (`adventure_key_down`'s case for the scan code 57, 0x408CC4): nothing without a
  selected hero or on another player's turn. A hero standing on its tile (+0x20C clear: at a
  turn's start, after a scroll) is chosen again: move hero disabled (0x408D06, as `hero_select`'s
  own), a path shown cleared and the view drawn and shown with the objects' step when due (0x408D31
  to 0x408D6F), then `hero_select` with 0, 0, 1 (0x408D83): lifted, the view centred, the path made
  again from its destination (shown as before), the status window built. A lifted hero (after a
  step, a walk, a choice) is not. Then the hero's tile (0x408D88): an entrance (map_item +0xD bit
  0x10) whose class is not 3 is visited (`visit_and_update` 0x4AAAA0: `visit_object` 0x4A84F0,
  then the lists, the buttons, the status window, the resource bar, the minimap and the music
  asked again when faded; read at its calls). Observed in memory (`seq-walk`): a standing hero's
  tile is class 34 with the entrance bit (its own), and once `hero_select` lifts it the tile shows
  what lies under it (class 0, no bit on grass): Space visits the object a hero stands on, never
  the hero itself. **Space does not cancel the steps queued** (MCL-Q10's premise; MCL-Q25): it is a
  message like the others, handled after them; during a path's walk it ends the walk like any key.
- **A path's walk ended** (0x407FA7, §3.7): by any key's down (a hotkey's, Space's, Ctrl's), a
  button's down (the left's or the right's) or a control's message, taken and not handled: a
  hotkey's button is not pressed (its key's up then finds it released and does nothing,
  0x4564D6), Space chooses nothing, a press holds no button (its up, left behind, goes to an item
  holding none: nothing). Recorded: `walk-stop-key` (H; the Down key behind it stepping after the
  walk), `walk-stop-press`, `walk-stop-space`.
- **The focus** (`window_procedure` 0x4F7C00 at WM_ACTIVATEAPP, 0x4F7DE8 to 0x4F7EB6, read whole):
  `app_active` from wParam; **lost** (0x4F7E5E): 0x699614 set when the music stream plays
  unfaded (+0x8C), `sound_focus_lost` 0x599C40 (read whole: with the digital driver up, +0x84 1
  since 0x599A00, and +0x3C its handle; under +0x90 each effect sample's status kept in 0x6A3258
  as "it played" (Miles' 4) and the sample stopped, `AIL_stop_sample`; then, holding the music
  thread's lock +0xA8 (so it waits for a thread fading or fading in, up to about 1.8 s of the
  window's procedure: MCL-Q26) and +0x90, a stream playing has a thread of the stub 0x59A830
  started, which runs `music_stop_fade` alone once the lock is free: the place kept, faded out,
  paused), the videos paused (0x5977A0), the system's cursor shown and the game's hidden
  (0x50DA20 with 1), 0x699609 set. **Regained** after a loss (0x4F7E09): `music_resume` 0x59AC00
  (the track opened last asked for again: a thread fades the stream out if needed, opens it where
  its fade began and fades it in), the effects (0x599B90, read whole: `AIL_resume_sample` on each
  sample that played and stands stopped, Miles' 8; the flags cleared), the videos, the game's
  cursor shown and the system's hidden, 0x699609 cleared. A track opened without the focus is not
  started (`music_thread` 0x59AA15); an effect asked for meanwhile plays (`play_sample` reads no
  focus).
- **Built** (*provisional*): `timeline::Action`'s `Visit` (Space) and `Up` (another key's
  release: a message doing nothing), `Action::messages` (a click two, everything else one: a
  scroll's Control key and a button's move before it not counted) and `ends_walk`, the ring
  (`QUEUED`, 63: the actions waiting during a walk, the oldest dropped, a click's down first), the
  walk ended by a press, a hotkey and Space (a click's up left behind), `Loop::visit` and
  `reselect`, the visit refused in a recording (`Unplayable::Visit`, the engine's) when the tile
  the lift leaves is an entrance by the mouse-over's facts (without them nothing); the key table's
  `visit` (Space), every map key's release an `Up`; `h3_ui::music`'s focus (`Music::focus`,
  `Queue::focus`: the stub's fade once the lock is free, a stream opened without the focus held
  silent, `music_resume`'s request); the window's sound following `Window::focused()` (the effects'
  streams held where they are, `h3_sdl::Audio::hold`; a cue meanwhile plays). Since T7b1 (the
  review's F4-5, F4-8, MCL-Q25): `Action::Repeat`, a direction key's repeat, dropped while a key's
  step waits (the client's fix; with `--bugs original` a step, as the ring keeps every
  WM_KEYDOWN); `Action::RightPress` and `RightRelease`, the right button's messages (0x20, 0x40):
  the down ends a path's walk, the up ends a button's hold as the left's (`def_button_message`
  0x456338); each focus change of a batch in order (`h3_sdl::Window::focus_changes`). Not built:
  the window's procedure waiting for a fade (MCL-Q26: the client's fix), the cursor without the
  focus (the system's arrow, the game's hidden: the window keeps its own), the videos, the right
  click's help texts (M4).

## 5. The engine's games shown (M4, from T1a, 2026-11-16)

### 5.1 The turn's end and the next day (M4 T1a)

Read (T1 cut in two by the user at its start, 2026-11-16: T1a this, T1b a computer player's moves
in sight): `adventure_command` 0x409A70's End Turn (0x409D12 to 0x409D84), `next_player_turn`
0x4C6FE0 and `player_turn_start` 0x4CC7D0 in full, `covered_view_redraw` 0x4CA5B0, the
adventure manager's computer turn (0x408B9A to 0x408C24), `status_other_turn_create` 0x453250 and
its step 0x4536F0 (the panel's vtable 0x63BB44 +4), `arraytxt_load` 0x5B9CC0's tables to 0x5B9DCF,
`new_day_week_events`' and `new_month`'s name draws (0x4C87A6, 0x4C8FCC); recorded by the harness
(`turn-*` sequences, the situations `seq-turn`, `seq-turn-week`, `seq-turn-month`).

- **End Turn** (item 12; its hotkey E, §4.13): outside the tutorial (game +0x1F69D clear), with a
  hero to go to (`next_hero_exists` 0x4BAB90: `next_hero_find`'s hero able to move and awake) and
  Move Reminder set (0x698778), `message_box` 0x4F6570 style 2 (OK 0x7805 and Cancel, E17 design
  §7.19) with GENRLTXT 56; anything but OK ends the command there. Then `next_player_turn`.
- **The turn's end** (`next_player_turn`, a human here): the scenario's tests (0x5F1610 to
  0x4F2CE0: a map's first end with no town shows "you have lost your last town" with Red's flag,
  a message box with a picture: T2's), each hero of the player's record +0x28 and +0x2C (its
  tavern's) its flag bit 17 cleared; the turn timer stopped; with Autosave (0x698770) the status
  bar's text GENRLTXT 108 (0x40B0E0), the save (0x4BEEA0) and the bar emptied; the record's +0x3D
  (days left without a town) counted down when above 0; the town and the hero deselected
  (0x417570, 0x4175A0: the hero put back, +0x3F and +4 −1). The next colour not out of the game
  whose human flag (+0xE2) is the same as the last's (humans first, then computers); past the
  last `new_day` 0x4C7FE0 (the date, the week's and the month's draws, the income) and the
  colours again. The new player's heroes', its two tavern heroes' and its towns' visiting heroes'
  movement points their maximum (+0x49, +0x4D; 0x4E4D90), a visiting hero's +0x11C cleared.
- **A computer player's start** (+0xE2 or +0xE1 clear): `mouse_set_cursor(2, 0)` (0x4C74FE),
  a shown path cleared and move hero disabled (`path_cancel` 0x419300 with 1, 0, 1; T1a's
  reading had it the hero list's update, corrected at T1b1), one of `AITheme0` to `AITheme2`
  (`random_between(1, 3)` − 1) as the music, the status window's kind 8 asked, then
  `covered_view_redraw` (sleep, move hero, cast and End Turn disabled: items 6, 7, 8, 12; with
  Blackout Computer 0x698790 the covered view drawn; else the lists, the quest log, the chooser
  with kind 8, which builds nothing, the resource bar, every item drawn and the screen shown), the
  view not shown (`view_shown` 0x6989C0 0) and kind 0 asked: the next chooser builds kind 5 (§4.8:
  kind 0 at a computer's turn). Its turn runs at the manager's next message
  (`ai_player_turn` 0x525E80 at 0x408BD8), then `next_player_turn` again.
- **Kind 5, another player's turn** (0x453250, read; its comparison is T1b's: below; the item ids
  and the sand's and glass's fields corrected at T1b1, §5.2): the panel at (614, 400), 176 × 166:
  2190 `AdStatNx.pcx` (0, 0); 2191 `crest58.def` at (20, 51), 58 × 64, its frame the current
  player; 2192 `HourSand.def` at (98, 51), 58 × 64, frame 0; 2193 `HourGlas.def` at (98, 51),
  frame 0; for a human current player (a network's or a hot seat's other human) two
  texts in `medfont.fnt` (colour 1, centred), GENRLTXT 631 at (0, 20) and the player's name at
  (0, 123), each 176 × 31. The panel keeps, per colour, 1 000 plus the sum of a computer player's
  heroes' maximum movement points (`hero_max_movement` 0x4E4D90 each, read at T1b2; 0 for a human
  or a colour out of the game), set when it is built. Its step (the vtable's
  +4, every 50 ms by +0x6C from +0x40): a new current player sets the crest's frame and its value
  again; for a computer player the sand's frame +0x68 steps round its frames and the glass's +0x70
  steps by one towards (value − the heroes' points left) × (frames − 1) / value (all but the last
  frame without heroes); each drawn and shown at once. `status_panel_update` 0x402B90 calls it
  during the computer's turn (0x42E301, 0x42EAB6, 0x42EF6F, 0x42F649, 0x42F86D, 0x5262A6).
- **A human here's start** (0x4C7710): the input queue emptied (`input_flush` 0x4EC570), the shown
  player and the viewing bit the current's; in a hot seat with more than one human the covered
  view and GENRLTXT 14 (M5's handover); the view shown again, the minimap drawn (0x413790 with
  1, 1, 0, 0, 0), the four buttons enabled, the turn timer started, then `player_turn_start`:
  the scenario's tests and the timed events (their boxes: T2's), the resource bar (0x403F00 with
  1, 1), the terrain's music at the view's middle (`adventure_view_enter` 0x419990, §3.11), the
  screen redrawn whole (`adventure_full_update` 0x417420 with 0, 0), the date's window asked for
  3 000 ms (kind 1) and chosen (1, 1, 0), the screen shown; with +0x3D at 0 or more a box style 1
  with the player's flag (picture type 10) and ArrayTxt 128 (the days left) or 129 (the last day)
  (T2's); the selection cleared (0x4175A0), then `hero_select` of `next_hero_find` with (0, 0, 1)
  (centred, §4.13), else the first town's (+0x3E above 0: `town_select` +0x40 with 0, 1); next
  hero's button (0x419450).
- **The week's message** (0x4CCAE5): on a week's first day but the game's first (day 1 and not
  week 1 of month 1), `newmonth.wav` on a month's first week, else `newweek.wav`
  (`play_sound_async`, 30 000 ms, category 3, the sound manager's +0x84 set), the cursor the
  default's frame 0, the adventure dialog's +0x6C set while a box style 1 (OK alone) shows the
  text, cleared after: `message_box_proc` 0x4F08D0 calls `status_panel_update` with 1, so the
  date's window steps behind the box (§4.9: the week's picture every 100 ms to its last frame).
  The text (ArrayTxt's records as `arraytxt_load` copies them, records from 0 with the header):
  on a month's first week with a normal week, the month's: kind 0 (`month_kind` 0x698834) 130
  with the month's name, record 32 + `month_creature` 0x697748; 1, a creature's month, 131 with
  the creature's singular name (the creature table's +0x14) its first letter upper-cased
  (0x618B5F), twice; 2, the Plague, 132; else the week's: kind 0 (`week_kind` 0x697750) 133 with
  the week's name, record 43 + `week_creature` 0x6983FC; 1 134 with the creature's name, upper-cased
  first, twice; 2 (the Deity's) 135 with the Imp's (42) name twice, its +0x44, the Familiar's (43)
  name and the Imp's +0x44 again. The names' draws: `random_between(0, 14)` at every week's start
  (0x4C87A6, a creature's week overwrites it), `random_between(0, 9)` for a normal month
  (0x4C8FCC); the harness forces them (`week_name`, `month_name`).
- **Seen** (the recordings, on the virtual clock): a computer player's turn out of the viewer's
  sight takes no virtual time: everything from End Turn's command to the next day's start
  happens in its millisecond (the key's up, the click's), so the screens show Red's turn, then
  the next day: the view centred on the first hero able to move, the date's window at its first
  frame (the day's, or the week's picture at a week's start), the resource bar with the income,
  the lists' movement bars full; at a week's start the box over it, the cursor the default's,
  the date's window stepping every 100 ms behind the box while it is open, the map standing
  still (its palettes stepping in memory: the redraw after the box shows them); the box's
  hotkey's press draws OK pressed, its release closes the box and the map's idle step runs again
  in that millisecond (the objects' step and the redraw were due). Kind 5 never shows there: it
  is built from this reading with T1b, whose computer walks in sight take time and show it.
- **The harness** (additive): a sequence's `move_reminder` and `rolls` (each draw of a roll its
  value), Enter and Escape among its keys; the timeline's `date` and `player` lines where they
  change; the live part's `[[turn]]` tables, one per turn's start the sequence reaches (its
  millisecond, the current player, its kingdom, the status window shown, the week's and the
  month's kinds and names: `Mem.calendar`), what the viewer takes for the next day in Part A
  (Part B: the engine's events).
- **Recorded, not read** (*provisional*): at the turn's change a redraw's deadline already passed
  moves to 180 ms from now without an objects' step (`turn-question` at 1060: memory's deadline
  820 became 1240, +0x100 unchanged; `turn-day` at 160, its deadline 180 still ahead, kept); a
  box's opening and the cursor it restores draw the cursor at the mouse now (the click's point at
  700, 711 drawn at 710).
- **Built** (*provisional*): the common crate's `h3_ui::message` (a copy of the client lane's
  `h3_view::message` trimmed to styles 1 and 2 without pictures, with an origin comment: `layout`,
  `Open`); the live part's `Turn` and `Calendar` (`Live::turns`, the binary's `[[turn]]`); the
  module `turn` (the tables' `[map.turn]`: the date's window asked 3 000 ms, `newweek.wav`,
  `newmonth.wav`, the Deity's creatures 42 and 43; `starts_week`, `sound`, `question`,
  `message`, the catalogue's keys `map.turn.end`, `map.turn.month`, `map.turn.month-creature`,
  `map.turn.plague`, `map.turn.week`, `map.turn.week-creature`, `map.turn.week-deity` and the
  families `month-name`, `week-name`; the Deity's growth the caller's, the binary's from
  `CRTRAITS.TXT`'s column 11, its names not upper-cased: the reading names none); a sequence's
  `move_reminder`, `rolls` (accepted), `Return` and `Escape` (`Action::BoxKey`, `BoxKeyUp`); the
  timeline's `Start::player`, `move_reminder`, `question` and `turns` (`NextTurn`: the facts and
  the week's box laid out), `Cursor::kind` (`CURSOR_TYPE`, `DEFAULT_CURSOR`), `Draw::message`,
  `State::date` and `player` (the `date` and `player` lines, the `cursor` line's type),
  `panels::id::END_TURN`; the loop's End Turn (the question, `Loop::turn_change` as read: the
  kingdom the turn's, the selection's window memory's for the same hero or town else its
  choice's, the turn's hero found by the mouse-over's facts else its choice, the whole screen
  drawn, the date's window asked and built twice with its sound, the hero chosen centred or the
  town, next hero's state, the deadline above, the week's sound and box), a box's own loop (the
  map standing still, the week's box stepping the date's window, none while the mouse holds one
  of its buttons; its presses with `button.wav`; its click closing it, Cancel and the week's OK
  to the idle step, the question's OK to the turn's change; the rest of the millisecond's input
  dropped at a box's opening and at a turn's start); the layout's `[message]` and `[cursor]`
  `default_def`, `default_hot`; the key table's `Context` (`Map`, `Message`) and
  `Command::Message` (`box-ok` Enter, `box-cancel` Escape: Escape the window's quit with no box
  open). The binary: `Painter::boxes` (the question and each turn's message laid out in
  `medfont.fnt`, framed in the viewer's colours, the text 5 pixels left of centre with `--bugs
  original`, centred else: CLT-Q28), the box drawn over the scene, the default cursor drawn and
  as the hardware one, the window's keys by the box's context. Not built: the gate's check of the
  box's assets (the layout lists them, `AdventureLayout::names`), the tutorial's test (the viewer
  plays none), the computer's turn shown and kind 5 (T1b).
- **Checked:** `frames --only <id> --reuse` on the seven sequences: every frame exact (`turn-day`
  22, `turn-question` 14, `turn-week` 16, `turn-week-creature` 12, `turn-month`,
  `turn-month-creature`, `turn-plague` 9 each), the viewer's timelines the recorded ones line for
  line (`<id>-frames.txt` kept); `drawn` the 50 situations and 35 sequences recorded before the
  same, then `--record`; unit tests (the box's layout and buttons in `h3-ui`; the turn's texts by
  kind, the Deity's among them; the turns replayed headless; the question cancelled and
  answered, by keys and the mouse with their sounds; the week's box stepping the date; a box
  emptying the queue; a turn's hero, town or nothing selected, one not given refused; the facts'
  hero; the `[[turn]]` tables read and refused; the box's key context), 100 % coverage; the
  window under Xvfb (`turn-question`, `turn-week`, `--check 10`): 60 of 60 frames read back
  exact, 63 of 63 made as the same frame composed afresh, 59 of 59 changes the headless loop's;
  live after `turn-question`'s inputs E's question opened (the new day's hero able to move),
  Escape cancelled it without quitting, Enter's OK with no turn left did nothing (71 of 71
  exact).

### 5.2 A computer player's moves in sight (M4 T1b1)

Read (T1b cut in two by the user at its start, 2026-11-17: T1b1 the reading and the recordings,
T1b2 the viewer playing them): `ai_player_turn` 0x525E80 to its heroes' turns, `ai_hero_turn`
0x5261F0 to its walk, `ai_hero_walk` 0x42FEE0 and `ai_hero_step` 0x42FC50 around their calls,
`step_seen` 0x480000 and `tile_or_neighbour_seen` 0x41A750 whole, kind 5's panel
(`status_other_turn_create` 0x453250: its items) and its step (`status_other_turn_step` 0x4536F0)
whole, `hero_select`'s computer branch (0x417DF0 to 0x418060), `covered_view_redraw` 0x4CA5B0's
Blackout branch; recorded by the harness (`ai-walk`, `ai-walk-slow`, `ai-walk-fast`,
`ai-walk-blackout`, `ai-walk-fog`, held in `clients/map/to-record.toml` until T1b2 moved them
into `sequences.toml`; situations `seq-turn-ai`,
`seq-turn-ai-fog`), each twice with the same timeline.

- **The turn** (after §5.1's computer start, at the manager's next message): `ai_player_turn`
  ticks the adventure (0x4ED490) and asks `status_window_choose` with 0, 1, 1: kind 5 built
  (0x415F20), drawn and shown. Then its heroes one at a time (0x526A90 the next) through
  `ai_hero_turn`, then a second pass over those with points left and awake; at its end
  `adventure_hero_stop` with 0, 1 (the last hero put back on its tile) and the cursor shown again
  (`mouse_show` 0x50D5B0 with 1); then `next_player_turn` (§5.1).
- **A hero's turn** (`ai_hero_turn`): kind 5's step (`status_panel_update` with 0, 0x5262A6);
  with points left `view_shown` is set when neither Blackout Computer nor a network game and the
  viewer sees the hero's tile or a neighbour (`tile_or_neighbour_seen`: any of the nine tiles
  inside the map with the viewing player's bit in its vision word), else cleared. A hero not yet
  the player's selected one: the selected one put back (`adventure_hero_stop` 0, 1) and this one
  selected with 1, 0, 1 (`hero_select`: lifted; when seen `view_shown` 1 and the view's corner
  its tile less (9, 8), never clamped, so the map's border shows past an edge, the view drawn and
  the screen shown at once; for a computer neither the lists nor the status window built again,
  and the minimap's draw returns at once in a computer's turn, §4.4). Its planning and the walk's
  choice after that are not read.
- **The walk** (`ai_hero_walk`: each node of its path through `ai_hero_step`, no wait between
  steps): a step the viewer sees (`step_seen`: the hero's tile or the step's destination, each or
  a neighbour; never under Blackout Computer) hides the cursor (`mouse_hide` counts, so it stays
  hidden until `ai_player_turn`'s `mouse_show` at the turn's end); then `hero_move_step` as a
  human's (§3.5): `view_shown` for that step (its start or end tile seen; 0 for a computer under
  Blackout), the hero's tile moved at the animation's start, the view's corner the new tile less
  (9, 8) when shown, the frames at Computer Walk Speed (`option_computer_walk_speed` 0x698758 by
  `walk_frame_pixels` and `walk_frame_times`: 2 three frames of 50 ms, 10, 12 and 10 pixels; 3
  two frames of 50 ms, 16 pixels each; 4 one draw with no wait; 5, which the system options set
  with Blackout, lies past the tables and was not recorded alone), the movement points taken after
  the animation. An unseen step draws nothing and takes no time.
- **Kind 5's step** (`status_other_turn_step`, read whole; §5.1's paragraph corrected by it: its
  items are 2190 to 2193, and +0x68 is the sand's frame, +0x70 the glass's): nothing until the
  clock is 50 ms (+0x6C) past its last step (+0x40); a new current player sets the crest's frame,
  hides the sand and the glass for a human (the step ends there) or shows them for a computer,
  whose value becomes 1 000 plus the sum of its heroes' maximum movement points (the panel's
  build sets it for every colour already, T1b2), the glass at 0. For a
  computer then: the points left summed over its heroes, at most the value; the glass one frame
  up while below (value − left) × (n − 1) / value (n the glass's frames, 10), never down; the
  sand one frame on, round its 10; both and the crest drawn and shown at once. Its callers in a
  computer's turn: each hero's turn's start (above) and the planning's sites (0x42E301,
  0x42EAB6, 0x42EF6F, 0x42F649, 0x42F86D; not read). Which one steps it during a walk is not
  read: the recordings show one step at each seen step's first millisecond (a step lasts 100 or
  150 ms, past the 50 ms gate) and none at the unseen ones, which fall in the panel's first
  millisecond.
- **Seen** (the recordings, seed 1, Computer Walk Speed 3 unless said): `ai-walk`: E's key up at
  160, and in that millisecond Red's turn ends and Blue's starts: kind 5 (Blue's crest, sand and
  glass at 0), the view centred on Blue's hero (at 0 on (5, 26); the view (−3, 18), the map's left
  border showing), the minimap's place showing a shield, several of the panel's buttons blank,
  no cursor (the busy one, the default's frame 2, hidden: the timeline's `cursor` line keeps its
  type and frame), the first step's first frame drawn (the hero onto (6, 26), offset 16). Then a
  step every 100 ms (its second frame at 50), the view one tile on and kind 5 stepped at each
  step's start; 15 steps east, then north-east, to (20, 24) (the `points` line lags a step: the
  price is taken after the animation); at 1660 Blue's
  turn ends and Red's next day starts in that millisecond as in §5.1 (the view on Red's hero, the
  adventure arrow again). `ai-walk-slow` (speed 2): the same path, a step every 150 ms (offsets
  22, 10, 0), the turn's end at 2410. `ai-walk-fast` (speed 4) and `ai-walk-blackout`: the whole
  turn in E's millisecond, their timelines the same as each other's and shaped as T1a's
  `turn-day`; Blue's hero on (20, 24) the next day (the `[[turn]]` table's heroes). `ai-walk-fog`
  (Blue's hero in Red's fog, x 0 to 9): its first three steps unseen (in E's millisecond), the
  fourth, onto (9, 26), seen by the destination's explored neighbour: the view centred on a hero
  under the fog (MCL-Q31); the next step brings it out, then as `ai-walk` to (20, 24), the turn's
  end at 1360.
- **The harness** (common, additive; the runbook's "A computer player's turn"): a sequence's
  `computer_speed`, `blackout` and `seed` (`xdd.dll`'s 8.: the game seeds its generator once,
  with the running clock's time, so without a seed no two runs of a computer's turn walk alike;
  set before Begin and again at the sequence's 0); the timeline's `other` lines (kind 5's frames,
  `Mem.other_turn`); the `[[turn]]` tables' `heroes` and `boats` (the heroes standing, as the live
  part's: a computer's moves out of sight show there) and kind 5's `status` in them;
  `frames --sequences <file> --no-check` for sequences the viewer cannot play yet; the `player`
  line (an integer the timeline could not print: no earlier sequence changed the player across a
  millisecond).
- **The computer's screen** (T1b2, read: `covered_view_redraw` 0x4CA5B0 and `ai_shield_draw`
  0x4CA780 whole, `minimap_draw` 0x412C40 to its first tile): at a computer player's start (§5.1)
  sleep, move hero, cast and End Turn are disabled (items 6, 7, 8, 12: their disabled frames, the
  blank buttons); without Blackout Computer the lists and the quest log updated, the chooser asked
  (kind 8: nothing built), the resource bar, every item drawn and the whole screen shown, all for
  the viewing player (the lists, the quest log and the resource bar stay Red's through Blue's
  turn); then, for a computer current player, the shield: `aishield.pcx` from its (0, 0) at the
  minimap's area (630, 26, 144 × 144: the dialog's area 1), that area shown, and the manager's
  +0x38C set. `minimap_draw` in a computer's turn (outside a network game) draws the shield when
  +0x38C is clear and returns at once in every case, so every minimap draw of the turn (a hero's
  choice, a step's view move) leaves it standing; `adventure_full_update` (0x417478) clears
  +0x38C at the next human's start, whose minimap draw then draws the map. With Blackout
  Computer the view is drawn covered between the same disabled buttons (not compared: the turn
  falls in End Turn's millisecond).
- **Built** (T1b2, *provisional*): the live part's `Status::Turn` (kind 5: `crest`, `sand`,
  `glass` and the panel's `value`, the `[[turn]]` status's, required) and the `[[turn]]` tables'
  `heroes` and `boats` (`Turn::heroes`, `boats`; `LiveHero::read`, `LiveBoat::read`, the
  binary's readers moved into the library); the layout's `[status_other]` (2190 `AdStatNx.pcx`,
  2191 `crest58.def`, 2192 `HourSand.def`, 2193 `HourGlas.def`), `[panels]` `computer` (6, 7, 8,
  12) and `shield` (`aishield.pcx`, drawn opaque from its corner over the dialog's area 1:
  144 × 144, no index 0), `[cursor]` `busy` (2); the tables' `[map.status.other]` (`step` 50,
  `sand` 10, `glass` 10; `OtherArt::stepped`); `Live::computer` and `Draw::computer` (the four
  buttons disabled, the shield instead of the minimap), `Draw::heroes` (the map's heroes on
  their tiles: a computer's moves); a sequence's `computer_speed` (2 to 4), `blackout` and `seed`
  (accepted); `Sequence::heroes` (the `hero` lines), `turn::placed` (a table's standing heroes by
  owner and class), `turn::walks` (a computer's one hero, its kingdom's selected one, and its
  steps: the `hero` lines from its turn's millisecond to the next turn's); `NextTurn::heroes`,
  `walks`, `Steps`, `Start::computer` (`Computer`: the speed's frames as the hero speed's of that
  number, Blackout). The loop: a turn whose status is kind 5 is a computer's
  (`Loop::computer_start` after the viewer's turn's end, `turn_end`, whose deadline rule moved
  there from the next day's start): the busy cursor, move hero off, the viewer's selection cleared,
  the lists drawn for the viewer, kind 5 built (the crest the player, the facts' value); each hero
  selected (lifted, the view centred and drawn when seen), each step's start kind 5's step (its
  50 ms gate), the steps the recording does not show between two `hero` lines taken unseen (the
  hero to the step's start, the points the recording's), a seen step a human's (the cursor hidden,
  the view centred, the frames at Computer Walk Speed), an unseen one no time and no draw; the
  minimap's draw and the chooser doing nothing meanwhile, the input dropped (the mouse's point
  kept); at the end the hero put back, the adventure arrow shown, the redraws missed caught up
  (recorded, not read: `ai-walk` at 1660 two steps, the deadline 1840, the next day's whole redraw
  showing the last, unchanged at 1840), then the next turn (`day_start`, T1a's, with the table's
  heroes placed; another computer's played on). The timeline's `other` line (`State::other`).
  Speed 4's single draws: `Loop::take_held`, `timeline::play_held`, `Change::held`; the window
  shows each for `HOLD_MS` (20 ms, *provisional*) of its own clock, the map's clock held. MCL-Q31
  as the original's in both modes; MCL-Q30's sound left as T1a built it. Not built: the turn's
  music and sounds, a human current player's texts (a hot seat's), the covered view under
  Blackout Computer (it falls in End Turn's millisecond), a computer with several heroes.
- **Checked:** `frames --only <id> --reuse` on the five sequences: every frame exact (`ai-walk`
  34, `ai-walk-slow` 50, `ai-walk-fast` and `ai-walk-blackout` 5 each, `ai-walk-fog` 30), the
  viewer's timelines the recorded ones line for line (`<id>-frames.txt` kept); the five moved into
  `sequences.toml`, `to-record.toml` removed; `drawn` the 50 situations and 42 earlier sequences
  the same, then `--record`; the window under Xvfb (`--check 10`) on `ai-walk-fast` and `ai-walk`
  every frame read back exact and every change the headless loop's, and on `ai-walk`'s walk at
  speed 4 (a scratch map folder) its 15 held draws shown, read back exact and each the headless
  loop's; unit tests (the five replayed headless, the computer's screen at 160 and the next day at
  1660, the unseen steps, Blackout and speed 4's held draws, the replay's and the headless play's
  held draws, a computer's turn refused or chained, from a town selected and without points, kind
  5's step and window, the turn tables' heroes and boats read and refused, `placed` and `walks`,
  the four buttons, the shield, the sequence's options and `hero` lines);
  `RUST_TEST_THREADS=1 check.sh --no-coverage` all gates; coverage outside `check.sh` 100 % lines,
  regions and functions.

### 5.3 The finds told (M4 T2a1)

Read (T2 cut in four by the user at its start, 2026-11-17: T2a the finds told, T2b the questions
and choices, T2c a level-up's choice, T2d the map changed by a visit; T2a cut again into T2a1, this
reading and the recordings, and T2a2, the viewer): `message_box_picture` 0x4F4EB0 whole,
`status_resource_set` 0x416060 and `status_text_set` 0x416210 whole, `status_resource_create`
0x451220 but the amount's stream, `visit_resource_pile` 0x4A4BE0 whole, and the boxes of
`visit_windmill` 0x4A7FC0, `visit_learning_stone` 0x4A6330, `visit_star_axis` 0x4A3DC0,
`visit_temple` 0x4A6200, `visit_witch_hut` 0x4A8080, `visit_shrine` 0x4A5610 (its texts from
`visit_object` 0x4A84F0), `visit_magic_well` 0x4A3730, a sign's case (0x4AA056) and the plain
artifact pickup (`visit_artifact` 0x49F7E0, `artifact_pickup_remove` 0x49E170); `grant_rewards`
0x49FA90's boxes located (their pictures' types; which text for which part not read). The turn's
two boxes: the client lane's reading of `scenario_condition_met` 0x4F2CE0 (E27 design §5.1) and
§5.1's of `player_turn_start` 0x4CC7D0. Recorded by the harness (the sequences in
`clients/map/to-record.toml`, the situations `seq-find-*` and `seq-turn-no-town`).

- **The box** (`message_box` 0x4F6570; E17 design §7.19, §12.21): every find told is a box of
  style 1 (OK alone) at the screen's middle with at most three pictures (type, subtype), shown
  only for a human here (each handler's last argument); Pandora's Box and an event
  (`grant_rewards`) use `message_box_pictures` 0x4F7690, boxes of up to eight. No handler plays a
  sound with its box. A box with pictures holds a hidden choice frame per picture (0x7809, then
  0x780A: never drawn, as the client lane's box leaves it), one without only its OK.
- **A picture** (`message_box_picture`, read whole; the slot's +0x8 its DEF, +0x18 its caption,
  +0x28 its frame, the common tail the sizes as E17 read it): 0 to 6 `resour82.def`, the frame the
  type, the caption the subtype above 0 (`decimal_format`), none for 0, below −100 000 the
  subtype + 100 000, else GENRLTXT 4 with its negation; 8 `artifact.def`, the artifact's frame and
  name; 9 the spell (E17's); 10 `crest58.def`, the colour's frame and name (`player_colour_names`);
  11 to 16 the luck's and morale's (E17's: `ilck82.def`, `imrl82.def` frames 4, 3, 2, no caption);
  17 `pskill.def` frame 4, the subtype (−1 GENRLTXT 443, 0 none); 20 `secsk82.def` frame the
  subtype, the skill subtype ÷ 3 − 1 at the level subtype mod 3 (`skill_level_names`, a space,
  the skill's name); 21 `twcrport.def` frame the creature (the subtype's low word) + 2, its count
  the high word (0 the plural name alone, else `count_name_format` with the singular for 1, the
  plural else; creatures 0 to 150, else no name); 22 to 30 a town's building
  (`town_building_name` with type − 22, the subtype); 31 to 34 `pskill.def` frame type − 31, the
  subtype 0 no caption, else `count_name_format` when its high word is 1, else
  `plus_count_name_format`, with the skill's name (`primary_skill_names`); 35 `pskill.def` frame
  5, `count_name_format` with GENRLTXT 388; 36 `resource.def` frame 6, its caption as the
  resources'; 7, 18 and 19 `resour82.def` frame the type, no caption.
- **The finds read** (each handler's human path; its record a line of ADVEVENT unless named):

  | Object | Its box | Then |
  |---|---|---|
  | Windmill (112) | 170 with the resource (type the resource, subtype the amount); 169 alone when empty | the resource given |
  | Learning Stone (100) | 143 with the experience (17, the points); 144 alone when visited | the experience, the marks, `hero_level_up` |
  | Star Axis (61) | 100 with Spell Power (33, subtype 1: "+1 …"); 101 alone when visited | +1 (Marletto Tower, the Garden of Revelation, the Mercenary Camp the same code: their records not read) |
  | Temple (96) | 140 with the good morale (14, no caption); 141 alone when visited | +1, +2 on the week's seventh day |
  | Witch Hut (113) | 171 with the skill's name (`c_sprintf`) and the skill (20, 3 × skill + 3: Basic); with the name alone 172 when known (0x4A814F), 173 when eight skills (0x4A8183; T2a2 part B's reading, T2a1's had 173 for both); 190 alone with none | the skill at Basic |
  | Shrine (88 to 90) | `shrine_text_format` with ADVEVENT 127, 128 or 129 (by the level, `visit_object`'s) and the spell's name, with the spell (9); a refusal appends 174 (known), 131 (no Spell Book) or 130 (Wisdom) and shows no picture | the spell learned |
  | Magic Well (49) | 77, 78 or 79 alone | §10 of the bonuses' survey |
  | Sign (91) | the map's text, else RANDSIGN by its column mod 25 (`sign_default_texts`), alone | nothing (an Ocean Bottle, 59: then removed as a pile is, below) |
  | Artifact (5, the plain pickup) | `artifact_pickup_texts` by the artifact, with the artifact (8) | the artifact given, then removed as a pile (the pickup's sound, the dissolve), `hero_level_up` |
  | Resource pile (79) | none: the status window's kind 6 | removed (below) |
  | Event (26), Pandora's Box (6) | `grant_rewards`' boxes: the luck (11, 13), morale (14, 16), experience (17), secondary skills (20), mana (35), the resources, the artifacts (8), the spells (9), the creatures (21) | §7.4 of the rewards' survey |

- **Kind 6, a resource found** (`status_resource_set`, read whole; its only callers a pile's
  visit and a guarded pile's): the resource, the amount and the text into the adventure manager's
  +0x3A0, +0x3A4, +0x3A8, kind 6 asked until 5 000 ms from now, the chooser at once (1, 1, 1) and
  the resource bar redrawn. The pile's text: ADVEVENT 113 with the resource's name, its first
  letter lower-cased (`resource_names`, `c_sprintf`). Its panel (`status_resource_create`): at
  (614, 400), 176 × 166; 2000 `AdStatOt.pcx`; 2100 the text in `smalfont.fnt` at (10, 10), 156 ×
  146, colour 4, centred; with a resource (at least 0) 2103 `resour82.def` at ((176 − its width) /
  2, 50), the resource's frame, and 2102 the amount (a decimal) in `smalfont.fnt` at ((176 − its
  width) / 2, the DEF's height + 55), as wide as it and the font's height, colour 1, centred.
- **Kind 7, a text** (`status_text_set`, read whole): asked only by a network game's send and
  receive (0x4CB08E, 0x4CBDA3), until a millisecond ago, so it shows until the chooser picks
  another; no visit asks it: not M4's (the network's chat, with live play).
- **A pile taken** (`visit_resource_pile`, read whole): the owner gains the resource (gold the
  word × 100); for a human kind 6; then the palette's cycling held off, the view drawn and shown
  (`view_draw_here`, `view_show_step`), the pile removed (`remove_map_object`), and with the view
  shown one of `pickup01` to `pickup07` (`random_between(1, 7)`, `pickup_sound_format`) started,
  the mouse hidden, the rectangle (192, 160) 224 × 224 saved (`screen_save_rect`), the view drawn
  again without the pile and that rectangle dissolved into it in steps of 65 ms
  (`screen_dissolve`), the mouse shown and the cycling restored. An artifact's and an Ocean
  Bottle's removals are the same after their boxes (`artifact_pickup_remove`, 0x4A9B79). The
  rectangle is the view's middle seven tiles, where a hero visiting by a step stands beside the
  object (the view centred on the hero first).
- **The rewards' boxes** (`grant_rewards` 0x49FA90's human path, read 2026-11-17 for T2a2): the
  box's text starts as the map's (the function's first argument), its pictures a vector of (type,
  subtype) pairs; a part pushes its picture and, when the box's text is empty, sets it to the
  part's own line (ADVEVENT by `advevent_text_pointer`'s +0x20 + 4n, `%s` the hero's name). A box
  is shown by `message_box_pictures` 0x4F7690 (centred) when a group ends holding a picture (after
  the luck 0x4A0121, the resources 0x4A033C, the artifacts 0x4A04F1, the spells 0x4A0717, the
  creatures) and when it holds eight (`reward_box_flush_full` 0x4A0B00), its text emptied after
  each: **the map's text shows in the first box alone**, every later box opens with its first
  part's text.

  | Part (record) | Picture (type, subtype) | Its text |
  |---|---|---|
  | experience (+0x50 above 0; times the Learning, truncated) | 17, the amount | 175 "%s learns something." |
  | primary skills (+0x78, each above 0) | 31 + the skill, the value | 175 |
  | secondary skills (+0x80, each raised or learned) | 20, 3 × skill + 2 + level | 175 |
  | spell points (+0x54, not 0) | 35, the amount | 176 below 0, else 177 |
  | morale (+0x58, not 0) | 16 below 0, else 14 | 178, 179 |
  | luck (+0x59, not 0) | 13 below 0, else 11 | 180, 181 |
  | resources (+0x5C, seven, each not 0) | the resource, the amount (a loss less 100 000) | 182 a loss, else 183 |
  | artifacts (+0x90, while the backpack holds fewer than 64) | 8, the artifact | 183 |
  | spells (+0xA0, with a Spell Book, level at most 2 + Wisdom, not known) | 9, the spell | 184; 188 when the box holds a picture already (0x4A05C4), even over the map's text |
  | creatures (+0xAC, seven slots) | 21, count << 16 \| creature | 185 for one (the singular), else 186 (the plural) |

  After the creatures' box `army_dialog_with` takes those without room, then the experience is
  given. Recorded (`find-event`: luck 1, mana 5, 500 gold, 5 Halberdiers, no text): the spell
  points pushed first take the first slot (left), the luck the second (the harness's item order
  lists them the other way); "Mephala gains magical energy." (177), "Mephala has found treasure."
  (183), "Halberdiers join Mephala's army." (186). The resource bar shows the gold as the second
  box opens (1060); the hero's slot (its movement bar), its luck, spell points and army show after
  the last box (2260): the event fires inside the step (`hero_move_step` 0x481741), before the
  step's end draws the slot. **An oddity:** two or more spells in the first box replace the map's
  own text with 188 (an event or a Pandora's Box giving spells and nothing before them): the
  map's text is lost; built as the original's (a question for the review list, not recorded).
- **The turn's boxes:** at a turn's end with heroes but no town (`scenario_condition_met`, the
  days without a town −1 become 7) GENRLTXT 7, and at each later turn's start while the days run
  (`player_turn_start`, +0x3D at 0 or more) ArrayTxt 128 with the days left (129 on the last),
  each an OK box with the player's crest (10, the colour): both open with the player's name, empty
  in a single scenario (", you have lost your last town. …", ", you only have 6 days left …":
  CLT-Q100, answered (b) for the client lane: the viewer names the player as the shell does, the
  empty name the comparisons' alone).
- **Seen** (the recordings, hero speed 4, Enter's press at 1000 and release at 1060): the step and
  the box in one millisecond (100: the step moves the hero onto the entrance, the Windmill's, the
  Witch Hut's, the Temple's, the event's, and as their `hero` lines show the sign's, the Stone's,
  the Axis's and the Shrine's; only the pile and the artifact, which block their tile, leave the
  hero beside them: T2a2 part B's correction of T2a1's list),
  the view centred on the hero, the box over it with the default cursor; Enter's press draws OK
  pressed, its release closes the box and redraws (the objects' step due then). The boxes' places
  as the client lane's layout gives them: 320 × 384 at (240, 108) for a long text with a picture,
  448 wide for a longer one, 256 × 192 at (272, 204) for the sign's line alone. The pile: kind 6
  and the first dissolve's step at 100, the next at 165 to 555 (65 ms each, only the pile's pixels
  changing), the idle step at 620, kind 6 to 5 100. The artifact: the box closed at 1060 with the
  dissolve's first step, the rest to 1515. The event: three boxes, each opening in the millisecond
  the last closed (luck and mana with "<hero> gains magical energy.", the gold with "<hero> has
  found treasure.", the creatures with "<creatures> join <hero>'s army.": ADVEVENT 175 to 188 by
  the box's part). The turn: End Turn's release (160) opens GENRLTXT 7's box; Enter's release at
  1060 ends the turn, Blue's unseen turn and the next day fall in that millisecond, and the days
  left's box opens over the next day's whole redraw.
- **The harness** (additive): the live part's `[[message]]` tables, one per box opened in a
  sequence (`Mem.message_box`: its place, its texts, its pictures as DEF, frame and caption, its
  buttons) and `[[found]]` tables, one per kind 6 built (`Mem.found`: the resource, the amount,
  the text), after the `[[turn]]` tables (since the labels task every text and caption as the
  records it was made of, `h3lod.label`; the runbook's "The kept texts as labels"); the situations' bodies (`h3_map_view::situation`: a
  pile's `amount`, a Shrine's `spell`, a Witch Hut's `skills`, an event's `rewards`, a hero's
  `experience`; the bodied objects among the writer's placed objects).
- **For T2a2:** the box's pictures (`h3_ui::message` gains the client lane's slots and their
  layout); each find's box composed from its facts (the map's object and body, the live part's
  entrance word and hero; Part B the engine's events) through the catalogue (ADVEVENT, ARTEVENT,
  RANDSIGN, GENRLTXT, ArrayTxt and the names' files); `grant_rewards`' texts and its boxes' parts
  read; kind 6's panel and its 5 000 ms; an object taken (the level's index built again, the view
  drawn without it, the dissolve by `h3_render::Screen::dissolve_rect`); the pickup's sound (the
  roll at 0x4A4D18 forced or the viewer's own draw: a review item).
- **Built** (M4 T2a2 part A, *provisional*): the common crate's `h3_ui::message` gains the client
  lane's pictures (copied with their tests: `Picture`, `slot_ids` from `PICTURES`, `SLOTS`,
  `pictures` for `message_box_pictures`, `Rows` with CLT-Q77's profile, `Slot`, `row_xs`; new
  `told`, `message_box`'s OK box with up to `TOLD_SLOTS` (3) pictures, its text at x 20 with `--bugs
  original` and centred else; `CHOICE` 0x7809 the hidden frames' first id, not built; the layout's
  `caption_font`, `smalfont.fnt`). The module `finds`: `picture` (every type of
  `message_box_picture` but a town's building, 22 to 30: the tables' `[map.finds]` DEFs, the
  captions through the catalogue), `Find` (the Windmill's, the Learning Stone's, the Star Axis's, the
  Temple's, the Witch Hut's, the Shrines' and a sign's facts: `Find::of` from the class, the
  entrance word (the Windmill's resource bits 0 to 3 signed and amount 13 to 16, the Witch Hut's
  skill 13 to 19, a Shrine's spell 13 to 22), the hero's mark and the contents' "known" of the
  live part's `[hover]`, a sign's text from the map's body; `told`, the box's text and pictures as
  §5.3's table (a known skill's Witch Hut 173 then: part B tells 172, the table corrected);
  `visited`, the find as its visit leaves it; `gain`, what the panels show of the visit),
  `town_lost` and `days_left` (the player's name the colour's, CLT-Q100 (b), empty with
  `--bugs original`; 129 at one day left, not read). The catalogue's keys `map.find.*` (23: the
  captions' formats and the finds' ADVEVENT records), `map.turn.town-lost`, `.days-left`,
  `.last-day` and the families `skill-level` (SKILLLEV 0 to 2), `sign` (RANDSIGN's 25); the tables'
  `[map.turn]` `town_days` (7). The timeline: `Start::finds` (`Found`: the entrance tile, the
  first and the later box, the gain) and `Start::town` (`TownBoxes`); a walk's end on a find's
  entrance opens its box in that millisecond, the queue emptied (`Loop::tell_find`); its close
  shows the gain (the resource bar's amount, the selected hero's window's primary skills and
  morale, +2 on the week's seventh day: recorded at 1060, `find-windmill`, `find-axis`,
  `find-temple`), then the idle step; the scenario's test at the viewer's turn's end
  (`Loop::town_test`: heroes and no town, the days −1 at 0 become `town_days` with the warning's
  box, the turn's change going on at its close; down to their last refused, the elimination not
  built), the days counted down at each turn's end, the days left's box at a human day's start
  before the week's (`waiting`: a box opens as the last closes), its close building the
  selection's window again (recorded, not read: `turn-no-town`'s date's window unstepped at 2060,
  as `hero_select` after the box would build it). The binary lays the boxes out (`Painter::told`:
  each picture's DEF decoded for its size), the finds by the mouse-over's entrance tiles. The facts'
  sources: the Windmill's, the Witch Hut's and the Shrine's from the live part's entrance words;
  the Stone's, the Axis's and the Temple's visits from its marks; a known skill or spell from its
  contents (else not known); a sign's text from the map; the Learning Stone's 1 000 the tables'
  (no Learning known); a Spell Book and Wisdom taken as present; the days without a town −1 at 0.
  Not built: the visits' other results (experience, skills, spells: none on screen), a level-up,
  the Magic Well, a pile's, an artifact's and an event's (part B), kind 6.
- **Checked** (M4 T2a2 part A): `frames --only <id> --reuse` on the eight sequences recorded in
  this sandbox: every frame exact (`find-windmill`, `find-stone`, `find-axis`, `find-temple`,
  `find-witch-hut`, `find-shrine`, `find-sign` 7 each, `turn-no-town` 10), the viewer's timelines
  the recorded ones line for line (`<id>-frames.txt` kept); the eight moved into
  `sequences.toml`; `drawn` the 50 situations and 47 earlier sequences the same, then `--record`;
  unit tests (the boxes' pictures in `h3-ui`; every picture type, the finds' facts, boxes, visits
  and gains, the turn's two boxes by profile; the finds and `turn-no-town` replayed headless, a
  find told again, a gain at the close, the warning and the days left, the days' box before the
  week's), 100 % lines, regions and functions of both crates.
- **Built** (M4 T2a2 part B, *provisional*): `finds` gains the Witch Hut's 172 (known) beside 173
  (eight skills: the facts do not tell, so never), a pile (`Find::Pile`: the resource the
  subclass, the amount the entrance word, gold's times 100; no box, `Find::found` its kind 6 with
  ADVEVENT 113 and the name's first letter lower-cased), an artifact's plain pickup
  (`Find::Artifact`: the `artifact-event` family's text and the picture; a pile or an artifact with
  a message or guards is T2b's), the Magic Well (77, 78, 79 alone: the day mark from the facts, the
  maximum `full_mana`, 10 × Knowledge without Intelligence; unit tests only), `Find::taken`,
  `rewards` (the table above: `Reward`, each box with what shows as it opens, and the gain after
  the last), `pickup` (the pickup's sound in turn from `pickup01`: the viewer's own choice for the
  game's `random_between(1, 7)`, a review item). `Gain` holds the seven resources, the luck, the
  spell points and the creatures joining (`joined`: the slot of their kind, else the first empty
  one; none without room). The live part's `Status::Found` and the layout's `status_found` (the
  panel above, resour82.def's 82 × 93 written into the layout); `status::window` draws it. The
  tables' `[map.finds]` gain `found_ms` (5 000), `dissolve` (192, 160, 224 × 224), `dissolve_ms`
  (65), `pickups` and `artifact_skills` (each artifact's primary skills from the packs, shown at a
  pickup's end: `find-artifact`'s Centaurs Axe +2 Attack at 1580; the artifact taken as worn). The
  timeline: `Found` gains `first` as a list (each box with its `Gain`), `again` optional, `found`,
  `taken` (the object's index) and `event`; a key's step onto a taken find visits it from beside
  (`Loop::visit_beside`: the hero lifted and turned, left on its tile, its points spent, its slot
  and the minimap drawn): a pile's resources shown and kind 6 asked (the chooser's kind 6 until
  `found_ms`), an artifact's box over the mouse shown; then `Loop::take`: the view drawn, the
  object put in `Draw::gone`, the pickup's sound, the mouse hidden and `Draw::dissolve` (the draw
  before, the rectangle, the step) at the start and every `dissolve_ms`, the palettes' deadline
  moving with their cycling held, the actions given meanwhile waiting; eight steps on the view
  without it, the gain left for the end (the artifact's skills), the step's end (`Loop::finish`)
  and the idle step. An event's boxes (`message_box_pictures`, `h3_ui::message::pictures`) open one
  after another; at an event on a walk's last tile the hero's slot is drawn after them, then the
  scenario's test (*provisional*: its place after the boxes not read). The binary finds the events
  by their objects (drawn nowhere, so on no tile's record), names the hero as the status window
  does, rebuilds each level's index for the objects gone (a spare set kept for a dissolve's two
  draws), and composes a dissolve's step from both draws with `h3_render::Screen::dissolve_rect`
  (as it is; the window widens such a frame whole). Not built: a path's walk onto a pile or an
  artifact (a key's step only), an event the map keeps after a visit (told once), an event's
  guards, the Well's spell points on the panels, an artifact to the backpack.
- **Checked** (M4 T2a2 part B): `frames --only <id> --reuse` on `find-pile`, `find-artifact` and
  `find-event` (recorded in this sandbox): every frame exact (37, 13, 11), the viewer's timelines
  the recorded ones line for line (98, 32, 40; `<id>-frames.txt` kept); the three moved into
  `sequences.toml`, `to-record.toml` removed; `drawn` the 50 situations and 55 earlier sequences
  the same, then `--record`; the window under Xvfb (`--check 10`) on `find-pile` (62 of 62
  frames read back exact, its dissolve's frames among them) and `find-windmill` (54 of 54).
- **As built at M4 T6** (*provisional*, MCL-STUB-4): no scenario's test on a record
  (`Loop::town_test`): the record's rules are the engine's, which has no days without a town yet
  (E10), so a record shows no warning, no days left and no banishment; a recording keeps the test.

### 5.4 The questions and choices (M4 T2b1)

Read (T2b cut in two by the user at its start, 2026-11-18, as T2a: T2b1 this reading and the
recordings, T2b2 the viewer): `message_box` 0x4F6570's arguments again, `message_box_build`
0x4F6990's choice frames and "or", `dialog_default_proc` 0x4F0FC0's choice, and every question's and
choice's box in the handlers the engine's offers and choices copy (each handler's human path; the
computer's answers not followed): `monster_visit_decision` 0x4A7740, `monster_join_free` 0x4A7000,
`monster_join_for_gold` 0x4A7250, `monster_flee_offer` 0x4A6DF0, `visit_object` 0x4A84F0's Border
Guard (0x4A8734) and Cartographer (0x4A8A14), `visit_guarded_resource` 0x4A4BE0,
`visit_guarded_artifact` 0x49F070, `visit_mine` 0x4A39F0, `visit_creature_bank` 0x4A15D0,
`visit_search_bank` 0x4AC490, `visit_tree_of_knowledge` 0x4A6710, `visit_warriors_tomb` 0x4A7C30,
`visit_pandora_box` 0x4A0C50, `visit_pyramid` 0x4A4230, `visit_dwelling` 0x4A1950, `visit_arena`
0x49E7D0, `chest_gold_or_experience` 0x4A6440, `visit_school_of_magic` 0x4A33E0
(`visit_school_of_war` 0x4A7A40 the same code). `visit_guarded_scroll` 0x4A5AB0 and
`visit_refugee_camp` 0x4A4600 read for their boxes, not recorded (the pile's and the hire's paths).
Recorded by the harness (the sequences in `clients/map/to-record.toml`, the situations `seq-ask-*`
and `seq-choose-*`).

- **The box's arguments** (`message_box`, read again at 0x4F661D to 0x4F669D): on the stack x, y,
  the first picture (type, subtype), the second, then the "or" flag (the record's +0x298) and the
  network timeout (+0x29C), and only then the third picture. E17 had the third picture before the
  flag and the timeout, as H3API's parameter list does; no box E17 or T2a built passed a third
  picture or the flag, so nothing built changes. Every question here is centred (x = y = −1).
- **The styles** (`message_box_build`; E17 design §7.19's buttons): **2**, a question, OK 0x7805
  (Enter) and Cancel 0x7806 (Escape), every Yes/No below; **7**, the pictures to choose and an OK
  0x7802 (Enter), disabled until one is chosen (0x4F7083; the chest); **10**, the same with a Cancel
  0x7801 (Escape) beside it (the OK's disabling at 0x4F6F2E; the Arena, the Schools). A disabled OK
  takes no key: Enter does nothing (recorded, `choose-chest` at 600). Every picture has a frame item
  one pixel out, hidden (0x4F72C9 to 0x4F7368: an H3DlgFrame at the picture's place less 1, its size
  + 2, the game palette's entry 45 (T2b2; read 59 at T2b1), flags 0x400, id 0x7809 + its slot; its vtable then
  `choice_frame_vtable` 0x63FE1C, whose right-click is a popup by the picture's type,
  `choice_frame_popup` 0x4F0B20, not read further). The "or" flag puts GENRLTXT 5 between the
  pictures (0x4F737D to 0x4F7461: a medfont text item centred on the box, one font height above the
  first picture's caption).
- **A choice** (`dialog_default_proc`, styles 7 and 10 alone): a command from frame 0x7809 shows it
  and hides 0x780A (`dialog_item_send` (5, 4) and (6, 4)), enables the OK, sets `message_box_chosen`
  0x6993D4 to its id and redraws the dialog whole; 0x780A the same the other way; the OK, enabled
  only then, closes the box with `message_box_chosen` (−1 while nothing is chosen: 0x4F6A9C, the
  earlier value back at the build's end, 0x4F7577). Only two frames are handled: a third picture
  could not be chosen (no choice of the game has three).
- **The questions** (style 2, no picture unless named; the answer's id read by each handler;
  ADVEVENT's records unless named; T2a's picture types, §5.3):

  | Offer (the engine's `OfferKind`) | Its box | Yes | No |
  |---|---|---|---|
  | A monster's join, free (`Join`) | 86 with the creature's plural (none above 150) | `army_add_stack` (else the army dialog, M5), the treasure, `status_window_choose` (1, 1, 1), the view drawn, the monster removed, `killfade.82M`, the view's middle dissolved (192, 160, 224 × 224, 65 ms) | at M = C: 87 (style 1), then the fight; else its flight (`Pursue`) unless it never flees |
  | A monster's join for gold (`JoinForGold`) | one creature: 88 with the singular and the price; else 89 then 90 with the count, the plural and the price; one picture, gold (6) the price | paid, then as a free join | as a free join's |
  | A monster's flight (`Pursue`) | 91 with the plural | the fight (T5's) | removed without its treasure: `killfade.82M`, the dissolve |
  | A Border Guard's passage (`Pass`), its key held (game +0x4E364 by the subclass) | 17 | the view drawn, removed, `hero_loss_effect` (1): a pickup sound and the dissolve | nothing |
  | A Cartographer's (`Reveal`), not visited by the player (+0x4E372) and 1 000 gold held | 25, 26, 27 by the subclass (sea, land, underground) | 1 000 gold paid, `reveal_terrain_mask`, the mark, then `visit_object`'s common end (0x4A9AD3; recorded: the view and the minimap drawn again) | nothing |
  | A guarded pile's, scroll's (`Fight`) | the map's text (a scroll's or a pile's guards without one fight at once) | the battle | nothing |
  | A guarded artifact's (`Fight`) | the map's text, else GENRLTXT 421 with the guards' size word and their names twice (several stacks: ", " and GENRLTXT 142 between them) | the battle | nothing |
  | A guarded mine's (`Fight`) | 84 when neutral (an abandoned mine's Troglodytes), 187 when another player's | the battle | nothing |
  | A creature bank's, attack kind (`Fight`) | 32 with its kind's name; a looted one 33 (style 1) instead | `bank_battle_reward` | nothing |
  | A search kind's (`Search`) | its first text: 41 (Derelict Ship), 119 (Crypt), 122 (Shipwreck), looted or not | its second (looted) or its battle | nothing |
  | The Warrior's Tomb's (`Search`) | 161 | 162 with the artifact (8), or 163 with three pictures of type 16 (no caption); the mark and −3 morale | nothing |
  | The Tree of Knowledge's price (`Gift`) | 149 (2 000 gold) or 151 (ten gems), one picture, experience (17) −1 ("+1 Level", GENRLTXT 443); free: 148 (style 1); visited 147; too poor 150 or 152 (style 1) | paid, the experience, `hero_level_up` (T2c's) | nothing |
  | Pandora's Box (`OpenBox`) | the map's text first when it has one (style 1), then 14 | guards: 16 (style 1), the battle; else `grant_rewards` without the text (§5.3; nothing: 15), removed, a pickup sound, the dissolve | nothing |
  | The Pyramid (`SearchPyramid`) | 105, at every visit | looted: 107 with two pictures of type 13 (−2 luck); else the battle | nothing |
  | A dwelling's guards (`Guarded`) | GENRLTXT 422 with the dwelling's name, the size word of the guards' total and the first slot's creature | the battle | nothing |
  | A dwelling's hire (`Hire`) | 35 (36 for class 20's four) with the dwelling's name and the creature's plural; a camp 112 | its own: each level-1 creature joins free, told in one box of GENRLTXT 424 lines (423 none, 426 no room); else the recruit dialog (M5) | nothing |

  Before most questions the handler asks the status window again (`status_window_choose` (0, 1,
  1): the pile's, artifact's, mine's, bank's, dwelling's, Pyramid's, the Schools'); the monster's
  question comes after its own message, if the map gives one (style 1).
- **The choices:**

  | Choice (the engine's `ChoiceKind`) | Its box | The answers |
  |---|---|---|
  | A chest's (`Chest`): bit 10 clear, its gold | `status_window_set_kind` (0, −1), `status_window_choose` (0, 1, 1); style 7, 146, gold (6, the gold) or experience (17, (gold − 500) × Learning), "or" | 0x7809 the gold; anything else (0x780A) the experience; then removed with a pickup sound and the dissolve, `hero_level_up` |
  | The Arena's (`Primary`, no leave) | `status_window_choose` (0, 1, 1); style 10, ADVEVENT 0, +2 Attack (31, 2) or +2 Defense (32, 2) | 0x780A Defense; anything else (0x7809, and the Cancel) Attack; the mark |
  | A School's (`Primary`, leave) | visited 72 (Magic) or 159 (War), style 1; else the team's mark, then too poor 73 or 160 (style 1); else `status_window_choose` (0, 1, 1), style 10, 71 (Magic: +1 Spell Power (33, 1) or +1 Knowledge (34, 1)) or 158 (War: +1 Attack (31, 1) or +1 Defense (32, 1)) | the Cancel 0x7801 neither, unpaid and unmarked; 0x780A the second; anything else the first; then 1 000 gold paid and the hero's bit |
- **The oddity** (MCL-Q33): the Arena's Cancel gives +2 Attack (every answer but 0x780A), where the
  Schools' Cancel leaves; recorded (`choose-arena-cancel`: the status window's Attack 1 to 3). The
  engine has no leaving there (`ChoiceKind::Primary`'s `leave` false); the viewer plays the
  original's meanwhile. (The engine's `Choice::default_pick` comment calls the chest's gold the
  original's plain OK: the original has no OK without a choice; the system actor's default is the
  engine's own, nothing to fix there.)
- **The harness** (common, additive; the runbook's "The questions and choices"): the `[[message]]`
  table's `style`, `chosen` and `marks` (each button's and choice frame's place and state: a choice
  or a button's state changed appends a table); the situations' monster bodies, guards and Pandora's
  rewards (`h3_map_view::situation`'s `MonsterSpec`, `GuardsSpec`), the visits' words the load draws
  (`aggression`, a chest's `gold`, a Tree's `price`: `Mem.write_fields`) and a hero's `diplomacy`
  (`Mem.write_diplomacy`), a unit test.
- **Recorded** (each twice, the second run `ok`, the frame at 0 exact; the situations `seq-ask-*`,
  `seq-choose-*`: Red's hero on (5, 5) steps up onto the entrance (5, 4), a monster or a pickup
  visited from beside): `ask-join` (46 timeline lines, 17 screens kept), `ask-join-no` (51, 19: the
  flight's box after the join's), `ask-join-gold` (46, 17), `ask-guard` (46, 17), `ask-cartographer`
  (40, 10), `ask-tomb` (36, 9), `ask-pandora` (48, 18), `ask-hire` (36, 9: "14 Pikemen join"), the
  declined `ask-pile`, `-artifact`, `-mine`, `-bank`, `-crypt`, `-tree`, `-pyramid`,
  `-dwelling-guards` (31, 7 each), `choose-chest` (57, 21: Enter ignored, the gold chosen, then the
  experience, Enter), `choose-chest-gold` (52, 19), `choose-arena` and `choose-school` (36, 9: the
  second picture by a click, Enter), `choose-arena-cancel` and `choose-school-leave` (31, 7:
  Escape). Every box's texts, pictures, style and buttons as read; the join for gold's offer as 89
  then 90 (five Pikemen, 300 gold), the guarded artifact's as GENRLTXT 421 (a pack of ten Pikemen),
  the Tomb's find an artifact (162), Pandora's gold box `grant_rewards`' (§5.3). What T2b2 builds
  from them: style 2's two buttons and style 7's and 10's choice frames, their selection by a click
  (the frame shown and the OK enabled at once; 19 to 23 ms later the cursor drawn back at the click
  and a few pixels at x = 709, not read), the answers' ends (the dissolve after a join, a flight, a
  Border Guard, a chest and Pandora's Box; the reveal; the joining army and the skills in the status
  window).
- **Built** (M4 T2b2 part A1, *provisional*): the module `asks`: `Ask`, a question's facts
  (`Ask::of` from `Seen`, the object's class, subclass, entrance word and owner, the selected
  hero's mark, a pile's, scroll's or artifact's message on the map and a dwelling's creature and
  growth, and `Visitor`, the colour, the teams, the resources and the selected hero's army): a
  guarded pile's, scroll's or artifact's with the map's text, an artifact's GENRLTXT 421 by its one
  stack (its size word of form 2, ARRAYTXT 176 + 3 n), a neutral abandoned mine's 84, a bank's 32
  (looted 33, a box alone), the search kinds' 41, 119 and 122, the Tree of Knowledge's 149 and 151
  with the experience's picture (147 visited, 150 and 152 too poor: boxes alone), the Pyramid's
  105, the Warrior's Tomb's 161, a dwelling's guards' GENRLTXT 422 (a new game's: a creature of
  level 5 or more, three weeks of its growth; the dwellings' survey §2) and a hire's 35 (a dwelling
  of the visitor's team); `Ask::told`, `asks`, `chooses` (the status window built again before the
  box: all but the search kinds', the Tree's and the Tomb's; the hire's as the guards'), `beside`
  (a pile, a scroll, an artifact); `Ask::yes`, the OK's box and gain where built: the Tomb's 162
  with its artifact (the word's bits 13 to 22 while bit 0 is set; its primary skills, as worn) or
  163 with three pictures of bad morale, the tables' morale lost either way; a free hire's GENRLTXT
  424 (423 none to hire, 426 no room; one creature's name the singular, not recorded) and the army
  joined. The catalogue's keys `map.ask.*` (30: the size words, GENRLTXT 421 to 426 and ADVEVENT's
  records); the tables' `[map.asks]`: each creature's level (`creature_table` 0x6703B8's +4 plus 1,
  read from the SoD executable: its Air and Water Elementals' 2 and 3 are the AB pack's, the
  base pack's 4 RoE's), the guards' `[5, 3]`, the Tree's prices (2 000 gold, 10 gems) and the Tomb's −3. The
  timeline: `Found::blocks` (the object a key's step visits from beside until it is taken: a pile's
  and an artifact's with `taken` too, a guarded pile's alone) and `Found::ask` (`Question`: its box,
  `chooses`, `yes` an `Answer` of boxes and a gain); a find's question after its first boxes, on its
  entrance (`Loop::tell_find`) or from beside (`Loop::visit_beside`, the mouse shown over it), in
  the step's millisecond (`Loop::ask`), asked again at every visit until its OK; its Cancel ends the
  visit (`Loop::visited`: from beside the step's end, `Loop::finish`, as after a dissolve; then the
  idle step: recorded, the redraws due at 1060); its OK opens the answer's boxes one after another
  in that millisecond (`Loop::answered`: `ask-tomb`'s 162 at 1060, no idle step between) and shows
  the gain at the last one's close (`ask-tomb`'s morale, `ask-hire`'s Pikemen in the hero's window
  at 1660), or is refused where the answer is not built (`Unplayable::Answer`; live as the Cancel);
  a find answered tells nothing at a later visit. The binary lays each question out
  (`Painter::asked`: `message::told` of style 2 by `Painter::told_in`), a dwelling's creature by
  the sound tables' `dwelling_creatures`, its growth from `CRTRAITS.TXT`. Not built: every other
  answer (the battles, the Tree's level-up, the recruit dialog: M4 T5 and M5), a find after its OK
  (the Tomb's 163, the hire's 423 at a later visit, the Tree's 147: the engine's facts), a mine of
  another player's (187), a guarded artifact's several stacks, a pile's or artifact's message
  without guards, a guarded pile or scroll without a text (the battle at once), a dwelling of class
  20 (36) and the Refugee Camp (112), a free Tree (148), part A2's questions and part B's choices.
- **Checked** (M4 T2b2 part A1): T2b1's 22 sequences recorded again in this sandbox (each `ok`, the
  frame at 0 exact), the ten moved into `sequences.toml`; `frames --only <id> --reuse` on them:
  every frame exact (`ask-pile`, `ask-artifact`, `ask-mine`, `ask-bank`, `ask-crypt`, `ask-tree`,
  `ask-pyramid`, `ask-dwelling-guards` 7 each, `ask-tomb` and `ask-hire` 9), the viewer's timelines
  the recorded ones line for line (31 each, 36 and 36; `<id>-frames.txt` kept); `h3-map-view
  sequences` the 68 as recorded; unit tests (every question's facts, box and answer through the
  tables and a catalogue of its own; the ten replayed headless; a question from beside and on its
  entrance, its Cancel, asked again, an answer not built refused and live as the Cancel, an
  answer's box and its gain at the close, a question after a first box, an answer without a box, a
  blocking find with nothing to tell), 100 % lines, regions and functions of `h3-map-view` and of
  `h3-ui` but its `scrollbar.rs` (the client lane's, untouched: its callers and their tests are
  `h3-view`'s).
- **Built** (M4 T2b2 part A2, *provisional*): `asks` gains a wandering monster's offers
  (`Ask::Monster`: its stack, `Offer` `Join`, `Gold` with the price or `Flee`, room in the army,
  its flight after a declined offer), decided as `monster_visit_decision` 0x4A7740 does
  (the battles' survey §3.2) in integers: `power` (`hero_army_power` 0x427650: the army's AI
  values times √((20 + A)(20 + D)) over 20, truncated; the game's float factor and its 32-bit sum
  not reproduced), the strength step (r = power over the stack's AI value times its count: 11, ⌊2r
  − 2⌋, −1, −2, −3), the sympathy (its own type and its pair's, 2 n and 2 n + 1 below 112: Conflux's
  pairs not built), the hero's Diplomacy the situation's `diplomacy` (the live part does not read
  it; Normal's difficulty, no Easy bonus), the aggression and "never flees" from the tile's word;
  a Border Guard's passage (`Pass`, its colour's key the viewer's mark on a Keymaster's Tent of that
  colour), a Cartographer's maps (`Maps`, its kind: not visited and the tables' price held) and
  Pandora's Box (`OpenBox`: its rewards and the hero's name, no message, not empty). Their boxes
  (ADVEVENT 86; 88, or 89 then 90, with the gold's picture of the price; 91; 17; 25 to 27; 14), the
  catalogue's keys `map.ask.join`, `-one`, `-gold`, `-price`, `.flee`, `.pass`, `.maps-sea`,
  `-land`, `-underground`, `.open-box`. `Ask::yes` and the new `Ask::no` give a `Reply`: its boxes
  (`granted`: `grant_rewards`' in `message_box_pictures`' layout), the gain after them, the status
  window built again (`chooses`), the question asked next (`then`), the object taken and how
  (`Fade`: a pickup's sound or `killfade.82M`, the tables' `[map.finds]` `killfade`), the terrains
  revealed. A join's OK: its price paid and the army joined, the status window built again, the
  monster taken with `killfade`; its Cancel the flight's question when it flees, else the insult
  and the battle (none: not built); the flight's OK the battle (not built), its Cancel the monster
  taken with `killfade`, no treasure; the guard's OK it taken with a pickup's sound; the
  Cartographer's 1 000 gold paid (the tables' `[map.asks]` `maps_price`) and its kind's terrains
  revealed (`reveals`: 0x100, 0xBF, 0x40, `reveal_terrain_mask` 0x4CA240's masks); Pandora's
  `finds::rewards` boxes without the map's text, then the Box taken with a pickup's sound; every
  A1 question's Cancel the default reply (the visit ended). **Read** (the detail §5.4 left open):
  `visit_object`'s case 54 (0x4A97B2, a `map.toml` site) puts the visited monster's object in the
  adventure manager's +0x218, its creature in +0x21C and the hero's being left of it in +0x220,
  draws and shows the view, then decides; until the decision returns passes 5 and 7 draw that
  object from `avwattak.def` (+0xE0, loaded at 0x407247) at frame +0x220 + 2 × +0x21C (0x4118E2,
  0x4110EA): `live::Attacking` (in `Walking`), the tables' `[map.asks]` `attacking`, the scene's
  object piece (recorded: the frames before every monster's dissolve). The timeline: `Question`
  gains `no` and `attacker`, `Answer` `chooses`, `then`, `taken` and `reveal`, `Draw` `revealed`
  and `attacking`; the open question and an answer's boxes travel in `Told::Asked` and
  `Told::Answer` (`Loop::pose` asks a first or a next question, `Loop::answer` either button's
  reply, an OK's marking the find answered, a reply not built refused); a monster's visit from
  beside sets `attacking`, draws the view and steps the objects as `view_show_step` does before
  the question; an answer's end shows the gain, builds the status window again, asks its next
  question in that millisecond (`ask-join-no`'s 91 at 1060), takes its object (`Loop::take` with
  its `Fade`: the view with the attack's picture dissolved, the step's end after it) or reveals its
  terrains with the view and the minimap drawn again (`visit_object`'s common end, then the idle
  step: `ask-cartographer`'s redraws due at 1060); `attacking` dropped at the take and at the
  visit's end. The binary reads every creature's gold cost and AI value from `CRTRAITS.TXT`
  (`texts::traits`), finds the key by the Tents' marks, lays a reply's boxes and its next
  question out (`Painter::question`, `Painter::answer`), and makes every tile of the revealed
  terrains explored on both levels (`Painter::reveal`, each level's index built again). Not
  built: a monster's message and treasure (word bit 31), its battle and its insult (87), a join
  without room (the army dialog), a Border Guard without the key, a Cartographer visited (24) or
  too dear (28), Pandora's Box with a message or guards (16) or empty (15), the Cartographer's mark
  on the mouse-over.
- **Checked** (M4 T2b2 part A2): the six moved into `sequences.toml`; `frames --only <id> --reuse`
  on them: every frame exact (`ask-join` 17, `ask-join-no` 19, `ask-join-gold` 17, `ask-guard` 17,
  `ask-cartographer` 10, `ask-pandora` 18), the viewer's timelines the recorded ones line for line
  (46, 51, 46, 46, 40, 48; `<id>-frames.txt` kept); `ask-tomb`, `ask-hire` and `ask-pile` still
  exact; `h3-map-view sequences` the 74 as recorded; unit tests (the power, the strength steps,
  the sympathy and the aggression's sign; every offer's facts, box and replies, a fight, a monster
  that never flees or stands at C, no room, too poor, no Diplomacy; the guard with and without its
  key, the Cartographer's kinds, visited, too poor, a price or kind past the tables; Pandora's
  rewards, message and emptiness; the six replayed headless, the attack's picture and its frame
  with the hero left of it, the join's army, price, `killfade` and dissolve, the flight in the
  Cancel's millisecond and its Cancel, an OK and a Cancel not built refused, the guard and the Box
  taken, the land revealed; the scene's attack pieces), 100 % lines, regions and functions of
  `h3-map-view`'s library and of `h3-ui` but its `scrollbar.rs` (untouched).
- **Built** (M4 T2b2 part B, *provisional*): `h3_ui::message` (common, additive) gains style 7
  (`Style::Choose`: the OK placed as style 1's) and 10 (`Style::ChooseCancel`: the Cancel 0x7801,
  its back 0x7865, built before the OK 0x7802, its back 0x7866, both placed as style 2's: 0x4F6DF6
  to 0x4F6F1E), their OK disabled (a disabled button takes no press and no key: `choose-chest`'s
  Enter at 600), each picture's frame an area 0x7809 + its slot one pixel out, hidden, and
  `choice`'s "or" (GENRLTXT 5, an id of its own: as wide as its text and a line high, centred, a
  line above the first caption, 0x4F73FC); `Open::press` on a frame chooses it (at the press: the
  frame's own message not read; recorded clicks only): it shown, the other hidden, the OK enabled,
  `Open::chosen`; a third frame does nothing; `MessageBox::frame_draws` a shown frame's one-pixel
  outline in the game palette's entry **45** (`game_palette16` +0x76 with its colours from +0x1C:
  T2b1's 59 a misreading, `map.toml` corrected; recorded (237, 213, 122)); a press keeps a button's
  other states. `asks`: `Ask::Chest` (class 101, bit 10 clear: the gold 500 × its word's bits 11 to
  14, the experience the gold less 500, the hero's Learning not known), `Ask::Arena` (class 4, not
  visited: +2) and `Ask::School` (class 47, not visited and 1 000 gold held: +1), the tables'
  `[map.asks]` `chest`, `arena`, `school`, `school_price`, the keys `map.ask.or`, `.chest`,
  `.arena`, `.school`; `Ask::style`, `Ask::or`, `Ask::second`; a chest's gold (or nothing shown:
  the experience), taken with a pickup's sound; the Arena's Attack or Defense, its Cancel the
  Attack, marked (`Reply::marks`: MCL-Q33, the original's); a School's Spell Power or Knowledge,
  paid, its Cancel neither. The timeline: `Question::second`, `Answer::marks`; a choice's OK
  closes with the picture chosen (`Loop::answer`: 0x7809 and a plain OK the first's, 0x780A the
  second's; a Cancel marks the find only where its answer does); a visit on its entrance ended
  looks at the mouse again as the step's end does (`choose-arena`'s cursor at 1460, the mouse
  moved during the box; the visit's place in `hero_move_step` 0x4805E0 not read); over the view
  after a walk, where the viewer's cursor is the arrow for want of the reach (the engine's
  pathfinder's), the recording's frame at that millisecond (`Start::reached`,
  `Sequence::reached`, as `Start::points` the points; live the arrow, a click there not built).
  The cursor drawn at the click 19 to 23 ms later and the pixels at x = 709 are the mouse poll's
  (the cursor's old place at (700, 300) cleared): nothing new. The binary lays the choice out
  (`Painter::choice`) and draws its frames. Not built: an artifact's chest (bit 10), the chest's
  level-up (`hero_level_up` 0x4DA720: T2c's; the viewer has no experience) and Learning, the Arena
  visited, a School visited (72) or too dear (73), the School of War (158), a frame's right-click
  popup (`choice_frame_popup` 0x4F0B20).
- **Checked** (M4 T2b2 part B): the six moved into `sequences.toml`, `to-record.toml` removed;
  `frames --only <id> --reuse` on them: every frame exact (`choose-chest` 21, `choose-chest-gold`
  19, `choose-arena` 9, `choose-arena-cancel` 7, `choose-school` 9, `choose-school-leave` 7), the
  viewer's timelines the recorded ones line for line (57, 52, 36, 31, 36, 31; `<id>-frames.txt`
  kept); `ask-join`, `ask-tomb` and `ask-pandora` still exact; `h3-map-view sequences` the 80 as
  recorded; unit tests (the choice boxes' items, frames, "or" and disabled OK, a choice by a
  click, the frames' outline, a third frame and one picture; the chest's, the Arena's and the
  School's facts, boxes and answers, visited, too poor, an artifact's chest; the `cursor` lines
  read; the six replayed headless, Enter before a choice, the frames shown and hidden, the
  answers, the Cancels, a plain OK, the cursor after the walk recorded or not), 100 % lines,
  regions and functions of `h3-map-view`'s library and of `h3-ui` but its `scrollbar.rs`
  (untouched).

### 5.5 A level-up's choice (M4 T2c)

Read (T2c whole, the user at its start, 2026-11-18; the cut after the reading and the recordings
kept as the fallback): `level_up_dialog` 0x4F8880 whole (E08 T32b1 had read its items' ids),
`level_up_dialog_proc` 0x4F9780 whole and `hero_level_up` 0x4DA720's human path again (0x4DA9F2
to 0x4DAC91). Recorded by the harness (the sequences in `clients/map/to-record.toml`, the
situations `seq-level-up*`).

- **When** (`hero_level_up`, a level at a time, for a human owner at its own computer outside the
  new game's setup): the level, the primary skill and the two offers drawn first (E08's reading),
  then `nwherolv.82m` (`play_sound_async`, 0x4DAA26) and the dialog built and run modally: no
  offer with pictures −1 and −1, one with the offer's and −1, two with the first offer left and
  the second right; a picture is `secskill.def`'s frame 3 × skill + 3 + the hero's level of it
  before, so the frame mod 3 is the level it reaches (`skill-level`). One offer is learned after
  the dialog, two by its result (2010 the first, 2011 the second, 9999 the computer's choice).
  With two offers GENRLTXT 205's sentence is first appended to the message buffer (0x4DAB2E to
  0x4DABB0), which the build overwrites: nothing of it shows. The visits that give experience and
  then levels: the Learning Stone, a chest's experience, the Tree of Knowledge, Pandora's Box and
  the events' rewards (§5.3, §5.4), a battle's end (T5's).
- **The dialog** (0x4F8880): `dialog_construct` at (205, 65), 385 × 470, flags 0x12 (the shadow
  of the message boxes, 8 pixels right and below: recorded); the cursor set to the arrow
  (`mouse_set_cursor` (0, 1)). Its items in order, their places the dialog's:

  | Id | Item | Place | Contents |
  |---|---|---|---|
  | 2000 | picture (`dialog_picture_create`) | 0, 0, 385 × 470 | `lvlupbkg.pcx` in the hero's owner's colours (`dialog_picture_player_colours`) |
  | 2001 | picture | 171, 66, 58 × 64 | the hero type's large portrait (its record's +0x34: `hpl016rn.pcx` for Mephala) |
  | 2002 | text (`text_item_create`), `medfont.fnt`, colour 1, alignment 5 | 23, 22, 339 × 23 | GENRLTXT 445 with the hero's name |
  | 2003 | text, the same | 23, 151, 339 × 23 | GENRLTXT 446: the name, the level (+0x55), the class's name (`hero_class_name` 0x4D8F70) |
  | 2004 | text, the same | 23, 242, 339 × 23 | the executable's `%s +1` with the primary skill's name (PRISKILL) |
  | 2009 | DEF (`dialog_def_create`), flags 0x10 | 174, 190, 42 × 42 | `pskil42.def` at the primary skill's frame (0 to 3) |

  Two offers then:

  | Id | Item | Place | Contents |
  |---|---|---|---|
  | 2005 | text, `medfont.fnt`, colour 1, alignment 1 | 23, 270, 339 × 52 | GENRLTXT 205 (the left's level and name, the right's): it starts with two line breaks, so its third line falls below the box at medfont's 20 pixels and nothing is drawn (the text drawer, E17 design §3.6) |
  | 2006 | text, alignment 5 | 169, 325, 50 × 46 | GENRLTXT 5, "or" |
  | 2012, 2013 | frame (`dialog_frame_create`), the game palette's entry 45, flags 0x400, hidden at once | 122, 325 and 220, 325, 47 × 46 | the choice's frames (as the message box's, §5.4) |
  | 2010, 2011 | DEF, flags 0x10 | 124, 326 and 222, 326, 44 × 44 | `secskill.def` at the offers' frames |
  | 2007, 2008 | text, `smalfont.fnt`, colour 1, alignment 5 | 102, 375 and 200, 375, 87 × 40 | the executable's `%s\n%s`: the level's name (`skill-level`) and the skill's |

  One offer: 2005 with GENRLTXT 204 (the level, the name; nothing drawn, as 205); 2012 at 169, 325,
  **shown**; 2010 at 170, 326; 2007 at 149, 375; the offer chosen at once (+0x68 = 2010). No
  offer: none of these. Last the OK (`def_button_create`): 0x7802 at 296, 413, 64 × 30,
  `iokay.def`, hotkeys Escape (1) and Enter (0x1C), disabled with two offers (0x4F9507). The
  dialog keeps the pictures (+0x60, +0x64) and the offer chosen (+0x68, 0 none). Its deadline: E16
  M5 T15's.
- **The procedure** (0x4F9780; without a deadline `dialog_proc_base` first, its own messages when
  that returns 0): the key 1 (scancode 2) takes the left offer when there is one, the key 2
  (scancode 3) the right one; a click (a command 0x200, subtype 13, without the flag 0x200) on
  2010 or 2012 the left, on 2011 or 2013 the right. A choice shows its frame (`dialog_item_send`
  (5, 4)), hides the other's (6, 4; none with one offer), sets +0x68 (2010 or 2011), enables the OK
  and redraws the dialog whole (its vtable's +0x14 (1, 0xFFFF0001, 0xFFFF)): the same frame chosen
  again redraws the same pixels. The OK, once enabled, closes it with +0x68 as the result; with one
  offer or none it is enabled from the start (the result unused). A right-click (subtype 14) on
  2010 to 2013 shows the offer's description at that level in a popup (`message_box` style 4;
  SSTRAITS' columns): not recorded, not built (as the choice frames' popups, §5.4). A mouse move
  onto another item sets the arrow again.
- **After** (recorded): the dialog closed, the status window shows the hero's primary skill raised
  (`level-up`: Defense 2 to 3 at 2260, the window's number alone); two levels show their dialogs
  one after the other, the second built in the millisecond the first closes (`level-up-twice` at
  4260: the screen changes where the two differ). The offer learned shows where the status window
  shows it: `level-up-twice`'s Advanced Leadership, the morale +1 to +2 at the last close (5260);
  no offer recorded changes the sight. A chest's levels come after its dissolve
  (`visit_treasure_chest`'s `hero_level_up` after `remove_map_object`; `chest_gold_or_experience`
  gives the experience without them).
- **The oddity** (MCL-Q34): the sentence naming the offers (GENRLTXT 204, 205) is built and never
  shows (its two leading line breaks put it below its box); the captions under the pictures say
  the same. The viewer draws it as the original's.
- **The harness** (common, additive; the runbook's "The level-up's dialog"): the live part's
  `[[level_up]]` table (`Mem.level_up_box`: the hero (the selected one) and its new level, the
  dialog's place, texts and pictures in item order,
  the picture arguments `offers`, the offer `chosen` and the `marks` of the frames and the OK; a
  choice or the OK's state changed appends a table; `Mem.message_box` leaves the dialog out); a
  situation's hero's `secondary` (`Mem.write_secondary`: eight skills, one or none to offer); the
  keys 1 and 2.
- **Recorded** (each twice, the second run `ok`, the frame at 0 exact; the situations
  `seq-level-up*`: Red's hero, Mephala (the Ranger the situation's class gives, at experience 0;
  Rion, a Cleric, in `level-up-one` and `-none` since the build's check), steps right onto a
  Learning Stone, or at 900 up onto a chest): `level-up` (42 timeline lines, 11 screens
  kept: the stone's box closed by Enter, the dialog built at the key's release, 1060; Enter before
  a choice does nothing, the left offer clicked, Enter), `level-up-right` (41, 12: the keys 2 and
  1, a click on the right offer, the OK clicked), `level-up-one` (35, 9: eight skills, Mysticism at
  Basic the one offer), `level-up-none` (35, 9: eight at Expert; closed by Escape), `level-up-twice`
  (73, 25: the chest's 1 500 experience, levels 2 and 3, the second dialog at the first's close).
  The live parts' `[[level_up]]` tables give the hero, the level, the primary skill (`pskil42.def`'s
  frame) and the offers (`offers`): Mephala's Defense, Advanced Armorer or Basic Eagle Eye at level
  2; Knowledge, Advanced Leadership or Basic Artillery at level 3.
- **Built** (M4 T2c, *provisional*): the module `levels`: `LevelUp`, a level-up's facts in
  `h3_game::LevelUpView`'s shape (the hero, the new level, the primary skill, the offers: none to
  two, each an `Offer`, a secondary skill and the level it reaches, `Offer::of_frame` from
  `secskill.def`'s 3 × skill + 3 + level before); Part A reads them from the live part's
  `[[level_up]]` tables (`LevelUp::read_all`: one a dialog, the tables a choice or the OK appends
  folded; the primary skill the third picture from the end, the harness's order), `Live::level_ups`.
  `LevelArt` (the tables' `[map.level_up]`): the thresholds of levels 1 to 12 (the engine's packs'
  0 … 20 600), `level_of` (beyond the table each step a fifth more: 24 320 at 13; in integers,
  capped at 255), the dialog's sound `nwherolv.wav` (among the sound rules' effects) and the skills
  whose every level learned shows in the status window: Leadership's a morale point (6), Luck's a
  luck point (9). The layout's `[level_up]` (`LevelUpLayout`): the dialog at (205, 65), 385 × 470
  with the message boxes' shadow, its items without an offer (2000 the background in the owner's
  colours, 2001 the portrait, 2002 to 2004, 2009, the OK 0x7802 last) and those two offers and one
  add before the OK (the frames 2012 and 2013 areas); `levels::dialog` fills them (the texts, the
  portrait the status window's, the frames of `pskil42.def` and `secskill.def`; two offers: the
  frames hidden, the OK disabled; one: its frame shown), `LevelUp::texts` through the catalogue's
  `map.level-up.*` (GENRLTXT 445, 446, 204, 205; the executable's `%s +1` and `%s\n%s` at 0x67FA40
  and 0x67FA38, the viewer's `EXE` reader now taking a line break) and `map.ask.or`; 2005 drawn
  through the text drawer, which draws nothing for it (MCL-Q34); `offer_at` (2010 or 2012 the left,
  2011 or 2013 the right, at the press as a choice box's), `choose` (its frame shown, the other's
  hidden, the OK enabled, the dialog drawn again), `chosen`, `frame_draws` (each shown frame's
  outline in entry 45 by the common `h3_ui::message::outline`, additive). The timeline:
  `Gain::experience` (the Learning Stone's `art`'s, an event's and Pandora's rewards', a chest's in
  `Answer::after` and `Reply::after`, shown at its dissolve's end), `Start::experience` (the
  situation's: the map's; none, a new game's draw not known, and no level is reached; the selected
  hero at 0's only), `Start::level_ups` (`LevelBox`: the level, the dialog laid out, the offers,
  the primary skill; the adapter's `Painter::level_ups`, its class's name from the mouse-over's
  hero list); the levels due where the visit's handler calls `hero_level_up` (`Loop::level_up`:
  after a find's first boxes, `After::Found`; after an answer's gain, `After::Answer`; at a
  dissolve's end, `After::Step`), each dialog with its sound, the mouse shown with the arrow
  (`Told::Level`), the next in the millisecond the last closes; a level whose facts are missing
  refused in a recording (`Unplayable::LevelUp`), passed over live; at the last close
  (`Loop::leveled`) the primary skills, a Leadership's morale and a Luck's luck shown, the mouse
  looked at again, then what follows. `Action::Offer` (the keys 1 and 2: `sequences.toml`'s `1`
  and `2`, the window's `offer-left` and `offer-right` in the box's context, `h3-sdl`'s `Digit1`
  and `Digit2`, additive; elsewhere nothing), Escape the dialog's OK. A box's close keeps the
  cursor where the mouse manager last drew it (`level-up-right`'s OK clicked at 2000, the poll's
  move at 2013; every timeline as recorded). **Read** (recorded): the offer learned shows when it
  is Leadership's (`level-up-twice`'s Advanced Leadership: the morale +2 at 5260, §5.5's "After"
  had none); a chest's levels come after its dissolve (`visit_treasure_chest`'s `hero_level_up`
  after `remove_map_object`; `map.toml`'s `chest_gold_or_experience` says "with its levels").
  Not built: the Tree of Knowledge's OK (its experience to the next level, its price), a battle's
  levels (T5), a right-click's popup, the deadline, the computer's choice; the experience of a
  hero other than the one selected at 0.
- **Checked** (M4 T2c): the five moved into `sequences.toml`, `to-record.toml` removed; `frames
  --only <id> --reuse` on them: `level-up` (11 frames), `level-up-right` (12) and `level-up-twice`
  (25) every frame exact; `level-up-one` and `level-up-none` (9 each) first with the status
  window's morale differing from 100 (181 pixels, then 209: the staging's, the eight skills
  written after the window at 0 was built held Expert Leadership, and the type's Basic Leadership
  went with the write: TRAPS), then staged again with a Cleric (Rion: Wisdom, First Aid) and no
  morale or luck skill written, recorded twice, every frame exact; the viewer's timelines the
  recorded ones line for line (42, 41, 35, 35, 73; `<id>-frames.txt` kept, `drawn --record`); `find-stone`, `choose-chest`,
  `choose-chest-gold` and `ask-tree` still exact; `h3-map-view sequences` the 85 as recorded; unit
  tests (the levels an experience reaches, an offer's frame, the tables read and refused, the
  texts with none, one and two offers, the dialog's items and states, the choice by a picture, a
  frame or a key; the five replayed headless, the sound, the arrow, Enter before a choice, the keys
  1 and 2, Escape, the OK clicked and the cursor kept, two levels in turn, the morale and a Luck's
  luck, an answer's levels, a level not given, an experience not known), 100 % lines, regions and
  functions of `h3-map-view`'s library and of `h3-ui` but its `scrollbar.rs` (untouched).

### 5.6 A flag raised (M4 T2d1)

The user's cut at T2d's start (2026-11-18): T2d in three by family, each read, recorded and built in
one task (T2d1 a flag raised, T2d2 a boat boarded and left, T2d3 a spell cast on the map, MCL-Q14);
"a monster beaten" moved to T5 (its recording needs a battle between the visit and the map's
return, which T5's "the map back with the result applied" covers); "an object taken" was T2a2's and
T2b2's. Read: `visit_mine` 0x4A39A0 again (E08 T77a1 had read it whole), `visit_object`'s case 42
(`visit_lighthouse` 0x4A9479), `visit_dwelling` 0x4A18B0 around its flag (0x4A1B00 to 0x4A1C22),
`visit_and_update` 0x4AAAA0 whole (now `read`), the MINEEVNT loader (`mineevnt_load` 0x5B9150 new:
its eight records into `mine_event_texts` 0x6A5E20, new). Recorded by the harness (the sequences
in `clients/map/to-record.toml`, the situations `seq-flag-*`); no harness change.

- **When** (a human's visit; the object's owner not of the visitor's team; without guards, or
  after a battle won: T5's): a mine (class 53, 220 loaded as 53) tells MINEEVNT's record of its
  resource (the record's +1) in an OK box (style 1, centred) with one picture, the resource (type
  0 to 6) at minus `mine_daily_income` 0x678288's amount, so its caption is GENRLTXT 4's per day
  (`message_box_picture`'s negative amounts, §5.3: "2/day"); then `set_mine_owner` 0x4C66E0 with
  how 1 (the owner, a reveal of radius 3 around the entrance for the owner's team, the scenario's
  test). A Lighthouse (class 42) the same with ADVEVENT 69 and no picture. A dwelling (17, 20)
  takes its flag first (`set_dwelling_owner` 0x4C67B0: the same reveal and test), then asks its
  hire (ADVEVENT 35, 36 for class 20's four: §5.4's `Hire`, the free join of level-1 creatures
  and its GENRLTXT 424 box built at T2b2). An owner of the visitor's team: nothing (its own mine
  with a human the Leave Guards dialog, M5's); guards: the question (§5.4) and a battle (T5).
- **The screen** (`visit_mine` and the Lighthouse's case return from `visit_object` at once,
  without its common end 0x4A9AD3): nothing is drawn by the visit itself; the box's close puts the
  screen under it back (the old flag, the old minimap), then `visit_and_update` (read whole: the
  move's step and Space call it) draws the minimap at once (`minimap_redraw` 0x413790 with show 1:
  the object's tiles but the one the hero stands on in the new owner's colour, `minimap_draw`'s
  entry 64 + owner), both lists, the quest log's, Cast's and Sleep's states, the status window
  (`status_window_choose` with 1, 1, 1) and the resource bar, then the scenario's two tests; the
  view shows the new flag at the next idle redraw (`tile_object_owner` 0x40FD20: the flag's pixels
  in entry 64 + owner). A dwelling's flag, raised before its question, shows the same way after
  the visit's last box. The reveal of radius 3 shows nothing new to the visitor: the step onto the
  entrance revealed the hero's scouting radius (5 at least) around the same tile.
- **Recorded** (each twice, the second run `ok`, the frame at 0 exact; Red's hero steps up onto the
  entrance at 100, Enter at 1000 closes the box): `flag-mine` (a neutral Sawmill: 34 timeline
  lines, 8 screens; the box with "2/day" under the wood, then at 1060 the screen under the box and
  the minimap's mine in red, the flag's steps at each later redraw), `flag-mine-blue` (Blue's Ore
  Pit: the same lines, the flag Blue's until 1060), `flag-lighthouse` (34, 8: the smaller box
  without a picture; no minimap change, the Lighthouse's one tile being the entrance under the
  hero), `flag-dwelling` (a neutral Guardhouse: 36, 9; `ask-hire`'s lines but at the last close,
  1660, whose change reaches the minimap).
- **Built** (M4 T2d1, one worker; *provisional*, M4's review list): `finds`' `Find::Mine`
  (MINEEVNT's record of its resource through the catalogue's family `mine-event`, the resource's
  picture at minus the tables' `[map.finds] mine_income`) and `Find::Lighthouse`
  (`map.find.lighthouse`, ADVEVENT 69), chosen by `Find::flag_of` (an owner of another team, no
  guards), `Find::flagged`; `asks`: a dwelling of another team without guards (its creature below
  level 5) takes its flag first, then asks its hire as the visitor's own (`Ask::Hire`'s flag,
  `Ask::flags`); the timeline's `Found::flag`, raised after a find's first boxes and before its
  question, the owners changed since 0 in memory, `Draw::owners` (the view's, at its next draw)
  and `Minimap::owners` (at the visit's end, `visit_and_update`'s minimap); `scene`'s
  `TileIndex::minimap_again` (a level's minimap built again alone, so that it shows a new owner
  before the view does); the binary builds the flag finds and keeps the view's owners and the
  minimap's apart. MINEEVNT is a family, not keys, so the client lane's catalogue test is
  unchanged (no `cross-lane`). Left out: the reveal of radius 3 and the scenario's test (nothing
  shows), `visit_and_update`'s other redraws (nothing changes in the recordings), the hint and
  cursor over the object after its visit (the owners at 0), an abandoned mine without guards (the
  question kept: its record, 7 or its resource's, not read), another player's guarded mine (T5),
  the visitor's own mine or Lighthouse (M5's Leave Guards), class 20's dwellings (ADVEVENT 36).
- **Checked** (M4 T2d1): the four moved into `sequences.toml`, `to-record.toml` removed; `frames
  --only <id> --reuse` every frame exact (8, 8, 8, 9), the viewer's timelines the recorded ones;
  `drawn` the rest the same, `--record` for the four; the window's read-back exact on
  `flag-dwelling` and `flag-mine-blue`; unit tests (the four replayed headless, the finds' and
  the hire's facts and boxes, a minimap built again alone), 100 % of `h3-map-view`'s library.

### 5.7 A boat boarded and left (M4 T2d2)

The second of T2d's three (the user's cut at T2d's start, 2026-11-18; T2d2 done whole, the
fallback cut after the reading and the recordings not needed). M2 left both steps out (§3.5).
Read: `hero_move_step` 0x4805E0's two boat branches, the boarding from land at the class switch's
case 8 (0x480C19 to 0x480D84) and the landing before the animation (0x480949 to 0x480B0C);
`hero_boards_boat` 0x4A1010 and `hero_lands_from_boat` 0x49E670 again (E08 T66a1 had read both
whole for their rules; now their draws), `visit_object`'s cases 3 and 8 (0x4A8624, 0x4A871C: both
return at once, without the common end 0x4A9AD3), `hero_loss_effect` 0x4ACBB0 (the boarding's
kind 0), the order of `hero_walk_end` and `visit_and_update` after the step in `hero_move_loop`
(0x4080D2, 0x4080E9) and in `adventure_key_down` (0x409097, 0x4090A9), and the mirroring of the
lifted hero's pictures (`view_moving_hero_piece` 0x47F860 by the selected hero's facing +0x47).
Recorded by the harness (the sequences in `clients/map/to-record.toml`, the situations
`seq-board`, `seq-board-walk`, `seq-land`); no harness change.

- **The boarding** (a hero on land stepping onto an empty boat's tile, class 8): the step as any
  (`mobilize_hero` lifts and centres a hero not lifted and shows the whole screen; a key's step has
  made its one-step path first, so that screen shows the arrow on the boat; the next arrow zeroed,
  0x480B30, unseen), then at the class switch (0x480D05): the standing group (`hero_map_group`),
  frame 0, the step sound stopped, +0x204 0, **the hero no longer lifted** (+0x1EC 0: nothing
  draws it, `hero_select` took it off its tile) and `hero_loss_effect` with 0 (0x480D7F):
  `killfade.82M`, the mouse hidden, the view's middle (192, 160, 224 × 224) saved as the screen
  last showed it, the view drawn without the hero and dissolved into it in 8 steps of 65 ms
  (`screen_dissolve`, §5.3's). Then the animation (§3.5) with nothing lifted: the map slides one
  tile with the boat on its tile, the walking group's frame stays 0 (pass 9 does not run); the
  points. After the step (`hero_walk_end` first, then `visit_and_update`'s `visit_object` case 8):
  `hero_boards_boat` takes the boat off its tile (`hero_hide`), sets the in-boat bit, the points 0
  without the Admiral's Hat (with it the sea's share, built at M6 T9, design-m6 §6.66: not recorded) and the hero list's slot drawn
  and shown at once (`hero_list_slot` −1, 1, 1); the boat's captain, aboard 1 and **its colour the
  hero's owner**; for a human here (0x4A10D0) the lifted picture becomes the boat's: +0x1F0 8,
  +0x1F4 the boat's facing, **the group `boat_map_group`, by the boat's own facing** (+0x1B),
  +0x1EC 1, the view drawn and shown (0x4A1106, `view_show_step` 0x4A1111: the objects' step when
  due; the worker's reading at T2d2's build). Pass 7 and 9 mirror it by the hero's facing +0x47,
  the step's direction, so a boat whose facing lies on the other side of the step's draws turned
  (MCL-Q35: `board`'s boat facing down-left, stepped onto eastwards, shows down-right); the group
  stays until the hero's next step. Then `visit_and_update`'s redraws (§5.6: the minimap, both
  lists, the status window, the resource bar; no button, read at 0x4AAAA0). A key's step then
  (`adventure_key_down` after `status_window_choose` 0x4090FE): a hero that cannot move
  (0x40913E) gets `make_hero_path` 1, 0, 0 (0x409153, the view drawn, the objects' step when
  due) and `hero_list_update` −1, 1, 1 (0x409167; the view drawn once more by the dialog's redraw
  at 0x4033EA, not read: the four recordings agree), Next Hero disabled when no hero can move;
  `hero_move_loop`'s tail is the same (0x408193 to 0x4081C4), its `make_hero_path` drawing
  nothing, the destination and the path's flag cleared. Move Hero goes off at a walk's end
  (`land-walk`'s 900, before the dissolve), after the visit at a key's step (`land`'s 770).
- **The landing** (a hero in a boat stepping onto a free land tile, class 3), before the
  animation (0x48095A): the boat put back on the hero's water tile (`hero_show` with class 8,
  0x480A71), facing the hero's facing (the step's direction), aboard 0; +0x1EC 0, the standing
  group, frame 0, the step sound stopped, the view drawn and shown at once (0x480AFE: the empty
  boat, no hero; the objects' step when due, `view_show_step`). Then the animation with nothing
  lifted, the points. After the step (`hero_walk_end`, then case 3): `hero_lands_from_boat` clears
  the in-boat bit, the points 0 without the Hat, the hero list's slot shown at once; the hero's
  facing +0x47 from +0x1F4, +0x1F0 34, the standing group by `hero_map_group`, +0x1EC 1; with the
  view shown `killfade.82M`, the mouse hidden, the view's middle saved, the view drawn with the
  hero and dissolved into it (the same 8 steps of 65 ms); `guard_attack` (none here). Then
  `visit_and_update`'s redraws.
- **Recorded** (each twice, the second run `ok`, the frame at 0 exact; speed 2, `points` 1 500,
  `seed` 7): `board` (Right from the coast (8, 12) onto a boat facing down-left: 48 timeline
  lines, 18 screens; the view centred and shown whole with the arrow at 100, the dissolve's steps
  100 to 555 changing only around the hero, the three frames 620 to 720 with the walking group's
  frame 0, the boat lifted at 770: points 0, the group 3 unmirrored, the view's middle, the
  minimap and the hero list), `board-walk` (a path of three onto a boat facing right: 74, 25; the
  dissolve from 600, the frames 1 120 to 1 220, the boat at 1 270 in group 2), `land` (Left from
  the boat on (9, 12) onto the coast: 47, 18; the boat back and the first frame at 100, the
  frames to 200, at 250 points 0 and the dissolve's first step, the hero in at 705, the redraws at
  770), `land-walk` (three steps at sea and the landing on (13, 12): 82, 27; the landing's
  draw at 750 with the objects' step due, the frames to 850, the dissolve 900 to 1 355).
- **The sound runs** (`board` and `land-walk` with `sound = true`, scratch sequences; the samples
  by their lengths in `Heroes3.snd`): `killfade.82M` once on its own channel at the dissolve's
  start (the boarding's at 100, the landing's at 900); the stepped tile's step sound started at
  the step's end where the view's middle changed terrain (§3.5: `HORSE08`, the water's, at the
  boarding's 770; `HORSE01`, the sand's, at the landing's 900) and stopped in the same
  millisecond by `hero_walk_end`; the ocean's ambient loop (`LOOPOCEA`) when the view moved (100;
  the walk's start at 300 with the start tile's `HORSE08`). No other sample.
- **Built** (M4 T2d2, one worker; *provisional*, M4's review list): the timeline's `Boats` (the
  empty boats and the boats sailed, `Boats::of` the live part's), `Start::boats` and
  `Start::water` (each tile's water flag in the art's order; none known, nothing is a landing),
  `Draw::hidden` (the hero off its tile and not lifted) and `Draw::boats`; a human's step split
  into `mobilize` (the lift, centring and whole-screen show, a key's step's one arrow
  `DESTINATION` on its tile) and `animate`, `stride` choosing the boarding (`board_start`: the
  hero turned to the step, hidden, `lose`: killfade and the dissolve) or the landing
  (`land_start`: the boat `moored` on the water tile facing the step, the view shown) before the
  frames; the visits `board` (the boat `sail`ed off the map, its colour the owner's, points 0,
  the hero list's slot, the boat lifted in its own facing's group mirrored by the hero's,
  MCL-Q35 in both profiles) and `land` (the hero out of the boat, points 0, killfade and the
  dissolve in), then `updated` (minimap, lists, status window, buttons) and, after a key's step,
  `stuck` (§5.7's tail); `Dissolving::holds` (only an object's removal holds the colour cycling:
  `board` cycles at 200, 400 and 600) and `Dissolving::then` (`Then::Taken`, `Board`,
  `Landed`); `frame_drawn` steps no frame with nothing lifted; `live`'s `Walking::hidden`,
  `scene`'s hidden hero not on its tile; the binary fills `Start::boats` and `Start::water` from
  the art and applies `Draw::boats` to the live part. Left out: the Admiral's Hat (built at M6 T9, design-m6 §6.66),
  the mouse-over's boats (the live part's at 0; the map's since M6 T8, design-m6 §6.51), a
  computer's boarding or landing (the computers' `step` unchanged), a find on the tile landed on.
- **Checked** (M4 T2d2): the four moved into `sequences.toml`, `to-record.toml` removed; `frames
  --only <id> --reuse` every frame exact (18, 25, 18, 27), the viewer's timelines the recorded
  ones (48, 74, 47, 82 lines), their `-frames.txt` kept; `drawn` the 50 situations and the 89
  other sequences the same, `--record` for the four (88 digests); the window's read-back exact
  on `board` and `land-walk`; unit tests (`timeline/tests/boats.rs`: the four replayed headless,
  the dissolves' contents, the boat lifted and put back, the queued actions, the sounds, speed
  4, the refusals), 416 in the library, 100 % of `h3-map-view`'s library (lines, regions,
  functions).

### 5.8 A spell cast on the map (M4 T2d3)

The last of T2d's three (the user at T2d3's start, 2026-11-19: Summon Boat, the spell whose result
the map shows with no target to pick; whole, the cut after the reading, the harness's cast and the
recordings the fallback). Read: the cast button's command `adventure_cast_open` 0x41C2F0 whole
(new), `adventure_spell` 0x41C490's switch (was `visions_cast`: the adventure spells by id),
`summon_boat_cast` 0x41C8A0 whole, `hero_spend_mana` 0x4D92D0 again (its slot), the spell book's
first opening on the map (`spell_book_dialog` 0x59C870: kind 1 takes the adventure bookmark, all
schools, page 0) and its place's click with that bookmark (`spell_book_proc` 0x59D429: the spell
returned and the book closed when it costs at most the hero's mana), `screen_dissolve`'s step −1
(33 ms) and `view_clip` 0x691250 (new). Recorded by the harness (the sequences in
`clients/map/to-record.toml`, the situations `seq-cast-boat*`), its book and `[[cast]]` below.

- **The opening** (command 8, the cast button or its hotkey C's key up): with a selected hero
  `mobilize_hero` with 0, 0, 1 (§5.7: lifted and centred, the whole screen shown; its lists'
  redraw leaves the status bar empty, MCL-Q22), the view drawn and shown (`view_show_step`: the
  objects' step when due), the adventure cursor; then the spell book, modal. Its screens are M5's:
  the harness keeps none while it shows. Its close (0x7801) ends the command; a spell goes through
  a ground's test (`hero_special_ground` 0x4E4EC0, not read: 21 with a spell above level 1 GENRLTXT 748's box, 33
  GENRLTXT 685's; neither recorded) to `adventure_spell`, then `status_window_choose` with 1, 1, 1.
  The screen when the book leaves is the map as the opening left it (`cast-boat`'s 300 against
  100: the hero lifted, the button up, the bar empty; the palettes' step at 200, taken while the
  book showed, not shown), the cursor the book's last (the default, frame 1 over its place) until
  the cast ends.
- **Summon Boat** (`summon_boat_cast` with the mastery). Refused with a box to a human and no cost:
  the hero on water (GENRLTXT 334, its name), no free water neighbour (335: the first of the eight,
  clockwise from up, with water and no object). The chance: `random_between(1, 100)` above the
  spell's by mastery (spell table +0x34) fails (337, its name; the cost spent); Expert's 100 never
  fails, the draw still made. The boat: the one the hero last left, else the nearest empty one of
  the player or of none (`summon_boat_choice` 0x4E54A0), taken off its tile; when that tile lies in
  the view's 19 × 17 tiles on its level, its box ((dx − 1) · 32, (dy − 1) · 32) to ((dx + 3) · 32,
  (dy + 2) · 32), dx and dy from the view's corner, cut to `view_clip` (8, 8) to (615, 551), both
  ends inclusive, saved, the view drawn without it and dissolved into it (eight steps of 33 ms);
  then put on the neighbour, its facing and type kept. With none, at Advanced or Expert
  `create_boat` there (type 0, facing 2, the hero's owner; no box), else GENRLTXT 336 and no cost.
  Then the spell's sound (spell table +0x4), the neighbour's box likewise saved, the view drawn with
  the boat and dissolved into it, `view_show_step`, the sound waited for, the cost spent
  (`hero_spend_mana`: the hero list's slot drawn, its rectangle alone shown), and the opening's
  `status_window_choose`. At that millisecond the map's own redraw, due since the book opened,
  comes too: the objects two steps on (`view_show_step`'s and the loop's), the view and the status
  window shown, the adventure cursor at the next poll.
- **MCL-Q14 seen** (inferred at M3 T4b): the slot's rectangle holds the movement bar and the
  portrait's first 40 columns, not the mana bar, so after the cast the hero list's slot is the same
  pixel for pixel as at 0 (`cast-boat`: the mana 10 to 3, the bar's frame 2 to 1 drawn but not
  shown), while the status window's kind 3, built again, shows 3. As the user answered (M3 T7c1):
  the client shows the slot whole, the original's behind `--bugs original` (the comparisons').
- **Recorded** (each twice, the timelines, the `[[cast]]` tables and the screens the same; speed 2,
  `seed` 7; C down at 100 and up at 160, the book's place 0 clicked at 300, the pointer parked):
  `cast-boat` (the boat in sight on (14, 8) to (9, 11): 48 lines, 24 screens; the book 160 to 300;
  the first dissolve 300 to 531 over (416, 96) to (544, 192), the second 564 to 795 over (256, 192)
  to (384, 288); the end at 828), `cast-boat-far` (the boat on (10, 1), above the view: moved in the
  click's millisecond, one dissolve 300 to 531, the end at 564: 36, 15) and `cast-boat-new` (no
  boat: one made, the same times: 36, 15). Two runs' palette steps at 0 differ (the load's real
  time, TRAPS), so their screens may differ while each matches its own live part.
- **The harness** (*provisional*): `Mem.spell_book` (the top dialog's vtable 0x641DCC), a state's
  `book` and the timeline's `<ms> book 1` and `<ms> book 0`, no screen kept while it shows (the next
  compared with the last kept before it); `Mem.message_box` none under it; a `[[cast]]` table
  after the `[[found]]` tables' kind (`at` the book's close, the `spell` it answered by
  `Mem.modal_answer`, `spent` the millisecond the hero's mana changed, the `mana` then, the `boats`
  moved or made since the book opened, `[from x, y, level, to x, y, level, type, facing]`, from
  −1 for one made); a situation's hero's `spells` (the writer's, the book worn in slot 17, its
  artifacts then the book alone).
- **The sound run** (`cast-boat` with `sound = true`, a scratch sequence; the samples by length):
  the button's press at 100 (151 ms), the ambient loop restarted by the opening's lift at 160
  (3 751 ms, looping), Summon Boat's own `SUMMBOAT` at the second dissolve's start (564, 1 200
  ms), and the cast's end waiting for it (`wait_for_sample`): the end at 1 764, not 828. The
  harness's look over the view had left the clock stepped, so a sound run with a click over the
  view never settled: `frames` now lets it run first.
- **Built** (M4 T2d3, one worker; *provisional*, M4's review list): `live::Cast` and
  `live::Summoned` (`Live::casts`, the `[[cast]]` tables read and checked), `Start::casts`,
  `State::book` and the timeline's `book` lines (the runner keeps no frame and writes no `screen`
  line while it shows); command 8's `cast_open` (the lift, the view drawn and shown, the book
  open), `book_act` (a click closes it with the next `[[cast]]`, whose `at` must be the click's;
  other inputs dropped), `summon`, `arrive`, `cast_dissolve`, `in_view`, `boat_box` and `cast_end`
  (the cost, the slot, the status window, the redraw due, the adventure cursor; `spent` checked);
  the dissolve generalised (`Dissolving`'s `from`, `rect` and `step_ms`; `Then::Summoned` and
  `Then::Cast`; the second dissolve blends from the back buffer the first one drew, at its later
  palette step, so `Dissolve::from` and a nested ended `before` compose it); the tables'
  `[map.cast]` (33 ms, the box in tiles, the clip, the view's 19 × 17) and `summboat.wav` among the
  effects, the layout's book cursor (frame 1); MCL-Q14 by `HeroStatus::mana` and `draw_slot` (the
  old bar kept under `Bugs::Original`, the slot shown whole under `Bugs::Fixed`, every slot draw);
  refusals `Unplayable::Cast` (no table, another `at`, another `spent`) and `Unplayable::Spell`
  (another spell, no boat or several). Left out: the wait for the spell's sample (the viewer's
  sound knows no lengths: with sound the original ends at 1 764, the viewer at 828), the window's
  cast (live it does nothing, as before), the book's own inputs, a cast opened with the hero
  already lifted (tested, not recorded), the refusals' boxes.
- **Checked** (M4 T2d3): the three moved into `sequences.toml`, `to-record.toml` removed; `frames
  --only <id> --reuse` every frame exact (24, 15, 15), the timelines as recorded (48, 36, 36
  lines), their `-frames.txt` kept; `drawn` the 50 situations and the 93 other sequences the same,
  `--record` for the three; the window's read-back exact on `cast-boat` (live: no cast); unit tests
  (`timeline/tests/casts.rs`: the three replayed headless, the book's span and refusals, both
  dissolves' boxes and steps, the boat moved and made, MCL-Q14 in both profiles, the sound's cue,
  the cursor, a second cast with the hero lifted), 430 in the library, 100 % of `h3-map-view`'s
  library (lines, regions, functions).
- **As built at M4 T6** (the reviewer's R3-5): `summon_boat_cast`'s two view draws are
  `view_draw_here` 0x40F870 (the exe map's reading), `adventure_view_draw` with its
  `status_window_choose` 0x40F861, as `hero_loss_effect`'s; so each dissolve keeps the status
  window its draw chose in the screen it dissolves from (`Loop::drawn_over`, shared with `lose`,
  §5.15). The recordings cast with the hero's window, which an unforced draw leaves as it is: no
  frame moved.

### 5.9 A record's start: the map's view (M4 T3a)

The first of T3's two (the user at T3's start, 2026-11-19: the map's view first, the panels T3b;
the object identity asked of the adventure lane withdrawn). No reading of the original: the
start is M1's (§1, §2, §2.7 to §2.10), its capture `h3map.py set` with `explored = "start"`.

- **The input** is a whole game's record as `h3-server record` writes it (record format 5,
  protocol v74): an adventure replay run through `h3_protocol::session::game`, one file per
  player, its first line the `GameRecordHeader` (the manifest: the packs, the profile, the
  rules' hashes, the map by its content hash and the import's version, the key tables), then one
  numbered server message a line, the first the `GameSnapshot`. A game's start is a replay with no
  command: `h3 adventure run --map <m.h3m> --script <empty> --record <r.toml>`, then `h3-server
  record <r.toml> --packs-dir packs --root <dir> --out <dir>` (the map gzip-compressed: the
  engine's reader takes no other; the writer's map is not, `gzip -n` it).
- **Checked against the viewer:** the manifest the protocol makes of the viewer's own rules (the
  record's packs and profile read from the repository's `packs/`) and of the map file
  (`h3_protocol::map::game::manifest`) equals the record's, or the record is refused; the map read
  and imported again (`h3_map::import`): MCL-Q21 (b), the viewer's load refuses a map the import
  refuses.
- **Each object of the view** comes in tile order without an index (`docs/06-security.md`): the
  map's file objects but its heroes (34, 70, 214) and boats (8) pair in order with the import's
  static objects (`h3_map::import_map`), and a view's object is the first such not yet taken with
  its type, anchor and masks (two alike special grounds either way); else, drawn when the game was
  built, the first with a random type at its anchor (a random dwelling also one column left of
  it: the Angel Portal's shift, the adventure lane's T94a); else the record is refused.
- **What a random object became**, as the original's copy names it (§2.7): a random resource the
  pile of its drawn resource (`avtwood0` … `avtgold0`, the view's pile type's resource), a random
  monster the last template of class 54 with its creature (`MonsterView::creature`). A random
  artifact, dwelling or town keeps its random template (`MCL-STUB-1`: the view names no drawn
  artifact, asked of the adventure lane; a dwelling's class and subclass are the import's table,
  `h3_map::import::codes` crate-private; a town's picture by its buildings is T3b's).
- **Owners, heroes, boats, explored tiles:** the view names players, its `players` give their
  colours; a hero's class its type's (the packs list heroes and classes in the original's order),
  facing right as the original's new game has them (§2.8; the engine keeps no facing: T4 takes it
  from the steps), a hero's boat's flag its owner's; an object the view does not show keeps the
  file's owner (under the fog it is not drawn); the explored bits as `size × levels` rows.
- **Built** (M4 T3a; *provisional*, M4's review list): `h3_map_view::engine` (pure; the library
  now depends on the engine's `h3-protocol`, `h3-game`, `h3-adventure` and `h3-kernel`, no new
  external crate): `parse`, `load`, `start` (a `live.toml` table: `viewer`, `defs`, `classes`,
  `owners`, `heroes`, `boats`, `explored`, and which objects the view shows), `differences`;
  `render --record <r.jsonl> [--packs <dir>] [--check]` (the binary; `h3-files` reads the packs):
  the table applied as a capture's after `--live`'s (`render::apply_live`), or with `--check`
  compared with `--live`'s capture: the viewer, the explored rows, each object the view shows
  (its DEF's name in any case, its owner), the heroes and boats on explored tiles (the capture
  holds every one in memory); a writer situation's `explored = "start"` (the parser's, as the
  harness's).
- **Checked** (M4 T3a): two new situations, `engine-start-owners` (`owners-objects`' map: eight
  colours' heroes, owned mines, dwellings, garrisons, a lighthouse and a shipyard, the explored
  circles of Red's hero and of the two objects Red owns) and `engine-start-town` (Deluge's lake,
  Red's town and two heroes, Blue's hero in sight, empty boats of the three types, monsters and
  piles with their counts given, an artifact, Blue's mine), captured (`set --only`, both exact);
  the engine's start of each map against its capture: `render --check` finds no difference (the
  town's: 249 explored tiles, seven objects in sight, Red's two heroes and Blue's, the three
  boats). `tests/engine.rs`: a game built on a writer's map (a random resource, monster,
  artifact and dwelling, a sawmill, a pile, three colours' heroes, a boat), every refusal, what
  `differences` finds.
- **As built at M4 T6** (the review's R4): a record whose header's `first` is not 1 (a server's
  bounded record cut at a later snapshot) is refused (`Refused::Cut`: a mid-game start is not
  M4's); the start is built on the map file's own art before `--live` changes it (a random
  dwelling the capture's: its comparison now names `MCL-STUB-1`), and an art of another map is
  refused (`Setup`); `--check` needs `--record` and `--live`, `--packs` needs `--record`; the
  record is decoded once (`engine::check`). `MCL-STUB-1` no longer holds a random town (§5.11).

### 5.10 A record's start: the panels (M4 T3b1)

The first of T3b's two (the user at T3b's start, 2026-11-19: the panels first; the hover's
facts, the towns' pictures and the shipped maps T3b2; a fact the record lacks an `MCL-Q<n>`, never
a rule copied into the client). No reading of the original: the panels are M3's (§4.1, §4.5, §4.7
to §4.9, §4.13), their capture `h3map.py set`.

- **From the first observation** (`h3_map_view::engine`'s `panels`, the live part's `kingdom`,
  `status`, `realm` and `[chosen]` as the harness writes them): the viewer's heroes on the map in
  their types' order (the original's new game: every capture's `hero_list` so far, 17 situations
  with two heroes or more, shipped maps among them; the later hires appended, T4's), each one's
  portrait its file's (the hero standing on its tile) or its type's, its points and mana the
  view's; the viewer's towns in the view's order (one a player in this task's maps: a shipped
  map's several, T3b2's: `shipped-hoard`'s list is not in the towns' order), its faction, Fort
  and day's build; the first hero selected, else the first town, else none (the original's
  start); the treasury in the original's resource order; the date by the engine's calendar
  (`CalendarParams`: the month, the week of the month, the day of the week).
- **The status window:** a hero's type, whether the map names it (the art's names), its base
  primary skills (the original's +0x476 as stored), its army by slot; a town's name the map's
  (`TownName::Own`, the view's `name`) else its faction's first (the client's: the engine draws
  none), its hall and fort by the view's levels (all the window draws of the buildings: §4.8), its
  garrison hero's mark, the army the view shows, its silo the income's resources but gold (the
  town part has no other), its gold. The kingdom's window: the viewer's towns by their halls, the
  players in the game by the map's teams.
- **Not in the record** (MCL-Q36; the adventure and server lanes' inboxes): a hero's morale and
  luck as the status window shows them (0 meanwhile) and whether it can still move (shown as
  having points left).
- **MCL-Q15 (b)** (*provisional*, M4's review list): an amount of more than seven characters
  (`panels::AMOUNT_FITS`: the 50-pixel box holds seven of `smalfont.fnt`'s 7-pixel digits) shows
  whole in `tiny.fnt` (5-pixel digits: the treasury's ten fit) in the layout's items 1016 to 1022,
  in the same boxes, centred on the line; with `--bugs original` the original's cut. Rejected: the
  executable's own `%dk` (0x660CB0) in thousands, which still passes the box from a thousand
  million.
- **The comparisons' staging** (the harness, additive): a situation's hero `name` and `map_army`
  and town `name` written into the map (the new game then draws no army: the engine's start and
  the original's hold the same); `bonus = "gold"` (every player's starting bonus Gold: no artifact
  changes a hero; `h3drive.gold_bonus` counts the rows' Gold, a row's value sitting in either of
  the dialog's two arrays) and `resources` written, shown by `select` then `reselect` (the turn
  start's hero chosen back), since the engine has no starting bonus yet (E10's). The town's own
  name kept as the situation's text in the live part (`OWN_TOWN_NAMES`), never the original's.
- **`h3map.py engine`** (no Wine): each situation of `set.toml` with an `engine` entry: its map
  gzip-compressed, the engine's start recorded (`h3 adventure run`, `h3-server record`), `render
  --record --check` against the kept live part and its pixels against ours at the kept live part
  (exact there: `set`), each as the entry expects (`differs`, `pixels`).
- **Checked** (M4 T3b1): `engine-start-panels` (Red's Rion and Astral, their armies in the map,
  Astral named by it; Red's town named by it; each chosen in turn) captured exact and the engine's
  start of it equal on the whole screen (0 pixels) and in every panel's table, `[chosen]` with the
  town's own name among them; `engine-start-town` (now with its heroes' armies in the map, its
  town named, the Gold bonus and the resources written) only in Orrin's morale (MCL-Q36, 157
  pixels); `engine-start-owners` (one hero of Red's: no reselection, the bonus's gold stays) in the
  resources and the morale (192 pixels). `tests/engine.rs`: the panels of a start, a town's window
  selected or nothing, a hero off its file tile, what differs.

### 5.11 A record's start: the hover, the towns' pictures, the shipped maps (M4 T3b2)

The second of T3b's two (kept whole by the user at its start, 2026-11-19; `MCL-STUB-1` still the
adventure lane's). No reading of the original: the hover is M3's (§4.10 to §4.12), its capture
`h3map.py set`.

- **The mouse-over's facts** (`h3_map_view::engine`'s `hover`: the live part's `[hover]` as the
  harness writes it, `hover::Facts`): per map object its entrance's word (a monster's count the
  word's first count, the view giving the word only: the hint's thresholds are the view's,
  ADV-FOG-006; a town's its index among the towns written), whether a town or a garrison holds an
  army (its garrison as the viewer's level shows it, a hero on the town's entrance), what the
  viewer knows (its team's kind marks; the selected hero's once-per-hero mark of the object, its
  day or week mark of the type, its kind's once-mark; the player's own visits: what it learnt,
  a weekly mark) by the class's rule of §4.11, and the contents of §4.12 (a mine's resource, its
  production's for the owner's team, else its subclass; its guards' word and creature, several
  as [`hover::SEVERAL`]; a Shrine's spell, a Tree's price, a Witch Hut's skill as the player's
  visits learnt them, each learnt by the selected hero or not); the towns the viewer sees in the
  view's order, a name the map's own (text) else its faction's first; the heroes in the view's
  order by type and own name, the viewer's list by type; the map's teams; the selected hero's day
  points (`max_movement`).
- **Not in the record** (MCL-Q37, the adventure and server lanes' inboxes): the selected hero's
  costs over several days (a `Moves` query answers today's, and no record holds an answer), the
  tiles a monster guards, whether another team's town or garrison holds an army at the viewer's
  level 0, a visited creature bank's guards; none written. They change only the cursor over a tile
  a capture looked at (`reach`), so a still without the pointer's costs compares exactly; a Seer's
  Hut's quest neither (the engine's views show no Seer's Hut or Quest Guard yet, nor an Obelisk:
  their hint is their name).
- **A town's picture** by its faction and its view's public fort and Capitol (0x4C9ADE's tests:
  the Capitol's list, a Fort's to a Castle's, a village's), a random town a town of its faction;
  a town the view does not show its new game's picture by the map's buildings (`Live::at_start`'s,
  as the capture's).
- **A town the map names** (shipped maps, kept captures): the harness writes 65535 for a name
  `TownName.txt` lacks (`hover::MAP_TOWN_NAME`, M3 T7a's mark); the viewer names it from the map
  (`MapArt::town_names`: the game's towns are the map's in its order; `Facts::name_towns`), the
  engine's view by its own text.
- **The comparison** (`render --record --check`): besides T3a's and T3b1's, the mouse-over of the
  engine's start against the capture's over every tile either explored (`Hover::differences`:
  explored, the hint's text, the cursor's frame and action, each with the selected hero of its own
  kingdom; five tiles named, the rest counted); a still's pointer over the view (a situation's
  `pointer`, inside a drawn tile off the scroll zones: MCL-Q18 stays out) shows the map's hint and
  cursor there, the capture's cost of that tile read first (`look_over_view`).
- **The shipped maps** (a scan of the 160 starts in the engine: random objects, monsters without a
  count, abandoned mines and unnamed towns in Red's sight, random or generated heroes, heroes the
  map does not arm): two show no draw in sight, Adventures of Jared Haret and Good Witch, Bad
  Witch; a shipped situation may now give `bonus` with `players` (its rows), `resources`,
  `select`, `reselect`, `pointer`. Both heroes start at level 3 by the map's experience: each
  game draws their two level-ups' primary skills (and Glinda's mana by her Knowledge), the
  differences left. The town list's order at a shipped map's start is not the map's (`start-hoard`:
  the Fortress, index 9, before the Castle, 3; neither the map's main town): MCL-Q38, the view's
  order kept.
- **Checked** (M4 T3b2): `engine-start-hover` (new: Red's two heroes among a monster, mines,
  visitables and a Shrine, Red's Castle and a neutral Rampart named by the map, the pointer over
  the Rampart), `start-jared` and `start-good-witch` (new, shipped) captured exact (`set`, 0 of
  480 000); `engine-start-town` and `-panels` captured again (their `[hover]` towns as the
  harness writes them); `h3map.py engine`: all six starts as expected, every explored tile's
  hint and cursor the capture's, the pixels only the panels' MCL-Q36 morale, the bonus's gold
  (`engine-start-owners`) and the two level-ups' skills.
- **As built at M4 T6** (the review's R4): the facts' class rules read the class the game loads
  (`Records::game_class`: 219 a garrison's 33, 220 a mine's 53, as the tiles' records the hint
  dispatches on; the live part's `classes` keep the map's, which the sound reads); `--check`
  prints what it compared, names the choices as not compared when the capture holds no
  `[chosen]` (a situation's `choose`, by design: §5.10's "when the capture holds one") and fails
  on a capture without `[hover]` (one from before T3b2: the comparison holds the mouse-over).
- **As built at M4 T6** (the review's R6-1, the harness): a shipped map's `bonus = "gold"` was
  accepted and dropped (`to_shipped` took no `gold`), so `start-jared` and `start-good-witch` were
  captured with the scenario's Random bonus; it is now set before Begin as a writer's map's
  (`h3drive.gold_bonus` for `players` rows), and `check_situation` refuses a shipped `bonus`
  without `players`. Both starts are to be captured again (`set --only`), their `engine` entries
  checked again.

### 5.12 A record's own walks and turns: the reading and the scripted games (M4 T4a1)

The first of T4a's two. T4 cut in three by the user at its start (2026-11-19): T4a the viewer's
own turns (its walks along the engine's paths, End Turn and the turn's change), T4b the visits,
T4c the other players' turns, the viewer's controls and a golden replay viewed to its end; T4a cut
again at its start (the agreed fallback): T4a1 the reading and the recordings, T4a2 the viewer.

- **A record's facts of a walk and a turn** (protocol v74, record format 5: `h3-server record`
  of `h3 adventure run --script`): the player's own command echoed (`GameAccepted`: `MoveHero {
  hero, path }`, its tiles in order without its own; `EndTurn`), then its events: one
  `HeroStepped { from, to }` a step, one `MovementChanged` after the walk (the points left; at a
  turn's start only when they changed), a `GameReveal` after the command's events when it
  explored tiles (every tile whose sight changed, by area), `TurnEnded` and `TurnStarted` a
  player, `DayStarted`, `WeekStarted { kind }`, `MonthStarted { kind }`, `ResourceGained` (a
  town's income at the day's start). The engine refuses a path with a step it cannot pay
  (`TooFewPoints`, ADV-MOV-006), so a command's path is walked whole that day; a path the
  original shows past today's points (its destination clicked) is not in the record.
- **The path's arrows** (`make_hero_path` 0x418DD0, read whole; the map's entry): the
  pathfinder's path from the hero to its destination, each step priced at the points left
  (`hero_step_cost` 0x4B18C0, the engine's) and taken off them; the tile a step enters gets
  `path_arrow_frames` 0x6782AC [the step's direction + 8 × the next step's] + 2 (directions
  clockwise from north, `step_directions`' order; the out step's direction, plus 8 for a straight
  step or its reverse, 16 for a turn one way, 0 the other), the destination 1 (frame 0, the
  cross); 25 more (the red twin, `adag.def` frames 25 to 49) where the points left after the
  step are below 0. So the arrows are a drawing rule of the client's (the table's 64 numbers into
  the tables, T4a2), the colour a fact the walk gives: a record's path walked whole is green.
  Recorded (`game-walk`): `13,12,0,12` … `16,12,0,1` east (10 + 2), `18,12,0,21` east into
  south-east (19 + 2), `19,13,0,13` south-east (11 + 2), as the table gives.
- **A step's order** (`hero_move_step` 0x4805E0, 0x48103F to 0x481191): the tiles around the
  step's destination revealed (`reveal_disk` 0x49D160, radius `hero_scouting_radius` 0x4E4070,
  0x48106B; the minimap redrawn there only in a network game) before the step's animation
  (`hero_walk_animation`, 0x48117A), whose frames so show the shroud lifted from the first; the
  points taken off after it (0x481182), the bar's at the step's end. Recorded (`game-walk`, hero
  speed 2, 150 ms a step): the points 1560, 1460, 1360, 1260, 1160 (100 a straight step on
  grass), 1060, 960, 819 (141 a diagonal one), 678, then the key's step 537.
- **What the record lacks** (each an `MCL-Q<n>`, a note in the engine lanes' inboxes): a step's
  points and the tiles a step revealed (MCL-Q39: one `MovementChanged` and one `GameReveal` a
  walk); a normal week's and month's name (MCL-Q40: `Week::Normal` only). Seen too: the original
  banishes a player who held no town for seven days (`game-week`'s first take: Blue, a hero and
  no town, out on day 8, then Red's victory), E10's victory and loss, which the engine does not
  have yet: the scripted games give every player a town.
- **The scripted games** (`clients/map/to-record.toml`, recorded with `frames --sequences
  map/to-record.toml --only <id> --no-check`; T4a2 moves them into `sequences.toml`): sequences
  on situations the engine imports (`game-walk`, `game-turns`: `explored = "start"`, Red's heroes'
  armies in the map, the starting bonus Gold and the engine's resources written, shown by a
  second hero's selection and the first's again), each with a new key `script`, the engine's
  commands of the same game as `h3 adventure run --script` reads them (`h3map.py` accepts and
  checks it: a list of non-empty strings). `game-walk`: a path of four tiles east clicked twice,
  one of four to the south-east clicked twice (the original's `hero` lines: east, east, then
  south-east twice), a key's step (Page Down); `game-day`: End Turn, the computer's turn out of
  sight, day 2's start, a path of four tiles clicked twice; `game-week`: End Turn seven times, the
  second week's message (the engine's week 2 a normal one with the default seed: the original's
  draw forced, `week_chance` 2, `week_name` 4), closed by Enter.
- **The records against the recordings:** `game-walk`'s engine record walks the same tiles and
  leaves the same points after each command (1160, 678, 537); its start against the recording's
  live part at 0 (`render --record --check`): equal but the cursor over the two tiles whose cost
  the capture read (MCL-Q37's day costs, as T3b2 found). `game-day`'s: day 2's start with the
  town's 500 gold (the original's kingdom 20 500 at the turn's start), the hero's points full and
  1160 after its walk, as the original's. `game-week`'s: days 2 to 8 each with 500 gold (20 500 to
  23 500), week 2 a normal one in both (the original's draw forced to it, name 4), its message a
  box of style 1 at day 8's start (6160, closed by Enter at 7160). Blue's turns on its island are
  out of Red's sight: the original's computer hires a hero and enters its town (`[[turn]]`'s
  heroes), the engine's script only ends them, which no fact of Red's record shows.

### 5.13 A record's own walks and turns played (M4 T4a2)

The second of T4a's two (kept whole by the user, 2026-11-20). The viewer plays §5.12's three
scripted games, moved into `sequences.toml` (`to-record.toml` removed), from their engine
records: `h3map.py` makes the record of a sequence's `script` (`engine_game`: `h3 adventure run
--script`, then `h3-server record`, the root workspace's debug binaries; the gzip map beside it)
and the binary plays the sequence from it (`sequences <id> --record <r.jsonl> --record-map
<map.h3m>`), in `frames`' frame check and in `drawn`.

- **The record folded** (`h3_map_view::engine::played`, *provisional*): from its first
  observation, each event folded (`GameObservation::fold`) and each reveal (`reveal`); the
  viewer's `MoveHero` echoed (`GameAccepted`) opens a walk with its path's tiles, its hero's
  `MovementChanged` gives the points it left, the next `GameTurn` closes it with the tiles
  explored since it opened. Each of the viewer's `TurnStarted` after the first gives a
  `[[turn]]` table as a recording's (`live::Turn::read`): the panels' kingdom of the
  observation then (`engine::panels`, T3b1's), the date's window at its first frame (kind 1,
  frame 0: `player_turn_start` 0x4CC7D0 asks it, §5.1), the week's and the month's kind as the
  fold holds them, a normal one's name the client's (MCL-Q40 (b): the week's number less one
  modulo the 15 names, the month's modulo the 10); `at` 0 and no heroes or boats (nothing moves
  out of the viewer's own turns in these games: the other players' turns are T4c's).
- **The start and the facts:** the record's start (`engine::start`, §5.9 to §5.11) and its turns
  applied after the kept live part, as `render --record` applies a start; the recording's
  timeline is only compared (its `arrows`, `points`, `cursor` and `hero` lines unread).
- **A walk** (`timeline::Start::moves`, `timeline::Move`): each walk the selected hero starts (a
  path's second click or a key's step) takes the record's next; each step's tile is checked
  against the walk's (`Unplayable::Moved`: a step off it, a walk past the record's last, a walk
  ended short of the record's). A step's tiles are revealed at its start, before its animation
  (`reveal_disk` at 0x48106B, §5.12): the view shows them from the step's first frame
  (`Draw::walked`), the minimap from the step's end (`Minimap::walked`: its draw at
  `after_step_guard_check` 0x4800A5; `reveal_disk` draws it at once only in a network game); the
  points at the step's end. MCL-Q39 (c): a record gives the walk's points at its last step and
  its whole reveal at its first.
- **The path's arrows** (`timeline::arrows`): the record's path from where the walk before left
  the hero, each tile `path_arrow_frames` [the step in + 8 × the step out] + 2 (the table's 64
  numbers in `[map.walk] arrows`), the destination 1, all green: the engine walks a path whole
  that day (ADV-MOV-006). The original's `arrows` lines of the three games are these.
- **The comparison:** the viewer's timeline against the original's recorded one; their
  differences (a longest common subsequence's complement, `- ` the original's line and `+ `
  ours, in order) must be the gaps listed in `timelines/<id>-gaps.txt` (the verdict "the
  record's n gaps as listed"); the frames' differing counts in `<id>-frames.txt` as for every
  sequence.
- **Found** (the screens recorded again in this sandbox; the frames at 0 exact):
  - `game-walk`: 6 gaps, the points of the steps before each walk's last (MCL-Q39); 24 of its 44
    frames differ, all within the walks: the tiles beyond the start's circle shown from the
    first step (the original lifts them step by step) and the movement bar until the last step;
    the screen after each walk, the key's step included, exact.
  - `game-day`: End Turn, the computer's turn out of sight and day 2's start (the date's window,
    the kingdom with the town's income, 20 500 gold) exact; its walk's 3 gaps and 12 frames as
    `game-walk`'s.
  - `game-week`: no gap in the timeline: the seven turns' starts exact; 9 of its 56 frames
    differ, by 361 pixels each, from week 2's message to its close: the week's name (the
    client's second, the original's draw forced to its fifth; MCL-Q40).
- **Checked:** the three games exact but the listed gaps, again after `master`'s replay format
  v20 (#1066); `drawn` all the same; `check.sh --no-coverage` all gates, `h3-map-view`'s coverage
  at 100 %; the scoped verify.
- **As built at M4 T6** (*provisional*): a record's walk is its path as commanded, its steps the
  record's `HeroStepped` (`Move::stops`). One short of the path's last node is a visit from
  beside: a find's (`Loop::beside`), else one the map does not show (a meeting, M5's; an object
  whose visit tells nothing: `Loop::pass_by`, the hero turned to it and its points spent, no
  step). Fewer is a walk stopped on the way (an event, a guard's battle): it ends after the
  record's last step with the record's points there, the rest of its path left shown, its visit
  where it stopped. The original's frames of either case are not recorded.

### 5.14 A record's visits played: the message boxes (M4 T4b1)

T4b cut in two by the user at its start (2026-11-20, by family): T4b1 the message boxes (the finds
told and taken, the questions and choices with the record's answers, the level-ups), T4b2 the
map changed by a visit (the flags, the boats). Summon Boat moved out of T4b by the user the same
day: the engine casts no adventure spell (`AdventureCommand` holds `MoveHero`, `BuildBoat` and
`Revisit`; E08 has not placed the adventure spells), so no record holds a cast.

- **A record's facts of a visit** (protocol v75, record format 5; the engine's games of the
  `seq-find-*`, `seq-choose-*`, `seq-ask-pandora` and `seq-level-up` situations read first): a
  walk onto an object's entrance or a key's step onto a blocking object is a `MoveHero` whose
  path ends on the entrance or on the object's own tile (no `HeroStepped` for a visit from
  beside, its points spent as a step's: 100 on grass, the original's too, `game-finds` at 3200),
  then its events: a Temple `OnceMarkChanged` (its morale), at a visit again `NothingGained {
  why: Visited }`; a pile `ObjectRemoved` and `ResourceGained` (the map's amount, gold's times
  100); an artifact `ObjectRemoved` and `HeroChanged { AddArtifact }`; a Learning Stone
  `GainExperience`, then `LevelUpOpened` (two offers, answered `level-up first` or `second`, then
  `LevelGained`) or `LevelGained` alone (none or one offer); a Windmill `ResourceGained`, emptied
  `ObjectEmpty`; the Arena `ChoiceOpened`, its answer `DecisionClosed` and `GainPrimary`;
  Pandora's Box `OfferOpened`, its answer `OfferAnswered`, `ObjectRemoved` and its gains; a
  treasure chest `ObjectRemoved` and `ChoiceOpened`, its answer `DecisionClosed` and the part
  taken (`ResourceGained` or `GainExperience`).
- **What the record lacks** (each an `MCL-Q<n>`, notes in the engine lanes' inboxes): a choice's
  and an offer's parts before the answer (MCL-Q41: a chest's box shows both, the record neither;
  the server lane's SRV-STUB-5); a once-per-hero object's visit the hero's mark refuses (MCL-Q42:
  the Learning Stone's and the Star Axis's `revisit` give no event, the Temple's
  `NothingGained`). Seen too: the status window's morale and luck with an artifact's bonus (the
  Pendant of Courage's +3, recorded in a first take of `game-finds`): the record holds neither
  (MCL-Q36), so `game-finds` picks the Pendant of Dispassion, which no panel shows.
- **The record read** (`engine::played`, *provisional*): each of the viewer's `MoveHero` with a
  tile a `Visit` at its last tile with the command's events, then each `Answer` echoed after it
  with its own (another command ends the visit); each walk's end (`Played::ends`: its last
  `HeroStepped`'s tile, none for a visit from beside; the arrows of the next path start there);
  the level-ups (`Leveled`: a `LevelUpOpened`'s dialog and the offer its `LevelGained` took, a
  `LevelGained` alone a dialog with none or one offer, each offer's level the one it reaches by
  the hero's skills then; the hero's type, the primary skill); the viewer's heroes' experience at
  the start by their tiles (the levels a visit's experience reaches).
- **What a visit tells** (`engine::visits::told`, *provisional*): by the class of the object on
  the visit's tile (the mouse-over's tiles, as Part A's finds) a find told, Part A's `Find` with
  the record's facts (a Temple visited or its mark's morale; a pile's resource and amount; an
  artifact; a Learning Stone's experience, its box's picture the record's amount; a Star Axis; a
  Windmill's resource or its emptiness), what the panels show at its box's close from the events
  (`visits::gain`: the resources, the primary skills, a mark's morale and luck, the experience)
  and the object taken where an `ObjectRemoved` says so; or a question with the record's answer
  (Part A's `Ask`: the Arena's gain the answer's, Pandora's Box's rewards the answer's gains, a
  chest's part taken the answer's gain and the other none, `stub: MCL-Q41`). The adapter lays
  them out as Part A's (`Painter::record_finds`): a find's later visit its `again` box; a
  question's answers but the record's left out (another refused, `Unplayable::Answer`; the
  Arena's Cancel kept with its Attack, MCL-Q33); the level-ups' dialogs from the record's facts
  with the offer each answer took (`LevelBox::chosen`: the OK with another refused,
  `Unplayable::LevelUp`).
- **The timeline:** a visit from beside on a record takes the record's next move, its one tile
  the object's (`Unplayable::Moved` else), its points the move's (the hero stays); the rest as
  Part A's.
- **The scripted games** (`clients/map/sequences.toml`, situations `game-finds`, `game-asks`,
  `game-level`; Rion with its army in the map as `game-walk`, a town of Red's out of the way):
  `game-finds` a key's step onto a Temple (its box), off and onto it again (the visited box), a
  gold pile beside (1 000: kind 6, taken), a step and the Pendant of Dispassion beside (its box,
  taken); `game-asks` a step onto the Arena (+2 Attack clicked, Enter), Pandora's Box beside
  opened (1 500 gold), a step and a chest beside (its gold chosen; the original's gold written as
  the engine draws it, 1 500, `visits`); `game-level` a step onto a Learning Stone at 0
  experience, level 2's dialog with two offers, the right one clicked, the OK clicked. A click's
  pointer moved off the map at once (a record gives no reach: the cursor over the view after a
  box is MCL-Q37's). The level-up's draws: the engine's seed (`engine_seed`, `h3map.py` passes
  it to `h3 adventure run --seed`; the viewer's `Sequence` accepts it) one whose draws are the
  original's under the sequence's `seed`, found by a search over the engine's seeds (74:
  Knowledge, Advanced First Aid and Basic Diplomacy, the original's under seed 1).
- **The timeline's queue:** a box the loop's turn opens (a walk's end, outside the millisecond's
  actions) emptied the input queue then, but its `flush` stayed set and dropped every action
  after the first of the next millisecond that had any (`game-asks`: the click on the Arena's
  picture kept, the pointer's move off the map lost); it is cleared before a millisecond's
  actions now (the other 99 sequences as recorded).
- **Found** (the screens recorded in this sandbox; each exact at 0): `game-finds` and
  `game-level` exact, their timelines and every frame (no gap); `game-asks`' timeline exact, 3 of
  its 43 frames differing by 136 pixels: the chest's choice without the experience's amount
  (MCL-Q41 (c), `game-asks-frames.txt`).
- **Checked:** the three games exact but the listed gap, each recorded twice (`game-finds` three
  times: its second run's objects' step after the pile's dissolve a millisecond later, the third
  as the first); `drawn` all the same (the 102 sequences with the three new); `check.sh` all gates
  (its tests but the client lane's `save` test, red on `master` at the start and fixed there
  during the session), `h3-map-view`'s coverage at 100 %; the scoped verify.
- **As built at M4 T6** (the reviewer's R2-1 to R2-9, *provisional*): each of a record's visits is
  a find of its own (`engine::visits::lay`, `Laid`, `Kept`: tested in the library), told at its own
  walk's end (`Found::walk`, the timeline's last walk taken; from beside, the walk under way or the
  next), with its own box, gain, flag and level-ups: a Windmill taken, then found empty; a dwelling
  hired by each hero; Pandora's Box declined, then opened. A recording's find (no walk) is told as
  before (its first boxes, then `again`). The level-ups are the record's own (`Visit::levels`:
  each `LevelUpOpened` or lone `LevelGained` while the visit's events are read, its battle's end's
  too), any hero's, laid out with the hero's own name, class (the record's rules') and portrait
  (its slot's in the start's list, else its type's), due once the visit's experience shows and
  opened where its handler calls `hero_level_up` (a battle whose monster stands too); the tables'
  thresholds only for a recording. Pandora's Box shows every part the record tells
  (`visits::rewards`: the experience, the primary and secondary skills, the spell points and the
  battle bonuses against `Visit::held`, the resources gained and lost, the artifacts, the spells,
  the creatures joined and those of the army dialog), its map text (read from the map file at run
  time) in a box of its own before the question; a Box whose guards the answer fights, and a
  class-20 dwelling's hire, tell nothing (not built); the visit goes on through its army dialog
  (GAM-DEC-004: a reward's creatures with no room). An artifact picked up shows its primary
  skills on the hero's window (the tables' `artifact_skills`, taken as worn: SRV-STUB-7). A
  School of Magic bought from tells its box (its gain and price the record's; left, nothing:
  MCL-Q41). The parts the record does not tell: MCL-Q54.
- **As built at M4 T6** (*provisional*): a visit that takes its object off the map and tells
  nothing else Part A builds (a Scholar, a Spell Scroll; an event's removal aside, which draws
  nothing) takes it alone (`Told::Taken`): from beside, the pickup's dissolve and sound, no box.

### 5.15 A record's visits played: the flags and the boats (M4 T4b2)

The second of T4b's two (the user's cut at T4b's start, 2026-11-20); kept whole by the user at its
start (the same day; offered a cut by family, the flags first).

- **A record's facts** (protocol v76, record format 5; the engine's games of `game-flags` and
  `game-boats` read first): a step onto a mine's or a Lighthouse's entrance is a `MoveHero` whose
  events are `HeroStepped`, `ObjectFlagged { object_type, anchor, owner }` (the visitor's
  player id, not its colour: as built at M4 T6 below), `TilesRevealed` (none new here: the step's reveal covered the radius) and
  `MovementChanged`; a dwelling's has `OfferOpened` after its flag, its answer `offer accept`
  then `OfferAnswered` and `CreaturesJoined` (the Guardhouse's 14 Pikemen; the engine tells
  `JoinRefused` without room and `NoneToRecruit` with none, not recorded here); a boarding
  `HeroStepped`, `Boarded { hero, boat: its type, at }` and the points 0; a landing
  `HeroStepped`, `Landed { hero, boat, at: the water tile, facing }` and the points 0 (the
  original's too at both). A turn's start is `TurnStarted`, then in the same message the heroes'
  new points (`MovementChanged`: 1 500 in the boat, the sea's).
- **The record read** (`engine::played`, *provisional*): a walk's `Boarded` or `Landed` its
  [`Move::sea`] (`timeline::Sea`: `Board(type)`, `Land(the boat left)`; a facing past 7 none);
  the viewer's turn's start table built once its message's events are folded (before, at its
  `TurnStarted`: the points it showed were the last turn's, `game-boats` at 1460).
- **What a visit tells** (`engine::visits::told`): a mine (53; its resource its type's, 0 to 6)
  or a Lighthouse (42) with an `ObjectFlagged`, Part A's `Find::Mine` or `Find::Lighthouse` with
  the record's colour; a dwelling (17, 20) its hire's question (`Ask::Hire`, its flag where the
  record raises one), answered `accept`: the free creatures as the record tells them (joined,
  refused without room, none); else nothing (a declined hire names the dwelling's creature, which
  the record does not: not built; the hire dialog is M5's). The adapter (`record_finds`) raises
  the flag in the record's colour (`Found::flag`), as Part A raised the visitor's.
- **The timeline on a record** (`Loop::sea_on_record`): a walk's last step boards or lands as the
  record says, in place of Part A's boats and water: the boarding takes the empty boat on the
  tile, with the record's type (none there: the step is off the record, `Unplayable::Moved`), the
  landing puts back the record's boat facing the record's way; a step the record says neither of
  is a plain step (Part A's `boat_on` and `landing` serve a recording alone).
- **The dissolve's status window:** `hero_loss_effect`'s view draw chooses the status window
  (`adventure_view_draw`'s `status_window_choose`), and `status_date_update` 0x4511A0 shows the
  date's step at once, outside the dissolving middle; the viewer's `lose` kept the screen before
  that draw for all but the middle, so the date's window stayed a frame behind through
  `game-boats`' landing (4250 to 4705: 20 790 pixels). `lose` now keeps the window the draw chose
  in that screen (Part A's `board` and `land` show the hero's window, which an unforced draw
  leaves as it is).
- **The scripted games** (`clients/map/sequences.toml`, situations of the same names; Rion and
  the second hero as `game-finds`): `game-flags`: a key's step up onto a neutral Sawmill's
  entrance (anchor 13, 11: its box with the wood per day, Enter), down, two right onto a
  Lighthouse (14, 12: its box, Enter), right and up onto a neutral Guardhouse's entrance (15, 11:
  its flag, its hire's question, Enter, the 14 Pikemen's box, Enter); `game-boats`: Rion on a
  lake's shore (`patches`), a key's step right onto an empty boat facing right (MCL-Q35's mirror
  not met), End Turn, the computer's turn out of sight (Blue on an island, as `game-turns`), on
  day 2 a step right at sea and one back, then one left onto the shore.
- **Found** (each recorded twice, the second run `ok`, exact at 0): `game-flags` exact, its
  timeline (155 lines) and its 47 frames, no gap; `game-boats` exact (141 lines, 53 frames) once
  the turn's table and the dissolve's window above were fixed (before: the points at 1460, 139
  pixels to 3000; the date's window through the landing's dissolve). The record's start's boats
  and Part A's rules had already played the boarding and the landing as the original.
- **Checked:** the two games' sequences in `sequences.toml` with their timelines, kept live
  parts, frames and gaps (none) in `timelines/`; `frames --only <id> --reuse` every frame exact;
  `drawn` the 56 situations and the 102 other sequences the same, `--record` for the two; unit
  tests (`tests/engine.rs`' flags, hires and boats, the turn's points; the timeline's record
  boarding, landing and refusal, the dissolve's date window); `check.sh` all gates,
  `h3-map-view`'s coverage at 100 %; the scoped verify.
- **As built at M4 T6** (the reviewer's R3-1, R3-3, R3-4, R3-6, *provisional*): a visit's flag is
  its `ObjectFlagged`'s owner, a player id, drawn in that player's colour by the observation then
  (`Visit::flag`: the first of its command's events, its answers' or its battle's end); a visit
  whose flag is all Part A builds of it (a dwelling's hire declined, not free or of class 20, a
  Shipyard, an abandoned mine, a guarded dwelling) raises it alone (`Told::Flagged`: no box, the
  minimap drawn after the visit), and another player's in sight at its move's end (R1-5). The
  empty boats the record tells after its start (a `GameReveal`'s, a `BoatBuilt`'s) go on the map:
  a walk's own and those told before it at its first step, with its reveal (`Move::boats`); those
  with no walk of the viewer's after them at the next turn table's start (`NextTurn::boats`); a
  computer's built in sight at its move's end (`End::boats`); one on a tile with an empty boat
  replaces it. A `Landed` with a facing past 7 is refused where it is played (`Sea::Unfaced`,
  `Unplayable::Landing`), as a boarding with no boat is.

### 5.16 The other players' turns from a record (M4 T4c)

T4c kept whole by the user at its start (2026-11-20; offered a cut in two or three: the other
players' turns, the viewer's controls, a golden replay).

- **A record's facts of another player's turn** (protocol v77, record format 5; read from the
  engine's records of scripted games): `TurnEnded` of the viewer and `TurnStarted` of the next
  player in one message; then one `GameEvents` message per command of that player (its commands
  are not echoed to the viewer), holding only the events the viewer sees: a hero's step is in it
  when the viewer sees its start or its end tile or a neighbour of either explored (the engine's
  `viewers`, `seen_from ∪ seen_to` with the fringe: the original's `step_seen` 0x480000), its
  other tile none where the viewer does not see it (ADR-0016 point 6); a step seen by neither end
  is not in the record. No `MovementChanged` of another player's hero. Then `TurnEnded` of that
  player and the next one's `TurnStarted` (`DayStarted` between at the round's end).
- **Read** (`engine::played`, *provisional*): each other player's turn from its `TurnStarted` to
  its `TurnEnded`, its heroes' steps in order, a run of one hero's steps a walk
  (`engine::OtherWalk`, a step's `Boarded` or `Landed` its `sea`); a turn with any is a computer's
  turn in sight (`engine::OtherTurn`): a `[[turn]]` table of kind 5 among the viewer's (the
  computer's colour, the sand and the glass at 0, the viewer's panels' kingdom with the walking
  heroes, the first selected). A turn with none seen stays out of the tables: it takes no time
  and draws nothing (§5.1), as before.
- **Played** (the timeline's T1b2 machinery, its facts from the record: `turn::record_heroes`, the
  record's heroes matched with the live part's by the start's tiles; `turn::record_walks`, each
  walk the timeline's `Steps`): each walk's hero chosen when it first steps (lifted, the view
  centred and drawn where the viewer sees it), each step with both tiles a computer's step (seen
  or not by the viewer's explored tiles, at Computer Walk Speed, kind 5 stepped at its start);
  MCL-Q44 (b): a step into sight onto its tile unseen (`Steps::unseen`: no frame, no time), a
  step out of sight left out (the hero left where it was last seen).
- **The sounds** (`ai_hero_step` 0x42FC50 and `hero_move_step` 0x4805E0's step end read again at
  T4c, 0x481216 to 0x48141B): the computer's walk starts no step sound (the path walk's
  0x407D03 is the human's alone), each step's end where the terrain at the view's middle changes
  asks for that terrain's music (`music_track_play` 0x4812F1, over the computer's) and plays its
  step sound (at once at the lifted hero's frame 0, else queued for the frame's wrap), the last
  step stopping it; `hero_select` on a seen hero the terrain's music where it differs (0x4180A0).
  (Corrected at E24 M8, design-m8 §8.53: none of these is heard; the sound manager's +0x84 is 0
  through another player's turn and drops them, so its `AITheme` plays alone.)
  The computer's start asks for one of `AITheme0` to `AITheme2` (`random_between(1, 3)` − 1,
  §5.1): the client takes the tables' `[map.turn] computer` in turn by the turn's place
  (*provisional*, a review item). Whether pass 9 steps the frame during a computer's walk (the
  queued step sound's wrap) is not read: built as the human's.
- **What the record lacks** (each an `MCL-Q<n>`, notes in the engine lanes' inboxes): the
  computer's heroes' points and kind 5's value (MCL-Q43: built (c), the value 1 000 and no points
  left, so the glass rises a frame a step), a seen step's hidden end (MCL-Q44), which heroes take
  a turn without a step in sight (MCL-Q45: built (b)).
- **A computer's pickup in sight** (recorded, `visit_resource_pile` 0x4A4BE0 as the viewer's own,
  §5.3): the walk's last step ends beside the pile (the AI never takes one from the tile above
  it), kind 5 stepped, the pile taken off with its dissolve (eight steps of 65 ms, the pickup's
  sound), the next hero chosen in the dissolve's last millisecond. Built (`Steps::taken`, the
  record's `ObjectRemoved` after a walk; `Loop::ai_take`, `Then::Ai`).
- **The scripted games** (`clients/map/situations/game-ai*.toml`; Blue across a strait or a lake
  from Red, so it cannot reach Red's heroes or town, its land all in Red's sight; seed 1, each
  recorded twice the same, the engine's scripts the original's walks): `game-ai`, Blue's two
  heroes each walking five tiles north and taking a gold pile (160 to 2200); `game-ai-boat`
  (`to-record.toml`), Blue's hero round a lake onto an empty boat (its turn to the boat at 860,
  the hero dissolved off the land to 1380, the step onto it), sailing a tile and landing on an
  island the next day, taking its pile from below the day after.
- **Found:** `game-ai` exact but its listed gaps (`timelines/game-ai-gaps.txt`: MCL-Q43's points
  and glass and the screens the glass changes; recorded, not read: an objects' step at 1180 and
  the second pickup's dissolve's box one row shorter); its 41 frames differ only in the glass (411
  to 780 pixels). `game-ai-boat` not played yet: a computer's boarding and landing in sight (the
  hero's dissolve off the land, then its step onto the boat; the boat put back at the landing)
  are not built for a computer's turn (`MCL-STUB-2`: built at T4c2, §5.18).
- **As built at M4 T6** (the reviewer's R1-1 to R1-8, *provisional*): every player's record
  starts at the game's start, so a viewer not acting there waits (`Played::waits`): the turn
  under way read as another player's (its walks in sight a kind 5 table), the turn's change to
  the first table played at 0 (`NextTurn::first`); a turn under way at the record's end a kind 5
  table even without a walk, played to its last walk, the map then left in its screen
  (`NextTurn::open`). Each command's steps a move of their own (`engine::OtherEnd`,
  `timeline::End`): the hero standing and the view drawn at each move's last step, its pickups
  dissolved there; a move's other results by the record's facts alone (a removal of anything but
  a pile, a campfire, an artifact, a scroll, a chest or a find off at once: a monster beaten; a
  flag raised in its owner's colour; a hero lost drawn nowhere, `Live::left`), a stepless
  command's at the first table after its turn's end (R1-6). A record's walk is the steps the
  engine judged seen (`Steps::seen`: each seen but those into sight, the hero's tile at its
  choice by its first step's start, at a move's end by its last step's end); the start's
  explored tiles decide only a recording's. A step into sight keeps the timeline hero's facing.
  A hero the record's start does not show is left out (MCL-Q53: its owner, type and boat not
  told, SRV-STUB-3), its commands' results a stepless command's. Each day's list is the record's
  (`Played::lists`, `NextTurn::list`: the day's choices and selection by it, the hero's record
  index by its map hero); the record player chooses a hero by its slot in the map's list as it
  stands (`Loop::slot_of`).
- **As built at M4 T6** (*provisional*): the boat a landing of a hero the start does not show
  leaves in sight is one of its commands' results (MCL-Q53 (c)): on the map from the next turn
  table's start (`sea-s2611-d28`'s Red boards it later). Such a hero's boarding still leaves the
  empty boat drawn (`sea-s103-d28`'s and `sea-s2611-d28`'s Blue, `sea-two-boats-s1`'s Red: the
  map has no list of boats taken off yet).

### 5.17 A record played without a recording: the record player, the controls, the golden replays (M4 T4c)

- **The record player** (`h3_map_view::director`, *provisional*): the viewer's commands echoed in
  the record (`engine::Command`) given to the map as its player's input, each once the map has
  waited 400 ms (`Pace`): a walk its hero chosen (`Action::Choose`, the kingdom's list's place,
  `Played::slots`: the panels' order) and 400 ms later its path walked (`Action::Walk`: the path
  to the record's last tile among the map's, its arrows in their order, shown then walked as its
  destination's two clicks); End Turn its hotkey held 60 ms; a box open (a find, a question, End
  Turn's question, the week's message, a level-up) the record's answer when its next command is
  one (an offer's yes Enter, no Escape, a level-up its offer's key, the other choices Enter,
  *provisional*), else Enter; a command of a screen the map has not (a town's, a hero's, an
  army's, a battle's: M5's and T5's) not shown, its events folded. The record is at its end when
  its last command is given and the map waits again with every walk taken (`Loop::walks_left`).
  The input is kept, so the window and the headless play run the same loop on it.
- **The setup** (`paint::for_record`): the map file the record names, the record's start as the
  live part at 0 over the map's own (`Painter::new` without a capture), the view centred on the
  selected hero, never clamped; the original's default speeds, Move Reminder on, Computer Walk
  Speed 3; each hero's walks chained from where its last left it (`record_paths` by
  `Played::walkers`).
- **The commands:** `h3-map-view record <r.jsonl> --record-map <map.h3m>` plays it headless to
  its end, every screen it shows drawn (`--timeline` writes the timeline); `window --record …`
  plays it in the window, the map live past its last input.
- **The controls** (new design, each a review item; `keys::Playback`, the map viewer's own: the
  window's table `h3_ui::keys::Window` is common with the battle window): Ctrl+F2 twice as fast
  (up to 8 times: `h3_ui::clock::Clock::set_rate`, additive), Ctrl+F3 half as fast, Ctrl+F4 on to
  the record's next input; the window's own pause (Ctrl+F5), a frame on (Ctrl+F6) and restart
  (Ctrl+F7) as for a sequence.
- **The golden replays** (`fixtures/replays/adventure/`, each made a player's record by `h3-server
  record`): those on maps with the original's templates play to their end headless (T4c's check:
  `sea-board-s1`, `sea-event-s1` and `sea-landing-guards-s1` on the sea map, `rewards-stone-guard-s1`
  and `rewards-university-s1`, `dwellings-free-s1`, `banks-declined-s1`, `teleporters-gates-s1`,
  `garrisons-passage-s1`, `towns-capture-s1`); a battle skipped to its result (its commands not
  shown, its level-up's dialog after it from the record, the beaten monster still drawn until T5);
  `rewards-stone-guard-s1` in the window under Xvfb, every frame read back exact and every change
  the headless loop's. Not playable: the duel's and the army's maps (`obj.def`, no original
  template: nothing to draw), `economy-shipyard-s1` (a boat a Shipyard builds is not on the map:
  M5's dialog).
- **As built at M4 T6** (the reviewer's R2-2, *provisional*): only a box that takes an answer takes
  the record's (a question, a choice, a level-up, End Turn's question: `Loop::asks`); a find's box
  before its question takes Enter and leaves the answer for it. A choice's answer clicks the
  picture it chose at its middle (`Loop::choice_at`: a chest's gold or experience, the Arena's
  Attack or Defense, a School's first or second skill), the pointer back where it was in that
  millisecond (MCL-Q37), then Enter; a School left Escape. The commands before an answer that the
  map does not show (an army dialog's and its close) are passed over.
- **As built at M4 T6** (the golden records that did not play to their end, *provisional*): a
  walk takes its own path (`Loop::walk_to` looks from the record's next walk's on: an earlier
  walk's to the same tile can start beside the hero too, `economy-windmill-s1`); a walk the record
  takes short of its path ends where the record's does (§5.13); an object taken with nothing else
  built is taken alone (§5.14); a boat a hero the start does not show leaves is on the map from
  the next table (§5.16); a record has no days without a town (§5.3, MCL-STUB-4). All 66 player
  records of the golden replays then play headless to their end (46 before).

### 5.18 A computer's boat in sight from a record (M4 T4c2)

The remainder of T4c (§5.16: `MCL-STUB-2`), one task. Read again: `ai_hero_step` 0x42FC50's call
of `hero_move_step` (0x42FDEA to 0x42FE0E: its second argument the move's last step, its fifth 1),
`hero_move_step`'s step start (`view_shown` set to whether the viewer sees the step, 0x48071F,
`step_seen` 0x480000), its class switch's boarding (0x480D05 to 0x480D84) and landing (0x480949 to
0x480B0C) and its step end at a move's last step (0x481191 to 0x481264); `hero_boards_boat`
0x4A1010 for a player not human here (0x4A10C7); `hero_lands_from_boat` 0x49E670 (no test of the
player); `hero_loss_effect` 0x4ACBB0; `view_show_step` 0x40F270 and `adventure_hero_stop`'s step
(0x4177D3). Recorded (`game-ai-boat`, seed 1, twice the same: 211 timeline lines, 64 screens).

- **The same code as a human's:** a computer's step runs `hero_move_step` with the viewer's
  sight as `view_shown`, so its boarding and landing in sight are §5.7's (the class switch has no
  test of the player); one out of sight draws and dissolves nothing (`hero_loss_effect` and the
  landing's draw test `view_shown`).
- **The boarding** (`game-ai-boat` day 1, Blue's hero from (19, 9) onto the boat on (18, 10)): at
  the step's start (860) kind 5 stepped, the hero turned the step's way and standing (group 3, its
  facing 5), no longer lifted and off its tile; `killfade.82M` and the dissolve of the view's
  middle (as last shown: the walk's last frame) into the view without the hero, steps at 925 to
  1315; at 1380 the animation's first frame (the view centred on the boat's tile, the walking
  group, frame 0 throughout: nothing lifted), 1430 the second. `hero_boards_boat` for a player
  not human (0x4A10C7) skips the boat's lifted picture and the view's draw: the boat off its tile,
  the hero in it in its owner's colour, the points 0, the hero list's slot −1 (the viewer's: none
  selected in a computer's turn), and nothing draws the hero until `adventure_hero_stop` puts it
  back (here the turn's end at 1480, the next day's whole redraw showing it in its boat).
- **The landing** (day 2, from the boat on (18, 11) onto (19, 12)): at the step's start (2160)
  the boat put back facing the step's way, the view drawn and shown at once with the empty boat,
  the animation's frames at 2160 and 2210 with nothing lifted; at the step's end (2260, the move's
  last step: the fifth argument 1) the view drawn and the objects stepped when due (`objects 6`);
  then `hero_lands_from_boat`: out of the boat, points 0, the hero lifted and standing (group 3),
  `killfade.82M` and the dissolve in (2325 to 2715); the turn's end at 2780.
- **The objects' steps in a computer's turn** (read where said; `view_show_step` 0x40F270 and
  `adventure_hero_stop`'s 0x4177D3: a step when the deadline has passed and the manager's +0x104
  is clear, the deadline on by the larger of the step and the lateness): the move's last step's
  end draws the view and steps (0x481237 to 0x481264, read), but a walk that ends taking an object
  from beside has the object's node last, which takes no step (`game-ai` at 660: none); the pile's
  own redraw holds them (+0x104 set, `visit_resource_pile` 0x4A4CCB); the hero before put back as
  the next is chosen steps them (`adventure_hero_stop`, *provisional*: `game-ai`'s 1180, the
  first hero's after its pickup, which T4c listed as recorded, not read); the turn's end steps
  them once (`adventure_hero_stop` again): two at 1480 (the last step's and the turn's end's),
  the next at 1660, and at 2780 one, the next at 2960, although the rule leaves the deadline at
  the clock there (recorded, not read: built as the deadline at least a step on from the clock
  after the turn's end's step, *provisional*, a review item; `ai-walk`'s two at 1660 and the next
  at 1840, `game-ai`'s one at 2200 and the next at 2380 hold under it).
- **Day 3** (the hero on (19, 12) takes the pile on (19, 11) from below): the hero chosen (the
  view centred, standing, turned up), the pile's dissolve 4460 to 4915, the turn's end at 4980.
  The viewer's record holds only `ObjectRemoved` in that command: no step and no hero (MCL-Q46).
- **Built** (*provisional* unless said): `Steps::sea` (a step's `Boarded` or `Landed` by its place,
  `turn::record_walks`; one out of sight's left out with it); `Loop::computer_step` with the sea:
  the boarding's start (`board_start`) and `lose` with `Then::AiBoard`, whose end runs the step's
  animation (`ai_animate`) and the turn on; the landing's start (`land_start`); at the step's end
  `ai_board` (the boat sailed, the hero not lifted nor drawn) or `ai_land` (the hero lifted,
  `lose` with `Then::Ai`); out of sight `sea_unseen` (each visit at once); a hero not lifted at a
  step (one after its boarding in its walk, the Admiral's Hat's: not recorded) lifted and drawn
  without a human's path; the hero shown on its tile again at the next hero's turn and the turn's
  end; the objects' steps above (`Loop::last_drawn` at a move's last step not before a pickup,
  `ai_hero`'s step for the hero before, the turn's end's single step in place of T1b2's catch-up
  of every step missed; `Then::AiLanded` the landing's dissolve's end). `Loop::step` removed (a
  computer's step only). MCL-Q46 (c):
  `engine::played` keeps an object removed in a command without a step (`Played::taken`, by the
  next turn table), the binary gives it to that turn (`NextTurn::taken`), and the timeline takes
  it off as the turn starts (`Loop::take_off`, also `ai_take`'s out of sight).
- **Checked:** `game-ai-boat` moved into `sequences.toml` (`to-record.toml` removed): the record's
  74 gaps as listed (`timelines/game-ai-boat-gaps.txt`: MCL-Q43's points and glass to 2260,
  MCL-Q46's day 3 from 4460 and the objects' steps after it 520 ms early), the frames' differences
  the glass's alone to 1430, none on day 2, day 3's from 4460 (`game-ai-boat-frames.txt`);
  `game-ai` recorded again (the original's as before) and its listed gaps fewer (46 from 61: the
  objects' step at 1180 and the second pickup's dissolve's box now the original's; its frames'
  differences the glass's alone, 30 of 41); the other sequences and the situations as recorded
  (`drawn`).

### 5.19 A battle handed over and back: the reading and the recordings (M4 T5a)

The user's cut at T5's start (2026-11-21): the reading and the recordings first (T5a), the viewer
second (T5b, cut again at its start if it grows). The client lane's library entry is complete (E17
M7 T3a to T3c: `h3-battle-client`'s `window::Hosted`, `game_seat::GameSeat`, `audio::HostSound`;
E17 design §13.2 to §13.6) and `h3-game` sets the battle's background and colours (GAM-BAT-011).
Read: `adventure_battle` 0x4AD470 after its battle (0x4AE2BD to 0x4AE99E), `manager_run` 0x4B0C70
whole, `battle_start` 0x462A20's two fades, the battle manager's exit `battle_manager_exit`
0x463260 (to 0x46335C), the adventure manager's exit `adventure_manager_exit` 0x4077E0 (to
0x407828), `battle_aftermath` 0x4AC930 whole, `monster_fight` 0x4A6C60's removal,
`adventure_mouse_again` 0x419570, `window_menu_set` 0x4F8180 and `computer_turn_music` 0x4C6F80
whole; `hero_select`'s music (0x418104 to 0x41812D) again. Recorded: three sequences in
`clients/map/to-record.toml` (the situations `seq-battle-*`), each twice the same, through the
harness's new battle step (below).

- **Into the battle** (a shown battle: Quick Combat off): the visit's last draw stands (a
  monster's drawn attacking from `avwattak.def`, §5.4); `adventure_battle` runs the battle manager
  over the map (`manager_run`: the adventure manager's +0x34 = 2; its exit stops the effects and
  lets the terrain track play on, `music_track_play(-1)` asking for nothing); `battle_start`
  plays `battle%02d.wav`, fades the map out (E27 design §10's fade: the shifts 0, 1 and 2 of each
  channel 50 ms apart, then black; the mouse hidden), builds and draws the battle, sets its cursor
  (6) and fades it in (E27 §32.2's three steps from the black), then waits for the sample and
  starts the combat music (E17's). Recorded (`battle-won`: Up at 100): the step's draw at 100, the
  fade's frames at 150 and 200, the black with the battle's cursor at 250, 300, the battle whole
  at 350; `battle-mine` the same from the question's Enter released at 1060 (the box's area put
  back with the fade's first shift) to the battle at 1310.
- **Back** (the result window's OK by Enter, `battle_result_dialog`'s command 0x200/0xD): the
  battle manager's exit fades the battle out with its result window (the same fade, from the
  release), stops the effects and clears the palette's battle mode; `manager_run` puts the map
  back: its +0x34 = 1, the whole screen drawn (`adventure_full_update`), the mouse-over done again
  where the mouse stands (`adventure_mouse_again`), the status window's kind 0 asked, then the
  fade in. Recorded: from the release at 560, the black with the map's cursor and the fade in's
  first step at 710, 760, the map whole at 810 (`battle-mine`: 1560 to 1810; the battle's fade
  out itself lies in the battle's span, below).
- **Then `adventure_battle`'s rest, in order:** the winner's level-ups (§5.5's dialogs; none
  here); a human attacker's win that raised creatures (Necromancy: battle manager +0x13D4C the
  count, +0x13D50 the creature) `pickup%02d.82M` (random_between(1, 7)) and an OK box of GENRLTXT
  147 (one: the creature's singular name) or 146 (the count, the plural), the creature's picture
  (type 21); the loser hero leaves (the first flag, set by every caller read): an attacking hero
  beaten or retreated (winner 1) and a defending hero beaten (0) through `hero_loss_effect` 0
  (§5.7: `killfade.82M`, the view's middle 224 × 224 dissolved in 8 steps of 65 ms), a town's
  garrison hero (not on the map) through −1 (no sound), a draw (−1) through `battle_aftermath`
  (the same, the hero's leaving first); in a computer's turn its AI theme (`computer_turn_music`)
  and the covered view's redraw; `mobilize_hero(0, 0, 1)` (the selected hero's view centred and
  shown at once; with none the player's next hero or town); the mouse shown. The terrain track is
  asked for only where `hero_select` finds the terrain changed (+0x58), so after a battle on the
  hero's own terrain none (MCL-Q47; not heard: the harness logs samples, not the music).
- **The caller's rest:** a wandering monster beaten (`monster_fight`): its treasure's boxes
  (`monster_treasure`, §5.3) and the victory test while it still stands, then, none left, taken
  off: the palette's cycle and the objects' steps held, the view drawn and shown,
  `remove_map_object`, `killfade.82M`, the view's middle dissolved into the view without it (the
  same 8 steps of 65 ms), both put back; `visit_object`'s case then clears the attack's picture
  (+0x218, +0x21C, §5.4). A guarded mine (`visit_mine`): ADVEVENT 85's box (the guards beaten),
  then §5.6's MINEEVNT box and the flag.
- **Recorded** (hero speed 4, seed 7, each twice the same; Red's hero on (5, 5) with five Archers
  steps up onto (5, 4); the 15 Peasants, savage and never fleeing, fight at once (the power's
  ratio about 3, §5.4) and are shot before they reach the Archers, so the outcome is the same
  however long the battle runs):
  - `battle-won`: the switch above, the battle at 350 (`battle 0`, no Archer lost), its Enter at
    500 and 560, the map whole at 810, the Peasants dissolved from 810 to 1330 (the boxes 270 to
    320 × 222 to 264, where their sprite stood; at 1330 the mouse shown again), the objects' step
    at 1510.
  - `battle-mine`: ADVEVENT 84's question at 100, Enter at 1000 and 1060, the battle at 1310, its
    Enter at 1500 and 1560, the map whole at 1810 with ADVEVENT 85's box drawn in the same
    millisecond, Enter at 2300 and 2360 and MINEEVNT's box, Enter at 2900 and 2960 and the flag at
    the next redraw.
  - `battle-retreat`: the battle at 350 (`battle 1`, the attacker retreated), its Enter at 500 and
    560, the map whole at 810 with no hero selected, the hero dissolved off from 810 to 1330, then
    the town selected and the view moved to it at 1330.
- **Not read or not recorded:** a battle whose attacker is not a local human (0x4AE194: the hot
  seat's covered view with GENRLTXT 49, 50 or 430 through `covered_view_new_week`, not read; M5's),
  Quick Combat (no switch), a defending human's battle, a siege, the level-ups after a battle and
  Necromancy's box (not recorded: the battle runs on real time in the harness, so draws after it
  could differ run to run), the music back on the map (MCL-Q47).
- **The harness's battle step** (`clients/capture/h3map.py`, common, additive; README "A battle in
  a sequence"): a sequence's `battle` is `h3adv.fight`'s plan, or a list of them in order. Where
  the battle's screen first shows whole (`h3adv.in_battle`), after that millisecond's own reads,
  the battle is played with the clock running (`fight(…, close=False)`: auto combat, the
  attacker's retreat), the pointer put back where the sequence held it (the map's mouse-over is
  redone there) and the clock frozen at the result window; the sequence's time goes on as if the
  battle took none (its next millisecond the result window's), the palette's pending step written
  back as far ahead as it stood (palette_tick_time 0x6989B4 serves the map and the battle and is
  never caught up: its phase would follow the battle's length). From there until the map is the
  active manager again (the adventure manager's +0x34, `structs.toml`) no screen is kept, no
  timeline line written and no box read: the result window's clip, the battle's palette steps and
  its fade out follow its real-time run. The line `<ms> battle <winner>` at the battle's screen and
  a `[[battle]]` table in the live part (`at`, `winner`, the side that `retreated` or
  `surrendered`, the stacks at its `start` and `end`); a sound run's samples during the battle
  left out. The objects' redraw deadline is left as the battle left it (past at the return, as in
  the original's every battle).
- **For T5b:** the record's battles (`GameRecord::battles()`: `opened` where the map hands over,
  `ended` where it comes back); who draws the switch's fades (the map's out, the battle's in and
  out, the map's in), the host or the element, is T5b's to settle with the battle's first frame
  (the battle client's comparisons start at the battle shown whole); the dissolves are §5.7's.
### 5.20 A record's battles in the window (M4 T5b1)

T5b cut in two by the user at its start (2026-11-21): the window's hosting first (T5b1), the switch
and the result as the original's, compared, second (T5b2). The crate structure (the user, the same
day): `h3-map-view`'s package depends on the client lane's `h3-battle-client` (and on `h3-view`),
its binary only (`tests/purity.rs`' binary-only list); rejected: a new binary crate over both
libraries with the window's and the sound's adapters moved into it. So the map viewer's binary is
the game's top host: `h3-battle-client` cannot depend back (M5's shell an element of it too).
Not a reading: the hand-over's place is the record's, its look a plain cut.

- **Where the map hands a battle over** (*provisional*): a record's battle begun by one of the
  viewer's walks (`engine::played`: the walk's `GameEvents` hold `BattleStarted`, `Move::battle`
  its message's number) at the walk's end (`Loop::finish`, `Loop::battles`, `Replay::battles`);
  one begun by an answer (a guards' question accepted: a dwelling's, a mine's, Pandora's Box's)
  where the answer's box closes, its key's release, or where the record player passes the answer
  over with no box open (`Command::Battle` after the answer, `director::Directed::battles`). A
  battle begun otherwise (another player's attack on the viewer, a defending battle) is not
  handed over (`MCL-STUB-3`; §5.19's "not read"). The battle is the first of
  `GameRecord::battles()` whose snapshot follows that message (`InGame::opened`).
- **The window** (`window --record`, the binary's `battles`): before the map's frame at the
  hand-over's millisecond, the battle's element (`window::Hosted`, E17 design §13.2) runs its
  passes in the map's window to its closed result window: `Ground::load_battle` (watched, no side
  played; the record's packs folder and the installation), the battle window's keys (the keys
  file's `[battle]` table over the defaults), the combat options' settings (a first run's, or
  `settings.toml` here), the battle's frames presented whole as they fall due, its cursor drawn
  or the hardware's as the map's; an unattended run presses its result's OK. Then the map's clock
  goes on from the hand-over's millisecond, as if the battle took none (the harness's battle
  step's way, §5.19), the cursor and the whole frame set again. Esc over the battle quits the
  window; a restart hands the battles over again.
- **The sound on the host's** (`audio::Player` on `h3_battle_client::audio::HostSound`, E17 design
  §13.6): the device and the music the battle client's, the map's step, ambient and once-played
  streams on its device, its tracks decoded on threads and added to it; lent to the battle with
  the map's effects stopped (`adventure_manager_exit` 0x4077E0: the track plays on into the
  battle) and handed back with the battle's streams removed. No track is asked for at the return
  (MCL-Q47 (a)): the result's tune plays out and the map is silent until its timeline asks for one.
- **The map after the battle** is the record's as the timeline folds it: the beaten monster still
  drawn, the loser hero still there, a guarded mine's boxes and flag as before (T5b2's, §5.19).
- **Checked:** `h3-map-view record` names the battles each record hands over; of the golden
  replays with battles (`fixtures/replays/adventure/`, `h3-server record`), every battle of the
  attacking player's records (`rewards-stone-guard-s1`, `rewards-event-guard-s1`,
  `rewards-guarded-box-s1`, `dwellings-guards-s1` (two), `economy-guards-s1` (Blue's),
  `sea-deck-monster-s1`, `sea-landing-guards-s1`, `teleporters-exit-battle-s1`,
  `teleporters-guard-s1`, `teleporters-whirlpool-battle-s1`), none of a defender's (the two
  teleporters' Blue: `MCL-STUB-3`); `window --record … --check` under Xvfb with SDL's `disk` audio
  for `rewards-stone-guard-s1` (60 s: the battle's 60 frames, then 286 of 286 map frames read back
  exact, 285 of 285 changes the headless loop's) and `dwellings-guards-s1` (90 s: both battles,
  393 of 393 exact, 392 of 392).
- *Provisional*: the names; the plain cut; the battle's keys and settings as `h3-view window`'s;
  its fidgets' seed 0; the map's clock as if the battle took none.

### 5.21 The switch and the result as the original's (M4 T5b2)

Kept whole by the user at its start (2026-11-21). The switch and the result §5.19 read, built from
a record's facts and compared with T5a's three sequences, recorded again.

- **The sequences** (`sequences.toml`, the "battles handed over" block): T5a's three as scripted
  games (`script`: the engine's game of the same visit, the attacker's shots or retreat, the
  guards' `defend`; `battle` the harness's plan, the viewer only accepts it,
  `sequence::BattlePlan`). Their situations as the other scripted games' (the new game's explored
  tiles, the gold bonus, the resources written and shown by a second hero's selection: the
  original's random bonus had given the hero a wider explored circle); `battle-mine` an abandoned
  mine (the engine guards no other neutral mine) whose 100 Troglodytes are the engine's draw under
  `engine_seed = 5` written for the original (173, under seed 1, reached a level-up, whose dialog
  held the map). Each recorded twice the same; the battle's starting stacks equal the engine's.
- **The record's side** (`engine::played`, `engine::visits`): a visit's battle
  (`Visit::battle`: the `GameEvents` whose `BattleStarted` began it, the events from its
  `BattleEnded` on in the batch that ends it). A wandering monster's (class 54) is
  `Told::Fight` (its winner: 0 the attacker, 1 the defender or a retreated or surrendered
  attacker, −1 a draw; `ObjectRemoved` takes it, `HeroRemoved` the hero; the experience); a
  mine's (53) after its question accepted `Told::Guarded` (the flag's colour from its
  `ObjectFlagged`; the resource its subclass, MCL-Q48). The binary builds a `Fight` find (visited
  from beside, its attack frame twice the creature) or the mine's question (Part A's `Ask::Mine`)
  whose OK's `Answer` carries the `Fight` and, past ADVEVENT 85's box (`map.find.mine-guards`) and
  MINEEVNT's, the flag.
- **The switch** (`Loop::switch_out`, `switch_step`; `Draw::switch`, `Switch`): at the hand-over
  (a fight's attack drawn; an answer's box closed, the objects stepped once) the busy cursor and
  the screen as it showed, then the map's shifts 1, 2 at 50 and 100 ms; at 150 the combat cursor
  (`crcombat.def` frame 6, the layout's) and the battle's first frame at shift 2, 1 at 200, whole
  at 250 (the timeline's `battle <winner>`, the battle handed over then: `Loop::battles`); the
  palettes do not cycle from that black until the map is back. The result's OK (Enter's release;
  on a record the record player's `Action::BattleClosed`, since M4 T6) starts the battle's fade
  out (`Switch::ended`: its last frame, not kept by a sequence's run, as the harness keeps none),
  at 150 the map back (drawn, the adventure cursor, the next cycle 20 ms on, *provisional*) at
  shift 2, 1 at 200, the map whole at 250. The painter fades with the shell's `faded`
  (`screen_fade_out`'s shifts); the battle's first frame is its element's at its start
  (`battles::first_frame`: unattended, no sound, a stopped clock), its last the hosted battle's.
- **The result** (`Loop::after_battle`): the hero's path made again (none: move hero disabled);
  a monster beaten taken off the map with `killfade.82M` (the dissolve holding the cycling, the
  experience at its end); a retreated hero (`AfterBattle::Lost`) shown with its objects stepped,
  deselected, its slot out of the lists at once, drawn nowhere from its dissolve (`Draw::left`;
  `killfade.82M`, the palettes cycling on), then the first hero, else the first town, chosen; a
  mine's answer's boxes after the battle, its flag past the last.
- **Compared** (`timelines/battle-*-frames.txt`, the original's frames under Wine): every
  timeline as recorded; the frames exact but the known differences (the epic's review list):
  the morale icon (MCL-Q36), the battle's fade in (its obstacles the engine's: MCL-Q49), the
  hero's pose at the attack, the panel's buttons after a retreat (both fixed at M5 T1a: §5.22),
  MINEEVNT's resource (MCL-Q48).
- **As built at M4 T6** (the review's R5, R3-2): a record's walk whose path ends on an object
  that blocks its tile (a monster, a pile, an artifact) visits it from beside at that last node
  (`Loop::last_node`: its arrow zeroed, then `visit_beside`; no step, *provisional*, as §5.18's
  computer's walk), so a record's monster fight takes the switch (it walked onto the monster's
  tile, a plain cut); the record player waits through a switch (`Loop::idle`) and closes the
  battle in the millisecond it shows whole (`Loop::battle_whole_at`, `Action::BattleClosed`: the
  battle takes none of the map's time, that millisecond's change its fade out's first, the
  window's frame of it made again after the battle; the window gives no close of its own), lists
  an answer's battle the switch hands over once (`Directed::battles` the plain cuts' only), and
  moves each later hero's place up after a hero a battle took off the map (`Loop::slots_left`);
  a battle's commands (the viewer's, the system's for it) are none of `Played::commands` (no
  400 ms each; *provisional*, the closure's choice: a review item). The result follows the record's outcome: a mine's guards' boxes
  and flag only after the hero's win, a loss or retreat the hero gone as a retreat's
  (`AfterBattle::of_guards`; the original's boxes then: MCL-Q51), a draw that takes both the
  hero's dissolve, then the monster's (`AfterBattle::Both`). The window reads the combat options
  again before each battle and tells a failed write, gives the map the mouse where the battle
  left it and the focus as it stands, runs the device for a battle reached while paused, and
  under `--check` fails unless every battle that came due closed.

### 5.22 The hero on its tile through a battle; the panel after a retreat (M5 T1a)

M4's two unexplained frame differences of the battle sequences (§5.21's "the hero's pose at the
attack", "the panel's buttons after a retreat"), read and recorded again (M5 T1 cut in three by
the user at its start: T1a these, T1b MCL-Q51, T1c MCL-Q52). Read: `adventure_hero_stop`
0x417680 whole, its calls at a battle's start (`monster_battle` 0x4AC593, `adventure_battle`
0x4AD54E, both with 0, 1), `visit_from_neighbour` 0x480240 whole, `view_moving_hero_step`
0x47FC80's conditions, `manager_run`'s return and `adventure_battle` after it (0x4AE2F3 to
0x4AE30F, the retreated hero's draw and leave 0x4AE6BB to 0x4AE6FD, its end's `mobilize_hero`
0x4AD62E). Recorded: `battle-won`, `battle-retreat`, `battle-mine` again, each as recorded.

- **Not a pose.** The "moving pose" was the hero drawn **on its tile**: no lifted hero's pass 9,
  whose 50/50 blend (`def_draw_group_blend`) drops each channel's low bit, so the original's
  hero showed a unit brighter over its whole picture (the frames' differences, checked against
  the viewer with the hero on its tile: the same picture). `adventure_hero_stop` with 0, 1, at
  every battle's start: a hero lifted off its tile (+0x20C) put back (`hero_walk_end`: its
  standing group, frame 0; `hero_show`; its facing from +0x1F4; +0x1EC 0), the view drawn
  (`adventure_view_draw`) and (0, 8) to (608, 552) shown at once, then the objects stepped when
  due (0x4177D3: the draw before the step, so `battle-mine`'s 1060 shows the step before it,
  the hero's flag at frame 0, memory's step 1). A hero not lifted: nothing (the viewer's
  battles all come from a visit from beside, which lifts it first, so `Loop::battle_stop` does
  not test it).
- **The map's return** (`manager_run`): the whole screen drawn with the hero still on its tile,
  the mouse hidden through the fade in (the screen's fade hides it; `adventure_battle` shows it
  after `manager_run` returns, 0x4AE30F: at 710 and 760 the original has no pointer, M4's
  viewer drew the arrow). At the fade in's end the hero shows lifted again in every recording
  (*provisional*: `monster_battle`'s `mobilize_hero` after the battle, 0x4AC917, and
  `adventure_battle`'s at its end, 0x4AD62E, lift it after a won battle; a retreated hero shows
  lifted in `adventure_battle`'s draw before it leaves, 0x4AE6BB, by a lift not read).
- **The panel after a retreat:** `hero_leave_game` 0x4D9EC0 takes the hero's slot out of the
  list (redrawn) but not sleep's and cast a spell's states, so both stay drawn enabled from 810
  until the next choice (the town at 1330) disables them (`Buttons::left`, set where the hero
  leaves, cleared at `Loop::left_map`'s choice).
- **Compared:** every timeline as recorded; the three frame lists left with M4's known
  differences only: the morale icon (MCL-Q36: 157 pixels, 151 and 124 under the fades' shifts
  1 and 2), the battle's fade in (MCL-Q49), MINEEVNT's resource (MCL-Q48); `battle-retreat`'s
  dissolve exact (810 to 1265).

### 5.23 A mine's guards' battle not won (M5 T1b, MCL-Q51)

MCL-Q51's (b), then (a) (the user at M5 T0): the battle recorded, then read for what a recording
cannot settle (a draw). Read: `visit_mine` 0x4A39A0 whole again, `monster_battle` 0x4AC580's end
(0x4AC8FA to 0x4AC924), `adventure_battle` from `manager_run`'s return to its outcomes (0x4AE2F3
to 0x4AE898: the beaten attacker's 0x4AE6AC to 0x4AE716, the draw's 0x4AE860), `battle_aftermath`
0x4AC930 and `hero_loss_effect` 0x4ACBB0 whole. Recorded: `battle-mine-retreat` (`battle-mine`'s
situation, `battle = "retreat"`), twice the same.

- **The visit after the battle.** A neutral mine's one stack fights through `monster_battle`,
  which writes the guards' count left of their own type back (`army_count_of_type`), selects the
  player's hero again (`mobilize_hero(0, 0, 1)`, 0x4AC917, after every outcome) and gives back
  `adventure_battle`'s winner unchanged. `visit_mine` then ends at once unless the hero won
  (0x4A3AE5): the count written into slot 0 (0x4A3AEB), no box, no `hero_hide`, no MINEEVNT, no
  flag. Any other guards (`adventure_battle` at 0x4A3B52, an owned mine's or several stacks) end
  the same at a winner not 0 (0x4A3B59); won, they skip ADVEVENT 85 (the box only after
  `monster_battle`'s win, 0x4A3B2B) and flag after MINEEVNT. So a loss, a retreat (both winner 1)
  and a draw (−1) show the same: the hero's leaving, nothing of the mine.
- **The hero's leaving.** Winner 1 with an attacking hero (0x4AE6AC): the view drawn and shown
  (`view_draw_here`, `view_show_step`), `hero_leave_game` (1, 0), `hero_loss_effect` (0:
  `killfade.82M`, the mouse hidden, the 224 × 224 rectangle at (192, 160) saved, the view drawn
  without the hero, `screen_dissolve` 65, the mouse shown), `minimap_redraw`, `hero_list_update`,
  the defeat test. A draw (0x4AE868): `battle_aftermath` (the hero, 0) runs the same calls with the
  same arguments, one for one, then the defender's (a town's garrison hero with −1, another hero
  with 0, none for monsters or guards: it returns at once). The code before the outcomes is common
  to all three, so a draw's hero shows as the retreat's recorded one: lifted, then dissolved.
- **Recorded** (`timelines/battle-mine-retreat*`): the question's Enter at 1000, the switch from
  1060, the battle at 1310 (winner 1, the result's Enter at 1500), the map back at 1710, its fade
  in's end at 1810 the hero gone and its dissolve to 2265, the second hero chosen at 2330; the
  mine unflagged. The viewer's timeline from the engine's record as recorded (no gap); the frames
  M4's known differences until 1760 (MCL-Q36's 157 pixels, MCL-Q49's battle fade in), exact from
  1810.
- **Built:** as M4 T6 had it (`AfterBattle::of_guards`: no box, no flag, the hero gone as a
  retreat's), now read and recorded; the binary's `MCL-Q51` stub marker removed. The draw's hero
  in `AfterBattle::Both` (a wandering monster's) is the same reading; the monster's part after
  it stays *provisional*.
- **Not the viewer's:** after a draw the original writes a count of 0 back into slot 0 and keeps
  its creature, and `army_has_creatures` 0x4496A0 reads only the types, so the next visitor is
  asked ADVEVENT 84 again; the engine's `end_mine_battle` leaves no guards then (ADV-MIN-002: the
  next visit flags it). Noted in the adventure lane's inbox.

### 5.24 The ambient loops after a battle (M5 T1c, MCL-Q52)

MCL-Q52's (a) (the user at M5 T0): the map's return and the lift after it read for the ambient
slots, then built. Read: `manager_run` 0x4B0C70's return (again), `adventure_battle`'s end
(0x4AE89D to 0x4AE92B), `hero_select` 0x4180A0 to 0x41815B, `ambient_sounds_at`'s callers, the
manager's six-second restart (0x4088F9 to 0x408996). Recorded: `battle-mine` as a sound run (a
scratch sequence of its own, `sound = true`).

- **The hand-over** ends every effect sample (`effects_stop_all`, the adventure manager's exit
  0x4077E0 as §5.19 took it; the battle manager's exit too) but leaves the manager's four slots
  (+0x228) as they stand: nothing at the map's return clears them (`manager_run` draws the screen,
  `adventure_mouse_again`, the status window's kind and the fade in; none of `ambient_sounds_at`'s
  eleven callers is on that path).
- **The lift restarts them.** `adventure_battle`'s end calls `mobilize_hero(0, 0, 1)` after every
  outcome of a shown battle (0x4AE8F3; 0x4AD62E is the battle without a human's, §5.22 corrected),
  so `hero_select` runs with c set: `ambient_sounds_at` with the stop flag (0x4180FF: each slot
  with a sound stopped and emptied, then the scan, the found sounds started anew at their
  distances' volumes) and the terrain's music only where the hero's terrain differs from +0x58
  (0x418115, with c: none after a battle on one terrain, MCL-Q47 (a)). `monster_battle`'s own
  `mobilize_hero` (0x4AC917) then finds the hero lifted and does nothing. A hero that left
  (beaten, retreated, a draw) is no longer selected: `mobilize_hero` chooses the player's next
  hero or town, whose selection scans around it. The six-second restart (music and ambient sounds)
  belongs to the turn's start screen (0x699544 set by `turn_start_screen` only).
- **Recorded** (the sound run, `<ms> <channel> <length> <loops>`): the mine's loop starts at 100
  on channel 0 (looping until ended), the battle's start sound at 1060, a click at 1500 on
  channel 0 (the loop ended at the hand-over, its handle free), the loop again at 1810 on channel
  0, the fade in's end, as read.
- **Built** (`Loop::after_battle`): with the hero lifted again at the fade in's end (T1a), the
  model's `Sound::select` (every slot stopped, then found again; the music only on another
  terrain) when the hero stays on the map (`AfterBattle::Boxes`, `Taken`, `Stays`); a hero that
  leaves restarts nothing there, the next choice's lift does. So the window, which ended the
  loops when it lent its sound to the battle, plays them again (checked in the window under Xvfb,
  `--cues`: `battle-mine`'s record restarts its loop at the fade in's end). *Provisional:* a
  won battle's level-up dialogs come before `mobilize_hero` in the original (`hero_level_up`
  0x4AE324), so with one the restart waits for their close; the viewer restarts with the lift.
- **Not built:** a plain cut's battle (a record's walk's battle, an answer's the record player
  passes over: a dwelling's guards, Pandora's Box; §5.20) has no lift in the viewer, so its loops
  stay silent until found again (`dwellings-guards-s1` in the window: from its won battle to the
  next day's start); M5 T6, which plays the battles, takes it up.

### 5.25 The hot seat's session in the window (M5 T3b)

T3 cut in two at its start (T3a the session hosted headless: the log's "M5 T3a"); T3b kept whole
by the user at its start, the same human's next day played in place (the user's choice over a
fresh start). No reading: the hand-over's covered view and its box are T5's, so a human's view follows
another's plainly.

- **A view is a record since it was left** (`h3_map_client::play::played`): play shows each
  human's view in turn, one window call each (`window::Source::Session`), the window and the
  sound lent again each time. At a seat's first turn its view is set up from its whole record so
  far, as the record player sets one up (a seat not acting at the game's start waits: its first
  turn's start played at the loop's start, E24 M4 T6's R1-1); when the turn passes from it the
  host keeps where it was left (`hot_seat::Left`: the seat's last message's number, its folded
  view, its heroes' facings as its window last drew them), and at its next turn the view is set
  up from its record since then (`HotSeat::since`: a snapshot of the left view numbered as that
  message, then the record's later messages), so its turn's start plays at the loop's start as
  for a record whose viewer waits.
- **The live start** (`h3_map_view::engine::live`, `Loaded::live`): a record's file cut by its
  bound stays refused (`Refused::Cut`); the host's record since begins at a later snapshot, and
  the new game's rules it would misread are each the view's or the host's: the kingdom's heroes
  in the view's hero list's order (GAM-HER-003, `hero_list`; at a new game the types' order, so
  every record's start is as before; since T3b a hire is listed at the end, as the original
  appends it, where the types' order put it among them), the week's and the month's numbers by
  the start's day (MCL-Q40 (b)'s names), each hero's facing the host's (else right: MCL-Q58).
- **End Turn asks the host** (`Loop::turns_asked`, `Replay::turns_asked`): live, End Turn's
  change (after Move Reminder's question and the scenario's test) with no next turn known marks
  its millisecond and changes nothing. The window plays the session's End Turn (the clock read
  first: a turn whose time ran out is not ended twice). The viewer's turn again (one human against
  computers, `MCL-STUB-5`): its record since is read again, its new turns' starts laid out as a
  record's (`paint::live_turns`: the painter's live part's turns set to the record's) and given
  to the loop (`Replay::add_turns`: known from 0 on, the loop run again from the latest change
  kept before the millisecond), so the next day plays in the same view, the week's message and
  the date's window as the record player shows them. Another human's turn: the view left, the
  next one set up.
- **The clock** (`window::Session::tick`): the session's `elapse` at each loop of the window
  whose deadline is due (the view's first loop too: its first reading counts nothing), the
  window's ticks the host's milliseconds; a turn whose time ran out (the session's system End
  Turn) leaves the view as End Turn does, also when the viewer's next turn runs (since M5 T8,
  §5.40: the view set up again from where it was left). The setup's own time counts (about a
  second a view).
- **Checked:** under Xvfb (`play --check`, End Turn and Move Reminder's OK pressed by `xdotool`,
  each key held 0.3 s: a press and release in one millisecond never draws the button pressed, so
  its release gives no command, as the original's): Good to Go's two humans through five views
  (Red, Blue, Red's day 2, Blue's, Red's day 3), Knee Deep in the Dead's one human through three
  next days in place, Good to Go with one-minute turns (each turn's time run out, the view passed
  on); every view's frames read back exact, as afresh and as the headless loop's (its added turns
  in its start); each seat's record played to its end by `h3-map-view record`.
- *Provisional:* the unattended run's seconds count for the whole of play; a view's music and
  loops start again at each view (the next view's cues at 0); the record since read again at each
  End Turn in place (its length grows with the turn); the facings kept per seat (MCL-Q58).

### 5.26 The walks through the engine (M5 T4a)

T4 cut in three by the user at its start (2026-11-26): T4a the walks through the engine (this), T4b
every box M4 shows answered by the player as the command with the client's own seeded random
picks, T4c the screens of M6 and M7 as a notice (the stub planned for T4), the facts audit and
T4's acceptance game. No reading: the original's walk and its keys are M2's and M3's (§3.5,
§3.10, §4.15), the engine's rules the engine's.

- **The host's questions** (`h3_map_view::reach`, *provisional*): live in play
  (`Start::host`, set by the window for a session's view) the loop asks the hot seat's host two
  things, each as End Turn asks its turns (§5.25: the action marks its millisecond and changes
  nothing; given, the loop runs again from the latest change kept before it, so a headless play
  of the start with every answer in it is the same):
  - **the selected hero's reach where it stands** (`Loop::reach_asked`, `Stand`: its place among
    the map's heroes, the engine's walks and the turns' starts taken so far; since T4b the
    answers, since T8 the battles given, §5.40), at a click on the
    view and the mouse over it; the window answers with the session's `GameQuery::Moves` as a
    `Reach`: each reachable tile's path as a click shows it (`timeline::arrows`, every arrow green)
    and the points the path costs (the cursor's, `Hover::cursor_by`; the day group 0). A click's
    paths and the cursor's costs are the stand's reach, not the start's `paths` and facts.
  - **a walk past the engine's known ones** (`Loop::walk_asked`, `WalkAsked`): a path's walk
    (its green steps) or a key's step (its one tile); the window plays the session's `MoveHero`;
    taken, it reads the seat's record since again and gives the new walks and their ends' finds
    (`paint::live_walks`, `Loop::add_walks`), which the loop plays as a record's (§5.13 to §5.15:
    the points at the last step, the reveal at the first, MCL-Q39); refused, nothing happens
    (`Loop::refuse_walk`: the original's `hero_step_allowed` refusing a key's step does nothing,
    §3.5), and the same walk from the same stand is refused again at once (a held key's repeats
    against a wall ask once; the same state gives the same answer).
- **A key's step onto an object visited from beside** takes `Loop::node`'s visit as a path's last
  node does (a record's walk stopping one short shown as a visit the map does not show), since
  a live step is the engine's walk too.
- **The window answers before it shows** a change at or after a question's millisecond: the
  loop's run to the clock that raises one is answered first (a change shown before the answer
  was the loop's without it: the headless check's first difference).
- **A live view's turns** (§5.25) map the record's heroes by the view's start's map heroes (the
  painter's live part follows the draws: after a walk the selected hero's tile is no longer the
  record's start's, so a turn's hero list lost it and End Turn's change did nothing).
- **Not in T4a:** a visit's question or choice answered (the box closes, the engine's decision
  stays open: T4b); a walk that begins a battle ends play with an error (`MCL-STUB-6`, M5 T6);
  the cursor over a tile the hero reaches only on a later day is the arrow and a click there
  only moves the pointer (the engine's query answers today's reach: MCL-Q37); a hero's ability
  to move still shown as points left (MCL-Q36).
- **Checked:** the tests (the reach of a moves tree and its refusals; the loop's questions at a
  click, a walk, a key's step refused and taken, the cursor by the stand's reach; the replay's
  answers run again from before them; a hot seat's walk and query; a live walk before End Turn);
  under Xvfb with `xdotool` on `Good to Go` (`play --check`): two humans, Red's click walk to the
  Redwood Observatory (six steps on the engine's path round the castle), End Turn through Move
  Reminder's question, Blue's key steps (some refused: Blocked, FromAbove), Red's day 2's; one
  human through four days in place, click and held keys between the End Turns; every view's
  frames read back exact, as afresh and as the headless loop's; each seat's record of the
  two-human run played to its end by `h3-map-view record`; `Knee Deep in the Dead`'s first step
  into a guard's zone ending play as `MCL-STUB-6` says.
- *Provisional:* the record since read again and its walks laid out again at each walk taken (its
  length grows with the turn); a refusal kept by its stand and tiles; the line of each walk and
  reach in play's report.

### 5.27 The boxes answered through the host (M5 T4b)

T4b kept whole by the user at its start (2026-11-26): every box M4 shows answered by the player as
the command, Space's visit, the original's random picks from the client's own seeded generator,
the facts first: a visit's questions, choices and level-ups answered through the hot seat's host
(part one), Space's visit and the client's own random picks (part two). No reading: the boxes and
their answers are M4's (§5.4, §5.5, §5.14), the engine's rules the engine's.

- **The question's facts the engine's** (`engine::visits::opened`, *provisional*): a walk that
  leaves the engine's decision open (an offer or a choice) keeps it for its visit
  (`HotSeat::decision`, the engine's projection through `observe`: the fold of the seat's frames
  keeps no offer's or choice's view, `SRV-STUB-5`). The visit asks its question from it: a
  treasure chest's gold and experience, the Arena's gain, a School's gain and price, Pandora's
  Box, the Warrior's Tomb, the Tree of Knowledge's price in gold or gems, a Cartographer's map, a
  Border Guard's passage, the Pyramid, a wandering monster's offer to join free or for its price
  and its flight (its creature the object's subclass, its count the first of the word the view
  shows). Every answer is the host's (`Question::hosted`: the question's place among the visit's,
  `Answered::Open`).
- **An answer asked** (`Loop::answer_asked`, `reach::AnswerAsked`): a hosted question closed by
  a button whose answer is not given asks the host, as T4a asks a walk (§5.26): the click
  changes nothing; given, the loop runs again from the latest change kept before it. The window
  plays the session's `Answer` the decision and the button make (an offer's OK its acceptance,
  any other button its refusal; a chest's first picture its gold, its second its experience; the
  Arena's Cancel its Attack, MCL-Q33; a School's Cancel leaving), reads the seat's record since
  and lays the visit out again (`engine::visits::live`): the record's answer, the question's facts
  brought up to what it told (Pandora's Box's rewards, the Tomb's artifact, a monster's creatures
  joined). What the button's answer shows is the find's reply; one the client does not build (the
  Tree's, the Pyramid's, a monster's offer declined) shows what the record's answer gives the
  panels. A question the engine holds open after the answer (a monster's flight) is the answer's
  next, hosted too (`paint::live_question`); its own answer's from the record alone
  (`paint::live_reply`: what it gives the panels, the object taken with a monster's sound).
- **A level-up asked** (`Loop::level_asked`, `reach::LevelAsked`): live, a level-up the engine
  holds open (a `LevelUpOpened`, two offers, none taken: `LevelBox::hosted`) closed by its OK
  with an offer chosen asks the host; the window plays the offer and gives the levels the engine
  opens after it (the visit's laid out again), shown after it. The levels a hosted answer's
  experience reaches ride on its find (`Loop::add_answer` sets them).
- **A visit's level-ups alone** (`Told::Levels`, live only): a visit that tells nothing built but
  opens level-ups (the Tree of Knowledge's free level) shows them with no box, after what the
  panels show; without it the engine's open level-up held the hero (its reach none).
- **A stand counts the host's answers taken** (`Stand::answers`): a reach asked while a decision
  was open is none, and an answer may change it, so the stand after an answer asks again.
- **Checked:** the tests (the six recorded choices played with the question hosted and the
  host's answer given, as recorded; `level-up-twice`'s first level hosted, its next given by the
  host; a replay asking an answer and its level-up and playing them again from before them; the
  questions of each decision and class; a live visit's answers by button and its facts from the
  record; a visit's level-ups alone); under Xvfb with `xdotool` (`play --check`): `game-asks`'
  map (the Arena's Defense; Pandora's Box declined, then opened, its gold; the chest's
  experience and the level-up it opens, the right offer), `seq-ask-join-no`'s (the Peasants'
  offer declined, then their flight, gone), `seq-ask-tree`'s (the free level, then a step): every
  view's frames read back exact, as afresh and as the headless loop's; `game-asks`' records
  played to their end by `h3-map-view record`.
- *Provisional:* the answers and the next levels kept by their questions in `Hosted`; the visit
  laid out again from the whole record since at each answer; the engine's decision read through
  `observe`; a monster's count its word's first; each answer's line in play's report.
- **Space's visit** (part two; `Loop::revisit_asked`, `reach::RevisitAsked`): Space with the
  selected hero on an object's entrance (M3's `Unplayable::Visit`) asks the host, which plays the
  engine's `Revisit` (ADV-TEL-008) and gives the find its visit tells, or none where the engine
  refused it or it tells nothing (nothing happens). The record reader takes a `Revisit` as a
  visit on the hero's tile keyed past the walks (`engine::REVISIT` plus the walks before it; since
  T8, §5.40, F3, the revisits before it), so no walk's end tells its find (a visit from beside right after it ends on the same tile); a
  stand counts the revisits taken, so the next Space asks again. A visited Learning Stone's
  revisit tells nothing: the engine emits no event for it, as for a walk's (`SRV-STUB-4`,
  MCL-Q59).
- **The week's and month's boxes:** the engine waits on none (no decision): they show from the
  record's turn as M4's and close by their OK; checked in play (a week's start in place).
- **The original's random picks** (part two; `h3_map_view::picks`, M4's review item 2): a
  pickup's sound and a computer turn's music drawn by the loop's own generator (`Picks`,
  splitmix64, no float; a plain value, so a loop run again from a kept state draws the same) in
  play (`Hosted::picks`), an unnamed town's name by `picks::town_name` in the live start's panels
  and mouse-over (`engine::Live::picks`: the faction's sixteen names in an order drawn for the
  faction, the town's by its id, so every view of the game names it alike). The hot seat seeds
  them from the game's seed mixed apart from the engine's stream; recordings and records keep
  the picks in turn.
- **The facts' questions:** MCL-Q59 (the replies still built from the client's tables or the map
  file, and the facts no event carries), MCL-Q60 (the decision read through `observe`); the
  adventure and server lanes' inboxes told. A guarded object's fight and a dwelling's hire are
  M5 T6's and M6's.
- **Checked (part two):** the tests (a record's revisit a visit past the walks; Space asking the
  host, told, none, asked again; the picks' draws and a town's name by the seed, in the live
  start's tables; a pickup's sound and a computer's music by the picks); under Xvfb: Space on
  `game-level`'s Learning Stone after its visit and level-up (taken, nothing told), a week's
  start after seven End Turns in place (`game-asks`, one human), `seq-find-pile`'s pile (its
  70 000 gold, as the original's recording): every frame read back exact, as afresh and as the
  headless loop's; the records played to their end.

### 5.28 The screens' notice (M5 T4c)

T4c's first part: a screen of M6 or M7 a notice in the client's words, and every decision the view
does not ask closed by its notice's OK (`MCL-STUB-7`), so play goes on. No reading: no original;
the notice is play's alone (a recording refuses the click as before, M4 unchanged).

- **A decision's notice** (`h3_map_view::notice`, *provisional*): `Notice::of` names the window of
  a decision the view does not ask (an offer of a guarded object's, a mine's or a dwelling's
  guards' fight, the battles of T6; a Shipyard's boat; a dwelling's or a Refugee Camp's hire; a
  hire dialog, a University, a market, an Altar, a Hill Fort, a map Tavern, a meeting, an army
  dialog, a garrison's exchange; not a level-up, not the questions of §5.27); `closing` its
  answer: the offer declined (the user's choice for the fights until T6), the window left or
  closed. `engine::visits::opened` gives it as `Ask::Notice` (a box of style 1, its OK the host's,
  §5.27's `Loop::answer_asked` path); the window's `asks` takes every decision but a level-up and
  `wire_answer` gives the closing answer for any button. A decision opened after an answer (an
  army dialog after a join with no room) is the answer's next question, as a monster's flight.
- **Placed where the engine's walk ended** (`engine::visits::Placed`, *provisional*): a live
  visit is from beside where the record's walk stops one short of its tile (a Tavern's, a guarded
  pile's, a meeting's), else on it; a decision opened on the way (a monster's zone entered: its
  offer) is told where the walk ended, on the decision's object (its anchor); a meeting's on no
  object (`NO_OBJECT`). A later answer takes the object the record removed (its anchor's), also
  an earlier answer's (a join's monster, after its army dialog).
- **A screen without a decision** (`Hosted::notices`, laid out at the view's start): the selected
  hero's portrait or the hero clicked on the map (the hero screen), the selected town's picture or
  a town of the viewer's clicked while a town is selected (the town screen), a hero's entry into a
  town that tells nothing else (`Told::Notice`), cast a spell, the kingdom overview, the quest log,
  the adventure options: the notice, its OK closing it. Sleep (an engine command) and the system
  options (the client lane's, E27 M5) stay as before.
- **The texts** (`clients/text/map/`, *provisional*, MCL-Q68): the map client's own keys
  (`map.stub.*`, `notice::KEYS`) and their pack, apart from the common catalogue's own.
- **Checked:** the tests (each decision's notice and closing answer, the notice's box, the
  panels' and the map's screens in play, refused in a recording, placed visits); under Xvfb
  (`play --check`, one human) on `game-notices`: every notice shown and closed by Enter, each
  closing answer in the record and the hero walking on; `game-asks`' and `seq-ask-join-no`'s maps
  as T4b's; every frame read back exact and as the headless loop's; the records played to their
  end.

### 5.29 The facts audit (M5 T4c)

T4c's second part, the user's rule at M5 T0 (facts first): in play (the hot seat's window, `paint`'s
`for_live` and `live_*`, the view crate under them) every game fact comes from the engine's view
and events (the record, the decision, `observe` while MCL-Q60 stands); no client rules table and no
map text; the map file stays the pictures' source. Test tooling (sequences, situations,
recordings, `Ask::of`) keeps its tables. An audit traced play's path and classed each fact: A the
record or the decision carries it, B none does (asked), C presentation or not reached in play.

- **A bug found and fixed:** `engine::visits::gain` counted `ResourceGained` alone, so a price
  paid stayed on the bar (`seq-ask-tree` under seed 3, the Tree's 10 gems: 10 before and after;
  now 0). It takes `ResourcePaid` and `ResourceLost` off.
- **From the record and the decision now** (*provisional*): the Warrior's Tomb's morale (the
  answer's `OnceMarkChanged`); a Cartographer's price (the offer's) and tiles (each answer's
  `GameReveal`, `Visit::revealed`, shown with the walks', `asks::Reveal::Tiles`): facts of
  `Ask::Tomb` and `Ask::Maps`, so `Ask::yes` takes no `AskArt` (`Ask::of`'s alone). A live reply's
  object taken by the record's `ObjectRemoved` (`paint::taken_by`); the hero's slots by
  `StackChanged` where told (`Gain::slotted`; a join tells none, MCL-Q69). The observatories'
  visit a find by `TilesRevealed` (`Find::Observatory`: ADVEVENT 98, 99, read at `visit_object`
  0x4A9992, 0x4A9A12, the box before `reveal_disk`; its tiles the walk's first step's, MCL-Q39).
  The Deity's week the engine's creatures and growth (`[2, creature, upgrade, bonus]`,
  `Calendar::Deity`); `[map.turn] deity` and `texts::growth` a recording's alone.
- **No map text by construction:** `render::apply_live` (an engine's table) names no town from the
  map; a capture's file does (`read_live`).
- **Left, asked (B):** a hero's name and portrait (MCL-Q61), the map's texts (MCL-Q62; Pandora's
  from the map file meanwhile), a monster's count (MCL-Q63), the teams (MCL-Q64), the derived
  values (MCL-Q65: `artifact_skills`, `[map.level_up]`), a level-up offer's level (MCL-Q66), an
  unnamed town's name (MCL-Q67), a join's slot (MCL-Q69); the known ones (MCL-Q36 to -Q58,
  `SRV-STUB-4`, -7). A mine's income stays `[map.finds]`' until `SRV-STUB-10` (`observe` has it,
  but no channel brings it from the host to the find).
- **Kept (C):** the view's facts' presentation (the hint's and cursor's dispatch by class), facts
  play does not reach (a dwelling's count, level thresholds, days without a town), the pictures.
- **For the user to confirm (review list):** the view reads the engine's own `GameRuleset` (a
  hero's class, an object's kind, a random object's shift): the engine's manifest-checked rules,
  not a client table (the audit's row 28).
- **The creatures' handles** (part three, *provisional*): a wire creature is the packs' handle,
  not the original's number past 117 (a Peasants' join drawn as Boars; TRAPS). `engine::Creatures`
  (`Loaded::creatures`, of the record's rules) numbers a handle by its key (`creature_key`) and the
  original's number of each key: the import's table (`h3_map`'s `codes::CREATURES`, crate-private)
  copied into the view, a test checking it against the import (each number a map file holds, to
  144; the war machines by their keys). Read by the panels' armies (a hero's, a garrison's), a
  mine's guards, a random monster's picture, a week's and a month's creature; a visit's events
  numbered as `played` keeps them (a stack changed, an army dialog's, creatures joined, refused,
  none to recruit). An offer's creatures are drawn by no reading (a monster's its map subclass).
  For the user (review list): the view's copy, or the adventure lane exposing the import's table.
- **Checked:** the tests (a gain's prices, losses and slots; an answer's reveal kept; the Tomb's,
  the Cartographer's and the observatories' facts; a Deity's week read and named; play's tiles and
  slots in the loop); under Xvfb (`play --check`, one human): the Tree, the Tomb, the
  Cartographer (its land revealed), the Observatory, the Pillar of Fire, a join, `game-asks` and
  `game-notices`: every frame read back exact, as afresh and as the headless loop's; the records
  played to their end. The Deity's week could not be forced in a situation (a unit test alone).

### 5.30 T4's game (M5 T4c)

T4c's last part, T4's acceptance: a two-human hot-seat game played in play's window by keys and
mouse (the log's "M5 T4c, part four"). Two fixes, each a gap of play the game showed:

- **A random artifact's pickup** (classes 65 to 69, drawn as its random template, `MCL-STUB-1`):
  `engine::visits::shown` read the record's `AddArtifact` for class 5 alone, so the artifact was
  taken with no box; now any of the six is an artifact's find, its box the record's artifact.
- **A later start's objects taken off the map** (`engine::start`'s `gone`, *provisional*): a hot
  seat's view set up again from its record since (design §5.25) draws the map's objects as the
  file has them but those the view shows, so a pile taken the day before stood again. An object
  of the import's (no blocker, no event) that the view does not show though it covers a tile the
  viewer explored is gone (ADV-FOG-004: an explored tile shows what objects cover it, the
  engine's `MapObject::tiles`); `render::apply_live` takes each off the map. A new game's start
  has none; under the fog an object stands as the file has it.

### 5.31 The hand-over in a hot seat (M5 T5)

Read (T5 part one, a reading for the later parts, the recordings and the viewer):
`covered_view_new_week` 0x4CA840 whole, `next_player_turn` 0x4C6FE0's human start 0x4C7710 to its
end again, the hot seat's part of `adventure_manager_start` (0x407566 to 0x4076CC),
`resource_bar_blank` 0x559020, `music_fade_out` 0x59B010 and `wait_for_sample` 0x59A4C0 whole,
`window_menu_enable` 0x4F81E0 to its tail call; at sites `status_window_choose` 0x415DE0 (its kind
0), `status_window_date` 0x415FB0 (its test), `adventure_view_draw` 0x40F3F0's end (0x40F7F0 to
0x40F86A), `view_fog_pass` 0x412220's and the lists' covered tests (0x403399, 0x4034DD),
`player_turn_start` 0x4CC7D0's calls in order (to 0x4CCAE5), `game_main`'s play start (0x4EFDA0,
0x4EFE3E to 0x4EFE90; `executive_add_manager` 0x4B0B20's call 0x4B0B5E), the references to
`covered_view` 0x699538, `hand_over_enabled` 0x6993DC and `begin_humans` 0x699274;
`adventure_battle` 0x4AE194 to 0x4AE233 and `network_map_redraw` 0x405E30 (0x405F90) only placed.
The turn's end and the start: §5.1; the computer's cover `covered_view_redraw` 0x4CA5B0: §5.2; the
clock's start and the "your turn" window: survey `E16-timer-survey.md` §2, §8.

- **When:** a new current player human here (+0xE2 and +0xE1, 0x4C74ED), `hand_over_enabled`
  0x6993DC set and `begin_humans` 0x699274 above 1 (0x4C7735 to 0x4C774F); the cover repeats both
  and adds no network game (`network_game` 0x69954C, 0x4CA843 to 0x4CA86D). 0x6993DC is only ever
  written 1 (`game_globals_reset` 0x4F06A1 from `game_init`, the manager's start in a hot seat
  0x407589 and 0x407643), so the test is the humans the game was begun or loaded with: written at
  a game's begin and load only (its 18 references: `scenario_dialog_begin`, `game_main` 0x4EEC35
  and 0x4EEF76, the network's), never at a defeat, so a hot seat down to one human still covers
  each of its turns (MCL-Q73). Not the game type: a network game formats the text and the cover
  returns at once.
- **The order** (0x4C7710 to 0x4C7926): (1) the window's menu enabled (`window_menu_enable` with
  1); (2) the input queue emptied (`input_flush` 0x4EC570, 0x4C7720): a key or click made through
  the turn's end, the autosave or the computers' turns is dropped; (3) `shown_player` 0x69778C and
  `viewing_player_bit` 0x69CCBC the new player's (0x4C7730, 0x4C773C), so all drawn from here (the
  buttons, the corner gems, the resource bar, the box's frame: `viewing_player` 0x4CEA20 in a hot
  seat the current human) is in its colours; (4) the test; (5) the name and the text; (6)
  `covered_view_new_week` (0x4C781E) with the text and the colour: the cover, the box, the wait;
  (7) `view_shown` 0x6989C0 1 (0x4C7862); (8) the minimap drawn and shown (`minimap_redraw`
  0x413790 with 1, 1, 0, 0, 0, 0x4C786C: a human's minimap draw clears the shield's mark +0x38C,
  0x412D58, and draws the map over the shield); (9) cast, move hero, sleep and End Turn enabled
  (items 8, 7, 6, 12, their vtable +0x24 with 1, 0x4C787C to 0x4C78CF); (10) `turn_timer_start`
  (0x4C78F0): the clock starts only now (survey §8); (11) `player_turn_start` (0x4C78F7, below);
  (12) `adventure_mouse_again` 0x419570 (0x4C791B): the hint and cursor under the mouse.
- **The name** (0x4C7755 to 0x4C77F0, `player_display_name` 0x4BADB0's code written inline): the
  record's +0xCC; a human's named `Player` (any case) gets the colour's name (`player_colour_names`
  0x6A7DF8) written into the record; its first letter upper-cased in the record (`crt_toupper`).
  The text: GENRLTXT 14 ("%s's turn.") with it (0x4C7807): the hot seat's name as set up, the
  colour's only for a default name.
- **The cover** (`covered_view_new_week`; this the game, the text and the colour): the cursor
  `crdeflt.def` frame 0, the arrow (`mouse_set_cursor` 0x50CCA0 with 0, 0, 0x4CA87D); `covered_view`
  0x699538 set (0x4CA887); the status window asked (0x4CA8B6): kind 1 (the date's) for 9 999 999 ms
  for a current player human here, else kind 0 (the battle's call, below); the sound manager's
  +0x84 set (and left set); the music faded out (`music_fade_out`: while the stream plays a thread
  of the stub 0x59A830 runs `music_stop_fade`, a tenth of the volume less every 100 ms, then
  paused, its place kept, §3.11); `NewWeek.wav` started (`play_sound_file` 0x59A470, category 2;
  5 758 ms: the hand-over's sound on any day). Then, under the flag:
  - the view (`view_draw_here` 0x40F870 with 1): from the map's corner (0, 0) whatever the view's
    corner (+0xE4 kept), every tile of the map and below it the full piece (`tshrc.def`, §1.5;
    0x412255, 0x41233E, 0x412361; none right of a map narrower than the view, 0x412247): the shroud,
    the map's edge (`edg.def`) in the view's first row and column (off the map) and the corner
    gems; then, as at every view draw, the chat's lines (§5.32: the
    last turn's warnings among them) and the chooser (0, 1, 1): kind 1 builds the date's window
    when another shows (0x415FD2: +0x394 not 1), at its first frame with the new date: on a week's
    first day the week's picture (no sound), else `NewDay.def` and `newday.wav`, in the
    millisecond of `NewWeek.wav` (§4.9; MCL-Q72); that build redraws and shows the resource bar
    (0x403F00 with 1, 1), blanked below in the same millisecond;
  - the hero list (`hero_list_update` 0x4032E0 with 0, 1, 0): its five slots `hpsxxx.pcx` and
    both bars frame 0, no selection's frame (`hero_list_slot` 0x403560, 0x403399); the town list
    (0x403420 with 0, 1, 0): `itpa.def` frame 0 in each, no mark (`town_list_slot` 0x4037A0,
    0x4034DD); the quest log's button by the new viewer (`quest_log_state` 0x4039B0 with 1); the
    buttons 3 to 12 recoloured and drawn (`adventure_buttons_colours` 0x403F60 with 1, 0), none
    enabled or disabled: after a human's turn as it left them, after the computers' (a new day's
    first human) sleep, move hero, cast and End Turn disabled (`covered_view_redraw`, §5.2);
  - the resource bar blanked (`resource_bar_blank`, the dialog's +0x5C): its picture in the shown
    player's colours, the seven amounts empty, the date ("%s: %d, %s: %d, %s: %d" with GENRLTXT
    63 to 65: Month, Week, Day) written, its items drawn;
  - the shield over the minimap (`ai_shield_draw` 0x4CA780, which tests no player, only a network
    flag and +0x38C): `aishield.pcx` at the minimap's area, +0x38C set;
  - the whole screen shown (0x4CA962). The flag is cleared (0x4CA985) before the box, but nothing
    redraws the view: the covered picture stays on the screen until the start's full redraw.
- **The box** (`message_box` 0x4F6570, 0x4CA98F): style 1 (OK), centred (−1, −1), the text, one
  picture: type 10 with the colour (`crest58.def` frame the colour, captioned with the colour's
  name: `message_box_picture` 0x4F4EB0), the "or" argument −1 (one picture: nothing between), no
  timeout, framed in the new player's colours (`message_box_build` 0x4F6B49). The turn timer is
  stopped (0x4C708B, §5.1) and not yet started, so the box gets no deadline (survey §5): it waits
  for OK however long. Its procedure steps no status window (`status_panel_update` with 1 needs
  the dialog's +0x6C, the week's box's): the date's window stands at its first frame behind it.
- **After OK** (0x4CA994 to 0x4CA9D0): `wait_for_sample` (−1: at most 4 000 ms from now, the
  Windows messages pumped and the tick run meanwhile) holds the start while `NewWeek.wav` plays:
  an OK in its first 1 758 ms waits 4 s and cuts it there, a later one waits for its end, one
  after 5 758 ms not at all; input made meanwhile stays queued. Then both lists (0, 1, 0: drawn
  uncovered, not shown) and the quest log (shown) again.
- **The music and the loops:** faded at the cover (`NewWeek.wav` over silence); the ambient loops
  left as the previous view's until the start asks the terrain's music and the loops at the new
  view's middle (`adventure_view_enter` 0x419990 at 0x4CC88A, §3.11: a track faded before
  restarts where its fade began, fading in over 900 ms).
- **The start after the cover** (`player_turn_start`, its calls in order): the scenario's tests
  (0x4CC816 to 0x4CC831), the map's and the towns' timed events (`map_timed_events` 0x4CD910,
  `town_timed_events` 0x4CDA10 at 0x4CC838, 0x4CC83F), the resource bar with the amounts
  (0x4CC87F), the music (0x4CC88A), the whole screen redrawn (`adventure_full_update` 0x417420,
  0x4CC899), the date's window asked for 3 000 ms and built again (0x4CC8A7, 0x4CC8B6: `newday.wav`
  again, twice with the next view draw, MCL-Q30), the screen shown (0x4CC8CF), the days-left box
  (0x4CCA87), the hero chosen and centred or the town (0x4CCAB4, 0x4CCAD5), next hero's button
  (0x4CCAE0), then the week's box (0x4CCAE5, §5.1). So:
  - **the timed events' and the scenario's boxes** open with the flag cleared but before the
    redraw: over the covered picture still shown (the minimap and the buttons drawn since, the
    resource bar blank until 0x4CC87F; seen: an event's resources draw the bar with the amounts
    first, below), and on the new turn's clock (MCL-Q71);
  - **a new day** (no box): the date's window under the cover already shows the new date (with
    `newday.wav` there), built again at the start; unless the previous start's window still
    shows (its 3 000 ms): then the previous day's stays under the cover (seen, MCL-Q74);
  - **a new week or month:** under the cover the week's picture at its first frame (no sound
    there) and `NewWeek.wav`; after the start's redraw and the hero's centring the week's box with
    `newweek.wav` or `newmonth.wav`, the date's window stepping behind it (§5.1): after the cover,
    on the turn's clock;
  - **the colours:** the new player's from step (3) (the cover's box, the buttons, the gems, the
    bar's picture), its amounts from 0x4CC87F. The previous player's screen stays up through its
    turn's end (the autosave's text GENRLTXT 108, §5.1): nothing of the next player's shows before
    its cover, and the cover none of its map, lists or resources but the date.
- **The game's start** (`adventure_manager_start` 0x406FD0, from `executive_add_manager` at
  0x4B0B5E, from `game_main` 0x4EFDA0), in a hot seat (`game_type` 0x6989F0 3): 0x6993DC and
  `view_shown` set (0x407589), the music and the loops (0x4075BB), the screen drawn and shown
  uncovered (`adventure_full_update` with 1, 0x4075C4: the first human's own map, in the same
  millisecond on the virtual clock), then (0x407630 to 0x4076CC) `view_shown` the current player's
  both human flags, GENRLTXT 14 with `player_display_name`, the window manager's +0x48 cleared,
  the cover and its box (0x40769D), the screen redrawn and shown (0x4076A7), the date's window
  asked for 3 000 ms. `game_main` then, on a new game (`first_day_due` 0x699584), plays the first
  day's `newday.wav` and fires its timed events (0x4EFE53 to 0x4EFE7B), before `turn_timer_start`
  (0x4EFE85): the first box too is outside the clock. A load restarts through `game_main` too
  (inferred: the manager's start again; the turn restarted whole, survey §2).
- **A defended battle's cover** (T6's, placed only): `adventure_battle` 0x4AD470, 0x4AE194 to
  0x4AE233: the defender human here and the attacker not (`player_id_is_human_here` 0x4CE970):
  GENRLTXT 48 ("%s's %s is under attack!") with `colour_player_name` 0x4CEB60 and GENRLTXT 49
  ("Town"), 50 ("Hero") or 430 ("garrison"), then `covered_view_new_week` with the defender's
  colour: the same cover, kind 0 under it (so another player's turn, kind 5: 0x415E8F).
- **GENRLTXT 352** ("It's %s's turn.") is a network game's chat line (`network_map_redraw` at
  0x405F90, the current player human by 0x4BADA0, its raw name +0xCC, through `chat_message`
  0x553AA0), not `turn_start_screen` 0x419E00's (its boxes GENRLTXT 332 and 333, 0x41A068 and
  0x41A0C1, network only, not read): the hot seat shows GENRLTXT 14 alone.
- **The recordings** (T5's later part; Wine, the virtual clock, `sound = true`, two humans Red and
  Blue on a map whose view has no cycling terrain or animated object, so the frames are the
  changes; frame by frame against the viewer):
  - `seat-hand-over`: day 1, unlimited, Move Reminder off; Red's End Turn → Red's turn's end →
    Blue's cover (the shroud from (0, 0) with Blue's gems, the empty lists, the buttons as left,
    the blank bar with the date, the shield, the date's window at frame 0, the arrow) and its box
    with Blue's crest; Blue's OK at 500 ms (the wait's 4 s, `NewWeek.wav` cut), then the minimap,
    the buttons and Blue's start. Shows: each change's frame and millisecond; the samples' starts
    and ends (`NewWeek.wav`, `newday.wav` under the cover and at the start, the music's fade).
  - `seat-hand-over-late`: the same, OK after 6 s (no wait).
  - `seat-new-day`: Blue's End Turn → day 2 → Red's cover and start (the date's window, the three
    `newday.wav` starts); a variant with a computer player between (its buttons disabled under
    the cover).
  - `seat-new-week`: day 7 → 8 (the week's name forced, `week_name`): the week's picture under the
    cover, the week's box last with `newweek.wav`; and day 28 → 29 with `newmonth.wav`.
  - `seat-timed-event`: a timed event for Blue on day 1 (a text and a resource): its box over the
    cover after Blue's OK (MCL-Q71; the bar not blank, seen below).
  - `seat-start`: a hot seat's first turn (the uncovered map in a millisecond, then the cover) and
    a hot seat's save loaded.
  - **The harness** (`clients/capture/h3map.py`, additive): a sequence that starts in a hot seat
    with its names and duration (`h3adv.to_hot_seat` with the scenario screen's duration, or a
    save `h3shell.py` writes with `players` and `duration`, loaded); `Mem` readers and timeline
    lines for `covered_view` 0x699538, `shown_player` 0x69778C and the box's text and picture; a
    situation with a timed event; `move_reminder`, `week_name`, `month_name` as today.
- **Recorded** (T5 part two; `clients/map/to-record.toml`, situations `seq-seat*`; each twice,
  the same timeline, the same samples but one's channel, the month's click; the timelines and the samples kept as `timelines/seat-*.txt` and
  `seat-*-sounds.txt`; the harness's hot seat: the runbook's "A hot seat"): `seat-hand-over`,
  `seat-hand-over-late` (a one-minute turn), `seat-new-day`, `seat-new-day-quick`,
  `seat-new-day-ai` (Tan, a computer, between), `seat-new-week`, `seat-new-month`,
  `seat-timed-event`, `seat-start` (the clock frozen from Begin). A save loaded not recorded.
- **Seen** (the recordings: seed 1, sound, Red and Blue named so, End Turn's key up at 160, each
  OK by Enter):
  - **One millisecond:** End Turn's key up holds the turn's end, the new `player` and `shown`
    colour, the cover and its box (the timeline's `screen` the whole screen); `covered` never
    reads 1 between milliseconds (cleared before the box, as read); the cursor the arrow (type
    0) from the cover to the start. Under the box only the palettes step (every 200 ms, in
    memory); OK's key down draws OK pressed, its release closes the box and draws back its
    rectangle alone, (272, 172) to (536, 436): the covered picture stays.
  - **The wait:** an OK released 500 ms or 200 ms after the box starts the turn exactly 4 000 ms
    after its release (660 → 4 660, 360 → 4 360), one released 6 000 ms after it (`NewWeek.wav`
    over) in its own millisecond (6 160); nothing changes on the screen meanwhile. The start
    draws the whole screen in one millisecond (the view centred on the selected hero, the
    adventure's cursor); its date's window leaves at the first idle redraw after its 3 000 ms.
  - **The sounds** (`<ms> <channel> <length> <loops>`): `NewWeek.wav` is 5 759 ms on the
    harness's clock (so an OK waits in its first 1 759 ms); with it under the cover `newday.wav`
    (3 739 ms) on an ordinary day; the start's millisecond plays `newday.wav` **three times**
    (channels 0, 7, 8: the start's builds, one more than read), so four a day's hand-over
    (MCL-Q72); on a week's first day neither under the cover (the week's picture) nor at the
    start, the week's box sounding the same 5 759-ms sample again (`newweek.wav` is
    `NewWeek.wav`), a month's `newmonth.wav` (4 784 ms); a button's press by its key a 151-ms
    click. The music's fade is not heard (the harness's music volume 0).
  - **The box** (`[[message]]`): the text with the hot seat's name as set up (names Ann and Bob:
    "Bob's turn.", 11 characters), the crest captioned with the **colour's** name with a capital
    first letter ("Blue" whatever the name; PLCOLORS.TXT holds "blue", so the kept label is
    `[other: 4 characters]`).
  - **The clock** (`seat-hand-over-late`, one minute): Red's timer stops in End Turn's
    millisecond and starts again in Blue's start's, after the box and the wait (the `timer`
    line), as read; at the game's start (`seat-start`) it starts in the start's millisecond
    after the wait.
  - **A quick hand-over** (`seat-new-day-quick`: Blue's End Turn 300 ms after its start): Red's
    day-2 cover keeps the start's date window ("Day 1", at frame 2 and stepping) over a bar
    dated day 2, no `newday.wav` under it; Red's start builds it with day 2 (MCL-Q74).
  - **After a computer's turn** (`seat-new-day-ai`): the cover's sleep, cast and End Turn drawn
    disabled (frame 2), where Blue's own hand-over draws them as Blue left them, as read; the
    rest the same timeline (Tan's hero did not move).
  - **A timed event** (`seat-timed-event`, 500 gold for Blue): its box opens in the start's
    millisecond after the wait, over the covered view with the minimap drawn (Blue's explored
    tiles, its view's frame where Red's view stood: the centring comes after) and the buttons
    enabled, the lists still empty, and the resource bar **with Blue's amounts, the 500 gold
    already added** (not blank: the event's resources draw it; an event without resources not
    recorded); its OK's release draws the start in that millisecond (`newday.wav` three times).
  - **The game's start** (`seat-start`): Begin's click at −151 ms; `NewWeek.wav` and
    `newday.wav` in the cover's millisecond (−1): the uncovered map is drawn and covered in the
    same millisecond, never on the screen at a step; the cover's view (−5, −4) is the first
    human's own, kept under the shroud; OK at 560, the start at 4 560 (move hero's state 1 to
    0, the three `newday.wav`, the clock).
  - **The week's and the month's box** after the start: the date's window steps behind it every
    100 ms (§5.1), the month's picture fewer times.
- **Built (M5 T5 part three;** *provisional* names): `h3_map_view::timeline::hand` (the
  `Loop`'s hand-over: `hand_over` the steps up to the box, `covered_ok` the wait,
  `waiting`/`wait_input` the loop held and its input kept, `hand_start` the minimap, the buttons
  and the clock, `hand_events` the timed events then `day_start` (the idle step after an event's
  box closes it), its date's window built once more: MCL-Q72's third `newday.wav`); seen, move
  hero stays as it stood at the start's step (9) (`seat-timed-event`'s event box: blank, sleep,
  cast and End Turn enabled: `panels::STARTED`); `Start::seat` (`HandOver`: each human's box, the cover's
  sample's length, the clock), `NextTurn::cover` (`Cover`: the seat's view, a computer's turn
  before, the seat's selection's window, the timed events, the opening), `Draw::cover`
  (`live::Covered`) and `Draw::seat`, `State::shown` and `timer` (the timeline's `shown` and
  `timer` lines), `timeline::play_heard`; `Cue::Fade` and `Cue::Cover` (the window: the music
  faded as a lost focus fades it, the cover's sound on a stream of its own); the scene and the
  panels covered (`panels::STARTED`), `turn::hand_over` and `seat_name` (`map.turn.hand-over`,
  GENRLTXT 14); `live::Seat` (the `[[seat]]` tables, with the harness's new `selection`: the seat's
  selection's window when its start's date window gives way) and `sequence::Sequence`'s
  `hot_seat`, `duration`, `start`, `sound`. In `h3-map-client`: `paint::Painter::hot_seat` (a
  recording's humans by the live part's colours with a hero, the first ones; each human's turn
  covered, its heroes mapped by their colour, its first hero selected where the turn's facts hold
  none, 0x4CCAB4 not read), `hand_box`, `timed_events` (the map's, by their days), `opening`,
  `play_seat` and `Seated` (play's), `cover_turns` (a lone human's next turn in place, MCL-Q73),
  `sample_length`/`length_of` (frames × 1 000 over the rate, rounded up, as `xdd.c`);
  `sequences`' samples compared for a sound run (`<id>-sounds.txt` without the channels, a start's
  −1 the viewer's 0, `ours-sounds.txt`). As the original meanwhile: MCL-Q70 (no chat yet), Q71
  (the event's box over the cover), Q72 (the four `newday.wav`), Q73 (play covers a lone human's
  turns too), Q74 (the window kept). The nine `seat-*` sequences in `sequences.toml`: every frame
  exact and every sample as recorded (the frame check's `<id>-frames.txt`); recorded again for the
  seats' `selection` and the start's lifted hero (`h3mem.Mem.standing`). **Play:** a hot seat
  begun with more than one human covers each human's view's first turn (the game's start made
  covered, `Cover::opening`), its box naming the human (the shell's name, else the colour's), the
  wait by the installation's `NewWeek.wav`, a computer's seat between the two humans' leaving the
  cover's four buttons disabled (`play::computers_between`); no timed event's box in play
  (`MCL-STUB-8`: the record's `TimedEventFired` not read, the map's texts not read in play).

### 5.32 The turn's clock as shown (M5 T5)

Read: `chat_system_message` 0x553960 again and the chat's methods whole (`chat_add_line` 0x553840,
`chat_draw` 0x553D00, `chat_oldest_expired` 0x553DB0, `chat_expire` 0x553DF0, `chat_text_build`
0x553EE0, `chat_freeze` 0x554050, `chat_thaw` 0x554060, `chat_clear` 0x5540B0, `chat_sounds_load`
0x5537B0, `chat_item_draw` 0x403F20), `sample_query` 0x59A030's query 4; at sites `chat_construct`
0x5521C0 (to 0x552225), `adventure_view_draw` 0x40F3F0's chat (`view_draw_chat` 0x40F833),
`adventure_dialog_create` 0x401510's text 37 (0x401F45 to 0x401F87), `turn_timer_poll` 0x557AF0's
calls (0x557BD0 to 0x557CF7), the expiry (0x4087F3 to 0x40884D) and `message_box_call` 0x4F6530;
the chat's 53 references grouped (its other screens placed, not read). The schedule, the expiry's
test, the boxes' 15 s: survey `E16-timer-survey.md` §3 to §5, not repeated.

- **The warnings' only way** is the screen chat (`screen_chat` 0x69D7B0, H3API's H3ScreenChat,
  `structs.toml`): `chat_system_message`'s only caller is the poll (its four sites), so its mark
  and its sound only ever come with a warning; the status bar (item 200) is untouched (the chat's
  edit 38 over it is the network's typing, §4.1).
- **The line** (0x5539F9 to 0x553A35): "%s%s" with GENRLTXT 54 and the warning, so "<SYSTEM>:" and
  the text joined without a space ("<SYSTEM>:You have 30 seconds remaining in your turn."), no tab
  after it (seen: the entries end in the full stop, 52 characters for "30 seconds", 51 for 9 to
  2, 50 for "1 second"; the reading's trailing tab of 627 to 630 is not in the game's text); +0x2C
  set around `chat_add_line` (H3API's Show), so the entry is a system line
  (+0x84) and `chat_add_line` plays no sound of its own. The text is left out in the last 59 s as
  the survey says (§3; the test reads the timer, not the line).
- **The chat** (`chat_add_line`, the constructor): 20 entries of 0x88 bytes in a ring (+0 the
  entries, +4 the oldest, +8 the count, +0x1C 20; an entry: the text, at most 127 characters,
  +0x80 the clock at its first draw, 0 until then, +0x84 the system mark); a 21st drops the oldest
  (0x553877); the drawn end (+0x20) follows the newest unless scrolled; +0x14 set: the text to
  rebuild.
- **Drawn at every view draw** but the puzzle map's (`view_draw_chat`): `chat_draw` with the
  adventure dialog's text 37 (+0x54), 1 and 20: unless frozen (+0x10: a battle's start,
  `chat_freeze` at 0x462D36, `chat_thaw` at 0x463210 moving the times on), each line not yet drawn
  gets the clock now (0x553D38), then the expiry (below); with +0x14 set the text rebuilt
  (`chat_text_build`: from the drawn end back, the newest entries whose wrapped lines in the item's
  font and width, `text_line_count` 0x4B5820, sum to 20 at most, joined by "\n") and given to the
  item (vtable +0x34); then `chat_item_draw` with 0 draws item 37 alone, the view's caller showing
  it with the view ((0, 8) to (608, 552) at the idle step). Item 37 (`text_item_create` 0x5BC280 at
  0x401F7B): (54, 100), 520 × 440, `medfont.fnt`, colour 13 (`game.pal`'s entry 22, E17 §3.6),
  alignment 8 (left, the lines at the bottom: the newest ends at y = 540, older ones above),
  background 0: the glyphs over the tiles, no box. So a warning shows at the first view draw after
  the poll wrote it (the idle redraw, 180 ms on a still map, §4.9; a walk's frame); **never while a
  modal box or another screen is up** (no view draw): lines written meanwhile show together at the
  map's first redraw after it, each stamped then.
- **How long** (`chat_expire`, from `chat_draw`'s 1): once the oldest was first drawn more than
  20 000 ms ago it is removed (one per draw; +0x24 set, which a battle's redraw reads); each other
  line but the newest already past 20 s gets 10 s more unless a system line (0x553EA4), so a
  player's lines leave 10 s apart and old warnings one per draw (every 180 ms on a still map).
  `chat_oldest_expired` (the exchange screen's, `swap_manager_proc` 0x5B06D8, which draws the
  chat too: not read) and `chat_clear` (the debug frame rate's line only, 0x40F80C) are not on
  this path. A 1-minute turn (survey §3): "30 seconds" at 30 s, gone at the first draw after
  50 s; "9 seconds" from 50 s, one a second to "1 second", stacked newest at the bottom (seen:
  1 020 ms apart, below).
- **The sound** (0x553A39 to 0x553A89; `chat_sounds_load` from `game_main` 0x4EE630: +0x30
  `chat.wav`, +0x34 `playexit.wav`, +0x38 `sysmsg.wav`, +0x3C `timeover.wav`, +0x40
  `playcome.wav`): unless the chat's last sample (+0x28) still plays (`sample_query` with 4: Miles'
  playing), `timeover.wav` (`chat.wav` if it failed to load) by `play_sample` 0x59A210 with the
  sound manager's +0x84 forced 1 for the call; the handle kept in +0x28. It is 920 ms (20 288
  frames at 22 050 Hz; 921 on the harness's clock), so each warning a second apart sounds; it
  plays also when the text is left out. A player's chat line plays `chat.wav` the same way
  (0x55391D).
- **The expiry box** (0x4087F3 to 0x40884D, survey §4): at the adventure manager's first message
  once `turn_timer_expired`: `message_box_call` with GENRLTXT 202 (two spaces after "expired."),
  style 1 (OK), centred, no picture, the timeout 15 000 (kept only in a network game; elsewhere
  the build's 15-s deadline, the time being out: survey §5), framed in the expired player's
  colours; at the deadline it closes by itself with 9999 (`dialog_default_proc` 0x4F0FC0's first
  test: no button pressed), the answer ignored; OK closes it sooner. Then `turn_timer_stop`
  (0x408835) and `next_player_turn` (0x408840) directly: End Turn's question (GENRLTXT 56, §5.1) is
  never asked; the procedure answers 0, the message that found the expiry not handled. The turn's
  end as at End Turn, then in a hot seat the next human's cover (§5.31) with the expired turn's
  last warnings still in the chat: no view draw aged them during the box, so those first drawn
  less than 20 s before the cover's draw stand over the covered view, its box and into the next
  turn, one leaving at each later draw (MCL-Q70): after a box left its 15 s eight of the nine at
  most (the cover's draw takes one), after an OK at once all nine.
- **The recordings** (as §5.31's; the duration index 0, 1 minute; part four, in
  `clients/map/to-record.toml` until part five):
  - `seat-clock` (83 000 ms): Red idle: each warning's line at the redraw after its due time and
    its `timeover.wav`, the lines leaving one per draw, the expiry box after 60 s and its own
    close 15 s later, Blue's cover with Red's last lines on it, Blue's OK 6 s after it
    (`NewWeek.wav` over: no wait), the lines leaving in Blue's turn.
  - `seat-clock-ok` (80 000 ms): the same, the expiry box's OK pressed at once (all nine lines on
    the cover), Blue's OK 2 s after its cover (the start at `NewWeek.wav`'s end).
  - `seat-clock-box` (61 000 ms): a box over the map from 45 s to 55 s, End Turn's question
    (`move_reminder`, a hero able to move; Escape) in place of a visit's: the lines written under
    it show at the first redraw after it, stamped then.
  - `seat-clock-walk` (62 000 ms): a 16-step walk at hero speed 1 from 57 300 across the last
    warnings (the walk's frames draw the lines; the box at the walk's end).
  - `seat-clock-two` (61 000 ms): a 2-minute turn's first warnings (1.5 minutes, 59 seconds).
  - **The harness**, beyond §5.31's: `Mem.chat`; the timeline's `<ms> warning <next>` (the poll's
    warning, the timer's +0xC after it) and `<ms> chat <n> <drawn> ...` (each line by its first
    draw, −1 before it), the live part's `[[chat]]` tables (`text` by its records, `values` the
    numbers the warning shows); `frames --sparse`, the screen dumped only where the state in
    memory or an input changed (the same timeline as 1 ms at a time; about 23 ms a step on a
    still map: an 83-s run 29 minutes); `capture/README.md`, "The turn's clock".
- **Seen (the recordings, part four)**, each twice alike:
  - **The schedule** (1 minute, the timer started at 0): the poll's warnings at 30 059 ("30
    seconds", 29 941 ms left), 50 039 ("9 seconds"), then 1 020 ms apart (the tick's 60-ms grid: a
    second rounds up to 17 ticks) to 58 199 ("1 second", 1 801 ms left, `next` 0 after it): nine
    after the first, 627 once, 628 for the rest, so the "every second" warnings drift 20 ms each.
    Each `timeover.wav` (921 ms) starts in the poll's millisecond on one channel, under a box too
    (`seat-clock-box`: 50 039 to 54 119 sound, nothing drawn); each line shows at the next view
    draw (the idle redraw on its 180-ms grid: 30 060, 50 040, 51 120, …, 58 320; the walk's
    frames, `seat-clock-walk`: 58 199 drawn at 58 200). A 2-minute turn (`seat-clock-two`): "1.5
    minutes" (630, 89 941 ms left) at 30 059, `next` 29 941; "59 seconds" at 60 059, `next`
    49 941 (to the 10-s point): the survey's table, each due point met at the tick after it.
  - **Their lifetime:** "30 seconds", first drawn at 30 060, leaves at 50 220 (50 040 was 19 980 ms
    after it); in Blue's turn after an OK at once (`seat-clock-ok`) each of the nine leaves at the
    first of Blue's redraws past its own 20 s (70 099 to 78 379, a second apart: Blue's redraws on a
    grid from its start, 66 319 + 180 k).
  - **The box over the map** (`seat-clock-box`): the five lines written under End Turn's question
    show in its release's millisecond (55 060), all stamped then, and that same draw removes "30
    seconds" (25 000 ms old); the idle redraw's grid starts again there (55 240, 56 320, …).
  - **The expiry:** the box at 60 001 (the first millisecond past the limit), GENRLTXT 202 at (240,
    204), 320 × 192, OK, no sample; a walk under way finishes first (`seat-clock-walk`: its last
    step at 60 300, the box at the walk's end at 60 500). Left alone it closes itself at 75 001
    (15 000 ms), the turn's end, Blue's cover and its box in that millisecond, the cover's draw
    taking one line (eight on the cover, `seat-clock`); its OK at 60 500 (released 60 560) gives
    the cover with all nine (`seat-clock-ok`).
  - **Blue's start ages the chat four times:** in `seat-clock` its millisecond (81 060) leaves
    four of the eight (four view draws in that millisecond, not read: §5.31 counts three builds
    by their `newday.wav`), then one per redraw (81 240 to 81 780); in `seat-clock-ok` none was
    old enough then. After an OK 2 000 ms into the cover the start waits for `NewWeek.wav`'s end (66 319 =
    the cover's 60 560 + 5 759), as §5.31 read.
- **Built (M5 T5 part five;** *provisional* names): `h3_map_view::clock` (`ClockArt`, the tables'
  `[map.clock]`: the 60-ms tick, a line's 20 s, the 20 entries, `timeover.wav`, a box's 15 s;
  `first`, `next` and `warning`, the survey's schedule and texts: the interval to the next warning
  is half the limit while more than half is left and the limit is above 2 minutes, not to half
  left, which matches the survey's table; 629 below 1.2 minutes, the f32's test not built;
  `tenths`, the f32's `%0.1f` in integers; `text` and `expired` through the catalogue's
  `map.clock.*` keys, GENRLTXT 54, 627 to 630 and 202, h3-ui's `%0.1f` a text the caller writes;
  `Chat`, `ChatLine`, `Warning`), `h3_map_view::timeline::clock` (the `Loop`'s `timer_start` at a
  covered start's `hand_start`, an uncovered human's `turn_proceed` or the loop's 0,
  `timer_stop` at every turn's end, `poll_timer` from `tick`, `chat_draw` at every `Loop::draw`,
  `expires` at the adventure manager's idle message and at a message a walk kept, `deadline` and
  `box_timeout`: a box opened with less than 15 s left closes itself 15 s on with its No, else its
  OK, one open at the end by its style; `Told::Expired`'s close stops the timer and calls
  `turn_change`); `Start::clock` (`TurnClock`: the limit, running at 0, the tick's phase, the
  host's time left, the chat carried, the sample's length, the expiry's box, `hosted`),
  `Draw::chat`, `live::Live::chat` (the scene draws the dialog's text 37 again after the view and
  its gems), `State::chat` and `warning` (the timeline's lines), `Sound::stepping` (the warning's
  sound is silent while the step sound loops: the two share category 0's sample, recorded,
  `seat-clock-walk`'s 58 199, MCL-Q77), `Loop::expire`, `chat`, `timer_at` and their `Replay`'s.
  In `h3-map-client`: `Painter::turn_clock` and `expiry_box`, `paint::STAGED_TICK` (59: the
  recordings poll at 59 modulo 60, the staging's last millisecond's tick; the harness does not
  write `tick_60ms_time`), `sequences`' samples with the step sound's loop (its loops 0). The five
  `seat-clock*` sequences in `sequences.toml`: every frame exact (212 frames, the frame check's
  `<id>-frames.txt`, both recordings alike) and every sample as recorded; Blue's start's four
  removals in its millisecond come out of the start's own draws (no extra draw built). **Play**
  (`hosted`): the session's system actor ends the turn; the window's tick sees the turn passed and
  gives the view the expiry (`Replay::expire`): the box open then closes as the session answered
  it (none asked of the host again), the expiry's box opens (its OK, or its 15 s), its close asks
  the End Turn that leaves the view; no other box gets a deadline (the session has none: a box
  opened late stays until the end, where the session answers it; the nearest to survey §5). The
  warnings come from the loop's own clock, its start placed by the session's time left
  (`GameClock`'s `turn`); the host's clock fed to the session is held from a turn's passing (End
  Turn or its time) to the next view's timer start after its cover (`play::Kept`, MCL-Q76; since
  E24 M5 T8, F4, R4-1, a lone human's next day in place too, to its own cover's), so
  the session and the view agree on the turn's end within the window's millisecond; the chat
  carried into the next human's view by each line's host time (MCL-Q70, built as the original);
  an End Turn the loop asks ahead of the clock (the expiry's box's own close, run ahead to) played
  once the clock reaches it. Checked under Xvfb (`play` on `seq-seat`'s map, `--duration 0`,
  idle after Red's cover's OK): "30 seconds", the nine every-second lines, the expiry's box at
  65 878 ms and its own close at 80 878, Blue's cover with Red's lines over it, Blue's clock held
  under its cover; every frame read back exact, as afresh and as the headless loop's (the expiry
  kept in `TurnClock::expiry` for it). *Differs:* play's next view opens with two draws in its 0
  (its first and its cover's), so a line more leaves there than the original's one (seven on
  Blue's cover after the box's 15 s, the original's eight).

### 5.33 A human's attack played live (M5 T6a)

T6 cut in four by the user at its start (2026-11-28): T6a a human's attack played live, T6b the
defended and the two humans' battles read and recorded, T6c those built (`MCL-STUB-3`, `CLT-STUB-5`),
T6d Auto Combat (`CLT-STUB-4`); the battle client's parts of T6c and T6d this lane's, in `cross-lane`
pull requests. MCL-Q75 answered (b): every battle pauses the hot seat's turn timer, no battle clock.

Read (MCL-Q47, a sub-agent's reading): `hero_move_loop` 0x407B80's end (0x4080E9 to 0x408153, and
0x40872B), `adventure_key_down` 0x408C40's step (0x40908D, 0x4090A9) and its Space (0x408E65),
`manager_run` 0x4B0C70's return, `adventure_battle` 0x4AD470's rest again (`mobilize_hero`,
`hero_select`'s test at 0x418113), `battle_end` 0x477905 and 0x4779B4 (the result's tune),
`play_music` 0x59ACB0's repeat test, `music_thread` 0x59A830 and `music_stop_fade` 0x59B080 again,
the writers of the adventure manager's +0x58.

- **Where the restart comes from (MCL-Q47):** not the battle's code. `manager_run` keeps the
  adventure manager (+0x34 = 2, so `adventure_manager_exit` does not run) and on the return sets it
  active again, the full update, `window_menu_set`, the mouse, the status window's kind 0 and the
  fade in, with no music. `adventure_battle`'s rest ends with `mobilize_hero(0, 0, 1)`, whose
  `hero_select` asks for nothing when the hero's terrain is +0x58's (0x418113); +0x58 is never reset
  (its writers: `town_select`, `hero_select`, `adventure_view_enter`, `hero_relocate`,
  `hero_move_step`). The battle runs inside the walk (a guard zone in `hero_move_step`,
  `after_step_guard_check` 0x48169D; a monster or guarded object returned by the last step and
  visited at 0x4080E9), and the walk's end asks for +0x58's track with no condition (0x408141 to
  0x408153; 0x40872B at case 7's end). The playing name then is the result's tune (`battle_end`:
  loop count 1), so `play_music` takes the request: `music_thread` fades the tune out (10 × 100 ms),
  opens the terrain's track at the place kept when the combat music began (0x59AAF7) and starts it
  (0x59AB2F) with its 900-ms fade in: it goes on where it stopped. The user heard it from its start on
  his PC, with the HD mod, but the game's own `MSS32.DLL` does not rewind (run at E24 M6 T9, `mssprobe music`: heard one
  second after the restart is the track's second after its place, sample for sample; MCL-Q78).
- **When:** after the map's fade in and the visit's rest (a wandering monster's dissolve, about
  1 330 ms after the fade's start in `battle-won`; a mine's boxes, closed), not at the tune's end.
  A guard zone, a monster attacked and a visit's guards (a mine, a bank) by a click's walk all
  restart. A key's step: a guard zone's battle (inside the step) is followed by the request at
  0x40908D; a monster attacked by the key is not (the request comes before the visit at 0x4090A9):
  the tune plays out, then silence (read, not observed). Space's visit (0x408E65) asks for no track.
  A lost battle's next hero or town on another terrain asks for that terrain's track first
  (`hero_select` 0x41811D, `town_select` 0x417AE8), the walk's request then a repeat; on the same
  terrain the walk's request brings it back.
- **The host** (part one; `h3_map_client::hot_seat`): from the `GameEvents` whose `BattleStarted`
  opens a battle with a human's side the host keeps that player's messages; `HotSeat::battle` gives a
  `GameSeat` fed with them (`opened`), `serve` is a host's pass (the seat's commands played as the
  player's with the seat's own numbers, which the in-process session only echoes: a record's
  `GameAccepted` numbers are two sequences; its queries answered from the battle's state by
  `h3_protocol::map::query`; the unowned side's turns played by the system actor with
  `h3_battle_ai::choose`, the all-seeing original's as `h3_sim::computer`'s, on the stream
  `StreamId::AGENT` of the game's seed, its first legal command if the engine refuses a choice; the
  computers' turns ended; the player's new messages handed over), `returned` drops the kept
  messages. During the battle the human's turn runs with battle commands only (no End Turn). A
  battle's `Snapshot` is numbered, not folded into the adventure view. `BattleEnded` tells no
  survivors (SRV-STUB-9), so at a human's battle's end the host sets that seat's view to the
  engine's projection. A win leaves the hero on its own tile and the monster gone; a loss takes the
  hero out of the view and its list; a win that reaches a level leaves the level-up open (only
  `Answer` legal). A battle against another player's hero, town or garrison (a computer's idle
  hero, another human's) is refused with an error naming T6c (`CLT-STUB-5`, `MCL-STUB-3`).
- **The clock (MCL-Q75 (b)):** play's host holds the clock it feeds the session (`play::Kept`) from
  the battle's hand-over (`Session::battle(now)`) to its return (`Session::returned(now)`): no timer
  runs (a 40-s battle moves a one-minute turn's expiry from 61 s to 101 s, the test's). The level-up
  after it is untimed by the session's own level-up hold, as the original's (E16 timer survey §6).
  The battle client shows no clock (`h3_view::game_record` reads no `GameClock`).
- *Provisional:* the names; the seat's numbers echoed as they come; the battle AI's stream; the
  kept messages from the battle's start to its return; the view set to the engine's at the end.
- **The window** (part two; `h3_map_view::timeline`, `h3_map_client::{window, battles}`): a battle of
  the viewer's in play is asked of the host where the record player hands a recorded one over (a
  walk's end with no find: the plain cut; a switch's battle shown whole) when the host has not
  given its result (`Loop::battle_asked`); the loop waits there. The window takes the seat
  (`Session::battle`, the clock held), hosts it in the battle client (`battles::host_game`:
  `Ground::load_game`, the host's pass before each of the element's passes and at most 10 ms
  apart, the sound lent as for a record's battle, keys reaching the battle, an unattended run's
  human side by the unattended presses), then reads the record again and lays the walk's or the
  answer's visit out from it (`fought_after`: the find whose fight it is, the hosted answer's
  reply laid out again, its fight apart) and gives the result (`Loop::add_battle` with
  `reach::Fought`): the finds, the host's answers and the switch under way updated, the loop run
  again from before the hand-over, a switch's battle closed in that millisecond
  (`Action::BattleClosed`). The map's clock goes on as if the battle took none (frames in the
  battle are the battle client's); the headless check keeps the results as host facts
  (`Hosted::battles`, `Start::add_battle`). Until its result a monster's battle is a fight with no
  result; a battle begun on the way is placed on the object of `BattleStarted`'s tile (the
  defender's, `Battled::tile`). The army shown after it is the seat's projected view's
  (`Session::army`, `Fight::army`: `BattleEnded` tells no survivors, SRV-STUB-9).
- **Which hand-over:** a monster attacked, a savage monster's zone entered and a monster's offer
  declined go through the switch (the fades; `battle_start` 0x462A20 fades every shown battle, so
  the zone's entry too: *provisional*, the record player keeps its plain cut there, §5.20); every
  answer's battle through the switch at its box's close, what follows by whether the battle's end
  took the object or the hero. A battle no find tells (an event's guards) goes by the plain cut,
  the map after it the record's as the timeline folds it (`MCL-STUB-9`). Pandora's Box's rewards
  after its guards are not shown (`MCL-STUB-10`). The guards' questions (a mine's, a dwelling's, a
  bank's, a guarded pile's) stay T4c's notices whose OK declines (`MCL-STUB-7`, T6e).
- **Checked** under Xvfb (`play --humans 0,1 --check`; each run on with a step, both End Turns and
  Red's day 2): a walk onto savage Peasants won (100, 6 and 124 frames read back exact), a guard
  zone's step won (98, 5, 125), a join offer declined and fought (116, 5, 118), a hero lost (the
  hero faded off, the second chosen; 98, 5, 124); play's record of the offer's game plays to its
  end in the record player (172 of 172 frames exact under `--check`); `drawn` 56 situations and
  the sequences, none other. An unattended battle runs in real time (15 to 20 s for 15 Peasants,
  about 60 s for a lost one against 40): a `--check` run allows for it.
- *Provisional* (part two): the zone's entry by the switch; every answer's battle by the switch;
  the clock held from the hand-over, not the walk; the army shown the last walked hero's.
- **The music and the loops at the return** (part three; `h3_map_view::timeline`, `h3_map_client::
  audio`): the walk's request is `Cue::Again` (the cues' `music-again`: the track of the music's
  terrain, +0x58's, asked with no condition), made by `Loop::music_again` where the visit's rest
  ends (`finish`, `visited`, a lost hero's next choice, a draw's monster dissolve). Whether it is
  due is settled at the switch (`asks_again`) by how the move began (`By::Walk` a click's walk,
  `By::Key` a key's step, `By::Space`): always after a click's walk; after a key's step only for a
  battle inside the step (a find on no tile of its own that is a monster's fight or question: a
  zone, a zone's offer declined); never after Space. A plain cut's return
  (`Player::take_back_cut`; the window tells a cut by `asked.switch` in play, `Replay::switched` in
  the record player) restarts the loops kept at the hand-over and asks for the map's last track at
  once. Before, `Player::take_back` asked for nothing (MCL-Q47's first answer): the tune played
  out, then silence until a choice or another terrain; a plain cut's loops silent until the next
  scan (`dwellings-guards-s1`: to 5 330 ms, the next day). The track comes back at its kept place,
  as the original's (MCL-Q78). `--cues` also logs `<ms> heard <track>` when the
  music heard changes (polled once per window turn), and play takes `--cues <file>` (one per view).
- **Checked** under Xvfb (SDL's disk audio; the map's ms): play's click onto the Peasants asks at
  6 779 (the fade in's end 6 259 and the 520-ms dissolve), Grass heard at 7 678; a key's step into
  the zone asks at 6 929; a key's step onto the Peasants asks none (the tune heard from 6 518,
  silence from 12 179); a lost battle with the next hero on grass asks at 6 779, on dirt the
  choice's `music Dirt` first and the request a repeat; a join offer declined by a key and by a
  click asks at 7 687 and 8 968. The record player: `battle-won` asks at 1 822 (heard 2 902),
  `battle-mine` at 2 836 as its last box closes (the loop again at the fade in's end, 1 913),
  `dwellings-guards-s1`'s two plain cuts at 1 653 and 3 605 (the loop back at volume 32),
  `rewards-stone-guard-s1`'s walk's cut at 1 552; every run's frames read back exact and the
  headless loop's changes the same. `battle-won`, `battle-mine` and `battle-retreat` (scripted, by
  keys) ask none, as recorded. `drawn` 56 situations and 124 sequences the same (its sound part
  compares no music or loops).
- *Provisional* (part three): which key's steps count as inside the step; a plain cut's request at
  once, not after its visit's rest; the cut's loops those kept at the hand-over, not a scan; play's
  `MCL-STUB-9` cuts as a click's walk (not exercised: no situation makes one).

### 5.34 The defended and the two humans' battles (M5 T6b)

Read (a sub-agent's reading): `adventure_battle` 0x4AD470's start (0x4AD470 to 0x4AD5EE), its shown
battle's tests (0x4AD69E to 0x4AD780), the cover (0x4AE194 to 0x4AE238), the setup (0x4AE238 to
0x4AE2F3), the level-ups (0x4AE2F8 to 0x4AE3A0, 0x4AE42A) and the end (0x4AE89A to 0x4AE99E);
`scenario_dialog_begin` 0x588330's human flags (0x5883A0 to 0x588545); the flags' other writers
(`adventure_manager_procedure` 0x408B9A to 0x408C1E, `next_player_turn` 0x4C72C0 to 0x4C7318);
`covered_view_new_week` 0x4CA840's head and tail (0x4CA840 to 0x4CA8A0, 0x4CA97C to 0x4CA9D9);
0x4C6FD0 whole; `battle_side_setup` 0x4639F0's side flags (0x463A90 to 0x463AF8);
`battle_controls_state` 0x4782D0 (0x4783C0 to 0x478580, 0x478625 to 0x478680); `stack_activation`'s
test (0x4655A8 to 0x4655F0); `battle_end` 0x477470's windows (0x477488 to 0x47749E, 0x47782C to
0x4779F9); the arguments of the battles of `town_visit` (0x4AB290 to 0x4AB338), `visit_mine`
(0x4A3B32), `visit_object`'s garrison (0x4A90C2) and `visit_dwelling` (0x4A1AD1).

- **"Here" in a hot seat:** a player record's +0xE2 is "human", +0xE1 "a human at this computer".
  `scenario_dialog_begin` sets both for every human colour in a game of type 3 (0x5883DD to
  0x5883FA) and, in the other types, for the local slot's colour only (`local_colour` 0x699554;
  0x588496, 0x5884AF). Their other writers are a network game's (around `ai_player_turn`, 0x408BB8 to
  0x408C07; `next_player_turn` 0x4C72F1; `adventure_battle` 0x4AD4CB and 0x4AE96B; the network
  sender) or a moment's (`covered_view_redraw`'s Blackout Computer). So in a hot seat every human is
  here: `player_id_is_human_here` answers as `player_id_is_human` does.
- **Who sees the cover:** after the battle without a human (0x4AD5EE), a shown battle tests
  (0x4AD6E9 to 0x4AD719) the attacker's owner (the attacking hero's +0x22, -1 without a hero) and the
  defender's owner (the argument) both 0 or more and the defender human; then a defender here jumps to
  0x4AE194, where an attacker here skips the cover (0x4AE1A5). The cover runs for a human defender
  here against a computer attacker (in a network game also against a human elsewhere); a neutral or
  computer defender gets none, and in a hot seat a human attacking a human gets none (no box, no
  cover, the battle at once). A defender human elsewhere takes the network branch (0x4AD71F:
  `viewing_player` and the defender kept in two globals, sub_4AEB50, not read).
  `covered_view_new_week` then does nothing with begin_humans 1 or less or in a network game
  (0x4CA843 to 0x4CA86D; `hand_over_enabled` always 1): so the box and the cover come only in a
  hot seat of two or more humans (counted at the start), a computer attacking a human; a game of one
  human against computers shows no "under attack" box.
- **The sequence:** `view_shown` 1 (0x4AE1B1); the sound manager's +0x84 set (`sound_flag_84_set` 0x4C6FD0,
  read whole: that store alone; the cover sets it again); the text (c_sprintf at 0x4AE21D: GENRLTXT 48 with
  `colour_player_name` of the defender's owner, then the kind's word); `covered_view_new_week(text,
  the defender's owner)` (0x4AE233). Inside it (§5.31's reading): the arrow, `covered_view` set, the
  status window's kind 0 (the current player a computer), so kind 5 under the cover (the other
  turn's panel: the attacker's crest and sand, inferred from §5.31), the music faded out,
  NewWeek.wav, the view covered (the shroud from (0, 0), empty lists, the quest log, the buttons'
  colours, the blank resource bar) and, the current player a computer, the AI shield over the
  minimap; the screen shown; `covered_view` cleared (0x4CA985) before the box: `message_box` style 1
  (OK), centred, the text, the defender's crest (picture type 10 with the colour), no timeout; then
  NewWeek.wav waited for (at most 4 000 ms) and the lists and the quest log drawn again, not shown
  (0x4CA9A4 to 0x4CA9D0). The cover first, the box over it. Neither `shown_player` nor the current
  player nor `viewing_player_bit` is written: the seat changes hands by the box alone. Then
  `battle_side_setup` (0x4AE27C) and the battle (its battle%02d.wav and combat theme, E17).
- **The kind's word:** the town argument first (49 "Town", 0x4AE1C5), else the defending hero (50
  "Hero", 0x4AE1D8), else 430 "garrison" (0x4AE1ED). From the callers: a siege passes the town
  whether a garrison hero, a visitor (the garrison merged into its army) or nobody defends
  (`town_visit` 0x4AB338): "Town"; a visitor with a garrison hero behind it is fought alone, without
  the town (0x4AB2B1): "Hero"; a hero on the map (`visit_hero` 0x4A2933; a boat's the same,
  inferred): "Hero"; a garrison (`visit_object`'s case 33, 0x4A90E5: its owner and army) and a guarded
  mine of a human's (`visit_mine` 0x4A3B52: the mine's owner and army): "garrison". A dwelling's
  guards are passed as nobody's (0x4A1AEB): no cover.
- **Two humans in one battle:** `battle_side_setup` keeps per side +0x54A4 (human, 0x463AA8) and
  +0x54A6 (human here, 0x463ABD), the side's player at +0x54A8. At each activation
  `battle_controls_state` sets the input flag +0x132B4 to 1 unless the acting side (+0x132C0) is a
  human elsewhere (0x478407 to 0x47844D): in a hot seat always 1, the mouse and keys take the acting
  stack's side. The panel then, for an acting side human here (0x478541), takes that player's colours
  (command 0x200, subtype 0xD, to cbar 2000 with the colour, 0x47856E), its Surrender, Retreat and
  spell book are the acting side's (its hero, a town's defender's limits, its cast); Auto Combat is
  disabled when both sides are human (+0x54A4 and +0x54A5, 0x47865C; at the panel's build
  0x46BB40); a computer's activation dims the panel (0x46BF90 at 0x4787F6). Nothing covers,
  announces or hands over between the sides' turns: `covered_view_new_week` has three callers
  (`next_player_turn`, `adventure_manager_start`, `adventure_battle`) and the panel's colour is the
  only change; `stack_activation`'s both-human test is a network game's (0x4655B6). A computer's
  attack: the defender plays its side the same way, the computer's stacks played by the AI.
- **The result window:** `battle_end` shows the winner's window when the winner's player is a human
  here (0x4778B1), else the loser's (0x477964: the side 1 - winner, 0x47749A), but not in a remote
  turn. A hot seat's human against human: always the winner's, a victory, whichever side won; the
  loser sees no window. A computer's attack: the defender's victory or defeat. The window's picture
  takes the viewing player's colours (`battle_result_dialog`, E17's reading): in a computer's turn
  of a hot seat `viewing_player` is the highest human colour (0x4CEA20), not always the defender
  (inferred).
- **The return:** after `manager_run`, the cursor (0, 1) shown (0x4AE302); the attacking hero's
  levels (0x4AE324), then the defending hero's (0x4AE42C outside a network game): a human here's
  hero answers the dialog, so the defender's level-up comes over the adventure screen that
  `manager_run`'s return drew, uncovered, in the computer's turn; then the outcomes (a defending hero
  lost: `hero_leave_game` with the view, the minimap and the list redrawn, 0x4AE80F, §5.23); then
  (0x4AE89D) `view_shown` and the current player put back (kept at 0x4AD6CB and 0x4AD6C6; no battle
  code writes the current player) and, the current player not human (0x4AE8B5): outside a network
  game `covered_view_redraw` (0x4AE8CD: the computer's turn's screen, covered only with Blackout
  Computer, else drawn with the shield), then `computer_turn_music` (0x4AE8D8: an AITheme, +0x84
  cleared) and the window menu disabled; a human current player gets the menu enabled and no track
  here (the walk's, §5.33). The hand-over cover does not come back: the computer's turn goes on in
  view of the defender. A town taken changes owner in `town_visit` after the return (0x4AB35C), on
  the computer's screen (inferred). `adventure_battle_shown` 0x699540 is set at 0x4AD6DA and cleared
  at 0x4AE915, read nowhere.
- **Candidate questions:** (1) a computer's turn in a hot seat is drawn for `viewing_player`, the
  highest human colour: after a defended battle with three humans or more the uncovered screen (the
  level-up, the loss, the rest of the computer's moves) and the result window's colours may be
  another human's, not the defender's (inferred; `viewing_player_bit` at a computer's turn not
  read); (2) begin_humans is the start's count: whether a hot seat left with one human still shows
  the cover (not read); (3) a guarded mine of a human's is announced as a "garrison"; (4) the
  defender's level-up and loss shown without any cover, a seat change with no hand-over back to
  the computer's covered turn (harmless: the cover only hides the map between humans).
- **The recordings** (hot seat, Red and Blue humans plus a computer that moves first, on a map
  where it reaches its target on day 1; `sound = true`): `defended-hero` (the computer's hero
  attacks Blue's hero: the cover's frame (shield, kind 5, blank bar), NewWeek.wav and the music's
  fade, the box's text and Blue's crest; the battle's panel in Blue's colours; the result window's
  colours; the return: the computer's screen, an AITheme); `defended-win-level` (Blue's hero wins and
  levels: the level-up over the uncovered map, whose view); `defended-town` (a town without a hero,
  lost: "Town", the new owner shown); `defended-visitor` (a visitor and a garrison hero: "Hero", no
  walls) and `defended-garrison` ("garrison") only if cheap; `human-vs-human` (Red attacks Blue's
  hero: no box, the panel's colours switching per stack, Auto Combat disabled, the winner's window
  alone, the walk's track at the return). The reading settles the combinations, the word's choice,
  the order and the absence of a cover between the sides' turns; the recordings settle the frames,
  the sounds and whose view and colours are shown.
- **Recorded (part two, a computer's attack on a hero; `clients/map/to-record.toml`):**
  `seat-defend-hero` (14 000 ms) and `seat-defend-level` (14 600 ms), Red and Blue humans, Tan the
  computer, Red the defender (Blue the last human shown and the highest colour), each twice the same
  (timeline, live part and samples byte for byte, every kept frame's pixels). Blue's End Turn at
  7 440; Tan's walk out of sight takes no time, so in **7 500** come the cover (the shroud, the AI
  shield over the minimap, the other turn's panel with Tan's crest, the blank resource bar, the
  buttons in Blue's colours: the last human's), NewWeek.wav (5 759 ms) and the box GENRLTXT 48
  "Red's Hero is under attack!" with **Red's** crest; `covered` is never shown and `shown` stays
  Blue. The box's OK at 7 700; at **11 760**, NewWeek.wav's wait ended, the lists and the quest log
  reach the screen (the reading's "drawn, not shown" is wrong: the recording wins) and BATTLE05
  plays; the battle at 12 010, its panel in **Red's** colours (the acting side's). The result
  window (Enter at 12 300) has a **Blue** frame, a defeat ("abandons your cause") or a victory:
  the viewing player's colours, the highest human's (candidate question 1 answered: MCL-Q79). The
  return (12 510 to 12 610) shows Blue's view with the shield; a hero lost fades (KILLFADE, 12 610;
  Tan's in the victory, 13 060). The level-up (key `1` at 12 800) opens at 12 610 over Blue's
  uncovered map in Tan's turn, its frame in **Red's** colours (the hero's owner), NWHEROLV. Then Tan's
  turn ends and Red's day-2 hand-over comes (13 130; 13 580): the cover, NewWeek and NewDay, the box
  with Red's crest. The music is not checked (a sound run keeps its volume at 0: no AITheme asked).
  Tan's choice of target needed care (it made for Blue's town unless Blue's hero was a danger to it).
- **Recorded (part two, a computer's attack on a town and a garrison):** `seat-defend-town` and
  `seat-defend-garrison` (17 200 ms each; the same inputs as the hero's, and Red's day-2 box's OK at
  12 800), each twice: the timelines and samples the same, the live parts and frames apart only by
  the water's palette phase at 0 (TRAPS, "A sequence's kept live part changes with each run"; the
  town's three runs, three phases). In 7 500 the cover and the box "Red's Town is under attack!" (a
  Fort's siege, no hero in the town) or "Red's garrison is under attack!" (a garrison object, class 33,
  of Red's with its army, in the only gap of a water barrier), Red's crest each. The siege (12 010)
  and the garrison's battle (no walls) are lost in the first round; the result window again in
  **Blue's** colours (MCL-Q79). The return (12 560) is Blue's view under the shield: the town taken
  lies outside Blue's sight, so its new owner shows only on Red's day-2 screen (16 860: the town
  with Tan's flag, Tan's hero at its gate, Red's town list one town; the garrison with Tan's flag).
  Before the siege the computer split its Archers into seven stacks (the original's computer: E31's).
  A visitor backed by a garrison hero ("Hero") was not recorded: the situation's `garrison_hero`
  writes only the status window's record, a real garrison hero needs the writer (the reading settles
  the word, 0x4AB2B1).
- **Recorded (part two, a human against a human):** `seat-human-hero` (2 800 ms; Red's Yog with 20
  Wights attacks Blue's Fiona with one Skeleton, no computer near), twice the same (timeline, live
  part, samples byte for byte, all 28 kept frames). The click on Blue's hero at 100 (the route ends in
  the attack's cross), the second at 300, the walk's two steps to 500; **no box and no cover**: the
  map fades out from 550, the battle whole at 750. The battle's first frame (before a stack acts)
  shows the panel in **Blue's** colours (the defender's: `seat-defend-hero`'s first was Red's, there
  the defender) with the spell book lit; then the log's frame is Red's on Red's turns and Blue's on
  Blue's (the acting side's), and on both sides' turns Auto Combat is disabled while Surrender and
  Retreat are enabled. Red wins without losses; only Red's result window shows ("A glorious
  victory!", in Red's colours, the viewing player's and the winner's alike; Enter at 1 000). Red's
  view fades in at 1 210, Blue's hero fades out from 1 310 (KILLFADE), Yog stays at the walk's end.
- **Recorded (a human's siege of a human's town):** `seat-human-town` (2 100 ms; Red's Fiona with
  10 Wraiths besieges Blue's town with a Fort and 2 Skeletons, Blue's hero far off), twice the same
  (timeline, samples, all 17 kept frames; the live parts apart by the water's palette phase alone).
  Clicks on the entrance at 100 and 300; no box or cover, the map fades from 400, the siege at 650;
  the panel's first frame again the defender's (Blue's) with Surrender, Retreat and the book lit,
  then the acting side's colours; Auto Combat disabled on every turn; Surrender greyed on Red's
  turns (an attacker cannot surrender), Surrender and Retreat on the garrison's (no hero). Red wins
  without losses; Red's result window alone (Enter at 1 000). Back on the map at 1 210 the town is
  Red's (its flags, the minimap, the town list); **no town screen opens** and Fiona stays beside
  the entrance, on (12, 13). Neither siege's town garrison was in the map file (the situation wrote
  it into the original's memory only; the writer already wrote a town's garrison, the situation
  passed none): written since T6c.
- **What T6c builds from these (`MCL-STUB-3`, `CLT-STUB-5`):** the record player's defended battle
  (a computer's attack in a record: the cover and box in the End Turn's millisecond or the
  computer's step, the battle switch, the result window in the viewing player's colours (MCL-Q79),
  the return to the computer's covered turn, a level-up then; play's once a computer takes its
  turns, `MCL-STUB-5`); one battle seat over both humans' sides (the panel built in the defender's
  colours, then the acting side's; Auto Combat off; Surrender and Retreat by the acting side's
  rights; the winner's window alone; no town screen after a capture). Needed first: a town's
  garrison in the writer (both sieges), the level-up's hero in the harness (TRAPS).
- *Provisional:* the names `sound_flag_84_set` (+0x84's meaning not read), `adventure_battle_shown`
  and `local_colour` (inferred: two of its 27 uses read).

### 5.35 The defended and the two humans' battles built (M5 T6c)

Built from §5.34's recordings; the six sequences are in `sequences.toml`, each `drawn` as recorded
with its listed gaps and its original's frames compared (`-frames.txt`).

- **The prerequisites.** A situation's town `garrison` is written into the map
  (`TownSpec::map_garrison`; a `[-1, 0]` slot empty; a count above 65 535 refused): the engine's
  sieges have their defenders. The harness's level-up in another player's turn names the battle's
  winning hero (TRAPS); `seat-defend-level`'s three level-ups say Red's Yog (96), level 2.
- **One battle seat over both humans** (`CLT-STUB-5` lifted): `h3-battle-client`'s
  `GameSeat::both` reads the other human's turns, acceptances and refusals into the attacker's
  record (`receive_other`; `ToHost::Command` and `Query` carry the `side`); `Remote`'s `humans`,
  `acting`, `turn_opening`; the computer's choice and each turn's own view follow the acting side.
  The battle fades in as built before its first activation (`before_first_turn`): the defender's
  colours, the book lit, for a player's defender only. Play's host keeps one battle for both
  humans and plays each command as its side's player's.
- **The map's side of a player's defeat.** `engine::visits`'s `Told::Fight` tells a beaten
  defending hero and a captured town (the `HERO` class); `timeline.rs`'s `Defender` and
  `AfterBattle::Beaten` (the KILLFADE dissolve of the hero-lost kind, no next hero picked, then the
  minimap and lists) and `Captured` (the flags, list and minimap at the fade-in's end); a player's
  side shows no attack picture; the walking hero leaves its last node; the map's return clears the
  hint and keeps the palettes cycling through the battle's fade-in. A draw against a player's side
  leaves the defender drawn (`MCL-STUB-12`).
- **The record player's defended battle** (`MCL-STUB-3` lifted): `engine/played.rs`'s `Defended`
  (read before any of Red's answers), `timeline/defend.rs` (the cover, the box "%s's %s is under
  attack!" from `map.turn.under-attack`, the wait, the switch, the return to the computer's covered
  turn, the level-ups, the beaten hero's dissolve; the attacker put back on its tile at the battle's
  start), the lists drawn over the cover, the result window in the highest human's colours
  (`Ground::view_as`, MCL-Q79 (a)). A hot seat whose live part hands the seat over takes its start,
  turns and the computer's walks from the recording; the record gives Red's walks and visits and
  the battle Red defends. The computer's attack is plain script commands of its player (the engine
  unchanged), its army split as the original's (`army split`). Play's defended battle stays
  refused (`MCL-STUB-13`) until computers take turns (`MCL-STUB-5`).
- **Left as listed differences:** the palette's first step after a return (MCL-Q81) and the water
  after it, which follows the phase at 0; the `walk` group at a hot seat's start and after unseen
  moves (MCL-Q82; the End Turn button under the hand-over cover, listed with it, was ours: drawn
  disabled since E24 M5 T8, F4, R4-3); Auto Combat enabled in the
  original's defended battles, greyed in ours because a scripted computer is recorded as human
  (MCL-Q83); the battlefield's obstacles (MCL-Q49); the walk's reveal from its first step (MCL-Q39).

### 5.36 Auto Combat in play (M5 T6d)

Kept whole by the user at its start (2026-12-01). No new reading: the original's Auto Combat is
E17's (`docs/epics/E17-design.md` §7.22 the switch, the panel and the stop, §12.18 the hero's
cast under Combat Auto Spells, §12.19 the question and the offer), which the battle client builds
for a battle fought in-process (`h3_battle_client::live::Live`); a hot seat's battle is that
original's combat screen too (one human's side against a monster's, guards' or a neutral's;
both sides human, the button disabled, 0x46BB40, §5.34).

- **Who decides** (`CLT-STUB-4` lifted): the host, which holds the battle's state; the battle
  client keeps its switches and stops as for a battle fought here (`h3_view::auto`: the switch
  on a human's waiting turn, any key or press stopping it as the next turn starts, the panel
  dimmed with the button selected, the stack's box, the hero's cast once a turn) and only carries
  the requests. `h3-battle-client` (cross-lane, the user's consent of 2026-11-28): `Remote::
  takes_auto` (a host's seat of one human; a server's seat and a seat over two humans not:
  their button disabled as before), `Remote::auto` (`ToHost::Auto { seq, side, cast }`),
  `question`, `reply` (`ToHost::Answer { seq, side, ok }`), `GameSeat::ask`; `Battle::
  auto_request`: once the clock reaches a served turn's start, once a turn (`decided`), Auto
  Combat playing it hands it to the host, the turn the seat's no longer (no command of its own,
  the mouse's and the unattended presses' none), its hero's cast asked first once a turn
  (`cast_asked`, Combat Auto Spells in the client's profile only on a turn it plays, CLT-Q62);
  a turn it does not play waits for the human (`auto_on` false there: the press is that
  turn's). The switch's own turn goes at once (`hand_over`). The question's box opens over the
  seat's battle from `Remote::question` (`open_question`, the turn's own view for its text), its
  answer sent back (`Battle::answer`).
- **The host** (`h3_map_client::hot_seat`): `ToHost::Auto` asks the original's computer as of a
  human's side (`h3_battle_ai::Decision::human`, as `Live`'s): the hero's cast first when asked
  (none: the hero cast this round, cannot or decides not to), then the retreat test, whose yes
  asks the human the question while the battle may (`Fight::may_ask`, the original's
  +0x1402F, once a battle), else the stack's action; played as the player's battle command with
  the seat's number (`auto_played`). `ToHost::Answer`: the question's Cancel clears `may_ask`
  and plays the action; its OK the computer's leaving (`Decision::leaving`: the Retreat, or the
  offer asked in turn); the offer's OK the Surrender, its Cancel the Retreat.
- **A game's battle asks no question yet:** `h3_game` builds every battle with the default retreat
  facts (`ADV-STUB-9`, the adventure lane's: no hero worth keeping, no tavern), so the
  computer's retreat test never says yes for a game's side; the host's question and the seat's
  box are built and tested with the yes put in by hand, and come in play with that stub's lift.
- *Provisional* (agent decisions): the computer seeing the whole battle (`Sight::AllSeeing`, the
  original's, as the unowned side's since T6a; the battle client's window defaults to the fair
  sight) and drawing from the unowned side's stream (`StreamId::AGENT`); a choice the engine
  refuses replaced by the player's first legal battle command it takes (none expected: the
  choices are checked); the action's events taken at the battle's next pass after the host
  played it (the seat's turns' rule since E17 M5 T6b1), so the turn's waiting outline may show
  for that pass (at most `SERVE_MS`, 10 ms) where the original's computer acts in the same
  millisecond; the battle behind the question's box idles at its end as a served turn does,
  where `Live` holds it (`Growing::hold`); a stop pressed in the millisecond a turn starts,
  after the pass handed that turn over, comes a turn later.
- **Checked** under Xvfb (`play` on `seq-battle-won`'s map, both humans, attended: Red's cover's
  OK, a key's step north onto the 15 Peasants, A held 0.3 s on Red's first turn and nothing
  more): the panel dimmed with Auto Combat selected, the host's computer playing Red's Archers to
  the victory (676 battle frames, the result window, its OK), no refusal; play's record of it
  plays to its end in the record player's window (`--check 60`: 313 of 313 frames read back
  exact, the battle closed). Tests: the seat's requests and question (`h3-battle-client`'s
  `game_seat` tests: the host's requests to the end with one question answered; the battle over a
  host's seat handing its turns over until a press, the stop's turn then the human's; the
  element's unattended `--auto` presses), the host's (`hot_seat`: a battle won under Auto Combat,
  the record the seat's; the question's Cancel and OK with the host's yes put in by hand).

### 5.37 The guards' fights in play (M5 T6e)

T6e cut in three by the user at its start (2026-12-01): T6e1 the guards' questions asked in play and
an OK that fights; T6e2 each object's boxes and flag after the battle (Pandora's Box's rewards,
`MCL-STUB-10`) and an event's guards told as a find (`MCL-STUB-9`); T6e3 the record player's walks'
and answers' battles by the switch as play's, the sequences `drawn`, each kind played in a
hot-seat game under Xvfb. No new reading for T6e1: the boxes are the record player's (§5.4's
table, §5.21's mine), their facts the engine's offer.

- **The questions** (T6e1; `engine::visits::opened`, *provisional*; `MCL-STUB-7` narrowed, no notice
  of a fight now: `Notice::Battle` and its text gone): the engine's offer held open after the walk
  is asked as the original's box, its OK and Cancel the host's (§5.27's path). A mine's
  `Fight {}` ADVEVENT 84 (`Ask::Mine`); a creature bank's ADVEVENT 32 with its kind's name, the
  subclass (`Ask::Bank`); Dragon Utopia's ADVEVENT 47 (`Ask::Utopia`, new: its status window
  chosen as a bank's, not read); a search kind's `Search {}` its class's first text
  (`Ask::Search`: the Derelict Ship's, the Crypt's, the Shipwreck's; before, no question and the
  hero held); a dwelling's `Guarded { creature, count_word }` GENRLTXT 422 (`Ask::Guarded`: the
  creature numbered by `engine::Creatures::decision` in `paint::live_walks`, the count the word's
  first count; a class-20 dwelling named by CrGen4, `several`, which table 422's name comes from not
  read); every other object's `Fight {}` (a guarded pile's, scroll's, artifact's) the map's text
  (`Ask::Text`, filled by `paint::guards_ask` from the map file as Pandora's: MCL-Q62), else a
  guarded artifact's GENRLTXT 421 with the map's first stack (MCL-Q84: the offer names none).
- **The OK fights** (`window::wire_answer`): an offer's OK its acceptance, its Cancel its refusal,
  as every asked offer's; the engine opens the battle in the answer's events, so the visit laid
  out again gives the OK's reply the battle (`paint::answer_fight`, §5.33): its switch at the box's
  close, hosted by the host's battle seat (Auto Combat as §5.36), its result the host's. The
  aftermath is a monster's until T6e2 (`MCL-STUB-10`: no box, no flag after the battle).
- **Not built:** another player's guarded mine's question (ADVEVENT 187: `opened` has no owner;
  in play no mine keeps guards while Leave Guards is a notice closed without any) asks as a neutral
  one's (built at T6e2: below); a random dwelling's guards (216 to 218 as the view loads them)
  named by nothing.
- **Checked** (T6e1): the tests (the view's question per kind and decision, numbered, none a notice;
  a mine's question live, open, then answered by its OK with the battle its OK's; each of a mine's,
  a dwelling's, a creature bank's and a guarded pile's questions played through the host:
  `wire_answer`'s OK, the battle through the host's seat to its end, the record laid out again as
  its question answered by its OK and the battle won); `h3-map-view`'s coverage 100 % (no region
  missed). Under Xvfb (`play --humans 0 --check 100`, one key's step north, Enter, A): a neutral
  abandoned mine's ADVEVENT 84 box, its OK, the battle hosted under Auto Combat and won (232
  frames), the level-up it reaches after it; a guarded pile's question in the map's own text, its
  OK, the battle won, the pile taken. Every frame read back exact and as afresh, but **one change
  not as the headless loop's** at the answer's battle's close (the switch's `ended` false shown,
  true headless, in that millisecond), as for a monster's join offer declined and fought on the
  same build (T6a's path, reported exact at T6a): not T6e1's, left for T6e3's `--check` runs.

T6e2 (one worker; no new reading: each object's rest is its plain visit's or §5.21's mine's, the
engine's facts after the battle):

- **The rest after the battle** (`engine::visits::Spoils`, `spoils`, *provisional*; `MCL-STUB-10`
  lifted): an answer's battle against an object's guards ends as a mine's (`AfterBattle::of_guards`,
  `paint::answer_fight` by the object's class: a monster's offers keep `of_fight`): won, the
  answer's rest; else the hero gone or nothing. The rest by class from the record's events after
  the battle's own part (`rest_at`: `BattleEnded` and the adventure's part, then the winner's
  hero changes, raised creatures and levels; the engine gives the rest after the winner's levels,
  GAM-DEC-007): a mine's ADVEVENT 85 and MINEEVNT boxes and its flag (`Painter::mine_beaten`, the
  record player's own); a creature bank's, Dragon Utopia's or a search kind's ADVEVENT 34 with its
  reward (`finds::bank_won`: the creatures, the artifacts by ADVEVENT 45, the resources gained,
  listed as the hints' lists, their pictures; the guards named by the word for creatures,
  **MCL-Q85**: the strongest guard by AI value is no fact of the view; the list's helpers not read),
  what it gives the panels; a guarded pile's kind 6 (`Answer::found`, new) and an artifact's box,
  what they give, the object taken with a pickup's sound (`visit_resource_pile` 0x4A4BE0 is the
  guarded pile's handler; the artifact's rest *provisional*, `visit_guarded_artifact` 0x49F070's not
  read); a scroll taken alone (the record player's); a dwelling's flag, its hire the engine's next
  decision (a notice in play, `MCL-STUB-7`; the reply's `then` from `window::fought_after`);
  Pandora's Box's rewards, the question's own reply (`grant_rewards` without the map's text: its
  rewards the battle's rest's, not the battle's experience or spell points). The flag is the
  reply's, raised past its boxes, no longer the find's before the question.
- **The order** (`timeline::After::Rest`, `Loop::rest_after`): the winner's level-ups first, then
  the answer's boxes, flag and object (`adventure_battle` 0x4AE324 gives a human's levels before it
  returns to the handler, §5.21; before, the boxes came first). Live, the engine holds the rest
  until the levels are answered: the window lays the battle's rest out again after the last
  hosted level-up (`fought_after` again, `Start::add_rest`, `Loop::add_rest`, `Replay::add_rest`:
  the host's answer, the switch's rest and the rest waiting take it); `engine::played` gives a
  visit's battle the batches of its level-ups' answers (their events, flag and levels the visit's).
- **An event's guards** (`MCL-STUB-9` lifted; `visits::fighting`): live, an event's battle (its
  guards fight at once, no question) is a find's fight on its own tile, ended or not: the switch,
  the battle hosted, the hero's aftermath as a monster's (nothing drawn attacking, nothing taken
  off: an event shows none); its rewards after it not told, as an unguarded event's
  (**`MCL-STUB-14`**, new). The record player's events stay its plain cut (T6e3).
- **Another player's mine** (`asks::Ask::MineOwned`, ADVEVENT 187; `visits::owned`): its guards'
  question by the view's flag on the tile (the offer names no owner).
- **The battle's close at its hand-over** (T6e1's difference): a late window showed the latest
  change due (`window`'s "a later one shown instead") past a battle asked of the host, so the
  switch's battle whole was shown open in the millisecond whose headless state, given the host's
  close there, has it closed. Now no change at or past an asked battle's hand-over is shown before
  it is hosted. Checked under Xvfb: a monster's join declined and fought, 494 of 494 changes as the
  headless loop's (T6e1: 492 of 493); the abandoned mine's OK under Auto Combat, its level-up's
  offer clicked, then ADVEVENT 85's box, MINEEVNT's and the flag (the rest laid out again after the
  level), 294 of 294, every frame read back exact.
- *Provisional:* the rest's boundary in the batch; a bank's box's text and list; the artifact's
  take as a plain pickup's; the event's aftermath; the levels before the rest for Pandora's Box too
  (its rewards' own experience may reach levels the original shows after its boxes).

T6e3 (one worker; no new reading: the switch is §5.21's, the rest §5.37's T6e2 part):

- **The record player's battles by the switch, as play's** (design §5.33: `battle_start` 0x462A20
  fades every shown battle; §5.20's plain cut was no reading). A record holds no offer (its
  `OfferOpened` names no kind), so a guards' question whose OK began the visit's battle is play's
  by the object's class (`engine::visits::told`'s `guards_asked`, *provisional*): a creature
  bank's, Dragon Utopia's, a search kind's, a dwelling's (`Ask::Guarded`: its guards the battle's
  first snapshot's defender, `engine::Battled::guards`, the first stack's creature numbered and
  the whole count read as its word's first count) and every other object's (`Ask::Text`, the
  map's text by `paint::guards_ask`); Pandora's Box's its own question (its rewards the battle's
  rest's); a mine's its own (`Told::Guarded`, ADVEVENT 187 for another player's by the view's
  flag). Their OK's reply (none of Part A's: a placeholder with the record's gain), its fight and
  its rest are play's (`paint::answer_fight`, `Painter::spoiled`). An event's guards' battle is a
  fight on its tile (`visits::shown`), a savage monster's zone entered a fight placed on the
  fought monster where the walk stopped (`paint::placed`), each by the switch: a walk's battle a
  find's switch hands over is no plain cut at the walk's end (`Loop::fights_here`, live or not);
  a record's monster's and event's fight is from beside as the engine's walk says
  (`Placed::beside`, as play's). A plain cut is left only for a battle no find tells (another
  player's garrison attacked, as in play).
- **Pandora's Box taken after its guards** (found under Xvfb): live, the answer's own events hold
  no removal (its battle's rest does), so the Box stayed drawn after its rewards; now its rest
  takes it with a pickup's sound, as its unguarded opening and the record player's (Part A's
  reply).
- **Not built:** a record's guards' question declined (**`MCL-STUB-15`**, new: no battle, so no
  dwelling's guards; the record names no offer); the record player asks no monster's question
  (a join or a flight: no offer in the record), so a declined offer's battle is the monster's
  attack from beside, by the switch.
- **The mine's box** (T6e2's note): MINEEVNT record 7's text over a wood picture is MCL-Q48's
  meanwhile (type 7, which `resour82.def`'s 7 frames lack, drawn as frame 0 by the DEF item's
  fallback, 0x456940); added to MCL-Q48.
- **Checked:** the tests (a record's guards' question per class as play's; a real session's
  Monastery guards by the battle's snapshot, Monks; play's and the record player's question of
  each kind the same, their spoils; an event's fight on its tile); `drawn`: 56 situations and
  every sequence as recorded (nothing recorded again). Under Xvfb (`play --humans 0 --check`, a
  key's step north, Enter, Auto Combat by A, Enter for each box): a mine's, a dwelling's (its
  hire's notice after the flag), an Imp Cache's (ADVEVENT 34: 3 Mercury, 1 500 gold), a guarded
  pile's, Pandora's Box's (its map text, the battle, the rewards' box, the Box taken), an event's
  and a guarded artifact's battles hosted and won, every frame read back exact and every change
  the headless loop's; each run's record played to its end by `h3-map-view record` (the battle by
  the switch) and by `window --record --check` (every frame read back exact, every change the headless loop's).

### 5.38 A whole game by a script (M5 T7a)

The user's cut of T7 at its start (2026-12-01): **T7a** the two-human game headless by a script
(this), **T7b** the same game in the window by hand (from the shell's Begin if it hosts play by
then, else from `h3-map-view play`); the shell's move into its own crate is the client lane's, done
first and beside them (its inbox); the game played to **day 8** (each human's turns of days 1 to
8). *Provisional* below unless the user decided it.

- **The script** (`h3_map_client::script`): a human's command a line, played through the hosted
  session as play plays it (`HotSeat::play`, `HotSeat::end_turn`): an adventure replay's command
  line (`h3_files::adventure::parse_command`; the player the setup's index), or one of two lines
  of the player's own, `<player> to <hero> <x,y,z>` (the walk a click on the tile gives: the
  engine's path of today's reach, `GameQuery::Moves`, as play's click, §5.26) and `<player> auto`
  (its battle by Auto Combat, the host playing each turn as the panel's switch asks it, §5.36, the
  hero's cast asked first as Combat Auto Spells' first run sets it, a question's Cancel); `#` a
  comment. A line's player must be the human whose turn runs; the engine's refusal is a line's
  outcome and the game goes on. The system actor's lines are refused: the computers' End Turns,
  the unowned battle side's turns and the clock's are the host's. **A battle** (a walk's or an
  answer's) is played through the battle client's seat as the window plays it (`HotSeat::battle`,
  `HotSeat::serve`): while the host holds it only its humans' battle lines play (`<player> battle
  <command>`, the player the side's that acts; `HotSeat::fighters`) or Auto Combat's; at its end
  it is handed back. `script::Run` steps a script line by line (a battle's seat kept between
  lines). `h3-map-view play <map> --script <file>` plays it, a line for each.
- **The game's replay** (`HotSeat::replay`, `play --replay <file>`): the session's journal (every
  command it accepted, with its actor: the humans', the computers' End Turns, the unowned side's
  and the clock's system commands) over the map file, the seed, the difficulty and the players'
  choices of the game begun, its day and state hash: an adventure replay that `h3 adventure
  verify` checks and `h3-server record` records.
- **The game** (`clients/map/games/judgement-day.txt`): the shipped `Judgement Day.h3m` (36 × 36,
  one level; Red and Blue the humans, Purple the computer's, never met), seed 0, unlimited turns.
  103 lines: the finds, mines and dwellings within reach (each human's flagged by the other too,
  creatures joining and hired), chests' gold, an Idol of Fortune, a key's step into the town
  refused, Space's revisit of a dwelling (its question, then its hire window closed), Blue's
  Griffins (a monster zone's walk) by Auto Combat on day 4, Red's hero attacking Blue's on day 8
  (the two humans' battle, 24 lines of each side's commands, the attacker winning: Blue has no hero
  left). Report: `103 lines: 118 commands accepted, 1 refused, 2 battles; day 8`; replay 138
  commands. The lines were written with a scratch policy's help (the nearest find, mine, dwelling
  or monster in today's reach through the same `script::Run`, the answers' first acceptance; from
  day 7 the heroes toward each other, the host's knowledge choosing the target) and edited by hand
  (the refused step, the revisit); the policy is not kept. A test plays the game where the
  installation's copy is (skipped without it, as on CI): its report, its replay verified, each
  human's record read by the record player's reader.
- **Checked:** `h3 adventure verify` of the replay (ok, day 8, the final hash
  0x11570cd944fee196); `h3-server record` of it gives each human's record as the hot seat's, but
  the refused step's `GameRejected` (only the hot seat's) and the commands' numbers (the host's one
  sequence, the server's per player); both records played to their end by `h3-map-view record`.
  Each seat's folded view against the engine's projection after every line out of a battle: the
  differences are the server's registered stubs only (a hero sighted without a reveal
  `SRV-STUB-3`, an open offer's view `SRV-STUB-5`, the mana a new day restores `SRV-STUB-6`,
  joined creatures `SRV-STUB-9`, a flagged mine's production `SRV-STUB-10`): for T7b to watch on
  screen (the army panel after a hire, the other human's hero when it comes into sight).
- **Gap placed:** the record player of the defender's record (Blue's) shows no battle of Red's
  attack: it hands over the viewer's walks' and answers' battles only, the other human's turn
  passing as a computer's, and the beaten hero is gone at Blue's next start; play shows it (§5.34).
  **`MCL-STUB-16`** (new).

### 5.39 The whole game by hand in the window (M5 T7b)

Kept whole by the user at its start (2026-12-01); from `h3-map-view play` (the shell's Begin does
not host play yet: the client lane's move, PR #1290, then "Begin calls play"). *Provisional* below
unless the user decided it.

- **The game re-made** (the user's choice, asked at the start): in play a dwelling's recruit
  question and its hire window are still M7's notice (`MCL-STUB-7`), whose OK declines the offer,
  so T7a's hires could not be played by hand. `judgement-day.txt` declines every dwelling's offer
  (dwellings still flagged); the armies changed, so the day-4 Auto Combat (still won, 17 turns)
  and the day-8 battle's lines were made again (a plain player's: shoot, strike, else walk toward
  the nearest enemy; 14 lines, the attacker winning). Report `88 lines: 103 commands accepted, 1
  refused, 2 battles; day 8`; replay 128 commands, final hash 0x4848a783813540f6. Lost: the hires
  (`SRV-STUB-9`'s army panel after a hire could not be watched).
- **Play's battles by hand under `--check`** (`play --by-hand`): an unattended run's battle
  presses its humans' commands itself 400 ms into each turn (the battle client's presser, E17 M5
  T2b), so no hand could play one. With `--by-hand` play hosts its live battles as an attended
  run's (`battles::Run::by_hand`: no presses, the keys the battle's own) while the map's frames
  are still read back and the run still ends at its seconds. The record player's battles keep the
  presses.
- **The input** (`clients/capture/h3play.py`, the runbook "A game by hand in play"): a command file
  of clicks, keys and waits, the script's lines as the plan; the points from the view centred on
  the selected hero (its tile at (304, 280)), the boxes' and the battle's from their layouts, the
  battle's commands' points from `h3_view::mouse::click` over the battle as the engine left it
  (a scratch planner, not kept). Kept: `clients/map/games/judgement-day.window.txt` (483 lines).
- **Checked:** the window's replay is the script's byte for byte (`h3 adventure verify`: ok, day
  8, 0x4848a783813540f6); each of the 16 views' frames read back exact, made afresh the same and
  every change the headless loop's, both humans' records the headless script's byte for byte; the
  run played again from the file alone (its waits: a walk 0.6 s a step and 2 s, a battle command
  15 s, Auto Combat's button and the result window `await`ed). The records: both played to their
  end by `h3-map-view record`.
- **Found in the window** (what the script did not see):
  - A path that turns back beside its start (Red's day 1: the gems north of the Gnoll Hut's
    entrance, the engine's path east then north-west) showed no path at the click: `chain`
    orders a path's arrows by neighbours and finds two. **Fixed:** the engine's reach keeps its
    order (`timeline::in_order`), and since T8 (§5.40, R2-3) a path kept through another
    choice too; the start's paths keep `chain`.
  - A treasure chest stayed drawn after its gold was taken: the engine takes it at the walk's end,
    before its choice opens, and play took the object only from the answer's events. **Fixed:**
    the visit's own events too (`paint::as_recorded`).
  - The Idols of Fortune and the Mercenary Camp tell nothing (no box; the Camp's Attack on the
    panel only at the next view; the hint "not visited"): **`MCL-STUB-17`** (narrowed at T8 to the
    boxes, §5.40: the panels follow the engine at once).
  - Tiles a walk reveals show the map file's objects until the next view: a random monster as
    its placeholder ("MON 3"), the Griffins Blue beat on day 4 still in Red's day-6 view; the
    engine's reveal names the objects: **`MCL-STUB-18`** (narrowed at T8 to the random objects'
    pictures, §5.40).
  - The other human's hero two tiles away is not drawn (Blue's day 7, Red's day 8, at the start
    and after a walk): `SRV-STUB-3` as T7a's fold found, seen.
  - Blue's day 8, its hero beaten in Red's turn: the cover came and went with no "Blue's turn."
    box (GENRLTXT 14), straight to the week's box; every other turn showed it. Read and fixed at
    T8 (§5.40).

### 5.40 M5's closure (M5 T8)

Kept whole by the user at its start (2026-12-01): the box T7b found, six fresh reviewers one area
at a time, their findings fixed or asked, M5's review list; the user's checkpoint (the list and the
hand test) waits for the client lane's "Begin calls play" (the user, at T8's start), so the hand
test starts from the shell's Begin. *Provisional* below unless the user decided it.

- **A live view's input is the player's alone.** T7b's Blue on day 8 (week 2's first day) saw its
  cover with no box. Not the beaten hero: a live view is set up as a record's (`paint::for_live`
  through `for_played`), whose director (`h3_map_view::director`, E24 M4 T4c) answers every box
  the record's start opens with Enter when no command answers it: the new week's message at
  402 ms (press) and 462 ms (release). In play the hot seat's cover box opens first
  (`Painter::play_seat`), so that Enter closed "Blue's turn." (Red's day 8 too: T7b's file pressed
  Return once more there, closing the week's box, and its next Return fell on the map). Read with
  the window's own report (`--check`'s headless loop agreed with the window: the director's input
  is the replay's) and a scratch build printing the box's closes. **Fixed:** `for_live` drops the
  director's input (a live view's record since its last leave holds none of the viewer's
  commands, so the only input it made was such an answer; `live_after` no longer waits for it
  either). The test `a_week_s_first_view_keeps_its_cover_s_box_for_the_player` (Blue's day-8 view
  on the shipped map; skipped without the installation) fails without it.
  `judgement-day.window.txt` presses Return for Blue's day-8 cover box (one line).
- **F1, R1-1:** a timed turn that ran out with the viewer's next turn running (one human against
  computers, a hot seat down to one) passed unseen, and the next End Turn ended a second turn:
  the view asked whose turn ran, not which. Each seat counts its own turns' starts
  (`Seat::turns`), each view the one it shows: its tick sees the turn passed (the expiry's box),
  its End Turn then leaves the view without ending the next turn, left where it stood before its
  time ran out, so that the next view lays out the next day's start as a hand-over's does
  (*provisional*: the timeline keeps one expiry a view, so not the next day in place). Corrected at
  E24 M6 T8 (design-m6 §6.52) for one human against computers: the next day in place. Test
  `a_turn_run_out_with_one_human_is_followed_by_its_next_day_in_place`.
- **F1, R1-2:** a two humans' battle won by the defender with a level-up ended play (no human
  "in turn"). `HotSeat::turn` gives first the human whose level-up holds the game
  (`waiting_for`, GAM-DEC-002), as a script answers it; play answers it at the battle's return
  with the engine's default (`HotSeat::answer_default`), a line in play's report, where the
  original asks it over the attacker's view (*provisional*, a stub proposed). Tests
  `a_defender_s_level_up_after_two_humans_battle_is_its_turn_to_answer`,
  `a_defender_s_level_up_in_the_attacker_s_view_is_answered_by_default`.
- **F1, R1-3:** a human's attack on a computer colour's hero, town or garrison is played (it ended
  play): the host plays the computer's side with the original's battle AI as that player's
  commands (`HotSeat::sides`), and a computer's open decision (its hero's level-up) is answered
  with the engine's default before its End Turn (`HotSeat::computers`); `MCL-STUB-13` narrowed to
  a computer's attack on a human. Test
  `a_human_s_attack_on_a_computer_is_played_and_its_level_up_answered`.
- **F1, R2-6:** a view's command is its seat's: `HotSeat::play` takes the player and refuses any
  but the human in turn; the window gives each walk, answer and revisit the host's clock, read
  first as End Turn's, and a turn whose time ran out refuses the command there (the expiry's box
  next).
- **F1, R1-4, R1-5, R1-9:** `play --records` and `--replay` write the game so far when play stops
  with an error too, their lines after the error's; `HotSeat::since` reads the seat's frames kept
  decoded, no longer the record's text written and parsed again (every test's views check
  compares the two); the turn's limit from `hot_seat::clock`, a computer defeated as the next
  human's view has it no turn between (the cover's buttons), `play --turns` stopped once no
  human's turn runs.
- **F2, R2-3:** the path T7b's click shows in the engine's order (a path turning back beside its
  start) was lost when another hero or a town was chosen and this hero chosen back: the loop kept
  it in memory's order and made it again by `chain`. It is kept in its order and made again in it
  where that walks to its destination (`timeline::remade`), a staged path by `chain` as before.
  Test `a_kept_path_keeps_the_engine_s_order_through_another_hero_s_choice`. With it (R2-4, R2-8)
  the hosted click takes the engine's paths in their order alone (its `chain` fallback served
  only the tests' unordered reach) and `walk_to` calls `in_order`; `Reach::of` reads the tree
  once (R2-9).
- **F2, R2-1:** after a plain cut's battle (another player's garrison attacked) a click did
  nothing and the cursor was the arrow until the next walk, turn or answer: the mouse-over asked
  the reach where the walk ended in the hand-over's millisecond, the window answered it while the
  engine held the battle open (none: an empty reach) and kept it for a stand the battle did not
  change. A stand counts the battles handed over whose results the host gave (`Stand::battles`):
  the reach (and a walk refused) after the battle is the next stand's. Test
  `a_plain_cut_s_battle_given_makes_the_hero_s_stand_another`.
- **F2, R2-5, R2-7:** the window answers the host's questions in the order of their milliseconds
  (in one millisecond the reach first), no longer by kind: a reach asked before a walk in one run
  is the stand's before the walk. The engine's no reach has its own line in play's report ("none
  (the engine answered none)", apart from "0 tiles"), and a `Moves` answer that does not read ends
  play. Tests `the_host_s_questions_are_answered_in_their_order`,
  `the_engine_s_no_reach_is_told_from_a_reach_of_no_tile`.
- **F2, R2-2, R2-10 (`MCL-STUB-18` narrowed):** the loop's mouse-over was the view's start's all
  view long (with one human the whole game): a tile a walk revealed showed the arrow and no hint,
  an object taken or beaten kept its cursor, another hero of the viewer's that walked stood on its
  start tile. It is kept current through the view (`Hover::explore`, `take`, `own`, `place`): a
  step's or an answer's revealed tiles explored, an object taken off the map off its tiles (each
  tile what lies under it as the start found it: `remove_map_object` 0x4AABB0's; under two taken
  none, the land's class), a flag raised, the heroes where the loop has them. In play (and the
  record player) each reveal lays what it shows of the map's objects over the map's at the walk's
  first step or with the answer (`timeline::Sighted`, `engine::sighted`): an object of the
  import's newly explored that the engine's view does not show is gone (another player took or
  beat it), one it shows flagged by a player the file does not name takes that colour
  (*provisional:* one the engine shows unowned keeps the file's owner). A random object's real
  picture (the painter loading one mid-view) is left: `MCL-STUB-18` narrowed to it. Tests
  `the_mouse_over_follows_the_view_s_changes`,
  `a_walk_s_reveal_lays_the_engine_s_objects_over_the_map_s`,
  `the_mouse_over_finds_the_map_s_heroes_where_the_loop_has_them`,
  `a_walk_s_reveal_shows_the_engine_s_objects_over_the_map_s`.
- **F3, R3-1:** a decision the view placed on no question stalled the game (the walk and End
  Turn refused, End Turn's refusal ending play): `visits::opened` matched each offer and choice
  on its object's class, and a School of War (107, the pack's gift of Attack or Defense) or a
  monster's offer on a tile whose class the view keeps from the file asked nothing. It chooses by
  the decision's kind first where that names the question whatever the class (a primary skill's
  choice the Arena's without leaving, else a School's, of War where Attack comes first: ADVEVENT
  158, its pictures Attack and Defense, `Ask::School`'s `war`; a monster's offers a monster's,
  placed on the monster's own tile before the walk's last tile's entrance), and every offer or
  choice left is a visit's notice (`Notice::Visit`, `map.stub.visit`) whose OK is the engine's
  default (`notice::closing`: `h3_game::default_answer`'s); the window answers a question shown
  as a notice so (`paint::asked_at`). A rejected End Turn is a line in play's report, the view
  going on (`Ended::Refused`, `Hosted::ends`: not asked again). The record player tells a School
  of War's answer as a School of Magic's. Tests
  `every_offer_and_choice_is_asked_or_noticed_on_any_object`,
  `a_school_of_war_is_asked_and_left_through_the_seat`,
  `an_end_turn_the_game_rejects_is_a_refusal_and_the_view_goes_on`,
  `a_live_end_turn_the_engine_refuses_changes_nothing`,
  `a_visit_placed_on_its_monster_or_its_entrance`. Left (a stub proposed): an event's reward
  after its guards' battle that opens an army dialog (creatures with no room) is asked nowhere,
  the decision open (the End Turn now refused, not fatal).
- **F3, R3-2:** two Space revisits with no walk between shared one key (`REVISIT` plus the walks
  before it), so the second's answer was laid out from the first's visit (its reply, gain and
  level-ups). Each revisit is keyed by the revisits before it, in the record and in the window.
  Test `a_record_s_revisit_is_a_visit_past_the_walks` (two revisits, the second answered).
- **F3, R3-3, R3-7:** another player's guarded mine asked the neutral one's question (ADVEVENT 84
  for 187): the owner came from the cursor's tile, which names none for a mine. It is the
  object's (`Hover::owner`), in play and in the record player. Tests
  `the_mouse_over_follows_the_view_s_changes`, `a_question_asked_on_its_object_and_its_owner`.
- **F3, R3-5 (`MCL-STUB-17` narrowed):** live, a visit whose box is not built (a Mercenary Camp's,
  an Idol of Fortune's) gives the panels what its events give at once (`Told::Levels` with no
  level), no longer at the next view; the boxes stay `MCL-STUB-17`'s. The mouse-over's visited
  marks stay the view's start's for every find (not this stub's). Test
  `a_live_visit_asks_the_question_of_the_decision_held_open`.
- **F3, R3-6, R3-8:** play's live answer helpers take the mouse-over's tiles as a function
  (`asked_on`, `placed`, `as_recorded`, `taken_by`), each pinned by a unit test (T7b's chest
  taken by the walk's own removal among them: `an_answer_s_facts_are_the_record_s`); a monster's
  price for gold is its gold's alone, saturating.
- **F5, R5-1:** another player's hero beaten on an object's entrance (a mine's, a shrine's: a
  hero stays there after its visit) was laid on that object, so no find told the battle (a plain
  cut, the hero left drawn); a town's beaten visitor stayed drawn. The find is placed by the
  battle's defending hero (`Battled::defender`, `BattleStarted`'s second; `paint::placed`) on no
  object whatever it stands on, a town's visitor on its town; the side is the battle's
  (`Defender::of`, `Defender::after`): a town taken is the town's, a town not taken with its
  visitor beaten (a garrison hero behind it) the hero's. A town's beaten visitor dissolves before
  the flag changes (`Loop::won`, `Then::Beaten`'s town; *provisional*: read, `adventure_battle`
  0x4AE80F before `town_visit`, not recorded). In play and in the record player, a computer's
  hero beaten by a human too. Tests
  `a_battle_against_a_hero_is_placed_on_the_hero_whatever_its_tile`,
  `the_side_a_fight_is_against_is_the_battle_s`,
  `a_beaten_defender_on_an_object_s_entrance_leaves_and_the_object_stays`,
  `a_town_s_beaten_visitor_leaves_before_the_town_is_taken`, `a_visit_s_battle_in_a_record`.
- **F5, R5-2:** after a plain cut's battle (another player's garrison attacked) the walked hero's
  army was the one from before the battle until the next view. The host gives the engine's
  projected army with every battle (`Hosted::armies`), and the plain cut's return shows it
  (`Loop::finish`, as a find's fight does at its return). Test
  `a_live_walk_s_battle_with_no_find_is_asked_at_its_end`.
- **F5, R5-3:** a guards' battle's rest waited for the last level-up whatever its kind, so a
  hosted level followed by one taken at once (GAM-BAT-008: one offer or none) never laid the
  rest out again (a mine's flag, a bank's reward, a pile's take lost until the next view). The
  rest now waits only while a hosted level-up remains (`window::levels_hold`); a find's fight
  (no rest of its own) waits the same for R3-1 (b) below. Test
  `a_battle_s_rest_waits_for_a_hosted_level_up_alone`.
- **F5, R3-1 (b)** (a stopgap; the dialog a stub proposed): a decision the engine holds open after
  a battle's return, or after its winner's last hosted level-up, that no box of the view asks (an
  event's reward's army dialog after its guards' battle) left every walk and End Turn refused.
  The window closes it with its notice's closing answer (`notice::closing`, the engine's default)
  through the session, a line in play's report (`window::close_unasked`). Test
  `a_decision_a_battle_left_open_unasked_is_closed_by_its_default`.
- **F6, R6-1, R6-8:** a script's End Turn the engine refused (a decision of the player's open)
  stopped `play --script` with an error, with no report, replay or records. It is now played as
  any command (`HotSeat::play`), its refusal the line's outcome, counted (`End Turn: refused:
  …`). Test `an_end_turn_refused_is_its_line_s_outcome_and_an_answer_begins_a_battle` (a guarded
  pile's question held open, the End Turn refused, the question's OK beginning the battle).
- **F6, R6-2:** with F1's `HotSeat::turn`, a two humans' battle the defender wins plays on by
  script: the defender's lines answer its level-ups, then the attacker's turn runs on. The turn's
  line in play's and the script's report names a level-up that holds the game (`colour 1's
  level-up, day 1`, `play::in_turn`). Test
  `a_defender_s_level_up_after_two_humans_battle_is_answered_by_its_lines`.
- **F6, R6-3:** `h3play.py run` resolves a relative `--out`, `--map` and `--install` from the
  caller's folder (play runs in `clients/`), exits 1 when play outlasts its seconds and is killed
  (it exited 0), and without `--keep` stops play and the display itself, after play's end or a
  failing line. Tests in `test_h3play.py` (`Runs`; R6-8's `await` lines in `CommandFiles`).
- **F6, R6-5:** the shipped game's test pins its replay's final hash (0x4848a783813540f6,
  unchanged on this branch), the window game's; TRAPS says when to run it and the window file
  again.
- **F6, F5's leftover** (a stopgap; the dialogs a stub proposed): the viewer's level-ups after a
  battle no find tells (a plain cut: another player's garrison attacked) have no level box, so
  every walk and End Turn stayed refused. The window answers them at the battle's return with the
  engine's default through the session (`Session::answer_default`, `window::close_levels`), a
  line in play's report each. Test
  `the_viewer_s_level_up_after_a_battle_no_find_tells_is_answered_by_default`.
- **F4, R4-1** (what F1's R1-1 left of it): a hot seat down to one human (MCL-Q73) covers its
  next day in place too, but the session's clock ran on through that cover. Its End Turn's
  `Ended::Again` holds `play::Kept` as a passing to another human does, and the window tells the
  host each timer start once by its millisecond (`window::timer_told`, no longer once a view), so
  the day's own start after its cover runs the clock again (MCL-Q76). The window's `expired` and
  the loop's `expired_at` need no reset: since R1-1 a turn run out leaves its view. Tests
  `a_lone_human_s_cover_in_place_holds_the_session_s_clock`, `each_timer_start_is_told_once`.
- **F4, R4-2:** a human's uncovered turn after a computer's turn in sight started no timer
  (`Loop::ai_end` called `day_start` alone), so play's one human against computers had no warning
  and no expiry from its second day. Every human's start starts it (`turn_timer_start`). Test
  `a_timed_human_after_a_computer_s_turn_in_sight_is_timed_from_its_start`.
- **F4, R4-3:** a recording's cover after a computer's turn in sight (`seat-defend-*`: Tan between
  Blue and Red) told no computer's turn, because `Painter::hot_seat` moved the human before onto
  the computer, so it drew End Turn enabled: `paint::computers_told` counts the computer's turn
  passed, as `cover_turns` does. The eight frames of the four `seat-defend-*` whose frame check
  kept 479 px (MCL-Q82's End Turn) changed, and nothing else in `drawn` did. Each differs from
  the old drawing by 479 px in the button's box (701, 359)–(722, 385); `drawn.txt` was recorded
  again. Test `a_recording_s_cover_tells_a_computer_s_turn_since_the_human_before`.
- **F4, R4-4:** the actions kept through a hand-over's wait were given after the start whatever it
  opened. A key or a click went to the week's (or days-left) box the start had just opened, the
  rest were acted on mid-walk, and they outlived a timed event's box. Now a box empties them as it
  opens (the start's, an event's). Otherwise they are given as the queue gives them after a walk
  (`Loop::give_queued`, `resume`'s rules): a path's walk drops the rest, and a key's step puts the
  rest in its ring. Tests `input_during_the_wait_follows_the_queue_s_rules_at_the_start` and
  `an_action_the_loop_cannot_play_given_during_the_wait_fails_at_the_start`.
- **F4, R4-5** (*provisional*): in play the window's Pause, Frame, Restart and the record's
  playback keys do nothing (`window::clock_key`). They ran the view's clock apart from the
  session's: a pause held the warnings and the 15-s box while the session's clock ran on, and a
  restart made the view again for a session that had played on. Quit and the sound's, cursor's,
  fullscreen's and vsync's keys stay. Test `in_play_the_window_s_clock_keys_do_nothing`.
- **F4, R4-6:** `for_live` builds its start without the record player (`paint::played_start`,
  `for_played`'s first part). The first T8 fix threw away the director's input, but the director
  still ran through the whole record at each view's set-up. It could also refuse to open a view
  whose record it could not play. The record's battles are left out too.
- **F4, R4-7:** play reads the cover's and the warning's sample lengths once
  (`paint::sample_lengths`: the sound archives read once; `Session::samples` keeps them in
  `play::Kept`), no longer twice a view. A sample that cannot be read is a line in play's report.
- **F4, R4-8:** a recording's timed event with a text and no resources showed no box
  (`finds::rewards` makes boxes with pictures only). `paint::event_told` now shows its text alone
  (*provisional*: an event with neither shows none). A negative amount is still added below 0,
  because the original's clamp has not been read (a question proposed). Test
  `a_timed_event_with_a_text_alone_shows_it`.
- **F4, R4-9:** a recording's cover box names the human through `turn::seat_name` (a default
  `Player` is the colour's name), as play's does. The expiry's box is each human's
  (`TurnClock::expired` by colour: the current player's, else the first), so another human's turn
  run out in a recording is framed in that human's colours. Test
  `the_expiry_s_box_is_the_expired_player_s`.
- **The window game again** (T8's end, the runner): `judgement-day.window.txt` from the file alone
  under Xvfb after every fix and `master`'s merge: twice it stalled at day 8's battle (the result
  window never came: a command clicked before its stack's turn, the battle then waiting for a
  human), once through with a shot after each battle command (about 1 s more each): 16 views, 48 of
  48 checks exact, the replay and both records byte for byte the headless script's
  (0x4848a783813540f6). The day-8 battle's commands wait 17 s now (the runbook).

### 5.41 A reveal's random objects (M5 T9a)

Kept whole by the user at its start (2026-12-02), a monster's word for the mouse-over folded in;
the kit waits for T9c (one kit for the second hand test). *Provisional* below unless the user
decided it.

- **What the view lacked:** a reveal mid-view (a walk's, an answer's) laid only the gone objects
  and other players' flags over the map's (T8, §5.40). A random object it showed kept the map
  file's placeholder ("MON 3") and its class for the mouse-over until the view's next start, and
  a monster it showed no word (the hint without its count word): `MCL-STUB-18`, now lifted.
- **The reveal's pictures:** `engine::sighted` makes of each object a reveal newly shows what a
  start makes (§2.7, `became`: a random monster the last template of class 54 with its creature
  by the original's number, a random resource its pile; a random artifact or dwelling still its
  random template, `MCL-STUB-1`), `Sighted::pictures`, and of a monster its word
  (`Sighted::words`: the first count of the view's size word, as the start's `[hover]` words).
  `engine::played` takes the game's templates for it (`Objects.txt`, as `start` does).
- **What a reveal newly shows is its own objects** (`GameReveal`'s: the objects the viewer newly
  sees, `GameObservation::reveal`), not those on the tiles it explored: the engine shows the
  fringe's objects too (ADV-FOG-005 under ADV-QUIRK-1, the faithful profile), as the original
  draws them at the shroud's edge. Found under Xvfb: Blue's day-3 walk to the Ogre Fort shows
  Judgement Day's Royal Griffins at (21, 21) on the fringe (their tile unexplored, (22, 21) and
  (21, 22) explored); the first build, which took only the objects whose tiles the reveal
  explored, left the file's red placeholder at the shroud's edge, and the next view's start drew
  the creature. Each object is paired with the file's as a start pairs them (`find`); one it does
  not pair gives nothing. The owners come from the reveal's objects too (a fringe object's flag);
  the gone ones stay the newly explored objects the view does not show (on the fringe the
  strict-fixed profile shows a monster only, so an object missing there tells nothing).
- **Laid over the map's** from the reveal's draw (the walk's first step, the answer's), as the
  gone ones: the timeline's `Draw::pictures` (`Pictures`, kept as `Owners` is: each object's index
  with what it became), the mouse-over's tiles' class and subclass (`Hover::became`; the classes
  it becomes, 54 and 79, the game loads as they are) and word (`Hover::word`, `Facts::words` too).
  The painter (`Painter::became`) puts each picture in its live object (`Drawn`), loads a new
  DEF's shape (`files::load_shape`) and decodes it into the batch, and builds each level's index
  again (TRAPS: "A level's index holds for the objects it was built for"); a draw with fewer
  pictures (a dissolve's draw before) puts the others back to the live part's at 0.
- **Not here:** the walk's reveal step by step and its stop (MCL-Q87, MCL-Q39, `MCL-STUB-24`); a
  random artifact's or dwelling's picture (`MCL-STUB-1`); a fringe object's other facts for the
  mouse-over (its armies and visits, as a start's).

### 5.42 The hand-over, the sounds and the review's changes (M5 T9b)

The user's hand test of the M5 kit (`clients/out/win/m5-notes.txt`, parts 1, 4 and 5; part 5 the
original on Windows) and the review list (2026-12-02); the client lane's inbox note of E27 M5
T1c2 (its items (2) and (3)).

**The cover's wait after its OK** (§5.31's "After OK"; the user: play's map stayed covered until
`NewWeek.wav` ended, the original on Windows "starts the player's turn at once without delay").
- **Read again:** `wait_for_sample` 0x59A4C0 and `sample_wait` 0x599EC0 whole, the hand-over's
  call (0x4CA8D7 to 0x4CA999: `play_sound_file` 0x59A470 returns the WAV in eax, the handle in
  edx), `play_sample` 0x59A210's tests, and Miles' own `AIL_sample_status` (the installation's
  `MSS32.DLL` 5.0e, 0x21004460 to 0x2100F3A0: the sample's +8, which its mixer sets). The wait's
  deadline is `timeGetTime` plus 4 000 at its entry; with a handle, the sound on and the driver, it
  loops while `AIL_sample_status` is 4 and the clock is short of it, pumping the messages and the
  tick; then the sample ended. Nothing else is tested (no setting, no game type). A handle exists
  only when `play_sample` started one: none without the driver or at the effects' volume 0
  (0x59A24B), so no wait (the client lane's runs).
- **Why Wine waits:** under the harness the status is `xdd.dll`'s hooks' (the WAV's frames at its
  rate on the virtual clock, 5 759 ms), so the recordings wait as read. On Windows Miles answers
  from its mixer, and the code waits for it the same way: a start in the OK's step there means no
  sample played at the OK (Sound Volume 0, no driver, or an OK after the sound's end). The reading
  finds nothing that skips the wait with `NewWeek.wav` audible and an early OK; a recording cannot
  settle it (the harness answers the status itself): MCL-Q89. *E24 M6 T9:* nor does Miles: the game's own
  DLL on a real-time device reports the sample playing for its 5.8 s (`mssprobe status`; MCL-Q289), so the
  original waits; the user's run was the HD mod's (he confirmed it, 2026-12-22).
- **Built** (*provisional*, MCL-Q89 (a): the user's observation wins for play): play's hand-over
  starts the turn in its OK's step. `Painter::play_seat` gives `HandOver::sample` none, so the
  view's `covered_ok` (and a defended battle's `defend_ok`, the same cover) does not wait;
  `Seated::sample` is gone, and play reads only the warning's length (`Session::warning_sample`,
  was `samples`). The recorded sequences keep their wait: a recording's sound run gives the
  sample's length (`paint`'s replay), play none. That is the switch, and the `seat-*` sequences
  replay as recorded. *(Since E24 M6 T9 play waits too, by default: the user's runs had the HD mod, which does
  not; design-m6 §6.62.)*

**Move Hero under the game's first cover** (the client lane's `end-score-press`, `turn`: the
horseman drawn enabled under the cover, blank once the map shows; play drew it blank).
- **Why play differed:** a recording's live part holds move hero's state from memory
  (`seat-start`: `buttons = [1, 1]` under the cover, 0 at the start at 4 560). Play's start from a
  record has none, so `Buttons::of` gives the selected hero without a path: blank.
- **The original** (inferred, the dialog's build not read): move hero stands as the adventure
  dialog was built, enabled, until the first turn's start chooses the hero (0x4CCAB4;
  `make_hero_path` from 0x417FE2 disables it without a path, §4.1). In a hot seat the cover comes
  before that start (0x40769D), so the horseman shows under it (`seat-start`; `end-score-press`).
- **Built:** `Loop::hand_over` sets move hero enabled for the opening cover (`Cover::opening`);
  the start sets it from the path as before. `seat-start`'s replay is unchanged (its memory says 1
  already).

**The sounds at a turn's start** (the user: a hot seat's new week "played the 'new week'-sound
twice"; switching between hero and town while it played "re-started it"; a single scenario's start
had no new day's sound; does the original lower the music under them?).
- **Read:** `wait_for_sample` 0x59A4C0's end (`AIL_end_sample` whether it waited or not);
  `play_sample` 0x59A210 with `sample_channels` 0x684AB8 (category 3, `play_sound_async`'s:
  handles 6 to 13, the first done, else the next in turn, cut; the table's third field steps so
  that the last is never taken in turn and the first twice running); `play_sound_async` 0x59A590
  and its thread `play_sound_async_wait` 0x59A6B0 (*provisional* name: 100-ms sleeps while the
  sample plays, up to the time-out, then it ends; nothing of the music); `music_fade_out`
  0x59B010's callers (the cover 0x4CA8CD, the network's turn window 0x419CAE, 0x45B95F: no sound
  played once); `status_window_choose` 0x415DE0 and `status_window_date` 0x415FB0 with
  `hero_select`'s call (0x41800B, with its c) and `town_select`'s full update (0x4179CE, the
  chooser 1, 0, 0 at 0x4174BC); `adventure_manager_start`'s kinds (0x407597, 0x40759D: 0 for any
  game); `game_main`'s first day (0x4EFE3E to 0x4EFE7B: a new game 101, a restart 107 or
  `first_day_due`).
- **Twice on a new week is the original's:** `NewWeek.wav` at the cover and `newweek.wav` (the
  same 5 759-ms sample, §5.31) with the week's box after the start (`seat-new-week`: 7 500 and
  11 760). But `wait_for_sample` ends the cover's before the start, so they never overlap (the
  recording: 4 260 ms of the first, cut, then the second whole). Play let the cover's stream run
  through the start: before T9b up to its last 1 759 ms, since part 1 (MCL-Q89 (a), no wait)
  nearly whole under the week's. **Built:** `Cue::CoverEnd` (`Sound::cover_end`) at the wait's
  end (`Loop::hand_start`: a recording's 4 000 ms after the OK, play's in the OK's step; a defended
  battle's `defend_switch` too); play's `Player` stops the cover's stream. Heard now: the cover's
  sound until the OK, then the week's from its start.
- **A selection while the date's window shows:** a hero's selection with its c (a list's click,
  the turn's start's), a town's and a key's step (0x4090FE) force the chooser; with the
  date's kind still asked (its 3 000 ms from the start) `status_window_date` builds it again: on an
  ordinary day `newday.wav` once more (a week's first day silent), never the cover's or the
  week's sample. Each start takes a free handle of category 3 and plays over the one before, which
  plays on. Play's view did so, but its player had one stream for every sound played once (M3
  T5b2), so each start cut the one playing and began it again: the user's "re-started" (the cover's
  `NewWeek.wav`, not cut, still under it). **Built:** the `Player`'s sounds played once on
  `EFFECTS` (8) streams as category 3's handles: the first free (empty, not held), else the next in
  turn as `play_sample` steps it; one sound's starts in one millisecond play as one (MCL-Q30: the
  start's three `newday.wav` one, at its level, as play played them; *provisional*). The sound
  again on a selection: MCL-Q90, built as the original's.
- **A single game's first day:** its start asks no date's window (the kinds 0: the selected
  hero's window), and `game_main` plays `newday.wav` once after the manager's start for a new
  game or a restart (not a load), before the turn's timer and the first day's events. Play's view
  has no cue for it. **Built:** `Session::first_day` (play's `Viewed`: the view's first,
  uncovered, of a game with no command played; a save made before any reads the same) gives one
  `Cue::Effect` of `[map.status.date] sound` at the view's 0, after the start's cues. A hot seat's
  covered start sounds its own (`seat-start`'s three at the start, `game_main`'s among them).
- **The music under them is left alone:** `play_sound_async` only services the stream, its thread
  only waits for its sample, and only the cover fades the music; so in a single game the music
  plays on at its volume under `newday.wav` and the week's sound. In a hot seat the cover faded it
  and the start's `adventure_view_enter` asks the terrain's track again, fading in over 900 ms
  (§3.11) under the start's sounds. Play does the same: nothing built.
- **Moves nothing recorded:** `Cue::CoverEnd` starts no sample (the `<id>-sounds.txt` comparisons
  list starts: the `seat-*` and `seat-defend-*` replays as before); the streams are play's alone;
  no frame changes. Tests: `the_cover_s_sound_ends_at_the_start_and_a_step_sounds_the_day_s_window_again`,
  `a_hot_seat_s_cover_fades_the_music_and_plays_its_sound` (the end's cue and line),
  `an_attack_without_sound_or_a_turn_after_it` (the switch without sound),
  `a_lone_human_s_cover_in_place_holds_the_session_s_clock` (`first_day`),
  `the_sounds_played_once_are_taken_in_turn_as_the_original_steps_them`.

**The walk's end's visit: the step sound and the visit's sound** (the user: a chest's box at a
walk's end opened with the horse's step sound looping until the box closed, and no "treasure
found" sound).
- **Read:** `visit_from_neighbour` 0x480240 whole: it starts with `hero_walk_end`'s work inlined
  (0x480272 to 0x4802B3: the standing group, frame 0, the step sound stopped, both step-sound
  globals 0, +0x204 0), then centres and draws the view, takes the points and runs the guard test;
  `hero_move_loop`'s end (`hero_walk_end` 0x4080D2, then `visit_and_update` 0x4080E9 of the object
  the last step returned) and a key's (0x40909B, 0x4090A9); `visit_and_update`'s start; the call
  there before `visit_object`, `visit_sound` 0x4AB410 (*provisional* name), whole: a switch on the
  visited tile's class names a WAV played by `play_sound_async` on category 3 (`Chest.wav` 82 and
  101, `Treasure.wav` 5 and 86, a mine `flagmine.wav`, `mystery.wav` while its army holds creatures,
  20 more groups; a resource, a monster, a town, a hero, a boat, an event or a scroll none: the
  map's entry); `visit_treasure_chest` 0x4A6520 and `chest_gold_or_experience` 0x4A6440 (no sound of
  their own before the box; the pickup's with the dissolve after it, as built); `message_box`
  0x4F6570's callees (no sound).
- **What play did:** a path's walk to an object visited from beside (a chest, a pile, an artifact,
  a monster's offer, a guarded pile's question) opened its box with the step loop still playing:
  its last node takes no step, so no step's end stopped it, and the view's walk's end
  (`Loop::finish`) comes after the visit. No visit had a sound. An entrance at a walk's end (a
  mine) had its step sound stopped by the last step already.
- **Built:** `Loop::beside_start` stops the step sound as `visit_from_neighbour` does (every visit
  from beside: `visit_beside`, `pass_by`). `Loop::visit_sound` at each human visit (from beside, an
  entrance at a walk's or a key's step's end after `finish`, Space's hosted revisit), before the
  visit's boxes: the tile's class from the mouse-over's facts with the visiting hero lifted
  (`Hover::current`: another hero or a boat there is what the tile records), a mine's guards from
  the facts' contents (`MCL-STUB-25`: the view's start's), cued by `Sound::visit_object` as a
  `Cue::Effect` from the tables' new `[map.sound]` `visits` and `guarded_mine` (the 23 names
  decoded with the effects). Nothing without the facts (*provisional*). Heard now: the step loop
  stops at the chest, `Chest.wav` with its box, its pickup's sound at its removal.
- **Moves nothing recorded:** no sound run visits an object with a sound (`seat-human-hero` a hero,
  `seat-human-town` a town; the rest no visit); no frame changes; a silent sequence's cues log
  gains the visits' lines. The window decodes 118 clips (was 96). Tests:
  `a_chest_s_sound_with_its_box_the_step_sound_stopped_first`,
  `a_mine_s_sound_at_the_step_s_end_before_its_box_by_its_guards`,
  `a_visit_s_sound_needs_an_entrance_the_facts_and_the_sound`,
  `a_visit_plays_its_class_s_sound_once`; the tables' tests extended.

**The music under the System Options' notice** (the user: "Music is stopped at once, restarted
later"). Read: the original keeps the music under its dialog (`system_options_open` 0x41AC00 and
`system_options_create`, `_run`, `_proc` call nothing of the music but the Music Volume bar's
`music_volume_apply` 0x59A1B0; the proc runs `adventure_tick` first). Play's hosted dialog
(`dialogs::host`) serves the map's cues and the music's queue (a second ahead) at every pass, at
most 250 ms apart, as the main loop; `Cue::Fade` is the cover's alone; the host's settings are only
read back; the shell's notice touches no sound. Not found by reading and not heard here (no sound
device): MCL-Q91, with a gap found on the way (a focus change during a hosted dialog dropped:
`Window::wait` empties them each pass, `dialogs::host` never reads them). Nothing built then.
After `master`'s E27 M5 T2b1 and T2b2 (the client's real System Options dialog, its press samples
through the host's sound callback `dialogs::Serve`): the music still fed at every pass, the dialog
touching none of it; the gap closed (*provisional*, MCL-Q91 (b)): `host` gives the callback the
focus's changes of the wait before, play's `serve` follows them as the main loop does
(`dialogs::follow_focus`: lost, the effects held and the music faded; regained, resumed), and the
main loop's focus follows `Window::focused` after the run (the last wait's change), as after a
battle. A headless window never moves the focus: no recorded item can move.

**The Move Reminder with no points left** (the user: "One or more heroes may still move" asked at
End Turn with no movement points left).
- **Read:** End Turn's test (`adventure_command` 0x409D12 to 0x409D84: outside the tutorial,
  `next_hero_exists` 0x4BAB90, Move Reminder 0x698778, then the question), `next_hero_find`
  0x4BAA40 (any hero of the list awake and able to move), `hero_can_move` 0x4E5F30 whole (points
  +0x4D at least `cheapest_step_from` 0x4B1880 of its tile, with its fly and water-walk levels or
  a boat's), and the two walk ends that test it for the selected hero: `hero_move_loop`'s
  0x408193 after the visit and the music, whatever is left of its path, and a key's step's
  0x40913E after the status window; clear, each runs `make_hero_path` with 1, 0, 0,
  `hero_list_update` with −1, 1, 1 and Next Hero's state (new in `map.toml`:
  `walk_end_can_move_test`, `key_step_can_move_test`).
- **What play did:** the kingdom's `movable` (the flag the recordings read as `hero_can_move`)
  came from the record at a turn's start (points left, `engine::panels`) and was cleared in a turn
  only where a path's walk stopped with no green arrow left; a walk onto its destination (the path
  cleared) or ending in a visit left it set whatever the points: End Turn asked the reminder and
  Next Hero stayed enabled with the points spent.
- **The engine's facts suffice:** the engine drops a step's points below the cheapest step from
  its tile to 0 (ADV-MOV-006, `Pricing::left_after`: the original's 0x481182, the same fly and
  water-walk levels, `ADV-QUIRK-17`), so after any step its points left are `hero_can_move`'s; a
  day's start's points pay any step; a boat's visit sets 0 (`Loop::moored`). No engine change, no
  rule in the client; MCL-Q36's "can move" part needs nothing more (morale and luck still do).
- **Built:** `Loop::spend` on one of the engine's walks (a record's, play's) sets the selected
  hero's `movable` from the points it gives; `Loop::finish` on them runs the walk end's test
  whatever is left of the path (`Loop::cannot_move_on`: the lists drawn, Next Hero by the
  kingdom), for a key's step or a visit's end after `walk_done` (*provisional*: `Loop::stuck`'s
  view redraws stay the boat's); a recording's walks keep the green arrows' rule. The panels'
  `stub: MCL-Q36` marker on the flag gone (its comment says why).
- **Can move:** the scripted games' records (`h3map.py drawn`) where a walk ends on its
  destination or in a visit with no points left: the hero list drawn and Next Hero off at the
  walk's end, as the original's; the recordings' sequences unchanged (their rule kept). Test:
  `the_engine_s_points_left_tell_whether_its_hero_can_move_on`.

**Auto Combat's refused choice** (the review list, the user 2026-12-02: Defend, never a retreat or
a surrender; the original's Auto Combat has no refused choice). Play's host
(`HotSeat::auto_played`, §5.36) put the player's first legal battle command the engine took in a
refused choice's place: the engine lists Wait first, Defend, the moves, then the Retreat (and
where legal the Surrender), so a refusal waited, and one with the rest refused left the battle.
Built: `hot_seat::tried`: the choice, then Defend, then (*provisional*, none expected) the other
legal battle commands but the Retreat and the Surrender; those two stay only as the human's
answer to Auto Combat's question or offer. A computer colour's side in a human's battle
(`HotSeat::sides`, not Auto Combat) kept its first-legal fallback (the same order since, below).
Moves nothing recorded (no run has a refusal). Test:
`auto_combat_s_refused_choice_is_replaced_by_defend`.

**A defending human's level-up asked in the attacker's view** (`MCL-STUB-19` lifted; the review
list, the user 2026-12-02).
- **Read:** `adventure_battle` 0x4AE2F8 to 0x4AE440 (§5.34's reading checked): the attacking
  hero's `hero_level_up` (0x4AE324, `edi`), then the defending hero's (`ebx`): in a network game
  sent to its player elsewhere (0x4AE331 to 0x4AE3D8, `player_id_is_human_here`), outside one
  `hero_level_up` at once (0x4AE42C), whose dialog a human's hero answers on the screen as it
  is; the outcomes after them (0x4AE431 on: the raised creatures, the attacker lost 0x4AE6AC, the
  defender 0x4AE80F). So a hot seat's defender that won answers its level-up over the attacker's
  view in the attacker's turn, no cover, before the loser's hero leaves; the dialog in its
  owner's colours (`seat-defend-level`, §5.34: a computer's attack, the dialog in Red's colours over
  Blue's view at the fade in's end, Tan's dissolve after its OK). The two humans' case is read,
  not recorded (`seat-human-hero`'s attacker wins).
- **What play did** (T8, F1): the battle's return answered it with the engine's default and a
  line in play's report.
- **Built:** `HotSeat::held_over` (another player's level-up holding the game in the viewer's
  turn); play's `Viewed` keeps the viewer's turn shown while it holds (`shows`), refuses the
  viewer's own commands then (`held_refusal`: its End Turn a refusal), answers `Session::answer`
  and `answer_default` through the holder's seat, and gives `Session::held_level`: the holder's
  decision (`HotSeat::decision`) as a record's level-up (`h3_map_view::engine::leveled`: its type,
  the offers' levels by its owner's view, its class) and its colour. The window lays it out
  (`Painter::defender_level`: `record_level`'s dialog in the owner's colours, hosted) into the
  find's fight at the battle's return (`Fight::defender_levels`); at its OK the answer is the
  holder's and its next box the engine's next decision (`held_boxes`), keyed by the defender's
  place among the map's heroes. The timeline shows them at the map's return where the viewer's
  hero lost (`AfterBattle::Lost`, `Both`): over the map as the return drew it, none of the
  viewer's panels', the mouse not looked at (as a defended battle's), then the hero's leave
  (`Loop::lost`, `After::Lost`). A battle no find tells answers it with the engine's default as
  the viewer's own (`close_levels`, `MCL-STUB-21` widened). Levels the engine takes at once (no
  offer or one) show no dialog: `MCL-STUB-26`. *Provisional:* the hero's name the type's unless
  the viewer's start chose its own (`name_of`).
- **The computer side's fallback:** `HotSeat::sides` plays a computer colour's battle AI choice
  the engine refuses as Auto Combat's (`HotSeat::side_played` in `tried`'s order: Defend, then the
  other legal commands but the Retreat and the Surrender); before, the first legal it took (Wait;
  a Retreat where nothing before it was taken). The unowned side's stays the session's.
- **Moves nothing recorded:** a record's fight has no defender's level-ups, the record player's
  defended battle is unchanged (`seat-defend-level`, `seat-defend-hero` and the `seat-human-*`
  timelines replay as recorded in the timeline's tests); no run has a refusal. Tests:
  `a_defending_human_s_level_ups_come_before_the_loser_leaves`,
  `a_defender_s_level_up_is_asked_in_the_attacker_s_view_and_answered_by_its_seat`,
  `a_computer_s_refused_battle_choice_is_replaced_by_defend`; `a_record_s_visits_and_level_ups`
  extended (`engine::leveled`).

### 5.43 The Idol of Fortune's and the primary-skill objects' boxes (M5 T9c1)

The user's hand test (`m5-notes.txt` part 1: "Visiting Idol of Fortune did nothing"),
`MCL-STUB-17`; T9c cut in three by the user (2026-12-03), this its first part.

- **Read** (the handlers' human paths, `exe.py fn`; their rules read whole by E08 T55a2 and
  T108a2): `visit_marletto_tower` 0x4A2050 and its three like (the Garden of Revelation
  0x4A2710, the Mercenary Camp 0x4A38B0, the Star Axis 0x4A3DC0, §5.3): visited, ADVEVENT 40,
  60, 81, 101 alone; else 39, 59, 80, 100 with the skill's picture (type 31 + the skill,
  subtype 1: "+1 …"). `visit_library_of_enlightenment` 0x4A3280: visited (hero +0x6F) 67, else
  the level (+0x55) plus twice Diplomacy's (+0xCD) below 10 refused, 68 (no mark), else 66 and
  +2 each; no picture in any. `visit_idol_of_fortune` 0x4A12F0: a luck's or morale's mark held,
  63 alone; else by the day of the week (game +0x1F63E) 62 with the luck's picture (11) on odd
  days, the morale's (14) on even ones, both on the seventh, the luck's first (left), each
  subtype 0.
- **Built** (`finds`): `Find::Primary { skill, visited }` in the Star Axis' place
  (`PRIMARY_CLASSES` by skill: 51, 23, 61, 32), `Find::Library { visited, refused }`,
  `Find::Idol { visited, luck, morale }`; Part A's facts: the Idol's day the live part's date
  at 0 (`Find::on_day`), the Library's refusal by the selected hero's `standing`, which the
  live part's `[hover]` gains (`h3mem`: the level plus twice Diplomacy's; `Find::standing`).
  The record's and live play's (`engine::visits`): each its gain (`GainPrimary`, the Idol's
  `OnceMarkChanged`: its pictures by the luck and morale gained), visited by a
  `NothingGained { Visited }`: the Idol's comes; the once-per-hero objects' and the Library's
  refusal give no event (MCL-Q42, widened; the adventure lane's inbox), so those boxes wait for
  the engine (no inference from the walk: M5's rule, the engine the only authority).
- **Recorded** (all exact, every frame): `find-camp`, `find-marletto`, `find-library`,
  `find-library-refused` (the hero below the object, stepping up: the tile left of the entrance
  is the object's), `find-garden`, `find-idol` (day 1: the luck), `find-idol-seventh` (day 7,
  the date written with a town's selection and the hero chosen back: both pictures). A new
  sequence's movement bar is drawn from its recorded timeline (TRAPS): each recorded, its
  timeline copied in, then `--reuse`.
- **Left** (`MCL-STUB-17`): T9c2's and T9c3's classes.

### 5.44 The luck, morale and movement objects' boxes (M5 T9c2)

`MCL-STUB-17`'s second part (T9c cut in three by the user, 2026-12-03).

- **Read** (the handlers' human paths, `exe.py fn`; their rules read whole by E08 T108a2): each
  an OK box, visited (the hero's mark held, +0x105) its ADVEVENT alone, else its ADVEVENT with
  pictures, each subtype 0: the Buoy (11, inline at 0x4A88FA) 21 with the morale's (14), visited
  22; the Swan Pond (14, 0x4A8BB1) 29 with the luck's (11), 30; the Faerie Ring (28, 0x4A8ED6)
  49 with the luck's, 50; the Mermaids (52, 0x4A968E) 83 with the luck's, 82; the Fountain of
  Youth (31, `visit_fountain_of_youth` 0x4A25F0) 57 with the morale's, 58; the Oasis (56,
  0x4A3CA0) 95 with the morale's, 94; the Watering Hole (110, 0x4A7EA0) 166 with the morale's,
  167; the Rally Flag (64, 0x4A44C0) 111 with the morale's, then the luck's, 110; the Fountain of
  Fortune (30, 0x4A2480) 55 with the good luck's (11) when its value (the entrance word's bits
  13 to 16, signed) is above 0, else the bad luck's (13), 56. The movement objects add their
  points after the box and call `hero_list_update` (−1, 1, 1); the Swan Pond takes them to 0
  before its box and calls nothing (MCL-Q92). **The Temple** (`visit_temple` 0x4A6200, read
  again): on the week's seventh day the morale's picture twice (0x4A6292's pushes), which M4
  T2a1's find drew once; each subtype 0, not 1 (no caption: no frame changes).
- **`visit_and_update` after the box** (0x4AAAA0, read past `visit_object`): `minimap_redraw`,
  `hero_list_update` (−1, 1, 0), `town_list_update`, the quest log's, cast's and sleep's
  buttons, `status_window_choose` (1, 1, 1), the resource bar; then the step's end's test (a
  key's 0x40913E, the path's 0x408193): a hero that cannot move on, Move Hero off and Next Hero
  by `next_hero_exists`. Recorded: `find-oasis`' bar at 2 400 and `find-swan-pond`'s buttons 0 0
  at the box's close (1060), another find's buttons kept (`find-windmill`'s 1 1).
- **Built** (`finds`): `Find::Bonus { class, visited }` for the eight of one shape (`BONUSES`:
  each class's keys and the morale and luck its visit gives, the panels' `Gain`),
  `Find::Fortune { visited, luck }` (its luck from the word in Part A, the live part's `[hover]`
  words), `Find::Temple`'s `seventh` (`Find::on_day`, as the Idol's); eighteen catalogue keys
  (ADVEVENT only). The record's and live play's (`engine::visits::shown`): a bonus object's find
  by its once-mark's morale or luck gained, the Fountain's by its luck (−1 included: the bad
  luck's picture), the Temple's seventh day by its morale 2; each visited by a `NothingGained {
  Visited }`, which the engine gives (ADV-BON-002 to -008). The timeline (`Loop::found_end`): the
  visit's end takes memory's points (the recording's at the box's close), draws the hero's slot
  and tests the step's end (a recording's hero with no points left cannot move on);
  *provisional*: the lists' other items and the status window not drawn again (the whole
  dialog's redraw, `Loop::draw_lists`, empties the hint, which the recordings show back:
  `level-up-right`'s status bar at 2000 lost its change with it). The painter: a Part A find of
  a class the game never enters (`hover::NOT_ENTERED`: the Buoy, the Mermaids) is visited from
  beside, as a pile.
- **The harness:** a situation's visit gives a Fountain of Fortune's luck (`fortune`,
  `h3mem.WORD_FIELDS`, as a Tree's price), which the load draws (−1 to 3). A hero on the tile
  left of an object is anchored on the object's tile (one column right): the word written there
  finds two objects, so the Fountain's hero stands below it. A hero boarding at the staging
  (`walk`) has its `points` written back, which needs another selection and the hero chosen back
  (`select`, `reselect`) so that the lists show them.
- **Recorded** (eleven, every timeline as recorded): `find-buoy` and `find-mermaids` from a boat
  (a lake laid with `patches`), `find-swan-pond`, `find-faerie-ring`, `find-fortune` (+2),
  `find-fortune-bad` (−1), `find-youth`, `find-oasis`, `find-rally-flag`, `find-watering-hole`,
  `find-temple-seventh` (as `find-idol-seventh`): every frame exact but `find-swan-pond`'s two
  under its box (the bar alone, 134 pixels: MCL-Q92).
- **Left** (`MCL-STUB-17`): T9c3's classes, the Magic Spring, the Sirens, the Stables. Play's
  bar during a movement object's box shows the points after the visit (the engine's walk's
  last `MovementChanged`, MCL-Q39), where the original's shows them at the box's close.

### 5.45 The Magic Spring's, the Sirens' and the Stables' boxes (M5 T9c3)

`MCL-STUB-17`'s last part (T9c cut in three by the user, 2026-12-03); the stub lifted.

- **Read** (the handlers' human paths, `exe.py fn`; their rules read whole by E08 T108a2; the
  address map's three entries): each an OK box. The Magic Spring (48, `visit_magic_spring`
  0x4A3590): the entrance's word bit 6 clear (emptied this week, tested first) ADVEVENT 75 and
  nothing after; spell points at twice the maximum or above 76; else 74, the points set to twice
  the maximum after the box (0x4A36F9); after 76 and 74 `hero_list_update` (−1, 1, 1) and
  `status_window_choose` (1, 1, 1); no picture in any. The Sirens (92, `visit_sirens` 0x4A5980):
  visited 133; else `sirens_losses` first (each stack of more than one keeps trunc(count × 0.7) at
  the double's precision), the experience 132 by `c_sprintf`, then `hero_gain_experience` with
  the levels after the box; none lost 134; no picture in any. The Stables (94, `visit_stables`
  0x4A60A0): without the week mark its points added and `hero_list_update` (−1, 1, 1) **before**
  the box; the Cavaliers made Champions at every visit; by a jump table 136 neither, 137 the
  movement, 138 the upgrade and 139 both with the Champions' picture (type 21, subtype 11).
  `visit_and_update`'s redraw after the box shows the Sirens' losses and the Champions in the
  status window.
- **Built** (`finds`): `Find::Spring { emptied, full, mana }` (its word's bit 6;
  `Find::spell_points` from the live part's mana and `max_mana`, *provisional*: no
  Intelligence, as the Well's), `Find::Sirens { visited, experience, army }` and
  `Find::Stables { moves, upgrades, army }` (`Find::army` from the status window's army: the
  Sirens' slots by `sirens_keep`, the double product emulated in integers, the experience by
  `CRTRAITS.TXT`'s hit points, `texts::health`, *provisional*: no Learning, as the Stone's; the
  Stables' Cavalier slots made Champions); the gain's slots by slot (`Gain::slotted`), shown in
  the status window at the box's close, the Spring's spell points there too. Ten catalogue
  keys (ADVEVENT only). The record's and live play's (`engine::visits::shown`): the Spring's
  `SetSpellPoints` against what the hero held (`Held::mana`), its emptied and full by
  `NothingGained`; the Sirens' once-mark (no morale, no luck) with the `SirensLoss`es and the
  experience, visited by `NothingGained`; the Stables' `TimedMarkChanged` and
  `CreaturesUpgraded`, neither by `NothingGained`. Their slots against the army the hero held as
  its walk began: `Held::army`, new (the observation's own army, numbered as the original's;
  `Creatures::event` numbers the two new events). The Stables' points in play are the walk's last
  `MovementChanged` (MCL-Q39), so its bar shows them under the box as the original's.
- **Recorded** (seven, every frame exact): `find-spring` (the mana bar doubled at the box's
  close), `find-spring-full` (the hero's mana written, the lists drawn again), `find-spring-again`
  (the drink, the hero off and on again: 75), `find-sirens` (a boat's hero, its army written: 55
  experience, the status window's 7, 2 and 1 after the box), `find-sirens-none` (three lone
  creatures: 134), `find-stables` (the bar raised under the box), `find-stables-both` (four
  Cavaliers: the Champions' picture, the Champions after the box).
- **Left** (*provisional*): a level the Sirens' experience reaches shows its dialog with the
  status window already redrawn (the original redraws it after the levels, at
  `visit_and_update`); the box's experience under a scenario's level limit (MCL-Q93). Judgement
  Day holds none of the three (its templates), so the window game is as before.

### 5.46 The battle's hidden cursor and the mouse-over's marks (M5 T10b, T10d)

The second hand test's T10b and T10d (cut by the user, 2026-12-03; the log's "M5's second hand
test").

- **The battle's cursor in play (T10b).** A hosted battle's cursor (`Hosted::cursor_at`) is
  hidden while a ray, a stats popup or an animation hides it; play's host then sets none
  (`set_cursor(None)`: SDL's cursor hidden, no hardware cursor held). A hardware cursor is
  *lost* only where one is wanted and SDL holds none (`h3_sdl::Window::cursor_lost`: the image
  could not be made again at a new scale); only then is it drawn in the frame. The map after a
  battle sets its own again (`hw` forgotten, the cursor renewed), as before.
- **The mouse-over's marks (T10d, `MCL-STUB-23` narrowed).** What the hint's mark is kept by is
  the engine's (`engine::hover`'s `marked`): the once-per-hero objects' marks per object
  (`OwnMapHero::marks`), the team's weekly marks per object (`Object::visited`), a kind's
  once-mark until the next battle shared by every kind of its number (`ObjectKind::Bonus`,
  `FountainOfFortune`, `Sirens`), the day's or week's mark of a type (`MagicWell`, `Stables`).
  The `[hover]` table writes it per object (`scopes`, `[kind, key]`: 0 none, 1 the object, 2 the
  once-mark, 3 the type; none for the classes whose hint shows no mark and for a Keymaster's Tent,
  its key the colour's). A visit's events tell what changed (`engine::visits::marks`): a find
  marks unless it gave nothing (`NothingGained`: visited, full, emptied), or where an event marks
  it (`ObjectMarked`, a once-mark or a timed mark gained; the once-per-hero objects' marks come
  with no event, their gain tells them); `KindKnown` its kind. Play's find carries them
  (`Found::marked`) and the timeline gives them to the mouse-over with the find's flag (after its
  first boxes, or at once without a box): each object of the scope marked, each object of the
  class and subclass known. A recording's live part writes no scopes and its finds no marks: as
  before. Not followed until the next view: a once-mark a battle in the view drops, an asked
  object's mark (its answer sets it), a Keymaster's Tent's key.

### 5.47 A seat's turn after its hero's cast (M5 T10c)

The second hand test's part 3 (cut by the user as "a dead stack drawn alive", 2026-12-03).

- **What the seat reads.** A battle hosted in play is a seat (`h3_battle_client::game_seat`): no
  engine runs there, and each turn the game serves is the battle `h3_view::remote::seen` folds
  from the seat's record (`Battle::serve_turn`). The pointer reads each turn of the timeline from
  the served turn it pairs with (`pointer::pair`), skipping the turn a hero's cast leaves: the
  cast starts no turn, so the same stack's turn is served again, told apart by the heroes' casts
  this round (`cast_left`). A turn that pairs with none reads the opening's battle with no legal
  commands.
- **Found** (the record `m5b-out/Judgement Day.player-1.jsonl`, its battle replayed as the seat
  grows it): `seen` took the heroes' casts from the panel's turns, which fold them only at a
  turn's start; the turn served again after Blue's Shield (n68) still counted none, so the
  pairing stopped there and every later turn of Blue's read the opening's battle: the cursor
  refused everywhere (no legal command), the army info window showed the opening's 4 Beholders,
  and the mouse over their hex (the Troglodytes' attack from 137) marked them, so
  `Timeline::enter` stood their corpse up. The engine's events, the timeline's counts and deaths
  were right throughout; the battle's own presses went on from the served turn, which is why the
  game went on. The stuck cursor T10b took for the drawn cursor's was this too.
- **Built** (`cross-lane`, the client lane's crates, the user's consent): `seen` folds the heroes'
  casts this round through every event (the snapshot's, 0 at each round's start, one more at each
  hero's cast); `Timeline::enter` skips a stack its pose shows dead by then (a corpse is no stack
  `battle_mouse_stack` marks: a stale mark stands nothing up). A server's seat had the same fault
  (E17 M5 T6b1's `seen`): fixed with it. The seat's spell book now sees the round's cast, as a
  battle fought here does.

### 5.48 Play's sounds of the second hand test (M5 T10a)

The second hand test's sounds (cut by the user as one task, 2026-12-03): the shell's music under
the game's first cover (part 1), MCL-Q90 answered (part 1g), the music under the day's sound in
the original (part 4c).

- **The menu's music under the first cover.** Read: `game_main`'s play (`play_run` 0x4EFC58)
  stops the effects only (`effects_stop_all` 0x4EFC7B), never the music; in a hot seat the
  adventure manager's start asks the terrain's track (`adventure_view_enter` 0x4075BB) and then
  covers the first turn (`covered_view_new_week` 0x40769D), whose `music_fade_out` 0x59B010 holds
  the music's lock (+0xA8) that the request's thread holds while it fades `MainMenu` out and opens
  the terrain's track: the cover fades the terrain's track, never the menu's, and a focus regained
  after it (`music_resume` 0x59AC00) asks the terrain's track again. Play cues the same (the
  map's start's `Cue::Music` at 0, then the cover's `Cue::Fade`), and the music's model, run on
  that sequence, fades the menu's track out and holds the terrain's silent; but play's fade comes
  at once, and a focus regained while the menu's track still fades out brings it back
  (`music_resume`'s rule, the track playing asked again, the one pending replaced). The kit's log
  (`m5b.txt`) shows a focus's loss and regain as the first lines of every view the shell starts
  (parts 1 and 2), none in part 3's first view (its own window): play's start in the shell's
  window gives the user's Windows a blip, after which `MAINMENU` played on until the start asked
  the terrain's track at the OK. Not reproduced here (no Windows). **Built:** in the client's
  profile a regain under a cover leaves the music faded (`audio::music_follows_focus`): it comes
  back at the turn's start, its track asked; the cover's sound and the effects follow the focus as
  before. The original's profile resumes it (the original's regain after its cover's lock: the
  terrain's track under the cover; play's: the track fading). The blip's cause is the shell's
  window's (the client lane's inbox).
- **MCL-Q90 (b).** A forced build of the date's window already shown (a hero's or a town's
  selection, a key's step: `status_window_choose` from 0x41800B, 0x4174BC, 0x4090FE) sounds
  `newday.wav` again in the original's profile only (`Loop::choose`: `date_window`'s `sounds`);
  in the client's the window is built again silent. A turn's start and a cover build it with its
  sound as before. The comparisons run in the original's profile: nothing recorded moves.
- **The music under the day's sound (part 4c), read again:** nothing in the day's or the week's
  sound lowers the music (§5.42's reading stands: `play_sound_async` only services the stream).
  What the user heard fade in a single game is, inferred (not recorded), the computers' turns
  between the human's days:
  each starts its own music (`next_player_turn` 0x4C7542, `AITheme0` to `2`), the terrain's track
  fading out under it, and the human's start asks the terrain's track again, `AITheme` fading out:
  the music falls and comes back around the new day's sound while the computers think. Play asks
  the same tracks (`Sound::computer`; the human's start only since E24 M8, design-m8 §8.53), but
  its computers' turns end at once (`MCL-STUB-5`), so
  the terrain's track comes back where its fade began (MCL-Q12's fix) after an instant's dip. In
  the hot seat the cover's fade is play's as the original's. **Built:** nothing; it comes with the
  computers' turns (E31 increment 2, `MCL-STUB-5`'s note).

### 5.49 A hero's cast and the turn that goes on (M5 T11a)

The third hand test's part 2 (cut by the user as "the battle after a cast", 2026-12-04): after a
cast the battle's cursor stayed the plain pointer, the "blocked" one after the options, the
acting stack's movement shade gone; the map's options and cursor after that battle.

- **Found.** Not the seat's turns this time: the record (`m5c-out/Judgement Day.player-1.jsonl`,
  Blue's battle with two Blesses, rounds 2 and 3) replayed as `serve_turn` serves it pairs every
  human turn, against the finished timeline and the waiting one at each served turn (T10c's fix
  holds). The track: every action's start makes it busy (the pointer, the movement overlay
  cleared), and only a turn's start (or Auto Combat's stop at the computer's cast, E17 M6 T5b2b)
  ends that; a hero's cast starts no turn, so the human's stack stayed busy until the next
  stack's turn: moves not taken, the pointer kept, a dialog's close set the panel's frame (the
  "blocked" one). A battle fought here the same (E17's design §9.10 had the cast's return "not
  modelled").
- **The original's** (read, `action_dispatcher` 0x478D80): every action's start shows the pointer
  (0x478E3A), takes the cursor's shade off (0x478E45) and clears the movement overlay, all 187
  hexes (0x478E51), drawn again empty. After a hero's cast with no winner the turn goes on with
  no new pick (0x479C6A to 0x479C90); the overlay is drawn again only when the acting stack
  changed (0x479CD3: not after a cast); then on a human's turn here (+0x132B4, the player human)
  the mouse's hex is forgotten (+0x132D4 = −1), the log settled (0x479D6B) and the mouse posted
  again (0x479D76), without the input queue's flush; else the pointer (0x479D87).
- **Built** (`cross-lane`, the client lane's `h3-view` and `h3-battle-client`, the user's consent
  at the cut): `h3_view::mouse::track::Start::resumes`, the end of a human's own hero's cast,
  where the track goes on with the turn as the original does: busy ended, the hex forgotten, the
  log settled, the mouse posted where it rests. `pointer::hand_over` sets it for each turn's
  human's hero's cast on a turn a human plays here with Auto Combat off at the cast (Auto
  Combat's own stop keeps `hands_over`, which drops the moves the cast held).
- **The movement shade after a cast:** the original's leaves it cleared until the next stack's
  turn, a drawing slip (MCL-Q90's rule: the original's slips fixed in the client's profile, kept
  in the original's): drawn again at the cast's end in the client's profile alone.
- **The map after that battle.** The System Options button does nothing in `h3-map-view play`
  without the shell (no host lends the dialog: `Hosted::dialogs` false, the command unbuilt) —
  not the battle's doing; the shell's play opens it (part 1). The map's cursor invisible until
  End Turn (the user, 2026-12-04): on Windows only (T10b's note: X11 brings it back), not
  reproduced here; play takes the battle's last pointer (`Shown::pointer`, none outside the
  window: the map's mouse `OFF`) and the timeline's cursor per frame. Left to the fourth hand
  test with the battle's fault fixed, the view's hand-back logged (below).

### 5.50 Two humans meeting (M5 T11b)

The third hand test's part 2, findings 7 and 8 (cut by the user as "two humans meeting",
2026-12-04): on day 5 of `Judgement Day` Blue's hero attacked Red's and play ended
(`the walk began a battle`, 192 ms later `the turn's time ran out`, `no human's turn runs:
play ends`, exit 0); before, on day 4, Red's hero had walked up to Blue's without Blue's hero
ever drawn in Red's view. Two causes, two parts (the user's cut at the start: both, one pull
request, `cross-lane`).

- **T11b1, the battle.** Reproduced on the replay (`m5c-out/judgement-day-replay.toml`, its 58
  first commands restored, the 59th played through the host): after the attack the engine lists
  the battle's legal commands for Red alone (its stack acts first), none for Blue, while the
  adventure turn is still Blue's. `HotSeat::turn` took "the human who may act now" as one with
  legal commands whose turn runs: none, so Blue's view took its turn as passed at its next
  tick and the session found no human's turn. A battle of two humans was built at T9b with the
  attacker acting first (`DUEL`, Red's Pikemen against Blue's); a faster defender was never met.
  **Built:** while a held battle is open, the human whose turn runs and who fights it
  (`HotSeat::fighting`, acting, `state.battle(p)` some) is the human in turn, whichever side is
  to act; the battle's seat plays the other side's commands as before (`HotSeat::serve`). A level
  -up held first, as before; after the battle's end as before.
- **T11b2, the hero not drawn.** Red's record told Blue's hero walking into its sight in Blue's
  day-3 turn only as `HeroStepped { hero: 1, from: None, to: 15,25 }`, no owner, type or boat
  (MCL-Q53, `SRV-STUB-3`): the fold could not add it, so every later view of Red's lacked it.
  **Built, the engine's** (`cross-lane`: the adventure lane's `h3-adventure`, `h3-game`'s town
  rows, the server lane's `h3-protocol`, protocol **v104**): `AdventureEventKind::HeroSighted
  { hero, hero_type, owner, pos, boat }`, told just before the step, jump or garrison exit (Leave
  and Swap) that brings the hero into the sight of players that did not see it, `seen_by` those
  alone (ADV-FOG-004's sentence; its type from the game's store of details, none without, as
  `h3_game`'s observe gives no hero info then); a landing's sighting carries no boat (a viewer
  that sees only the land tile is never told `Landed`). The wire's `AdventureEvent::HeroSighted`,
  folded as the observation shows it (the map hero and its info put in id order; a second
  sighting not duplicated). The fold's gate's "heroes in sight" part agrees on all 50 457
  viewer-commands of the golden replays: `SRV-STUB-3` lifted. The walk's step loop pays a set
  difference and a branch (the adventure workloads: `AdventureState::apply` +2.8 to +3.0 %, each
  workload +0.002 %, every gate kept).
  **Built, the client's** (*provisional*, M5's review list): a view set up again from where it
  was left (`HotSeat::since`) folds into its start snapshot every hero the record since brings
  into sight that the start does not show, on the tile it first came into sight on; its step
  into sight is then taken unseen onto that tile (`turn::record_walks`, MCL-Q44's rule), its later
  steps a known hero's. On the replay (before the hand-over's rule below): Red's day-4 view
  started with Blue's hero on 15,25, its walk to 12,20 drawn. Since that rule a sighting in another
  human's turn is in the view's start already; the fold-in serves a computer's turn in sight
  (`MCL-STUB-5` ends them at once yet), the hero standing on its tile from the view's start, a
  few seconds before the original would show it. A whole record's viewer (the drawn scripted
  games, the record's start the game's) still leaves such a hero out (MCL-Q53 (c)): its look is
  told now, a later change can take it the same way.
- **The hand-over** (found by T8's test with the originals,
  `a_week_s_first_view_keeps_its_cover_s_box_for_the_player`, once Blue's view knew Red's hero):
  a view set up again from where it was left plays the other turns' walks in its sight first, and
  the loop takes another human's walk for a computer's turn in sight, after which a human's turn
  starts uncovered: Blue's day 8 lost its "Blue's turn." box again (T7b's finding by another
  route; on `master` already wherever a reveal had shown the other human's hero, as in the third
  hand test's "Blue saw Red's approach"). The original replays nothing at a hand-over (§5.31:
  the cover, the box, the wait, then the view): a hot seat's humans share the screen and saw the
  other's turn live. **Built** (*provisional*, M5's review list): `HotSeat` notes every other
  human's view as seen through as a human's turn is about to end (its End Turn, or its clock's,
  `HotSeat::elapse`), and play sets each view up from the later of where it was left and where it
  was last seen (`HotSeat::start_of`, the facings the view left's; a first view too): only what
  followed (the computers' turns, the turn's start) is played before the cover. (**Undone** by
  MCL-Q97 (b), below: the views set up from where they were left again, the cover put first.) A view whose last
  hero another's turn beat starts on its selected town (`paint::played_start` centred on it; it
  needed a hero before).

- **Not changed:** a hero a viewer's own walk reveals (`GameReveal`'s heroes) is folded into the
  seat's view but not added to the view's live part during that turn (`engine::played` reads the
  reveal's objects and boats only): by reading, it shows from the viewer's next turn's start;
  not met in the hand tests (MCL-Q94).
- **Recorded** (MCL-Q97, M5's follow-up, 2026-12-05; the user's cut: one sequence, play changed
  only if the original replays): `seat-walk-in-sight` (`seq-seat-sight`): Red's hero walks three
  steps east by its key (100, 600, 1100) on tiles Blue's hero explored at the game's start, Red's
  End Turn (1600), Blue's cover and box, the OK (2100), Blue's view from 6160 (the wait's 4 s).
  Blue's first frame shows Red's hero standing at its walk's end, facing as it left, and the
  frames after it change only the objects' step (both heroes' flags) and the date's window: the
  original replays nothing of another human's walk at a hand-over. **MCL-Q97 answered (a):** as
  built (T11b's rule: a view set up from where it was last seen), no change to play.
- **MCL-Q97 (b)** (the user, 2026-12-05, at M8 T0: the original's slip, no reason not to show
  it; in play for every profile, the viewer of recordings keeping the original's, so
  `seat-walk-in-sight` stays as recorded). **Built** (M5's follow-up, *provisional*, M8's review
  list): play sets a human's view up from where it was left again (`HotSeat::start_of`,
  `passing` and the seats' `seen` removed); where the record since holds another's turn first
  (another human's walks in its sight, a computer's later), `Painter::play_seat` puts the
  viewer's cover before it (`Cover::replay`: a `NextTurn::first` made of the live part as the
  game's start is, the viewer's box, its four buttons as a computer's turn since tells), and that
  turn loses `first`. In the loop (`timeline::hand`) the cover, the box and the wait run as any
  hand-over's, but its start starts no clock: after the box (and the timed events', none in play:
  `MCL-STUB-8`; once read they belong to the viewer's start after the replay) the cover goes and
  the turns after it play as after End Turn (`Loop::turn_proceed`: each another's in sight as a
  computer's turn, at the computer's walk speed, under Blackout Computer none, its music a
  computer's track), then the viewer's day starts uncovered and its clock with it
  (`Loop::ai_end`, the seat's `timer` set there); play's session's clock stays held until then
  (`Session::started`). A human's turn shown so has kind 5's value 0 (`play_seat`): its sand and
  glass hidden and never stepped (`status::turn_window`, `OtherArt::stepped`; the human branch of
  `status_other_turn_step` 0x4536F0, §5.2). A hero another's turn brought into sight stands on its
  sighting tile from the view's start (T11b2's fold-in), its walk from there. Tests: the loop's
  `a_replay_s_cover_plays_the_turns_its_view_missed_then_the_viewer_s_start` (`ai-walk`'s Blue as
  a human), play's `a_week_s_first_view_keeps_its_cover_s_box_for_the_player` (Judgement Day:
  Blue's cover and box, Red's day-8 walk after the OK, then Blue's week's box) and the hot seat's
  `a_hero_come_into_sight_in_another_s_turn_starts_the_view_set_up_again`.
  **Since E24 M8 T11** (the user, 2026-12-23; design-m8 §8.64) the replay starts at the box's OK, while the
  cover's sound plays, and looks as the original's Replay Opponent Turn.

### 5.51 The battle's start and sound in play (M5 T11c)

The third hand test's part 2, findings 2 to 4 (cut by the user as one task; at its start the user
took all three in one pull request, `cross-lane`, and said the map's track had played through the
whole battle): a freeze at the battle's start, the map's music in the battle, no click on Wait
and the panel's other buttons. Measured on the kit's game (`m5c-out`'s replay to Blue's day-2
attack on the Royal Griffins, played through the host; a release build, two CPUs).

- **The freeze.** The switch fades in the battle's first frame (drawn at the walk's reply,
  `first_live`: about 150 ms at the click); at its end `battles::host_game` loads the battle
  again from the seat (`Ground::load_game`, 120 ms) and `Prepared::start` decodes its sound
  (`audio::Library::load`: 141 clips, the 194-second combat track and the six end tunes,
  350 ms): about 540 ms on the battle's first frame, standing. The original's `battle_start`
  plays its start sound, fades the map out, loads and draws the battle in the black, then fades
  it in (§5.19). **Built** (*provisional*): the tracks a battle asks of the host's music
  (`h3_battle_client::window::battle_tracks`: its opening's combat track and `TUNES`) are decoded
  ahead on the map's track threads from the walk's or the answer's reply that begins the battle
  (`audio::Player::ahead`), kept by the host's sound, which the battle's library then leaves
  (`music kept, 6 kept`); measured 540 → 225 ms (the clips 50 ms, the load 120 ms left: the
  battle's own, the client lane's).
- **The map's track in the battle.** The original lets the terrain's track play on into the battle
  (the adventure manager's exit, §5.19) until the start sound ends (`battle%02d.wav`: 3.7 to
  7.2 s), then asks the combat track, which fades in after the terrain's 0.9-second fade-out.
  Play does the same: a model test of the hand-over (the host's music playing the terrain's
  track, `host_game` on a window of SDL's dummy drivers) heard `COMBAT04` about 7 s after the
  hand-over. Not
  reproduced as the user heard it; two ways the combat track is lost, found and fixed:
  - *A regain within the request's fade-out* (`music_resume` 0x59AC00: the track the thread
    opened last asked for again, the pending one replaced): a focus lost and regained during the
    terrain's fade-out after the combat request brings the terrain's track back for the whole
    battle (the model, both profiles before). §5.48's blip at play's start in the shell (the
    menu's track on under the first cover) is the same rule. **Built:** in the client's profile a
    pending track stays the one to come (`h3_ui::music::Music::focus`, MCL-Q95); the original's
    profile as read.
  - *A track still decoding at the hand-over* (a terrain change at the walk's last steps): the
    battle adds none of the map's tracks, so the music's thread waited for it through the whole
    battle and never opened the combat track (silence). **Built:** the host's sound is lent only
    after every decoding running joined (`audio::Library::settle`, in `Player::lend`; at most
    the track's decoding, about 180 ms, in that case alone).
  - **The report** (for the fourth hand test): `host`'s lines tell the battle's library and
    device, the music at the hand-over and each change of its track and of the focus with its
    millisecond since the hand-over (`battle: 7150 ms in, the music COMBAT04`).
- **The buttons' click** (E17 design §13.1's "Not modelled"): `button_press` 0x456860 plays the
  buttons' sample (`button.wav`) at 0x40 as a DEF button goes down (E27 M2 T6a's reading).
  **Built** (the battle client, both profiles): the panel's enabled buttons sound at the mouse's
  press, at the mouse back over the button it holds (0x4563A2) and at a hotkey's key down
  (0x4565E7); not at the release. The message boxes' and the result window's buttons
  (`h3_ui::message`, `Outcome` carries no sample) and the stats dialog's still play none (the
  client lane's inbox); the options dialog's DEF buttons keep their 127 (E17's *provisional*).
- **Not changed:** every battle of play has the same opening (MCL-Q96): the window's battles take
  `Source::seed` 0, so `h3_view::sound::opening` draws the same start sound and `COMBAT04` each
  time.

### 5.52 The attack beside a guard and the options' close (M5 T11d)

The third hand test's last two findings (part 2's first: the hero next to the Royal Griffins
showed no attack cursor; part 1's: the options' "Return to game" closed with a noticeable delay).
The user at the start: both in one pull request, `cross-lane` in the server lane's `h3-protocol`,
MCL-Q37 answered (a) for the guarded tiles.

- **The attack beside a guard.** The original's cursor over a tile its pathfinder reaches is the
  attack when the tile's vision word has the guard bit (`tile_cursor_kind` 0x40E280, §4.10's
  reading; `Hover::kind`), a tile within a monster's 3 × 3 block (ADV-MON-005). In play the
  mouse-over's facts are a record's start, which writes no guarded tile (MCL-Q37: the engine's
  view holds none), so every tile beside a monster showed the move; the monster's own tile showed
  the attack (its class). The engine's reach knows them (ADV-MON-006: a guarded tile is a path's
  end), its `Moves` answer did not say which. **Built:** `wire::game::Moves::guarded` (protocol
  v109; the reachable tiles' nodes, ascending; `Moves::guarded_tiles`), filled by
  `map::game::moves` from `AdventureState::guard_of` (the engine's own test, h3-adventure
  unchanged); `h3_map_view::reach::Reach::guarded` from it; `Hover::cursor_by` takes the reach's
  guarded tiles in play in place of the facts' (a capture's bits for the recordings, unchanged).
  Only the tiles reached today: the original's cursor over a guarded tile beyond them counts its
  days, which the engine's answer does not give (MCL-Q37's rest).
- **The options' close.** Measured in the kit's log (`m5c.txt`, part 1's second game: seven
  Returns, a frame 253.5 ms after its time). After a hosted dialog closed play drops its next
  frame (`maker.recycle`) and asks the whole redraw at the close's millisecond, then the main
  loop waits for input before drawing: with nothing due, `WAIT_MS` (250 ms) or the next input,
  so a still mouse kept the dialog's last frame up to a quarter of a second. **Built:** the wait
  is none while a whole redraw is due (`window::wait_ms`, a hosted dialog's or battle's end), both
  profiles: the original draws the screen at the dialog's close. A battle's end took the same
  wait up to the next change's time.

### 5.53 A hero a walk reveals, the battle loaded once, the cursor after a battle (M5 T12)

The fourth hand test's part 2 (the log's "M5's fourth hand test"; the user's cut: one pull
request, `cross-lane`).

- **A hero the viewer's own walk reveals** (MCL-Q94 (a)). The view's heroes were its start's
  alone (`paint::for_live`, the mouse-over's facts and the timeline's list, by index); a hero a
  walk's `GameReveal` shows was drawn from the viewer's next turn. **Built** (*provisional*): the
  reveal's heroes the view does not show join the walk's `Sighted` (drawn as a start draws a hero
  it never saw turn: its type's class, its owner's colour, its boat under its flag, facing
  right); the loop appends each after the map's heroes at the walk's first step (a record tells
  the reveal there, MCL-Q39), the draw carrying its look (`Draw::seen`) for the painter, the
  mouse-over its hint and cursor. The original draws it as the fog lifts.
- **The battle loaded once.** The first frame of a battle in play is drawn at the walk's or the
  answer's reply from a seat of the battle (`first_game_frame`); at the fade in's end
  `host_game` loaded it again from another (the drawing, the sounds, the ruleset: 120 ms) and
  decoded its clips. A seat keeps its own state (its numbers, its questions), so the load is
  kept, not the seat: `Ground::reseat` hands the loaded battle a fresh seat of the same battle
  (its opening the load's). The clips are decoded with the first frame (`Prepared::library`,
  `Setup::library`), the tracks left to the map's side (T11c). What stands at the fade in's end:
  the start, about 15 ms.
- **The cursor after a battle** (Windows only, not reproduced). The battle and the map share the
  window's hardware cursor (`h3_sdl::Window::set_cursor`, which shows it at each image); play
  sets the map's at the hand-back. **Built:** the report tells the cursor SDL holds and shows at
  the hand-back and at the map's first frame after it, which sets the map's cursor again; the
  window's F9 is logged. The next hand test's lines say where it is lost.

### 5.54 The cursor after a zone's fight, a random monster's attack picture (M5 T13)

The fifth hand test's part 1 (the log's "M5's fifth hand test"; the user's cut: both in one pull
request, reproduced here first and the fix verified here, the user's rule since, process doc
"Checkpoints"). Both were the fight a monster's zone begins, where the walk stops beside it
(`Loop::tell_found`'s live branch, §5.33): Blue's day-2 walk to 22,22 beside the Royal Griffins
at 21,21.

- **The cursor unseen after the battle** (the third, fourth and fifth tests; taken for Windows'
  and for the casts' at T11a and T12c). Reproduced headless: after the won battle the monster's
  dissolve (`Loop::dissolve`, the original's `killfade.82M`) hides the mouse, and its end for a
  fight told where the walk stopped (`Then::Visited`: the visit's end, `Loop::visited`) never shows
  it again; a fight from beside ends through the walk's end (`Then::Taken`, `Loop::walk_done`),
  which does. Hidden in the timeline, the hardware cursor was set to none and the drawn one drew
  nothing (F9 did nothing). T12c's report lines came at the hand-back, before the dissolve, so
  they told it shown. The original shows the mouse at each dissolve's end (the pile's, §5.3; the
  hero's `killfade.82M`, §5.23). **Built:** the dissolve's end for `Then::Visited` shows the
  mouse; a walk's pickup (`Then::Taken`) stays hidden until the walk's end shows it (the
  original's hide count), as before.
- **The Royal Griffins drawn attacking as Pikemen.** The attack's picture is `avwattak.def`'s
  frame twice the creature (plus 1 with the hero left of it, §5.4). For a fight told where the
  walk stopped, `Painter::record_finds` took the creature from the map file's template; the
  Griffins are a random monster there (`AVWmon3.def`, class 74, subclass 0): frame 0, the
  Pikemen's. **Built:** the creature the mouse-over's facts hold on the monster's own tile (a
  random monster what its start or a reveal made of it, `Hover::became`, §5.41), the file's
  only where the facts show no monster there; a fight from beside took the facts' already.

### 5.55 A visit's end as `visit_and_update` draws it (M5's follow-up)

M5's review list's addition 7 (the user at M5's closure, 2026-12-05: the redraw item by item
queued; the cut confirmed by the user at the task's start: as read).

- **Read** (`exe.py fn`, the address map's entries): `visit_and_update` 0x4AAAA0 after
  `visit_object` calls `minimap_redraw` with show 1, `hero_list_update` and `town_list_update`
  with (−1, 1, 0), `quest_log_state` (1), `cast_button_state` and `sleep_button_state` by the
  current player's selected hero, `status_window_choose` (1, 1, 1), `resource_bar_update` (1, 1).
  A list's update with its second argument draws **every item of the dialog** (vtable +0x14 with
  the whole range, §4.13: the chat's edit 38 over the status bar among them, which hides the
  hint), then the selected slot's frame; only its third argument shows the screen (0x4033F5,
  0x403544). So the original does not redraw item by item: both lists and every item are drawn
  into the back buffer and not shown; what the screen shows is the minimap, the quest log's
  button (`quest_log_state` shows at once with its argument), the status window and the resource
  bar, each its own rectangle; the cast's and sleep's states (their 0x200 messages) wait for a
  later show, as the hint on the screen does (memory keeps it; the back buffer's is hidden).
- **The handlers' own whole screens** (`exe.py callers 0x4032E0`): a human's first visit of the
  Fountain of Youth (0x4A26F7), the Oasis (0x4A3DB0), the Rally Flag (0x4A45DD, after its
  (−1, 0, 0) at 0x4A45C8 and before its own `status_window_choose` (1, 1, 1)) and the Watering Hole
  (0x4A7FA5) calls `hero_list_update` (−1, 1, 1) after its box, as the Magic Spring after 74 and 76
  (0x4A3710) and the Magic Well after 77 and 79 (0x4A3894) do; the Stables' movement before its
  box (0x4A60E7, §5.45). That shows the whole screen: every item as memory holds it and the hint
  hidden (MCL-Q22, the client's fix showing the mouse's again). The visited paths (the Oasis' 94,
  the Spring's 75, the Well's 78) return before it. Besides, `grant_rewards` (an event's, a
  Pandora's Box's: 0x4A0A5D), the Prison (0x4A4218) and a Tavern's visit (0x4AA191) do; the
  events keep their slot's draw (§5.3, `event_fire` inside the step: not `visit_and_update`'s
  path), the others are not built.
- **Built** (`timeline`, `finds`): `Find::lists` gives where its handler shows both lists and the
  whole screen (`Lists`: `Kept`, `Before` the Stables' movement, `After` the four movement
  objects' first visits, the Spring but emptied and the Well but visited), carried by
  `Found::lists` (a recording's find and a live or record's visit's, `paint`). The first box of a
  `Before` find shows them first (`Loop::draw_lists`); a find's first visit's end shows them for
  an `After` one, else the hero's slot as before (§5.44); then `Loop::visit_redraws` for every
  visit's end the timeline builds (`found_end`, `visited`: an answer's end, a visit with nothing
  more to show, a visit from beside before its step's end): the minimap, the quest log's state,
  the status window built again (`Loop::choose` forced) and the resource bar shown; the lists and
  the hint as the screen shows them. A visit's end whose hero cannot move on shows the whole
  screen (`hero_list_update` (−1, 1, 1) at 0x4081B9 and 0x409167, `Loop::cannot_move_on`), Move
  Hero off, Next Hero by the kingdom (`find-swan-pond`'s 0 0 at 1060).
- **Checked:** the eighteen T9c2 and T9c3 sequences and every other sequence and situation as
  recorded (`h3map.py drawn`: every frame the same); a test of a visit whose end changes the
  town list's item, the quest log and the hint (shown: the quest log; kept: the town's item and
  the hint; an `After` handler's: every item, the hint hidden; a `Before`'s: every item with its
  box open).
- **Left:** a later visit's box (`Told::Plain`: the Oasis' 94, a Windmill emptied) ends without
  `visit_and_update`'s redraws (nothing they show changes there: the status window the same
  hero's); the Prison's and a Tavern's whole screens (no find of theirs).

### 5.56 The battle loaded off the window's loop (M5's follow-up)

M5's review list's addition 10 and the epic's decision "No freeze for loading content" (the user
at M5's closure; the cut confirmed by the user at the task's start: the window game measured, no
`cross-lane` change needed).

- **Before:** at the walk's or the answer's reply play loaded the viewer's battle in the window's
  loop for its first frame (`battles::first_game_frame`: `Ground::load_game`, the first frame,
  `Prepared::library`'s clips; §5.53), so the map stood still for that time just as the hero
  set off.
- **Built** (`h3-map-client` alone; `h3-battle-client`'s types all `Send`): `battles::Loading`
  starts `first_game_frame` on a thread of its own from the session's opening seat with a copy of
  what a battle loads with (`Battles::loader`: the source, the keys, the settings, no record's
  battles) and the tracks the map's side decodes (`Player::ahead`, T11c, still on the loop's
  side, already threaded); the loop takes it once done (`window::loaded`: the first frame to the
  painter, the next frame made again, a fade in made ahead meanwhile showing black), or waits for
  it at the hand-over (a line says how long). A newer battle's load drops an older one's.
- **Measured** (the kept window game `judgement-day.window.txt` under Xvfb, `h3play.py run
  --measure`: no frame read back; the report's new line at each hand-over, the frames shown since
  the load began and the latest of them): the Griffins' battle (day 5, the walk's reply at
  9 885 ms) 17 frames, the latest 39.7 ms late, before; 18 frames, 14.0 and 18.9 ms in two runs
  after, the load done off the loop 170 to 200 ms after the reply. Red's attack on Blue's hero
  (day 8): 12 frames, 51.9 ms before; 12 and 13 frames, 17.4 and 27.7 ms after (the load 156 and
  298 ms). The rest of those views' frames as before (their median 3 to 5 ms, p95 7 to 13). The
  battle's start as T12b's (the loaded battle reseated at the hand-over); the replay byte for
  byte (128 commands, day 8, final hash `0xcf678062f09a28e1`).
- **The other loads in play's loop** (listed, timed by new report lines in the same runs):
  - a view's set-up at a hand-over (`paint::for_live`: the record read and laid out, the lists,
    the live part): 30 to 44 ms, between a turn's End Turn and the next view's first frame (its
    cover), the screen standing;
  - a walk's reply read and laid out again (`Session::record`, `paint::live_walks`): 1 to 2 ms on
    this game, growing with the record (the whole record laid out at each reply);
  - an answer's and Space's revisit's reply: 1 to 2 ms (the same layout);
  - not a load: every view's worst frame (25 to 84 ms late, before and after alike) comes at an
    input's time; none of the above. Left for a measurement of its own (the reach asked of the
    engine at a selection is a candidate).
