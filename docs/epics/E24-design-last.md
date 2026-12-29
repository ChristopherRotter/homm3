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

### 9.50 What the engine tells now, and to whom (protocol v169 the ally's quests, v171 the rest)

Each fact below is the original's own, read from its records; the rules carry the readings and the sources. Told means: to
the player the original's screen tells it to, by an event, by the view or by an answer to its question. No new fact is in a
view where the original keeps it from the player (`docs/06-security.md` names each).

| Fact | Rule | Told by | The client's use |
|---|---|---|---|
| An ally's quests at the visit | TWN-VEW-009, ADV-QST-011 | `GameQuery::TownScreen`'s `AllySeen::Held::quests` | L9's (`MCL-STUB-220`) |
| A gift's refusal: visited, or the Library's level | ADV-TCH-001 | `NothingGained`, `NothingWhy::Refused` new | §9.51 |
| What a visit teaches its own player | ADV-VIS-006 | `ObjectKnown` to the visitor's owner, `HeroMarked` (`SRV-STUB-4` lifted) | the map's hint, without a new view |
| What a flag shows its new owner's team | ADV-OWN-003 | `ObjectOwned` just after `ObjectFlagged` (`SRV-STUB-10` lifted) | §9.53, and a mine's hint |
| A normal week's and month's name | GAM-CAL-005 | `WeekStarted`, `MonthStarted`, the view | §9.52 |
| The monsters that ask gold: creature and count | ADV-MON-008 | `OfferKind::JoinForGold::asking` | §9.53 |
| The entrances an army defends | TWN-VEW-010 | `Moves::defended` with a hero's moves | §9.54 |
| A map's biography of a hero | GAM-HER-008 | `GameQuery::Biography` | §9.55 |
| An artifact lying on the map | ADV-PIK-007 | the view's `Object::artifact` | §9.56 |
| The player's list of towns | TWN-CAP-004 | the view's `town_list` | §9.57 |

- **Told after the command, by its difference.** What a visit teaches its own player and marks on its hero is told once the
  command is done, by comparing the visits' block with its copy from before (`OwnHeroes::tell_taught`, as movement points and
  marks are told since E16): one place for every rule that marks, a battle's end among them. The block is shared and copied on
  write, so a command that marks nothing compares one pointer.
- **A University's skills** are the visitor's alone (`KnownPart::Offered`), never its allies'.

### 9.51 The visited boxes and the Library's refusal (MCL-Q42 (a))

- **Which boxes** (each handler's first test, the hero's bit of the object; an OK's box of style 1 without a picture, before
  any question, price or level): the Arena ADVEVENT 1 (`visit_arena` 0x49E7D0), a School of Magic 72 (0x4A33E0), a School of
  War 159 (0x4A7A40), the Tree of Knowledge 147 (0x4A6710), the Library 67 and, not marked and below the level, 68
  (0x4A3280, the mark first at 0x4A3294). The other gifts (the Stone, the Axis, the Camp, the Tower, the Garden) had their
  visited boxes since E24 M5 T9c1 and lacked only the engine's word.
- **Ours:** `finds::Find::Asked` for the four that ask otherwise (their box alone), `Find::Library`'s `refused`; chosen in
  `engine::visits::shown` by `NothingGained`'s reason, in a recording by the hero's mark (`Find::of`, before the question).

### 9.52 The week's and the month's name (MCL-Q40 (a))

- **The original** draws `random_between(0, 14)` first at every week's start (0x4C87A6) and `random_between(0, 9)` for a month
  of neither a creature nor the Plague (0x4C8FCC), from its one stream; `player_turn_start` 0x4CC7D0 alone reads both, for the
  message each player sees, and the network game sends them with the turn. So the same for every player, and no rule reads it.
- **Ours:** drawn by a generator of its own from the game's seed, the day and which list, so that **no stream of the game
  moves**: a game recorded before v52 plays on as it did, its name apart. The first week and month have none: no message names
  them. A fair computer's world keeps the name.

### 9.53 The monsters' number and a freed mine's resource (MCL-Q63 (a), MCL-Q48 (a))

- **Only the offer for gold names a count** (`monster_join_for_gold` 0x4A7250 formats the stack's number and price; the free
  offer 0x4A7000 and the flight 0x4A6DF0 name the creature alone), so `asking` is that offer's alone: the player learns no
  number the box does not say.
- **A freed abandoned mine's box** takes MINEEVNT's record and the picture by the mine's own resource (its record's +0x1), not
  by its map subclass 7: `ObjectOwned::production` names it, `visits::mined` reads it, the subclass where nothing was told.

### 9.54 The swords and a visited bank's guards (MCL-Q37 (a), the rest)

- **The cursor** (0x40EA1F on): over the entrance of a garrison (33) or a town (98) not of the player's team the attack when
  an army defends it: a garrison's own (0x40EAD7), a town's by `town_defended` 0x5BDFE0 (a visitor, else its garrison hero's
  army, else its own). A neutral one too (0x40EB1B). Else the tile's kind as any other entrance's, a monster's guard included.
- **Ours:** `Moves::defended` names those entrances where the player explored them, for the hero whose moves it asks:
  `reach::Reach::defended`, one kind with a guarded tile (`Hover::cursor_in`). It is no view field: the garrison's view at
  level 0 says nothing, and a fair computer's world must show its player the same view as the game does.
- **A visited bank's guards** in its hint were on the wire (`Object::guards` once the team visited it, ADV-BNK-006): the
  client's `[hover]` table takes them now, the creature and the first count of its word.

### 9.55 A map author's biography (`MCL-STUB-102` lifted)

- **The original:** §6.9's portrait box, first case: the hero's flag +0x3D9 set shows the text at +0x3DE, an empty one an empty
  box. A map writes it for a hero type (SoD's custom heroes) or in a placed hero's or prisoner's body, the body's winning.
- **Ours:** asked as the hero screen opens and as another hero is listed (`Session::biography`, without waiting; a server's
  answer comes a pass later), kept by the open screen (`hero::Screen::map_biography`), the box's text before every other.

### 9.56 A random artifact drawn as what it became (`MCL-STUB-1` lifted)

- §2.7's picture: the copy's DEF `ava%04d` of its number, class 5; the client draws the game's own template of it (MCL-Q3 (a)),
  the comparisons the original's. `Object::artifact` names it for every artifact on the map, seen or not taken yet; its hint
  is the artifact's name, as a placed one's.
- A fair computer's world knows a lying artifact too (E31's row 32 amended): the player sees the picture.

### 9.57 The list of towns (`MCL-STUB-216` lifted; MCL-Q38 (a))

- **The original** appends a town taken to its new owner's list (`town_change_owner` 0x4C61E0) and closes the old owner's over
  it (`town_remove_from_owner` 0x5BE2D0); a new game's list is by the entrances' tiles.
- **Ours:** `h3_game::town_list` by each town's place among those taken (`h3_towns::Town::taken`), then by the tile; the view's
  `town_list`, kept by the fold from `TownCaptured`. The lists of the panels, the town screen and `Tab` follow it. A player's
  world keeps the places' order, not their numbers: which towns others took, and when, stays unknown.

### 9.58 The recordings and the game

- **The visited boxes** (`find-arena-visited`, `-school-`, `-war-`, `-tree-visited`): the hero's mark written by the situation
  (`visits`; a Tree's needs `hero = true`, its mark being the hero's own field), a step up onto the entrance, the box, Enter. The
  viewer takes a Tree's mark from its content's row, every other's from the visits'.
- **The biography** (`box-biography-map`, `-empty`): a map's text and an empty one, by SoD's customised hero types, which the
  map writer now writes (`Extras::biographies`: nothing else of the type customised).
- **The engine's draws written on the original's map:** a week's name (`rolls.week_name`) and an abandoned mine's resource
  (a `visits` entry's `resource`, the record's +0x1) are forced to what the engine drew under the sequence's `engine_seed`, so
  `game-week`'s and `battle-mine`'s boxes are the same picture in both (E24-design.md §5.13's 361 pixels and §5.21's gone).
- **`facts.window.txt`:** one map with every fact play can show without a stronger hero (§9.51 to §9.57); an undefended neutral
  town cannot be written: the game gives one without a garrison a drawn one, so the town is taken by a battle.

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
