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

*Nothing yet.*

## L10 — The Kingdom Overview (§9.100 to §9.109)

### 9.100 What it is (L10, read 2026-12-28)

The original's window of a player's heroes and towns, opened from the map alone: the panel's button 3 or **K**
(`adventure_command` 0x409E51, its only caller). E09 T64 had read its rules in part (the town's upgrade and dismissal);
L10 read it whole: `kingdom_overview_open` 0x51E8D0, `_page` 0x51E330, `_create` 0x51FA40, `_draw` 0x51BD50, `_click`
0x51EE50, `_hover` 0x520E30, `_proc` 0x521960, the bar's callback 0x51FA20, the flags' 0x51E670, 0x51E7C0, 0x51E7F0, the
backpack's 0x522470, 0x5225D0. **No artifact and no creature moves between heroes in it**: every change is a creature
dialog's (a dismissal, an upgrade), a hire's, or a window's it opens. Built: the model `h3_map_view::overview` (`facts`,
`laid`, `open`), hosted by `h3_map_client::overview_play`, recorded by `h3-map-view overview` (`h3_map_client::overview`).
The engine told every fact but one: the day's gold, a query (§9.101).

### 9.101 What it shows

800 × 600 at (0, 0), the background and the title in the viewing player's colours. **The frame's items** in order
(0x51FA40):

- 0 `OvCast.pcx`; 197 `OvTitle.pcx` (22, 4), 702 × 20; the four empty rows 201, 401, 601, 801 `OVSlot.def` frames 0 to 3 at
  (23, 25 + 116k), 701 × 113.
- **The flagged objects:** 39 `FlagBack.pcx` (731, 45); 40 + k `FlagPort.def` (739, 47 + 57k), 50 × 50, k 0 to 6, with its
  count (`%i`, `smalfont.fnt`, right) at (739, 81 + 57k), 50 × 16; none: both hidden.
- **The mines:** 29 + r `OvMines.def` frame r (20 + 80r, 494), 68 × 54, its count 20 + r (`%d`, centred) at
  (20 + 80r, 539), 68 × 20. **The day's gold** 27 centred at (590, 539), 126 × 20 (`player_gold_income` with 1), under the
  area 28 (590, 505), 126 × 57.
- 36 `TStatBar.pcx` (9, 555) and the status line 37 (9, 556), 730 × 18, centred.
- The buttons: the flags' `OvButn4.def` 61 × 18 at x 733: 12 the first (y 4, frames 0, 1), 13 the last (466; 2, 3), 15 one
  back (24; 4, 5), 16 one on (446; 6, 7); 195 the heroes `OvButn1.def` (748, 493), 196 the towns `OvButn6.def` (748, 528),
  0x7800 the exit `OvButn1.def` frames 3, 4 (748, 563), 48 × 32 each.
- The bar 10 (4, 4), 16 × 482, `OvButn2.def` over `sliderV.pcx`; the resource bar (`resource_bar_create` with 1: the town
  screen's, items 1001 to 1015).

**A page** (0x51E330): its button disabled, the other enabled; its top row held within the rows less four, then to 0; the
bar's ticks the rows less three past four, else one, and its value; the title's labels 110 on, `medfont.fnt` centred
(Overview.txt 0 and 1 of the heroes' page, 3 to 5 of the towns'; **2, "Artifacts", is never shown**). **A row** k: its
items' ids 200 × (k + 1) and the numbers below, 116 apart.

**A hero's row** (0x51D0C8): 2 `OVSlot.def` frame 4 (5 with the backpack shown) (22, 24); 103 the large portrait (27, 30);
186 its name (97, 31); 154 + i its primary skills held to 0..99 (102 + 36i, 82), 182 + i `pskil32.def` frame i
(100 + 36i, 50); 187 `ILCK30.def`, 188 `IMRL30.def` (value + 3) at (246, 52) and (246, 77); **its stacks closed up** side by
side, 36 apart from (28, 101): 105 + slot `cprsmall.def` frame creature + 2, 112 + slot its count (`tiny.fnt`, right); 193
`un32.def` (398, 30); 189 `pskil32.def` 4 (352, 29) and 190 the experience (346, 49), in thousands from 10 000 (`%dk`); 191
`pskil32.def` 5 (302, 29) and 192 the spell points with their most (294, 49); 158 + i `secsk32.def` (433 + 36i, 29); 139 the
label (GENRLTXT 259) (294, 71); then **one page of artifacts**: 119 + i `artifact.def` (292 + 48i, 90), 44 × 44, the worn
positions 0 to 8 or 9 to 17 (**the nineteenth, the fifth misc, on neither: MCL-Q572**), one without an artifact hidden; or
130 + i eight of the backpack from its place on, round, at (316 + 48i, 90) with the arrows 194 (291, 90) and 195 (697, 90);
last the pages' buttons 128, 129, 138 `OvButn3.def` 108 × 16 at (386, 70), (498, 70), (610, 70), the current one selected,
their captions GENRLTXT 260, 262, 263.

**A town's row** (0x51BFC3): 2 frame 6; 3 its name (96, 32); 4 `itpt.def` (27, 30), the town list's picture; 51 `itmtl.def`
(91, 55), 52 `itmcl.def` (133, 55; frame 3 no fort); 68 its day's gold (180, 77); 53 the garrison hero's portrait (265, 30),
5 + slot the garrison's stacks (its hero's army where one stands) 336 + (0, 36, 72, 108; 18, 54, 90 on the second line, 37
below), 12 + slot their counts; 48 and 54 + slot, 61 + slot the visitor's from 497 and 568, **whoever stands on the entrance**
(+0x10: an ally's hero too, 0x51C6DA); 97 and 47 the labels (GENRLTXT 266, 267); then each dwelling **ever built** side by
side, 37 apart: 69 + index the creature (78 + 37k, 102) and 83 + index the week's growth `+%d`, 19 + index (431 + 37k, 102)
and 33 + index what is available; a Dungeon's Portal of Summoning with a creature last (99 to 102, GENRLTXT's no growth).

**Facts.** The heroes are the player's list's (a garrison hero is in none), the hero screen's facts each
(`hero::of`), the towns the view's with the town screen's answers (`GameQuery::TownScreen` for each town whose row shows:
its growths, its stacks' upgrades). The mines count by the engine's object kinds; an abandoned mine is a flag. **The
flagged objects** stand by kind where a kind is first met in the executable's records: the mines' and Lighthouses' (85,
82), the dwellings' (a dwelling of one creature its class 17 subclass, the two of four 80 and 81), the garrisons' (83, 84 the
anti-magic one), the player's Shipyards (87); within a record list the map's order (`facts::place`). **The day's gold** is
the engine's `day_income` (GAM-RES-003), told by the new `GameQuery::Income` (protocol v169, the asking player's alone).
*(The original writes 17 into the class byte of every owned dwelling of four creatures as it builds the list, 0x5208E0: a
write into the game with no effect found; not ours.)*

### 9.102 The clicks

**Either button** at its press (0x200/12 and /14, `kingdom_overview_click` 0x51EE50), a box of style 1 for the left, 4 (held)
for the right:

- A hero's: the portrait `hero_screen_show` with 1 (no Dismiss); a stack `creature_dialog` at **(119, 20)** with the hero and
  no town, the left's with its Dismiss while the army has more than one stack; so **a specialist's Upgrade** is offered as
  anywhere away from a town (`creature::open_away`, §6.71). A skill, luck, morale, a primary skill, the experience, the
  spell points, the specialty: the hero screen's texts, the last four **without their pictures**; an artifact its description
  (y 28), the Spell Book `spell_book_dialog`'s kind 2 (to look at).
- A town's: its picture answers 2, the window closes and `adventure_command` opens that town's screen; both portraits their
  hero screens, **an ally's visitor's too** (0x51F523 tests no owner; the town's own screen opens none): so the engine tells
  the town's owner what it shows (`AllySeen::Visitor`'s `AllyScreen`, protocol v169; TWN-VEW-009), read-only as an ally's
  garrison hero's (MCL-QUIRK-200); **a garrison hero's with Dismiss** (0x51F55B passes the town under him as the screen's
  no-dismiss, `hero_town_under` 0x4D7490, none for a hero on no tile; recorded), so the engine takes his dismissal
  (GAM-MAN-003, protocol v169), the town's own screen never offering it; a garrison's stack the creature dialog with the town (its Upgrade the town's alone, never the garrison
  hero's specialty: `overview::upgrade`), dismissed when no garrison hero leads it or it is not his last; **the visitor's with
  its Dismiss always, his last stack's too** (0x51F683: ADV-QUIRK-73; the engine refuses it, the fixed profile offers none);
  what a dwelling or the Portal has: the left the hire (`recruit_dialog_init_town`), the right its popup; a growth nothing.
- The buttons' helps (Overview.txt 6 to 10) by the right button alone, a disabled one's too; the resource bar's amounts,
  date and areas their Help.txt texts, either button's.

**A button** at its release (0x200/13): the pages; a row's page of artifacts; the backpack's arrows, a place on past eight
artifacts, **back only past nine and round one place fewer** (0x521BE2: the last place taken for the count, so back from the
first skips the last; **MCL-Q573**); the exit. **The flags** (0x51E7F0) by compares without a sign: with fewer than seven
kinds "last" begins above the first, the flags at the column's foot, and "one on" from the first leaves it out
(**MCL-Q574**).

**The keys** at their press (0x522177): Home, Page Up (four), End, Page Down (four), **the bar's thumb left where it was**
(**MCL-Q575**); with fewer than four rows End and Page Down begin above the first and the executable reads past its lists
(**MCL-Q576**: ours the first row). H, T, Enter the buttons'. Escape is no key of it.

**What a change draws.** A page's turn draws the items 100 to 999 (0x51E657), a row's change 110 to 999: **not the bar**,
whose thumb stays where it was drawn though its value is set (a press on it draws it again), and **not the background**, so
that what the old rows' slots cover beyond the empty ones stays under the new rows (frame 6 is a pixel short of 4 at the
right top, 4 of 6 at the left foot; a whole line at a row the new page has none of). The flags' moves (0x51E7E4) and a hero's
screen's close (0x51EFD9, 0x51F58D) draw the window whole; a creature dialog's and a hire's close the rows, **a hire's alone
the resource bar too** (0x51F714), so an Upgrade's gold stays unpaid on it; a box's nothing. While a hire runs the exit's
button shows disabled (its Recruit has the exit's id, 0x7800). Recorded: `scroll/towns`, `creatures/upgraded`, `hire/hire`;
**MCL-Q579**. `Open`'s `drawn_bar`, `under`, `hiring` and `After` hold it.

**Kept** from one opening to the next (0x69CC54, 0x69CC58, whoever opens it): the page and both top rows; the artifacts'
pages and the backpacks' places begin anew (**MCL-Q577**: a hot seat's players share them).

### 9.103 The hover

`kingdom_overview_hover` 0x520E30 at a move onto another item than the last (a hidden item
and a disabled button take the mouse: the current page's names itself, recorded): the hero screen's hints (HEROSCRN) for a hero's items, "View %s Info" with a stack's plural or
what a town sells' singular, an artifact's name, GENRLTXT 589 over a growth, a hero's name and class over both portraits of
a town's row; Overview.txt 11 to 15 for the pages' and the artifacts' buttons; the mines' names; a flag's: its creature's
plural, the executable's own "Elementals" and "Golems" (0x681850, 0x681848), "Lighthouse", the garrison's object's name,
"Abandoned Mine", the Shipyard's; GENRLTXT 256 over the income; the resource bar's hints; else the empty line. **Over an
empty row more than one past the last it stays as it was** (0x520E85). The row, the hall, the fort, a town's picture and the
exit: empty.

### 9.104 The model

`overview::of` (`facts.rs`) reads the kingdom from the view and the answers; `frame` and `page` (`laid.rs`) lay the items
out; `Open` (`open.rs`) holds the page, the rows, the tabs, the flags' place, the status line and what shows over it
(`Child`: a box, a creature dialog, a popup), and answers each input for its host: a box to lay out, an engine's command, a
hero's screen, a book, a hire, a town, the close. The keyed answers write no hover (the original's loop reads the mouse at
its next move). `creature::Whose::Unled` is the hero's army a town's creature dialog shows without its hero.
*Provisional:* the wheel moves the bar as the client's other lists' do.

### 9.105 In play

The timeline asks the window (`Loop::kingdom_asked`) where its host takes it (`Hosted::kingdoms`), else its notice
(a record's view has no kingdom): the map stands under it, updated whole at its close as after a town's screen; closed for
a town, that town's screen opens from black (`Closing`, `town_play::BLACK`). `overview_play::Overview` keeps the session
lent at each call: the view read again after every change, each shown town's screen's facts asked once and after each
change, a server's as they come (the row meanwhile the view's). Over it: the hero screen without Dismiss, the book, M6's hire
(`TownCommand::Recruit`). **On another player's turn** everything shows and nothing changes: the creature dialogs' buttons
but the OK disabled, the hire read-only. **Its fades** (0x602C50, 0x5FF460): the map's out (½ at 50 ms, ¼ at 100, black at
150), the window's in (¼, ½ at 200, whole at 250), its own out likewise, then the map's in or the town's; an error or the
turn's end closes it at once. No freeze: its own assets decode under the map's fade.

**Sounds:** none of its functions starts a sample (`docs/exe/sounds.toml` lists no call site in 0x51BD50 to 0x5225D0); its
buttons press through `h3-ui`'s standard button (`button.wav`), as the windows' over it.

## L11 — Sounds and small ones (§9.110 to §9.119)

*Nothing yet.*

## L12 — Records, and what was never recorded (§9.120 to §9.129)

*Nothing yet.*
