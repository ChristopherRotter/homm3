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

The press, the held box and the popups of monsters and heroes are M6's (§6.58); this increment adds every other
right press of the adventure screen (`MCL-STUB-146`) and the level-up offer's. *Provisional* is the inner
structure alone.

## 9.30 What a right press shows, and every text of it

**The path of the press.** `adventure_manager_procedure` 0x4089D3: a control's message 0x200, subtype 0xE, with the
right button's flag (+0xC, 0x200) goes to `panel_right_click` 0x402E70 first; only where that returns 0 to
`adventure_click` 0x4097E0. No test of whose turn it is on either: every press works on any player's turn.

| Under the mouse (the dialog's item) | Shown | Where |
|---|---|---|
| a hero list's portrait 15 to 19, or the hidden frame over it 39 to 43 | the slot's hero's quick view (`hero_popup` with its last argument 0: without a shadow); an empty slot nothing | centred on (508, the item's top + half its height), kept on the screen |
| a town list's picture 32 to 36 | the slot's town's quick view (`town_popup`, the same) | the same |
| every other item with a pair of texts (`panel_hint_index` 0x402C50) | the pair's second text, Help.txt's record 291 + n, column 1 (`map-help.<n>`) | style 4, at (592 − w, (600 − h) / 2 − 10) |
| the status window's items 2000 to 2200 | GENRLTXT 110 | style 4, centred on the screen |
| the map (item 0) | the tile's (`tile_click_path` 0x40A5D0's right branch) | by the cell |

- The pairs: the minimap 0, the rim (the area 2) 1, the buttons 3 to 12 their id less 1, the arrows 12, 13, 15 and 16, the
  heroes' movement and mana bars 20 to 29 14, the bar's amounts and their pictures' areas 18 to 24, the date 25. A disabled
  button tells its text too (its state's bit 8 is not tested). The minimap's own right branch (0x40A0D8, GENRLTXT 55)
  is never reached: its pair 0 is taken first.
- **Nothing** over an empty slot's portrait, picture or bars, over the status bar (pair 26: the chat's edit 38 lies over
  it and takes no right press) and over the frame's own pictures. All recorded (`popup-panels`).

**A tile** (`tile_click_path`): off the map the whole click is dropped (0x40A610), so the text's own case of it
(GENRLTXT 111) never shows (recorded, `popup-ground`; the first reading had it shown). Not explored: GENRLTXT 62. Else by
the class recorded at the tile, whatever part of the object lies there: 34 the hero's (the selected hero, lifted off its
tile, at the view's middle), 54 the monster's, 98 the town's, 33 the garrison's (§9.31), every other class
`object_popup_text` 0x4137C0, read whole. It tells of the hint's tile (`hint_tile` 0x40AFB0: the object's entrance) what
the hint tells, in lines of its own:

| Class | Text |
|---|---|
| 0, 3, 26, 36 (land) | the special ground's name, else the terrain's (TerrName.txt, table 0x6A5E84, `terrain-name.<n>`); where `tile_diggable` 0x4FCCF0, GENRLTXT 331 on the next line |
| a visit's bonus, its mark | "\n%s" (0x6603C0) the bonus; "\n\n%s" (0x6603C4) the mark, the tent's too; the Lean To's (39) mark alone behind a space, on the name's line (MCL-Q517) |
| an owner (dwellings, lighthouses, gates by colour …) | "\n\n" and the owner's line |
| a mine (`mine_hint_text` 0x40D670, separator "\n") | its name, its owner, its guards, a line each |
| a creature bank (16: "\n"; 24, 25, 84, 85: "\n\n") | its mark or its guards, without the hint's brackets |
| guards (`army_description_text` 0x40ABE0, its argument set) | GENRLTXT 203, then each kind once, its stacks together, by its count's size word (form 2) and plural; after the first behind ", " and 238 |
| a shrine, a Witch Hut, a Scholar's tree (what it teaches) | "\n" before what it teaches, "\n\n" before the mark |
| a Seer's Hut 0x5743E0, a Quest Guard 0x572E40 | "\n\n" and the quest's text |
| every other | its class's name |

The box has style 4 with the text at (8, 8) or beyond: x = max(32 · column, 8), y = max(32 · row, 8), moved back so that
x + w ≤ 600 and y + h ≤ 552 (0x415B25 to 0x415B70). A line of coordinates (0x415AAA) hangs on the global 0x6989C8, which
nothing sets: not built.

**Built:** `h3_map_view::popup` (`Stand`, `PopupOf`) with `popup::text` (the texts and their places), `timeline::popups`
(`Loop::popup_of`: what lies under the mouse), `hover::PanelItems` (the bar's pairs). A comparison's `[[popup]]` table
tells what memory says beside the hint's facts: `text = { diggable }`, `town`, `garrison`, `skill`, with the mouse's
`point` (`h3map.py`'s `popup_toml`).

**Sounds:** none: no popup of this section plays a sample, nor does the press.

## 9.31 A town's and a garrison's quick view by the viewer's level

`town_popup` 0x4167A0 and `garrison_popup` 0x416F80 (both read for their levels by the town and adventure lanes:
TWN-VEW-001 to -003, ADV-GAR-006): 3 for the owner's team, a hero of the viewer's with Expert Visions in reach or the
Rogue's day; else a town by the viewer's taverns, 2 with two, 1 with one, 0 with none, a neutral or enemy garrison alike.

- **`town_quick_view_create` 0x530120** (the town screen's list's dialog, 194 × 186): the picture, the name and the fort
  at every level; the hall, the garrison hero's mark, the silo and the income at 3 alone. The background in the owner's
  colours, a neutral town's in the viewer's.
- **`garrison_quick_view_create` 0x5307D0:** the same picture in a dialog of 188 × 182, recoloured for nobody: the picture
  stays loaded, so it shows the colours of the last town's quick view, the file's own (blue) before the first (recorded,
  `popup-garrison-colours`; MCL-Q518; play keeps them across its views, `Session::quick_colours`); the name
  is the class's (`object.33`, an anti-magic garrison's too) at (77, 13), 110 × 24; then the army.
- **The army** (`quick_view_army` 0x530990), packed: nothing at 0; the creatures at 1; each with its size word (form 0) at 2,
  with its count at 3. A town with a garrison hero shows that hero's.
- **The place** 0x530CA0: the middle on the cell's corner, held within 799 × 599, as a hero's (§6.58).

**Built:** `popup::towns`. **Recorded:** `popup-towns-0` to `-3`: own, ally's, enemy's and neutral towns and garrisons under
none, one and two Taverns and under Expert Visions, the lists' rows among them.

## 9.32 In play: what the engine tells, and what stays hidden

- The loop asks the host at the press (`Loop::popup_asked`), `h3_map_client::popup_play` lays it out from **the view as it
  stands then**: a town's and a garrison's level and army as the view shows them; an object's hint built again from its view
  (`engine::popups::hint`, the mouse-over's facts are a turn's start's), with the lore of the hero selected now.
- **One query is new:** `GameQuery::Tile { at }` → `TileGlance { diggable, guards, seer }` (ADV-INF-009, protocol v171), because the
  view held neither whether ground can be dug nor the guards' kinds (the hint alone tells one creature or none). It
  answers for explored tiles alone, every failure alike; a kind's word, never a count; a guarded pile's guards not at all
  (they are in no hint); a Seer's Hut's seer to the player whose hero visited it. Over a server the box shows once the
  answer came.
- **A quest's text** comes from the viewer's quest log (L9's `QuestLogEntry::variant`, `seer` and `hero`): the `[hover]`
  table's `quests` rows (`engine::hover::quest_row`), so the mouse-over's hint has it too. A hut whose quest is done is in no
  log and keeps its seer's name in the original (the record's bit stays): the popup shows it by the glance's `seer`
  (`engine::popups::met`), the hint not yet (`MCL-STUB-160`).
- **The box shows at once.** Under a held popup nothing moves on the map, and the window, looking for its next change,
  ran the loop 600 s ahead: about a second in which it did nothing, so the box came late or not before the release (M6's
  popups too, and any dialog over a still map). In play it looks a second past its clock and further on at each pass
  (`window::look_ahead`, `dialogs::host`), wakes at once for a popup asked, makes the frame made ahead again, and gives the
  loop the box after the millisecond shown.
- **What the original's popup gives away, built as it is** (MCL-Q516): the ground over a buried event cannot be dug, so the
  missing line betrays it. The dig itself tells the same (`TWN-QUIRK-35`).
- **On another player's turn** a press works alike, and tells what the seat's own view tells (a hot seat's screen player's).

## 9.33 A level-up's offers

`level_up_dialog_proc` 0x4F9780, subtype 14 on an offer's picture or frame (2010 and 2012, 2011 and 2013): the skill's
description at the level the offer reaches (SSTRAITS.TXT's column, `secondary-skill-text.<n>`) in a box of style 4,
centred, without a picture, over the dialog; held as every popup (`popup_run_held` 0x602A40: the cursor hidden, gone at
the right button's release, or the left one's press or release, which chooses nothing).

**Built** in the three hosts of the dialog: over the map (`timeline::popups::described_act`, `Draw::described`), over the
town screen (`town_play::levels::Shown::describe`) and over the Altar of Sacrifice (`altar::LevelBox`). **Recorded:**
`level-up-help` (both offers, before and after a choice, the release by either button).

## 9.34 A message box's pictures

Each picture of a message box has a hidden frame one pixel out around it (`choice_frame_vtable` 0x63FE1C, §5.4; hidden, but
it takes the mouse in every style), whose right press is `choice_frame_popup` 0x4F0B20, read whole: a box of style 4 over the
message box, centred, by the picture's type and subtype (`message_box_picture` 0x4F4EB0's, §5.3):

| Type | Text |
|---|---|
| 0 to 6, 36: resources, gold | GENRLTXT 243 |
| 8: an artifact | its description (`artifact_description_text` 0x4DB3E0); a Spell Scroll's with its spell's picture |
| 9: a spell | its description without a school's skill (the spell table's +0x78) |
| 11 to 13, 14 to 16: luck, morale | ARRAYTXT's good, neutral and bad |
| 17, 35: experience, spell points | GENRLTXT 242, 150 |
| 20: a secondary skill | its description at its level |
| 31 to 34: a primary skill | ARRAYTXT 2 to 5 |
| 7, 10, 18, 19, 21 to 30: a crest, a creature, a town's building … | nothing |

**Built** for the boxes over the map: `h3_ui`'s `MessageBox::picture_at` (the frame under the mouse), `popup::pictures` (the
type by the picture's DEF and frame, its text), held as a level-up's offer's (§9.33). **Recorded:** `popup-box-*`.

## L4 — After a battle (§9.40 to §9.49)

*Nothing yet.*

## L5 — What the engine must tell: texts and lists (§9.50 to §9.59)

*Nothing yet.*

## L6 — A computer's turn as the original shows it (§9.60 to §9.69)

*Nothing yet.*

## L7 — A click or a key stops a walk (§9.70 to §9.79)

*Nothing yet.*

## L8 — The adventure options, the dig, the puzzle map (§9.80 to §9.89)

*Nothing yet.*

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
