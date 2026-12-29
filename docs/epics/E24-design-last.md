# E24 design notes, the last task

Working detail of E24's last task (`docs/epics/E24-map-client.md`, "The last task"; the sub-lane
`map-client-sub1`): its code readings, formats and layouts, as section 9 of E24's design notes. The conventions of
[`E24-design.md`](E24-design.md) hold (its addresses, the manager, each reading compared with VCMI 1.7.5 and
confirmed by captures); decisions live in the epic file, done tasks in full in [`E24-log-last.md`](E24-log-last.md).
Each increment L<n> has the sections §9.<n>0 to §9.<n>9 (L1: §9.10 to §9.19; L12: §9.120 to §9.129), under its heading.

## L1 — The visits that tell nothing (§9.10 to §9.19)

*Nothing yet.*

## L2 — The computers play in a local game (§9.20 to §9.29)

*Nothing yet.*

## L3 — The right mouse button on the adventure screen (§9.30 to §9.39)

*Nothing yet.*

## L4 — After a battle (§9.40 to §9.49)

*Nothing yet.*

## L5 — What the engine must tell: texts and lists (§9.50 to §9.59)

*Nothing yet.*

## L6 — A computer's turn as the original shows it (§9.60 to §9.69)

*Nothing yet.*

## L7 — A click or a key stops a walk (§9.70 to §9.79)

*Nothing yet.*

## L8 — The adventure options, the dig, the puzzle map (§9.80 to §9.89)

### §9.80 The Adventure Options window (`adventure_options_run` 0x41AB00)

The adventure screen's button 9 (A) keeps whether the selected hero is lifted (the manager's +0x20C), puts it back on
its tile with the view drawn (`adventure_hero_stop` 0x417680 with 0, 1), and runs the dialog 0x4051D0: at (255, 106),
289 × 387 with a shadow, `AdvOpts.pcx` in the viewing player's colours, five 49 × 51 buttons at x 25 (View World y 24,
the puzzle map 82, Dig 140, scenario information 198, Replay Opponent Turn 256), OK at (203, 313), the hint's label at
(6, 360). The keys V, P, D, I, R; Enter and Escape OK. **Disabled** (state 0x20): Dig without a selected hero; Dig and
Replay on another player's turn (`player_is_human_both`); Replay without another player's turn record
(`turn_records_of_another` 0x49DA70).

Its procedure 0x405730 reads the texts by item less 1 from 0x6A6530: Help.txt's records 370 to 374 and 376, column 0 the
hint, column 1 the right press's help. A disabled item is found by the mouse too: it has both. The item last entered
(0x65F46C) is no field of the dialog: the next window starts with it. Play's starts with none, as MCL-Q230 answered for
the Hill Fort's. **The cursor** stays the adventure cursor's arrow until the mouse enters another item, then the default
cursor's frame 1 over one (the background too) and frame 0 outside (0x40585C, 0x4058D7; recorded).

After the dialog the result's command runs (1 the view of the world with no spell, 2 the puzzle map, 3 the scenario
information, 4 the dig, 5 the replay), then, **where a hero was lifted before**, `mobilize_hero` with 0, 0, 1: the hero
chosen again, the view centred on it, its path made again; nothing where the dig lifted it already, so after a dig the
view stays.

**On the map without the window** (`adventure_key_down` 0x408C40): P, V and I on any player's turn, D on the viewer's own
with a hero selected; none of them lifts the hero afterwards.

**Ours:** the model `h3_map_view::adventure_options`, the loop's part `h3_map_view::timeline::screens` (what the host
closed and answered kept in one field of its facts, `reach::Hosted::screens`, by the millisecond asked), play's host
`options_play`; the joins in `window.rs` one block and one command.

### §9.81 The dig (`hero_dig` 0x40EC90)

Refused in this order, each a box of style 1: the points not the day's maximum GENRLTXT 57; a full backpack (64) 248;
then the hero is lifted without centring (`mobilize_hero` with 0, 0, 0); water 61; a tile not diggable 98. Else
`DIGSOUND.82M`, the Hole put on the tile (nothing drawn before the box), and either `UltimateArtifact.wav`, GENRLTXT 59
with the artifact's name after it, the artifact's own text, the terrain's track asked and the Grail given with its goal
test, or GENRLTXT 60. Last the digging's sample is waited for (`wait_for_sample` with −1), the points are 0, the status
window is built again and, as the hero cannot move, its path made again with the view drawn, both lists drawn and Next
Hero set by the kingdom.

**Ours:** the engine's `Dig` (TWN-DIG-001) decides and refuses; `screens_play::dig` turns its events or its refusal into
the boxes and what the loop shows; the Hole and the points are the record's. The Grail's place is told by nothing but the
engine's `found`.

### §9.82 The puzzle map (`puzzle_map_show` 0x41A7F0)

Shown by the options' button, P, the view of the world's button (§9.83) and an Obelisk's **first** visit by the player's
team (0x4A9872: ADVEVENT 96's box, then the map; a later one ADVEVENT 97's box alone).

- **The window** (0x52C1E0, 800 × 600): `puzzle.pcx` in the viewer's colours, `puzzlogo.pcx` (607, 3), the title GENRLTXT
  464 (BigFont, colour 7) at (607, 73), OK (`iOkay32.def` at (670, 538) in `box66x32.pcx`), the adventure screen's resource
  bar. Its constructor's end stops every sample and fades the music out (`effects_stop_all` 0x599D90 with 1), then
  `Obelisk.wav`.
- **The pieces** (`puz<code><nn>.pcx`, the code by 0x681880) are drawn in their ranks' order (`puzzle_piece_order`
  0x681F64), index 0 transparent, then the view's four corner gems; shown whole.
- **With Obelisks:** the adventure view in the puzzle's mode (TWN-PUZ-002) at the puzzle's origin, the path's cross at the
  Grail's tile, the rectangle (8, 8), 592 × 544 turned grey (`pcx16_adjust_hue_saturation` with a hue of 0.625 and a
  saturation of 0), the pieces still covered, the gems; the first picture dissolves into it in 8 steps of 220 ms where a
  piece is uncovered.
- **At its close** the sample is ended; the whole screen is updated and shown, the terrain's track asked again and the
  surroundings looked for, unless the view of the world is open.

**The cross is never ours in play** (decision 284, the user's: neither the view's place on the map nor the Grail's tile is
told, even after the dig); a recording's comparison alone draws it, and gives the objects the original's phases (play's
are 0).

- **As its loop begins** (`dialog_run_modal` 0x5FF460) the window's items are drawn again: `puzzle.pcx`, open (index 0) where
  the view is, over the gems' rims beside it (recorded: the rims show only while the pieces dissolve).
- **The view's tiles** are the adventure view's: the columns from x = 0, the first and the last 24 pixels of the rectangle's
  wide, not 32 from its left (recorded); the covered tiles' centres of the original's computer (0x52C8B0) lie 8 pixels right
  of theirs.

**What the session tells** (protocol v169, `cross-lane`): the original draws the map under every pixel no covered piece's
picture draws, so a tile at an opening's edge shows in part. The engine told the pictures of those tiles alone whose
centre shows, which would leave holes along every edge. Since L8 each piece's *touched* tiles are harvested beside its
covered ones (`touches`, the pack's `[town.puzzle]`, on the tiles as they are drawn) and the pictures are told of every tile
an uncovered piece touches (`h3_game::puzzle_opened`); one of them off the map has the frame of the map's edge the original
draws there (`PuzzleEdge`). The tiles' codes (`Puzzle::tiles`, the env's too) and every hash stay as they were. MCL-Q557.

**The scenery's cells** (`TWN-STUB-26` lifted, the user's wish of 2026-12-08; `cross-lane`): the original places an object on
every tile of its picture and draws a piece in the cells its `.msk` colours or shades (0x505B20), so a mountain whose anchor
lies below the view still shows its peak in it. A map's file holds no `.msk`; `h3_map::pictures` has the 591 scenery
pictures' cells (`pictures/cells.rs`, written and checked by `clients/capture/h3cells.py`), the hosts give them with the
map's pictures (`MapPictures::cells`, never told), and the session tells scenery by them: the puzzle's, the view of the
world's and the regular view's. A picture the table lacks counts by its masks and its anchor, as before.

**Ours:** the model and the drawing `h3_map_view::puzzle` with `scene::puzzled`, play's host `puzzle_play`; while the
pieces dissolve the inputs wait, as in the original's loop. The view is drawn on a small map of its own with a margin of
7 columns and 5 rows before its first tile: what stands at the edge is ordered among the others by its cells beyond the
view too (0x505342). Four factions' pieces leave a few pixels of the view bare (Castle 2, Tower 4, Dungeon 7, Fortress
3): the original shows the grey map in them before any piece beside them is gone, ours is told nothing there.

### §9.83 From the view of the world, and the scenario information

The view of the world's button 19 and P (0x5FCC69): the screen fades out (three steps of 50 ms, the channels shifted down
0, 1 and 2 bits, then black: `screen_fade_out` 0x6030E0), the puzzle map, which fades out in turn, the window's items and
its part drawn again. Its next message asks the terrain's track again (0x5FCB55); the surroundings stay silent until the
map looks for them. Ours: `world_play`'s `Over`, the sounds the map's loop's (`Dialog::puzzled`).

**The scenario information** (0x567290, read whole): the shell's scenario panel moved by (−3, −6) inside a dialog at
(18, 7), 763 × 585, on `AdvOptBk.pcx` and `GSelPop1.pcx`, with a row for each playing colour in place of the list (its
kind, handicap, town, hero, drawn bonus), the difficulty's five buttons disabled, Back. In a campaign's game the campaign's
own screen (0x4590C0) runs instead.

### §9.84 Replay Opponent Turn (`turn_records_replay` 0x49D7A0)

Every turn record since the viewer's last turn is undone, the view drawn and shown, then done again in order, the current
player's own without showing it; Computer Walk Speed above 4 counts as 4 and Blackout Computer as off meanwhile; a key or
a button down shows the rest no more. At the end the hero or town selected before is selected again with the view on it.

**Ours:** M8 T11's `timeline/missed.rs` shows the others' walks again at the start of the viewer's turn from the map as
their turns found it. L8 keeps that map for the whole turn (`missed::Kept`, in a single game's view too) and runs the same
stage from the button, whose end lays the present map and selects again (`Missed::back`). The button is enabled where the
others' turns told the viewer something (MCL-Q556).

## L9 — The quest log (§9.90 to §9.99)

*Nothing yet.*

## L10 — The Kingdom Overview (§9.100 to §9.109)

*Nothing yet.*

## L11 — Sounds and small ones (§9.110 to §9.119)

*Nothing yet.*

## L12 — Records, and what was never recorded (§9.120 to §9.129)

*Nothing yet.*
