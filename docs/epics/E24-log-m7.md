# E24 log, M7: done tasks in full

The full record of E24 M7's tasks (the town screen; the sub-lane `map-client-sub2`, beside the lane's
[`E24-log.md`](E24-log.md): `docs/08-work-process.md`, "Sub-lanes"). **Not start-of-session
reading:** the epic file's M7 section keeps one line per done task; read the matching section
here when a task builds on an earlier one or a decision is questioned.

## Done

### M7 T0 — M7 refined with the user (2026-12-04)

On `map-client/e24-m7-t0`, `master` at d5bb064 (the lane's `map-client/e24-sub-lanes` merged;
M6 T0's `map-client/e24-m6-t0` read on its branch, merged as #1400 before this one, then merged
in). Docs only; nothing built or captured. From the user's machine (its bridge up at the start):
the original data staged for the milestone (the four LODs, the executables and DLLs, both
`.snd`, `H3ab_ahd.vid`, `battle-videos.vid`, `shell-videos.vid`, `maps.tar`, `extracted.tar`, the
40 non-campaign MP3s).

- **Read for the proposal:** `h3_map_view::notice` (the town's notice from the selected town's
  picture, the town clicked on the map and a hero's entry; `MCL-STUB-7`); `h3-protocol`'s
  `wire::game` (`TownCommand`: `Build`, `Recruit`, `Heroes`, `Hire`, `Open`, `BuySpellBook`,
  `Market`, `BuyWarMachine`, `BuildBoat`, `University`, `Transform`, `Upgrade`; the view's `Town`
  with `TownBuildings`: the built and forbidden sets, the available creatures, the Portal, the
  guild's spells, the Aurora, the Vortex, the Pond; `TownOwnerFacts`; the garrison by slot;
  `GameQuery::TownOffer` and `ThievesGuild`; `Manage::Army` with `ArmyRef::Garrison` for the
  bars); the town lane's HANDOFF and E09's epic (increments 1 to 7 closed: every service but the
  Castle Gate and the Grail's building, which increment 8 builds); `docs/exe/map.toml`'s town
  screen (`town_screen_open` 0x5BE210, `town_screen_init` 0x5C63C0, `town_dialog_create` 0x5C34D0
  read at its start only, `hall_dialog_fill` 0x461190, `hall_dialog_proc` 0x461AB0, the recruit
  dialog's and the Transformer's readings, `town_building_name` 0x4610E0); the harness's town
  reads (`h3adv`'s `town_screen`, the hall's clicks: `clients/capture/README.md`, "Towns"); M6
  T0's answers on its branch (the shared dialogs M6's, confirmed; its order: the army's parts, the
  recruit dialog, the hero screen, ...; the Thieves' Guild not in its scope); M5's facts audit
  (design §5.29: the view reading the engine's `GameRuleset`, on M5's review list).
- **The user's answers** (four questions, each the recommendation): the scope the full town (the
  screen, the hall, the fort, the guild, the town-only windows, the Thieves' Guild's window, the
  town events' boxes, M6's dialogs hosted; the Castle Gate, the Grail's building, the Kingdom
  Overview and a siege left); the static facts from the engine's ruleset, no client table and no
  engine change; faithful first (read and recorded, drawn, in play; then the hall, the fort and
  the guild, the town-only windows with the hosting, a whole game, the closure); T1 cut in two,
  T1a the code reading in this session after T0. Asked again at T1a's start (its size: the view
  about ten functions, the panel's `town_dialog_create` 9 KB of code with its updaters): T1a cut
  into T1a1, the town's view, and T1a2, the panel (the recommendation).
- **Recorded and compared as M5** and the exit (the epic's M7 section): not asked, M5's way kept.
- **Handed on:** the lane inbox's entries for M7 (E09 T19c2's builds and the hall's offer, E09
  T63's planning note) moved verbatim into this sub-lane's inbox; E09 T70's creature Upgrade is in
  `sub1/QUEUE.md`'s (M6 T0, #1400), the creature dialog being M6's.

### M7 T1a1 — the original's town screen read: the town's view (2026-12-04)

On `map-client/e24-m7-t1a1`, stacked on T0's `map-client/e24-m7-t0` (#1402). Docs, the address
map and a table only; nothing built or captured. The original data staged at T0.

- **Cut at the start** (the user, after T0): T1a into T1a1 (the view) and T1a2 (the panel), its
  size told (the view about ten functions; `town_dialog_create` 9 KB with its updaters).
- **Read** (design §7.1 to §7.3; `docs/exe/map.toml`): `town_screen_piece_draw` whole (the frames,
  the Castle's Shipyard by the Citadel, the Mana Vortex by the guild, the outline, the click map);
  `town_screen_proc`'s frame step (150 ms, a late step not repeated, the background and every
  piece, the map's tick before each); `town_screen_hover` at its buildings and its dispatch
  (TCOMMAND's generic words, the special names, "Recruit %s" for the dwellings and hordes);
  `town_building_description` whole and the three text loaders (BLDGNEUT, BLDGSPEC, DWELLING); the
  right click's held box with the hall's icon (`town_hall_icon_defs` 0x67F578, through
  `message_box_picture`'s types 22 to 30); `town_dialog_create` at its item creations (the
  panel's ids, places and resources, for T1a2: design §7.5). Built on the town lane's E09 T52
  (the tables, the pieces' construction) and T5b1 (the halls' companions).
- **The table:** `clients/map/town/base.toml` (the eight RoE factions) and `ab.toml` (the
  Conflux), generated by a scratch script from the executable's tables (the order, DEFs, places,
  outlines; the display pieces and the companions), every name checked against the archives;
  *provisional*, read by nothing until T2 (M7's review list).
- **VCMI 1.7.5 compared** by script (design §7.4): the tables agree but 18 places (VCMI's hand-set
  ones), the Rampart's Citadel and Castle outlines (VCMI swaps them; the executable's pairs fit
  their DEFs better, measured on the frame's edge), the Castle's level 6 dwelling outline, the
  drawing order (VCMI's own `z`), the hover's text and the outline's timing and layer.
- **Questions:** MCL-Q300 (the ship needs the boat spot: a fact the view lacks; a note in the town
  lane's inbox), MCL-Q301 (the Mana Vortex's first nine steps with the fifth guild).
- **For T1b:** the view's situations and sequences (design §7.5).
- **Checked:** `scripts/exe.py check` (sizes fixed for the new loaders), `cargo xtask
  check-exe-map`, `check-docs`, `check-lane`.

### M7 T1a2 — the original's town screen read: the panel (2026-12-04)

On `map-client/e24-m7-t1a2` (from `master` after #1404). Docs and the address map only; nothing
built or captured. The original data staged at the session's start.

- **Cut at the start** (the user): the whole of T1a2 in one task (the seam offered: the panel's
  contents, then the bars, the opening and the music); the garrison bar's drawing, which M6 T1c's
  army dialog shares, read here and told in `sub1/QUEUE.md`'s inbox (the user: whoever gets there
  first).
- **Read** (design §7.6 to §7.9; `docs/exe/map.toml`): `town_screen_load` whole, the panel's icons
  and income (`town_panel_update`), the creature panel whole (the packed cells, the growth texts
  and their lines, the Portal's cell; the eighth cell mute: no hover, no popup), the town list
  (`town_screen_list_update`, `town_screen_list_slot`, its top at the dialog's creation), the two
  bars (`town_screen_bars`' arguments, the garrison bar's `garrison_bar_draw`, `_hero`, `_slot`,
  `_redraw`: H3API's names confirmed), the panel's hover, presses, commands and keys in
  `town_screen_hover` and `town_screen_proc` (the quick view, the held boxes, the resource bar's
  Help texts, Exit on Enter and Escape, Up, Down, Space), the opening (`town_screen_init` whole),
  a switch and the closing (`town_screen_done`, `town_screen_free`) with their fades, the music
  (`town_music_names`), no sample of the screen's own.
- **VCMI 1.7.5 compared** (design §7.10): the places, frames, crest and texts agree; VCMI's left
  clicks, editable name, fixed cells, growth popup's layout, town list's texts, new window on a
  switch and shortcuts are its own; the status bar's place, the arrows' left press and the
  opening's "Town Screen" for T1b.
- **For T1b:** the panel's and the screen's situations and sequences (design §7.11) beside the
  view's (§7.5).
- **Checked:** `scripts/exe.py check`, `cargo xtask check-exe-map`, `check-docs`, `check-lane`.

### M7 T1b1 — the original's town screen recorded: the stills (2026-12-04)

On `map-client/e24-m7-t1b1` (from `master` after T1a2's #1410). The harness's
town screen stills, the situations' towns' built bits, 27 stills recorded twice; nothing of
ours drawn (T2).

- **Cut at the start** (the user, the recommendation): T1b into T1b1 (the harness's still and
  every still of design §7.5 and §7.11) and T1b2 (the sequences: the opening's fades and status,
  the frame steps over time, the hover and outlines, the held presses, the switches, Exit, Enter
  and Escape, the music).
- **The harness** (the common capture harness, additive; the runbook's "The town screen's
  stills"): `h3map.py town` (`town_open`, `town_capture`, `town_live`, `run_town`): a situation
  staged as the map's, the town opened from Red's town list at the frozen clock and stepped
  through the opening's fades, the still at the first frame step 1 000 ms or more after the click,
  its digest against `clients/map/town/set.toml`'s, its live part kept in `kept/`;
  `h3mem.Mem.town_screen`, `army_slots`, `town_piece_fields`; their checks in `test_h3map.py`
  (`TownStills`).
- **The situations' towns** (`h3-map-view`): `bits`, more of the map's built bits beside the
  set's (the buildings then chosen ones), a bit past 47 refused (`a_towns_more_built_bits`).
- **Recorded** (design §7.12): 27 stills, each twice with the same screen and live part, after
  three draws were taken out of them (the starting bonus, a standard set's level 2 dwelling, a
  Golem Factory's creature); they confirm T1a2's readings of the icons, the picture, the packed
  cells, the eighth cell, the crest, the bars, the list, the Castle's Shipyard, the ship
  (MCL-Q300) and the Mana Vortex's counter (MCL-Q301).
- **Checked:** `python3 -m unittest test_h3map`, `cargo test -p h3-map-view`, clippy and fmt,
  `clients/scripts/check.sh` with the originals staged, the scoped verify.

### M7 T1b2a — the original's town screen recorded: the sequences of the view and the panel (2026-12-04)

On `map-client/e24-m7-t1b2a` (from `master` after T1b1's #1413). The harness's town screen
sequences and ten sequences recorded twice; nothing of ours drawn (T2).

- **Cut at the start** (the user): T1b2 in two, T1b2a the harness's sequences with every view and
  panel sequence (the opening, the hover, the held presses, Split) and T1b2b the switches, Space,
  the closing and the music (the sub-lane's queue).
- **The harness** (the common capture harness, additive; the runbook's "The town screen's
  sequences"): `h3map.py town-frames` (`town_sequence_inputs`, `give_town_input`, `town_state`,
  `town_lines`, `changed_box`, `town_sequence`, `run_town_frames`; `town_click` split out of
  `town_open`, fixed for a sequence: the map's frame steps, tick, redraw and mouse poll from the
  click), the right button's held presses, the timeline (numbers and labels: the topmost dialog,
  the cursor, the frame steps, the counters, the hover, the panel's items and a box's items and
  pictures, the screen's changed boxes with digests from the town's first screen on) against
  `clients/map/town/timelines/`; `h3mem.TOWN_OUTLINES`; `town_live` names what it was read at.
  Checks in `test_h3map.py` (`TownSequences`; `KeptTexts` now also holds the town's kept files,
  the stills' and the sequences', to labels). Each input is given 0.1 s of real time first (a
  build beside a recording delivered a right press late: the lane's TRAPS). The first sequence
  agreed with every millisecond's
  screen and with the sparse dumps; the map's screens before the town's do not repeat (the map's
  palettes' phase), so they keep their boxes only.
- **Recorded** (design §7.13): `dungeon-opening`, `castle-hover`, `castle-hover-plain`,
  `rampart-right`, `castle-panel-hover`, `castle-panel-right`, `dungeon-portal-cells`,
  `inferno-fortless`, `list-five-left`, `castle-split`. They confirm T1a's readings of the frame
  step (150 ms, a late step not repeated), the outline at the next step and Town Outlines, the
  hover's texts, the boxes, the eighth cell, the scroll and the split mode; they add the opening's
  fades (½, ¼ out, ¼, ½, whole in, 50 ms apart), its first step at 250, the steps' stop under a
  held box, the cell box's place (centred on the screen's height), a left press on an arrow
  giving no box, and a dwelling's own popup (`dwelling_popup_town`, for T2 to read).
- **Checked:** every sequence's second run `ok`; `python3 -m unittest test_h3map`; the scoped
  verify (`check-exe-map` asked for the two vtables' entries: `framed_dialog_vtable`,
  `quick_view_dialog_vtable`).

### M7 T1b2b — the original's town screen recorded: the switches, Space, the closing, the music (2026-12-04)

On `map-client/e24-m7-t1b2b` (from `master` after T1b2a's #1417). Eight sequences recorded twice
and one still; nothing of ours drawn (T2).

- **Cut at the start:** offered in two (the music, which needs the harness's new hook, apart);
  the user took it whole.
- **The harness** (the common capture harness, additive; the runbook's "The town screen's
  sequences", README's `xdd.c` row): xdd.c's 13. (`H3MUSIC`: `play_music` 0x59ACB0's entry jumps
  to `music_thunk`, which logs `<time> <name> <loops> <stop>` to the clock's `music`, then runs
  the entry's three instructions and goes on; the ack's twentieth field, `ACK_FIELDS` 20;
  `h3drive.music`); a town sequence's `every` (spans of milliseconds whose every screen is
  dumped: the switches' and the closing's fades) and `music` (`town_music`: `<ms> music <name>
  <loops> <stop>`); the screens after the closing keep their boxes and `-` (the town screen's
  manager gone); a frame step due while the town dialog is the topmost is waited for
  (`town_overdue`, up to four rounds of 500 reads more: the first second runs of
  `list-pair-music` and `list-three-keys` had the step after a switch's fades at T+251 where the
  first had it at T+250; the lane's TRAPS). Checks in `test_h3map.py` (`every`, `music`, the
  music lines). The silent
  captures keep the music's volume 0, where `play_music` asks for nothing: the hook logs what the
  game asks for, not what plays.
- **Recorded** (design §7.13, "T1b2b"): `list-three-slot`, `list-three-keys`, `list-five-keys`,
  `list-pair-music` (the new still `list-pair`: Castle, Castle, Rampart), `castle-space`,
  `castle-exit`, `castle-return`, `castle-escape`. They confirm T1a2's switch (the busy cursor,
  the fades as the opening's, the status bar emptied, Up and Down's bounds) and music (the
  faction's track looping with the effects stopped; the same faction's asked for again); they add
  that Up, Down, Space, Enter and Escape act at the key's release (Enter and Escape press Exit at
  the key down), a slot at its press, that Up moves the list's top whenever it is above 0, the
  frame steps' resumption after a switch, that the closing asks for no music, and a second Space
  that did nothing (an open point for T3: the situation's hand-written garrison hero suspected).
- **Checked:** every sequence's second run `ok`, the still's too, and T1b2a's ten run again with
  the overdue wait, all `ok`; `python3 -m unittest test_h3map test_h3drive`; the scoped verify.

### M7 T2a — the town screen's view drawn at the stills (2026-12-05)

On `map-client/e24-m7-t2a` (from `master` after T1b2b's #1433). The view of every still exact.

- **Cut at the start:** T1b2b was found merged (#1433); T2 offered in three (T2a the view at the
  stills, T2b the panel at the stills, T2c the sequences, cut again at its start), taken by the
  user, T2a this session.
- **Built** (design §7.14): `h3_map_view::town` (the table, `View::load`, `View::step`,
  `step_index`), `h3-map-view town <kept> --out <png>` (`h3_map_client::town`: the pieces
  checked against the kept ones, a difference a failure). The harness (common, additive): the
  stills' live parts keep their view's digest (`town_view_digest`, `view`), `drawn` draws the
  town stills (`drawn_town`: the view `exact` or not, ours against `town/kept/drawn.txt`); the
  runbook's "The town screen's stills" and "Which captures a change needs".
- **Recorded:** the 28 stills captured again (every whole digest as recorded, `ok`), their
  `view` kept; ours' view exact in all 28 at the first draw that ran (the background's name
  holds its extension: the one fix); `drawn --record` for the 28.
- **Checked:** the unit tests (the tables, the pieces' frames, the clock, every kept still's
  pieces), fmt, clippy, `clients/scripts/check.sh`, `python3 -m unittest test_h3map`, the scoped
  verify with the originals.

### M7 T2b — the town screen's panel drawn at the stills (2026-12-05)

On `map-client/e24-m7-t2b` (from `master` after T2a's #1437). Every still exact whole.

- **Cut at the start:** offered in two (the panel without the bars, then the bars, which M6
  T1c's army dialog shares) or whole; the user took it whole, the bars built once as shared code
  (the parallel plan: a shared part M7 needs first is asked of the user). At 11:00 the user asked
  for the bars first, committed and pushed alone for M6 (no pull request yet): the branch's first
  commit, `h3_map_view::garrison`.
- **Built** (design §7.15): the layout `clients/map/layouts/town.toml`; `h3_map_view::garrison`;
  `h3_map_view::town::panel`, `town::still`; `panels::resource_bar_of`; the keys
  `map.town.income`, `map.town.growth`, `map.town.portal`, `map.garrison.count`; `h3-map-view
  town` draws the whole screen (the view, the panel checked against the kept items, the resource
  bar, the cursor); `h3map.py drawn` compares each town still's whole screen (`drawn_town`).
  MCL-Q302 opened (the name's `%`).
- **Recorded:** the 28 stills captured again (all `ok`); the panel's items as the original's in
  all 28 at the first run; ours exact whole in all 28 once the map's arrow cursor was drawn at the
  kept pointer (77 pixels in every still before); `drawn --record` for the 28 (each digest the
  original's).
- **Checked:** the unit tests (the bars, the panel's rules, every kept still's items, the still's
  facts), fmt, clippy, `clients/scripts/check.sh`, `python3 -m unittest test_h3map`, the scoped
  verify with the originals.


### M7 T2c1 — the town screen's sequences drawn: the opening, the closing and the hover (2026-12-05)

On `map-client/e24-m7-t2c1` (from `master` after T2b's #1443). Eight sequences exact.

- **Cut at the start:** T2c (the 18 sequences) cut by the user in three by whole sequences:
  T2c1 the replay with the opening, the closing and the hover (8), T2c2 the held boxes and the
  left presses (4), T2c3 a selection, Split, the switches and Space (6); T2c1 taken whole (the
  recommendation).
- **Read** (design §7.16): `town_screen_hover`'s dispatch, its building and item switches and its
  end; `town_hero_hover` 0x5C7250, `town_garrison_hover_other` 0x5C8080 whole; the resource bar's
  areas (0x558D5A); the frame step's deadline (0x5D33B1); the outline's draw (0x5C32AA).
- **Built** (design §7.16): `h3_map_view::town::hover`, `town::sequence`, `View::step_outlined`
  (`Piece::outline`); the eight keys (`map.town.building` … `map.town.resource-hint`) and their
  place in the viewer's catalogue, Split's and the bars' texts by the garrison bars' keys (M6
  T1c1's `map.garrison.hint.*`, merged from `master` during the task); the resource bar's areas 1009 to 1015 in the adventure
  layout; `h3-map-view town-frames <id>`; `h3map.py drawn` over the town sequences
  (`drawn_town_sequences`, `sequences.toml`'s `drawn`, `timelines/drawn.txt`). MCL-STUB-200 (a
  dwelling's hover's creature, T2c2's).
- **Recorded:** `castle-hover`, `castle-panel-hover`, `castle-return`, `inferno-fortless` captured
  again for their frames (all as recorded). Ours: the numbers of all eight as recorded once the
  cursor's x was drawn even and the poll read the mouse before the millisecond's inputs, those
  before the frame step (`castle-return`'s step at 450 undone); the frames exact once the new
  keys reached the catalogue's list, the resource bar's hit test left the client's wide amounts
  and gained the areas, and the cursor was hidden through the fade: 169 frames, `drawn --record`.
- **Checked:** the unit tests (the click map, the item under the mouse, every text, the opening,
  the steps, the poll, the hover and its outline, Exit, what is refused, the timelines' numbers
  and their differences; the command's options and inputs), fmt, clippy,
  `clients/scripts/check.sh`, `python3 -m unittest test_h3map`, the scoped verify with the
  originals.

### M7 T2c2a — the town screen's boxes of the arrows, the amounts and the cells, the list's scroll (2026-12-05)

On `map-client/e24-m7-t2c2a` (from `master` after T2c1's #1449). Two sequences exact.

- **Cut at the start:** T2c2 (four sequences, two code readings) offered in three by whole
  sequences; the user took two: T2c2a `list-five-left` and `dungeon-portal-cells` (the held box
  and the OK box, the arrows' press and scroll, the growth box, the mute eighth cell), T2c2b
  `castle-panel-right` and `rampart-right` (the description boxes, the quick view 0x6406F4,
  `dwelling_popup_town` 0x551750, MCL-STUB-200).
- **Read** (design §7.17): `town_screen_proc`'s right press on a cell or its text (0x5D438B,
  0x5D4652: the cell's item for both, its right edge and top as `message_box`'s corner, type 21
  with the creature alone), on the resource bar (0x5D4726) and the arrows (0x5D46D1: style 4 held
  with the right flag, else style 1); `message_box_layout`'s placement of a given corner
  (0x4F6072 to 0x4F60B8); `message_box_picture`'s type 21 (0x4F5529: the plural alone without a
  count); `town_creature_panel`'s right-click text whole (0x5C5C45 to 0x5C6041: the order and the
  conditions of its lines).
- **Built** (design §7.17): `town::sequence` (`Popup`, the held box and the OK box, the cursor's
  type, the arrows' press and scroll, the list's line, the steps held while a box or a button is
  held), `town::growth` (the growth box's parts from the engine's ruleset and its text),
  `Still::growths`, `Still::panel` with the situation's towns, `TownSpec::has_fort`,
  `hover::special_name`; `MessageBox::place_at` in `h3-ui`; the keys `map.town.resource-help`,
  `.list-help`, `.growth-help`, `.growth-basic`, `.growth-line`, `.growth-plus`,
  `.growth-external`, `.fort-name` and the hordes' forms of `map.town.special`; `town-frames` with
  the packs, the boxes, the pressed arrow, the list as scrolled and the box's cursor.
- **Corrected:** the eighth cell's hover writes an empty text (T2c1 kept the last; recorded at
  600 in `dungeon-portal-cells`).
- **Recorded:** both sequences captured again for their frames (timelines as recorded). Seen: a
  held box hides the mouse (no cursor in the screen from the press to the release; the timeline's
  `cursor` the mouse manager's type 0), an OK box shows the default cursor at the press; the
  hover runs at a press's move before its box; the growth box's caption "Black Dragons" in two
  lines (the harness's label read one of them). Ours: the numbers of both as recorded and all 42
  frames exact at the first comparison; the other eight sequences and the 28 stills unchanged;
  `drawn --record`.
- **Checked:** the unit tests (the boxes, the presses, the scroll, the growth text, the placement)
  and `tests/growth.rs` (the parts with the packs), `cargo llvm-cov -p h3-map-view -p h3-ui`
  100 %, fmt, clippy, `cargo test -p h3-map-client`, the scoped verify.

### M7 T2c2b — the town screen's description boxes, quick view and dwelling's popup (2026-12-05)

On `map-client/e24-m7-t2c2b` (from `master` after T2c2a's #1454). Two sequences exact.

- **Cut at the start:** offered in two by whole sequence (T2c2b1 `castle-panel-right`, T2c2b2
  `rampart-right`); the user took T2c2b whole.
- **Found:** `master`'s Clients run red since #1456 (its new test builds a `timeline::Found`
  without #1450's `lists`): fixed in its own PR, #1458, carried on this branch until it merges.
- **Read** (design §7.18): `town_screen_proc`'s right press on a building (its cases by the click
  map's building, the hover's −1 at a press, 23 by faction), on the hall's and the fort's icons;
  `town_building_description`'s flags and the Fountain's lines (the paragraph break 0x6603B0, the
  title 0x68C3B8); `message_box_picture`'s types 22 to 30; `town_quick_view_create` and
  `quick_view_army` at their items' places; `dwelling_popup_town` and `dwelling_popup` 0x551780
  whole; `town_creatures` and the hordes' hire levels as tables.
- **Built** (design §7.18): `town::describe`, `town::quick`, `town::dwelling` (`TownCreatures`,
  `popup`), `town::sequence`'s `Shows` and the presses on the icons, the list's slots and the
  view's buildings; the hover's dwelling and horde text with its creature (MCL-STUB-200 lifted);
  `Still::quick_view`, the kept part's `recruits` and `pond`; the layout's `hall_icons`,
  `[quick_view]`, `[dwelling]`; 18 keys (the building's names and descriptions, the title, the
  pond's lines, the popup's texts) and a key form's `raw` in `h3-ui`'s catalogue (the Citadel's
  description holds a percent sign); `town-frames` with the battle's asset tables and the three
  popups; `h3map.py`'s live part keeps the town's available creatures and the Mystic Pond's draw.
- **Recorded:** both sequences captured again for their frames (timelines as recorded; their live
  parts now with `recruits` and `pond`). Seen: the quick view and the dwelling's popup hide the
  mouse while held and leave the cursor's type; no hover after a held popup's release. Ours: the
  numbers of both as recorded at the first run; at the first pixel comparison every popup but the
  description boxes and the popup's texts (the new keys missing from the client's list, then the
  descriptions read as formats), then all 42 frames exact; the other ten sequences and the 28
  stills unchanged; `drawn --record`.
- **Checked:** the unit tests (the presses, the texts, the popup's items, the quick view, the
  kept town's quick view) and `tests/town_popups.rs` (the creatures, the hordes and the silos
  with the packs against the executable's tables), `cargo llvm-cov -p h3-map-view -p h3-ui`
  100 %, fmt, clippy, `cargo test` of the client crates, `check.sh --no-coverage`, the scoped
  verify.

### M7 T2c3 — the town screen's selection, Split, Space and switches (2026-12-05)

On `map-client/e24-m7-t2c3` (from `master` after T2c2b's #1462; `master` merged in after M6
T2a's #1463 and #1464). Six sequences exact; T2 done.

- **Cut at the start:** offered in two (the bars' `castle-split` and `castle-space`; the four
  switches); the user took T2c3 whole.
- **Read** (design §7.19): `town_screen_proc`'s head (the frame step at every message, before its
  dispatch); `town_garrison_hover`'s last stack with a town and `town_garrison_hover_other`'s
  town texts from the address map (E09 T21's, M6 T1c1's readings).
- **The harness:** a town sequence keeps a live part after each change of the shown town or its
  heroes (`town_facts_key`, `<id>-live-<n>.toml`); its first run kept the key switches' parts at
  the key's millisecond (a step fell there, the old screen mixed in): kept since at a step whose
  screen shows the new town, the two sequences recorded again. A check in `test_h3map.py`.
- **Built** (design §7.19): the garrison logic shared (`garrison::Hints`, `Mode`, `Named`,
  `slot_of`, moved from `army.rs`; `town::hover`'s slot text through it); `town::sequence`'s
  `Town`, `Opening::after` and `music`, the bars' select and Split's mode, Space, the switches,
  `Screen::over`, `fading_out`, `switching`, `taken`, `list`, every input stepping first; the
  town tables' `music`; `town-frames` with a town per kept part.
- **Recorded:** the six captured again for their frames (every timeline as recorded). Ours: the
  bars' two exact at the first comparison; the switches' input and fade-out frames off at first
  ("Town Screen" drawn, the busy cursor shown: the original draws neither), then the key
  switches' numbers (the step before Up's switch at a due millisecond), then their slots, frame
  and arrows (the top moved first, the place and arrows at the load): all exact. The other twelve
  sequences and the 28 stills unchanged; `drawn --record` of the town's sequences.
- **Checked:** the unit tests (the shared logic, the selection and its last stack, Space by the
  facts after it, the switches by a slot and by Up and Down with their bounds, the arrows during a
  switch, the music, the refusals), `cargo test` of the client crates, `cargo llvm-cov -p
  h3-map-view -p h3-ui`, `check.sh --no-coverage`, the scoped verify.

### M7 T3a1 — the town screen in play from the list and the map (2026-12-06)

On `map-client/e24-m7-t3a` (from `master` after T2c3's #1469; `master` merged in after M8 T1b's
#1471, M6 T2b's #1470 and the adventure lane's F5 #1473). Done by one worker; it stopped
at a clean seam (the two map entries hosted, the switch and the closing in play), and the user cut
T3a there: T3a1 this, T3a2 the rest (a hero's entry, the visit's boxes, play's frames compared).

- **Cut at the start:** offered in two at the bars (or three, or whole); the user took two, T3a
  (read-only) first.
- **Read** (design §7.20): the switch's three paths in `town_screen_proc` (no visit, the learning
  through `town_screen_bars`): MCL-Q304.
- **Built** (design §7.20): `town::shown::TownShown` and `Still::shown`; `town::played` (the
  facts from the engine's view; MCL-Q303); `Screen::switch_place`, `give`, `tell`, `now`, a
  refused input keeping its clock; `h3_map_client::town_screen::Kit` (`town-frames` on it); the
  timeline's `Hosted::towns`, `town_asked`, `close_town`, `TownOpened`, `TownAsked`,
  `Closing::select`; `Session::town`; `town_play` hosted by `dialogs::host` (`Dialog::busy`,
  `Dialog::music` new); `Notice::TownWindow`.
- **Played:** two `h3play.py run` files on `list-three`'s map (design §7.20): every frame read
  back exact, every change the headless loop's (after the close listed in the start's host too).
- **Checked:** `drawn` of the town's 18 sequences and 28 stills (all exact, ours the same);
  `cargo test -p h3-map-view -p h3-map-client`; the coverage of `h3-map-view` and `h3-ui`;
  `check.sh --no-coverage`; the scoped verify.
- **Left** (T3a2, design §7.20): a hero's entry; the visit's boxes built and recorded; play's
  frames compared with the original's recordings. Also seen (not ours, in the lane's inbox):
  `master`'s F5 (#1473) moved Judgement Day's local-only script test.


### M7 T3a2 — a hero's entry, the visit's boxes, play against the recordings (2026-12-06)

On `map-client/e24-m7-t3a2` (from `master` after T3a1's #1479; `master` merged in after M8 T2b2's
#1478). Offered in two (the code, then the recordings) or three; the user took it whole.

- **Read** (design §7.21): `town_visit_buildings`' 585 and 586 (types 0x1F and 0x20, subtype 1),
  every box style 1 centred; the Vortex's box to the town's owner, the rest to the hero's.
- **Built** (design §7.21): `town::visit` (`Visited`, `boxes`, `stables`, `KEYS`; the catalogue's
  `map.town.visit.*`, GENRLTXT 580 to 586), `played::heroes`, `Screen::visit` and
  `Picture::Of`; `Found::town`, `TownOpened::Entered`, `Loop::entered`, `Loop::found_done`;
  `laid_live` the town before its level-ups; `Session::last_events`, `HotSeat::last_events`;
  `Hosted::open` with the boxes; `town-frames`' `visit` and `--engine`;
  `h3map.played_town_sequences`; `MCL-STUB-7` narrowed, `MCL-STUB-201` (level-ups not over the
  town screen; an opening's the engine's default at the close).
- **Recorded:** six situations `<faction>-visit` and their sequences (580 to 586, the garrison
  hero's before the visitor's); each exact at once; recorded again with the visitors' armies in
  the map (`map_army`, so that play's facts can equal them) and the Castle's garrison hero's
  written, twice, the second run `ok`.
- **Play against the recordings** (`town-frames --engine`): play's facts drawn with the
  recordings' inputs. Found and fixed in play: the display pieces and the halls' companions, the
  list's top at the opening, the Pond's none. Then every sequence whose facts an engine's map can
  hold is exact with play's facts (`castle-heroes`' cannot: the harness writes its heroes); the
  boxes from the engine's events are the original's in all six.
- **Played:** `map/games/town-visit.window.txt` on `visit-play` (a hero's walk into Coldpeak, its
  Wall of Knowledge box; Ashford's opening, its visitor's Stables box): 77 of 77 frames exact, 79
  of 79 changes the headless loop's after `Loop::under_dialog` held the map from the millisecond
  after the ask (the first run: one map frame behind); `town-list-three` still exact.
- **Checked:** the client workspace's tests (`--no-fail-fast`: all but Judgement Day's local-only
  test, which fails on `master` too: not ours); `drawn` of the town's 24 sequences (exact, ours
  recorded); `played_town_sequences` (above); the coverage of `h3-map-view` and `h3-ui` (regions,
  functions, lines 100 %); `check.sh --no-coverage` (fmt and clippy pass, its tests as above); the
  scoped verify (no failing step).

### M7 T3b1 — the bars' moves recorded, modelled and played (2026-12-06)

On `map-client/e24-m7-t3b` (from `master` after T3a2's #1484). Offered in two, three or whole; the
user took it whole, then cut it at the map's side (play's map model learns no hero leaving or
arriving outside a walk or a battle): T3b1 this, T3b2 the heroes' moves in play.

- **Read** (design §7.22): `town_garrison_click` 0x5D4C10 whole with its common end 0x5D509F and
  the portrait's select (0x5D4CA2); `town_hero_hover` 0x5C7250's modes 4, 7, 8, 9 and their
  TCOMMAND texts; `town_hero_in_click`, `town_hero_out_click` and their boxes (GENRLTXT 276, 19,
  20); `town_swap_heroes`; Space only with both heroes (0x5D4A7F); the hover again after a click
  (0x5D420F); the creature dialog's place, Dismiss and morale with a town.
- **Built** (design §7.22): `town::sequence::bars` (`Screen::ask`, `Ask`, `Heroes`, `Window`,
  `refuse`, `window_asks`, `window_cursor`, `window_changed`, `window_closed`; the creature
  dialog's idle tick), `garrison::Hints::heroes` and `Mode::{In, Out, Swap}`,
  `creature::Whose::Garrison` (`ArmyRef::Garrison`, the town's own garrison's morale through
  `h3_towns::siege`); `town_play::{Bars, Over, Chain, Fixed, Hosted}` and `refusal`;
  `town_frames`' engine lazily begun at the first ask, the windows composed over the screen;
  `Notice::TownHeroes`; the catalogue's `map.town.refused.*` and `map.stub.town-heroes`;
  `MCL-STUB-7` narrowed, `MCL-STUB-202` (no upgrade in the creature dialog over the town),
  `MCL-STUB-203` (the heroes' moves a notice in play).
- **Recorded:** the harness's `enter` (a hero's last walk step into the garrison) and a sequence's
  `refused`; situations `castle-bars`, `castle-crowded`, `castle-pair`; six sequences in two
  rounds (`castle-stacks`, `castle-enter`, `castle-refused`, `castle-swap`, `castle-split-bars`,
  `castle-dismiss`), each live part kept per change. Space's second press swaps back
  (`castle-swap`): §7.13's open point answered.
- **Found and fixed on the way:** the windows' driving moved from the model to the client (in the
  model they ran in both of coverage's builds); the model takes the pointer from the windows'
  inputs (the cursor's point); the creature dialog's idle tick moves the frames' deadline
  (`castle-dismiss`' counters); the town's own garrison's morale (Tavern, Brotherhood) and the
  Alliance's join in its creature dialog; Split's frames kept under the split dialog, the status
  bar empty after its close; a window kept when its facts fail.
- **Checked:** the six sequences exact with the kept facts and with play's (`--engine`; all but
  `castle-swap`, whose garrison hero walked in during the staging); `played_town_sequences`:
  `castle-heroes`' and `castle-visit`'s sequences still not playable with play's facts (the
  harness's garrison heroes), as on `master`; `drawn` of the town's 30 sequences (24 as before,
  the six new exact, ours recorded); `map/games/town-bars.window.txt` on `castle-bars` (41 of 41
  frames read back exact, 42 of 42 changes the headless loop's; the engine took the moves, the
  merge, the dismissal and the split); the client workspace's tests, `check.sh` and the scoped
  verify.

### M7 T3b2a — the map told of the town screen's moves (2026-12-06)

On `map-client/e24-m7-t3b2a` (from `master` after T3b1's #1491). The user cut T3b2 at its start
(offered in two, the map's side first, or whole): T3b2a this, T3b2b the moves played. The original
data staged from the user's machine at the start.

- **Read** (design §7.23): `town_visitor_to_garrison` 0x4B9FC0's rest (its list's close-up, the
  selection's clearing), `town_screen_open` 0x5BE210 whole again, `manager_run` 0x4B0C70's end
  (`adventure_full_update` with 1, 0 after every town screen), the openings' callers after the
  screen (`hero_move_loop`'s, `adventure_click`'s, `town_visit`'s and `visit_and_update`'s ends),
  `hero_list_update`'s scroll with −1, `cast_button_state` and `sleep_button_state`.
- **Built** (design §7.23): `reach::TownAfter` and `Closing::after`; `timeline::Loop::town_after`
  from `dialog_gone`, `Loop::standing_hero` (and `map_hero` taking a standing hero first);
  `hover::MapHero::off`, `Hover::leave`, `Hover::relist`; `Buttons::left` also after the
  selected visitor's move into the garrison, a choice clearing it (`choose_hero`, `choose_town`).
  Every `Closing` the client builds gives `after: None` until T3b2b's host.
- **Checked:** `h3-map-view`'s tests (seven new: the visitor in, the selected hero's slot moved,
  the garrison hero out chosen, a town's stacks alone, no mouse-over; the mouse-over's leave and
  relist), the client workspace's `check.sh` (its coverage 100 %), the scoped verify. Nothing
  recorded under Wine; no frames change (no host gives `after` yet).

### M7 T3b2b — the town screen's heroes' moves played (2026-12-07)

On `map-client/e24-m7-t3b2b` (from `master` after T3b2a's #1493). Offered in two (the host
first, then the played window game; or the builder first) or whole; taken whole by the user. The
original data staged from the user's machine at the start (it left during the release build).

- **Built** (design §7.24): `town_play::Hosted::answer` sends `Ask::Heroes` through the session
  (`MCL-STUB-203` lifted; `Notice::TownHeroes` and `map.stub.town-heroes` gone), `Hosted::sent`
  shows T3b1's refusal box in play; `engine::town_after` (new `engine/after.rs`;
  `engine::panels::lists` and `kingdom_heroes` split from `insert`, `played::seen_heroes` shared);
  play's close gives `Closing::after` at every town screen's close and notes a come hero in its
  ids (`window::come_out`, `note_come_out`); `Loop::town_after` keeps a gone selected hero's walk
  among the map's heroes, a returning hero's facing (`Loop::left_facing`) and a standing hero's
  sleep. The harness's `test_h3map` check of the sequences' stills (the sub-lane's inbox, from
  `map-client-sub1`): a sequence whose situation has no still passes (it stages its own).
- **Played:** `map/games/town-heroes.window.txt` on `castle-pair`'s map (new): 129 of 129 frames
  read back exact, 133 of 133 changes the headless loop's; a first run found the returning hero
  facing right (the selected hero's walk was not written back), fixed. Again after the change:
  `town-bars` (its last step the visitor's move now) 41 of 41 and 42 of 42, `town-list-three`
  63 of 63 and 67 of 67, `town-visit` 78 of 78 and 81 of 81.
- **Checked:** `h3-map-view`'s tests (three new: a sleeping hero kept, a returning hero's facing,
  the engine's views' `town_after` on a game), the client workspace's `check.sh`, the scoped
  verify. Nothing recorded under Wine.

### M7 T4a — the hall and its builds read (2026-12-07)

On `map-client/e24-m7-t4a` (from `master` after T3b2b's #1501). T4 written in full at its start
(T4a the code read, T4b recorded, T4c drawn, T4d in play; the queue); T4a chosen by the user.
The original data staged from the user's machine at the start; nothing recorded.

- **Read** (design §7.25): `town_hall_run` 0x5D27B0, `hall_dialog_create` 0x5C9BE0 (named here:
  the backgrounds by the slot count, the slots' grid from two local tables per faction, the
  items), `hall_dialog_fill`'s drawing (the frames, the names, the bar's and the mark's frames by
  the state), `hall_dialog_proc` whole (the hover's texts, the presses), `build_dialog_create`,
  `build_dialog_proc` 0x5D6810 (named), `build_dialog_run` whole (the cost's table by count, the
  popup, Build), the requirements' text and its hand wrap, `town_screen_show_build` whole and
  `town_screen_build_flash` 0x5D6910 (named: 8 × 66 ms dissolve, 7 × 100 ms palette flash of the
  outline, the sound's wait); `text_table_line` 0x5CC8D0, `font_text_width_raw` 0x4B57D0,
  `hall_info_texts` 0x6A7428 named. VCMI 1.7.5 compared: the slots agree; the backgrounds, the
  title, a never buildable slot's mark, the built-today hover and the show differ.
- **Address map:** the six functions' and tables' entries above, five summaries completed.
- **Checked:** `scripts/exe.py check`, the scoped verify. No code; no question opened.

### M7 T4b — the hall and its builds recorded (2026-12-07)

On `map-client/e24-m7-t4b` (from `master` after T4a's #1506). Offered as T4b1 the stills and T4b2
the sequences; taken whole by the user. The original data staged at the session's start; the VM
restarted three times (files kept; a release build and a baseline lost and run again).

- **Harness** (design §7.26; the runbook's "The hall's stills"): `h3map.py hall` (`hall_capture`,
  `hall_pointer`, `hall_items`, `check_hall_entry`, `run_hall`); `h3lod.label`'s `hall` (HallInfo
  and the buildings' names, no other label changed); `town_state` keeps the hall's and the build
  dialog's items over the town screen (`hall_over_items`); `test_h3map`'s `HallStills` (five
  tests) and the kept files' label check over the hall's live parts.
- **Situations:** `castle-hall` (the five looks), `castle-today`, `dungeon-guild`, `castle-horde`.
- **Recorded:** `map/town/hall.toml`'s 31 stills (every faction's hall over its `-few` and `-all`
  town, the looks and their hovers, a town built today, eleven build dialogs and a popup), twice,
  all `ok`; eight hall sequences (`hall-exit`, `hall-cancel`, `hall-build`, `-plain`,
  `-rampart`, `-conflux`, `-vortex`, `-horde`), twice, the second `ok`. The horde's first take
  found Build greyed (the Barracks, a transitive requirement, missing): situation fixed, taken
  again.
- **Settled:** §7.25's reading throughout: the title GENRLTXT 593, the backgrounds by slot count,
  the never buildable cross, built today's hover, the transitive requirements and the wrap, the
  cost table, the dissolve (66 ms, the Rampart's union at 33 ms, the Conflux's hall alone), the
  flash (100 ms, its outline only with the option), the Vortex's +10, the horde's piece.
- **Checked:** `test_h3map` (69 tests), `h3-map-client`'s `every_sequence_parses`, the client
  workspace's `check.sh`, the scoped verify.

### M7 T4c1 — the hall and its builds drawn: the stills (2026-12-07)

On `map-client/e24-m7-t4c1` (from `master` after T4b's #1511). T4c offered cut at the stills and
the sequences; the user took T4c1, the 31 stills. The original data staged at the session's start
(the user's PC left soon after).

- **Built** (design §7.27): `h3_map_view::town::hall` (the slots' chains, looks, texts, the hall
  opened, its hover), `town::build` (the engine's record by original id, the missing set, the
  requirements' hand wrap, the description, the dialog opened, its hover), `TownLayout`'s `hall`,
  `kingdom_bar` and `build`, the town table's `[faction.hall]`, `panels::resource_bar_shown`;
  the keys `map.town.hall-*`, `map.town.build-*`, `map.town.dwelling` and `-text`;
  `h3-map-view hall` (`h3-map-client`'s `hall`), `h3map.py drawn`'s `drawn_hall`.
- **Read again:** `hall_dialog_fill`'s chain switch whole (standing against ever built per test),
  `build_dialog_requirements_text`'s wrap whole, the constructor's name item per faction (the
  Castle's at x, the others' at x − 1: found by the first run, 17 stills off by the names' boxes).
- **Drawn:** all 31 stills exact (every faction's hall, the looks and hovers, built today, eleven
  build dialogs, the popup); the town stills `same`.
- **Asked:** MCL-Q305 (the Shipyard's water is no fact of the view; the town lane's inbox).
- **Cross-lane** (the user's consent): the battle client's `the_committed_catalogue_parses` lists
  the catalogue's two new tables (HALLINFO, DWELLING), as M6 T1c1 and T3b2a did. The address map
  names the three strings the requirements are joined with (0x6603BC, 0x660DB4, 0x68C3D0).
- **Checked:** the unit tests, `check.sh`, the scoped verify (`check-lane --cross-lane`).

### M7 T4c2 — the hall and its builds drawn: the sequences (2026-12-08)

On `map-client/e24-m7-t4c2` (from `master` after T4c1's #1517). Offered cut at the opening, Exit
and Cancel against the build's show; taken whole by the user. The original data staged at the
session's start (the user's PC left soon after).

- **Built** (design §7.28): `town::sequence`'s `hall` module (`HallKit`, `HallFacts`, `Display`,
  `Ask::Hall`, `Ask::Build`, `Screen::give_hall`, `hall_open`, `display`, `view`, `showing`): the
  hall and a building's dialog over the town screen, the hall's end, the build's show (the
  dissolve, the flash, the restore); `View::step_flashed`, `town::flashed`, `flashed_of`,
  `flash_picture`, `Batch::add_picture`, `TownShown::keep_panel`. The client: `Kit::compose_hall`,
  `Kit::sizes`, the blend in `Kit::compose`, a flashed outline's load; `town-frames` gives the
  hall's facts and a build's from the engine (the town by the sequence's anchor), the kingdom
  bar, the treasury paid; play's `answer` leaves the hall's click to its notice (`MCL-STUB-7`).
- **Read again:** `town_screen_build_flash`'s two offsets count from a palette object's colours
  at +0x1C: the outline's entry 96 and `game.pal`'s 128 to 134 (§7.25 had 110 and 142 to 148);
  found by `hall-build`'s seven flash screens, exact after.
- **Found:** the town's hover runs again at the hall's end only where the mouse moved since the
  town's last (`hall-exit`'s first close against its second); play's town list is not the
  original's order (MCL-Q38: the hall's town found by its anchor, the list kept after a build).
- **Fixed, cross-lane** (the user's consent): `h3_towns::build`'s refusal offered an upgraded
  dwelling beside its base horde as the upgraded horde (`OfferedAs`), which requires it: never
  buildable. Only a horde is offered so now (TWN-BLD-003 amended, a test in `build::tests`); the
  adventure replays verify and the bot reports regenerate unchanged. The town lane's inbox told.
- **Drawn:** all eight `hall-*` sequences exact; the 26 town sequences before them still exact;
  `drawn = false` gone from `sequences.toml`.
- **Checked:** the unit tests, `check.sh`, the scoped verify (`check-lane --cross-lane`).

### M7 T4d1 — the hall in play (2026-12-08)

On `map-client/e24-m7-t4d1` (from `master` after T4c2's #1523 and the town lane's #1524). T4d
offered cut at the screen's side against the map's; the user took **T4d1** (the hall and its
builds on the town screen in play) and answered **MCL-Q305 (a)** with a `cross-lane` fix in the
same pull request. The original data staged at the session's start (the user's PC left soon
after). #1527 (T4c2's bench re-baseline) open beside it.

- **Engine, `cross-lane`** (the user's consent): `h3_game::TownBuildingsView::water`
  (`StaticMap::town_boat_spot`, the owner's with the rest of the buildings, fixed at the start),
  `wire::game::TownBuildings::water`, protocol **v122** (v121 taken by E24 M8 T2c3b, #1533, at
  the merge); TWN-VEW-004 amended; a test in
  `town/tests/boat.rs`; the protocol's and `h3-map`'s hand-built views name it. The town and
  server lanes' inboxes told. MCL-Q300's ship (what stands on the spot) left open: a flag of it
  needs a `TownChanged` at every move onto or off a town's spot (the user told).
- **Built** (design §7.29): `played::hall` (the hall's facts from the view and the offer),
  `played::build_index`; `Screen::give_hall_kit`; `Session::offer` (`GameQuery::TownOffer` through
  the hot seat's query); `town_play::Halls` (each faction's record, sizes, the font), the
  kingdom bar in `Facts`, `Hosted::hall` and `Hosted::build` (`TownCommand::Build` through
  `Session::manage`, the facts after it with the panel kept), the hall drawn by
  `Kit::compose_hall`, every press over the hall or a show taken at its release.
  `REQUIREMENTS_FONT` one constant (`crate::hall`'s). The hall's stills and the replay take the
  boat spot from the view now, checked against the kept spot.
- **Found:** the original keeps a town's boat spot only for a faction with a Shipyard (the five
  others' `-all` stills keep none by the same sea as the Castle's (17, 22)); the engine's is the
  map's for every town; the checks compare it for a Shipyard's faction only (its only reader).
- **Found:** a switch was found under the hall (Up, Down, a list slot's point), which in play
  would have given another town's facts beneath the hall: `Screen::switch_place` finds none while
  the hall is up or a show runs (a test).
- **Played:** `map/games/town-build.window.txt` on `castle-hall`'s map: the hall (buildable the
  Mage Guild 2, the Tavern, the Fort, the Silo), the Tavern built (5 wood and 500 gold paid, the
  day's mark on the list's slot), the hall again (nothing offered), both Exits: 42 of 42 frames
  read back exact, 43 of 43 changes the headless loop's.
- **Drawn:** the 38 town sequences (the eight `hall-*` among them) exact and the same; the 31
  hall stills exact with the view's boat spot.
- **Merged:** `master` twice (#1527, #1528; then #1529, #1530): Judgement Day's script hash
  after E09 T80's state v33 (0x0c8cee928e60a094) as `map-client-sub1`'s #1530 pinned it with its
  window run (this branch had pinned the same hash from the script's replay).
- **Checked:** the engine's tests of `h3-game`'s towns, `h3-protocol`, `h3-map`'s views; the
  engine crates' clippy; `check.sh`, the scoped verify (`check-lane` failing by design),
  `check-lane --cross-lane`, the workspace check; the four earlier town games read back exact.

### M7 T4d2 — the map at a build's close; an ally's town (2026-12-08)

On `map-client/e24-m7-t4d2` (from `master` after T4d1's #1532). T4d2 offered cut at the map's
side against an ally's town (play hosted only the viewer's towns); the user took it whole, then
answered MCL-Q306 (the hall at an ally's town: no offer, greyed, a harmless deviation) and
MCL-Q307 (the visitor's gift into an ally's garrison: the engine, `cross-lane`). The original
data staged at the session's start (the user's PC left soon after); the sandbox's VM restarted
twice (files kept), so the setup's baseline `check.sh` never finished (CI's run on `master`
stands for it).

- **Read** (design §7.30): `town_build_effects`' `object_template_redraw` for a first fort level
  or the Capitol; `adventure_full_update`'s lists, status window, resource bar and view at the
  close; an ally's town at its visit (`town_visit`, the list's place −1 and its top 0, Down to the
  list's first town, Up nothing); the bars' owner tests (`town_garrison_hover`,
  `town_hero_hover`'s TCOMMAND 9, Split's select); the build dialog's owner test.
- **The map at the close:** `TownAfter::rows`, `pictures` and `resources` from the views before and
  after (`engine::town_after`, now with the towns' art; `engine::town_drawn`,
  `panels::town_object`), set by `Loop::town_after` (the view's pictures as a reveal's, the
  painter loading the DEF); the window's report names the towns pictured.
- **An ally's town:** `played::visited`, `played::outside`, `TownShown::ally`,
  `hover::Facts::ally`; `town_play::Facts::listed`, `opened`, `reopened`, `opened_town` and the
  opening for a town outside the list; the model's Down from no place; the bars' owner tests in
  `Screen::bar_hover` and Split's state; `garrison::Hints::heroes`' `ally` (the key
  `map.garrison.hint.allied-heroes`, TCOMMAND 9, in `army::KEYS`); `hall::Facts::own`
  (`HallFacts::own`, Build greyed); `played::hall`'s Capitol test by the town's owner.
- **Engine, `cross-lane`** (MCL-Q307, the user): `h3_adventure`'s `Held::AllyTown` and
  `Held::AllyTownHero` (`ally_held`: an ally's town's garrison with no garrison hero, or its
  garrison hero, never its owner's bar), `h3_game::legal`'s `town_partner` (an ally's town's
  visitor lists its gifts), `GameState::tell_town_ally_stack` (a garrison hero's slot told to its
  owner); TWN-ROW-001 amended (a source: the hover's empty-target path); `town/tests/gift.rs`. The
  bench gate: manage-army-12 +1.69 %, legal-heroes-36 +0.03 %, legal-towns-36 −0.05 % (inside
  2 %). The adventure and town lanes' inboxes told.
- **Found:** a situation whose players are all one team ends at its first check (Conquest): the
  ally's situation needs an enemy (Tan's hero). Judgement Day's script test (installation only)
  failed on `master` 12635ed (hash 0xf52eed3082ca9bf6 for the pinned 0x0c8cee928e60a094) and its
  window file ended at the main menu before line 484: not T4d2's (no town screen on its path);
  re-pinned by the lane's E24 M8 T3a (#1540), merged in.
- **Played:** `town-fort.window.txt` (41 of 41 frames exact, 43 of 43 changes the headless
  loop's; the map after the close drawn with the Fort, the town list's and status window's
  portrait, the resource bar) and `town-ally.window.txt` (`ally-play`; 42 of 42, 43 of 43); the
  five earlier town games read back exact.

### M7 T5a — the fort's window and the Mage Guild read (2026-12-08)

On `map-client/e24-m7-t5a` (from `master` after T4d2's #1544). T5 written in full at its start
(T5a the code read, T5b recorded, T5c drawn, T5d in play; the queue); T5a taken whole by the
user. The original data staged from the user's machine at the start; nothing recorded.

- **Read** (design §7.31): `fort_dialog_create` 0x5D86F0 (named: 17 KB of unrolled items, listed
  by a throwaway script, not committed), `fort_dialog_fill` 0x5DD390, `fort_dialog_proc`
  0x5DCF80, `fort_dialog_hover` 0x5DCBF0 (all named), `fort_dialog_hire` and `town_screen_proc`'s
  fort, dwelling and horde cases again; `mage_guild_dialog_create` (its items; read now),
  `mage_guild_dialog_proc` 0x5CE370, `mage_guild_dialog_hover` 0x5CE1C0 (named), `mage_guild_open`
  and `mage_guild_dialog_fill`'s drawing; `castinfo_load` 0x5B96C0 (named), `castle_info_texts`
  0x6A5C28, `building_names_neutral` 0x6A64E4, `fort_creature_backgrounds` 0x68A2F8,
  `mage_guild_pictures` 0x68A31C; `dialog_proc_default`'s right press. Found: the fort's rows
  answer a right press with the hire (no item has a text for `dialog_right_click`, the switch
  tests no button), the count's two spaces, the growth empty for an unbuilt dwelling, the Portal's
  area silent, the guild's resource bar silent, the book refused without a window and with its
  picture. VCMI 1.7.5 compared (§7.31): the places, the creature, the hovers and the guild's boxes
  agree; the right press, the count's text, the unbuilt growth, the refusal's window and a few
  places differ.
- **Address map:** thirteen entries (the eleven above, the two windows' vtables), four summaries
  completed (`fort_dialog_hire`, `mage_guild_open`, `mage_guild_dialog_create`,
  `town_screen_proc`'s fort case).
- **Checked:** `scripts/exe.py check`, the scoped verify. No code; no question opened.

### M7 T5b — the fort's window and the Mage Guild recorded (2026-12-08)

On `map-client/e24-m7-t5b` (from `master` after T5a's #1549). Offered cut at the fort against the
guild; taken whole by the user. The original data as T5a staged them in the same sandbox; the VM
restarted once before the harness's setup (nothing lost).

- **Harness** (design §7.32; the runbook's "The fort's and the guild's stills"): `h3map.py fort`
  and `guild` (`window_capture`, `check_window_entry`, `window_items`, `window_hovers`,
  `window_label`, `fort_creatures`, `run_window`), `h3adv.open_window` and `hovered_point`, the
  screen kinds `fort` and `guild`; `h3lod.label`'s `hall = "window"` (`label_tables`); a still's
  and a town sequence's `seed`; `town_state`'s `window_over_items` and `creatures`,
  `town_overdue` for the fort; `Mem.dialog_pictures`' `at`; `test_h3map`'s `WindowStills` (four
  tests) and the sequences' `seed` check. `h3-map-view`'s `TownSpec::forbidden` (the map's
  forbidden bits; its test).
- **Situations:** `castle-mixed`, `castle-forbidden`, `conflux-guild`, `castle-book`,
  `castle-book-poor`.
- **Recorded:** `map/town/fort.toml`'s 25 stills and `guild.toml`'s 18, twice, all `ok` (the guild's
  with `seed = 1`: its spells are the start's draw); twelve sequences, twice, the second `ok`
  (`fort-portal` taken again with its Close left out).
- **Settled:** §7.31's reading throughout, the right press's hire, the count's two spaces, the
  unbuilt growth, the guild's silent resource bar and the refused book's missing window among them.
- **Checked:** `test_h3map` (73 tests, `master` merged: its three `HeroScreens` tests, failing on
  T5a's `master`, pass since sub1's #1552), the client workspace's `check.sh`, the scoped verify.

### M7 T5c1 — the fort's window and the Mage Guild drawn: the stills (2026-12-09)

On `map-client/e24-m7-t5c1` (from `master` after T5b's #1556). T5c offered cut at the fort's
stills, the fort whole, all stills or whole; the user took all 43 stills (T5c1), the sequences
T5c2. The original data staged from the user's machine at the start; the VM restarted once
(the setup's baseline lost: CI's run on `master` stands).

- **Built** (design §7.33): `h3_map_view::town::fort` (`rows`, `Creature`, `growths`, `Fort`:
  `open`, `hover`, `text`, `hires`, `row_of`) and `town::guild` (`slots`, `Guild`: `open`,
  `hover`, `press`, `slot_of`; `text`, `aurora_text`), `TownLayout`'s `fort` and `guild`; the keys
  `map.town.fort-*` and `map.town.guild-*`, the map client's `spell-text` family; `h3-map-view
  fort` and `guild` (`h3-map-client`'s `town_window`), `h3map.py drawn`'s `drawn_windows`; the
  item check reads a button's own disabling (0x20).
- **Read again:** the constructors' `text_item_create` arguments (the alignments), the fill's
  formats ("%d", "-%d" 0x68C47C, "%s %d"), the hover's "%s %s" 0x660344 and GENRLTXT 715's "%s".
- **Drawn:** 41 stills exact (the 25 fort's: every faction's few and all, the Citadel's title, the
  Portal's eight rows, the hovers, a hire by a left and a right press, the unbuilt row's press,
  the Portal's hire; 16 of the guild's: every faction's, the Conflux plain and with the Aurora, a
  forbidden level, a spell's two boxes, an empty scroll's press). The book's two (its box over
  the town screen) to T5c2.
- **Cross-lane** (the user's consent): the battle client's `the_committed_catalogue_parses` lists
  the catalogue's new table (CASTINFO), as T4c1 did; the client lane's inbox told.
- **Checked:** the unit tests, `check.sh`, the scoped verify (`check-lane --cross-lane`).

### M7 T5c2 — the fort's window and the Mage Guild drawn: the sequences (2026-12-09)

On `map-client/e24-m7-t5c2` (from `master` after T5c1's #1571). Offered cut at the hire against the
guild, or in three; the user took it whole. The original data staged from the user's machine at
the start; the capture harness set up in the sandbox to see the original's frames of a sequence
not exact (`fort-right`, `town-hire`, `fort-hire`; the book still).

- **Built** (design §7.34): `town::sequence`'s `windows` module (`WindowKit`, `FortFacts`,
  `GuildFacts`, `Book`, `Given`; `Screen::give_window`, `seed`, `generator`, `deadline`,
  `window_open`), `Ask::Fort`, `Guild`, `Hire`, `BuyBook`, `Window::Hire`, `Shows::Ask` (a
  question box), the `creatures` lines in the compared kinds; `Fort::show_creature`,
  `count_again`; `h3_ui::stats::Steps::step_with` (a shared generator); `finds::ARTIFACT`,
  `SPELL` public; the keys `map.town.guild-book` and `-poor`. The client: `town_frames`'s
  `windows` (the hire hosted and driven, the fort's and the guild's facts from the engine, the
  kept still's spells, the book's offer and purchase), `Kit::compose_window`, `Kit::groups`,
  `town_window::fort_rows` and `originals` (shared with the stills), `town_frames::book_still`;
  the sequences' `generator` (the harness checks and passes it by); `h3-towns` a dependency of
  `h3-map-client`.
- **Found by the first runs** (each against the original's frames): the fort's creatures are
  read only while it is the topmost (`fort-hire`'s 600); the right press hovers first; the
  parent's Exit is disabled under a hire (the fort's and the town's, drawn so); the cards stand at
  the hire's opening; the fort's hover runs after the hire; a purchase's count shows at the next
  step; a window's end by a key runs no hover (`fort-portal`).
- **The generator:** a brute-force search over 2^32 states (a throwaway C loop, six minutes) found
  14.7 million states that give `fort-exit`'s draws; the first, 203, kept for `castle-mixed`
  (`fort-hire` and `fort-right` draw in the same order, `fort-portal` none).
- **Drawn:** the twelve sequences exact and the two book stills exact; every other town sequence
  and window still as before (50 sequences, 43 stills); ours' digests recorded.
- **Asked:** MCL-Q308 (the engine keeps a town's hire open after a purchase).
- **Checked:** the unit tests, `check.sh`, the scoped verify.

### M7 T5d1 — the fort's window and the Mage Guild in play (2026-12-09)

On `map-client/e24-m7-t5d1` (from `master` after T5c2's #1577). T5d offered whole or cut at the
windows against the hires, or at the fort with its hires against the guild; the user cut it at the
windows (T5d1) against the hires (T5d2). The original data staged from the user's machine at the
start; the VM restarted during the setup's baseline (CI's green Clients run on the base stands).

- **Built** (design §7.35): `played::fort`, `guild`, `book_offer` (the view's facts; `hall` on the
  same reading, `Viewed`), `fort::view_rows` (the stills' `town_window::fort_rows` moved, the client's
  a wrapper), `Screen::give_windows_kit`; the client: `Halls::windows`, the windows' asks answered
  from the view, `BuySpellBook` through the session, `Kit::popup_button` (the question's Yes and
  No by their buttons), `Kit::compose_window` in play's draw, every press over a window at its
  release, a hire's notice. Found: a box over the fort returned the guild's `top` line (the
  window is out of the model while its input runs): `window_box_gone` takes the window.
- **Played:** `town-windows.window.txt` (42 of 42 frames read back exact, 43 of 43 changes the
  headless loop's) and `town-book.window.txt` (42 of 42, 43 of 43: Orrin's spells 0 then 9); the
  seven earlier town games as before (`town-ally` 44 and 45, `town-bars`, `town-build` 42 and 43,
  `town-fort` 43 and 44, `town-heroes` 130 and 134, `town-list-three` 63 and 67, `town-visit` 79
  and 82).
- **Checked:** the unit tests (`town_played`'s fort and guild, the windows' kit and the box over
  the fort), `check.sh`, the scoped verify.

### M7 T5d2 — the hires in play (2026-12-09)

On `map-client/e24-m7-t5d2` (from `master` after T5d1's #1583; `master` merged again after the
lane's #1584). T5d2 offered whole or cut at the town screen's hires against the fort's; the user
took it whole. The original data staged from the user's machine at the start; the VM restarted
during the setup (its baseline ran the light gates on CI's fingerprint of the base).

- **Built** (design §7.36): `recruit_play::Recruit`, M6's recruit dialog without its session (each
  call lends it; `step_at` for a host's deadline, `draws` for a host's kit, `bought`; a town's
  source's purchase sends the engine's `Close` while the hire stays open, MCL-Q308 (a)); the map's
  `Hosted` the dialog with its session, its behaviour as before. `town_play`: `hire_open`
  (`TownCommand::Recruit` of the original id's index, a horde's level's dwelling after a refusal),
  the dialog hosted while the model's `Window::Hire` shows (`hire_input`: every event the dialog's,
  the model the mouse's point; the cards at the shared deadline), `hire_closed` (after a purchase
  the fort's facts again, then the town's by `give_after`, shared with `sent`, then the model's
  close); the right button over the fort's window and the guild; `Dialog::types` for the amount's
  digits; `town_screen::Kit::archives`. `h3play.py`'s `rclick` (its test). `MCL-STUB-7` narrowed
  to T6's buildings; `town-windows.window.txt` without its two hire notices.
- **Found:** the engine sells through a horde itself (`Recruit` of the Griffin Bastion taken: the
  replay's fallback to the level's dwelling never ran here); the map's close needed nothing new
  (`TownAfter` tells the armies, T3b2b).
- **Played** (after the merge of `master`): `town-hire` (40 of 40 frames read back exact, 42 of 42
  changes the headless loop's), `town-fort-hire` (40, 42), `town-horde` (41, 42), `town-portal`
  (41, 43), `town-windows` (41, 43); before it the earlier town games as before (`town-ally` 42
  and 44, `town-book` 41 and 43, `town-bars` 41 and 42, `town-build` 41 and 43, `town-fort` 42 and
  43, `town-heroes` 130 and 133, `town-list-three` 62 and 67, `town-visit` 75 and 79).
- **Judgement Day's pinned hash** (not this task's; `check.sh`'s coverage run failed on it): E12
  T14a (the quests' data, part v32, merged on `master` the same day) moved the script's replay's
  final hash, the counts unchanged (bisected: passing at 9571f49f6, failing at 6298ca2d8; the test
  runs only with the installation, CI skips it). Pinned again, `0x278e848b4b4d332a`; the window
  file run again (134 and 66 frames read back exact, the same hash). The lane's M8 T4c pinned the
  same value on `master` meanwhile: the merge took its test and headers.
- **Checked:** `h3play.py`'s unit tests, `check.sh`, the scoped verify with the original data; the
  map's own hire after the split played by hand (`recruit-archers`: 9 Archers bought, the dialog
  closed by the engine, every frame exact; not kept).

### M7 T6a1 — the town-only windows read (2026-12-09)

On `map-client/e24-m7-t6a` (from `master` after T5d2's #1589). T6 written in full at its start
(the queue: T6a the town-only windows, T6b the Thieves' Guild, T6c the town events' boxes, T6d
M6's dialogs hosted); the user took T6a whole for one session, added the Grail's building's box
to it (E09 T83 built the building) and kept the market's, the Tavern's, the Shipyard's and the
University's notices until M6 merges them. The original data staged from the user's machine at
the start.

- **Read** (design §7.37): the Blacksmith's dialog (`blacksmith_dialog_create` whole, its hover
  0x5D1B60 named, its right press, its clock), `town_blacksmith_buy`'s boxes; the Skeleton
  Transformer's drawing (`transformer_dialog_create` whole, `transformer_slot_row_create`,
  `transformer_slot_refresh`, the slot click's views, the buttons' Help.txt pairs
  `transformer_help_texts` 0x6A77D0 named); `town_screen_proc`'s left cases for the description
  OK boxes (the Silo, the special buildings without a window, the Grail's); `dialog_def_set_frame`.
  Found: the Ballista Yard's no-visitor box names the Blacksmith; a right press anywhere in the
  Blacksmith's dialog shows the machine's description; the cost's label is JKTEXT's last line;
  the Transformer's holding area against the engine's one-stack `Transform` (T6a4 maps it).
  VCMI 1.7.5 compared: the places agree; its Transformer moves whole slots, as our engine does.
- **Address map:** two entries (`blacksmith_dialog_hover`, `transformer_help_texts`), nine
  summaries completed.
- **Checked:** `scripts/exe.py check`. No code; no question opened.

### M7 T6a2 — the town-only windows recorded (2026-12-09)

On `map-client/e24-m7-t6a`, after T6a1 in the same session (T6a taken whole). The capture harness
set up here; the VM restarted once before it (nothing lost).

- **Harness** (design §7.38; the runbook's "The town screen's sequences"): the screen kinds `smith`
  and `transformer`, `service_over_items`, `h3lod.label`'s `hall = "services"`, the Blacksmith's
  `machine`, `town_overdue` for it; `test_h3map`'s `ServiceWindows` (three tests).
- **Situations:** `castle-smith`, `castle-smith-worn`, `stronghold-smith`, `stronghold-smith-none`,
  `necropolis-transformer`, `necropolis-transformer-garrison`.
- **Recorded:** ten sequences (`smith-castle`, `smith-castle-worn`, `smith-stronghold`,
  `smith-stronghold-none`, `transformer`, `transformer-all`, `transformer-garrison`,
  `describe-castle`, `describe-stronghold`, `describe-necropolis`), `drawn = false`, each twice,
  the second run `ok`. Points on the town screen picked by a throwaway script over `base.toml`'s
  pieces and their zone PCXs (a point the building owns with every piece standing; not committed).
- **Settled:** §7.37 throughout; found: the machines' standing groups hold one frame (no step
  shows), the creature type's dialog over the Transformer is centred (not at the hire's 119, 32),
  a visit's box at the opening takes the first click (the Hall of Valhalla's: the situations hold
  none).
- **Checked:** `test_h3map`'s town and window classes. No Rust changed.

### M7 T6a3 — the town-only windows drawn (2026-12-10)

On `map-client/e24-m7-t6a3`, taken whole by the user (offered cut at the Blacksmith with the boxes
against the Transformer). #1595 (T6a1, T6a2) found merged; the originals staged from the user's
machine at the start; the ten sequences recorded again locally for their pixels (the VM restarted
twice; nothing lost).

- **Drawn** (design §7.39): `town::smith` and `town::transformer` (the layout's `[smith]` and
  `[transformer]`), `describe::left`, the screen's `sequence::services` (the Blacksmith's and the
  Transformer's models, `Ask::Smith`, `BuyMachine`, `Transformer`, `CreatureType`,
  `Window::Type` and `Held`, `Given::Smith` and `Transformer`), the left click's boxes, windows over
  the town screen (`windows::Shown::whole`), the replay's host (`Engine::smith`, `buy_machine`,
  `transformer`; the resource bar at the purchase's box's close; the held creature type's dialog
  through `Bars::child`), the keys (`map.town.smith-*`, `map.town.transformer-*`).
- **Exact:** the ten T6a2 sequences, `drawn = false` gone; `drawn.txt` holds them; the other 50 town
  sequences the same.
- **Found:** only the Blacksmith's background takes the viewer's colours; no hover at a click's box's
  close; a disabled Buy is not found by the hover; the Transformer's holding slots blank until drawn
  again; its hover after every click; the mouse hidden under the held creature type's dialog.
- **Cross-lane** (the user's consent): JKTEXT.TXT, a new table of the common catalogue (the
  Blacksmith's cost label), listed in the client lane's `the_committed_catalogue_parses`; its inbox
  told.
- **Checked:** `h3-map-view`'s tests (the new modules at 100 %), the thirteen town games played and
  read back exact, `clients/scripts/check.sh`, the scoped verify, `check-lane --cross-lane`.

### M7 T6a4 — the town-only windows in play (2026-12-10)

On `map-client/e24-m7-t6a4` (from `master` after T6a3's #1602 and the lane's #1603), taken whole by
the user (offered cut at the Blacksmith against the Transformer). The originals staged from the
user's machine at the start (it went offline as announced); the VM restarted during the setup's
baseline (CI's green Clients run on the base stands).

- **Built** (design §7.40): `played::smith` (Buy's test on the view) and `played::transformer`
  (the replay's `Engine::transformer` calls it); the Transformer's origins and conversions
  (`Transformer::work`, `transformer::Step`; `place` returns the slot it went to), the model's
  `Ask::Transform { bar, steps }` at Cancel's click when the given army changed; the client:
  `town_play::Bars::transform` (the steps as the engine's `Transform`, army `Move` and `Split`),
  `Hosted::smith`, `buy_machine` (the facts after it at the purchase's box's close,
  `bar_after_box`), `transformer`, `transform`, the creature type's dialog laid out as the creature
  dialog; the replay's host sends the work to its engine (the facts after it play's with
  `--engine`). `MCL-STUB-7` narrowed.
- **Settled:** the original's army is always reachable by the engine's commands (no question):
  Cancel always finds room, no merge reaches a stack's most, an ally's visitor's army is the
  engine's to transform.
- **Exact:** `town-frames --engine` of `transformer` (26 screens), `transformer-all` (18) and
  `transformer-garrison` (14); the Blacksmith's four not comparable so (the visitor's random army).
- **Played:** `town-smith` (42 of 42 frames read back exact, 43 of 43 changes the headless
  loop's: `BuyWarMachine` taken, 17 500 gold at the box's close, Buy disabled after) and
  `town-transformer` (41 of 41, 43 of 43: `Transform` 3 and `Move` 3 to 0, then `Split` 4 to 3);
  the thirteen earlier town games as before.
- **Checked:** `h3-map-view`'s tests (the work's on an engine model of the steps, the screen's ask,
  `town_played`'s), `clients/scripts/check.sh`, the scoped verify.

### M7 T6b1 — the Thieves' Guild read (2026-12-10)

On `map-client/e24-m7-t6b` (from `master` after T6a4's #1606 and E09 T86's #1607). T6b written in
full at its start (the queue: T6b1 read, T6b2 recorded, T6b3 drawn, T6b4 in play); the user took
T6b1 and T6b2 for one session. The originals staged from the user's machine at the start (it went
offline as announced); the VM restarted during the setup's baseline (CI's green Clients run on
`master` stands).

- **Read** (design §7.41): `thieves_guild_new` whole (the static items: the strips, the columns'
  pictures and headers, the rows' and parts' names, the status bar, Exit), `thieves_guild_fill`'s
  drawing (the hidden columns, the flags' places by the runs of equal values and their offsets'
  tables, the columns' pictures by colour, the best hero's own portrait, the skills, the tactic,
  the best creature with its army copied), `thieves_guild_hint` and `thieves_guild_proc` whole,
  `visit_object`'s case 97, the tavern dialog's button, `hero_screen_show`'s second argument. The
  texts: JKTEXT's kind-14 records, GENRLTXT 185 and 601, ArrayTxt 169 to 172, ADVEVENT 142.
  Found: every row's name shows at every level; a tie's flags are ordered by the original's exchange
  sort (rebuilt from the engine's places); the presses are the right button's, not clicks (E09's
  survey and the map said a click), the own best hero's screen **held** (`popup_run_held`, the
  town's portraits the modal one), the own best creature's dialog held at (119, 20); the hover
  names another player's hero and creature.
- **Questions:** MCL-Q309 (the best hero's own portrait and name: the engine tells its type),
  MCL-Q310 (the tactic line, `TWN-STUB-18`); the town lane's inbox told.
- **Address map:** seven entries (`visit_den_of_thieves_case`, the columns' pictures, the tactics'
  names, the tavern's guild, the columns' heroes, creature slots and armies), eight summaries
  completed or corrected (`thieves_guild_new`, `_hint` and `_proc` now read).
- **Checked:** `scripts/exe.py check`, `cited` (0 not covered). No code.

### M7 T6b2 — the Thieves' Guild recorded (2026-12-10)

On `map-client/e24-m7-t6b`, after T6b1 in the same session (taken together by the user). The
capture harness set up here (the release build, a ballast watcher for the game's disk check).

- **Harness** (design §7.42; the runbook's "The Thieves' Guild's stills"): `h3map.py thieves`
  (`check_thieves_entry`, `thieves_capture`, `thieves_guild_parts`, `thieves_items`,
  `thieves_open_tavern`, `run_thieves`), the window's own screen kind `thieves`
  (`h3adv.THIEVES_VTABLE`; E09's reads follow it), `TOWN_OPENS`' `tavern`; `test_h3map`'s
  `ThievesStills` (five tests).
- **Situations:** `den-four`, `den-eight`, `thieves-tavern-1` to `-4`.
- **Recorded:** eleven stills (`map/town/thieves.toml`), each twice, `kept/thieves-<id>.toml`.
- **Found:** the window's kingdom resource bar (the fill's end: §7.41 completed, the map's
  `thieves_guild_fill`); the flags' order is the exchange sort's over the eight colour slots (the
  read lists it reversed); a seeded new game draws differently about one run in ten (`den-eight`'s
  second run, `tavern-4`'s first; the majority of three kept; a TRAPS line).
- **Checked:** `test_h3map` and `test_h3adv` (139 tests), the kept parts' labels (1 449 items,
  none a text), the scoped verify.

### M7 T6b3 — the Thieves' Guild drawn (2026-12-10)

On `map-client/e24-m7-t6b3` (from `master` after T6b1 and T6b2's #1613), taken whole by the user
(offered cut at the right presses). The originals staged from the user's machine at the start; the
eleven stills recorded again here for their pixels (`tavern-4` came back `CHANGED` twice, the
seeded draw; the kept part stands).

- **Drawn** (design §7.43): `town::thieves` (the layout's `[thieves]`, `Thieves::open`, `hover`,
  `press`, `flags` by the original's exchange sort, `hero_look` for MCL-Q309 (a), `Tactic::of` for
  MCL-Q310 (a)), the keys `map.town.thieves-*`, `creature::Whose::CopiedHero` and
  `CopiedGarrison` (the guild's copied army: no hero, no town); the client's `h3-map-view thieves`
  (`thieves_window`: the kept part's facts, the held hero screen and creature dialog from the
  situation begun by the engine, the items checked in order); `h3map.py drawn`'s `thieves-<id>`.
- **Exact:** the eleven stills; `drawn.txt` holds them; everything else the same.
- **Found:** a right press's pointer moves with the button held and runs no hover (`den-four-other`);
  the hero's experience is the original's new game's draw (the kept screen's taken); the hero
  screen's empty list slots are shown and not enabled in the original, hidden in M6's (neither
  draws).
- **Checked:** `h3-map-view`'s tests (the new module at 100 %), `clients/scripts/check.sh`, the
  scoped verify.

### M7 T6b4 — the Thieves' Guild in play (2026-12-10)

On `map-client/e24-m7-t6b4` (from `master` after T6b3's #1618 and E09 T88's #1621), taken whole by
the user (offered cut: the Den's window with a skill's description against the own column's held
screens). The originals staged from the user's machine at the start.

- **Built** (design §7.44): the Den's visit told by its events (`engine::visits::Told::Thieves`,
  `visits::thieves`), ADVEVENT 142's box (`finds::DEN`, `map.find.den`), the window asked at its
  close (`Loop::thieves_asked`, `close_thieves`, `Found::thieves`, `Hosted::thieves`; the replay's
  too) and hosted over the map (`h3_map_client::thieves_play`: the facts from the guild and the
  view, the hover, Exit, the right presses held: a skill's description, the own hero's screen, the
  own creature's dialog; no hover while the right button is down); `town_play::kingdom_bar`
  factored out; `thieves_window`'s `creature_at` moved to `thieves_play`; `h3play.py`'s `rdown`,
  `rup`.
- **Played:** `town-thieves.window.txt` on `den-four`: 47 of 47 frames, 48 of 48 changes.
- **Checked:** `h3-map-view`'s and `h3-map-client`'s tests, `test_h3play`, `h3map.py drawn`,
  `town-smith` and `town-build` again, `clients/scripts/check.sh`, the scoped verify.

### M7 T6c1 — the town events' boxes read (2026-12-10)

On `map-client/e24-m7-t6c1` (from `master` after T6b4's #1626). T6c written in full at its start
(T6c1 read, T6c2 recorded, T6c3 drawn, T6c4 in play); T6c1 and T6c2 taken for one session by the
user. The originals staged from the user's machine at the start.

- **Read** (design §7.45): `apply_timed_event` 0x4CD710 whole again (the box: the change made, a
  loss at most what was held, a box always), `town_events_apply` 0x5BFEB0's messages (one list of
  pictures, a box at eight and at the end, the buildings' before the creatures'),
  `town_event_buildings_message` 0x5C0220 and `town_event_creatures_message` 0x5C0400 whole
  (GENRLTXT 587 and 588, the names joined by ", " and " and ", the first creature's count in the
  format), `message_box_picture`'s types 22 to 30 (the hall's DEFs), the two callers of the
  events (`player_turn_start`, `game_main`'s first day). The map's four entries updated.
- **For the lane:** MCL-Q86's floor and the empty box (its inbox).

### M7 T6c2 — the town events' boxes recorded (2026-12-10)

On `map-client/e24-m7-t6c1`, after T6c1 in the same session (taken together by the user). The
capture harness set up here (the release build, a ballast watcher for the game's disk check).

- **Harness** (design §7.46): a situation's town `events` (`situation::TownEventSpec`, the
  writer's `TownEvent`; a town with events written as the writer's town of any kind; the test
  `a_towns_events`); a map sequence's `drawn = false` (`sequence::Sequence::drawn`, `h3map.py
  drawn_sequences` passes it by, `frames` takes the key; `test_h3map`'s
  `test_drawn_passes_by_a_sequence_not_drawn_yet`); the runbook's "A hot seat" and
  `sequences.toml`'s header say so.
- **Situations:** `seq-seat-town-event`, `seq-seat-town-many`, `seq-seat-town-start`,
  `seq-turn-town-visit`.
- **Recorded:** `seat-town-event`, `seat-town-many`, `seat-town-start` (sound runs) and
  `turn-town-visit`, each twice: the same timelines and samples (kept as `timelines/<id>.txt`,
  `<id>-sounds.txt`), the live parts kept (`<id>-live.toml`, the second run's; `seat-town-many`'s
  two differ in the start's bonus resources, the seeded draw's trap; `turn-town-visit` given
  `seed = 1` after its first two runs drew different heroes); `drawn = false` until T6c3.
- **Found:** an empty box for an event with neither text nor change; the loss shown as the change
  made (−30 asked, −26 held); the buildings' boxes eight a box, each naming its own; the visit's
  box between the build and the buildings' box; the live part's pictures last first.
  `seat-town-many`'s first try failed in its staging while a build ran beside it (a TRAPS line);
  its first version's event built eight, not ten (MG2 supersedes MG1, the Brotherhood the
  Tavern): three buildings added for two boxes.
- **Checked:** `clients/scripts/check.sh` (coverage 100 %; the recorded sequences' count now 160),
  `test_h3map`'s `drawn` tests, `h3map.py drawn` (the four passed by), the scoped verify.

### M7 T6c3a — the town events' boxes drawn, the hot seat's (2026-12-11)

On `map-client/e24-m7-t6c3a` (from `master` after T6c1 and T6c2's #1636). T6c3 cut at its start
in two by its sequences, taken whole by the user with a stop at the seam if it grew; stopped
there. The originals staged from the user's machine at the start.

- **Re-recorded** under Wine for their frames: the four town events' sequences (the timelines as
  recorded; the frame check at 0 failed on the release build's tables then, the frames kept and
  compared by `--reuse`: a TRAPS line).
- **Drawn** (design §7.47): `h3_map_view::town::events` (the boxes; `EventTowns`, the engine's
  build of the towns with events and their firing), `finds::picture`'s types 22 to 30
  (`[map.finds] halls`), the keys `map.town.event.built` and `map.town.event.creatures`, the
  adapter's `Painter::town_boxes` after the map's timed events; `paint::for_sequence` takes the
  packs.
- **Found:** a box over a hand-over's cover shows the lists drawn there after the wait, within its
  place and shadow (`Covered::shown`, `panels::shown_lists`, the scene's `Draw::Within`); the
  game's first day's events' boxes open after the start's redraw (`Told::Started`).
- **Exact:** `seat-town-event`, `seat-town-many`, `seat-town-start` (frames, timelines, samples);
  `drawn = false` dropped for them. `turn-town-visit` keeps it: T6c3b (`MCL-STUB-204`).

### M7 T6c3b — the town events' boxes in a single game drawn (2026-12-11)

On `map-client/e24-m7-t6c3b` (from `master` after T6c3a's #1640; `master` with #1641 merged in).
Taken whole by the user with a stop at its seam (T6c3b1 the start's boxes before its redraw,
T6c3b2 the visit's boxes); not needed. The originals staged from the user's machine at the start.

- **Re-recorded** `turn-town-visit` under Wine (the timeline as T6c2's; the start bonus another).
- **Drawn** (design §7.48): a human's turn read under its start's boxes (`turn::before_start`,
  `started`, `before`), `NextTurn::before`, the timeline's `before_open` / `Told::Before` /
  `before_end`, `Draw::started` and `Live::started` (no shield), the adapter's `single_starts` and
  `gained`; the visit's boxes (`visit::of_building`, `told`, `stables_points`; `EventBox`, laid out
  as `message_box`'s); `MCL-STUB-204` lifted.
- **Found:** the facts of such a turn are read before its redraw (Blue's window, no selection);
  the lists keep the old day's points under the boxes while the bar shows the new day's; the walk's
  group is the computer's hero's; a visit's box lays its text out as `message_box`'s.
- **Exact:** `turn-town-visit` (15 frames, 54 lines); `drawn = false` dropped, none left.

### M7 T6c4 — the town events' boxes in play (2026-12-14)

On `map-client/e24-m7-t6c4` (from `master` after E09 T90's #1649). Cut by the agent at its start by
game (T6c4a a single game's start, T6c4b a hot seat's cover), taken whole by the user, who agreed
that it lifts the lane's `MCL-STUB-8`; the originals staged from the user's machine at the start.

- **Read** (design §7.49): the record of a viewer's turn start tells every box's facts but the
  first day's (MCL-Q311, answered (a): the server's and the town lane's inboxes asked).
- **Built:** `h3_map_view::town::fired` (`Fired`, `TownFired`, `of`: the change per event, the
  town's name and faction, the buildings with their heroes' visits, the creatures from the
  creatures' view), `engine::Played::fired`; `town::events::of_fired`, `town::played::
  town_name_of`; the adapter's `Painter::played_starts` (`for_live`, `live_turns`) and
  `event_boxes`, `play_seat`'s cover taking them; `MCL-STUB-8` narrowed to the first day.
- **Found:** `Loop::ai_end` started a human's day without its boxes after a computer's turn in
  sight or a replay's cover (Judgement Day's day 8): it opens them now
  (`timeline::tests::turns::the_boxes_before_a_start_after_a_computer_s_turn_in_sight`).
- **The harness:** `h3play.py run --humans`; the town set's `castle-events` situation and its two
  play games (`town-events.window.txt`, `town-events-seat.window.txt`), every frame read back exact
  and as the headless loop's; `judgement-day.window.txt` closes the map's timed events' boxes (Blue's
  day 1, Red's and Blue's day 8), its replay the script's.
- **Tests:** `tests/town_fired.rs` (a real engine's day-2 start on a situation's map: the timed
  event, the town event's change, six buildings with the visitor's Stables, two levels' creatures),
  `town::events::tests::a_town_event_s_boxes_as_play_lays_them_out`, and on the installation
  `script::tests::a_single_game_s_start_opens_its_events_boxes_before_its_redraw` and
  `a_hot_seat_s_cover_takes_its_turn_s_events_boxes`.

### M7 T6d1 — M6's dialogs over the town screen read (2026-12-14)

On `map-client/e24-m7-t6d` (from `master` after T6c4's #1658). T6d written in full at its start
(the queue) and cut by the user by phase (T6d1 read, T6d2 recorded, T6d3 drawn, T6d4 in play);
T6d1 and T6d2 taken for one session. The originals staged from the user's machine at the start.

- **Read** (design §7.50): `town_garrison_click`'s modes 1 and 4 with the town screen's flag again,
  `town_screen_proc`'s case for the bars' items (`town_screen_bars_right` 0x5D4060: the right
  presses), `creature_dialog`'s end and `creature_dialog_proc`'s Upgrade, `hero_screen_show`'s
  close, `town_visit_buildings`' Academy and its four callers. Found: the town screen's hero
  screen ends with the click's end alone (no whole redraw, unlike the army dialog's); the quick
  view at (320, 370) only from the portraits' frames 123 and 125; a stack's right press holds the
  creature dialog with the town (its morale and luck the town's buildings'); the Upgrade's
  question shows gold and the highest-numbered rare resource only; the Academy's level-ups come
  between its box and the next.
- **Address map:** one site (`town_screen_bars_right`), `town_garrison_click` completed.
- **Checked:** `scripts/exe.py check`. No code; no question opened.

### M7 T6d2 — M6's dialogs over the town screen recorded (2026-12-14)

On `map-client/e24-m7-t6d`, after T6d1 in the same session (taken together by the user). The
capture harness set up here (the release build, a ballast watcher for the game's disk check); the
VM restarted once before it (the setup's baseline lost: CI's on `master` stands for it).

- **Situations:** `castle-upgrade`, `dungeon-levels`.
- **Recorded** (design §7.51): `hero-screen`, `hero-right`, `castle-upgrade`, `dungeon-levels`,
  each twice, the same timelines (kept as `timelines/<id>.txt` with their live parts),
  `drawn = false` until T6d3. The hero quick view, the creature dialog, the question and the
  level-up dialog are kept as another dialog's `over` lines; the hero screen's by
  `hero_over_items` (`test_h3map`'s `HeroScreenOverTheTown`): its first second run differed in its
  texts' frames (the town's DEF ids read a text's pointer) and in the hero's experience (the
  start's draw: `seed = 1` added), then recorded twice again; a label's newlines written as
  spaces in the `over-item` lines (the level-up dialog's captions broke `dungeon-levels`' lines:
  `KeptTexts`), its kept timeline joined and recorded again, `ok`.
- **Found:** the town screen whole again at the hero screen's close, its status line the hover's
  at the click's point; the overdue frame step at each close; the Upgrade's question at
  (240, 108); the level-up dialog at the Academy box's release.
- **Checked:** `test_h3map`'s town tests, the scoped verify.

### M7 T6d3 — M6's dialogs over the town screen drawn (2026-12-14)

On `map-client/e24-m7-t6d3` (from `master` after T6d1 and T6d2's #1664). T6d3 cut at its start in
two parts, each a worker of its own: part A the hero screen and the right presses, part B the
Upgrade and the level-ups.

**Part A** (design §7.52):

- **Built:** the model's `Window::Hero` (mode 4: `Ask::Hero` opens it, the deadline kept, its
  close the click's end, the facts after a move made in it, the hover at the click's point, the
  overdue steps), the bars' right presses (`Ask::Quick`, `Ask::Held`; `Window::Quick`, the town's
  `Window::Held`; `Screen::bar_right`; the release the town again with its steps, no hover),
  `Window::top`; `creature::Whose::InTown` (a hero's stack with the town's morale and luck:
  `in_town`, `town_bonus`), `hero::quick`; the client's `town_frames/heroes.rs` (the hero screen
  M6's over the engine's game, `crate::hero::step_town`, `heroes::kept_setup` and
  `kept_experience`, `bar_heroes`), `crate::creature::begin_with`, `town_play::Over` an enum (its
  `Quick`), `Bars::viewed`, `Bars::quick`, `town_play::QUICK_AT`, the creature dialog held in
  `Bars::child`.
- **Decided** (the agent's): the replay's engine game begun with the kept facts the harness wrote
  into the original's (the bars' heroes' armies, the hero screens' experience by type), the bars'
  heroes the kept part's by type, both without `--engine` alone (*provisional*); a held window's
  close keeps the selection (*provisional*); the modal creature dialog of a hero's stack with the
  town too (play's as well); the town's luck under the Hourglass (*provisional*); MCL-Q312 opened
  (the Tavern's and the Brotherhood's morale together).
- **Measured:** `hero-screen` 26 screens exact (as recorded to 2 600 ms), `hero-right` 24 exact;
  `drawn.txt` 50 lines more; the other 60 drawn town sequences exact and the same. Both recorded
  again under Wine first (`ok`) to see the original's pixels: ours' first try showed the engine's
  random starting army in Orrin's screen.
- **Checked:** the model's tests (`bars/tests.rs`: the hero screen's hold and close, the right
  presses' asks and windows), `tests/town_played.rs` (`Whose::InTown`), `tests/hero.rs`
  (`hero::quick`), `town_frames::heroes`' test; `clients/scripts/check.sh` (coverage 100 % regions
  on `h3-map-view`), the scoped verify.

**Part B** (design §7.53; after `master`'s #1665 was merged into the branch: the 62 drawn town
sequences exact and the same again):

- **Built:** `creature::upgrade` and `Upgrade` (the offer by `h3_towns::town_upgrades` over the
  view's ever-built set, the price, enabled against a treasury, the engine's
  `TownCommand::Upgrade`; `Upgrade::pictures`), `creature::upgrade_question` (key
  `stats.upgrade`, GENRLTXT 208), `creature::Open::offer` and `offered` (the Upgrade's question,
  its Yes `Answer::Closed(UPGRADE)`); the model's `Visit` (`Box`, `LevelUp`), `Window::LevelUp`,
  `Screen::visit_next`, the tick held under a window's question with the cursor it found restored
  at its close (`window_asks`, `unask`), `window_cursor` keeping the poll's point; the client's
  `Bars::child` given a treasury (`town_play::upgrade_question`, `Over::step_child`'s Upgrade
  command), `town_frames/levels.rs` (`kept_levels`, `class_of`, the dialog `Shown`), the replay's
  Upgrade paid on the kept treasury, its creature dialog's creature stepped at its ticks
  (`creature_steps`, `step_creature`), a disabled Upgrade's remnant to the next frame step
  (`remnant`), the opening's pointer the timeline's (`parked`), `visit`'s `level` entries.
- **Decided** (the agent's): the Upgrade's offer settled in the client by the engine's public
  town rule over the view, no engine query nor contract change; the level-ups' primary skill and
  offers the kept timeline's, confined to the replay host (*provisional*); the remnant's reading
  (*provisional*); play unchanged (`MCL-STUB-201`, `-202` stay for T6d4, the latter's marker
  moved to play's call).
- **Measured:** `castle-upgrade` 42 screens exact, `dungeon-levels` 19; `drawn.txt` 61 lines
  more; the other 62 drawn town sequences exact and the same. `castle-upgrade` recorded again
  under Wine (`ok`, 553 lines) to see the 2210 remnant.
- **Checked:** the model's tests (`bars/tests.rs`: the tick held under the question, the cursor
  restored; `sequence/tests.rs`: the visit's level-ups), `tests/creature.rs` (the Upgrade's
  question), `tests/town_played.rs` (the offer), `town_frames::levels`' test;
  `clients/scripts/check.sh`, the scoped verify.
- **MCL-Q312** (the user's answer: record it in the session; 2026-12-15): `castle-morale` (new
  situation and sequence, recorded twice, `ok`, 117 lines) shows +1 on a three-faction garrison
  with the Tavern and the Brotherhood: the Brotherhood supersedes the Tavern, as the engine's
  siege. Drawn exact (13 screens, `drawn.txt` 13 lines more); answered, nothing for the town lane.

### M7 T6d4 — M6's dialogs over the town screen in play (2026-12-15)

On `map-client/e24-m7-t6d4` (from `master` after T6d3's #1675). T6d4 offered cut in two by the
session (part a the bars' dialogs, part b the visit's level-ups) and taken whole by the user, a
stop at the seam if it grew (not needed); each part a worker of its own. The model (`h3-map-view`'s
`town::sequence`) unchanged: play's host does what the model and the replay host do since T6d3.

**Part a** (design §7.54):

- **Built:** in `town_play::Hosted` the hero screen from a portrait (`Ask::Hero`, its notice gone:
  M6's `hero_play::HeroScreen` with `no_dismiss`, every input its own, its moves the session's,
  the facts after a move at its close, `HeroScreen::moved` new; `town_play::Fixed::keys`), the
  right presses (`Ask::Quick` by `Bars::quick`, `Ask::Held` by `Bars::child`, closed by the
  release), the Upgrade (`Bars::child` given the view's treasury, its Yes's
  `TownCommand::Upgrade` through the session; **`MCL-STUB-202` lifted**), the creature's steps
  and the disabled button's remnant (`creature_steps`, `step_creature`, `remnant` moved from
  `town_frames` for both hosts), another player's turn (the hero screen gated as M8's, the kept
  message's cancel dropping every window part a adds).
- **Decided** (the agent's, *provisional*): a disabled Dismiss on another player's turn leaves
  its remnant as the Upgrade's (not recorded there); the town screen's other held boxes still not
  taken by the right button in play.
- **Measured:** the play game `town-dialogs.window.txt` (`castle-upgrade`'s map): 15 shots, read
  back 41 of 41 frames exact, afresh 50 of 50, headless 43 of 43; the dialogs' places, the
  questions' pictures, the prices and treasury as recorded (`hero-screen`, `hero-right`,
  `castle-upgrade`); Orrin's experience the engine's start's (65, the original's 70). The drawn
  town sequences 65 exact, the same digests.
- **Checked:** `play::tests::play_s_town_screen_hosts_the_bars_dialogs` (installation-gated);
  `clients/scripts/check.sh` (coverage 100 % regions on `h3-map-view`).

**Part b** (design §7.55):

- **Built:** `town_play::levels` (new: each hero's visit boxes, then its level-ups from the
  visit command's events, `levels_of`: an open decision or a level given at once), the dialog
  M5's at (205, 65) (`levels::Shown`, moved from the replay's `town_frames/levels.rs`), its OK
  disabled until an offer is chosen, answered through the session (`Answer::LevelUp`), the
  answer's further levels at once; `Hosted::level_open`, `level_input`;
  `h3_map_view::engine::told_level`. The callers: the opening (`TownCommand::Open`) and a
  hero's entry hosted; **`MCL-STUB-201` lifted**. The replay with `--engine` lays its engine
  game's level-ups out from its decisions too (still not comparable with the recording: no
  garrison hero there).
- **Found:** an opening's open level-up made the engine refuse the screen's town commands and
  bars' moves (`DecisionOpen`) until the close's default; an entry's find `levels` never showed
  on the map after the close (the stub's reason was wrong: the decision stayed open). A build's
  visit (the Academy built with a visitor) is not shown in play at all: **`MCL-STUB-205`** (new).
  The Castle Gate is still a notice (`MCL-STUB-7`): no arrival's visit.
- **Decided** (the agent's, *provisional*): `close_levels` kept as the fallback at every own
  turn's close and where the screen did not open; a hero's next level after an answer in the same
  window; a level given at once laid out from the view after the command.
- **Measured:** the play game `town-levels.window.txt` on a new play situation `levels-play`
  (two Dungeons; `dungeon-levels`' garrison hero is the harness's write): an entry's and an
  opening's level-ups, 14 shots, read back 88 of 88, afresh 111 of 111, headless 90 of 90; the
  order, places and layout as the recorded `dungeon-levels`, the offers the engine's draws. The
  play games `town-visit`, `town-events`, `town-dialogs` again exact; the drawn town sequences 65
  exact, the same digests.
- **Checked:** `play::tests::play_s_town_screen_hosts_the_visit_s_level_ups` (installation-gated),
  `h3-map-view`'s `a_record_s_visits_and_level_ups` extended; `clients/scripts/check.sh`
  (coverage 100 %).

### M7 T90 read-in — the town screen's facts asked and the switch's learning (2026-12-15)

On `map-client/e24-m7-t90` (from `master` after T6d4's #1681). The inbox's E09 T90a and T90b
(protocol v139) and E09 T87 (MCL-Q308), chosen by the user before T7; one worker. No engine or
protocol change (design §7.56).

- **Built:** `window::Session::town_screen` (play's `Viewed` asks `GameQuery::TownScreen` without
  waiting, as the hall's offer); asked for the opened town after its `Open`, the new town at each
  switch, the shown town after each command the screen sends (`Hosted::facts_now`); the answers
  in the facts (`town_play::Facts::screens`, `played::Sources::screens`). `h3_map_view::town::
  played` and `fort`: the ship (20) standing when the answer says so, each cell's week the
  answer's, the growth box's Statue, Legion and dwellings' lines (`Growth::with_map`), the fort's
  rows' growths; **`stub: MCL-Q303` lifted**. `TownCommand::Switch { town }` at each switch, never
  on another player's turn (`Hosted::switched`). The replay host's engine game gives `--engine`'s
  facts and the fort's rows its own answers and plays Red's `Switch`. MCL-Q308's `Close` after a
  town's purchase dropped (`recruit_play::Recruit::play`, `town_frames::windows::answered`).
  MCL-Q300, -Q303, -Q304, -Q308 answered.
- **Decided** (the agent's, *provisional*; M7's review list): a server's late answer kept apart,
  the town asked again at each pass and renewed when it came changed (`Hosted::poll_screen`, the
  model's new `Screen::renew`, as a build's `take_built`), not during a switch or under a
  purchase's box; the ship after a Shipyard's build from the answer asked after it
  (`town_build_effects` not read); the replay's engine game playing `Switch` (it plays `Open`).
- **Not asked:** the Castle Gate's arrival (still `MCL-STUB-7`'s notice; T7's outline notes it);
  the fort's stills; the opening's own answer is not in play's report (asked before the screen
  exists; a later changed answer is told).
- **Measured:** the drawn town sequences 65 exact, the same digests; `played_town_sequences` 41 of
  65 exact, line for line as the base 54ebd1b's (the 24 others the known kinds; no compared fact's
  growths, parts or standing set differs from the recordings'); `castle-ship` (a still) matched by
  the play test, the ship among the recorded standing set exactly; play's 21 town games (the new
  `town-ship.window.txt` on the new play situation `ship-play`: Ashford's ship, Down's
  `Switch { town: 1 }`) every frame exact read back, afresh and headless.
- **Checked:** `h3-map-view`'s `the_town_screens_answer_the_ship_the_cells_and_the_growth_boxes_parts`,
  `the_town_screens_answer_gives_the_statues_and_the_legions_lines`,
  `a_late_answers_town_renewed_its_pieces_kept_shown_by_the_new_standing_set`;
  `play::tests::play_s_town_screen_asks_its_facts_and_sends_the_switch` (installation-gated; no
  `Switch` on another player's turn); `clients/scripts/check.sh` whole (0 missed regions); the
  scoped verify `--with-original-data` after `master`'s merge (#1682, #1683).

### M7 T7a — a whole hot-seat game through the town screen, headless by a script (2026-12-15)

On `map-client/e24-m7-t7a`, from `master` at 16902f4 (#1686; the T90 read-in's #1685 merged).
Original data staged from the user's machine at the start; the setup's baseline (`check.sh` in
full, coverage 100 %) green.

- **Asked at the start** (the user, the four recommendations taken): T7 cut as M5's T7, **T7a**
  the game headless by a script (this), **T7b** the same game in the window by hand; the map a
  **new two-human situation of the town set** (rejected: a shipped map, Judgement Day again); the
  day limit **day 8** (rejected: day 4, day 15); the build's visit (`MCL-STUB-205`) **its own
  task after T7b**, the game building no visited building with a hero in its town meanwhile
  (rejected: before T7a, inside T7b). The queue's T7 written in full with the cut.
- **Built** (design §7.57): the play situation `map/town/situations/game-play.toml` (Red's
  Castle Ravensford, town 0, its Knight, hero 0, on the entrance, its Cleric, hero 1, off;
  Red's Castle Thornwick, town 1; Blue's Necropolis Gloomhallow, town 2, its Death Knight,
  hero 2, on the entrance with living Pikemen; a Den of Thieves and a savage Pikemen stack out of
  both players' first sight; a town event of each owner's on days 3 and 4); the game
  `clients/map/games/town-game.txt` (96 lines played: 98 commands accepted, 0 refused, 1 battle;
  day 8; the replay 100 commands, final hash 0xdbe31e594afbc0f8); the test
  `script::tests::the_town_game_plays_to_day_8_each_view_the_engine_s_and_is_the_engine_s_replay`
  (the map written from the situation with its four objects' templates, no installation read, as
  `MapFile::with`; `hot_seat::tests::views_are_the_engine_s` now `pub(crate)`). No library code
  changed.
- **The game:** both towns opened and built in every day (Red 8 builds in Ravensford and 3 in
  Thornwick, Blue 8), hires at the dwellings of levels 1 and 2 with their `answer hire buy`
  (Pikemen, Archers, Halberdiers; Skeletons, Skeleton Warriors, Walking Dead), the spell book
  and the Ballista, the Transformer's work, an Upgrade in each town, the bars' moves and a split
  in each, the heroes'
  `enter`, `swap` and `leave`, switches both ways, both town events, the Den visited by Red on
  day 1, the Knight's battle (Auto Combat, 3 turns) and level-up on day 2, the new week's hires
  on day 8. Written by trial against the engine's refusals (the faction's building indices, not
  the original's numbers: `BuildingId` is the faction record's index; the engine's start is the
  difficulty's resources, the situation's `resources` the harness's alone, so the builds were
  chosen within 20 000 gold, 20 wood and ore).
- **Found:** a walk's `to` reaches only what its player has seen: an object out of the start's
  sight takes two walks (toward it, then onto it), as a click in the window does; the drawing
  check (`told_as_drawn`) asks that a record's told objects grow, so the Den and the Pikemen were
  placed out of both players' first sight.
- **Checked:** every line's seat views against the engine's `observe` (the battle held excepted:
  its view is the battle client's seat's until the hand-back); the replay by `h3 adventure
  verify` (ok) and by the test (written and read back); both records loaded by the record
  player's reader; each view's pictures as told (`told_as_the_file`); on the installation's
  archives each human's whole game drawn from its frames as on the file (`told_as_drawn`). The
  CLI's map (`h3-map-view situation` with the installation) and the test's (four templates) give
  the same final hash.
- **Gates:** the new test; `h3-map-client`'s tests (162 in the library, all passing); clippy
  (`-D warnings`), fmt; the map-client scope's verify `--with-original-data` (exit 2, no failing
  step).

### M7 T7b — the town game by hand in the window (2026-12-15)

On `map-client/e24-m7-t7b`, from `master` at fb4ba9e (T7a's #1688 merged). The sandbox kept from
T7a (the VM restarted once: files kept); `xdotool` and `x11-utils` installed, the release build.

- **Asked at the start** (the user): T7b **kept whole** (rejected: by days 1–4 and 5–8, by
  player's turns).
- **Built** (design §7.58): `clients/map/games/town-game.window.txt` (721 lines, 576 of them
  actions), written by one worker agent a line at a time on the live window (`h3play.py run
  --keep`, `do --append`, `shot`), its header naming every point used. No line of
  `town-game.txt` re-made: the window gives each of its commands as the script has it.
- **Played** from a fresh start under Xvfb (10 min 42 s): 16 views, every frame read back exact
  (1 320 frames), every change the headless loop's (1 341); the window's replay
  (`game.toml`: 100 commands, day 8, 0xdbe31e594afbc0f8) and both humans' records equal the
  script's run's (the release build, `--script`) byte for byte (`cmp`). Played again from a
  fresh start after the fix below: the same replay and records, 1 318 frames and 1 344 changes
  exact (the counts move with the run's timing). After `master`'s merge (E12 T28b: the adventure
  state hash v36, the game's final hash re-pinned by the adventure lane at 0x4cca9feb9f311c8d)
  run again on a new release build: the replay and both records the script's byte for byte,
  1 315 frames and 1 338 changes exact (the inbox's E12 T28b note's town game part).
- **Found and fixed:** on Red's day 8 the pointer over the hero list named the other slot's hero
  (Orrin over Rion's portrait): the hover's list (`engine::hover::table`'s `hero_list`) sorted the
  viewer's heroes by type, the panels' (`engine::panels::kingdom_heroes`) by the view's hero list
  (GAM-HER-003), and the Knight leaving Ravensford's garrison on day 6 had put him last in the
  engine's list. The hover's list now the panels' (`kingdom_heroes`); `tests/engine.rs`'
  `the_kingdom_s_heroes_in_the_hero_list_s_order` checks the pointer's facts too.
- **Found** (the window's ways, the runbook's points in the file's header): a hire's dialog opens
  at 0 and Max takes the whole offer, so a hire of fewer is the slider's right arrow a creature
  each (five of the game's eight hires); a walk ending past the view's edge first centres the
  view by the minimap's tile; a chosen town's slot opens it at the first click; End Turn's move
  reminder is not asked when no hero may move; a town event's boxes are three Enters.
- **Gates:** `h3-map-view`'s and `h3-map-client`'s tests, clippy (`-D warnings`), fmt,
  `test_h3play` (6), `clients/scripts/check.sh` whole; the map-client scope's verify
  `--with-original-data`.

### M7 T7c1 — a build's visit recorded and drawn (2026-12-15)

On `map-client/e24-m7-t7c1`, from 5e5fbdb (the cut; `master` at f33eb08). The original data staged,
the harness's packages not installed: `apt` over `https` with the `libheif` pin (the lane's
TRAPS), `setup.sh`, the release build, a ballast watcher.

- **Asked at the start** (the user): T7c cut in two, T7c1 the original recorded, the model's
  build show running the visit, the replay giving it, drawn exact; T7c2 play's host.
- **Recorded** (design §7.59): `hall-build-scholars` and `hall-build-stables` (two situations
  new), each twice under Wine (about 8 and 7 minutes a run), the second run `ok` (514 and 359
  lines); the first run's timelines kept.
- **Found** (the recordings): the visit's boxes over the show's first draw from Build's
  millisecond, each level-up right after its box, the garrison hero's first (its Stables box
  too); nothing drawn under them; the shown flags, the second draw and the dissolve from the
  last close on; no hover at the close nor at the show's end after a visit (`hall-build`'s show
  without one ends with a hover).
- **Built:** `Screen::build_visit` and the pending show (`hall::Built`, `Screen::begin_show`,
  `visit_next`'s end), the town's last hover point the mouse's at the visit's end
  (*provisional*); the replay's `build_visit` key (`visit_steps`, shared with the opening's
  `visit`) and `TownShown::keep_bars` after a build (*provisional*: its first draw showed the
  engine game's empty garrison after the show, 4 screens of each sequence); `h3map.py`'s key.
- **Drawn:** the two new sequences 38 and 31 screens exact, their digests recorded; the 65 other
  drawn town sequences exact and the same.
- **Tests:** `town::sequence::hall::tests`' `a_build_s_visit_shows_its_boxes_and_level_ups_before_the_show`,
  `a_build_s_boxes_alone_begin_the_show_at_the_last_close_without_a_hover`,
  `the_screen_s_end_drops_a_show_waiting_for_its_visit` (new); `still::tests`'
  `after_a_build_the_panel_keeps_its_picture_and_its_list` extended (`keep_bars`); the build
  without a visit's tests unchanged.
- **Gates:** `h3-map-view`'s tests, clippy (`-D warnings`), fmt, `clients/scripts/check.sh` whole
  (coverage: no line or region missed); the map-client scope's verify `--with-original-data`.

### M7 T7c2 and T7c3 — a build's visit in play and the town game's day 9 (2026-12-15)

On `map-client/e24-m7-t7c2`, from f138751 (`master` with T7c1's #1699). The original data staged
from the user's machine at the start; the VM restarted during the setup's baseline (CI green on
`master` f138751 stood for it); `xdotool` and `x11-utils` for `h3play.py`, the release build.

- **Asked at the start** (the user): offered T7c2 now and T7c3 later, **kept together**; the town
  game's line **appended as Red's day 9** (offered: that, or the Stables in place of day 8's City
  Hall).
- **Built** (design §7.60): `Hosted::build` lays out the build's visit from the command's events
  (`levels::visiting`, the town's bars' heroes), queues its level-ups and gives the model its
  steps (`Screen::build_visit`); `MCL-STUB-205` lifted (the marker in `window.rs`, the block in
  `docs/stubs.toml`). The engine's order (garrison hero, then visitor; an answer the first open
  decision's) read and recorded in the TRAPS.
- **Found:** a garrison hero is not in play's hero list (the play game's second hero is the first
  row); Red has no wood on day 9, so the Stables were refused: Red's day-3 town event gives 15
  wood (was 5), *the session's call*, no line of days 1 to 8 changed.
- **Play games:** `town-build-visit` new (`build-visit-play`; 90 of 90 frames read back exact,
  112 afresh, 93 headless; both heroes' boxes and level-ups, each answered); `town-game` run again
  whole to day 9 (17 views, 51 counts exact; replay and records the script's byte for byte, final
  hash 0x706739a290168ae9); `town-build`, `town-fort` and `town-levels` again, exact.
- **Tests:** `play::tests::play_s_town_screen_hosts_a_build_s_visit` (new);
  `script::tests::the_town_game_plays_to_day_9_each_view_the_engine_s_and_is_the_engine_s_replay`
  (renamed from day 8: 99 lines, 101 commands accepted, 103 in the replay).
- **Gates:** `clients/scripts/check.sh` whole (fmt, clippy, tests, deny, coverage: no line or
  region missed); the map-client scope's verify `--with-original-data` (no step failed).
- **T7 done**; next T8 (M7's closure), with M6's four windows (T6e) once M6's T6 merges them.

### M7 E09 T92d read-in — a specialist's Upgrade on the town's bars (2026-12-16)

On `map-client/e24-m7-twn-stub-23`, from 0692fda (`master` with T7c2 and T7c3's #1706). Chosen by
the user beside T8 (M7's closure) at the session's start, in its own pull request; the town
lane's inbox entry of 2026-12-15 (E09 T92d, `TWN-STUB-23` lifted).

- **Built** (design §7.61): the town screen's Upgrade offers a garrison hero's or visitor's stack
  its specialty's target (`h3_towns::upgrade_targets`' first) in place of the town's; the hero's
  details made from the view's `HeroInfo`, *the agent's call*, on M7's review list. No engine
  change, protocol unchanged.
- **Test:** `a_specialists_stack_is_offered_its_specialtys_target` (`h3-map-view`'s
  `town_played`).
- **Gates:** `h3-map-view`'s tests, clippy, fmt, the coverage of `creature.rs`.

### M7 T8 — M7's closure: the reviewers and their fixes (2026-12-16)

On `map-client/e24-m7-t8`, from 0692fda (`master` with T7c2 and T7c3's #1706; it did not move
during the session). The originals staged from the user's machine at the start; the setup's light
gates passed (CI green on `master`); the VM and the session's server restarted several times
(the agents resumed from their transcripts, nothing lost).

- **Asked at the start** (the user): T8 not cut (offered: the reviewers now, their fixes and the
  checkpoint later), sub-agents used efficiently; T6e after T8, M7 staying open until it (offered:
  T6e out of M7, or waiting for M6's T6 first); the inbox's `TWN-STUB-23` beside it in its own
  pull request (#1707, the log's "M7 E09 T92d read-in").
- **Reviewed** (one fresh reviewer at a time, reading only, on a worktree of 0692fda): R1 the
  screen's model (7 findings), R2 the windows' model (4), R3 play's host (8), R4 the replay, the
  harness, the data and the games (6): 25 findings, 15 bugs. Notes and reports on
  `map-client/e24-m7-t8-review` (`docs/lanes/map-client/review-m7/`, not for merging).
- **Fixed** by six fixers, one at a time, each finding with a test or a reason (design §7.62):
  - F1 (R1): the switch under a held arrow or an open window, the switch's selection, the moves
    during the load and a switch, Split's click in an ally's town; review-list items.
  - F2 (R2-1 to R2-3, R3-8, R4-6): the notice by the model's refusal kind, the hall's dialog keys
    and slot popup, `MCL-STUB-206` (the hall's kingdom bar), `MCL-STUB-207` (the replay's build's
    visit), stale lines.
  - F3 (R4-1, R2-4, R3-7, R3-3, R3-5): a dwelling beside its base horde (the town lane's inbox
    asked), the record's roles over the client's numbers, an ally's visitor and the book's buyer,
    the panel's picture kept; a trap in the lane's `TRAPS.md`.
  - F4 (R3-1, R3-2, R3-4, R3-6, R4-5): the host's test session (late answers, refusals), a
    refused machine's purchase, the question's release, the garrison hero's screen and quick view
    (M6's `hero::of`, `hero::quick`: the lane's inbox tells `map-client-sub1`), the replay's
    treasury.
  - F5 (R4-2, R4-3): `--engine` with play's windows' facts, the played run gated by reasons.
  - F6 (R4-4): play's own right presses on the town screen (found by the town game's new points:
    play passed only the bars'), the town game by hand opening them, the hero screen and a
    description; `upgrade-panel-right` recorded under Wine (twice: new, then ok).
- **Numbers:** the town's drawn sequences 68 of 68 exact and the same (67 before the new one);
  `played_town_sequences` 42 exact, 26 expected, 0 unexpected (41 exact and 26 not, ungated,
  before); the town game by hand 17 views, 1 364 of 1 364 frames read back exact, replay and
  records the script's byte for byte.
- **Gates:** `clients/scripts/check.sh` whole and the map-client scope's verify
  `--with-original-data` (the numbers in the pull request).
- **Next:** T8's checkpoint: the kit `m7a` (built for Windows from this branch, attached to the
  session's chat), the user's hand test, M7's review list read with the user; then T6e once M6's
  T6 merges M6's four windows.


### M7 T8's checkpoint — the hand test of kit `m7a`, the review list (2026-12-16, evening)

- **The hand test:** the user ran `m7a` parts 1 to 6 (notes and log on the user's machine,
  `clients/out/win/m7a-notes.txt`, `m7a.txt`, the records `m7a-out/`): parts 3 (the Upgrade and the
  growth boxes), 4 (level-ups) and 5 (an ally's town) good; part 1 (the town game), 2 (a build's
  visit) and 6 (the shell) gave the findings of design §7.63, the most of them sounds ("all button
  click sounds in all dialogs are missing … the development process must catch those things").
- **Asked:** the user chose a lighter process for sounds (the ledger, the standard press sample, a
  "Sounds:" line per client task: shared #1719, `docs/08-work-process.md` "Sounds"), M7 open until
  a kit `m7b` passes, and the review list read now: the structural items, R1 (no book for an ally's
  visitor) and R2 (the Transformer at Cancel) accepted; R3 to R9 to fix (design §7.63 says how
  each turned out). Then: "distribute the work across subagents as much as possible, you do the
  finalization" (T8b below).
- **Triage:** each finding read from the original or the recordings by two read-only agents (the
  map's clicks, the dead clicks, the turn's selection, the bars, the Den, a refused hire; the
  hover's delay, the resource bar, a switch's fade, an event's box over the cover, the event's
  buildings, the visits, the facing and sleep, `MCL-STUB-8`); the other lanes' findings into
  their inboxes (the lane: the minimap's drag, three adventure sound rows; `map-client-sub1`: the
  hero screen's right click with an artifact held; the client lane: the shell's music at a focus
  loss, a battle sound row; the town lane: R6's query).
- **Next:** T8b.

### M7 T8b — the hand test's fixes (2026-12-16 to 17)

On `map-client/e24-m7-t8b`, from 3cb54e8 (`master` with E12 T32's #1717). The originals staged
from the user's machine; the setup's light gates passed (CI's fingerprint on `master`). One
agent at a time built, beside read-only agents (the ledger's, the process docs', two readers);
the session wrote the docs.

- **Built** (design §7.63): c859e0b the press sample of every map dialog (`h3_ui::press`,
  `Dialog::sounds()` without its default); b4a317a the town's `buildtwn`, the Transformer's death
  sound, the level-up's `nwherolv` over the town screen, the music at the close (no request); f84465e
  the map's clicks on an own town and its entrance's hero (`tile_click_path`), a turn's first
  selection (`Kingdom::turn_selection`); 3de33ff play's wake at a dialog's deadline
  (`Dialog::due()`), the screen's dead clicks silent, the empty Portal's box; 992d614 a hero out
  of the garrison faces right and keeps its sleep, an event's Shipyard by the boat spot, the
  Portal's hire from the view; b5f67e4 the game's first day's boxes from `GameStartEvents`
  (`MCL-STUB-8` lifted, the sub-lane's inbox entry of E09 T92a done).
- **Checked:** 52 drawn adventure sequences unchanged (the turns', the computers', the games', the
  battles', the hot seat's); `town-build` and `town-windows` by hand exact (73 and 76 frames
  shown where 40 and 42 were); `town-heroes` exact but its `back-two` shot (Orrin faces right:
  its header's words corrected); the town game's final hash 0x706739a290168ae9 unchanged, every
  frame exact; `dungeon-portal`'s Portal hire by a one-off run; `seat-town-start`, `seat-start`
  drawn exact, `town-events` and `town-events-seat` by hand exact, the `seq-seat-town-start` map by
  hand (a hot seat and a single game: gold 20 000 to 20 100 to 20 600, no gain twice), Judgement
  Day's window file with one Enter more (every view exact, 128 commands, day 8, 0xc41d50f53810521c).
- **After `master`'s merge** (#1719 the ledger, #1720 M6's Shipyard and University in play):
  c4d1f78 the University's buttons' press sample (`Dialog::sounds()` required: the merge did not
  build until then), the Shipyard's tested; the ledger's rows 0x4568B8, 0x4DAA2B, 0x566CE9,
  0x5D6D35, 0x5D6E19 `built`; 0x68C3E4 (`buildtwn.82M`) in the address map.
- **Gates:** `clients/scripts/check.sh` whole (coverage 100 %: tests added for the branch's own
  regions), the map-client scope's verify `--with-original-data` (no failing step),
  `exe.py sounds --check` (156 sites).
- **Next:** the kit `m7b` and the user's hand test; R6 once the town lane's query lands; T6e.

### M7 T8c — the hand test of kit `m7b` and its fixes (2026-12-21)

On `map-client/e24-m7-t8c`, from 4f98936 (`master` with E24 M6 T6d3a's #1736). The originals
and the user's `m7b` notes, log and records staged from the user's machine at the start; the
setup's light gates passed (CI green on `master`). The user's calls: T8c and T6e1 this session;
the music after the user's check in the original (a quick close keeps the town's track).

- **Built** (design §7.64): `h3-map-client`'s `audio::repeated` (the walk's and the key's end's
  `Cue::Again` through the original's drop whatever the profile); `town_play::Hosted::placed` and
  `placing`, `h3_map_view::engine::town_after`'s `placed` (a hero hidden and placed again on one
  screen: gone and come, facing right), play's `come_out` with them.
- **Tests:** `a_walk_s_end_repeat_during_its_track_s_fade_out_is_dropped_in_both_profiles`
  (`h3_ui::music::Music`: Grass fading for CstleTown, the repeat dropped in both profiles, taken
  once CstleTown opened; a plain request in the client's profile would make Grass pending);
  `a_visitor_into_the_garrison_and_out_again_is_placed` (play: `build-visit-play`'s Fenhollow,
  the portraits' `Enter` then `Leave`, `placed()` the visitor); `town_after`'s
  `the_visitor_into_the_garrison_and_out_again` extended (placed again: gone and come; not
  placed, or gone in again: as the views); the timeline's
  `a_hero_in_and_out_of_the_garrison_on_one_screen_faces_right`.
- **Routed:** the adventure map's right presses (part 8) to the lane's inbox.

### M7 T6e1 — the town's Shipyard and the Conflux's University (2026-12-21)

On `map-client/e24-m7-t8c` after T8c (the same session; the user's cut of T6e: the two dialogs M6
built for the town screen first). Read, recorded, drawn and in play (design §7.65 to §7.68).

- **Recorded:** `castle-shipyard-poor`, `conflux-university`; `shipyard-build` (its show's screens
  by `every`), `shipyard-poor`, `university`, `university-none`, each twice `ok` under Wine; the
  harness's boat dialog's and University's items (`h3map.py`'s `town_state`, `town_overdue`).
- **Built:** the model's `Ask::Shipyard`, `Ask::University`, `Window::Shipyard`, `Window::University`,
  `Screen::student`, `open_service`, `window_top`, the service close, `ship_show` (`show_build`
  shared with the hall's), Exit disabled under the boat dialog and the ship's show,
  `left_box`'s student-less University; `h3_map_view::shipyard::town`,
  `h3_map_view::university::Open::top`, `engine::town_after`'s boats (`TownAfter::boats`, the
  timeline's `put_boats` at the close); `town_play::shipyard`, `Over::Shipyard`, `Over::tick`,
  `Hosted::shipyard_open`, `boat`, `university_open`, `university_input`, `university_closed`;
  `university_play::Answers` (the session's or the replay's engine game), `University::bought`,
  `top`; the replay's Shipyard and University (`town_frames`); `map.toml`'s
  `town_shipyard_click`, `town_university_click`; `MCL-STUB-7` narrowed, `MCL-STUB-208` (the
  University on another player's turn).
- **Checked:** the four drawn exact (44, 17, 25, 8 screens), the other 68 exact and the same;
  `town-shipyard.window.txt` 42 of 42 read back, 50 of 50 afresh, 43 of 43 headless;
  `town-university.window.txt` 42 of 42, 51 of 51, 44 of 44; the unit tests (the model's hall and
  windows tests, `shipyard`, `university`, `town_after`, play's installation-gated test).
- **Gates:** `clients/scripts/check.sh` whole passed (coverage 100 %: regions, functions, lines),
  clippy `-D warnings`, fmt; `cargo xtask verify --scope map-client --summary
  --with-original-data` no failing step (exit 2); `exe.py sounds --check` (156 sites), `exe.py
  check`.
- **Commits:** 1dfe902 (recorded), e24c48c (drawn and in play), b24d3e9 (play games, test,
  stubs), c9a98a4 (docs), and this entry's.

### M7 T6e2 and MCL-STUB-208 — the town's Tavern; the University on another player's turn (2026-12-21)

On `map-client/e24-m7-t6e2` (the user's cut: T6e2 taken whole with `MCL-STUB-208`; one worker
agent, the lead's PR and closing docs). Read, recorded, drawn and in play (design §7.69 to §7.72).

- **Read:** `town_screen_proc`'s building 5 case (`town_tavern_case` 0x5D3696) and building 22's
  Castle case, `town_tavern_click` 0x5D82B0 whole (the hire's refresh, the lower bar's dissolve,
  `buildtwn`, the hired hero's visit); `tavern_dialog`'s Recruit for a player not human disabled,
  not hidden (0x5D824A), `tavern_dialog_hint`'s Recruit case skipped then (**MCL-Q313**, design-m8
  §8.25's row corrected).
- **Recorded:** `castle-tavern`, `castle-tavern-visitor`; `tavern-hire` (482 lines) and
  `tavern-visitor` (107), each twice `ok` under Wine (`setup.sh` with `H3_VIDEOS` naming
  `tavern-videos.vid`); the harness's `tavern = true` (`town_tavern_offers`: the engine's offers
  and rumour from ours' new `h3-map-view tavern <situation> --offers`), the tavern's and the guild's
  items with the services' labels.
- **Built:** the model's `Ask::Tavern` (5, a Castle's 22), `Window::Tavern`, the close's refresh,
  `Screen::hire_show` (the lower bar's eight 33 ms steps, the panel from the first, `buildtwn`, the
  hired hero's visit after it); `h3_ui::tavern`'s Recruit disabled for a player not human and its
  hint an empty line (MCL-Q313 (c)); `tavern_play::Place`, `Answers`, `Tavern::hired`, `top`, the
  cursor hidden over a held hero screen; `thieves_play::Reads`, `Guild::top`; `town_play`'s
  `tavern_open`, `tavern_input`, `tavern_closed`, `hire_hero`, `Fixed::videos`; the replay's
  tavern on its engine game (`town_frames`, the engine's `Answers`); `MCL-STUB-208` lifted
  (`h3_map_view::university::waiting`, `open_visit`, `university_play::University::open_waiting`);
  `MCL-STUB-7` narrowed; `map.toml`'s `town_tavern_case`, `town_tavern_click`, `tavern_dialog`,
  `tavern_dialog_hint`; the ledger's 0x5D83D1 built.
- **Checked:** both drawn exact (37 and 15 screens), the other 72 exact and the same;
  `town-tavern.window.txt` read back 41 of 41 frames exact, afresh 50 of 50, headless 42 of 42
  (after `master`'s second merge; each run all exact, the counts by timing),
  `town-university.window.txt` again 42 of 42, 51 of 51, 44 of 44; the unit tests (the model's tavern tests, `h3_ui::tavern`'s,
  `tests/university.rs`'s read-only University, play's `play_s_town_screen_hosts_the_tavern` and
  the University's on Blue's turn, the dead clicks' test now the Tavern's dialog).
- **Gates:** `clients/scripts/check.sh` whole passed (coverage 100 %: regions, functions, lines;
  two runs before it found the dead clicks' test and two uncovered regions, fixed), clippy `-D
  warnings`, fmt; `cargo xtask verify --scope map-client --summary --with-original-data` no
  failing step (exit 2); `exe.py sounds --check` (156 sites), `exe.py check`; the 74 drawn town
  sequences exact and the same; all again after `master`'s second merge (15e8183: #1750, #1753 to
  #1756; its `sounds.toml` and `stubs.toml` conflicts kept both sides).
- **Commits:** e16d444 (recorded), 890b4be (drawn and in play, MCL-STUB-208), 5e3668e (the play
  game, stubs, ledgers, MCL-Q313), 140d187 (docs), f93a518 and 15e8183 (`master` merged),
  63d0052 and 57e92c0 (coverage), f7c0899 (this entry) and its numbers after the second merge.

### M7 T6e3 — the market's windows over the town screen (2026-12-22)

On `map-client/e24-m7-t6e3` (the user's run of M7's rest in parallel workers; this one "market").
Read, recorded, drawn and in play (design §7.73 to §7.77).

- **Read:** `town_screen_proc`'s cases 14, 17 and 21's Stronghold with their shared end (the resource
  bar, the click's end, no refresh, no hover), the three town entries, `market_window_run`'s opening;
  `map.toml`'s `town_marketplace_click`, `town_artifact_merchants_click`,
  `town_freelancers_guild_click`.
- **Recorded:** `dungeon-market`, `dungeon-market-none`, `stronghold-market`, `conflux-market`;
  `market-trade` (753 lines), `guild-sale` (795), `merchants` (764), `merchants-none` (104),
  `guild-none` (104), `conflux-merchants` (231), each twice `ok`; the harness's `merchants = true`
  (`town_merchants_stock`, `Mem.write_stock`) and the market's items.
- **Built:** the model's `town::sequence::market` (`Ask::Market`, `Window::Market`, the refusal's
  box, the click's end at both closes); `h3_map_view::market`'s `open_at`, `waiting`,
  `open_waiting`, `town_buttons`, `Open::pointed`, no hover after a screen's button until the mouse
  moves; `h3_ui::market::Open::wait`; `market_play::Place`, `open_on`, `top`, `hides_cursor`,
  `sent`; `town_play::market`, `town_frames::market` (`Lent`); `MCL-STUB-7` narrowed,
  `MCL-STUB-209`, **MCL-Q314**, **MCL-Q315**; the ledger's `button_press` row.
- **Checked:** the six drawn exact, the other 74 town sequences exact and the same, the six exact with
  `--engine`; `town-market.window.txt` read back 43 of 43, afresh 52 of 52, headless 44 of 44,
  `town-guild.window.txt` 42 of 42, 51 of 51, 43 of 43; M6's 160
  `market` recordings' digests the same and its three market games exact again (`market` 61, 74, 61;
  `guild` and `black` 36, 43, 36).
- **Gates run:** fmt, clippy `-D warnings` over `h3-ui`, `h3-map-view`, `h3-map-client`; their tests
  (`h3-map-client`'s town tests with the installation-gated ones); `python3 -m unittest
  test_h3map`; `exe.py check`, `exe.py sounds --check`. **Not run** (the integrator's): `check.sh`
  with the coverage, the scoped verify.

### M7 T6e4 — the Inferno's Castle Gate over the town screen (2026-12-22)

On `map-client/e24-m7-t6e4` (the user's choice to include it; worker "gate" of a parallel run, the
runner's integrator merges and runs the whole gates). Read, recorded, drawn and in play (design
§7.78 to §7.81).

- **Read:** `town_castle_gate` 0x5D8480, `town_castle_gate_click`, `hero_relocate` for its flags,
  `town_screen_refresh` 0x5D5410 (inferred before), the mouse's move's case 0x5D4882. The list's
  place not written by the jump (**MCL-Q320**); a change of town with Split's mode on ends the
  original (**MCL-Q321**: run under Wine, the page fault at 0x5D54BC).
- **Recorded:** `inferno-gates`, `inferno-gates-many`; `gate-list` and `gate-none` twice `ok`;
  `gate-jump` in five runs: the third's timeline kept, the fifth `ok` against it, the first the same
  without the close's frames (`every` widened after it), the second read the late step at 2 100
  between its deadline and its draw, the fourth opened a millisecond late. Two probes not kept: a
  switch with Split's mode on (the crash), a path laid before the gate (`MCL-STUB-212`).
- **Built:** the model's `sequence::gate` (`Ask::Gate`, `Window::Gate`, `gate_closed`,
  `switch_begun`, the visit at a switch's end), `Screen::shown_place`, `Screen::mouse_over` (a move
  within the last move's item hovers nothing), the load without a hover, Split's mode ended there;
  `h3_map_view::town::gate`; `h3_ui::town_gate::Open::wait`; `TownAfter::moved` and `revealed`,
  `Loop::sent`; `town_play::gate` (`Over::Gate`, `Hosted::gate_open`, `jump`, `Jumped`), the
  replay's `town_frames::gate`; the keys `map.town.gate.*`; the harness's kind `gate`.
- **Checked:** the three drawn exact (42, 21, 8 screens), the other 74 drawn town sequences exact
  and the same; with play's facts (`played_town_sequences`) the three exact, 48 exact and 27
  expected in all, 2 unexpected that hold none of this task's (`shipyard-poor`: the engine's
  treasury buys the boat; `tavern-hire`: every frame exact, the hired visitor's name not the kept;
  T6e1's and T6e2's sequences without an `engine` key); `town-gate.window.txt` read back 77 of 77
  frames exact, afresh 91 of 91, headless 78 of 78; the tests of design §7.81.
- **Gates** (the worker's; `check.sh`, the coverage and the scoped verify are the integrator's):
  clippy `-D warnings`, fmt and every test of `h3-ui`, `h3-map-view` and `h3-map-client`; the
  harness's 216 Python tests; `exe.py check`, `exe.py sounds --check` (156 sites).

### M7 leftovers — MCL-STUB-206, MCL-STUB-207, R8 (a), the review of T6e1 and T6e2 (2026-12-22)

On `map-client/e24-m7-leftovers`, one worker of a parallel run (design §7.82 to §7.84).

- **Read:** `hall_dialog_proc`'s press on the kingdom bar (0x4620D5 to 0x462186);
  `town_visit_buildings`' two owners and `player_id_is_human_here`; for the findings
  `town_university_open`, `town_skeleton_transformer_open`, `town_garrison_click`'s select,
  `town_tavern_click`, the Tavern's guild button (0x5D7BE0).
- **Recorded:** `hall-bar` (`rampart-few`), twice `ok`.
- **Built:** the hall's bar's boxes (`Screen::hall_box`, `hall_bar_at`, `Kit::compose_hall`);
  `town_frames::heroes::Staged` and the build's visit with `--engine`, a sequence's `engine_seed`;
  `visit::VisitedTown`, `levels::here`; T6E-1 to T6E-11.
- **Questions and stubs:** MCL-Q325 (an ally's hero's boxes in a hot seat), MCL-Q326 with
  `MCL-STUB-215` (the guild on another player's turn); `MCL-STUB-206`, `-207` lifted.
- **Checked:** every drawn town sequence exact, the older ones' digests unchanged, `hall-bar` new
  (21 screens); with play's facts `hall-bar`, `hall-build-stables`, `hall-build-scholars`,
  `dungeon-levels` and seven more newly exact, `shipyard-poor` and `tavern-hire` (unexpected on
  `master` too) explained and fixed; `town-build`, `town-tavern` and `town-shipyard` read back 42
  of 42 frames exact, `town-university` 102 of 102.
- **Gates:** clippy `-D warnings`, fmt and the tests of `h3-map-view` and `h3-map-client` (the
  installation-gated ones too), the harness's Python tests, `exe.py sounds --check` (156 sites),
  `exe.py check`. Coverage, `check.sh` and the scoped verify are the integrator's.

### M7 R6 — the Upgrade's offer asked of the engine and the first day's facts (2026-12-22)

On `map-client/e24-m7-r6` (one worker of the run that builds the rest of M7; `cross-lane` with the
user's consent of 2026-12-22: town, adventure, server). The town lane's inbox entry of 2026-12-16,
built whole (design §7.85, §7.86); protocol **v158**.

- **The engine:** `town/upgrade.rs`'s command and offers one derivation (`row`, `offers`,
  `offered`), `h3_game::UpgradeOffer`, `TownScreenView::upgrades`; `GameEvent::TownCreaturesAdded`
  with `h3_towns::added_creatures`; `GameState::new`'s start events end with the heroes' movement
  and marks (`OwnHeroes::tell`).
- **The wire:** `TownScreen::upgrades`, `GameEvent::TownCreaturesAdded`; both mapped by the
  engine's types, the fold unchanged.
- **The client:** `creature::upgrade` reads the answer; `town::fired::of` reads the creatures from
  the event and the towns from the snapshot; `before_start`, `setup_counts` and the client's
  `specialist` gone.
- **Checked** (on `master` 22eb535ee merged in): the 74 drawn town sequences exact and the same;
  `played_town_sequences` 45 exact, 27 expected, 2 unexpected (`shipyard-poor`, an input during a
  build's show; `tavern-hire`, the visitor's facts), the same two with builds without this change;
  the release build's play games read back exact: `town-dialogs` 43 of 43 (52 of 52 afresh; its two
  Upgrades taken), `town-events` 65 of 65 (72 of 72), `town-events-seat` 32 of 32 (34 of 34). No
  first day's box played by hand (play's two first-day tests, on the installation, alone).
- **Gates:** the tests of `h3-towns`, `h3-game`, `h3-protocol`, `h3-server`, `h3-sim`,
  `h3-map-view` and `h3-map-client`; clippy `-D warnings` over both workspaces; `check-lane
  --cross-lane`; `cargo xtask verify --scope town --summary` (its coverage, determinism and bench
  included) but two steps: `check-lane`, which reads the branch as the town lane's, and `h3-map`'s
  `every_step_keeps_the_commands_invariants`, a new random seed that fails on `master`'s code the
  same (the adventure lane's inbox); without it `h3-map`'s 327 passed.
- **`master` e17d9bbdd merged after it** (E12 T46's `Manage::Upgrade` in the same file: its
  `pay_and_turn` and the offers now take one `priced`; the protocol number moved to v158): the unit
  tests of `h3-towns`, `h3-game`, `h3-protocol`, `h3-map`, `h3-map-view` and `h3-map-client`,
  clippy over both workspaces and the light gates again; the replays, the play games, `h3-server`'s
  and `h3-sim`'s tests and the scoped verify not run again.

### M7 — the four branches merged, the inbox's T6h read-in, the user's answers (2026-12-22)

On `map-client/e24-m7-t6e` (the run's integrator): T6e4, the leftovers, T6e3 and R6 with `master`
(#1779, #1782, #1783, #1785, #1787).

- **Joined beyond the conflicts:** the mouse noted once for every window (`Hosted::given`); a late
  town screen's answer waits under the University, the market, a hero's screen and a gate's jump as
  under the shows (`poll_screen`); one rule of whose hero or army the University and the Transformer
  take (`Screen::own_bar`: the viewer's own, the upper bar's while its selection stands), the three
  trades' the visitor alone (`Screen::served`); the gate's arrival by the visit's boxes of the
  leftovers (`VisitedTown`).
- **The inbox's T6h read-in** (design §7.87): the creature dialog's descriptions held over the town's
  bars, `MCL-STUB-126` narrowed to the recruit dialog's and the Hill Fort's; the combination's
  question after a purchase at a town's merchants tested, nothing to change.
- **The user's answers** (2026-12-22): MCL-Q320 (b), MCL-Q314 (b), MCL-Q326 (a) built
  (`MCL-STUB-215` lifted), MCL-Q321 (a) as built (design §7.69, §7.73, §7.78, §7.80).
- **Checked** on the merged tree: every drawn set the same and exact (`h3map.py drawn`: 56 situations,
  the sequences, the dialogs' sets, the 84 town sequences); `played_town_sequences` 66 exact, 18
  expected, 0 unexpected; the release build's games read back exact: `town-market` 43 of 43,
  `town-guild` 42 of 42, `town-gate`, `town-build`, `town-tavern`, `town-shipyard`,
  `town-university`, `town-dialogs`, `town-list-three`, `town-heroes`, `town-events`,
  `town-events-seat`, M6's `market`, `guild` and `black`, and the whole `town-game` (103 commands,
  day 9, the script's replay byte for byte, its hash v51's now). After the answers: the gate's, the
  market's and the Tavern's sequences and `town-gate` (78 of 78), `town-market`, `town-tavern` and
  `town-dialogs` again.
- **Gates:** `check.sh` whole (every line, function and region of the gated crates covered),
  `cargo xtask verify --scope map-client --summary --with-original-data` without a failing step,
  `exe.py sounds --check` (156 sites), `exe.py check`, the harness's 233 Python tests, `check-lane`
  without `--cross-lane`. #1788 and #1789 merged after `check.sh`: clippy over the workspace,
  `h3-battle-client`'s tests and the verify again, `check.sh` not.

### M7, MCL-Q315 — the Artifact Merchants' stock told on any turn, their window read-only on another's (2026-12-22)

On `map-client/e24-m7-merchants` (one worker, from `map-client/e24-m7-t6e`; `cross-lane` with the
user's answer (a)). Design §7.88; protocol **v159**; `MCL-STUB-209` lifted.

- **Built:** `h3-game`'s `town/market.rs` (`visit_at`, `merchants`, `MerchantsView`),
  `TownScreenView::merchants`; `wire::game::Merchants`; `h3_map_view::market::waiting` with the told
  merchants, the model's merchants' click without the turn's test, `market_play::Place::Waiting`'s
  `merchants`.
- **Checked:** the unit tests of `h3-game`, `h3-protocol`, `h3-server`, `h3-map-view` and
  `h3-map-client`, clippy `-D warnings` over the changed crates, `cargo check` of both workspaces,
  `check-arch`, `-stubs`, `-docs`, `-rules`, `check-lane --cross-lane`. No play game by hand and
  no recording (no network game under Wine); coverage and the long verify the integrator's.

### M7 T9: the press — the town screen's buttons, boxes, portraits and shows made the original's (2026-12-22)

On `map-client/e24-m7-t9-press` (one worker, from `map-client/e24-m7-merchants`): the queue's items 2,
3, 4, 5, 6, 8 and 12. Design §7.89 to §7.92; no question, `MCL-STUB-216`.

- **Built:** the buttons the mouse holds (`town/sequence/held.rs`) and the boxes' OK, Yes and No by
  the mouse; every other press at the press; a release's move; the input a switch or a show holds up
  taken after it; the shows' wait for `buildtwn`; the Transformer's sound cut (`Cue::EffectEnd`); the
  bars' own portraits; the town list by the towns' tiles (MCL-Q38 (a)). Item 8 had gone with
  MCL-Q321 (a).
- **Found beside the list:** the town screen's presses acted at the release (the view's buildings, the
  bars, the hall's slots, the Transformer's); the input during a switch or a show was dropped.
- **Recorded:** `hold-list`, `hold-hall`, `hold-split`, `hold-smith`, `hold-transformer`, `hold-fort`
  (`town-frames --only <id>`), each twice as recorded; ours exact in all six (37, 39, 23, 24,
  35 and 22 screens).
- **Checked:** the 84 older town sequences the same and exact (`drawn_town_sequences`; the new ones'
  digests in `drawn.txt`); `played_town_sequences`: 70 exact, 20 expected (`castle-hall`'s five now for
  the treasury the harness writes alone), none unexpected; Hoard's Red's list `[9, 3]` as captured
  (`hoard_s_town_list_is_the_original_s`). Play's games on the release build, every frame read back
  exact: the 28 `town-*` games before item 12 (the hashes of the merged tree's runs where those are
  kept), after it `town-build`, `-fort`, `-ship`, `-visit`, `-levels`, `-smith`, `-gate` and the whole
  `town-game` (103 commands, day 9), each with its hash of before.
  `town-build`, `-fort`, `-ship`, `-visit` and `-levels` click the second slot now (Ashford's and
  Fenhollow's place by the tiles). `h3-map-view`'s and `h3-map-client`'s tests, clippy
  `-D warnings` of the changed crates, `exe.py check` and `sounds --check`. Not run: the coverage, the
  scoped verify, `check.sh`, the map's own drawn sets (the integrator's); the original with
  sound (its recordings run silent). Ours once with sound (SDL's dummy device, `town-build`'s build):
  the panel and the hovered building's text stand 1.6 and 2.0 s after Build, gone at 3.5 s.

### M7 T9: the comparisons — what M7 had never compared, and the provisional calls of 2026-12-22 (2026-12-22 to 23)

On `map-client/e24-m7-t9-compare` (one worker, from `map-client/e24-m7-merchants`). Design §7.97 to
§7.101; MCL-Q334 and MCL-Q335 (new); `MCL-STUB-212` narrowed.

- **Settled** (the audit's table (d), nine items): six by the executable alone, the rest with five
  recordings (§7.100), each twice. The same as ours: a hired hero's visit's end, the held window's
  close, two level-ups, the hover after a build, the Blacksmith's and the hall's keys, the held popup,
  the panel's picture. **Different and built:** the town's luck under the Hourglass, the garrison's
  luck and the buildings' lines of the descriptions, the Dismiss's remnant (none), the list's frame
  for a garrison hero (none), a disabled Transformer button's right press, the clock of its modal
  type dialog, the mouse moved in a switch, the hover before a held description.
- **The provisional calls** (§7.99): the ally's visitor is the user's decision (E10's 24, the gate's
  `TWN-QUIRK-29`), the University's banned schools `TWN-QUIRK-16`; the sent hero's path and its
  buttons built.
- **Played:** `town-university` on the new `conflux-play` (the merchants' button of a Conflux) 42 of 42
  frames, `town-gate` (Down and Up after the jump) 75 of 75, `town-dialogs` 42 of 42.
- **Checked:** the drawn town sequences all the same and exact, the five new exact; play's facts
  (`played_town_sequences`) without an unexpected one; `h3-map-view`'s tests, `h3-map-client`'s town and
  hero tests, clippy `-D warnings` of both; `exe.py check`, `sounds --check` (156 sites). Not run:
  `check.sh`, the scoped verify, coverage (the integrator's).

### M7 T9, items 1 and 7 — the press's volume, the terrain's track after a walk's visit (2026-12-23)

On `map-client/e24-m7-t9-sound` (worker `t9-sound`, from `master` 54e5d3738). Design §7.102; read in
the executable, nothing recorded; no id used (MCL-Q344 to Q346, MCL-STUB-230 and -231 free).

- **Item 1:** `button.wav` plays at 64 of 127 in every map and town dialog, box and panel
  (`h3_ui::press::VOLUME`, `Cue::Effect`'s `volume`, `Cue::effect`); no other sample of these
  dialogs has a volume of its own in the original (the writes of a WAV object's +0x2C listed:
  the press, the options' boxes, the battle's stacks, the ambient loops).
- **Item 7:** a click's walk asks for the terrain's track once the visit of its last tile is over
  (0x4080E9, then 0x408153), a key's step before its visit (0x40908D, then 0x4090A9) but after an
  event or a monster's zone inside the step: `Loop::before_visit`, `Loop::walk_end_music`. Heard only
  while a town's track plays on over the map. T8c's quick close unchanged.
- **On the way:** the ledger's row 0x40872B is the Shipyard used from the map (`MCL-STUB-135`), not
  a walk's end.

### M7 T9: the ally's hero (items 9, 10 and 11; 2026-12-22)

On `map-client/e24-m7-t9-ally` (one worker, from `map-client/e24-m7-merchants`; `cross-lane` by the
user's decision of 2026-12-22 on M7's known differences). Design §7.93 to §7.96; protocol **v165**;
the rule **TWN-VEW-009**; MCL-Q325 answered (b); MCL-Q330 and MCL-Q331 opened; `MCL-STUB-219` to `-221`.

- **Built:** an ally's hero on a town's bars told with the town screen's facts
  (`h3_game::AllyHeroView`, `wire::game::AllyHero`): a visitor's army, stacks' numbers and the guild's
  offer, a garrison hero's hero screen (`GameQuery::Book` for him); in play the visitor's quick view
  and held dialogs, an ally's garrison hero shown at his town's visit with his hero screen, read-only
  (`played::with_allies`, `HeroScreen::open_told`); the guild's book offered to an ally's visitor of
  the player's own town (the engine sold it already); a hot seat's human ally's visit's boxes and
  level-ups in the viewer's turn (`Session::lent`, `Seats::since_command`).
- **Found:** the first recording showed the audit's item 9 half wrong: an ally's **visitor's** portrait
  opens nothing (the owner tests sit in `town_screen_hover`, not in the functions it calls, which had
  been read as without any). The first build had told his details to the town's owner; the telling was
  cut to what the original shows before anything was merged. An ally's stack clicked twice opens no
  dialog either (§7.30's sentence corrected). The engine held item 10 since E09 T49b: only the view
  lacked it. Two level-ups open at once in a hot seat were asked of the first seat, not of the one the
  game waits for.
- **Found too:** a hero in no place of the kingdom's list (a garrison hero gone in by play, an ally's)
  has no frame on the hero screen's rows (`hero_screen_list_slot` 0x4E1695; `ally-garrison`,
  `garrison-hero-screen`); ours had it on the first row for one's own garrison hero.
- **Recorded, each twice, the second as the first:** `ally-hero`, `ally-garrison`, `ally-book`,
  `garrison-hero-screen`, the guild still `castle-ally`.
- **Checked:** the four drawn exact; all 88 town sequences drawn exact and as before, with play's facts
  69 exact and 19 for their known reasons; the play games `town-allies` and `town-ally-garrison`
  (design §7.96); both workspaces' checks and the changed crates' clippy; the tests of `h3-protocol`,
  `h3-map-view` and `h3-map-client` whole, of `h3-game` its town's, casts' and allies'; `check-arch`,
  `-stubs`, `-docs`, `-rules`, `-exe-map`, `check-lane --cross-lane`, `exe.py check`, the sound ledger.
  Not run: the coverage gate and the scoped verify (the integrator's), the engine's other tests.
- **A play game that never ended:** a player without a town gets a box on day 2 that takes every later
  input, `quit` too; its map gives Red a town now.

### M7 T9: the join (2026-12-23)

The four branches on `map-client/e24-m7-t9`, protocol **v165**, one worker.

- **One queue for a switch's and a show's inputs** (§7.89, §7.97): the press's branch kept the buttons
  and the keys, the comparisons' the mouse's moves; now every message in its order, the cursor alone
  following the mouse (`Screen::late`, `Screen::mouse_now`). Both branches' recordings exact on it.
- **The guild's still `castle-ally`** replayed the situation's first sequence with a click
  (`ally-hero`'s portrait), so ours showed no offer; `sequence` names it in `guild.toml` now: exact.
- **The split dialog's typed digits** (§7.103), on no list before.
- **The *provisional* marks** of §7.73 to §7.99: each built, recorded, or its decision named.
- **`master` merged three times more** as M6's T9 (#1808, v162), M8's T10 (#1810, v163) and E31's T7f
  (#1809, v164) landed. Built by both sides, one kept: a sound cut before its end (`Cue::EffectEnd`, its
  line M6's `effect-end`), another player's hero's quick view (M6's `glanced` and a town's bars share
  `hero::told_quick`), an ally's Alliance (told by the town's answer there, else read back from its
  numbers), the held box's end at the left press (M6's `holds_box`, before §7.89's buttons). A list's slot
  opens its town by its entrance (M8's), so a town just taken, last in the running list, opens as itself
  (`MCL-STUB-216`). The turned look at the mouse after a release that M6 had not found is §7.89's.
- **Of `master`'s own, mended:** the Altar's harness test counted one recording too few;
  `judgement-day.online.window.sh` expected the turn's time of before design-m8 §8.56.
- **Checked** on the merged tree (v165): `check.sh` whole and its coverage once with the original data out
  of sight, as CI's (100 % of regions both), every scoped verify step but `check-lane`, which passes with
  `--cross-lane`, the tests of `h3-game`, `h3-towns`, `h3-adventure`, `h3-protocol` and `h3-server`;
  `h3map.py drawn` whole, the 99 town sequences exact, with play's facts 78 exact and 21 for their known
  reasons; the 31 town games (`town-game` too, `town-bars` with a typed amount), M6's `market`, `guild`,
  `black`, `windows-game`, `popup`, `dismiss`, `hire`, `factory`, `book`, `book-casts`, `world`,
  `garrison-exchange`, `hero-artifacts`, `meeting`, `altar`, `hill-fort`, `tavern`, `university` exact; M8's
  over a local server (`judgement-day`, headless and in a window, `rejoin`, `duel`, `quick`, `begin`,
  `exit`) with every expectation met; `exe.py check`, the sound ledger, the harness's tests. Not run: the
  bench gate, the full verify (CI's); `dismiss` and `hire` against the original's recordings again.

- **Checked** on the joined tree: `check.sh` whole (100 % of regions; nine the join had left uncovered
  tested), every scoped verify step but `check-lane`, which passes with `--cross-lane`, the tests of
  `h3-game`, `h3-towns`, `h3-adventure`, `h3-protocol` and `h3-server`; `h3map.py drawn` whole, the 99
  town sequences exact, with play's facts 78 exact and 21 for their known reasons; the 31 town games
  (`town-game` too, `town-bars` with a typed amount), `market`, `guild`, `black` and `windows-game`
  exact; `exe.py check`, the sound ledger, the harness's tests. Not run: the bench gate, the full
  verify (CI's).

### M7 T9: the guild's style (2026-12-23)

Item 13, the last of T9, on `map-client/e24-m7-t9-style` once E31's #1809 told the kind: MCL-Q310 built
(design §7.104). No protocol, engine or layout change.

- **Built:** the Thieves' Guild names each computer Warrior, Builder or Explorer from the engine's
  `GuildPlayer::kind`, in play from the Den, the map's and the town's Tavern alike.
- **Compared:** no new recording, the kept stills hold all three words; the twelve are drawn from the
  engine's guild now instead of the original's kept one, each begun as a single game with a searched
  `engine_seed`. The first try told every computer Human: the import's seats, not the window's.
- **Checked:** the twelve stills exact by `h3map.py drawn`, ours' pixels as before; `tavern-hire`,
  `ally-hero`, `ally-book` and the Mage Guild's `castle-ally` exact, as before; `town-thieves` as a
  single game (`--humans 0`): Human, Builder, Warrior, Explorer, its report as expected; the tests and
  clippy of `h3-map-view` and `h3-map-client` (the guild's, the taverns', the hosted windows'), the
  harness's `ThievesStills`. Not run: the whole gates (the integrator's), M6's stepped dialogs drawn
  again (`army::stepped` gives its events now, its callers but the guild's drop them).
- **After E31's T7f6** (a map's AI tactic its computer's kind, map import v43; merged the same day): the
  situations' maps set none and the engine still makes the draw, so no seed moved: the twelve stills,
  the three sequences and `town-thieves` as before on the merged release build; a test for a map's own
  style (design §7.104). Two recordings came as another draw of the same seed (the lane's TRAPS).

### M7: the user's answers of 2026-12-23 (2026-12-23)

On `map-client/e24-m7-answers`, one worker: MCL-Q301 (b), Q330 (a), Q331 (b), Q334 (a) and Q335 (a), "All as
recommended" (the user, 17:10); design §7.105. No protocol, engine or layout change. **Not in the kit `m7d`,**
which shows the Vortex's slip and a hire's clock as before.

- **Built:** the Mana Vortex with the fifth guild in its loop from the first draw on, in the client's profile;
  a hire's shared deadline standing under a window over it (the sub-lane's inbox asked for a look at it).
- **Registered:** `MCL-QUIRK-200` to `-202`, the first entries of the lane's own ledger
  (`docs/lanes/map-client/QUIRKS.md`: `docs/rules/quirks-<lane>.md` needs a line in `lanes.toml`, a `shared/`
  change); `MCL-STUB-221` lifted; `MCL-STUB-220` waits for the quest log, the lane's inbox tells it. MCL-Q180
  (M8's), written into this sub-lane's block of the open questions, moved to the lane's.
- **The inbox:** both entries looked at and archived with their results.
- **Checked:** the tests of `h3-map-view` and `h3-map-client` with the original data; the 99 town sequences exact
  as before, with play's facts too (their known reasons unchanged); the play games `town-portal` (a Dungeon with
  the fifth guild), `town-build-visit` (the Vortex built beside the guild), `town-levels`, `town-hire`,
  `town-fort-hire` and `town-ally-garrison`, every frame read back exact; in play half a second after the
  opening the Vortex is drawn with its loop's frame 13, the same pixels as the recording's at 1 950, where the
  original still draws the guildless frame 3.
  `clients/scripts/check.sh` whole with the original data out of sight, as CI's (100 % of regions);
  `check-docs`, `check-stubs`, `check-rules`, `check-lane`. Not run: the scoped verify's other steps.

### M7's closure (2026-12-23)

Docs only, one worker, on `map-client/e24-m7-answers` after the answers above; the shared part on
`shared/e24-m7-close`. **M7 is closed.**

- **The hand test of the kit `m7d`** (the user, 2026-12-23): all six parts "ok", nothing to fix: the markets, the
  Castle Gate, the University, Shipyard and Tavern, a build that visits both heroes, the first day's boxes, the hall's
  bar with an Upgrade and a split. It replaced `m7c`, which he never ran; it was built at c1ed1285a, so it still shows
  the Mana Vortex's slip that his answer MCL-Q301 (b) took away since. One number looked into: he noted +530 gold for
  the 20 Pikemen's sale; the kit's own run on the same map goes from 12 990 to 13 530, +540, as the sheet says.
- **What M7 is, in numbers:** 115 stills (28 of the town screen, 31 the hall's, 25 the fort's, 19 the guild's, 12
  the Thieves' Guild's) and 99 sequences drawn exact against the original's; the sequences with play's own facts 78
  exact, 21 for their known reasons; 31 games in play's window by hand (`town-*.window.txt`), each frame read back
  exact, among them `town-game`, two humans to day 9, which plays headless too; four kits (`m7a` to `m7d`), three run.
- **Questions:** 24 asked (MCL-Q300 to Q315, Q320, Q321, Q325, Q326, Q330, Q331, Q334, Q335), all answered; one of
  them is not built, an ally's quests (Q331 (b)), which waits for the quest log.
- **Stubs left:** `MCL-STUB-212`, `-216`, `-219`, `-220`. **Quirks:** `MCL-QUIRK-200` to `-202`.
- **The review list:** read with the user on 2026-12-16, its known differences built since (T8b, R6, R8, T9). Six
  entries he has not read singly stand as built until he says so (the archive, "M7's closure additions").
- **Moved:** M7's section and review list to `E24-archive.md` (verbatim but the task line's end); the sub-lane
  `map-client-sub2` ended: its HANDOFF and QUEUE gone, its queue's archive at the end of the lane's
  `QUEUE-ARCHIVE.md`, what is left in the lane's queue ("E24 M7's rest"), the kits' recipe in the lane's `TRAPS.md`,
  the town games and the town events' sequences in the runbook ("The town screen's games"). The README's E24 row:
  6/8 M. The quirks ledger keeps its place in the lane's folder until `lanes.toml` names the other (the queue).
- **The epic's "The last task"** falls to the first milestone's lane that finished, which is M7's: nobody has taken it,
  the sub-lane having ended; the user's to give.

### M7's review, item 3 — no choice of a player's is ever made for him (2026-12-24)

One worker on `map-client/e24-m7-choices` after M7's closure, on the user's answer to the archive's third entry
("Players should always get their rightful choice", 2026-12-23, 22:38). Design §7.106. No engine, protocol or layout
change; no kit.

- **Shown failing first:** `choice-garrison.window.txt` on `master`'s build: the level-up after Blue's garrison
  answered with the first skill and the garrison's exchange closed, both unseen, two lines in the report alone.
- **Built:** `window::opened::over` (whatever the game holds open that nothing asked, asked over the idle map; T10's
  find opened at any time), in place of `close_levels`, `close_unasked` and the every-one of `before::close_open`;
  `Session::answer_default` gone; the garrison's battle a find's fight (`Defender::Garrison`); the winner's levels
  before the lift and the monster's removal after every battle; the town screen's unasked level-ups left to the map;
  a chest's choice asked on no chest; an army dialog that does not open an error.
- **Found on the way:** the won garrison's exchange, closed unseen as well (GAM-DEC-009); a server's view opened on a
  chest's choice took the gold; the order of a beaten monster's removal and its winner's levels was ours, not the
  original's; a hidden battle's question at a view's start (`MCL-STUB-222`).
- **Recorded** (the original under Wine): `battle-garrison` (to the level-up's OK; three runs the same; ours from the
  engine's record, seed 136: no gap in the timeline, every frame of the map exact, the battle's own three aside as
  `battle-won`'s) and `battle-garrison-exchange` (to the end; two runs the same). Play's own frames against it
  (`h3play.py against`): the level-up and the map after the exchange exact but for the hero's flag's phase.
- **Played by hand** (the second skill chosen each time): `choice-garrison.window.txt` (two Archers left in the
  garrison), `choice-event.window.txt` (an event's six Unicorns, then a guarded Pandora's Box's Gold Dragon, each
  swapped into a full army), 94 of 94 and 115 of 115 frames exact; the garrison with Quick Combat too (84 of 84);
  `town-levels` 95 of 95 and `town-build-visit` 93 of 93.
- **As before:** `judgement-day.window.txt` by hand (128 commands, day 8, its replay the script's byte for byte, the
  hash the pinned one), `levelup.online.window.sh` (two windows over a server: the level-ups' own time, their
  run-out by the server, the wait's box), every situation and sequence of `h3map.py drawn`. Not run: coverage,
  `clients/scripts/check.sh`, the scoped verify.
- **Stubs:** `MCL-STUB-20`, `-21` lifted, `-12`, `-22` narrowed, `-222` new. No question.

### The last computer's window under a turn's first boxes (M7's review, item 5, 2026-12-23)

One worker, branch `map-client/e24-m7-crest`; design §7.107. A known difference of the closure's list ("no window
read from the turns before"), so built as the original's. No protocol, engine or layout change.

- **Built:** in play the panel under a timed event's or a town event's boxes at a turn's start shows the crest of the
  player whose turn began last, with the hourglass, in place of the viewer's own window from before End Turn;
  after a computer's turn in sight its window as its last step left it.
- **Fixed with it:** a hot seat down to one human lost the boxes of his turn's events (`paint::cover_turns`).
- **Read:** one panel serves all the computers' turns, its step gives it each next crest; a hot seat's cover asks for
  the date's window.
- **Registered:** MCL-Q339 (a computer without a hero), `MCL-STUB-224` (each crest in turn while the computers think).
- **Checked:** the tests and clippy of `h3-map-view` and `h3-map-client`; 30 drawn sequences with turns the same,
  `turn-town-visit` among them; the play games `town-events` (64 of 64 frames read back exact, Blue's crest and the
  hourglass seen under the first box, the first box's gold added) and `town-events-seat` (25, 19 and 31, all exact, the
  date's window under every box). **The seat's script had fallen out of step** since a player without a town is told
  his days left (M8 T8b): it stopped on Blue's day 1 with every frame "exact"; it takes one Enter more now. A game's
  "exact" says nothing of how far it came: its last shot, or its replay's day, does. Tests alone: the window after a
  computer's turn in sight, several computers, a server's game, the lone human's boxes. Not run: the coverage,
  `check.sh`, the scoped verify.

### M7's join — the two review fixes merged, reviewed and gated (2026-12-28)

One worker on `map-client/e24-m7-choices`: `map-client/e24-m7-crest` merged in, then `master` twice (#1827 to #1830:
M8's second look, saved network games, the starting combination's question, the others' moves at once). Design
§7.106 (its bullets of 2026-12-28) and §7.107.

- **The question of the review:** can a human's level-up or reward's question still be answered without him, be asked
  twice, or hold the game? **Mended:** a visit's decision closed by default as a view opened in another's turn; two
  heroes' level-ups of one level taken for one another at a run-out; the battle's rest lost when the last level-up ran
  out on the server (its events, told with no command, were no part of the battle's: `engine::played`; the window laid
  no rest out: `window::rested`); a hidden battle's question at a view's start asked (`MCL-STUB-222` lifted,
  `window::unseen`). **Fits:** M6's question of a starting combination is the client's own and comes with the first
  turn's boxes; it stands over the window the player before left now. **Tested, no fault:** a network save with a
  level-up open, loaded.
- **A hang found by the games** (`choice-garrison` after the merge of #1827): the view stood for ever, no frame more,
  after a window closed with the mouse over a tile past today's reach: the way there was asked before the window's
  answer and after it in one millisecond, and each answer unsaid the other's (`reach::ways::Ways::known`, design-m8
  §8.62). On `master` since #1827.
- **Left as M8 decided it** (design-m8 §8.63): a loaded save in which a colour changes hands answers a level-up that
  holds the game by its default first.
- **The play games:** each town game's last shots looked at. Out of step beside crest's `town-events-seat`:
  `town-list-three` (since T6e2 the Enter for a building's notice hired the Tavern's hero; Escape now). All of them, the
  two `choice-*` games and `judgement-day` end with `expect (<n> commands, day <d>,` now, `h3play.py` says where a file
  expects nothing, and its display keeps itself (`-noreset`: a window made
  as the look at it reset it found none).
- **Registered:** `MCL-STUB-223` (crest's finding: another human's turn in a server's game has the crest and the
  hourglass, not the line over it and his name).
- **Checked** (the tree with `master` at #1840): clippy, both crates' tests with the original's files (455 and the view's
  30 programs), `h3map.py drawn` whole (56 situations, every sequence and dialog set: 0 not the same), the 32 town
  games, `choice-garrison`, `choice-event`, `choice.online` (new: a level-up run out before a Pandora's Box's Gold Dragon),
  `judgement-day` (128 commands, the pinned hash), `quick.online` as before and with `AGAIN=1` (the server started again
  with the retreat question open), every frame exact; `clients/scripts/check.sh` whole without the original's files
  (coverage 100 %); the docs', stubs', rules', lane's, `exe.py`'s and the harness's own checks. The games and `drawn` ran
  before the merge of #1836 to #1841, nine of the games, `choice.online`,
  `quick.online` with `AGAIN=1` and `levelup.online` once more after it.
