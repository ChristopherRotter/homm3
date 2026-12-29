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

**What the session tells** (protocol v171, `cross-lane`): the original draws the map under every pixel no covered piece's
picture draws, so a tile at an opening's edge shows in part. The engine told the pictures of those tiles alone whose
centre shows, which would leave holes along every edge. Since L8 each piece's *touched* tiles are harvested beside its
covered ones (`touches`, the pack's `[town.puzzle]`, on the tiles as they are drawn) and the pictures are told of every tile
an uncovered piece touches (`h3_game::puzzle_opened`); one of them off the map has the frame of the map's edge the original
draws there (`PuzzleEdge`). The tiles' codes (`Puzzle::tiles`, the env's too) and every hash stay as they were (MCL-Q557 (a), the user, 2026-12-29).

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
others' turns told the viewer something of the map, its fog too (MCL-Q556).

**After a load** (L8b, the review's R-l8-1): the original's save keeps the turn records (`turn_records_write` 0x49DC60 from
`saved_game_write`, `turn_records_read` 0x49DAC0 from `saved_game_load`, whatever the save's kind), so the button shows them
there too. Ours keeps no second store in the save: the re-run of a loaded game's commands tells its players again from the
last round on (`GameSession::restored_told`: the game as it stood before the last turn's end of the player whose turn runs,
then what each command since told, as it did then), so each seat's record holds the others' last turns; a server's game hosted
again after a restart or from a save does the same into the records its seats fetch (`reopened_told`). The first view of a
loaded game begins where its turn stands (`Seats::loaded`), so its loop has no other's turn: the host sets those of the seat's
record up beside it (`Seats::others`, `others_play::Kept`) and, asked by the button (`Screen::Replay`), shows a loop of them
alone over the map (`reach::Hosted::again`), a key or a button its end. The other humans of a loaded hot seat begin their next
turn with all they missed since their own last one, before the save too.

### §9.85 The order of an unseen object (MCL-Q558)

`place_object_tiles` 0x505B20 puts an entry on every tile of a picture's rectangle, also where the picture is empty, and
`tile_draw_insert` 0x505230 compares a new object at an equal layer with the one it walks past alone. So an object between two
others can decide which of them lies on top, on a tile where it draws nothing itself. A view is told an object by the cells it
draws (L8), so one that reaches a seen tile with empty cells alone is unknown to it, and it orders the two without it. The
real-asset gate (`h3-map-view check-assets`, `orders_by_unseen`) counts where that changes what shows on the shipped maps: see
MCL-Q558 for the count and the choice.

## L8b — The scenario information in play (§9.86 to §9.89)

### §9.86 The window

`scenario_info_run` 0x513740 (the options' button 3, the key I) runs in a campaign's game the campaign's own screen
(0x4590C0), else the dialog of `scenario_info_players_create` 0x567290: (18, 7), 763 × 585, no shadow, `GSelPop1.pcx` at
(393, 0) and `AdvOptBk.pcx` at (0, 0). **Every item stands at its place on the scenario screen less (3, 6)**, so ours is that
screen (E27, `h3_view::shell::scenario`) in a mode, `Scenario::informing`, its corner at (15, 1):

- **Gone:** the list, Show Available Scenarios, Random Map, Show Advanced Options, Begin and the options' two title lines; in
  their place GENRLTXT 662 (bigfont, colour 8, centred, (55, 18, 334, 59)).
- **Disabled:** the difficulty's buttons, the game's selected; the duration's bar.
- **The rows** (0x5693A0), one for each colour in the game that the map lets anyone play, 50 px apart: the flag a picture
  (`adopflg*.pcx`, no button), the bar, the player's name, who may play the colour by the map, the handicap's name in a game of
  several humans alone, the town and the first hero as the game was begun, the bonus as drawn; no arrow.
- **The flags** (0x5698C0) by the viewing player's team.
- **The procedure** (0x5699C0): a right press on a town, a hero or a bonus shows its popup, on the flags the teams' dialog, on
  another item its help; Back (Escape) ends it; nothing else is taken.

Lent to play as Save's screen is (`Dialogs::information`, `in_play::informing`), on another player's turn too; a host without
the shell's dialogs (the map client's own window) keeps the notice.

### §9.87 What it tells

- **The conditions in the game's own words** (`h3_map_view::scenario_information`): the victory's (0x5139E0, GENRLTXT 229 to
  235, 319 to 326 and 669), 234 after a special one where the standard one counts too; the loss's (0x513800, 225 to 228), a
  day limit as month, week and day. A town is a castle (318) while it has a Fort, a Citadel or a Castle, else a town (49); a
  monster by its creature and the part of the map it stands in, by thirds of the map's side: the west and the east column's
  three parts, and **the middle for the whole middle column**, as the original's comparisons at 0x513CF8 to 0x513E0B have it
  (not north nor south; the rumour's own test is another, GAM-RUM-004).
- **The facts** are the view's (names, handicaps, bonuses, conditions, the heroes' looks) and one answer of the game's,
  `GameQuery::Scenario` (protocol v172, GAM-SCN-001): the map's header, the difficulty, each player's faction and first hero as
  begun, the towns and the monster the conditions name. The original shows all of it to every player, a Random choice of
  another as it was drawn; an observation still keeps another's faction to itself (MCL-Q559).
- **The duration's** record from the turn's limit; a server's limit that is none of the eleven shows as unlimited.

## L9 — The quest log (§9.90 to §9.99)

### 9.90 The window (read 2026-12-28)

Read whole: `quest_log_open` 0x52E430, its dialog `quest_log_create` 0x52D8C0, the rows
`quest_log_item_text` 0x52E270, the bar's callback `quest_log_scrolled` 0x52E170, the procedure
`quest_log_proc` 0x52E410, the vtable `quest_log_vtable` 0x640648; its three callers
(`adventure_command`'s id 5 at 0x409AC8, `hero_screen_proc`'s item 128 at 0x4DD5BB,
`swap_button_click`'s 85 and 86 at 0x5B1140 to 0x5B1170).

- **The window:** (205, 32), 389 × 535, whoever opens it; the flags 2 (**no shadow**), the arrow cursor
  set. Items in the executable's order: 0 `QuestLog.pcx` whole in its own colours (the title is in the
  picture; its torn edge is index 0, clear: what lies under shows there); **1 to 16 the rows**,
  `smalfont.fnt` colour 1 centred at (45, 122 + 20 k), 285 × 20; 17 the bar (335, 112), 16 × 343, not
  blue (`OvButn2.def`), its page 16, no keys; 0x7802 the OK `QLexit.def` (324, 470), 32 × 32, **Enter its
  only key**.
- **There is nothing else:** no picture of a quest, no hint and no status line, no right press's text, no
  click on a row, no deadline, no reward. Its procedure is the base's (`dialog_proc_base`: the turn's
  time and a kept network message close it) and the message box's (the OK).
- **The list** (at the opening alone): the Seer's Huts, then the Quest Guards, each in the map's order,
  whose record holds a quest, whose bit of the colour is set and whose type has a log text. An expired
  quest stays; one completed by anyone is gone. The bar's ticks are the count less 15, so it moves from
  seventeen quests on. A row past the list's end is not written (it was empty and stays so).
- **Whose:** the adventure screen's the viewing player's; the hero screen's the **hero's owner's**; the
  meeting's only for the viewing player's own hero, the **current player's** (the same but in a network
  trade: MCL-Q565).
- **The button** (`quest_log_state` 0x4039B0, §4.1 of E24) is lit by the same tests; the hero screen's
  and the meeting's are always lit, so they open an empty log too.
- **Sounds:** `button.wav` as the OK goes down (`button_press` 0x4568B8, the ledger's row set); the bar
  and the opening none (`scripts/exe.py sounds`: no site from 0x52D8C0 to 0x52E6B0).

### 9.91 A row's text

SeerHut.txt's record **5 × type + 1** ("log") in the column of the seer's or the guard's variant
(`seer_hut_log_text` 0x574070, `quest_guard_log_text` 0x572D60), with the quest's **list** (its vtable
+0x18) and a hut's seer's name. The list by type: 1 the level, 2 the primary skills above 0, 3 and 8 the
hero's name (its record's, so the map's own), 4 the creature's plural, 5 the artifacts, 6 the
counted creatures, 7 the resources above 0, joined as in the hint (§4.12 of E24); **9 an empty text**
(0x572650), and its log record (46) is empty too: a quest to belong to a player is in no log and lights
no button. The custom texts of a map never show here. The three variants' log texts are the same in the
English files; the form is chosen by the variant all the same.

Built: the keys `map.quest-log.1` to `.9` (`clients/text/keys.toml`), `h3_map_view::quest_log` (`text`,
`rows` of the engine's log, `lists` the button's state), `hover::contents::quest_list` split out of the
hint's text.

### 9.92 What the engine tells (protocol v170, `cross-lane`)

The view's `quests` (ADV-QST-011) had every fact but three, each now told with the entry
(`QuestLogEntry`):

- **`variant` and `seer`** (ADV-QST-014, MCL-Q564): the original draws both as it reads the map
  (`quest_init` 0x56CB80, `seer_hut_load` 0x574A1D: the r-th of the 48 names no hut before it has) and
  keeps them for the game. The engine draws them as the setup stream's last draws
  (`AdventureState::draw_quest_words`), keeps them in the static map and hashes them after the quests'
  block, on a map with quest objects alone: no other draw, hash or version moves.
- **`hero`**: the id of the hero a mission names, only where the map gives it a look of its own
  (`h3_game::HeroLooks::named`, kept with
  the words), so that its own name shows (`GameObservation::hero_looks`).

An ally's quests (MCL-Q331 (b)) are L5's: `AllySeen::Held::quests`, laid into the screen's view by
`town::played::lay_in`.

### 9.93 In play

- **`h3_ui::quest_log`** (common): the layout's `[quest_log]`, `layout`, `Open` (`press`, `moved`,
  `release`, `key`, `key_up`, `sounds`, `draws`). **Over the map** `crate::quest_play` hosts it: the button
  and its key ask it of the host (`Loop::quests_asked`, `Hosted::quests`), on another player's turn too;
  it sends nothing, so a server's seat needs no more than its view. The button is lit at a view's start
  by the engine's log (`engine/panels.rs`) and set again at every visit's end (`visit_and_update`
  0x4AAAA0's `quest_log_state`): `Hosted::log_lit`, told from the session's view after each reply as
  L1's treasury is (`crate::purse`, §9.10). **Over the hero screen and the
  meeting** it is their child (`hero::Child::Quests`), every input its own until its OK.
- **`MCL-STUB-103`** and **`MCL-STUB-220`** lifted, `MCL-STUB-7`'s notice of the quest log gone from
  play (`Notice::Quests` is left to a loop whose host takes no quest log).

### 9.94 The recordings

`clients/map/quest-log/set.toml`: **32 recordings, each exact twice** (`h3map.py quest-log`, 2026-12-29),
six situations: twelve quests of the types 1 to 8, the huts' before the guards' (`few`, by the button and by
Q, from the hero screen); every deadline passed (`few-expired`: the same picture); forty and seventeen
quests under the bar (its arrows, its track, its thumb dragged, let go, let run off); rows wider than
their 285 pixels (`long`: cut at the row's end, the rest wrapped out of its height); no quest (`none`);
two huts from the meeting (`meeting`); the OK held and left, closed by a click and by Enter onto the map,
the hero screen and the meeting; a row clicked, the right button on a row and on the OK, Escape and Q:
nothing. The type 9 quests of `few` are in no row, as read.

The original draws its own variants and seers' names, so the harness writes the engine's into its game
(`h3quests.py`, `write_words`), and the visited bits of all but the first object (its `visits`); the
first is visited by a step in the game, whose end lights the button. Compared inside the window's box, but
where its picture is clear (9 627 pixels of the torn edge): what lies under shows there in both.

**Not recorded:** an ally's garrison hero's (its log is the same window; the owner's quests are the
engine's test); a turn's time running out over it (the base procedure's, as every dialog's); a network
trade's meeting (MCL-Q565).

## L10 — The Kingdom Overview (§9.100 to §9.109)

*Nothing yet.*

## L11 — Sounds and small ones (§9.110 to §9.119)

*Nothing yet.*

## L12 — Records, and what was never recorded (§9.120 to §9.129)

*Nothing yet.*
