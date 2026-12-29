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

### 9.96 A quest object's visit (read 2026-12-29)

`seer_hut_visit` 0x573670 (`visit_object`'s case 83) and `quest_guard_visit` 0x572B60 (case 215):

1. No quest (a hut's cleared by its completion), or the deadline passed: a hut sets the colour's bit and shows SeerHut.txt's
   record 1 in the column `crt_rand % 3` with its seer's name; a guard without a quest does nothing, an expired one shows
   record 1 in its variant's guard's column and sets no bit.
2. The colour's first visit: the proposal (vtable +0x14); a later one that fails the check: the progress text (+0x10).
   Then the bit is set.
3. The check passes: a yes/no box (style 2) of the completion text, a hut's with its reward's picture. Yes: the take
   (+0xC), then the hut's reward (`seer_reward_give` 0x573C80) with **no box** and the quest cleared, or the guard off the
   map (`artifact_pickup_remove` 0x49E170: a pickup's sound, its dissolve). No: nothing.

- **A default text** is SeerHut.txt's record 5t - 3 (proposal), 5t - 2 (progress) or 5t - 1 (completion) of the type t (1 to
  9), in the columns 1 to 3 (a seer's variants) or 4 to 6 (a guard's), with the quest's list (§9.91), a level or a colour in
  lower case; a monster's with the third of the map it stands in (`direction_names` 0x6A5C48: ARRAYTXT 148 to 156; x < w/3,
  up to 2w/3, past it) and " underground" (0x683228) below. A hero or a monster the map does not name builds none.
- **The progress text** names what the hero lacks alone, in full amounts, of skills, artifacts, creatures and resources, and
  shows those pictures alone; the map's own text stands whole. The engine tells which entries (`QuestText::Progress`).
- **The days left** ("deadline less today", record 47 after a space) follow every proposal but resources' (0x571B42) and the
  progress texts of a level, a hero, a monster, "be a hero" and "be a colour's"; not those of artifacts, creatures and
  resources (0x56FADA, 0x570ABF, 0x571A2E); the skills' own text with a deadline, their **default without any test**
  (0x56DC82): without a deadline to the day -1 (`MCL-QUIRK-141`; shown with the original's bugs alone).
- **Pictures** (`message_box_picture` 0x4F4EB0's types): a level 17; skills 31 to 34 with the value and bit 16 (value and
  name, no "+"); a monster 21 without a count; artifacts 8, creatures 21, resources their own, eight to a box with the text on
  each (`message_box_pictures` 0x4F7690); none for a hero or a colour. The question's by the reward's kind
  (`seer_reward_picture_value` 0x573F10): experience 17 (with Learning), spell points 35, morale 14, luck 11, a resource,
  a primary skill 31 to 34, a secondary 20, an artifact 8, a spell 9, creatures 21.
- **The borders** (`visit_object`): a Border Guard without the key ADVEVENT 18, with it 17's question (§5.4); a Border Gate (212)
  without the key 18; a Keymaster's Tent 19 the first time, then 20. Boxes of their text alone.

**Built.** `h3_map_view::quest_visit` (pure): the texts, the pictures, the reward's picture, by `Asked` (the log's quest and what
the texts name). The engine tells the rest (v171): a visited hut's seer (`Known::Seer`), the map's own texts
(`QuestShown::text`, `OfferKind::Quest::text`), the missing entries, the experience with Learning, an expired guard's variant.
The empty message's variant is the original's own draw: the view takes the three in turn (as a pickup's sound).

### 9.97 The recordings

A situation's quest takes a `deadline`, three `texts` and a `reward`; with `quest_checks` the harness writes what the selected hero
meets of each quest (`[hover]`'s `quest_checks`, `Mem.quest_checks`: the check read type by type), the map file gives the
rest (`paint::errands`). Kept texts are named by their record (`h3lod.quest_label`).

## L10 — The Kingdom Overview (§9.100 to §9.109)

*Nothing yet.*

## L11 — Sounds and small ones (§9.110 to §9.119)

*Nothing yet.*

## L12 — Records, and what was never recorded (§9.120 to §9.129)

*Nothing yet.*
